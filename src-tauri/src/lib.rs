use std::{
    env,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, RwLock,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::price_check::ModTierInfo;
use arboard::Clipboard;
use once_cell::sync::Lazy;
use rdev::{listen, EventType, Key};
use regex::Regex;
use serde::{Deserialize, Serialize};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, Position, Size, WebviewUrl,
    WebviewWindowBuilder,
};
use thiserror::Error;
use tokio::sync::{mpsc, Mutex};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{CloseHandle, HWND, RECT};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsWindowVisible,
};

mod build_profile;
pub mod debug_log;
mod discord_presence;
mod exchange;
mod hazards;
mod item_parser;
mod macros;
mod map_context;
mod map_ocr;
mod price_check;
pub mod source_truth;
mod trade_search;
mod whispers;

pub type SharedAppState = Arc<Mutex<AppState>>;

#[derive(Debug, Clone)]
struct HotkeyConfig {
    scan_key: char,
    scan_mod: String,
    waystone_key: char,
    waystone_mod: String,
    trade_key: char,
    trade_mod: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            scan_key: 'C',
            scan_mod: "Ctrl".to_string(),
            waystone_key: 'W',
            waystone_mod: "Alt".to_string(),
            trade_key: 'D',
            trade_mod: "Alt".to_string(),
        }
    }
}

static HOTKEY_CONFIG: Lazy<RwLock<HotkeyConfig>> =
    Lazy::new(|| RwLock::new(HotkeyConfig::default()));
