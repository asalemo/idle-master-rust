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

Stable tag builds sign the seven canonical SHA-256 entries in SHA256SUMS.txt using Ed25519. The first line is a comment containing the signature. The signed message starts with the repository-specific domain from manifest.mjs. Exact filenames bind each digest to a platform, architecture and version. Checksums remain compatible with sha256sum. Changing a published archive requires a newly signed manifest.

The update public key is pinned in packaging/update.pub. Only the tag publication step reads the GitHub Actions secret IDLE_UPDATE_SIGNING_KEY. Build jobs use ephemeral fixtures. A missing or mismatched key blocks publication. Protect tag creation, workflow edits and repository write access. Never expose the secret to pull requests, logs or build artifacts. Replacing the pinned key without a trusted migration requires users to install the new version manually.

Update signatures do not provide Authenticode signing or Apple notarization. Native packages bootstrap the per-user updater. It downloads the Windows ZIP, macOS app archive, Linux tarball or AppImage without replacing system files. OS package manager versions remain unchanged. The original launcher checks the signature, hashes and extracted files before handing off to the staged application. A clean exit arms the next launch. A failed launch falls back to the last healthy version. An unresponsive launch is left alone and disarmed for the next start.

For a clean manual reset, quit the application, keep the original install and move the relevant update directory out of ~/.idle-master-updates. This store holds program files and activation state, never Steam session data.
