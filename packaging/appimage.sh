#!/usr/bin/env bash
# Build a Type 2 AppImage on Debian 12. GTK and WebKit stay on the host for updates.
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(uname -m)" = x86_64
version=$(node -p "require('./desktop/src-tauri/tauri.conf.json').version")
image="$PWD/target/IdleMaster-$version-linux-x64.AppImage"
work=$(mktemp -d "$PWD/target/appimage.XXXXXXXX")
app="$work/IdleMaster.AppDir"
mkdir -p "$app/usr/bin" "$app/usr/share/doc/idle-master-rust"
install -m755 target/packaged/{idle-master-cli,idle-master-desktop} "$app/usr/bin/"
install -m644 target/packaged/libsteam_api.so "$app/usr/bin/"
install -m644 target/packaged/{README.md,README.fr.md,AUDIT.md,AUDIT.fr.md,GUIDE.md,RELEASE.md,LICENSE,BENCHMARK.md,THIRD-PARTY-NOTICES.txt} "$app/usr/share/doc/idle-master-rust/"
install -m644 desktop/src-tauri/icons/icon.png "$app/idle-master-rust.png"
ln -s idle-master-rust.png "$app/.DirIcon"
sed 's|^Exec=.*|Exec=idle-master-desktop|' packaging/idle-master-rust.desktop > "$app/idle-master-rust.desktop"
desktop-file-validate "$app/idle-master-rust.desktop"
cat > "$app/AppRun" <<'APP'
#!/bin/sh
set -eu
bin=$(CDPATH= cd -- "$(dirname -- "$0")/usr/bin" && pwd)
if [ "${1:-}" = "--self-test" ]; then
    for exe in idle-master-cli idle-master-desktop libsteam_api.so; do
        deps=$(ldd "$bin/$exe")
        if printf '%s\n' "$deps" | grep -q 'not found'; then
            printf '%s\n' "$deps" >&2
            exit 1
        fi
    done
    "$bin/idle-master-cli" --help
    exec "$bin/idle-master-cli" simulate
fi
exec "$bin/idle-master-desktop" "$@"
APP
chmod 755 "$app/AppRun"
runtime="$work/runtime"
curl -fsSL --retry 3 'https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64' -o "$runtime"
echo "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $runtime" | sha256sum --check
mksquashfs "$app" "$work/fs" -all-root -noappend -comp gzip -no-progress
cat "$runtime" "$work/fs" > "$image"
chmod 755 "$image"
"$image" --appimage-extract-and-run --self-test
(cd target && sha256sum "$(basename "$image")" > "$(basename "$image").sha256")
