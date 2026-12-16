#!/bin/bash
# Build the macOS release zip: Kolom.app, Kolom Settings.app (Qt inside) and
# the licences, for both Mac CPUs. Needs macOS, Rust targets aarch64- and
# x86_64-apple-darwin, and Qt 6 (universal) with macdeployqt on PATH.
# With Homebrew Qt: SETTINGS_TARGETS=$(rustc -vV | sed -n 's/host: //p') packaging/macos/build.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
export OUT=${OUT:-build/macos}
VERSION=$(sed -n 's/^project(kolom VERSION \([0-9.]*\).*/\1/p' CMakeLists.txt)
NAME="kolom-macos-$VERSION"
DIR="$OUT/$NAME"
SET="$OUT/Kolom Settings.app"

bridges/macos/build.sh

bins=()
# SETTINGS_TARGETS: one target for a Qt that is not universal (Homebrew Qt).
for rt in ${SETTINGS_TARGETS:-aarch64-apple-darwin x86_64-apple-darwin}; do
    cargo build --release -p kolom-settings --target "$rt" --target-dir "$OUT/cargo"
    bins+=("$OUT/cargo/$rt/release/kolom-settings")
done
rm -rf "$SET"
mkdir -p "$SET/Contents/MacOS" "$SET/Contents/Resources"
lipo -create "${bins[@]}" -output "$SET/Contents/MacOS/kolom-settings"
sed "s/@VERSION@/$VERSION/g" packaging/macos/Settings-Info.plist >"$SET/Contents/Info.plist"

icons="$OUT/kolom.iconset"
rm -rf "$icons" && mkdir -p "$icons"
for s in 16 32 128 256 512; do
    sips -z $s $s packaging/macos/kolom-1024.png --out "$icons/icon_${s}x${s}.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) packaging/macos/kolom-1024.png --out "$icons/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$SET/Contents/Resources/kolom.icns"

macdeployqt "$SET" -qmldir=crates/kolom-settings/qml -always-overwrite
codesign --force --deep --sign - "$SET"

rm -rf "$DIR" "$OUT/$NAME.zip"
mkdir -p "$DIR"
ditto "$OUT/Kolom.app" "$DIR/Kolom.app"
ditto "$SET" "$DIR/Kolom Settings.app"
cp LICENSE packaging/THIRD-PARTY-LICENSES.txt "$DIR/"
# Qt is inside Kolom Settings.app under the LGPL 3.0.
curl -fsSL -o "$DIR/LGPL-3.0.txt" https://www.gnu.org/licenses/lgpl-3.0.txt
curl -fsSL -o "$DIR/GPL-3.0.txt" https://www.gnu.org/licenses/gpl-3.0.txt
printf 'Kolom Settings.app contains Qt 6 (https://www.qt.io), used under the\nGNU Lesser General Public License 3.0 (LGPL-3.0.txt, GPL-3.0.txt).\nQt source: https://download.qt.io/official_releases/qt/\n' >"$DIR/QT-NOTICE.txt"
ditto -c -k --keepParent "$DIR" "$OUT/$NAME.zip"
echo "built $OUT/$NAME.zip"
