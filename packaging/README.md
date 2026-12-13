# Packaging and release checks

Use a native build host. From the repository root run `node packaging/test.mjs`, then `node scripts/build-native.mjs --release --verify --installer`. The output is under `target`. This builds local files only. The branch workflow uploads per-platform builds and a verified IdleMaster-release collection for 14 days. The collection contains seven packages and `SHA256SUMS.txt`. Documentation stays inside the packages. Branch builds never publish a release.

## Stable releases

Update the package versions, UI and guide. Use the existing layout in `docs/RELEASE.md` for the English summary and platform table. The build rewrites the download links from the version in the heading to the version in Tauri. Keep the two native video URLs in the READMEs.

Run `node packaging/test.mjs` to simulate publication offline. A push of a matching stable tag such as `v2.1.0` triggers publication after all platform checks pass. Branch pushes, manual checks and prerelease tags cannot publish. The workflow verifies the exact eight filenames and checksums locally and on the draft before making it public. It does not overwrite existing releases. If verification fails, inspect the draft before retrying. GitHub provides source archives separately.

| Host | Build prerequisite | Output and check |
| --- | --- | --- |
| Windows x64 | .NET SDK for the WiX build tool, installed via `dotnet tool install wix --version 5.0.2 --tool-path target/wix --add-source https://api.nuget.org/v3/index.json` | Portable ZIP and per-user MSI. Inspect the Start menu shortcut, decompile the MSI, compare payloads by name and run the extracted CLI help. |
| macOS Apple Silicon | Xcode command line tools | Portable tar.gz and DMG. Verify and mount the image read-only, check the bundle signature and embedded binaries, run CLI help and detach. |
| Ubuntu 24.04 x64 | dpkg-deb and desktop-file-utils | Portable tar.gz and DEB. Validate the launcher, extract and compare every file, run CLI help. |
| Debian 12 x64 | Node 22, squashfs-tools, desktop-file-utils and the dependencies in the AppImage workflow | Run `bash packaging/appimage.sh` after the release build. Debian 12 and Fedora 44 run the extracted AppImage self-test with host libraries. |

Installers are inspected without changing the build host's installed applications. Before public distribution, test an actual fresh installation, upgrade and removal on a disposable machine for each platform. Exercise WebView, credential storage, QR sign-in and a live single-game pass. Confirm Steamworks redistribution permissions, third-party notices and platform trust requirements for the release.

## Versioning

The binary, guide and user-facing version follow SemVer. Windows Installer compares three numeric fields. The third field is the patch multiplied by 100 plus a stage number. Alpha uses 1–29, beta 31–59, RC 61–89 and stable 99. Debian replaces the prerelease hyphen with a tilde. Retain the MSI UpgradeCode across versions. The MSI installs to `%LOCALAPPDATA%\IdleMasterRustApp` and creates a Start menu entry. Existing portable directories and desktop shortcuts are separate.

## Publisher signatures

These steps are for the release owner. Keep private keys outside source control, build output and logs.

- On Windows, set `IDLE_WINDOWS_THUMBPRINT` to an existing code signing certificate in the current user's store. Add `--sign` to the verified installer command. The build checks the timestamp, thumbprint and signature on both project executables and the MSI.
- On macOS, set `IDLE_MAC_IDENTITY` to the full Developer ID Application identity and `IDLE_NOTARY_PROFILE` to an existing notarytool keychain profile. Add `--sign --notarize` only when authorized to submit the DMG to Apple. This submits the image, waits for review, staples the ticket and verifies it.
- Ordinary builds have no verified publisher signature. macOS uses a local ad hoc signature. The SHA-256 files check copy integrity only.

## Update trust

The verified build runs an offline signature test with a disposable key. It checks a valid fixture and rejects tampered data, unrelated keys, unsigned versions and ambiguous version fields. This exercises the release gate without access to any publisher credential.

On a trusted signing host, first complete a stable native build with `--release --installer --verify --sign`, the pinned `IDLE_UPDATE_PUBKEY` and the required publisher identity. Add `--notarize` for macOS. Then supply the existing Tauri signing key to the protected release environment only, using `TAURI_SIGNING_PRIVATE_KEY_PATH` or `TAURI_SIGNING_PRIVATE_KEY`. With a [Tauri CLI supporting version binding](https://v2.tauri.app/reference/cli/#signer-sign), run `node packaging/sign-update.mjs` from the repository root. The command checks the artifact digest, checks platform trust, asks Tauri to sign the versioned payload and validates the detached signature against the pinned public key. Publish the matching payload and signature only after all checks pass. Prerelease builds cannot run this signing step.

Manual checks read the project's [latest release endpoint](https://docs.github.com/en/rest/releases/releases#get-the-latest-release). A stable tag such as `v2.0.0` must include an uploaded, nonempty `IdleMaster-2.0.0-win32-x64.msi`, `IdleMaster-2.0.0-darwin-arm64.dmg` or `IdleMaster-2.0.0-linux-x64.deb` for the target system. Portable and Linux builds use manual downloads.

For future verified updates, set `IDLE_UPDATE_PUBKEY` to the contents of the Tauri public key before building the trusted client. An installed client must already have this public key to offer an integrated update. Windows checks the per-user MSI location. macOS checks `/Applications/Idle Master.app`. A notarized build with the public key configured also produces a single-bundle `.app.tar.gz` for the updater.

Sign only the final MSI or single-bundle archive in a separate protected signing environment using the [Tauri signer](https://v2.tauri.app/reference/cli/#signer-sign). Bind the exact version, for example `cargo tauri signer sign --app-version 2.0.0 IdleMaster-2.0.0-win32-x64.msi`. Supply the signing key through the release environment. The matching `.sig` must accompany the payload on the same release. The app rechecks the release and verifies the signed version and payload with the embedded key before installation. It will refuse installation while a queue or sign-in is active.

Before enabling this flow for users, test a real signed upgrade and rejection of altered bytes, wrong versions and unrelated keys on clean machines. The ordinary CI run tests candidate selection, packaging and the user interface with fixtures. It has no production signing keys.
