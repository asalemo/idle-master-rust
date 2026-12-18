# Idle Master Rust 2.1.0

Idle Master checks your Steam badges for remaining card drops and works through your games one at a time. Choose a game to start, or let the queue move on when a counter stalls.

## What’s new

Open **Diagnostics → Library audit** to see why a game is missing from the queue. Compare badges with your Steam library, filter by reason, or check an AppID without starting a game.

- Desktop scans continue beyond 24 unclear counters. Finish early to keep the results already confirmed.
- The optional ten-minute cache saves confirmed counts as the scan progresses.
- Diagnostics reports unreadable badge rows. Temporary network failures and Steam rate limits trigger bounded retries.

[Library audit](https://github.com/asalemo/idle-master-rust/wiki/Library-audit) (English) · [Audit de la bibliothèque](https://github.com/asalemo/idle-master-rust/wiki/Audit-de-la-bibliotheque) (français)

## Download

| System | Installer | Portable |
| --- | --- | --- |
| Windows x64 | [Windows installer (.msi)](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-win32-x64.msi) | [ZIP](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-win32-x64.zip) |
| macOS · Apple Silicon | [Mac disk image (.dmg)](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-darwin-arm64.dmg) | [Archive](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-darwin-arm64.tar.gz) |
| Linux x64 | [Ubuntu 24.04 (.deb)](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-linux-x64.deb) | [AppImage](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-linux-x64.AppImage) · [Archive](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/IdleMaster-2.1.0-linux-x64.tar.gz) |

Windows and Linux builds are unsigned. The Mac app is not notarized. [Verify your download](https://github.com/asalemo/idle-master-rust/releases/download/v2.1.0/SHA256SUMS.txt) before installing.

[Getting started](https://github.com/asalemo/idle-master-rust/wiki/Home) · [Guide en français](https://github.com/asalemo/idle-master-rust/wiki/Accueil) · [English demo](https://github.com/asalemo/idle-master-rust#readme) · [Démo en français](https://github.com/asalemo/idle-master-rust/blob/main/docs/README.fr.md)
