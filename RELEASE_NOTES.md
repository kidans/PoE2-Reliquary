# Release Notes

## v0.5.4 — Forgemarks, Bloodmarks and smarter scans

**Reliquary 0.5.4** adds Forgemarks & Bloodmarks prices, lets Scan read more items, and tidies up Line Mode.

- **Forgemarks & Bloodmarks:** The Trade tab has a new category with prices, icons and history for all 17 items, including Bloodvials, Eternal Gold, Undying Hide and Sovereign Iron.
- **Pale Sovereign's Demand:** Scan now reads the diamond's Affinity mods and searches for them, instead of matching any roll by name.
- **More items in Scan:** Sanguar Resin, Thread and Oil now find offers. Scan also recognizes 13 more uniques, including Goldshaper and Reverie, and 10 more currency items, including Bloodstone of Sevira and Starlit Ore.
- **Small prices:** Very cheap items in the Trade tab show their real price instead of 0.
- **Line Mode:** Maps with two rarity or pack size rolls no longer push numbers onto the warning line.

**Windows x64:** Click the green download button in the overlay or check Settings → Updates. For a manual install, choose the MSI (recommended) or setup.exe. Both downloads are signed for Reliquary's updater, not Windows Authenticode, so SmartScreen may still prompt.

[Optional support on Ko-fi](https://ko-fi.com/kidans)

### SHA-256

- `Reliquary_0.5.4_x64_en-US.msi`: `90cda3fbd421f80e6c7cc438f628279763ac01e47e393111837b2fab1b1fb7d9`
- `Reliquary_0.5.4_x64-setup.exe`: `999e2b60b154c199e4ecf98f6e21dd31c83317a557b08d4bee1071ce8758886e`

## v0.5.3 — Faster start and Trade tab

**Reliquary 0.5.3** opens faster, loads Trade prices sooner, and copes better with slow or dropped connections.

- **Faster start:** Reliquary no longer waits for a download before its window appears. On a slow connection that could freeze it for several seconds.
- **Faster Trade tab:** Prices no longer wait for every item icon to download. Your last Currency prices show right away and update in the background, and recent Market Board movers stay on screen while it checks for new ones.
- **Clearer connection errors:** If the trade site or poe.ninja can't be reached, Reliquary says so in plain words instead of showing a raw error. Price checks retry once, and the Trade tab keeps retrying while it's open.
- **Current league first:** On a new install, the Trade tab could open on Standard. It now opens on the current league.
- **Map mods with Tab:** Pressing Tab several times quickly no longer loses mods that were already read, and a read that gets stuck gives up after 8 seconds so you can try again.

**Windows x64:** Click the green download button in the overlay or check Settings → Updates. For a manual install, choose the MSI (recommended) or setup.exe. Both downloads are signed for Reliquary's updater, not Windows Authenticode, so SmartScreen may still prompt.

[Optional support on Ko-fi](https://ko-fi.com/kidans)

### SHA-256

- `Reliquary_0.5.3_x64_en-US.msi`: `16fccc8bf199a06841cdeb47d243f4a889781e9f382b65a8d6f88c347f54c225`
- `Reliquary_0.5.3_x64-setup.exe`: `da80342bdf3dee8b0fbf5515192c692c9e52f8c0fc0d46d1a5ada46dc8ff6280`

## v0.5.2 — Standalone client support

**Reliquary 0.5.2** fixes Reliquary for the standalone Path of Exile 2 client and for games installed in unusual folders.

- **Standalone client:** Map tracking, the campaign guide, the Ledger and the Temple line now work with the standalone client. Before, Reliquary only looked for the game's log in Steam folders.
- **Any install folder:** Reliquary now recognizes the game by its window as well as its folder, so price checks and map mods work wherever you installed it.
- **Choose your game log:** If Reliquary can't find the log, pick it in Settings → Game log. You can choose `Client.txt` or `PathOfExile.exe`, and there are hints on where to look.
- **Administrator notice:** If the game runs as administrator, Windows blocks Reliquary's hotkeys. Reliquary now tells you, and how to fix it.
- **Cleared logs:** Tracking keeps working if you clear or delete the game's log while playing.

If something still doesn't work with your install, use Settings → Report a problem.

**Windows x64:** Click the green download button in the overlay or check Settings → Updates. For a manual install, choose the MSI (recommended) or setup.exe. Both downloads are signed for Reliquary's updater, not Windows Authenticode, so SmartScreen may still prompt.

[Optional support on Ko-fi](https://ko-fi.com/kidans)

### SHA-256

- `Reliquary_0.5.2_x64_en-US.msi`: `61d7ff94e0020002e1716cd72d00d172e3f17fd263735ddf20519065f149f5e8`
- `Reliquary_0.5.2_x64-setup.exe`: `803ee41027448179d457b1febef3236bd0139e72d98c34ad45a866b4fa3e6f89`

## v0.5.1 — Campaign guide updated for 1.0

**Reliquary 0.5.1** brings the campaign guide up to date for Path of Exile 2 1.0 and fixes a Temple line that wouldn't go away.

- **Campaign guide:** Acts I–VI now follow [domistae's PoE2 leveling guide](https://domistae.github.io/poe2-leveling/), updated for 1.0. Acts I–IV have corrected bosses, routes and rewards, and Acts V and VI are more detailed.
- **Conquerors steps:** League battles and recruits are in the guide, marked "league". They're hidden if your league is Standard or Hardcore.
- **Towns and side areas:** The guide moves on to a town's next visit once you tick the required steps for this one. Side areas such as Mausoleum of the Praetor show their parent zone's steps.
- **Your progress:** Ticked steps carry over where the same step is still in the guide. A few that changed may need ticking again.
- **Temple line fixed:** It appears only in Vaal Ruins and Atziri's Temple. Before, it could stay on screen after you left and hide the campaign guide.

Domistae notes that the Act V and VI pages haven't been checked step by step in game yet. If a step looks wrong, use Settings → Report a problem.

**Windows x64:** Click the green download button in the overlay or check Settings → Updates. For a manual install, choose the MSI (recommended) or setup.exe. Both downloads are signed for Reliquary's updater, not Windows Authenticode, so SmartScreen may still prompt.

[Optional support on Ko-fi](https://ko-fi.com/kidans)

### SHA-256

- `Reliquary_0.5.1_x64_en-US.msi`: `5f8927744c1d870387003fcfb3221e1eddd13c6b9740ca60da48247c586b5a6f`
- `Reliquary_0.5.1_x64-setup.exe`: `7cc4b0da3584d5dda9cfbb22040afb06b56b1bbba528f39a33d0be3bc6a0c17d`

## v0.5.0 — Map ledger and personal warnings

**Reliquary 0.5.0** learns from your own maps. It keeps a ledger of every map you run, shows which modifiers you tend to die to, and warns you when they come up again.

- **Map ledger:** Atlas has a new Ledger page with your maps, times and deaths, read from the game's own log on your PC.
- **Warnings for your character:** Reliquary compares maps with and without a modifier for each character. If a pattern could still be luck, it stays in the Ledger and doesn't interrupt your map.
- **My warnings:** Flag any modifier yourself, or a pair that is only dangerous together.
- **Map recap:** Back in your hideout, Line Mode shows how long the map took and how often you died. After a death, you can flag its modifiers from Atlas.
- **Report a problem:** Settings can prepare a report for GitHub. You see exactly what is in it, and nothing is sent unless you post it. Chat and your game log are never included.
- **Item data updates:** New Exiled Exchange 2 items and modifiers can now arrive without a new Reliquary version. They are signed, checked before use, and start with your next scan.
- **Easier to read:** Small text is larger and clearer over the game.
- **Fixes:** Campaign clocks stop when the game closes. Holding a hotkey no longer triggers it repeatedly. The overlay reacts faster when you switch windows. Settings points out hotkeys that clash with WASD movement.

Ledger warnings need a map's modifiers, so scan your waystone or open the Tab map before you start. They show what your deaths have in common, not what killed you.

**Windows x64:** Click the green download button in the overlay or check Settings → Updates. For a manual install, choose the MSI (recommended) or setup.exe. Both downloads are signed for Reliquary's updater, not Windows Authenticode, so SmartScreen may still prompt.

[Optional support on Ko-fi](https://ko-fi.com/kidans)

### SHA-256

- `Reliquary_0.5.0_x64_en-US.msi`: `0bacfee36f0f1a07e3cba3541abe3a6b6dc5a9a1cf20c65255f6a09685e5d90c`
- `Reliquary_0.5.0_x64-setup.exe`: `1d087940d075776fdbec892d3ab3a7bf518b65c6968551506c0e7902754d7ec6`

## v0.4.0 — Vertical overlay and Scan filters

**Reliquary 0.4.0** brings all nine tabs into one narrow, transparent overlay. Line Mode uses the same colors and controls in a 40 px strip.

- **Scan:** See selected filters, item rolls, known equipment tiers and editable search bounds before the listings. Properties include Runic Ward. The corruption toggle gets its own space instead of squeezing the rolls out of view. Currency scans still lead with the value of your stack. Search now follows your accent color. Moving directly from filters to Search no longer submits twice.
- **Trade:** Opens in Categories with Currency selected. Market Board and Favorites remain available.
- **Profile and Atlas:** Repeat PoB imports can keep a previously verified character name when the export ID and league match. Keep a new character open in PoB 2 for the first match. Window-derived names stay out of Discord.
- **Temple:** Pick a tile, choose a room and confirm with Place.
- **Settings:** The Ko-fi cup opens our optional tip page in your browser. Every feature stays free.
- **Discord:** Rich Presence now requests the activity name **PoE2 • Reliquary**.

**Windows x64:** Click the green download button in the overlay or check Settings → Updates. For a manual install, choose the MSI (recommended) or setup.exe. Both downloads are signed for Reliquary’s updater, not Windows Authenticode. SmartScreen may still prompt. Packaged app payloads were tested separately from installation; clean installation and in-place upgrade were not exercised.

[New screenshots](https://github.com/kidans/PoE2-Reliquary/tree/main/public/readme/v0.4.0) · [Optional support on Ko-fi](https://ko-fi.com/kidans)

### SHA-256

- `Reliquary_0.4.0_x64_en-US.msi`: `ed784c6930ef87f9135e766376fbb41b35498431e902f180fc7f359211cf5b5f`
- `Reliquary_0.4.0_x64-setup.exe`: `e5b3cdba35c844ab61cfcaf2871a1824e1905566342eee489b20d4714ce10a02`

## v0.3.3 — Path of Building 2 profiles

- **Character names.** Keep the matching character open in PoB 2 when importing. Reliquary checks the export against the open character locally. If it can't match, Profile and Atlas use a build title or a descriptive label instead of “Imported build”. Names matched from the PoB window aren't sent to Discord.
- **Calculated stats.** Profile shows EHP, max hit by damage type, signed movement speed, and current and maximum Endurance, Frenzy and Power charges.
- **Skill damage.** Profile reads PoB's selected skill or Full DPS breakdown. If a non-damaging skill shows zero, select a damaging main skill or enable **Include in Full DPS** in PoB, then generate a new code.

**Re-import your build** to populate the new fields. Existing snapshots don't contain the original export.

**Update:** Use the download button in the header or Settings → Updates on v0.3.0 or newer. Earlier versions require a manual install using the same installer type as before.

**Known limits:** A clean-machine MSI upgrade has not been verified. Campaign timer totals may include time since the last recorded area when the game is closed.

## v0.3.2 — No terminal window at launch

- **No more terminal window.** Reliquary no longer opens a terminal window when it starts, including when it reopens after an update. Its command-line tools (for example `reliquary leagues`) still print when run from a terminal.
- **Update from the header.** If you run v0.3.1, the green download button in the header offers this version. v0.3.0 offers it under Settings → Updates.

**Known limits:** The MSI's in-place update has not yet been tested on a clean machine. Campaign timer totals may include time since the last recorded area when the game is closed.

## v0.3.1 — Update button in the header

- **Update button.** When a new version is ready, a green download button appears in the header next to Line Mode and close. Click it to install; it stays hidden when Reliquary is up to date. Settings keeps its Updates card for checking by hand.
- **First self-update.** If you run v0.3.0, Reliquary offers this version itself under Settings → Updates. Earlier versions still need a manual install.

**Known limits:** The MSI's in-place update has not yet been tested on a clean machine. Campaign timer totals may include time since the last recorded area when the game is closed.

## v0.3.0 — Reliquary updates itself

- **Signed self-updates.** Reliquary checks GitHub for a new release 45 seconds after launch and every 6 hours. When one is ready, Settings shows an Updates card and the Settings tab is marked. Nothing installs until you click **Install**: Reliquary then downloads the update, verifies its signature against the key built into the app, closes, installs and reopens. Updates that are not signed with Reliquary's key are refused. Settings and progress are kept.
- **Tauri 2.13.** The window and WebView layer underneath the overlay was upgraded. Hotkeys, the overlay, map reading and campaign tracking were rechecked in game.
- **Debug log.** Every browser hand-off (Open trade, the trade hotkey, source links) is recorded in the debug log with what triggered it.

**Install v0.3.0 by hand once.** Earlier versions cannot update themselves. Install it the same way you installed your current version: if you used setup.exe, use setup.exe again, so you do not end up with two copies. From v0.3.0 on, updates install from Settings.

**Known limits:** Updating was tested end to end with the setup.exe installer; the MSI uses the same signed update but its in-place upgrade was not tested on a clean machine. Campaign timer totals may include time since the last recorded area when the game is closed.

## v0.2.1 — Exiled Exchange 2 v1.0.104

- **Scan now runs Exiled Exchange 2 v1.0.104.** The English parser, filter presets, Trade2 queries and bulk exchange were re-imported from EE2 v1.0.104 (MIT), including its updated item and stat catalogs (4,574 items, 3,109 stat groups) and its newer filter defaults.
- **Renamed uniques are found again.** English lookups for items whose display name differs from their trade reference (for example Byrnabas, Splinter of Lorrata, The Road Warrior) failed in v0.2.0; they now resolve by both names.
- **Projected Mirage.** Copies that still say Mirage Archer price as Projected Mirage.
- **More EE2 test coverage.** 30 of EE2's 32 sample items now run through Reliquary's parser, presets and rendering, alongside catalog parity checks against EE2's own release.

**Known limits:** Reliquary does not update itself yet. Install v0.2.1 the same way you installed v0.2.0: if you used setup.exe, use setup.exe again, so you do not end up with two copies. Upgrading in place was not tested on a clean machine. Campaign timer totals may include time since the last recorded area when the game is closed.

## v0.2.0 — Ready for Path of Exile 2 1.0: Conquerors of Wraeclast

- **Scan now runs Exiled Exchange 2 v1.0.101's own engine.** The English parser, filter presets, Trade2 queries, seller grouping, listing previews and bulk exchange use EE2 code (MIT), with Reliquary's own controls and rate-limited transport. A running EE2 is not required. In side-by-side checks on Conquerors of Wraeclast, both apps returned 39 Regal Orb offers and 48 Orb of Augmentation offers. Separate searches sometimes differed in totals, ordering or individual listings. Reliquary applies a Waystone's tier filter where EE2 left it blank.
- **Bulk currency values.** Exchange scans show EE2's poe.ninja block: unit price, 7-day spread and trend, volume per hour, your stack and full-stack value, and the other tiers of the same item (Regal, Greater Regal, Perfect Regal). Prices are cached per league; another league's prices are never used.
- **Acts V and VI.** The Campaign tab times and counts deaths for the 1.0 Acts V and VI, using area IDs confirmed in real Client.txt logs. Walkthroughs for both acts are included, written from conquestcapped.com's 1.0 guides. Act VI's world map is no longer counted as Legacy Interlude. Earlier Interlude progress stays under Legacy Interlude.
- **Map reading.** Tab OCR uses Windows' built-in text recognition in a rewritten module. Screenshots are only saved when `RELIQUARY_OCR_DEBUG_DIR` is set.

**Contributors welcome.** See [CONTRIBUTING.md](CONTRIBUTING.md) for reporting and testing guidance. Official downloads are free. The [new noncommercial terms](LICENSE) cover original software and CC BY-NC-SA 4.0 covers original documentation and artwork. Earlier grants and third-party licenses remain intact.

**Known limits:** Scan uses EE2 v1.0.101. Not every item class has been compared side by side. Campaign timer totals may include time since the last recorded area when the game is closed.

## v0.1.9 — Conquerors of Wraeclast compatibility update

- Refreshes Scan's English item and stat data from Exiled Exchange 2 v0.16.5, retaining supplemental Trade IDs from the previous catalog. New launch-only filters and context-dependent modifiers are not fully covered.
- The league picker uses official leagues on Scan and the public PoE.ninja economy league list on Trade. Market Board can fall back to its own published league catalog when live discovery is unavailable. The Market selection is saved separately.
- Profile import supports local Path of Building export codes and readable build text. PoE.ninja character URL import and refresh have been retired because the profile API is not available to third-party apps. Existing profile snapshots are retained.
- Click the area title in Line Mode for a campaign checklist or the selected Atlas Focus checklist in endgame maps.
- **Campaign helper:** The new Act V/VI walkthroughs are not included. The live RePoE metadata can identify new zones by name, but final-act progression has not been verified against live client logs. Existing progress remains intact and is not reassigned to the new acts.

## v0.1.6 - Notes, Temple Compact Flow, And Scrollbar Polish

This release finishes the Nordic runic polish pass that followed `v0.1.5`. It adds local notes, improves Temple line-mode behavior, cleans up process lifecycle handling, and replaces the last noisy scroll behavior with a single app-owned Nordic scrollbar layer.

### Added

- Added a local **Notes** tab for reminders, links, and checklist-style tasks.
- Added pinned/due note surfacing under compact line mode with an expandable notification tray.
- Added automatic Temple compact-line activation when entering Vaal Ruins, persisting until the Temple area is reached.
- Added low-cadence PoE2 lifecycle handling so Reliquary idles when the real game process closes and restores when it starts again.
- Added app-owned Nordic scrollbar assets for vertical and horizontal scroll surfaces.
- Added the corrected Atziri chamber icon and source-backed Temple line-mode metadata.

### Improved

- Tightened the custom scrollbar runtime so only intentional scroll panes receive rails.
- Ignored tiny card overflow below the meaningful threshold, removing decorative duplicate scrollbars in Profile, Atlas, Temple, Notes, and Trade.
- Kept the custom scrollbar thinner and closer to the approved etched-rail mockup without falling back to the native WebView bar.
- Polished Notes layout, checklist handling, pin/unpin behavior, compact notification counts, and line-mode expansion.
- Improved compact line-mode spacing, timer alignment, OCR/mechanic text behavior, and map-risk display.
- Improved Discord Rich Presence lifecycle behavior so stale activity does not continue after PoE2 exits.

### Fixed

- Fixed unnecessary scrollbars appearing on cards that could only nudge by a few pixels.
- Fixed nested/duplicate scrollbars caused by parent shell elements being treated as scroll hosts.
- Fixed Notes pin checkbox behavior and prevented unpinning from deleting notes.
- Fixed compact note notification alignment in campaign line mode.
- Fixed the Atziri chamber using the wrong Temple icon.
- Fixed several compact line-mode spacing regressions around the map name, timer, OCR count, mechanics, and risk lane.

### Verification

Release gates for this build include:

- `npm test`
- `npm run build`
- `graphify update . --force`
- `npm run tauri:build`

### Known Beta Areas

- **Quick Price Check** remains beta while official-trade modifier coverage continues to improve.
- **Atlas OCR** remains beta and depends on game UI scale, overlay placement, and Windows OCR behavior.
- **Notes** are local-only in this release and do not sync between machines.
- Linux/Wine support remains experimental.

## v0.1.5 - Nordic Runic Interface And Motion

This release promotes Reliquary's experimental Nordic runic direction into the production overlay. It focuses on visual identity and interaction quality without moving parsing, OCR, hotkeys, compact mode, or marketplace work into the animation layer.

### Added

- Added a complete Nordic runic interface theme across Profile, Scan, Trade, Campaign, Atlas, Data, Temple, and Settings.
- Added eight distinct Elder Futhark-inspired bindrunes for the floating navigation spine, with normal labels and tooltips retained for clarity.
- Added deterministic SVG generation for the canonical rune set, modern letter aliases, navigation bindrunes, and a machine-readable manifest.
- Added GSAP-powered cursor aura, cancellable tab transitions, first-level card reveals, sliding toggle medallions, and restrained button traces.
- Added a dedicated etched-vector treatment for the 40px compact line mode using seamless rails and mirrored end caps.
- Added source-contract tests for rune assets, motion policy, compact sizing, and map-only truncation behavior.

### Improved

- Expanded the empty Scan state to use the full available panel instead of leaving a visually dead lower region.
- Kept campaign, hideout, and other non-map compact text centered and allowed it to use the full lane before truncating.
- Restricted constrained compact truncation to detailed endgame map data, where indicators and risk context share the line.
- Kept campaign checklist expansion visually attached to compact mode while restoring exactly 40px when collapsed.
- Preserved the last populated 30-minute Market Board when a flat comparison produces no movers.
- Updated Discord Rich Presence badge handling to use the published Reliquary asset.
- Preserved all Path of Exile item, currency, rarity, class, map, and Temple artwork outside the theme system.
- Added reduced-motion fallbacks for panel choreography, cursor aura, compact pulses, sweeps, chips, timers, and marquee text.

### Verification

Release gates for this build include:

- `npm test`
- `npm run build`
- `npm audit --omit=dev`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `npm run tauri:build`

### Known Beta Areas

- **Quick Price Check** remains beta while official-trade modifier coverage continues to improve.
- **Atlas OCR** remains beta and depends on game UI scale, overlay placement, and Windows OCR behavior.
- Linux/Wine support remains experimental.

## v0.1.4 - Atlas Context, Profile Import, And Release Hardening

Compared with `v0.1.3`, this release adds the Atlas map-context system, profile-aware warning foundations, expanded compact line mode, stronger release hardening, and a larger test suite.

### Added

- Added the **Profile** tab with PoE.ninja character URL import and PoB-code fallback parsing.
- Added profile persistence so imported build snapshots survive app restarts.
- Added Atlas map-context state that combines `Client.txt`, armed waystones, OCR evidence, map timers, deaths, and hazard summaries.
- Added Windows Tab-overlay OCR for area-only map enrichment when a waystone was not armed before entering a map.
- Added OCR evidence/debug capture plumbing for diagnosing bad reads.
- Added compact line-mode indicators for rarity, pack size, rare monster chance, experience gain, map mechanics, timer, and risk reasons.
- Added profile-aware line-mode severity glow for map risk.
- Added persisted Atlas run history and map-run summary data.
- Added exchange watchlist state and frontend tests.
- Added local Boska font assets so the UI no longer depends on Fontshare at runtime.
- Added stricter release gates and documented release-readiness checks.

### Improved

- Hardened official trade, PoE.ninja, PoE2DB, RePoE, and exchange fetches with bounded request timeouts.
- Hardened external URL opening with an allowlist for trusted Path of Exile data/source hosts.
- Added a Tauri CSP instead of shipping with CSP disabled.
- Tightened custom scan hotkey behavior so simulated copy scans do not reuse stale clipboard text.
- Kept Scan marketplace repeat checks cache-aware to reduce duplicate official trade calls.
- Updated README wording around beta features, local-first behavior, data sources, and current release scope.
- Updated internal design guidance to match the current OLED/accent-hue UI direction.

### Fixed

- Fixed the release hygiene blocker where `rust-version = "1.77"` conflicted with `std::sync::LazyLock`.
- Fixed clippy release gate failures across Rust modules.
- Fixed stale README encoding artifacts from earlier docs.
- Fixed local font/CSP conflict risk by vendoring Boska.
- Fixed display precision for small normalized currency values.

### Verification

Release gates run for this build:

- `npm test`
- `npm run build`
- `cargo test --manifest-path src-tauri\Cargo.toml`
- `cargo fmt --manifest-path src-tauri\Cargo.toml --check`
- `cargo clippy --manifest-path src-tauri\Cargo.toml --all-targets -- -D warnings`
- `npm audit --omit=dev`
- `cargo audit`
- `npm run tauri:build`

`cargo audit` completed with exit code 0. It reports allowed warnings from transitive upstream crates, primarily GTK/unic maintenance advisories inherited through the desktop dependency tree. No blocking vulnerability exit was reported for this build.

### Known Beta Areas

- **Quick Price Check** remains beta. Modifier tiering and official trade deep-link behavior are improving, but real-item coverage is still being expanded.
- **Atlas OCR** remains beta. It is useful for area-only map context, but OCR depends on game UI scale, overlay placement, and local Windows OCR behavior.
- Linux/Wine support is experimental.
