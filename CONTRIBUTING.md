# Contributing to Reliquary

Welcome! You don't need to write code to help. If Scan missed a modifier or a walkthrough sent you to the wrong zone, [open an issue](https://github.com/kidans/PoE2-Reliquary/issues/new). A small, reproducible example is more useful than a whole log.

## What to include

- **Scan:** Copy the item in game with `Ctrl+C` and paste the unedited item text into a fenced code block. Include the league, seller settings, selected filters, and what you expected. For a currency, note the exact tier and stack size. Prices change, so include the time of the check.
- **Campaign:** Give the patch, act, area, and step. Describe what actually happened and link to the source of a correction. Use your own wording rather than copying another guide.
- **Overlay:** Include your Reliquary version, Windows version, display scaling, and the shortest steps that reproduce the problem. A cropped screenshot helps.

Leave out private messages, account names, tokens, full logs, and personal paths. If you can't share a capture safely, describe the problem instead. Never attach an installer to a bug report.

## Sending a change

1. Fork the [public repository](https://github.com/kidans/PoE2-Reliquary), branch from `main`, and keep the change focused. For a large feature, discuss it in an issue first.
2. Follow the [development instructions](README.md#development). Keep Reliquary external to the game: no process injection, memory access, game file changes, or automated gameplay. Respect service rate limits.
3. Use real, privacy-safe captures for item regressions. Keep automated tests offline. For code changes, run the checks below from the repository root and exercise the changed path in the desktop app.

```sh
npm ci
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri:dev
```

4. Open a pull request describing the problem, the fix, and what you actually tested. Mention anything you couldn't verify. For UI changes, include before and after screenshots. Don't commit generated installers or local settings.

## Credit and reuse

By submitting a contribution, you agree to license your original code under the [Reliquary Noncommercial Software License](LICENSE) and your original documentation and artwork under [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). You keep your copyright. Only submit work you have permission to share. Preserve existing notices and identify the creator, source URL, license and changes for third-party material. Game content, community data, fonts and upstream code retain their own terms.

Suggested credit for a fork: **Based on [Reliquary](https://github.com/kidans/PoE2-Reliquary) by the Reliquary Contributors. Modified by [your name]: [what changed].** This credit doesn't replace the required notices. Please make clear that a fork is unofficial. [Official builds](https://github.com/kidans/PoE2-Reliquary/releases/latest) are free.
