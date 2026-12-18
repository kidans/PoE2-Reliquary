# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Path of Exile 2 players on Windows, mid-session: campaigning through Acts I–VI, mapping in the endgame, or trading. They want answers (what is this item worth, how dangerous is this map, what do I do in this zone) without alt-tabbing out of the game. The site's visitor is that player deciding whether to install.

## Product Purpose

Reliquary is a free, local-first desktop overlay for Path of Exile 2 (Conquerors of Wraeclast, 1.0). The site's job, confirmed by the owner: win downloads. The live Market Board on the site stays as proof the app's data is real and current.

## Positioning

- Scan runs Exiled Exchange 2 v1.0.101's own engine (parser, filters, Trade2 queries, bulk exchange), embedded, not a reimplementation; side-by-side checks matched EE2's match counts, price order and exchange offers.
- One overlay covers price checks, poe.ninja stack values with currency tiers, Tab-overlay map OCR with build-aware danger warnings, Acts I–VI walkthrough with per-zone timers, Temple planner, notes and a compact Line Mode.
- Local-first: no account, build imported from a local Path of Building export.

## Operating Context

Runs beside the game on Windows (Tauri + Rust). Item scan via copy hotkey; map read via the game's Tab overlay; Client.txt for area tracking. Distributed as MSI and NSIS installers on GitHub Releases (kidans/PoE2-Reliquary). The site is GitHub Pages, deployed by `.github/workflows/update-market-feed.yml`, which also publishes the backup market feed under `/market-feed/`; the site's Market Board reads Supabase first, then that backup.

## Capabilities and Constraints

- Windows only. Free; official downloads never need a paid key.
- Market Board movers come only from measured snapshots (30m / 1d / 7d).
- EE2 parity is pinned to 1.0.101; other item types (weapons, uniques, gems, flasks, charms, jewels, tablets) were not compared side by side.
- Unofficial community project; not affiliated with Grinding Gear Games.

## Brand Commitments

- Name: Reliquary. Nordic runic identity (Elder Futhark tab marks, iron/bronze, dark UI) chosen by the owner because it fits PoE's themes; the owner wants it decorated, not "completely clean".
- Noncommercial software license; docs and artwork CC BY-NC-SA 4.0.

## Evidence on Hand

Real app screenshots in `public/readme/` (v0.2.0 Scan and Act VI timer; v0.1.8/v0.1.9 for other tabs). Live market feed. Download counts exist on GitHub but are small; no testimonials, press or user numbers — none may be invented.

## Product Principles

1. Show the overlay doing its job; claims only where the app proves them.
2. Honest limits stated plainly (beta, pinned EE2 version, Windows only).
3. One clear action: download the latest release.
