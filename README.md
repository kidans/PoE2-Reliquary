<h1 align="center">
  <a href="https://kidans.github.io/PoE2-Reliquary/"><img src="site/brand/banner.jpg" width="880" alt="Reliquary: one free overlay for Path of Exile 2, beside an open gilt casket" /></a>
</h1>

Reliquary is a lightweight desktop overlay for Path of Exile 2. It helps with item evaluation, trade awareness, currency rates, map tracking, campaign routing, per-zone timers, profile-aware map warnings, and Incursion Temple planning without needing to tab out of the game.

It runs as a transparent, always-on-top overlay using Tauri v2, with a Rust backend and a TypeScript/HTML/CSS frontend. The goal is simple: keep useful information close, stay out of the way, and avoid adding unnecessary overhead while you play.

Reliquary is local-first. It does not use OAuth, does not track personal data, and keeps user-specific settings and progress on your own machine. It only fetches current game data from trusted Path of Exile sources.

**[Download Reliquary for free](https://github.com/kidans/PoE2-Reliquary/releases/latest)** (the `.msi` is recommended) · [Report a problem](https://github.com/kidans/PoE2-Reliquary/issues/new) · [Contribute](CONTRIBUTING.md)

<a href="https://ko-fi.com/kidans"><img src="public/brand/kofi-cup.png" width="22" height="18" alt=""> <strong>Support Reliquary on Ko-fi</strong></a> · Your tips help us keep Reliquary ad-free and build new features. ❤️

**[Reliquary v0.5.2](https://github.com/kidans/PoE2-Reliquary/releases/tag/v0.5.2)** adds support for the standalone client and any install folder, and lets you choose the game log yourself. Update from the green button in the header or **Settings → Updates**. Every feature is free.

**Contributors welcome.** A copied item that Scan misreads, a corrected walkthrough step, or a small fix is a great first contribution. [Here's how to get started](CONTRIBUTING.md).

[Browse all v0.5.1 screenshots](public/readme/v0.5.1/README.md)

---

## Features

### Nordic Runic Interface

The nine tabs share a single vertical panel. Line Mode keeps the current activity and timer in a 40-pixel strip. Both use the accent and transparency you choose in Settings.

The theme only changes Reliquary's interface chrome. Path of Exile item art, currencies, rarity banners, class portraits, map imagery, and Temple room icons always keep their original pixels and colors.

Open a section to see more detail without leaving the current tab.

Long lists scroll inside the panel so you can keep the rest of the game in view.

### Quick Price Check Beta

Copy an item in Path of Exile 2 with `Ctrl+C`, and Reliquary parses it automatically. It identifies the item family, rarity, and modifiers, then checks live marketplace listings through the official `trade2` API.

Scan uses the [Exiled Exchange 2 v1.0.104 engine](https://github.com/Kvan7/Exiled-Exchange-2/tree/a025aebee21c7cda8076186806df482bba791204) ([MIT notice](LICENSES/EXILED-EXCHANGE-2-MIT.txt)). You do not need to run EE2. Review the checked filters, tier labels where available, and minimum and maximum values before searching. Identified rares and Waystones wait for **Search**. Currency scans compare offers, the value of your stack, hourly volume, seven-day trends and available tiers for your Scan league.

This feature is intentionally labeled beta while modifier matching and official trade deep-link behavior continue to be refined against more real item examples.

![Scan: Ornate Gauntlets with selected stats and live trade listings, seller names blurred](public/readme/v0.5.1/02-Scan.webp)

![Currency scan: what 18 Regal Orbs are worth, the weekly trend and exchange offers, seller names blurred](public/readme/v0.5.1/02b-Currency.webp)

### Currency Rates

Trade opens in **Categories → Currency**. Choose **Market Board** for rising and falling prices, or open Categories to change groups or see Favorites.

You can browse categories like currency, essences, fragments, runes, soul cores, catalysts, omens, unique equipment, unique relics, and more. Reliquary also includes sparkline trends, searchable exchange data, league-aware pricing, watchlist pins, and value comparisons across multiple quote currencies.

![Trade: currency prices in Exalted Orbs, with quantities and trends](public/readme/v0.5.1/03-Trade.webp)

### Profile

In **Profile → Import PoB/Text**, paste a Path of Building export code or readable build text. Reliquary keeps the snapshot locally and uses it to tailor map warnings. PoE.ninja character URL import and automatic refresh are no longer supported; existing snapshots are retained.

Keep the matching character open in PoB 2 for the first name match. A later import can keep the verified name when the character identifier and league still match. Re-import to refresh EHP, max hits, movement speed, charges and DPS. Select your main damage skill or enable **Include in Full DPS** before exporting. Reliquary reads PoB's calculations rather than estimating missing values.

![Profile: Path of Building defences and maximum hits, with no character name](public/readme/v0.5.1/01-Profile.webp)

### Atlas And Map Tracker Beta

Reliquary finds your `Client.txt` log on Steam or the standalone client and uses it to detect when you enter a map. If it can't find the log, choose it in **Settings → Game log**. From there, it shows key map details in a compact HUD strip, including waystone mod count, item rarity, pack size, rare monster chance, experience gain, mechanics, timers, and possible hazard indicators.

For area-only runs, Reliquary can also read the in-game Tab overlay through Windows OCR. This helps enrich map context when a waystone was not armed before entry. OCR is still heuristic, so the app shows confidence and evidence instead of silently pretending every read is perfect.

If a map contains mods that match your hazard catalog, Reliquary surfaces them as warnings before you commit to the run. Line mode shows the risk indicator so risky maps stay visible even when the full overlay is collapsed.

**Atlas → Ledger** lists your maps, times and deaths from the game's log, and compares maps with and without each modifier for the character you play. Patterns that could still be luck stay in the Ledger. The log can't tell which modifier caused a death.

**Atlas → My warnings** lets you flag a modifier, or a pair that is only dangerous together. Back in your hideout, Line Mode shows a short recap of the map.

Click the area title in Line Mode to open the checklist. Campaign zones use available walkthrough steps; endgame maps use your selected **Atlas → Focus** preset.

![Atlas: a Creek map with an extra fire damage warning for a build with 71% fire resistance](public/readme/v0.5.1/06-Atlas.webp)

![Ledger: maps, deaths and time per day, with recent maps](public/readme/v0.5.1/06b-Ledger.webp)

![Line Mode: one strip showing the Creek map, its timer and an extra fire damage risk](public/readme/v0.5.1/10-Line-Mode.webp)

![Line Mode opened out: the campaign checklist for The Cisterns](public/readme/v0.5.1/10b-Line-Checklist.webp)

### Campaign Tab

The Campaign tab brings your act timer, per-zone breakdown, campaign guide, and map run history into one dedicated view. It is split into two sub-tabs: Timer and Map Runs.

Open **Campaign → Timer** to see zone times and deaths for Acts I–VI. Earlier Interlude progress stays under **Legacy Interlude**. In Line Mode, click the current area title to open its walkthrough checklist.

![Campaign: Act V steps, act times and zone timer in The Cisterns](public/readme/v0.5.1/04-Campaign-Timer.webp)

Open **Map Runs** for the history of completed maps recorded locally.

### Temple Planner

In the Temple of Atziri planner, select a tile, choose a room and press **Place** to confirm.

You can place rooms on a 9x9 isometric grid, manage room types and tiers, track adjacency requirements, plan Generator power routing, inspect room hover details, simulate destabilization, and save layouts locally. It supports all 21 room types, including special mechanics such as Spymaster medallions, Sacrificial Chamber upgrades, Architect placement, effect modifiers, and diminishing returns.

When the game enters Vaal Ruins, compact mode can automatically switch into the Temple planner strip so the route summary stays visible until you enter the Temple itself.

![Temple: choosing a Garrison for a layout with 13 rooms](public/readme/v0.5.1/08-Temple.webp)

### Notes

The Notes tab adds a small local reminder board for links, checklists, and pinned tasks. Pinned or due notes can surface below line mode as a compact notification tray, useful for build reminders, shopping lists, or campaign/map chores without leaving the overlay.

Notes are stored locally and do not sync to any external account.

![Notes: a pinned checklist for the next map](public/readme/v0.5.1/05-Notes.webp)

### Data

![Data: source freshness and league catalog](public/readme/v0.5.1/07-Data.webp)

### Settings

Reliquary gives you control over how the overlay looks and behaves. The Settings tab includes sliders for accent hue, saturation, and panel transparency, so you can match the overlay to your display setup or personal taste. Warnings and hazards always stay red regardless of your chosen accent, so nothing important blends in.

Hotkeys for scanning item metadata, scanning waystone metadata, and opening trade searches are configurable to `Ctrl`, `Alt`, or any letter or digit key. Shortcuts that do not pass validation fall back to safe defaults automatically. All preferences are saved to your local machine and applied instantly.

Discord Rich Presence requests the activity name **PoE2 • Reliquary**. It is enabled by default and can be turned off in Settings. Names matched from the PoB window stay private. The activity can show an explicitly imported character name, level, class artwork, current campaign area, hideout, or map, elapsed area time, and confirmed OCR mechanics. Discord login and OAuth are not required; the integration talks only to the locally running Discord client.

![Settings: accent, transparency, hotkeys and Discord status](public/readme/v0.5.1/09-Settings.webp)

**Report a problem** prepares a report for GitHub. You see exactly what is in it, and nothing is sent unless you post it. Chat and your game log are never included.

### Game Lifecycle

Reliquary watches for the real Path of Exile 2 process at a low cadence. When PoE2 closes, the overlay clears its foreground UI and idles instead of continuing to publish stale Discord Rich Presence. When PoE2 starts again, Reliquary restores itself and resumes normal overlay behavior.

---

## Path of Exile 2 compatibility

**Ready for Path of Exile 2 1.0: Conquerors of Wraeclast.** The campaign guide covers Acts I–VI, from [domistae's PoE2 leveling guide](https://domistae.github.io/poe2-leveling/). Earlier Interlude progress remains separate. See the [release notes](RELEASE_NOTES.md) for testing scope and known limits.

---

## Tech Stack

- **Tauri v2** - Desktop shell with native webview support
- **Rust** - Parsing, workers, hotkeys, window management, caching, and API calls
- **Vite + TypeScript** - Overlay UI with custom CSS and no frontend framework
- **GSAP Core** - Bounded full-overlay motion; excluded from compact and backend hot paths

---

## Data Sources

Reliquary uses data from several official and community Path of Exile sources:

- [Official Path of Exile Trade API](https://www.pathofexile.com/trade2/search/poe2) - Live marketplace listings
- [PoE.ninja](https://poe.ninja/poe2/economy/) - Cached economy snapshots and exchange rates
- [PoE2DB](https://poe2db.tw/us/) - Item families, league discovery, and modifier tier data
- [RePoE](https://repoe-fork.github.io/poe2/) - World area metadata, mod data, and base item tags

---

## Development

This public repository hosts the downloads, site and an earlier source snapshot. The GitHub-generated source archives are not the v0.5.2 Windows build. To run v0.5.2, use the [EXE or MSI](https://github.com/kidans/PoE2-Reliquary/releases/tag/v0.5.2). For changes specific to a newer build, please start with an issue.

### Prerequisites

- Node.js + npm
- Rust + Cargo
- Windows 10+ as the primary target
- Linux support through Wine/Proton is experimental

### Commands

```bash
npm install
npm run dev
npm run build
npm run tauri:dev
npm run tauri:build
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

### CLI Modes

```bash
reliquary.exe sources --json
reliquary.exe leagues --json
reliquary.exe tiers --json
reliquary.exe debug-log --tail 40
```

### Environment Variables

| Variable | Purpose |
|---|---|
| `POE2_CLIENT_LOG` | Override the `Client.txt` path for development. |
| `RELIQUARY_BANNED_MODS` | Use a custom hazard catalog JSON file. |
| `RELIQUARY_POE2_LEAGUE` | Override the startup league. |
| `RELIQUARY_DEBUG_LOG` | Override the debug log path. |
| `RELIQUARY_DISCORD_APP_ID` | Optional override for Reliquary's built-in public Discord Application ID. |

---

## Credits & Inspiration

Reliquary builds on ideas, tools, data, and references from the Path of Exile community:

- **[Exiled Exchange 2](https://github.com/Kvan7/Exiled-Exchange-2)** - MIT License. Copyright (c) 2020 Alexander Drozdov
- **[Exile-UI](https://github.com/Lailloken/Exile-UI)** - MIT License. Copyright (c) Lailloken
- **[Sulozor](https://sulozor.github.io)** - Atziri Temple planner reference
- **[Fontshare / Boska](https://www.fontshare.com/fonts/boska)** - Local bundled UI font
- **[PoE2DB](https://poe2db.tw/us/)** - Wiki content licensed under [CC BY-NC-SA 3.0](https://creativecommons.org/licenses/by-nc-sa/3.0/). Copyright (c) 2014-2026 PoE2DB
- **[PoE.ninja](https://poe.ninja)** - Economy data and exchange rates
- **[domistae / poe2-leveling](https://domistae.github.io/poe2-leveling/)** - Campaign guide steps for Acts I–VI. MIT License. Copyright (c) 2026 domistae

---

## License

**[Reliquary](https://github.com/kidans/PoE2-Reliquary) © 2025–2026 Reliquary Contributors.** From v0.2.0, original Reliquary software is covered by the [Reliquary Noncommercial Software License](LICENSE). You can study, modify and share it for free under those terms. Selling it, paywalling it or bundling it with paid software requires separate permission. Keep the notices, credit the project and identify modified builds.

Original documentation and artwork are [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Credit the creators, link the license, describe changes and share adaptations on the same or compatible terms. [Earlier grants](LICENSES/Reliquary-legacy.txt) remain intact. Third-party code, data, fonts and game assets retain their own terms.

**Path of Exile Assets Disclaimer:**
Reliquary is an unofficial fan-made tool. It is not affiliated with, endorsed by, sponsored by, or approved by Grinding Gear Games. Path of Exile, Path of Exile 2, and related game content, trademarks, and assets are property of Grinding Gear Games.
