# Idle Master Rust 2.0.0-rc.5

[Published releases](https://github.com/asalemo/idle-master-rust/releases) · [First run](GUIDE.md#english) · [Français](README.fr.md) · [Release notes](RELEASE.md) · [Performance](BENCHMARK.md)

Idle Master displays the Steam games with card drops left. Pick a cover, check the badge count and review the queue. The bar at the bottom follows the running game while you browse. It shows estimated drops and how long the count has stayed unchanged. **Diagnostics** explains interruptions. Steam alone determines card awards.

## Test builds

Download the **IdleMaster-release** artifact from a successful [test/rc5 workflow](https://github.com/asalemo/idle-master-rust/actions/workflows/rust-desktop.yml?query=branch%3Atest%2Frc5). Sign in to GitHub to download artifacts. They expire after 14 days. The branch does not publish releases.

In **Settings → Rotation profile**, choose Balanced (initially 60 min), Quiet (2 h), Large library (initially 30 min with yield sorting) or a fixed delay. Existing delays stay fixed. Diagnostics distinguishes Steam playtime from local process activity. Two passes without drops defer a game for 24 hours. Retry it at any time.

See [rotation and statistics](GUIDE.md#rotation-and-statistics) for adaptive limits, inventory totals, possible boosters, optional preview caching and automatic queue recovery. Linux x64 users can also test the AppImage.

## Try the release candidate

Start with Steam Guard QR sign-in or a saved session. One game runs at a time. Existing Steam games are skipped and the queue continues with a warning when other games are active. New profiles use one hour without a counter change. Existing settings are preserved. See [local checks and background games](GUIDE.md#diagnostics-without-signing-in).

Browse the library as soon as the first privacy check finishes. You can search while counters are checked. **Start** becomes available when the final selection is ready. Diagnostics separates known sale badges from unreadable game counters.

The [inventory and rotation test](GUIDE.md#verify-cards-and-rotation) compares a badge decrease with new matching cards in your Steam inventory. An incomplete inventory leaves the decrease unconfirmed. Use the tray button to keep a pass running in the background. Login startup, notifications and 30-day history are optional.

Check the suggested sign-in method and choose **Read badges**. Idle Master automatically checks up to 24 non-private games with unclear counts against their individual badges. **Diagnostics** shows the result and lets you run a full check.

1. From the extracted workflow artifact, choose the installer or portable package for your system. Verify its SHA-256 against `SHA256SUMS.txt`. Extract portable packages into a new folder.
2. Choose the Windows x64 MSI, Apple Silicon DMG or Ubuntu 24.04 x64 DEB. To run the portable version, open `idle-master-desktop.exe` on Windows, `Idle Master.app` on macOS or `./idle-master-desktop` on Linux. See [installation and platform notes](GUIDE.md#english).
3. Choose **Diagnostics** to check local files, Steam library access, detected activity and rotation without signing in. The CLI equivalent for library access and activity is `idle-master-cli local-check`.
4. Sign in only when ready for a live check. **Select only this game** and review the selection before **Start**. Browsing and reading badges start no game. Steam artwork requests use public AppIDs with credentials omitted. Disable them in Settings before connecting if preferred.

The desktop supports French, English, German, Italian, Spanish, Portuguese, Simplified Chinese, Japanese, Korean and Russian. Switch languages in Settings. Libraries show up to 100 covers per page. Selection and search include all pages. Rust runs independently of the older C# version. Windows and Linux builds are unsigned. The macOS application has an ad hoc signature and is not notarized. A live account test is still required before a stable release.

**Settings → Updates** checks the latest stable Rust release for the current system on GitHub. Automatic checks are opt-in, run at most once after a successful badge preview per app launch. The update client sends no Steam data. This release candidate offers manual downloads only.

## Project and credits

Idle Master Rust is an independent Rust and Tauri rewrite inspired by [Idle Master Extended by Jonas Nilson](https://github.com/jonas-med-ett-s/idle_master_extended) and [Idle Master by jshackles](https://github.com/jshackles/idle_master). Development began on the [Windows fork](https://github.com/asalemo/idle_master_extended_updated/tree/rewrite/rust). This project keeps its [GPL version 2 license](LICENSE). The Steamworks runtime is supplied by Valve under separate terms. The downloads include third-party notices. The project is unaffiliated with Valve.

## Build and verify

From this directory with the [native prerequisites](#standalone-desktop-preview), run `node build-native.mjs --release --verify`. This compiles both programs, checks synthetic queue recovery, packs and extracts the archive, and replays the extracted CLI's simulation in a headless browser. Install Edge or set `BROWSER_CHANNEL=chrome` for Chrome. The test intercepts network requests and substitutes the Tauri bridge. It does not automate the native Steam sign-in window. Use `idle-master-cli simulate` for a terminal simulation.

Add `--installer` to create and inspect the native package. For Windows packaging, install the WiX build tool locally with `dotnet tool install wix --version 5.0.2 --tool-path target/wix --add-source https://api.nuget.org/v3/index.json`. Linux packaging uses dpkg-deb and desktop-file-utils. macOS packaging uses hdiutil and codesign. Run `node packaging/test.mjs` to check version consistency and the signing safeguards from a source checkout. Both portable and native packages include the offline guide. The [distribution notes](https://github.com/asalemo/idle-master-rust/blob/test/rc5/packaging/README.md) cover trusted builds.

## Optional queue recovery

**Resume on open** is a separate opt-in. It permits Steam validation at startup and a live launch after a ten-second countdown only for a valid saved queue. **Stop** turns it off.

In Settings, **Save the queue if interrupted** is off by default. It is independent of saving a Steam login. Under **Saved session** the engine keeps one snapshot at game boundaries using DPAPI, Keychain or Secret Service. Only the account number, ordered pending AppIDs and timestamp are included. No raw session or diagnostic text goes into this record. The snapshot expires for reuse after 24 hours. A matching account and a fresh eligibility check are required. Restore loads the remaining selection for review. Resume starts a fresh pass with new timers. Completion, **Delete saved queue**, disabling recovery or the CLI forget command clears the live snapshot. Expiration alone does not erase it. Temporary sessions and C# imports cannot opt in.

The recovery test uses a disposable home and interrupts its own synthetic process. Startup checks that the CLI and runtime exist and are nonempty without opening Steam or reading credentials.

## Windows x64

Use stable Rust (MSVC), Visual Studio C++ build tools and PowerShell. From the repository root run

```powershell
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
.\build-windows.ps1
.\target\debug\idle-master-cli.exe --help
```

The script places the matching Steamworks DLL next to the executable. It only runs the help command.

## Standalone desktop preview

Build on the target OS with stable Rust, Node.js 22.12+ and npm. No C# application or .NET runtime is required. Run `node build-native.mjs` from the repository root. This creates a development build under `target/native`. Keep the desktop executable, CLI and Steamworks library together. Use a graphical session with the Steam desktop client running under the same account for live tests.

| Target | Build prerequisites | Optional saved session |
| --- | --- | --- |
| Windows x64 | MSVC, Windows SDK, WebView2 | DPAPI |
| macOS | Xcode command line tools | Keychain |
| Linux x64 | See the Ubuntu 24.04 dependencies in [the native workflow](https://github.com/asalemo/idle-master-rust/blob/test/rc5/.github/workflows/rust-desktop.yml) | Secret Service over the session bus |

Launch `idle-master-desktop` (with the .exe suffix on Windows). Native build tests do not establish that Steam will award cards or that a specific account works on every system.

1. Choose **Steam QR code** or **Manual entry**. A `sessionid` alone cannot authenticate a Steam account. Manual mode accepts your own Steam Community `steamLoginSecure` value locally. Never share it or enter a Steam password in this field.
2. Leave **Remember on this device** unchecked for a temporary session. Switching away from this source clears the in-memory session. Saving requires an available system vault. No plaintext fallback is used.
3. In manual mode use **Read badges**. For QR sign-in select **Sign in to Steam** and follow the steps below. Both paths validate the Steam Community session and preview the queue. **Check counters** checks unresolved badges individually. **Saved session** uses the Rust vault. **C# 1.12** is an optional read-only source on Windows only.
4. To reopen the library automatically, enable **Read my badges on startup** with **Saved session**. This option only reads badges. Resuming a saved queue is a separate choice. When saving a new session, wait for **Diagnostics** to confirm the save.
5. **Start** starts real Steam activity. **Stop** requests cancellation. In-flight requests can take up to 20 seconds to finish. Closing the app closes the engine control pipe.

### Steam Guard QR sign-in (experimental)

The [official Steam Community page](https://steamcommunity.com/login/home/) displays the QR in a dedicated private webview. This needs Steam Guard Mobile Authenticator. No external browser profile is used. If Steam does not show a QR or your webview cannot complete sign-in, cancel and use manual mode.

1. Select the storage preference before opening Steam. The default is temporary.
2. Open Steam Guard in the Steam mobile app and scan only the code on the Steam page you just opened. Check the device and location before approving. Never share the QR.
3. After the Steam page finishes redirecting, return to Idle Master **without closing the Steam window**. Click **Use this session** within three minutes. This authorizes the native engine to use that window's Steam Community session for the badge and privacy checks. The login window closes. No game starts.
4. Closing the sign-in window, selecting **Stop**, or letting the timer expire cancels the pending login. Successful temporary sign-in lasts until switching sources or closing the app. A remembered desktop session is written only after the preview succeeds.

The QR is provided by Steam. Availability depends on Steam and the system webview. Offline tests simulate the dialog and cannot verify real mobile approval.

Use **Settings → Forget session** or `cargo run --locked -- forget` to remove the Rust vault entry. This does not revoke a Steam session. For an offline UI check run `node test-ui.mjs` in desktop after building, with Edge installed or BROWSER_CHANNEL set to chrome.

## VS Code on Windows

Open the project folder containing Cargo.toml and .vscode. Use PowerShell 7 (pwsh), the MSVC Rust toolchain, rustfmt and Clippy. Install the recommended extensions from the Extensions panel.

- **Ctrl+Shift+B** builds the debug executable, copies the matching Steamworks DLL and runs the help command.
- **F5** runs the selected CodeLLDB profile. Start with **CLI: Help (offline)**. Set a breakpoint with F9 on `match run()` in src/main.rs. F10 steps over a statement and F5 resumes.
- **Tasks: Run Test Task** runs the offline Cargo suite. Individual tests are also available through rust-analyzer.
- **Tasks: Run Task** offers Clippy, formatting checks and read-only Steam checks. Saving Rust files formats them and runs Clippy.
- The three Steam profiles use the saved Idle Master Extended Windows session. They check authentication, aggregate badge totals or preview the queue. None starts a game. Select the offline profile again to avoid further network requests on F5. Do not share debugger variables or memory dumps from authenticated runs.

## Steam Community

From the repository root, use the following commands on Windows.

```powershell
# Show local source availability without opening a vault or contacting Steam
cargo run --locked -- session-status
# Read one inventory snapshot without saving it or starting a game
cargo run --locked -- inventory-check --desktop
# Validate the existing Idle Master Windows session without copying it to disk
cargo run --locked -- check-steam --desktop
# Read all pages and print totals only
cargo run --locked -- badges --desktop --summary
# Explicitly remember the validated session for the Rust CLI
cargo run --locked -- check-steam --desktop --remember
# Revalidate the Rust session and list badges
cargo run --locked -- badges
# Remove only the local Rust copy
cargo run --locked -- forget
```

By default the CLI uses its own saved session or prompts for a masked steamLoginSecure value. Use `--prompt` to replace an expired session manually. Never share this secret or put it in arguments. The CLI does not collect passwords or open a browser. The desktop option reads only the existing manual session of Idle Master Extended, not the Steam client or a browser.

Only `--remember` writes a session, after the requested checks succeed. Windows DPAPI protects the file at `%LOCALAPPDATA%\IdleMasterRust\session.bin` for the current Windows user. Other programs running as that user could decrypt it. Forgetting the local copy does not revoke the Steam session or remove the C# copy. Only legacy desktop reuse requires Windows.

`session-status` reports file presence on Windows. A value of `true` does not prove that Steam will accept the session. A value of `null` means the source was not probed or could not be checked. On macOS and Linux the desktop remembers whether a saved session worked previously without unlocking the system vault at startup by default. A missing or rejected session never triggers a silent retry with a different source.

Output lists AppID, remaining drops and game title. Foil badges and confirmed zero counts are omitted. A question mark means an unknown count, excluded from the total. The parser requests English pages and checks the signed-in Steam ID. A changed page format can cause a failed check.

### Diagnose unknown counts

Known event badges are excluded separately. The [Summer Sale 2024](https://www.steamcardexchange.net/index.php?gamepage-appid-2861690) and [Winter Sale 2024](https://www.steamcardexchange.net/index.php?gamepage-appid-2861720) have distinct badge IDs. A missing counter alone never classifies another title as an event.

The `badges` and `queue` commands check up to 24 missing, empty or unrecognized counters after the privacy check. Requests are spaced out. The desktop rechecks only selected games with missing counts when you start a pass. Confirmed zeroes leave the queue. An unreadable badge remains unknown and is excluded from the total. Run `cargo run --locked -- diagnose` for a full read-only comparison, including deferred checks. Use `--desktop` for the Windows C# source.

## One game

Use a signed-in Steam desktop client. Stop other idlers before testing. Run `cargo run --locked -- test-game 397270 60` only if you own that game and want to report activity for it. Substitute your own AppID. This command uses the active Steam desktop account independently of the web session. It can affect visible Steam activity and playtime. It does not check privacy or other active games.

The command initializes Steamworks for one AppID, checks the license, connection and reported AppID, and pumps callbacks until timeout (1–900 seconds, default 60), Ctrl+C or disconnection. It does not start the game's executable. Steamworks initialization alone does not confirm playtime credit or a card drop. Compare the badge before and after separately.

Offline tests use synthetic HTML and simulated timing and connection states. They do not authenticate or start a Steam session.

## Queue

Preview is read-only. It checks Steam privacy, reports aggregate counts and compares the first candidate with its individual badge. Use the same signed-in Steam desktop account as the web session and stop other idlers before running a live queue. The CLI does not stop existing games or the C# application.

```powershell
.\target\debug\idle-master-cli.exe queue --desktop
# Live activity, one game at a time. Stop with Ctrl+C.
.\target\debug\idle-master-cli.exe queue --desktop --run --inventory --minutes 3
```

Omit `--desktop` to use the Rust session or a masked prompt. The default timeout is 60 minutes (range 1–1440). A short timeout tests rotation and does not predict when Steam will award a card.

- Start with the fewest confirmed remaining drops, breaking ties by AppID. Exclude private games, unknown counters and completed badges.
- Read the individual badge before each launch. Check privacy before starting and on each poll. A privacy or network error stops the pass. A missing counter or unconfirmed license skips the game.
- A separate Steamworks worker checks the desktop account, AppID, connection and license. Each worker exits before the next game starts. Steam activity may be visible.
- Poll every third of the timeout, between 30 seconds and five minutes. Any confirmed change resets the timer. Zero completes the game. A confirmed unchanged count at the deadline marks it stalled for this pass only. Request latency can delay detection.
- Timings and counters are printed to the console. The CLI does not save queue history. The pass exits after the initial list, including when all games stall. Run again for a fresh scan.

### Handover and statistics

After the worker exits, the queue waits three seconds before the next game. If the previous game is still detected, the pass stops. On Windows, detection combines Steam's Running registry values and the last 2 MB of the local game process log checked against live PIDs. It is best effort. Linux and macOS check Steam game process logs against live PIDs in standard installation locations. Already active candidates are skipped. The desktop continues by default with a warning about other active games. Opt into automatic pause in Settings. **Continue anyway** disables that preference. The local tracking signal is best effort and does not guarantee a drop. Auto-resume keeps the active time already spent with an unchanged badge. A changed count resets the timer. The queue briefly reuses parsed AppID and PID pairs from unchanged process logs in memory. It still checks process liveness on every scan. The CLI leaves unrelated games running. Detection may be incomplete with stale registry entries, log rollover or inaccessible processes.

Rates use observed decreases below each game's lowest confirmed remaining count divided by active hours. A temporary increase and return to the same value does not count twice. The session rate excludes scanning and handover time. Verify deliveries separately in your Steam inventory. No rate history is persisted.

Use `--inventory` with `queue --run` for in-memory checks against Steam Community inventory 753, context 6. The engine requires a complete baseline, a badge decrease and a new trading card asset for that game. The check is bounded to six pages of up to 2,000 items. Invalid data, a rate limit or a timeout leaves the drop unconfirmed and disables further inventory checks for that pass. No trade or purchase is initiated.