const LEAGUE_REFRESH_INTERVAL: Duration = Duration::from_secs(15 * 60);
const BUILD_PROFILE_REFRESH_INTERVAL: Duration = Duration::from_secs(60 * 60);
const COMPACT_WINDOW_WIDTH: f64 = 560.0;
const COMPACT_WINDOW_HEIGHT: f64 = 40.0;
const IDLE_WINDOW_WIDTH: f64 = 614.0;
const IDLE_WINDOW_HEIGHT: f64 = 346.0;
const DEFAULT_WINDOW_WIDTH: f64 = 546.0;
const DEFAULT_WINDOW_HEIGHT: f64 = 826.0;
const SCAN_WINDOW_WIDTH: f64 = 574.0;
const SCAN_WINDOW_HEIGHT: f64 = 1186.0;
const MAX_SCAN_WINDOW_HEIGHT: f64 = 1486.0;
const SETTINGS_WINDOW_WIDTH: f64 = 814.0;
const SETTINGS_WINDOW_HEIGHT: f64 = 686.0;
const TRADE_WINDOW_WIDTH: f64 = 1074.0;
const TRADE_WINDOW_HEIGHT: f64 = 826.0;
const CAMPAIGN_WINDOW_WIDTH: f64 = 1074.0;
const CAMPAIGN_WINDOW_HEIGHT: f64 = 826.0;
const ATLAS_WINDOW_WIDTH: f64 = CAMPAIGN_WINDOW_WIDTH;
const ATLAS_WINDOW_HEIGHT: f64 = CAMPAIGN_WINDOW_HEIGHT;
const TEMPLE_WINDOW_WIDTH: f64 = 1668.0;
const TEMPLE_WINDOW_HEIGHT: f64 = 908.0;
const LISTING_PREVIEW_WINDOW_LABEL: &str = "listing-preview";
const LISTING_PREVIEW_WIDTH: f64 = 360.0;
const LISTING_PREVIEW_HEIGHT: f64 = 660.0;
const LISTING_PREVIEW_GAP: f64 = 12.0;
const MAP_OCR_COOLDOWN_MS: u64 = 2_500;
static LISTING_PREVIEW_VISIBLE: AtomicBool = AtomicBool::new(false);
static LISTING_PREVIEW_SHOWN_AT_MS: AtomicU64 = AtomicU64::new(0);
static CLIPBOARD_CAPTURE_ACTIVE: AtomicBool = AtomicBool::new(false);
static SIMULATING_INPUT: AtomicBool = AtomicBool::new(false);
static POE_RUNTIME_ACTIVE: AtomicBool = AtomicBool::new(false);
const POE_LIFECYCLE_MISSES_BEFORE_SUSPEND: u8 = 2;
const POE_PROCESS_ACTIVE_POLL_INTERVAL: Duration = Duration::from_secs(3);
const POE_PROCESS_DORMANT_POLL_INTERVAL: Duration = Duration::from_secs(12);
const REPOE_WORLD_AREAS_URL: &str = "https://repoe-fork.github.io/poe2/world_areas.min.json";
const REPOE_WORLD_AREAS_CACHE_TTL: Duration = Duration::from_secs(30 * 60);
const PROFILE_STATE_VERSION: u32 = 1;
const PROFILE_STATE_FILE: &str = "profile-state.json";
const SNAP_MARGIN: f64 = 8.0;
const FULL_SNAP_LEFT: f64 = 0.0;
const FULL_SNAP_TOP_RATIO: f64 = 0.09;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PoeLifecycleState {
    Waiting,
    Active,
    Suspended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PoeLifecycleAction {
    Suspend,
    Resume,
}

fn advance_poe_lifecycle(
    state: &mut PoeLifecycleState,
    consecutive_misses: &mut u8,
    is_running: bool,
) -> Option<PoeLifecycleAction> {
    if is_running {
        *consecutive_misses = 0;
        if *state != PoeLifecycleState::Active {
            *state = PoeLifecycleState::Active;
            return Some(PoeLifecycleAction::Resume);
        }
        return None;
    }

    match state {
        PoeLifecycleState::Waiting => {
            *state = PoeLifecycleState::Suspended;
            *consecutive_misses = 0;
            Some(PoeLifecycleAction::Suspend)
        }
        PoeLifecycleState::Active => {
            *consecutive_misses = consecutive_misses.saturating_add(1);
            if *consecutive_misses < POE_LIFECYCLE_MISSES_BEFORE_SUSPEND {
                return None;
            }
            *state = PoeLifecycleState::Suspended;
            *consecutive_misses = 0;
            Some(PoeLifecycleAction::Suspend)
        }
        PoeLifecycleState::Suspended => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentAreaInfo {
    pub name: String,
    pub area_level: Option<u32>,
    pub area_type: String,
    pub entered_at_epoch_ms: u64,
    pub act: Option<u32>,
    pub waystone_mod_count: Option<usize>,
    pub waystone_quantity: Option<u32>,
    pub waystone_rarity: Option<u32>,
    pub waystone_pack_size: Option<u32>,
    pub waystone_hazard_count: Option<usize>,
    pub boss: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldAreaStatus {
    pub state: String,
    pub source: String,
    pub count: usize,
    pub cache_path: String,
    pub error: Option<String>,
}

impl Default for WorldAreaStatus {
    fn default() -> Self {
        Self {
            state: "warming".to_string(),
            source: "unknown".to_string(),
            count: 0,
            cache_path: String::new(),
            error: None,
        }
    }
}

fn classify_area_kind(internal_id: &str) -> &'static str {
    let id = internal_id.to_ascii_lowercase();
    if id.starts_with("map") || id.starts_with("mapworlds") {
        return "map";
    }
    if id.starts_with("hideout") {
        return "hideout";
    }
    if id.ends_with("_town") || id.contains("encampment") || id.contains("refuge") {
        return "town";
    }
    "other"
}

fn zone_ends_with(zone: &str, suffixes: &[&str]) -> bool {
    let zone = zone.trim_end_matches('.');
    suffixes.iter().any(|s| zone.ends_with(s))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppState {
    pub scanned_item: Option<Item>,
    pub trade_queue: Vec<TradeWhisper>,
    pub current_zone: String,
    pub current_area: Option<CurrentAreaInfo>,
    pub pending_waystone: Option<map_context::WaystoneSnapshot>,
    pub active_map_run: Option<map_context::MapRunContext>,
    pub hazard_profile_id: String,
    pub build_snapshot: Option<build_profile::BuildSnapshot>,
    pub build_fingerprint: Option<build_profile::BuildFingerprint>,
    pub world_area_status: WorldAreaStatus,
    pub trade_league: String,
    pub league_catalog: Vec<LeagueCatalogEntry>,
    pub trade_leagues: Vec<TradeLeague>,
    pub data_leagues: Vec<DataLeague>,
    pub source_truth_snapshot: Option<source_truth::Poe2DbDataSnapshot>,
    pub price_check: Option<PriceCheck>,
    pub exchange_tab: ExchangeTabState,
    pub price_currency: String,
    pub price_option: String,
    pub active_price_filters: Vec<ActivePriceFilter>,
    pub deaths: std::collections::HashMap<u32, u32>,
    #[serde(skip)]
    hazard_profile_user_selected: bool,
    #[serde(skip)]
    pub trade_league_locked: bool,
    #[serde(skip)]
    price_check_continuation: Option<price_check::PriceCheckContinuation>,
    #[serde(skip)]
    price_check_fetch_in_flight: bool,
    #[serde(skip)]
    current_listing_preview: Option<ListingPreviewRequest>,
    #[serde(skip)]
    last_map_ocr_attempt_epoch_ms: u64,
    #[serde(skip)]
    scan_key: char,
    #[serde(skip)]
    scan_mod: String,
    #[serde(skip)]
    waystone_key: char,
    #[serde(skip)]
    waystone_mod: String,
    #[serde(skip)]
    trade_key: char,
    #[serde(skip)]
    trade_mod: String,
}

impl AppState {
    fn new() -> Self {
        let configured_league = configured_trade_league();
        Self {
            trade_league: configured_league
                .clone()
                .unwrap_or_else(|| "Standard".to_string()),
            league_catalog: Vec::new(),
            exchange_tab: exchange::default_tab_state().into(),
            price_currency: "exalted".to_string(),
            price_option: "equivalent".to_string(),
            hazard_profile_id: "general_safe_mapping".to_string(),
            trade_league_locked: configured_league.is_some(),
            scan_key: 'C',
            scan_mod: "Ctrl".to_string(),
            waystone_key: 'W',
            waystone_mod: "Alt".to_string(),
            trade_key: 'D',
            trade_mod: "Alt".to_string(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedProfileState {
    version: u32,
    saved_at_epoch_ms: u64,
    hazard_profile_id: String,
    hazard_profile_user_selected: bool,
    build_profile: Option<build_profile::BuildProfileImportResult>,
}

fn persisted_profile_state_from_app_state(state: &AppState) -> PersistedProfileState {
    PersistedProfileState {
        version: PROFILE_STATE_VERSION,
        saved_at_epoch_ms: now_epoch_ms(),
        hazard_profile_id: state.hazard_profile_id.clone(),
        hazard_profile_user_selected: state.hazard_profile_user_selected,
        build_profile: state
            .build_snapshot
            .clone()
            .zip(state.build_fingerprint.clone())
            .map(
                |(snapshot, fingerprint)| build_profile::BuildProfileImportResult {
                    snapshot,
                    fingerprint,
                },
            ),
    }
}

fn hydrate_profile_state(state: &mut AppState, persisted: PersistedProfileState) {
    let build_profile = persisted.build_profile;
    let recommended_profile_id = build_profile
        .as_ref()
        .map(|profile| profile.fingerprint.recommended_profile_id.as_str());
    let selected_profile_id = if persisted.hazard_profile_user_selected {
        persisted.hazard_profile_id.as_str()
    } else {
        recommended_profile_id.unwrap_or(persisted.hazard_profile_id.as_str())
    };
    let selected_profile = hazards::profile_by_id(selected_profile_id);

    state.hazard_profile_id = selected_profile.id;
    state.hazard_profile_user_selected = persisted.hazard_profile_user_selected;

    if let Some(profile) = build_profile {
        state.build_snapshot = Some(profile.snapshot);
        state.build_fingerprint = Some(profile.fingerprint);
    }
}

fn load_profile_state_into(state: &mut AppState) {
    let path = profile_state_path();
    match read_persisted_profile_state(&path) {
        Ok(Some(persisted)) => {
            hydrate_profile_state(state, persisted);
            debug_log::append(
                "profile.persist.loaded",
                serde_json::json!({
                    "path": path.display().to_string(),
                    "hazard_profile_id": state.hazard_profile_id,
                    "has_build_snapshot": state.build_snapshot.is_some(),
                    "manual_profile": state.hazard_profile_user_selected,
                }),
            );
        }
        Ok(None) => {}
        Err(error) => {
            debug_log::append(
                "profile.persist.load_failed",
                serde_json::json!({
                    "error": error,
                    "path": path.display().to_string(),
                }),
            );
        }
    }
}

fn read_persisted_profile_state(path: &PathBuf) -> Result<Option<PersistedProfileState>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str::<PersistedProfileState>(&text)
            .map(Some)
            .map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn write_persisted_profile_state(
    path: &PathBuf,
    persisted: &PersistedProfileState,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let json = serde_json::to_string_pretty(persisted).map_err(|error| error.to_string())?;
    std::fs::write(path, json).map_err(|error| error.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub rarity: String,
    pub family: String,
    pub item_class: Option<String>,
    pub base_type: Option<String>,
    pub item_level: Option<u16>,
    pub property_lines: Vec<String>,
    pub explicit_mods: Vec<String>,
    pub sockets: Option<u8>,
    pub spirit: Option<u16>,
    pub hazards: Vec<String>,
    pub trade_url: Option<String>,
    pub raw_text: String,
    pub is_exchange: bool,
    pub exchange_category_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCheck {
    pub status: String,
    pub matched: usize,
    pub source_url: Option<String>,
    pub selected_currency: String,
    pub selected_price_option: String,
    pub rate_source: Option<String>,
    pub rate_limit: Option<TradeRateLimit>,
    pub currencies: Vec<CurrencyMeta>,
    pub filters: Vec<PriceFilter>,
    pub requested_filters: Vec<ActivePriceFilter>,
    pub applied_filters: Vec<ActivePriceFilter>,
    pub listings: Vec<PriceListing>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRateLimit {
    pub policy: Option<String>,
    pub scope: String,
    pub current_hits: Option<u32>,
    pub limit: Option<u32>,
    pub interval_seconds: Option<u32>,
    pub usage_ratio: f64,
    pub active_timeout_seconds: Option<u32>,
    pub retry_after_seconds: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExchangeTabState {
    pub categories: Vec<exchange::ExchangeCategory>,
    pub selected_category_id: String,
    pub selected_item_id: Option<String>,
    pub overview: Option<exchange::ExchangeOverview>,
    pub status: String,
    pub error: Option<String>,
}

impl From<exchange::ExchangeTabState> for ExchangeTabState {
    fn from(value: exchange::ExchangeTabState) -> Self {
        Self {
            categories: value.categories,
            selected_category_id: value.selected_category_id,
            selected_item_id: value.selected_item_id,
            overview: value.overview,
            status: value.status,
            error: value.error,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrencyMeta {
    pub id: String,
    pub name: String,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceFilter {
    pub label: String,
    pub source: String,
    pub enabled: bool,
    pub value: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub tier: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceListing {
    pub price: String,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub currency_icon_url: Option<String>,
    pub normalized_price: Option<String>,
    pub normalized_amount: Option<f64>,
    pub normalized_currency: Option<String>,
    pub normalized_currency_icon_url: Option<String>,
    pub item_level: Option<u16>,
    pub listed: String,
    pub source_url: String,
    pub seller: Option<String>,
    pub online: bool,
    pub required_level: Option<u16>,
    pub quality: Option<f64>,
    pub armour: Option<f64>,
    pub evasion: Option<f64>,
    pub energy_shield: Option<f64>,
    pub explicit_mods: Vec<String>,
    pub preview_name: Option<String>,
    pub preview_base_type: Option<String>,
    pub preview_rarity: Option<String>,
    pub preview_item_class: Option<String>,
    pub preview_icon_url: Option<String>,
    pub preview_property_lines: Vec<String>,
    pub preview_description: Option<String>,
    pub hashes_explicit: Vec<String>,
    pub hashes_implicit: Vec<String>,
    pub hashes_rune: Vec<String>,
    pub hashes_desecrated: Vec<String>,
    pub hashes_enchant: Vec<String>,
    pub hash_count: usize,
    pub mod_tier_infos: Vec<Option<ModTierInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListingPreviewRequest {
    pub listing: PriceListing,
    pub family: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActivePriceFilter {
    pub kind: String,
    pub label: String,
    pub value: Option<f64>,
    pub template: String,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub tier_name: Option<String>,
    #[serde(default)]
    pub affix: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub source_kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeLeague {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeagueCatalogEntry {
    pub id: String,
    pub display_name: String,
    pub official_trade_id: Option<String>,
    pub poe_ninja_name: Option<String>,
    pub poe_ninja_slug: Option<String>,
    pub hardcore: bool,
    pub indexed: bool,
    pub trade_enabled: bool,
    pub exchange_enabled: bool,
    pub discovered_at: Option<String>,
    pub expansion: Option<String>,
    pub source_tags: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataLeague {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub expansion: Option<String>,
    pub starts_at: Option<String>,
    pub source: String,
    pub trade_enabled: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeWhisper {
    pub buyer_name: String,
    pub item: String,
    pub price: String,
    pub league: String,
    pub tab_coordinates: Option<TabCoordinates>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabCoordinates {
    pub tab_name: String,
    pub left: u16,
    pub top: u16,
}

#[derive(Debug, Clone, Serialize)]
struct WorkerStatus<'a> {
    worker: &'a str,
    message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClipboardScanMode {
    Item,
    Waystone,
}

enum InputAction {
    TriggerClipboardScan {
        mode: ClipboardScanMode,
        key: Key,
        modifier: String,
    },
    ClipboardScan {
        raw_text: String,
        mode: ClipboardScanMode,
    },
    OpenTradeSearch,
    ReadMapOverlayOcr,
    DismissListingPreview,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum HotkeyPressAction {
    ClipboardScan {
        mode: ClipboardScanMode,
        key: Key,
        modifier: String,
    },
    OpenTradeSearch,
    ReadMapOverlayOcr,
}

#[cfg(test)]
mod input_dispatch_tests {
    use super::*;

    #[test]
    fn only_exact_configured_chords_dispatch_actions() {
        let hotkeys = HotkeyConfig::default();

        assert_eq!(
            configured_hotkey_action(&hotkeys, Key::KeyA, false, true),
            None
        );
        assert_eq!(
            configured_hotkey_action(&hotkeys, Key::KeyW, false, true),
            Some(HotkeyPressAction::ClipboardScan {
                mode: ClipboardScanMode::Waystone,
                key: Key::KeyW,
                modifier: "Alt".to_string(),
            })
        );
        assert_eq!(
            configured_hotkey_action(&hotkeys, Key::KeyC, true, false),
            Some(HotkeyPressAction::ClipboardScan {
                mode: ClipboardScanMode::Item,
                key: Key::KeyC,
                modifier: "Ctrl".to_string(),
            })
        );
        assert_eq!(
            configured_hotkey_action(&hotkeys, Key::KeyD, false, true),
            Some(HotkeyPressAction::OpenTradeSearch)
        );
        assert_eq!(
            configured_hotkey_action(&hotkeys, Key::KeyW, true, true),
            None
        );
        assert_eq!(
            configured_hotkey_action(&hotkeys, Key::Tab, false, true),
            None
        );
    }
}

#[cfg(test)]
mod client_log_tail_tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn startup_tail_returns_only_the_three_latest_area_entries() {
        let path = env::temp_dir().join(format!(
            "reliquary-client-tail-{}-{}.txt",
            std::process::id(),
            now_epoch_ms()
        ));
        let mut file = std::fs::File::create(&path).expect("create temporary Client.txt");
        for index in 0..8 {
            writeln!(file, "noise before area {index}").expect("write noise");
            writeln!(
                file,
                "2026/06/13 [DEBUG Client] Generating level {} area \"MapArea{}\" with seed {}",
                70 + index,
                index,
                index
            )
            .expect("write area entry");
        }
        drop(file);

        let generating_re =
            Regex::new(r#"Generating level (\d+) area "([^"]+)""#).expect("valid regex");
        let lines = read_recent_matching_log_lines(&path, &generating_re, 3)
            .expect("read latest area entries");

        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("MapArea5"));
        assert!(lines[1].contains("MapArea6"));
        assert!(lines[2].contains("MapArea7"));

        let _ = std::fs::remove_file(path);
    }
}

#[derive(Debug, Error)]
enum WorkerError {
    #[error("failed to start global input listener: {0}")]
    InputListener(String),
    #[error("failed to read clipboard: {0}")]
    Clipboard(String),
    #[error("failed to watch Client.txt at {path}: {source}")]
    ClientLog {
        path: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

#[tauri::command]
async fn set_click_passthrough(window: tauri::Window, passthrough: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(passthrough)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn start_drag_window(window: tauri::Window) -> Result<(), String> {
    window.start_dragging().map_err(|error| error.to_string())
}

#[tauri::command]
fn exit_app(app_handle: tauri::AppHandle) -> Result<(), String> {
    app_handle.exit(0);
    Ok(())
}

#[tauri::command]
fn set_compact_mode(window: tauri::Window, compact: bool) -> Result<(), String> {
    let size = if compact {
        LogicalSize::new(COMPACT_WINDOW_WIDTH, COMPACT_WINDOW_HEIGHT)
    } else {
        LogicalSize::new(DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT)
    };

    window
        .set_size(Size::Logical(size))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn set_window_layout(window: tauri::Window, layout: String) -> Result<(), String> {
    let (width, height) = match layout.as_str() {
        "scan" => (SCAN_WINDOW_WIDTH, SCAN_WINDOW_HEIGHT),
        "trade" => (TRADE_WINDOW_WIDTH, TRADE_WINDOW_HEIGHT),
        "campaign" => (CAMPAIGN_WINDOW_WIDTH, CAMPAIGN_WINDOW_HEIGHT),
        "atlas" => (ATLAS_WINDOW_WIDTH, ATLAS_WINDOW_HEIGHT),
        "settings" => (SETTINGS_WINDOW_WIDTH, SETTINGS_WINDOW_HEIGHT),
        "temple" => (TEMPLE_WINDOW_WIDTH, TEMPLE_WINDOW_HEIGHT),
        "idle" => (IDLE_WINDOW_WIDTH, IDLE_WINDOW_HEIGHT),
        "default" => (DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT),
        "compact" => (COMPACT_WINDOW_WIDTH, COMPACT_WINDOW_HEIGHT),
        other => {
            return Err(format!("unknown window layout: {other}"));
        }
    };

    let position = snapped_window_position(&window, layout.as_str(), width, height)?;

    window
        .set_size(Size::Logical(LogicalSize::new(width, height)))
        .map_err(|error| error.to_string())?;
    window
        .set_position(Position::Logical(position))
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn set_keybinds(
    state: tauri::State<'_, SharedAppState>,
    scan_mod: String,
    scan_key: String,
    waystone_mod: String,
    waystone_key: String,
    trade_mod: String,
    trade_key: String,
) -> Result<(), String> {
    let normalized_scan_key = normalize_shortcut_key(&scan_key, 'C');
    let normalized_waystone_key = normalize_shortcut_key(&waystone_key, 'W');
    let normalized_trade_key = normalize_shortcut_key(&trade_key, 'D');
    let normalized_scan_mod = normalize_shortcut_modifier(&scan_mod, "Ctrl");
    let normalized_waystone_mod = normalize_shortcut_modifier(&waystone_mod, "Alt");
    let normalized_trade_mod = normalize_shortcut_modifier(&trade_mod, "Alt");

    let mut locked = state.lock().await;
    locked.scan_mod = normalized_scan_mod.clone();
    locked.scan_key = normalized_scan_key;
    locked.waystone_mod = normalized_waystone_mod.clone();
    locked.waystone_key = normalized_waystone_key;
    locked.trade_mod = normalized_trade_mod.clone();
    locked.trade_key = normalized_trade_key;
    std::mem::drop(locked);

    if let Ok(mut hotkeys) = HOTKEY_CONFIG.write() {
        hotkeys.scan_mod = normalized_scan_mod;
        hotkeys.scan_key = normalized_scan_key;
        hotkeys.waystone_mod = normalized_waystone_mod;
        hotkeys.waystone_key = normalized_waystone_key;
        hotkeys.trade_mod = normalized_trade_mod;
        hotkeys.trade_key = normalized_trade_key;
    }
    Ok(())
}

fn normalize_shortcut_key(value: &str, fallback: char) -> char {
    let Some(key) = value.chars().next().map(|key| key.to_ascii_uppercase()) else {
        return fallback;
    };

    if key.is_ascii_alphanumeric() {
        key
    } else {
        fallback
    }
}

fn normalize_shortcut_modifier(value: &str, fallback: &str) -> String {
    match value {
        "Ctrl" | "Alt" => value.to_string(),
        _ => fallback.to_string(),
    }
}

#[tauri::command]
fn set_scan_window_height(window: tauri::Window, content_height: f64) -> Result<(), String> {
    let monitor = window
        .current_monitor()
        .map_err(|error| error.to_string())?
        .or_else(|| window.primary_monitor().ok().flatten());

    let max_height = monitor
        .as_ref()
        .map(|monitor| {
            let scale_factor = monitor.scale_factor();
            let monitor_height = monitor.size().height as f64 / scale_factor;
            (monitor_height - SNAP_MARGIN * 2.0).max(IDLE_WINDOW_HEIGHT)
        })
        .unwrap_or(MAX_SCAN_WINDOW_HEIGHT);

    let height = if max_height < SCAN_WINDOW_HEIGHT {
        max_height
    } else {
        content_height
            .ceil()
            .clamp(SCAN_WINDOW_HEIGHT, MAX_SCAN_WINDOW_HEIGHT.min(max_height))
    };
    let position = snapped_window_position(&window, "scan", SCAN_WINDOW_WIDTH, height)?;

    window
        .set_size(Size::Logical(LogicalSize::new(SCAN_WINDOW_WIDTH, height)))
        .map_err(|error| error.to_string())?;
    window
        .set_position(Position::Logical(position))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn set_compact_window_height(window: tauri::Window, content_height: f64) -> Result<(), String> {
    let height = content_height.ceil().clamp(COMPACT_WINDOW_HEIGHT, 600.0);
    let position = snapped_window_position(&window, "compact", COMPACT_WINDOW_WIDTH, height)?;
    window
        .set_size(Size::Logical(LogicalSize::new(
            COMPACT_WINDOW_WIDTH,
            height,
        )))
        .map_err(|error| error.to_string())?;
    window
        .set_position(Position::Logical(position))
        .map_err(|error| error.to_string())
}

fn snapped_window_position(
    window: &tauri::Window,
    layout: &str,
    width: f64,
    height: f64,
) -> Result<LogicalPosition<f64>, String> {
    let monitor = window
        .current_monitor()
        .map_err(|error| error.to_string())?
        .or_else(|| window.primary_monitor().ok().flatten());

    let Some(monitor) = monitor else {
        return Ok(LogicalPosition::new(FULL_SNAP_LEFT, SNAP_MARGIN));
    };

    let scale_factor = monitor.scale_factor();
    let monitor_position = monitor.position();
    let monitor_size = monitor.size();
    let monitor_x = monitor_position.x as f64 / scale_factor;
    let monitor_y = monitor_position.y as f64 / scale_factor;
    let monitor_width = monitor_size.width as f64 / scale_factor;
    let monitor_height = monitor_size.height as f64 / scale_factor;

    let (x, y) = if layout == "compact" {
        (
            monitor_x + monitor_width - width - SNAP_MARGIN,
            monitor_y + SNAP_MARGIN,
        )
    } else {
        (
            monitor_x + FULL_SNAP_LEFT,
            monitor_y + (monitor_height * FULL_SNAP_TOP_RATIO).max(SNAP_MARGIN),
        )
    };

    Ok(LogicalPosition::new(
        x.clamp(monitor_x, monitor_x + monitor_width - width),
        y.clamp(monitor_y, monitor_y + monitor_height - height),
    ))
}

#[tauri::command]
fn show_listing_preview(
    app_handle: tauri::AppHandle,
    window: tauri::Window,
    state: tauri::State<'_, SharedAppState>,
    preview: ListingPreviewRequest,
    anchor_top: f64,
) -> Result<(), String> {
    {
        let mut locked_state = state.blocking_lock();
        locked_state.current_listing_preview = Some(preview.clone());
    }
    LISTING_PREVIEW_VISIBLE.store(true, Ordering::SeqCst);
    LISTING_PREVIEW_SHOWN_AT_MS.store(now_epoch_ms(), Ordering::SeqCst);

    let preview_window = app_handle
        .get_webview_window(LISTING_PREVIEW_WINDOW_LABEL)
        .ok_or_else(|| "listing preview window is unavailable".to_string())?;

    position_listing_preview(&window, &preview_window, anchor_top)?;
    preview_window.show().map_err(|error| error.to_string())?;
    app_handle
        .emit_to(
            LISTING_PREVIEW_WINDOW_LABEL,
            "preview://listing-updated",
            preview,
        )
        .map_err(|error| error.to_string())?;

    let app_handle_clone = app_handle.clone();
    let state_clone = state.inner().clone();
    tauri::async_runtime::spawn(async move {
        for delay_ms in [120_u64, 320_u64] {
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            let preview = {
                let locked_state = state_clone.lock().await;
                locked_state.current_listing_preview.clone()
            };
            if let Some(preview) = preview {
                let _ = app_handle_clone.emit_to(
                    LISTING_PREVIEW_WINDOW_LABEL,
                    "preview://listing-updated",
                    preview,
                );
            }
        }
    });

    Ok(())
}

#[tauri::command]
fn hide_listing_preview(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
) -> Result<(), String> {
    {
        let mut locked_state = state.blocking_lock();
        locked_state.current_listing_preview = None;
    }
    LISTING_PREVIEW_VISIBLE.store(false, Ordering::SeqCst);
    LISTING_PREVIEW_SHOWN_AT_MS.store(0, Ordering::SeqCst);

    if let Some(preview_window) = app_handle.get_webview_window(LISTING_PREVIEW_WINDOW_LABEL) {
        let _ = app_handle.emit_to(
            LISTING_PREVIEW_WINDOW_LABEL,
            "preview://listing-cleared",
            (),
        );
        preview_window.hide().map_err(|error| error.to_string())?;
    }

    Ok(())
}

#[tauri::command]
async fn get_listing_preview(
    state: tauri::State<'_, SharedAppState>,
) -> Result<Option<ListingPreviewRequest>, String> {
    Ok(state.lock().await.current_listing_preview.clone())
}

#[tauri::command]
async fn get_app_state(state: tauri::State<'_, SharedAppState>) -> Result<AppState, String> {
    Ok(state.lock().await.clone())
}

#[tauri::command]
fn get_hazard_profiles() -> Vec<hazards::HazardProfile> {
    hazards::default_hazard_profiles()
}

#[tauri::command]
async fn set_hazard_profile(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    profile_id: String,
) -> Result<(), String> {
    let normalized = profile_id.trim();
    if normalized.is_empty() {
        return Err("hazard profile cannot be empty".to_string());
    }

    let selected = hazards::profile_by_id(normalized);
    let mut pending = None;
    let mut active_map_run = None;
    let mut active_area = None;
    let profile_id = selected.id.clone();

    let persist_snapshot = {
        let mut locked_state = state.lock().await;
        locked_state.hazard_profile_id = profile_id.clone();
        locked_state.hazard_profile_user_selected = true;

        if let Some(snapshot) = locked_state.pending_waystone.as_ref() {
            let refreshed = map_context::refresh_snapshot_hazards(snapshot, &profile_id);
            locked_state.pending_waystone = Some(refreshed.clone());
            pending = Some(refreshed);
        }

        if let Some(run) = locked_state.active_map_run.as_mut() {
            if let Some(waystone) = run.waystone.as_ref() {
                let refreshed = map_context::refresh_snapshot_hazards(waystone, &profile_id);
                run.area.waystone_hazard_count = Some(refreshed.profile_hazard_summary.total());
                run.waystone = Some(refreshed);
                active_area = Some(run.area.clone());
                active_map_run = Some(run.clone());
            }
        }

        if let Some(area) = active_area.as_ref() {
            locked_state.current_area = Some(area.clone());
        }

        persisted_profile_state_from_app_state(&locked_state)
    };

    if let Err(error) = write_persisted_profile_state(&profile_state_path(), &persist_snapshot) {
        debug_log::append(
            "profile.persist.failed",
            serde_json::json!({
                "error": error,
                "path": profile_state_path().display().to_string(),
                "source": "set_hazard_profile",
            }),
        );
    }

    let _ = app_handle.emit("scan://hazard-profile-updated", selected.id.clone());

    if let Some(snapshot) = pending {
        let _ = app_handle.emit("scan://pending-waystone-updated", snapshot);
    }

    if let Some(area) = active_area {
        let _ = app_handle.emit("scan://area-updated", area);
    }

    if let Some(map_run) = active_map_run {
        let _ = app_handle.emit("scan://map-run-updated", map_run);
    }

    Ok(())
}

#[tauri::command]
async fn import_poe_ninja_build_url(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    url: String,
) -> Result<build_profile::BuildProfileImportResult, String> {
    let result = build_profile::snapshot_from_poe_ninja_url_live(&url, now_epoch_ms()).await?;
    apply_build_profile_import(&app_handle, state.inner(), result, true).await
}

#[tauri::command]
async fn import_pob_build_text(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    text: String,
) -> Result<build_profile::BuildProfileImportResult, String> {
    let result = build_profile::snapshot_from_pob_text(&text, now_epoch_ms())?;
    apply_build_profile_import(&app_handle, state.inner(), result, true).await
}

async fn apply_build_profile_import(
    app_handle: &tauri::AppHandle,
    state: &SharedAppState,
    result: build_profile::BuildProfileImportResult,
    force_recommended_profile: bool,
) -> Result<build_profile::BuildProfileImportResult, String> {
    let mut pending = None;
    let mut active_map_run = None;
    let mut active_area = None;

    let (profile_id, persist_snapshot) = {
        let mut locked_state = state.lock().await;
        let profile_id = if force_recommended_profile || !locked_state.hazard_profile_user_selected
        {
            locked_state.hazard_profile_user_selected = false;
            hazards::profile_by_id(&result.fingerprint.recommended_profile_id).id
        } else {
            hazards::profile_by_id(&locked_state.hazard_profile_id).id
        };
        locked_state.build_snapshot = Some(result.snapshot.clone());
        locked_state.build_fingerprint = Some(result.fingerprint.clone());
        locked_state.hazard_profile_id = profile_id.clone();

        if let Some(snapshot) = locked_state.pending_waystone.as_ref() {
            let refreshed = map_context::refresh_snapshot_hazards(snapshot, &profile_id);
            locked_state.pending_waystone = Some(refreshed.clone());
            pending = Some(refreshed);
        }

        if let Some(run) = locked_state.active_map_run.as_mut() {
            if let Some(waystone) = run.waystone.as_ref() {
                let refreshed = map_context::refresh_snapshot_hazards(waystone, &profile_id);
                run.area.waystone_hazard_count = Some(refreshed.profile_hazard_summary.total());
                run.waystone = Some(refreshed);
                active_area = Some(run.area.clone());
                active_map_run = Some(run.clone());
            }
        }

        if let Some(area) = active_area.as_ref() {
            locked_state.current_area = Some(area.clone());
        }

        (
            profile_id,
            persisted_profile_state_from_app_state(&locked_state),
        )
    };

    if let Err(error) = write_persisted_profile_state(&profile_state_path(), &persist_snapshot) {
        debug_log::append(
            "profile.persist.failed",
            serde_json::json!({
                "error": error,
                "path": profile_state_path().display().to_string(),
                "source": "apply_build_profile_import",
            }),
        );
    }

    let _ = app_handle.emit("scan://build-profile-updated", result.clone());
    let _ = app_handle.emit("scan://hazard-profile-updated", profile_id);

    if let Some(snapshot) = pending {
        let _ = app_handle.emit("scan://pending-waystone-updated", snapshot);
    }

    if let Some(area) = active_area {
        let _ = app_handle.emit("scan://area-updated", area);
    }

    if let Some(map_run) = active_map_run {
        let _ = app_handle.emit("scan://map-run-updated", map_run);
    }

    Ok(result)
}

#[tauri::command]
async fn clear_pending_waystone(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
) -> Result<(), String> {
    let had_pending = {
        let mut locked_state = state.lock().await;
        locked_state.pending_waystone.take().is_some()
    };

    if had_pending {
        let _ = app_handle.emit("scan://pending-waystone-cleared", ());
        emit_worker_status(
            &app_handle,
            "map-context",
            "armed waystone cleared".to_string(),
        );
    }

    Ok(())
}

#[tauri::command]
async fn request_map_overlay_ocr(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
) -> Result<(), String> {
    process_map_overlay_ocr(app_handle, state.inner().clone()).await;
    Ok(())
}

#[tauri::command]
async fn set_trade_league(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    league: String,
) -> Result<(), String> {
    let normalized = league.trim();
    if normalized.is_empty() {
        return Err("league cannot be empty".to_string());
    }

    let (scanned_item, category_id, selected_currency, selected_price_option, active_filters) = {
        let mut locked_state = state.lock().await;
        locked_state.trade_league = normalized.to_string();
        locked_state.trade_league_locked = true;
        locked_state.price_check_continuation = None;
        locked_state.price_check_fetch_in_flight = false;
        let updated_item = locked_state.scanned_item.clone().map(|mut item| {
            item.trade_url = trade_search::marketplace_url_for_item(&item, Some(normalized)).ok();
            item
        });
        locked_state.scanned_item = updated_item.clone();
        (
            updated_item,
            locked_state.exchange_tab.selected_category_id.clone(),
            locked_state.price_currency.clone(),
            locked_state.price_option.clone(),
            locked_state.active_price_filters.clone(),
        )
    };

    if let Some(item) = scanned_item {
        if item.is_exchange {
            spawn_exchange_item_worker(
                app_handle,
                state.inner().clone(),
                item,
                normalized.to_string(),
            );
        } else {
            spawn_price_check_worker(
                app_handle,
                state.inner().clone(),
                item,
                normalized.to_string(),
                selected_currency,
                selected_price_option,
                active_filters,
            );
        }
    } else if !category_id.is_empty() {
        spawn_exchange_category_worker(
            app_handle,
            state.inner().clone(),
            normalized.to_string(),
            category_id,
            false,
        );
    }

    Ok(())
}

#[tauri::command]
async fn set_price_currency(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    currency: String,
) -> Result<(), String> {
    let normalized = currency.trim();
    if normalized.is_empty() {
        return Err("price currency cannot be empty".to_string());
    }

    let (item, league, selected_currency, selected_price_option, active_filters) = {
        let mut locked_state = state.lock().await;
        locked_state.price_currency = normalized.to_string();
        locked_state.price_check_continuation = None;
        locked_state.price_check_fetch_in_flight = false;
        (
            locked_state.scanned_item.clone(),
            locked_state.trade_league.clone(),
            locked_state.price_currency.clone(),
            locked_state.price_option.clone(),
            locked_state.active_price_filters.clone(),
        )
    };

    if let Some(item) = item {
        if item.is_exchange {
            spawn_exchange_item_worker(app_handle, state.inner().clone(), item, league);
        } else {
            spawn_price_check_worker(
                app_handle,
                state.inner().clone(),
                item,
                league,
                selected_currency,
                selected_price_option,
                active_filters,
            );
        }
    }

    Ok(())
}

#[tauri::command]
async fn set_price_option(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    price_option: String,
) -> Result<(), String> {
    let normalized = price_option.trim();
    if normalized.is_empty() {
        return Err("price option cannot be empty".to_string());
    }

    let (item, league, selected_currency, selected_price_option, active_filters) = {
        let mut locked_state = state.lock().await;
        locked_state.price_option = normalized.to_string();
        locked_state.price_check_continuation = None;
        locked_state.price_check_fetch_in_flight = false;
        (
            locked_state.scanned_item.clone(),
            locked_state.trade_league.clone(),
            locked_state.price_currency.clone(),
            locked_state.price_option.clone(),
            locked_state.active_price_filters.clone(),
        )
    };

    if let Some(item) = item {
        if item.is_exchange {
            spawn_exchange_item_worker(app_handle, state.inner().clone(), item, league);
        } else {
            spawn_price_check_worker(
                app_handle,
                state.inner().clone(),
                item,
                league,
                selected_currency,
                selected_price_option,
                active_filters,
            );
        }
    }

    Ok(())
}

#[tauri::command]
async fn set_active_price_filters(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    filters: Vec<ActivePriceFilter>,
) -> Result<(), String> {
    let (item, league, selected_currency, selected_price_option, active_filters) = {
        let mut locked_state = state.lock().await;
        locked_state.active_price_filters = filters;
        locked_state.price_check_continuation = None;
        locked_state.price_check_fetch_in_flight = false;
        (
            locked_state.scanned_item.clone(),
            locked_state.trade_league.clone(),
            locked_state.price_currency.clone(),
            locked_state.price_option.clone(),
            locked_state.active_price_filters.clone(),
        )
    };

    if let Some(item) = item {
        spawn_price_check_worker(
            app_handle,
            state.inner().clone(),
            item,
            league,
            selected_currency,
            selected_price_option,
            active_filters,
        );
    }

    Ok(())
}

#[tauri::command]
async fn load_more_price_check_results(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
) -> Result<(), String> {
    let shared_state = state.inner().clone();
    let continuation = {
        let mut locked_state = shared_state.lock().await;
        if locked_state.price_check_fetch_in_flight {
            return Ok(());
        }
        let Some(continuation) = locked_state.price_check_continuation.clone() else {
            return Ok(());
        };
        locked_state.price_check_fetch_in_flight = true;
        continuation
    };

    tauri::async_runtime::spawn(async move {
        let request_key = continuation.request_key.clone();
        let result = price_check::load_more_price_check_results(continuation).await;

        let maybe_emit = {
            let mut locked_state = shared_state.lock().await;
            locked_state.price_check_fetch_in_flight = false;

            match result {
                Ok(outcome) => {
                    if locked_state
                        .price_check_continuation
                        .as_ref()
                        .map(|current| current.request_key.as_str())
                        != Some(request_key.as_str())
                    {
                        None
                    } else if let Some(current_price_check) = locked_state.price_check.clone() {
                        let mut updated = current_price_check;
                        updated
                            .listings
                            .extend(outcome.price_check.listings.clone());
                        updated.rate_limit = outcome.price_check.rate_limit.clone();
                        updated.status = format!(
                            "Matched {} listings",
                            updated.matched.max(updated.listings.len())
                        );
                        locked_state.price_check = Some(updated.clone());
                        locked_state.price_check_continuation = outcome.continuation.clone();

                        let cache_outcome = price_check::PriceCheckOutcome {
                            price_check: updated.clone(),
                            continuation: outcome.continuation,
                        };
                        Some((updated, cache_outcome))
                    } else {
                        locked_state.price_check_continuation = outcome.continuation;
                        None
                    }
                }
                Err(error) => {
                    if let Some(current_price_check) = locked_state.price_check.clone() {
                        let mut updated = current_price_check;
                        updated.status = error.clone();
                        if updated.listings.is_empty() {
                            updated.error = Some(error.clone());
                        }
                        locked_state.price_check = Some(updated.clone());
                        drop(locked_state);
                        let _ = app_handle.emit("scan://price-check-updated", updated);
                        return;
                    }
                    None
                }
            }
        };

        if let Some((updated, cache_outcome)) = maybe_emit {
            price_check::refresh_cached_price_check(&request_key, &cache_outcome).await;
            let _ = app_handle.emit("scan://price-check-updated", updated);
        }
    });

    Ok(())
}

#[tauri::command]
async fn open_last_trade_search(state: tauri::State<'_, SharedAppState>) -> Result<(), String> {
    let (filtered_source_url, scanned_item, league) = {
        let locked_state = state.lock().await;
        (
            locked_state
                .price_check
                .as_ref()
                .and_then(|price_check| price_check.source_url.clone()),
            locked_state.scanned_item.clone(),
            locked_state.trade_league.clone(),
        )
    };

    if let Some(url) = filtered_source_url
        .filter(|url| url.contains("/trade2/search/poe2/") && !url.contains("?q="))
    {
        return webbrowser::open(&url)
            .map(|_| ())
            .map_err(|error| error.to_string());
    }

    match scanned_item {
        Some(item) => trade_search::open_marketplace_handoff(&item, Some(&league)),
        None => Err("no scanned item trade URL is available yet".to_string()),
    }
}

#[tauri::command]
async fn set_exchange_category(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
    category_id: String,
) -> Result<(), String> {
    let normalized = category_id.trim();
    if normalized.is_empty() {
        return Err("exchange category cannot be empty".to_string());
    }

    let league = {
        let mut locked_state = state.lock().await;
        locked_state.exchange_tab.selected_category_id = normalized.to_string();
        locked_state.trade_league.clone()
    };

    spawn_exchange_category_worker(
        app_handle,
        state.inner().clone(),
        league,
        normalized.to_string(),
        false,
    );

    Ok(())
}

#[tauri::command]
async fn refresh_exchange_category(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, SharedAppState>,
) -> Result<(), String> {
    let (league, category_id) = {
        let locked_state = state.lock().await;
        (
            locked_state.trade_league.clone(),
            locked_state.exchange_tab.selected_category_id.clone(),
        )
    };

    spawn_exchange_category_worker(app_handle, state.inner().clone(), league, category_id, true);
    Ok(())
}

#[tauri::command]
fn invite_buyer(buyer_name: String) -> Result<(), String> {
    macros::send_invite_macro(&buyer_name)
}

#[tauri::command]
fn trade_with_buyer(buyer_name: String) -> Result<(), String> {
    macros::send_trade_macro(&buyer_name)
}

#[tauri::command]
fn kick_buyer(buyer_name: String) -> Result<(), String> {
    macros::send_kick_macro(&buyer_name)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let parsed = url::Url::parse(&url).map_err(|_| "invalid external URL".to_string())?;
    let host = parsed
        .host_str()
        .ok_or_else(|| "external URL must include a host".to_string())?;
    let allowed_host = matches!(
        host,
        "pathofexile.com"
            | "www.pathofexile.com"
            | "poe.ninja"
            | "www.poe.ninja"
            | "assets.poe.ninja"
            | "poe2db.tw"
            | "cdn.poe2db.tw"
            | "repoe-fork.github.io"
            | "web.poecdn.com"
    );
    if parsed.scheme() != "https" || !allowed_host {
        return Err("external URL is not in Reliquary's trusted source allowlist".to_string());
    }

    webbrowser::open(&url)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn debug_log_path() -> String {
    debug_log::path().display().to_string()
}

fn current_discord_presence_payload(state: &AppState) -> Option<discord_presence::PresencePayload> {
    let context = discord_presence::context_from_sources(
        state.build_snapshot.as_ref(),
        state.current_area.as_ref(),
        state.active_map_run.as_ref(),
    );
    discord_presence::build_presence_payload(&context)
}

#[tauri::command]
fn get_discord_presence_status(
    service: tauri::State<'_, discord_presence::DiscordPresenceService>,
) -> discord_presence::DiscordPresenceStatus {
    service.status()
}

#[tauri::command]
async fn set_discord_presence_enabled(
    enabled: bool,
    state: tauri::State<'_, SharedAppState>,
    service: tauri::State<'_, discord_presence::DiscordPresenceService>,
) -> Result<discord_presence::DiscordPresenceStatus, String> {
    service.set_enabled(enabled);
    let payload = {
        let locked_state = state.lock().await;
        current_discord_presence_payload(&locked_state)
    };
    service.update(payload);
    Ok(service.status())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if !POE_RUNTIME_ACTIVE.load(Ordering::SeqCst) {
                return;
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .manage(Arc::new(Mutex::new(AppState::new())) as SharedAppState)
        .manage(discord_presence::DiscordPresenceService::new())
        .invoke_handler(tauri::generate_handler![
            invite_buyer,
            get_app_state,
            get_hazard_profiles,
            get_discord_presence_status,
            get_listing_preview,
            debug_log_path,
            hide_listing_preview,
            kick_buyer,
            load_more_price_check_results,
            exit_app,
            open_last_trade_search,
            open_external_url,
            refresh_exchange_category,
            set_price_currency,
            set_price_option,
            set_active_price_filters,
            set_exchange_category,
            set_hazard_profile,
            import_poe_ninja_build_url,
            import_pob_build_text,
            clear_pending_waystone,
            request_map_overlay_ocr,
            set_trade_league,
            set_compact_mode,
            set_window_layout,
            set_keybinds,
            set_compact_window_height,
            set_scan_window_height,
            set_click_passthrough,
            set_discord_presence_enabled,
            show_listing_preview,
            start_drag_window,
            trade_with_buyer,
        ])
        .setup(|app| {
            let window = app.get_webview_window("main").ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "main window was not created")
            })?;
            window.set_always_on_top(true)?;
            window.set_ignore_cursor_events(false)?;
            create_listing_preview_window(app)?;

            let show = MenuItemBuilder::with_id("show", "Show").build(app)?;
            let hide = MenuItemBuilder::with_id("hide", "Hide").build(app)?;
            let quit = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&show, &hide, &quit])
                .build()?;
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Reliquary")
                .menu(&menu)
                .on_menu_event(|app, event| {
                    let window = match app.get_webview_window("main") {
                        Some(w) => w,
                        None => return,
                    };
                    match event.id.as_ref() {
                        "show" if POE_RUNTIME_ACTIVE.load(Ordering::SeqCst) => {
                            let _ = window.show();
                        }
                        "show" => {}
                        "hide" => {
                            let _ = window.hide();
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let window = match tray.app_handle().get_webview_window("main") {
                            Some(w) => w,
                            None => return,
                        };
                        if window.is_visible().unwrap_or(false) {
                            let _ = window.hide();
                        } else {
                            let _ = window.show();
                        }
                    }
                })
                .build(app)?;

            let state = app.state::<SharedAppState>().inner().clone();
            let app_handle = app.handle().clone();

            {
                let mut locked_state = state.blocking_lock();
                load_profile_state_into(&mut locked_state);
            }

            spawn_trade_league_worker(app_handle.clone(), state.clone());
            spawn_build_profile_refresh_worker(app_handle.clone(), state.clone());
            spawn_discord_presence_sync_worker(app_handle.clone(), state.clone());
            spawn_global_input_worker(app_handle.clone(), state.clone());
            spawn_window_attachment_worker(app_handle.clone());
            spawn_poe_process_lifecycle_worker(app_handle.clone());

            let world_area_status = init_world_areas();
            {
                let mut locked_state = state.blocking_lock();
                locked_state.world_area_status = world_area_status;
            }
            spawn_client_log_worker(app_handle, state);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run Reliquary Tauri application");
}

fn spawn_global_input_worker(app_handle: tauri::AppHandle, state: SharedAppState) {
    tauri::async_runtime::spawn(async move {
        let (input_tx, mut input_rx) = mpsc::unbounded_channel::<InputAction>();
        let listener_handle = app_handle.clone();

        if let Err(error) = start_rdev_listener(input_tx.clone(), state.clone()) {
            emit_worker_error(&listener_handle, WorkerError::InputListener(error));
            return;
        }

        emit_worker_status(
            &listener_handle,
            "input",
            "PoE 2 hotkeys armed: item metadata, waystone metadata, trade".to_string(),
        );

        while let Some(action) = input_rx.recv().await {
            match action {
                InputAction::TriggerClipboardScan {
                    mode,
                    key,
                    modifier,
                } => {
                    let input_tx = input_tx.clone();
                    tauri::async_runtime::spawn_blocking(move || {
                        if let Some(raw_text) = capture_clipboard_for_scan(key, &modifier) {
                            let _ = input_tx.send(InputAction::ClipboardScan { raw_text, mode });
                        }
                    });
                }
                InputAction::ClipboardScan { raw_text, mode } => {
                    if !looks_like_poe_item_buffer(&raw_text) {
                        debug_log::append(
                            "clipboard_scan.ignored",
                            serde_json::json!({
                                "reason": "clipboard did not look like a copied PoE item",
                                "preview": raw_text.lines().next().unwrap_or("").chars().take(160).collect::<String>(),
                            }),
                        );
                        emit_worker_status(
                            &app_handle,
                            "input",
                            "ignored clipboard text because it was not a copied PoE item"
                                .to_string(),
                        );
                        continue;
                    }

                    let league = {
                        let locked_state = state.lock().await;
                        locked_state.trade_league.clone()
                    };
                    let scanned_item = item_from_clipboard(raw_text, Some(&league));

                    match mode {
                        ClipboardScanMode::Waystone => {
                            let pending_waystone = {
                                let mut locked_state = state.lock().await;
                                let pending = map_context::snapshot_from_item(
                                    &scanned_item,
                                    now_epoch_ms(),
                                    &locked_state.hazard_profile_id,
                                );

                                if pending.is_some() {
                                    locked_state.pending_waystone = pending.clone();
                                }

                                pending
                            };

                            if let Some(snapshot) = pending_waystone {
                                let _ =
                                    app_handle.emit("scan://pending-waystone-updated", snapshot);
                                emit_worker_status(
                                    &app_handle,
                                    "map-context",
                                    "waystone metadata armed for the next map".to_string(),
                                );
                            } else {
                                emit_worker_status(
                                    &app_handle,
                                    "map-context",
                                    "ignored waystone metadata hotkey because the copied item was not a waystone".to_string(),
                                );
                            }
                        }
                        ClipboardScanMode::Item => {
                            {
                                let mut locked_state = state.lock().await;
                                locked_state.active_price_filters.clear();
                                locked_state.scanned_item = Some(scanned_item.clone());
                                locked_state.price_check =
                                    Some(price_check::loading(&scanned_item));
                                locked_state.price_check_continuation = None;
                                locked_state.price_check_fetch_in_flight = false;
                                locked_state.exchange_tab =
                                    exchange::loading_tab_state_for_item(&scanned_item).into();
                            }

                            if is_waystone_like(&scanned_item) {
                                emit_worker_status(
                                    &app_handle,
                                    "map-context",
                                    "item metadata scanned; use the waystone metadata hotkey to arm Atlas".to_string(),
                                );
                            }

                            if let Err(error) = app_handle.emit("scan://item-updated", scanned_item)
                            {
                                emit_worker_status(
                                    &app_handle,
                                    "input",
                                    format!("failed to emit scanned item update: {error}"),
                                );
                            }

                            let checked_item = {
                                let locked_state = state.lock().await;
                                locked_state.scanned_item.clone()
                            };

                            if let Some(item) = checked_item {
                                if item.is_exchange {
                                    spawn_exchange_item_worker(
                                        app_handle.clone(),
                                        state.clone(),
                                        item,
                                        league,
                                    );
                                }
                            }
                        }
                    }
                }
                InputAction::OpenTradeSearch => {
                    let scanned_item = {
                        let locked_state = state.lock().await;
                        locked_state.scanned_item.clone()
                    };

                    if let Some(item) = scanned_item {
                        let league = {
                            let locked_state = state.lock().await;
                            locked_state.trade_league.clone()
                        };
                        if let Err(error) =
                            trade_search::open_marketplace_handoff(&item, Some(&league))
                        {
                            emit_worker_status(
                                &app_handle,
                                "input",
                                format!("failed to open marketplace handoff: {error}"),
                            );
                        }
                    } else {
                        emit_worker_status(
                            &app_handle,
                            "input",
                            "scan an item before opening trade search".to_string(),
                        );
                    }
                }
                InputAction::ReadMapOverlayOcr => {
                    process_map_overlay_ocr(app_handle.clone(), state.clone()).await;
                }
                InputAction::DismissListingPreview => {
                    let shown_at = LISTING_PREVIEW_SHOWN_AT_MS.load(Ordering::SeqCst);
                    let age_ms = now_epoch_ms().saturating_sub(shown_at);
                    if shown_at > 0 && age_ms < 250 {
                        continue;
                    }

                    {
                        let mut locked_state = state.lock().await;
                        locked_state.current_listing_preview = None;
                    }
                    LISTING_PREVIEW_VISIBLE.store(false, Ordering::SeqCst);
                    LISTING_PREVIEW_SHOWN_AT_MS.store(0, Ordering::SeqCst);

                    if let Some(preview_window) =
                        app_handle.get_webview_window(LISTING_PREVIEW_WINDOW_LABEL)
                    {
                        let _ = app_handle.emit_to(
                            LISTING_PREVIEW_WINDOW_LABEL,
                            "preview://listing-cleared",
                            (),
                        );
                        let _ = preview_window.hide();
                    }
                }
            }
        }
    });
}

async fn process_map_overlay_ocr(app_handle: tauri::AppHandle, state: SharedAppState) {
    let now = now_epoch_ms();
    let pending_run = {
        let mut locked_state = state.lock().await;
        if now.saturating_sub(locked_state.last_map_ocr_attempt_epoch_ms) < MAP_OCR_COOLDOWN_MS {
            emit_worker_status(
                &app_handle,
                "map-ocr",
                "Tab OCR ignored during cooldown".to_string(),
            );
            return;
        }
        locked_state.last_map_ocr_attempt_epoch_ms = now;

        let Some(run) = locked_state.active_map_run.as_mut() else {
            emit_worker_status(
                &app_handle,
                "map-ocr",
                "Tab OCR ignored because no active map run is detected".to_string(),
            );
            return;
        };

        if run.area.area_type != "map" {
            emit_worker_status(
                &app_handle,
                "map-ocr",
                "Tab OCR ignored outside generated maps".to_string(),
            );
            return;
        }

        if run.waystone.is_some() || matches!(run.confidence, map_context::MapRunConfidence::Armed)
        {
            emit_worker_status(
                &app_handle,
                "map-ocr",
                "Tab OCR skipped because this run already has an armed waystone".to_string(),
            );
            return;
        }

        if run
            .ocr_evidence
            .as_ref()
            .map(|evidence| {
                matches!(
                    evidence.state,
                    map_context::MapOcrEvidenceState::Confirmed
                        | map_context::MapOcrEvidenceState::Locked
                )
            })
            .unwrap_or(false)
        {
            emit_worker_status(
                &app_handle,
                "map-ocr",
                "Tab OCR locked for this map; enter a new map to reset".to_string(),
            );
            return;
        }

        run.ocr_evidence = Some(map_context::MapOcrEvidence {
            state: map_context::MapOcrEvidenceState::Pending,
            normalized_mods: Vec::new(),
            raw_lines: Vec::new(),
            summary: None,
            confidence_score: None,
            reason: Some("reading the Tab overlay".to_string()),
            captured_at_epoch_ms: now,
        });
        run.clone()
    };

    let _ = app_handle.emit("scan://map-run-updated", pending_run.clone());

    let Some(rect) = active_poe2_overlay_capture_rect() else {
        finish_map_overlay_ocr(
            &app_handle,
            &state,
            pending_run.started_at_epoch_ms,
            map_context::MapOcrEvidence {
                state: map_context::MapOcrEvidenceState::Partial,
                normalized_mods: Vec::new(),
                raw_lines: Vec::new(),
                summary: None,
                confidence_score: Some(0.0),
                reason: Some("could not locate the active PoE2 window for OCR capture".to_string()),
                captured_at_epoch_ms: now,
            },
        )
        .await;
        return;
    };

    emit_worker_status(
        &app_handle,
        "map-ocr",
        format!(
            "reading Tab overlay modifiers from x={} y={} w={} h={}",
            rect.left, rect.top, rect.width, rect.height
        ),
    );

    let evidence =
        tauri::async_runtime::spawn_blocking(move || map_ocr::read_overlay_mods(rect, now))
            .await
            .unwrap_or_else(|error| map_context::MapOcrEvidence {
                state: map_context::MapOcrEvidenceState::Partial,
                normalized_mods: Vec::new(),
                raw_lines: Vec::new(),
                summary: None,
                confidence_score: Some(0.0),
                reason: Some(format!("OCR worker failed: {error}")),
                captured_at_epoch_ms: now,
            });

    finish_map_overlay_ocr(
        &app_handle,
        &state,
        pending_run.started_at_epoch_ms,
        evidence,
    )
    .await;
}

async fn finish_map_overlay_ocr(
    app_handle: &tauri::AppHandle,
    state: &SharedAppState,
    started_at_epoch_ms: u64,
    evidence: map_context::MapOcrEvidence,
) {
    let updated_run = {
        let mut locked_state = state.lock().await;
        let Some(run) = locked_state.active_map_run.as_mut() else {
            return;
        };
        if run.started_at_epoch_ms != started_at_epoch_ms || run.waystone.is_some() {
            return;
        }

        run.confidence = match evidence.state {
            map_context::MapOcrEvidenceState::Confirmed
            | map_context::MapOcrEvidenceState::Locked => {
                map_context::MapRunConfidence::OcrConfirmed
            }
            map_context::MapOcrEvidenceState::Partial
            | map_context::MapOcrEvidenceState::Pending => {
                map_context::MapRunConfidence::OcrPartial
            }
            map_context::MapOcrEvidenceState::None => map_context::MapRunConfidence::AreaOnly,
        };
        run.ocr_evidence = Some(evidence.clone());
        run.clone()
    };

    debug_log::append(
        "map_ocr.evidence",
        serde_json::json!({
            "state": evidence.state.clone(),
            "confidence_score": evidence.confidence_score,
            "normalized_count": evidence.normalized_mods.len(),
            "raw_count": evidence.raw_lines.len(),
            "normalized_mods": &evidence.normalized_mods,
            "raw_lines": &evidence.raw_lines,
            "reason": &evidence.reason,
            "captured_at_epoch_ms": evidence.captured_at_epoch_ms,
            "area": {
                "name": &updated_run.area.name,
                "level": updated_run.area.area_level,
                "area_type": &updated_run.area.area_type,
                "boss": &updated_run.area.boss,
            }
        }),
    );

    let status = match evidence.state {
        map_context::MapOcrEvidenceState::Confirmed => format!(
            "Tab OCR confirmed {} map modifiers",
            evidence.normalized_mods.len()
        ),
        map_context::MapOcrEvidenceState::Partial => format!(
            "Tab OCR partial: {} map-like modifiers found",
            evidence.normalized_mods.len()
        ),
        map_context::MapOcrEvidenceState::None => "Tab OCR found no map modifiers".to_string(),
        map_context::MapOcrEvidenceState::Pending => "Tab OCR still pending".to_string(),
        map_context::MapOcrEvidenceState::Locked => "Tab OCR locked".to_string(),
    };
    emit_worker_status(app_handle, "map-ocr", status);
    let _ = app_handle.emit("scan://map-run-updated", updated_run);
}

fn spawn_window_attachment_worker(app_handle: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last_visible = None;

        loop {
            if !POE_RUNTIME_ACTIVE.load(Ordering::SeqCst) {
                if last_visible != Some(false) {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.hide();
                    }
                    last_visible = Some(false);
                }
                tokio::time::sleep(POE_PROCESS_DORMANT_POLL_INTERVAL).await;
                continue;
            }

            let should_show = active_window_allows_overlay_visibility();

            if last_visible != Some(should_show) {
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = if should_show {
                        window.show()
                    } else {
                        window.hide()
                    };
                }
                last_visible = Some(should_show);
            }

            tokio::time::sleep(Duration::from_millis(180)).await;
        }
    });
}

fn spawn_poe_process_lifecycle_worker(app_handle: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let state = app_handle.state::<SharedAppState>().inner().clone();
        let mut lifecycle_state = PoeLifecycleState::Waiting;
        let mut consecutive_misses = 0;

        loop {
            let is_running = poe_process_running_for_lifecycle();
            if let Some(action) =
                advance_poe_lifecycle(&mut lifecycle_state, &mut consecutive_misses, is_running)
            {
                match action {
                    PoeLifecycleAction::Suspend => {
                        POE_RUNTIME_ACTIVE.store(false, Ordering::SeqCst);
                        {
                            let mut locked_state = state.lock().await;
                            locked_state.current_listing_preview = None;
                        }
                        LISTING_PREVIEW_VISIBLE.store(false, Ordering::SeqCst);
                        LISTING_PREVIEW_SHOWN_AT_MS.store(0, Ordering::SeqCst);

                        if let Some(preview_window) =
                            app_handle.get_webview_window(LISTING_PREVIEW_WINDOW_LABEL)
                        {
                            let _ = app_handle.emit_to(
                                LISTING_PREVIEW_WINDOW_LABEL,
                                "preview://listing-cleared",
                                (),
                            );
                            let _ = preview_window.hide();
                        }
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.hide();
                        }

                        let service =
                            app_handle.state::<discord_presence::DiscordPresenceService>();
                        service.set_runtime_active(false);
                        emit_worker_status(
                            &app_handle,
                            "lifecycle",
                            "Path of Exile 2 is not running; Reliquary is suspended in the system tray"
                                .to_string(),
                        );
                    }
                    PoeLifecycleAction::Resume => {
                        POE_RUNTIME_ACTIVE.store(true, Ordering::SeqCst);
                        let service =
                            app_handle.state::<discord_presence::DiscordPresenceService>();
                        service.set_runtime_active(true);

                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.set_always_on_top(true);
                            let _ = window.unminimize();
                            let _ = window.show();
                        }
                        emit_worker_status(
                            &app_handle,
                            "lifecycle",
                            "Path of Exile 2 detected; Reliquary resumed".to_string(),
                        );
                    }
                }
            }

            let interval = if lifecycle_state == PoeLifecycleState::Active {
                POE_PROCESS_ACTIVE_POLL_INTERVAL
            } else {
                POE_PROCESS_DORMANT_POLL_INTERVAL
            };
            tokio::time::sleep(interval).await;
        }
    });
}

fn spawn_trade_league_worker(app_handle: tauri::AppHandle, state: SharedAppState) {
    tauri::async_runtime::spawn(async move {
        loop {
            refresh_league_sources(&app_handle, &state).await;
            tokio::time::sleep(LEAGUE_REFRESH_INTERVAL).await;
        }
    });
}

fn spawn_build_profile_refresh_worker(app_handle: tauri::AppHandle, state: SharedAppState) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(BUILD_PROFILE_REFRESH_INTERVAL).await;
            refresh_current_build_profile(&app_handle, &state).await;
        }
    });
}

fn spawn_discord_presence_sync_worker(app_handle: tauri::AppHandle, state: SharedAppState) {
    tauri::async_runtime::spawn(async move {
        let mut last_payload: Option<Option<discord_presence::PresencePayload>> = None;
        let mut last_status: Option<discord_presence::DiscordPresenceStatus> = None;

        loop {
            let payload = {
                let locked_state = state.lock().await;
                current_discord_presence_payload(&locked_state)
            };
            let service = app_handle.state::<discord_presence::DiscordPresenceService>();

            if last_payload.as_ref() != Some(&payload) {
                service.update(payload.clone());
                last_payload = Some(payload);
            }

            let status = service.status();
            if last_status.as_ref() != Some(&status) {
                let _ = app_handle.emit("scan://discord-presence-status", &status);
                last_status = Some(status);
            }

            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

async fn refresh_current_build_profile(app_handle: &tauri::AppHandle, state: &SharedAppState) {
    let source_url = {
        let locked_state = state.lock().await;
        locked_state
            .build_snapshot
            .as_ref()
            .filter(|snapshot| {
                matches!(
                    snapshot.source,
                    build_profile::BuildSnapshotSource::PoeNinjaCharacterUrl
                )
            })
            .and_then(|snapshot| snapshot.source_url.clone())
    };

    let Some(source_url) = source_url else {
        return;
    };

    match build_profile::snapshot_from_poe_ninja_url_live(&source_url, now_epoch_ms()).await {
        Ok(result) => {
            if let Err(error) = apply_build_profile_import(app_handle, state, result, false).await {
                emit_worker_status(
                    app_handle,
                    "build-profile",
                    format!("failed to apply refreshed PoE.ninja profile: {error}"),
                );
            } else {
                emit_worker_status(
                    app_handle,
                    "build-profile",
                    format!(
                        "PoE.ninja character profile refreshed; listening every {} minutes",
                        BUILD_PROFILE_REFRESH_INTERVAL.as_secs() / 60
                    ),
                );
            }
        }
        Err(error) => emit_worker_status(
            app_handle,
            "build-profile",
            format!("failed to refresh PoE.ninja character profile: {error}"),
        ),
    }
}

async fn refresh_league_sources(app_handle: &tauri::AppHandle, state: &SharedAppState) {
    let (trade_result, data_result, catalog_result, snapshot_result) = tokio::join!(
        price_check::fetch_trade_leagues(),
        source_truth::fetch_poe2db_leagues(),
        source_truth::fetch_league_catalog(),
        source_truth::refresh_poe2db_data_snapshot(false)
    );

    let mut trade_count = None;
    let mut data_count = None;
    let mut catalog_count = None;
    let mut refresh_exchange_after_league_change = None;

    match trade_result {
        Ok(leagues) => {
            trade_count = Some(leagues.len());
            let selected = preferred_trade_league(&leagues);
            let data_leagues = {
                let locked_state = state.lock().await;
                mark_trade_enabled(locked_state.data_leagues.clone(), &leagues)
            };

            {
                let mut locked_state = state.lock().await;
                let previous_league = locked_state.trade_league.clone();
                locked_state.trade_leagues = leagues.clone();
                locked_state.data_leagues = data_leagues.clone();
                if !locked_state.trade_league_locked {
                    locked_state.trade_league = selected;
                }
                if previous_league != locked_state.trade_league
                    && locked_state.scanned_item.is_none()
                    && !locked_state.exchange_tab.selected_category_id.is_empty()
                {
                    refresh_exchange_after_league_change = Some((
                        locked_state.trade_league.clone(),
                        locked_state.exchange_tab.selected_category_id.clone(),
                    ));
                }
            }

            let _ = app_handle.emit("scan://trade-leagues-updated", leagues);
            let _ = app_handle.emit("scan://data-leagues-updated", data_leagues);
            let league = {
                let locked_state = state.lock().await;
                locked_state.trade_league.clone()
            };
            let _ = app_handle.emit("scan://trade-league-updated", league);
            if let Some((league, category_id)) = refresh_exchange_after_league_change.take() {
                spawn_exchange_category_worker(
                    app_handle.clone(),
                    state.clone(),
                    league,
                    category_id,
                    false,
                );
            }
        }
        Err(error) => emit_worker_status(
            app_handle,
            "league",
            format!("failed to load official trade leagues: {error}"),
        ),
    }

    match data_result {
        Ok(data_leagues) => {
            data_count = Some(data_leagues.len());
            let trade_leagues = {
                let locked_state = state.lock().await;
                locked_state.trade_leagues.clone()
            };
            let data_leagues = mark_trade_enabled(data_leagues, &trade_leagues);

            {
                let mut locked_state = state.lock().await;
                locked_state.data_leagues = data_leagues.clone();
            }

            let _ = app_handle.emit("scan://data-leagues-updated", data_leagues);
        }
        Err(error) => emit_worker_status(
            app_handle,
            "league",
            format!("failed to load PoE2DB data leagues: {error}"),
        ),
    }

    match catalog_result {
        Ok(catalog) => {
            catalog_count = Some(catalog.len());
            {
                let mut locked_state = state.lock().await;
                locked_state.league_catalog = catalog.clone();
            }
            let _ = app_handle.emit("scan://league-catalog-updated", catalog);
        }
        Err(error) => emit_worker_status(
            app_handle,
            "league",
            format!("failed to build merged league catalog: {error}"),
        ),
    }

    match snapshot_result {
        Ok(snapshot) => {
            {
                let mut locked_state = state.lock().await;
                locked_state.source_truth_snapshot = Some(snapshot.clone());
            }
            let _ = app_handle.emit("scan://source-truth-updated", snapshot);
        }
        Err(error) => emit_worker_status(
            app_handle,
            "source-truth",
            format!("failed to refresh PoE2DB source-truth cache: {error}"),
        ),
    }

    if trade_count.is_some() || data_count.is_some() || catalog_count.is_some() {
        emit_worker_status(
            app_handle,
            "league",
            format!(
                "league feeds refreshed: {} trade, {} PoE2DB data, {} merged; listening every {} minutes",
                trade_count
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "?".to_string()),
                data_count
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "?".to_string()),
                catalog_count
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "?".to_string()),
                LEAGUE_REFRESH_INTERVAL.as_secs() / 60
            ),
        );
    }
}

fn preferred_trade_league(leagues: &[TradeLeague]) -> String {
    leagues
        .iter()
        .find(|league| !league.id.starts_with("HC ") && league.id != "Standard")
        .or_else(|| leagues.iter().find(|league| league.id == "Standard"))
        .or_else(|| leagues.first())
        .map(|league| league.id.clone())
        .unwrap_or_else(|| "Standard".to_string())
}

fn mark_trade_enabled(
    data_leagues: Vec<DataLeague>,
    trade_leagues: &[TradeLeague],
) -> Vec<DataLeague> {
    data_leagues
        .into_iter()
        .map(|mut data_league| {
            data_league.trade_enabled = trade_leagues.iter().any(|trade_league| {
                league_names_overlap(&data_league.name, &trade_league.id)
                    || data_league
                        .expansion
                        .as_deref()
                        .map(|expansion| league_names_overlap(expansion, &trade_league.id))
                        .unwrap_or(false)
            });
            data_league
        })
        .collect()
}

fn league_names_overlap(left: &str, right: &str) -> bool {
    let left = left.to_ascii_lowercase();
    let right = right.to_ascii_lowercase();
    !left.is_empty() && !right.is_empty() && (left.contains(&right) || right.contains(&left))
}

fn spawn_price_check_worker(
    app_handle: tauri::AppHandle,
    state: SharedAppState,
    item: Item,
    league: String,
    selected_currency: String,
    selected_price_option: String,
    active_filters: Vec<ActivePriceFilter>,
) {
    tauri::async_runtime::spawn(async move {
        let request_item_raw_text = item.raw_text.clone();
        let request_league = league.clone();
        let request_currency = selected_currency.clone();
        let request_price_option = selected_price_option.clone();
        let request_filters = active_filters.clone();
        let outcome = price_check::check_item_price(
            &item,
            Some(&league),
            Some(&selected_currency),
            Some(&selected_price_option),
            &active_filters,
        )
        .await;
        let should_emit = {
            let mut locked_state = state.lock().await;
            let is_current_request = locked_state
                .scanned_item
                .as_ref()
                .map(|current_item| current_item.raw_text == request_item_raw_text)
                .unwrap_or(false)
                && locked_state.trade_league == request_league
                && locked_state.price_currency == request_currency
                && locked_state.price_option == request_price_option
                && locked_state.active_price_filters == request_filters;

            if !is_current_request {
                debug_log::append(
                    "price_check.stale_response_ignored",
                    serde_json::json!({
                        "league": request_league,
                        "selected_currency": request_currency,
                        "selected_price_option": request_price_option,
                        "requested_filters": request_filters,
                    }),
                );
                false
            } else {
                locked_state.price_check = Some(outcome.price_check.clone());
                locked_state.price_check_continuation = outcome.continuation.clone();
                locked_state.price_check_fetch_in_flight = false;
                true
            }
        };
        if should_emit {
            let _ = app_handle.emit("scan://price-check-updated", outcome.price_check);
        }
    });
}

fn spawn_exchange_item_worker(
    app_handle: tauri::AppHandle,
    state: SharedAppState,
    item: Item,
    league: String,
) {
    tauri::async_runtime::spawn(async move {
        let exchange_state = exchange::resolve_item_exchange_state(&item, &league)
            .await
            .unwrap_or_else(|error| exchange::ExchangeTabState {
                categories: exchange::categories(),
                selected_category_id: exchange::default_tab_state().selected_category_id,
                selected_item_id: None,
                overview: None,
                status: "Exchange cache failed.".to_string(),
                error: Some(error),
            });
        let ui_exchange_state: ExchangeTabState = exchange_state.clone().into();
        let price_check = exchange::price_check_from_tab_state(&exchange_state);

        {
            let mut locked_state = state.lock().await;
            locked_state.exchange_tab = ui_exchange_state.clone();
            locked_state.price_check = Some(price_check.clone());
            locked_state.price_check_continuation = None;
            locked_state.price_check_fetch_in_flight = false;
        }
        let _ = app_handle.emit("scan://exchange-tab-updated", ui_exchange_state);
        let _ = app_handle.emit("scan://price-check-updated", price_check);
    });
}

fn spawn_exchange_category_worker(
    app_handle: tauri::AppHandle,
    state: SharedAppState,
    league: String,
    category_id: String,
    force_refresh: bool,
) {
    tauri::async_runtime::spawn(async move {
        let exchange_state =
            match exchange::exchange_overview(&league, &category_id, force_refresh).await {
                Ok(overview) => exchange::ExchangeTabState {
                    categories: exchange::categories(),
                    selected_category_id: category_id.clone(),
                    selected_item_id: None,
                    overview: Some(overview.clone()),
                    status: format!("Cached {} overview ready.", overview.category_label),
                    error: None,
                },
                Err(error) => exchange::ExchangeTabState {
                    categories: exchange::categories(),
                    selected_category_id: category_id.clone(),
                    selected_item_id: None,
                    overview: None,
                    status: "Exchange cache failed.".to_string(),
                    error: Some(error),
                },
            };

        let ui_exchange_state: ExchangeTabState = exchange_state.into();
        {
            let mut locked_state = state.lock().await;
            locked_state.exchange_tab = ui_exchange_state.clone();
        }
        let _ = app_handle.emit("scan://exchange-tab-updated", ui_exchange_state);
    });
}

fn configured_trade_league() -> Option<String> {
    env::var("RELIQUARY_POE2_LEAGUE")
        .ok()
        .map(|league| league.trim().to_string())
        .filter(|league| !league.is_empty())
}

fn start_rdev_listener(
    input_tx: mpsc::UnboundedSender<InputAction>,
    _state: SharedAppState,
) -> Result<(), String> {
    thread::Builder::new()
        .name("reliquary-global-input".to_string())
        .spawn(move || {
            let ctrl_down = Arc::new(AtomicBool::new(false));
            let alt_down = Arc::new(AtomicBool::new(false));
            let callback_ctrl = ctrl_down.clone();
            let callback_alt = alt_down.clone();
            if let Err(error) = listen(move |event| {
                handle_global_input_event(event, &callback_ctrl, &callback_alt, &input_tx);
            }) {
                eprintln!("failed to run global input listener: {error:?}");
            }
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn handle_global_input_event(
    event: rdev::Event,
    ctrl_down: &Arc<AtomicBool>,
    alt_down: &Arc<AtomicBool>,
    input_tx: &mpsc::UnboundedSender<InputAction>,
) {
    match event.event_type {
        EventType::KeyPress(Key::ControlLeft) | EventType::KeyPress(Key::ControlRight) => {
            ctrl_down.store(true, Ordering::SeqCst);
        }
        EventType::KeyRelease(Key::ControlLeft) | EventType::KeyRelease(Key::ControlRight) => {
            ctrl_down.store(false, Ordering::SeqCst);
        }
        EventType::KeyPress(Key::Alt) | EventType::KeyPress(Key::AltGr) => {
            alt_down.store(true, Ordering::SeqCst);
        }
        EventType::KeyRelease(Key::Alt) | EventType::KeyRelease(Key::AltGr) => {
            alt_down.store(false, Ordering::SeqCst);
        }
        EventType::KeyPress(key) => {
            if SIMULATING_INPUT.load(Ordering::SeqCst) {
                return;
            }
            if !POE_RUNTIME_ACTIVE.load(Ordering::SeqCst) {
                return;
            }

            let hotkeys = hotkey_config_snapshot();
            let Some(action) = configured_hotkey_action(
                &hotkeys,
                key,
                ctrl_down.load(Ordering::SeqCst),
                alt_down.load(Ordering::SeqCst),
            ) else {
                return;
            };

            if !active_window_is_poe2() {
                return;
            }

            match action {
                HotkeyPressAction::ClipboardScan {
                    mode,
                    key,
                    modifier,
                } => {
                    let _ = input_tx.send(InputAction::TriggerClipboardScan {
                        mode,
                        key,
                        modifier,
                    });
                }
                HotkeyPressAction::OpenTradeSearch => {
                    let _ = input_tx.send(InputAction::OpenTradeSearch);
                }
                HotkeyPressAction::ReadMapOverlayOcr => {
                    let _ = input_tx.send(InputAction::ReadMapOverlayOcr);
                }
            }
        }
        EventType::ButtonPress(_) if LISTING_PREVIEW_VISIBLE.load(Ordering::SeqCst) => {
            let _ = input_tx.send(InputAction::DismissListingPreview);
        }
        _ => {}
    }
}

fn configured_hotkey_action(
    hotkeys: &HotkeyConfig,
    key: Key,
    ctrl_down: bool,
    alt_down: bool,
) -> Option<HotkeyPressAction> {
    if key == Key::Tab && !ctrl_down && !alt_down {
        return Some(HotkeyPressAction::ReadMapOverlayOcr);
    }

    let scan_key = shortcut_key_to_rdev(hotkeys.scan_key)?;
    let waystone_key = shortcut_key_to_rdev(hotkeys.waystone_key)?;
    let trade_key = shortcut_key_to_rdev(hotkeys.trade_key)?;

    if key == waystone_key && modifier_matches_exact(&hotkeys.waystone_mod, ctrl_down, alt_down) {
        return Some(HotkeyPressAction::ClipboardScan {
            mode: ClipboardScanMode::Waystone,
            key: waystone_key,
            modifier: hotkeys.waystone_mod.clone(),
        });
    }
    if key == scan_key && modifier_matches_exact(&hotkeys.scan_mod, ctrl_down, alt_down) {
        return Some(HotkeyPressAction::ClipboardScan {
            mode: ClipboardScanMode::Item,
            key: scan_key,
            modifier: hotkeys.scan_mod.clone(),
        });
    }
    if key == trade_key && modifier_matches_exact(&hotkeys.trade_mod, ctrl_down, alt_down) {
        return Some(HotkeyPressAction::OpenTradeSearch);
    }

    None
}

fn modifier_matches_exact(modifier: &str, ctrl_down: bool, alt_down: bool) -> bool {
    match modifier {
        "Ctrl" => ctrl_down && !alt_down,
        "Alt" => alt_down && !ctrl_down,
        _ => false,
    }
}

fn capture_clipboard_for_scan(active_scan_key: Key, active_scan_mod: &str) -> Option<String> {
    if CLIPBOARD_CAPTURE_ACTIVE.swap(true, Ordering::SeqCst) {
        return None;
    }

    let result = (|| {
        let needs_simulate = active_scan_key != Key::KeyC || active_scan_mod != "Ctrl";
        let clipboard_before = read_clipboard_text().unwrap_or_default();

        if needs_simulate {
            SIMULATING_INPUT.store(true, Ordering::SeqCst);
            let _ = rdev::simulate(&EventType::KeyPress(Key::ControlLeft));
            let _ = rdev::simulate(&EventType::KeyPress(Key::KeyC));
            let _ = rdev::simulate(&EventType::KeyRelease(Key::KeyC));
            let _ = rdev::simulate(&EventType::KeyRelease(Key::ControlLeft));
            // Let the injected events clear the low-level hook before it can classify them.
            thread::sleep(Duration::from_millis(20));
            SIMULATING_INPUT.store(false, Ordering::SeqCst);
        }

        for _ in 0..25 {
            // Clipboard contents are committed after the key event reaches the game.
            thread::sleep(Duration::from_millis(20));
            match read_clipboard_text() {
                Ok(text)
                    if !text.trim().is_empty()
                        && looks_like_poe_item_buffer(&text)
                        && (!needs_simulate || text != clipboard_before) =>
                {
                    return Some(text);
                }
                _ => {}
            }
        }

        None
    })();

    SIMULATING_INPUT.store(false, Ordering::SeqCst);
    CLIPBOARD_CAPTURE_ACTIVE.store(false, Ordering::SeqCst);
    result
}

fn hotkey_config_snapshot() -> HotkeyConfig {
    HOTKEY_CONFIG
        .read()
        .map(|hotkeys| hotkeys.clone())
        .unwrap_or_default()
}

fn shortcut_key_to_rdev(key: char) -> Option<Key> {
    match key {
        'A' => Some(Key::KeyA),
        'B' => Some(Key::KeyB),
        'C' => Some(Key::KeyC),
        'D' => Some(Key::KeyD),
        'E' => Some(Key::KeyE),
        'F' => Some(Key::KeyF),
        'G' => Some(Key::KeyG),
        'H' => Some(Key::KeyH),
        'I' => Some(Key::KeyI),
        'J' => Some(Key::KeyJ),
        'K' => Some(Key::KeyK),
        'L' => Some(Key::KeyL),
        'M' => Some(Key::KeyM),
        'N' => Some(Key::KeyN),
        'O' => Some(Key::KeyO),
        'P' => Some(Key::KeyP),
        'Q' => Some(Key::KeyQ),
        'R' => Some(Key::KeyR),
        'S' => Some(Key::KeyS),
        'T' => Some(Key::KeyT),
        'U' => Some(Key::KeyU),
        'V' => Some(Key::KeyV),
        'W' => Some(Key::KeyW),
        'X' => Some(Key::KeyX),
        'Y' => Some(Key::KeyY),
        'Z' => Some(Key::KeyZ),
        '0' => Some(Key::Num0),
        '1' => Some(Key::Num1),
        '2' => Some(Key::Num2),
        '3' => Some(Key::Num3),
        '4' => Some(Key::Num4),
        '5' => Some(Key::Num5),
        '6' => Some(Key::Num6),
        '7' => Some(Key::Num7),
        '8' => Some(Key::Num8),
        '9' => Some(Key::Num9),
        _ => None,
    }
}

fn active_window_allows_overlay_visibility() -> bool {
    foreground_window_is_poe2() || is_overlay_window_title(&active_window_title())
}

fn active_window_is_poe2() -> bool {
    foreground_window_is_poe2()
}

#[cfg(target_os = "windows")]
fn active_poe2_overlay_capture_rect() -> Option<map_ocr::OcrCaptureRect> {
    let (running, pid) = get_poe2_pid_cache();
    if !running || pid == 0 {
        return None;
    }

    unsafe {
        let hwnd = GetForegroundWindow();
        if !hwnd.is_null() {
            let mut proc_id: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut proc_id);
            if proc_id == pid {
                return capture_rect_for_window(hwnd);
            }
        }

        if !is_overlay_window_title(&active_window_title()) {
            return None;
        }

        find_poe2_window_by_pid(pid).and_then(capture_rect_for_window)
    }
}

#[cfg(not(target_os = "windows"))]
fn active_poe2_overlay_capture_rect() -> Option<map_ocr::OcrCaptureRect> {
    None
}

fn map_overlay_capture_rect_from_bounds(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Option<map_ocr::OcrCaptureRect> {
    let width = right.saturating_sub(left);
    let height = bottom.saturating_sub(top);
    if width < 640 || height < 480 {
        return None;
    }

    let capture_top = top + (height * 18 / 100);
    let capture_right = right.saturating_sub(8);
    let mut capture_left = left + (width * 42 / 100);
    if capture_right.saturating_sub(capture_left) < 420 {
        capture_left = capture_right.saturating_sub(420).max(left);
    }

    Some(map_ocr::OcrCaptureRect {
        left: capture_left,
        top: capture_top,
        width: capture_right.saturating_sub(capture_left).max(420),
        height: (height * 46 / 100).max(360),
    })
}

#[cfg(test)]
mod profile_persistence_tests {
    use super::*;

    fn sample_build_profile(
        recommended_profile_id: &str,
    ) -> build_profile::BuildProfileImportResult {
        build_profile::BuildProfileImportResult {
            snapshot: build_profile::BuildSnapshot {
                source: build_profile::BuildSnapshotSource::PoeNinjaCharacterUrl,
                source_url: Some(
                    "https://poe.ninja/poe2/profile/account/league/character/name".to_string(),
                ),
                account: Some("account".to_string()),
                character: Some("name".to_string()),
                league: Some("league".to_string()),
                class_name: Some("Mercenary".to_string()),
                class_icon_url: None,
                ascendancy: None,
                level: Some(90),
                life: None,
                energy_shield: None,
                mana: None,
                spirit: None,
                attributes: build_profile::BuildAttributes::default(),
                charges: build_profile::BuildCharges::default(),
                movement_speed: None,
                armour: None,
                evasion_rating: None,
                evade_chance: None,
                deflection_rating: None,
                deflect_chance: None,
                physical_taken_as: None,
                resistances: build_profile::BuildResistances::default(),
                effective_health_pool: None,
                max_hit: None,
                keystones: Vec::new(),
                main_skills: Vec::new(),
                skill_dps: Vec::new(),
                defensive_layers: Vec::new(),
                equipped_uniques: Vec::new(),
                recovery_systems: Vec::new(),
                fetched_at_epoch_ms: 1,
            },
            fingerprint: build_profile::BuildFingerprint {
                tags: Vec::new(),
                recommended_profile_id: recommended_profile_id.to_string(),
                confidence: "test".to_string(),
                notes: Vec::new(),
            },
        }
    }

    #[test]
    fn persisted_profile_state_round_trips_to_disk() {
        let path = env::temp_dir().join(format!(
            "reliquary-profile-state-test-{}.json",
            now_epoch_ms()
        ));
        let persisted = PersistedProfileState {
            version: PROFILE_STATE_VERSION,
            saved_at_epoch_ms: 12,
            hazard_profile_id: "flask_sustain".to_string(),
            hazard_profile_user_selected: true,
            build_profile: Some(sample_build_profile("minion")),
        };

        write_persisted_profile_state(&path, &persisted).expect("profile state should write");
        let restored = read_persisted_profile_state(&path)
            .expect("profile state should read")
            .expect("profile state should exist");

        assert_eq!(restored.hazard_profile_id, "flask_sustain");
        assert!(restored.hazard_profile_user_selected);
        assert_eq!(
            restored
                .build_profile
                .expect("build profile should persist")
                .fingerprint
                .recommended_profile_id,
            "minion"
        );

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn hydrate_uses_build_recommendation_without_manual_override() {
        let mut state = AppState::new();
        hydrate_profile_state(
            &mut state,
            PersistedProfileState {
                version: PROFILE_STATE_VERSION,
                saved_at_epoch_ms: 12,
                hazard_profile_id: "general_safe_mapping".to_string(),
                hazard_profile_user_selected: false,
                build_profile: Some(sample_build_profile("minion")),
            },
        );

        assert_eq!(state.hazard_profile_id, "minion");
        assert!(!state.hazard_profile_user_selected);
        assert!(state.build_snapshot.is_some());
        assert!(state.build_fingerprint.is_some());
    }

    #[test]
    fn hydrate_preserves_manual_hazard_profile_over_build_recommendation() {
        let mut state = AppState::new();
        hydrate_profile_state(
            &mut state,
            PersistedProfileState {
                version: PROFILE_STATE_VERSION,
                saved_at_epoch_ms: 12,
                hazard_profile_id: "flask_sustain".to_string(),
                hazard_profile_user_selected: true,
                build_profile: Some(sample_build_profile("minion")),
            },
        );

        assert_eq!(state.hazard_profile_id, "flask_sustain");
        assert!(state.hazard_profile_user_selected);
        assert!(state.build_snapshot.is_some());
        assert!(state.build_fingerprint.is_some());
    }
}

#[cfg(test)]
mod overlay_capture_tests {
    use super::*;

    #[test]
    fn tab_ocr_capture_reaches_the_window_right_edge() {
        let rect = map_overlay_capture_rect_from_bounds(0, 0, 2048, 1152)
            .expect("large PoE2 window should produce an OCR crop");

        assert_eq!(rect.left, 860);
        assert_eq!(rect.width, 1180);
        assert_eq!(rect.left + rect.width, 2040);
        assert_eq!(rect.top, 207);
        assert_eq!(rect.height, 529);
    }

    #[test]
    fn tab_ocr_capture_keeps_small_windows_wide_enough() {
        let rect = map_overlay_capture_rect_from_bounds(10, 20, 650, 500)
            .expect("minimum supported window should produce an OCR crop");

        assert!(rect.width >= 420);
        assert!(rect.left >= 10);
        assert!(rect.left + rect.width <= 642);
    }
}

#[cfg(test)]
mod poe_process_lifecycle_tests {
    use super::*;

    #[test]
    fn recognizes_only_verified_path_of_exile_2_processes() {
        assert!(is_poe2_process(
            "PathOfExileSteam.exe",
            Some(r"G:\Steam\steamapps\common\Path of Exile 2\PathOfExileSteam.exe")
        ));
        assert!(is_poe2_process(
            "PathOfExile.exe",
            Some(r"C:\Games\Path of Exile 2\PathOfExile.exe")
        ));
        assert!(is_poe2_process("PathOfExile2Steam.exe", None));

        assert!(!is_poe2_process(
            "PathOfExileSteam.exe",
            Some(r"G:\Steam\steamapps\common\Path of Exile\PathOfExileSteam.exe")
        ));
        assert!(!is_poe2_process("PathOfExileSteam.exe", None));
        assert!(!is_poe2_process("Reliquary.exe", None));
        assert!(!is_poe2_process("PathOfBuilding.exe", None));
        assert!(!is_poe2_process("pathofexile-notes.txt", None));
    }

    #[test]
    fn process_cache_uses_a_slow_absent_probe() {
        assert_eq!(poe_process_cache_ttl(true), Duration::from_secs(3));
        assert_eq!(poe_process_cache_ttl(false), Duration::from_secs(12));
    }

    #[test]
    fn absent_startup_enters_suspended_mode() {
        let mut state = PoeLifecycleState::Waiting;
        let mut misses = 0;

        assert_eq!(
            advance_poe_lifecycle(&mut state, &mut misses, false),
            Some(PoeLifecycleAction::Suspend)
        );
        assert_eq!(state, PoeLifecycleState::Suspended);
        assert_eq!(misses, 0);
    }

    #[test]
    fn active_session_requires_two_misses_before_suspending() {
        let mut state = PoeLifecycleState::Active;
        let mut misses = 0;

        assert_eq!(advance_poe_lifecycle(&mut state, &mut misses, false), None);
        assert_eq!(state, PoeLifecycleState::Active);
        assert_eq!(misses, 1);

        assert_eq!(
            advance_poe_lifecycle(&mut state, &mut misses, false),
            Some(PoeLifecycleAction::Suspend)
        );
        assert_eq!(state, PoeLifecycleState::Suspended);
        assert_eq!(misses, 0);
    }

    #[test]
    fn verified_process_resumes_waiting_and_suspended_sessions() {
        for initial_state in [PoeLifecycleState::Waiting, PoeLifecycleState::Suspended] {
            let mut state = initial_state;
            let mut misses = 1;

            assert_eq!(
                advance_poe_lifecycle(&mut state, &mut misses, true),
                Some(PoeLifecycleAction::Resume)
            );
            assert_eq!(state, PoeLifecycleState::Active);
            assert_eq!(misses, 0);
            assert_eq!(advance_poe_lifecycle(&mut state, &mut misses, true), None);
        }
    }
}

fn is_overlay_window_title(title: &str) -> bool {
    let normalized = title.to_ascii_lowercase();
    normalized.contains("reliquary")
}

fn is_poe2_process(name: &str, executable_path: Option<&str>) -> bool {
    let normalized = name.to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "pathofexile2.exe"
            | "pathofexile2steam.exe"
            | "pathofexile2_x64.exe"
            | "pathofexile2_x64steam.exe"
    ) {
        return true;
    }

    if !matches!(
        normalized.as_str(),
        "pathofexile.exe"
            | "pathofexilesteam.exe"
            | "pathofexile_x64.exe"
            | "pathofexile_x64steam.exe"
    ) {
        return false;
    }

    executable_path.is_some_and(|path| {
        Path::new(path).components().any(|component| {
            component
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case("Path of Exile 2")
        })
    })
}

fn poe_process_cache_ttl(runtime_active: bool) -> Duration {
    if runtime_active {
        POE_PROCESS_ACTIVE_POLL_INTERVAL
    } else {
        POE_PROCESS_DORMANT_POLL_INTERVAL
    }
}

#[cfg(target_os = "windows")]
fn poe_process_running_for_lifecycle() -> bool {
    get_poe2_pid_cache().0
}

#[cfg(not(target_os = "windows"))]
fn poe_process_running_for_lifecycle() -> bool {
    true
}

#[cfg(target_os = "windows")]
fn foreground_window_is_poe2() -> bool {
    let (running, pid) = get_poe2_pid_cache();
    if !running || pid == 0 {
        return false;
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut proc_id: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut proc_id);
        proc_id == pid
    }
}

#[cfg(not(target_os = "windows"))]
fn foreground_window_is_poe2() -> bool {
    true
}

#[cfg(target_os = "windows")]
fn get_poe2_pid_cache() -> (bool, u32) {
    use std::sync::Mutex as StdMutex;
    static CACHE: once_cell::sync::Lazy<StdMutex<(bool, u32, std::time::Instant)>> =
        once_cell::sync::Lazy::new(|| {
            StdMutex::new((
                false,
                0,
                std::time::Instant::now() - POE_PROCESS_DORMANT_POLL_INTERVAL,
            ))
        });

    {
        let cached = CACHE.lock().unwrap();
        if cached.2.elapsed() < poe_process_cache_ttl(POE_RUNTIME_ACTIVE.load(Ordering::SeqCst)) {
            return (cached.0, cached.1);
        }
    }

    let result = find_poe2_process();
    let mut cached = CACHE.lock().unwrap();
    *cached = (
        result.is_some(),
        result.unwrap_or(0),
        std::time::Instant::now(),
    );
    (result.is_some(), result.unwrap_or(0))
}

#[cfg(not(target_os = "windows"))]
fn get_poe2_pid_cache() -> (bool, u32) {
    (true, 0)
}

#[cfg(target_os = "windows")]
fn find_poe2_process() -> Option<u32> {
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> isize;
        fn Process32FirstW(hSnapshot: isize, lppe: *mut PROCESSENTRY32W) -> i32;
        fn Process32NextW(hSnapshot: isize, lppe: *mut PROCESSENTRY32W) -> i32;
        fn CloseHandle(hObject: isize) -> i32;
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    struct PROCESSENTRY32W {
        dwSize: u32,
        cntUsage: u32,
        th32ProcessID: u32,
        th32DefaultHeapID: usize,
        th32ModuleID: u32,
        cntThreads: u32,
        th32ParentProcessID: u32,
        pcPriClassBase: i32,
        dwFlags: u32,
        szExeFile: [u16; 260],
    }

    const TH32CS_SNAPPROCESS: u32 = 0x00000002;
    const INVALID_HANDLE_VALUE: isize = -1;

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }

        let mut pe = std::mem::zeroed::<PROCESSENTRY32W>();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        let mut pid = None;
        if Process32FirstW(snapshot, &mut pe) != 0 {
            loop {
                let end = pe
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pe.szExeFile.len());
                let name = String::from_utf16_lossy(&pe.szExeFile[..end]);
                let normalized = name.to_ascii_lowercase();
                let explicit_poe2 = is_poe2_process(&name, None);
                let ambiguous_candidate = matches!(
                    normalized.as_str(),
                    "pathofexile.exe"
                        | "pathofexilesteam.exe"
                        | "pathofexile_x64.exe"
                        | "pathofexile_x64steam.exe"
                );
                let verified_ambiguous = ambiguous_candidate
                    && is_poe2_process(&name, executable_path_for_pid(pe.th32ProcessID).as_deref());
                if explicit_poe2 || verified_ambiguous {
                    pid = Some(pe.th32ProcessID);
                    break;
                }
                if Process32NextW(snapshot, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        pid
    }
}

#[cfg(target_os = "windows")]
fn executable_path_for_pid(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }

        let mut buffer = vec![0_u16; 32_768];
        let mut length = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length);
        CloseHandle(process);

        if result == 0 || length == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buffer[..length as usize]))
    }
}

#[cfg(target_os = "windows")]
fn active_window_title() -> String {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return String::new();
    }

    let length = unsafe { GetWindowTextLengthW(hwnd) };
    if length <= 0 {
        return String::new();
    }

    let mut buffer = vec![0u16; length as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if copied <= 0 {
        return String::new();
    }

    String::from_utf16_lossy(&buffer[..copied as usize])
}

#[cfg(target_os = "windows")]
fn capture_rect_for_window(hwnd: HWND) -> Option<map_ocr::OcrCaptureRect> {
    unsafe {
        if hwnd.is_null() {
            return None;
        }
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return None;
        }
        map_overlay_capture_rect_from_bounds(rect.left, rect.top, rect.right, rect.bottom)
    }
}

#[cfg(target_os = "windows")]
fn find_poe2_window_by_pid(pid: u32) -> Option<HWND> {
    struct SearchState {
        pid: u32,
        hwnd: HWND,
    }

    unsafe extern "system" fn visit_window(hwnd: HWND, lparam: isize) -> i32 {
        let state = &mut *(lparam as *mut SearchState);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }

        let mut proc_id: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut proc_id);
        if proc_id != state.pid {
            return 1;
        }

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return 1;
        }

        if rect.right.saturating_sub(rect.left) >= 640
            && rect.bottom.saturating_sub(rect.top) >= 480
        {
            state.hwnd = hwnd;
            return 0;
        }

        1
    }

    let mut state = SearchState {
        pid,
        hwnd: std::ptr::null_mut(),
    };
    unsafe {
        EnumWindows(Some(visit_window), &mut state as *mut SearchState as isize);
    }
    if state.hwnd.is_null() {
        None
    } else {
        Some(state.hwnd)
    }
}

#[cfg(not(target_os = "windows"))]
fn active_window_title() -> String {
    "Path of Exile 2".to_string()
}

fn read_clipboard_text() -> Result<String, WorkerError> {
    let mut clipboard =
        Clipboard::new().map_err(|error| WorkerError::Clipboard(error.to_string()))?;
    clipboard
        .get_text()
        .map_err(|error| WorkerError::Clipboard(error.to_string()))
}

fn spawn_client_log_worker(app_handle: tauri::AppHandle, state: SharedAppState) {
    tauri::async_runtime::spawn(async move {
        let client_log_path = client_log_path();
        emit_worker_status(
            &app_handle,
            "client-log",
            format!("watching {}", client_log_path.display()),
        );

        if let Err(error) =
            stream_client_log(app_handle.clone(), state, client_log_path.clone()).await
        {
            emit_worker_error(
                &app_handle,
                WorkerError::ClientLog {
                    path: client_log_path.display().to_string(),
                    source: error,
                },
            );
        }
    });
}

async fn stream_client_log(
    app_handle: tauri::AppHandle,
    state: SharedAppState,
    client_log_path: PathBuf,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use tokio::fs::File;
    use tokio::io::{AsyncBufReadExt, BufReader};

    debug_log::append(
        "client-log.started",
        serde_json::json!({
            "path": client_log_path.display().to_string(),
            "exists": client_log_path.exists(),
        }),
    );

    let generating_re = Regex::new(r#"Generating level (\d+) area "([^"]+)""#)
        .expect("valid area generation regex");
    let death_re = Regex::new(r"has been slain").expect("valid death regex");

    let mut last_size = tokio::fs::metadata(&client_log_path)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    if last_size > 0 {
        debug_log::append(
            "client-log.catch-up",
            serde_json::json!({
                "total_size": last_size,
                "strategy": "latest-three-area-entries",
            }),
        );
        if let Ok(lines) = read_recent_matching_log_lines(&client_log_path, &generating_re, 3) {
            if let Some(content) = lines.last() {
                process_log_line(
                    content,
                    &generating_re,
                    &death_re,
                    false,
                    &app_handle,
                    &state,
                )
                .await;
            }
        }
    }

    loop {
        if let Ok(meta) = tokio::fs::metadata(&client_log_path).await {
            let current_size = meta.len();
            if current_size > last_size {
                let start = last_size;
                last_size = current_size;
                debug_log::append(
                    "client-log.poll",
                    serde_json::json!({ "start": start, "size": current_size, "delta": current_size - start }),
                );
                if let Ok(mut file) = File::open(&client_log_path).await {
                    use tokio::io::AsyncSeekExt;
                    let _ = file.seek(std::io::SeekFrom::Start(start)).await;
                    let mut reader = BufReader::new(file);
                    let mut line_buf = String::new();
                    loop {
                        line_buf.clear();
                        match reader.read_line(&mut line_buf).await {
                            Ok(0) => break,
                            Ok(_) => {
                                let content = line_buf.trim_end().to_string();
                                debug_log::append(
                                    "client-log.line",
                                    serde_json::json!({ "c": &content }),
                                );
                                process_log_line(
                                    &content,
                                    &generating_re,
                                    &death_re,
                                    true,
                                    &app_handle,
                                    &state,
                                )
                                .await;
                            }
                            Err(_) => break,
                        }
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(1000)).await;
    }
}

fn read_recent_matching_log_lines(
    path: &Path,
    pattern: &Regex,
    limit: usize,
) -> std::io::Result<Vec<String>> {
    use std::io::{Read, Seek, SeekFrom};

    if limit == 0 {
        return Ok(Vec::new());
    }

    const CHUNK_SIZE: u64 = 64 * 1024;
    let mut file = std::fs::File::open(path)?;
    let mut position = file.metadata()?.len();
    let mut buffer = Vec::new();

    while position > 0 {
        let read_size = position.min(CHUNK_SIZE);
        position -= read_size;
        file.seek(SeekFrom::Start(position))?;

        let mut chunk = vec![0u8; read_size as usize];
        file.read_exact(&mut chunk)?;
        chunk.extend_from_slice(&buffer);
        buffer = chunk;

        let text = String::from_utf8_lossy(&buffer);
        let mut lines = text.lines();
        if position > 0 {
            lines.next();
        }
        let matches = lines
            .filter(|line| pattern.is_match(line))
            .map(str::to_string)
            .collect::<Vec<_>>();

        if matches.len() >= limit {
            return Ok(matches[matches.len() - limit..].to_vec());
        }
    }

    let text = String::from_utf8_lossy(&buffer);
    let matches = text
        .lines()
        .filter(|line| pattern.is_match(line))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let start = matches.len().saturating_sub(limit);
    Ok(matches[start..].to_vec())
}

async fn process_log_line(
    content: &str,
    generating_re: &Regex,
    death_re: &Regex,
    count_deaths: bool,
    app_handle: &tauri::AppHandle,
    state: &SharedAppState,
) {
    if count_deaths && death_re.is_match(content) {
        let mut locked_state = state.lock().await;
        let act = locked_state
            .current_area
            .as_ref()
            .and_then(|area| {
                if area.area_type == "map" {
                    None
                } else {
                    area.act
                }
            })
            .unwrap_or(0);

        if act > 0 {
            *locked_state.deaths.entry(act).or_insert(0) += 1;
        }

        let total: u32 = locked_state.deaths.values().sum();
        debug_log::append(
            "client-log.death",
            serde_json::json!({ "act": act, "total": total }),
        );
        let _ = app_handle.emit(
            "scan://death",
            serde_json::json!({ "total": total, "act": act }),
        );
        return;
    }

    if let Some(caps) = generating_re.captures(content) {
        if let (Some(level_str), Some(id)) = (caps.get(1), caps.get(2)) {
            if let Ok(level) = level_str.as_str().parse::<u32>() {
                debug_log::append(
                    "client-log.area-generated",
                    serde_json::json!({
                        "internal_id": id.as_str(),
                        "level": level,
                    }),
                );
                let internal_id = id.as_str().to_string();
                let area_type = classify_area_kind(&internal_id);
                let areas = read_world_areas();
                let area_meta = areas.and_then(|map| map.get(&internal_id));
                let display_name = area_meta
                    .and_then(|m| m.name.clone())
                    .unwrap_or_else(|| internal_id_to_display(&internal_id));
                debug_log::append(
                    "client-log.area-meta-lookup",
                    serde_json::json!({
                        "id": internal_id,
                        "found": area_meta.is_some(),
                        "has_act": area_meta.and_then(|m| m.act).is_some(),
                    }),
                );
                let mut area = CurrentAreaInfo {
                    name: display_name,
                    area_level: Some(level),
                    area_type: area_type.to_string(),
                    entered_at_epoch_ms: now_epoch_ms(),
                    act: area_meta.and_then(|m| m.act),
                    waystone_mod_count: None,
                    waystone_quantity: None,
                    waystone_rarity: None,
                    waystone_pack_size: None,
                    waystone_hazard_count: None,
                    boss: area_boss(&internal_id),
                };

                debug_log::append(
                    "client-log.area-updated",
                    serde_json::json!({
                        "name": area.name,
                        "area_type": area.area_type,
                        "area_level": area.area_level,
                        "boss": area.boss,
                        "act": area.act,
                    }),
                );

                let active_map_run = if area.area_type == "map" {
                    let pending_waystone = {
                        let mut locked_state = state.lock().await;
                        locked_state.pending_waystone.take()
                    };

                    let map_run = map_context::bind_area_to_waystone(
                        area.clone(),
                        pending_waystone,
                        now_epoch_ms(),
                    );

                    area = map_run.area.clone();
                    Some(map_run)
                } else {
                    None
                };

                let mut locked_state = state.lock().await;
                locked_state.current_zone = area.name.clone();
                locked_state.current_area = Some(area.clone());
                locked_state.active_map_run = active_map_run.clone();

                let _ = app_handle.emit("scan://zone-updated", &area.name);
                let _ = app_handle.emit("scan://area-updated", &area);

                if let Some(map_run) = active_map_run {
                    let _ = app_handle.emit("scan://map-run-updated", map_run);
                }

                return;
            }
        }
    }

    if let Some(zone) = zone_from_log_line(content) {
        let area_type = area_type_from_scene_source(&zone);
        let mut locked_state = state.lock().await;

        if area_type.is_none() {
            let matches_current_area = locked_state
                .current_area
                .as_ref()
                .map(|area| display_names_match(&area.name, &zone))
                .unwrap_or(false);

            if matches_current_area {
                locked_state.current_zone = zone.clone();
                let _ = app_handle.emit("scan://zone-updated", zone);
            }
            return;
        }

        let area = CurrentAreaInfo {
            name: zone.clone(),
            area_level: None,
            area_type: area_type.unwrap_or("other").to_string(),
            entered_at_epoch_ms: now_epoch_ms(),
            act: None,
            waystone_mod_count: None,
            waystone_quantity: None,
            waystone_rarity: None,
            waystone_pack_size: None,
            waystone_hazard_count: None,
            boss: None,
        };
        locked_state.current_zone = zone.clone();
        locked_state.current_area = Some(area.clone());
        if area.area_type != "map" {
            locked_state.active_map_run = None;
        }
        let _ = app_handle.emit("scan://zone-updated", zone);
        let _ = app_handle.emit("scan://area-updated", area);
    }

    if let Some(whisper) = whispers::evaluate_whisper_string(content) {
        {
            let mut locked_state = state.lock().await;
            locked_state.trade_queue.push(whisper.clone());
        }
        let _ = app_handle.emit("scan://trade-whisper", whisper);
    }

    let _ = app_handle.emit("scan://client-log-line", content);
}

fn internal_id_to_display(id: &str) -> String {
    let id = id
        .strip_prefix("Map")
        .or_else(|| id.strip_prefix("map"))
        .or_else(|| id.strip_prefix("Hideout"))
        .or_else(|| id.strip_prefix("hideout"))
        .unwrap_or(id)
        .trim_matches('_');
    let mut result = String::new();
    for (i, ch) in id.chars().enumerate() {
        if i > 0 && ch.is_uppercase() && !result.ends_with(' ') {
            result.push(' ');
        }
        if ch == '_' {
            if !result.ends_with(' ') {
                result.push(' ');
            }
        } else {
            result.push(ch);
        }
    }
    let result = result.trim().to_string();
    if result.is_empty() {
        return id.to_string();
    }
    result
}

fn display_names_match(a: &str, b: &str) -> bool {
    let normalize = |value: &str| {
        value
            .chars()
            .filter(|ch| ch.is_alphanumeric())
            .flat_map(|ch| ch.to_lowercase())
            .collect::<String>()
    };
    normalize(a) == normalize(b)
}

fn area_type_from_scene_source(zone: &str) -> Option<&'static str> {
    let normalized = zone.to_ascii_lowercase();
    if normalized == "atlas" || normalized == "(null)" {
        return None;
    }
    if normalized.contains("hideout") {
        return Some("hideout");
    }
    if normalized.contains("encampment")
        || normalized.contains("refuge")
        || normalized.contains("town")
        || zone_ends_with(&normalized, &["_town"])
    {
        return Some("town");
    }
    None
}

fn client_log_path() -> PathBuf {
    if let Ok(path) = env::var("POE2_CLIENT_LOG") {
        let p = PathBuf::from(path);
        if p.exists() {
            return p;
        }
    }

    for drive in ["G", "D", "E", "F", "C"] {
        for prefix in [
            format!("{drive}:\\Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt"),
            format!("{drive}:\\SteamLibrary\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt"),
            format!("{drive}:\\Program Files (x86)\\Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt"),
        ] {
            let path = PathBuf::from(&prefix);
            if path.exists() {
                return path;
            }
        }
    }

    let default_steam = PathBuf::from(
        "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt",
    );
    if default_steam.exists() {
        return default_steam;
    }

    let documents = if let Ok(up) = env::var("USERPROFILE") {
        PathBuf::from(up)
            .join("Documents")
            .join("My Games")
            .join("Path of Exile 2")
            .join("Client.txt")
    } else if let Ok(home) = env::var("HOME") {
        PathBuf::from(home)
            .join("Documents")
            .join("My Games")
            .join("Path of Exile 2")
            .join("Client.txt")
    } else {
        return PathBuf::from("Client.txt");
    };

    if documents.exists() {
        return documents;
    }

    PathBuf::from("Client.txt")
}

fn item_from_clipboard(raw_text: String, league: Option<&str>) -> Item {
    let mut item = item_parser::parse_item_buffer(raw_text);

    if is_waystone_like(&item) {
        if let Ok(catalog) = hazards::load_hazard_catalog(hazard_catalog_path()) {
            item.hazards = hazards::check_waystone_hazards(&item.explicit_mods, &catalog);
        }
    }

    item.is_exchange = exchange::is_exchange_item(&item);
    item.exchange_category_id = if item.is_exchange {
        exchange::category_id_for_item(&item).map(str::to_string)
    } else {
        None
    };
    item.trade_url = if item.is_exchange {
        None
    } else {
        trade_search::marketplace_url_for_item(&item, league).ok()
    };

    item
}

fn looks_like_poe_item_buffer(raw_text: &str) -> bool {
    raw_text.contains("Rarity:") && raw_text.contains("--------")
}

fn is_waystone_like(item: &Item) -> bool {
    item.item_class
        .as_deref()
        .map(|item_class| {
            let normalized = item_class.to_lowercase();
            normalized.contains("waystone") || normalized.contains("map")
        })
        .unwrap_or(false)
}

fn hazard_catalog_path() -> PathBuf {
    env::var("RELIQUARY_BANNED_MODS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("src-tauri").join("banned_mods.json"))
}

fn zone_from_log_line(line: &str) -> Option<String> {
    if let Some(start) = line.find("[SCENE] Set Source [") {
        let rest = &line[start + "[SCENE] Set Source [".len()..];
        if let Some(end) = rest.find(']') {
            let name = &rest[..end];
            if name == "(null)" {
                return None;
            }
            return Some(name.to_string());
        }
    }
    None
}

fn emit_worker_status(app_handle: &tauri::AppHandle, worker: &'static str, message: String) {
    let _ = app_handle.emit("scan://worker-status", WorkerStatus { worker, message });
}

fn emit_worker_error(app_handle: &tauri::AppHandle, error: WorkerError) {
    let _ = app_handle.emit(
        "scan://worker-error",
        WorkerStatus {
            worker: "backend",
            message: error.to_string(),
        },
    );
}

fn create_listing_preview_window<R: tauri::Runtime>(
    app: &mut tauri::App<R>,
) -> Result<(), Box<dyn std::error::Error>> {
    if app
        .get_webview_window(LISTING_PREVIEW_WINDOW_LABEL)
        .is_some()
    {
        return Ok(());
    }

    let preview_window = WebviewWindowBuilder::new(
        app.handle(),
        LISTING_PREVIEW_WINDOW_LABEL,
        WebviewUrl::App("index.html?preview=listing".into()),
    )
    .title("Reliquary Listing Preview")
    .inner_size(LISTING_PREVIEW_WIDTH, LISTING_PREVIEW_HEIGHT)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .focusable(false)
    .shadow(false)
    .visible(false)
    .build()?;

    preview_window.set_ignore_cursor_events(true)?;
    Ok(())
}

fn position_listing_preview(
    main_window: &tauri::Window,
    preview_window: &tauri::WebviewWindow,
    anchor_top: f64,
) -> Result<(), String> {
    let main_position = main_window
        .outer_position()
        .map_err(|error| error.to_string())?;
    let main_size = main_window
        .outer_size()
        .map_err(|error| error.to_string())?;
    let monitor = main_window
        .current_monitor()
        .map_err(|error| error.to_string())?;

    let mut x = main_position.x as f64 + main_size.width as f64 + LISTING_PREVIEW_GAP;
    let mut y = main_position.y as f64 + anchor_top;

    if let Some(monitor) = monitor {
        let monitor_position = monitor.position();
        let monitor_size = monitor.size();
        let monitor_right = monitor_position.x + monitor_size.width as i32;
        let monitor_bottom = monitor_position.y + monitor_size.height as i32;

        if x + LISTING_PREVIEW_WIDTH > monitor_right as f64 - LISTING_PREVIEW_GAP {
            x = main_position.x as f64 - LISTING_PREVIEW_WIDTH - LISTING_PREVIEW_GAP;
        }

        x = x.clamp(
            monitor_position.x as f64 + LISTING_PREVIEW_GAP,
            monitor_right as f64 - LISTING_PREVIEW_WIDTH - LISTING_PREVIEW_GAP,
        );

        y = y.clamp(
            monitor_position.y as f64 + LISTING_PREVIEW_GAP,
            monitor_bottom as f64 - LISTING_PREVIEW_HEIGHT - LISTING_PREVIEW_GAP,
        );
    }

    preview_window
        .set_position(Position::Physical(PhysicalPosition::new(
            x.round() as i32,
            y.round() as i32,
        )))
        .map_err(|error| error.to_string())
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

use std::collections::HashMap;
use std::sync::OnceLock;

static WORLD_AREAS: OnceLock<HashMap<String, AreaMeta>> = OnceLock::new();

#[derive(Debug, Clone)]
struct AreaMeta {
    boss: Option<String>,
    act: Option<u32>,
    name: Option<String>,
}

fn init_world_areas() -> WorldAreaStatus {
    let path = world_areas_cache_path();
    let mut source = "empty";
    let mut fetch_error: Option<String> = None;

    let data = if world_areas_cache_is_fresh(&path) {
        read_cached_world_areas(&path).inspect(|_| {
            source = "cache";
        })
    } else {
        match fetch_world_areas_cache(&path) {
            Ok(map) => {
                source = "repoe";
                Some(map)
            }
            Err(error) => {
                fetch_error = Some(error);
                read_cached_world_areas(&path).inspect(|_| {
                    source = "stale-cache";
                })
            }
        }
    };
    let map = data.unwrap_or_default();
    let status = WorldAreaStatus {
        state: if map.is_empty() {
            "missing".to_string()
        } else {
            "ready".to_string()
        },
        source: source.to_string(),
        count: map.len(),
        cache_path: path.display().to_string(),
        error: fetch_error.clone(),
    };
    debug_log::append(
        "world-areas.init",
        serde_json::json!({
            "path": path.display().to_string(),
            "exists": path.exists(),
            "source": source,
            "count": map.len(),
            "has_g1_2": map.contains_key("G1_2"),
            "has_g1_town": map.contains_key("G1_town"),
            "cache_fresh": world_areas_cache_is_fresh(&path),
            "fetch_error": fetch_error,
        }),
    );
    let _ = WORLD_AREAS.set(map);
    status
}

fn read_cached_world_areas(path: &Path) -> Option<HashMap<String, AreaMeta>> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_world_areas(&text))
        .filter(|map| !map.is_empty())
}

fn world_areas_cache_is_fresh(path: &Path) -> bool {
    path.metadata()
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|modified| modified.elapsed().ok())
        .map(|age| age < REPOE_WORLD_AREAS_CACHE_TTL)
        .unwrap_or(false)
}

fn fetch_world_areas_cache(path: &PathBuf) -> Result<HashMap<String, AreaMeta>, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("Reliquary/0.1 world-areas")
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|error| error.to_string())?;
    let text = client
        .get(REPOE_WORLD_AREAS_URL)
        .send()
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .map_err(|error| error.to_string())?;
    let map = parse_world_areas(&text)
        .filter(|map| !map.is_empty())
        .ok_or_else(|| {
            "RePoE world_areas response did not parse into usable area metadata".to_string()
        })?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(path, text).map_err(|error| error.to_string())?;

    Ok(map)
}

fn read_world_areas() -> Option<&'static HashMap<String, AreaMeta>> {
    WORLD_AREAS.get()
}

fn area_boss(internal_id: &str) -> Option<String> {
    read_world_areas()
        .and_then(|map| map.get(internal_id))
        .and_then(|m| m.boss.clone())
}

fn world_areas_cache_path() -> PathBuf {
    if let Ok(base) = env::var("LOCALAPPDATA") {
        let dir = PathBuf::from(base).join("Reliquary");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("world_areas.json");
    }
    PathBuf::from("world_areas.json")
}

fn profile_state_path() -> PathBuf {
    let root = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("APPDATA").map(PathBuf::from))
        .unwrap_or_else(env::temp_dir);

    root.join("Reliquary").join(PROFILE_STATE_FILE)
}

fn parse_world_areas(data: &str) -> Option<HashMap<String, AreaMeta>> {
    let root: serde_json::Value = serde_json::from_str(data).ok()?;
    let obj = root.as_object()?;
    let mut map = HashMap::new();

    for (id, entry) in obj {
        let tags: Vec<String> = entry
            .get("tags")?
            .as_array()?
            .iter()
            .filter_map(|t| t.as_str().map(String::from))
            .collect();

        let is_map = tags.iter().any(|tag| tag == "map");

        let boss_path = is_map
            .then(|| {
                entry
                    .get("bosses")
                    .and_then(|b| {
                        b.as_str().map(|s| s.to_string()).or_else(|| {
                            b.as_array()
                                .and_then(|arr| arr.first())
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string())
                        })
                    })
                    .filter(|s| !s.is_empty())
                    .map(|s| extract_boss_name(&s))
            })
            .flatten();

        let act = entry
            .get("act")
            .and_then(|a| a.as_u64())
            .filter(|a| *a > 0)
            .map(|a| a as u32);

        let area_name = entry.get("name").and_then(|n| n.as_str()).map(String::from);

        map.insert(
            id.clone(),
            AreaMeta {
                boss: boss_path,
                act,
                name: area_name,
            },
        );
    }

    if map.is_empty() {
        None
    } else {
        Some(map)
    }
}

fn extract_boss_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() < 2 {
        return path.to_string();
    }
    let name = parts[parts.len() - 2];
    let name = name
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == '_')
        .trim_end_matches("MAP")
        .trim_end_matches("Boss")
        .trim_end_matches("__")
        .trim_end_matches('_');

    let mut result = String::new();
    for (i, ch) in name.chars().enumerate() {
        if i > 0 && ch.is_uppercase() && !result.ends_with(' ') {
            result.push(' ');
        }
        result.push(ch);
    }
    let result = result.trim().to_string();
    if result.is_empty() {
        return name.to_string();
    }
    result
}
