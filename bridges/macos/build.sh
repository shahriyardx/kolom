#!/bin/bash
# Build Kolom.app: the input method for both Mac CPUs, ad-hoc signed.
# Output: $OUT/Kolom.app (default OUT=build/macos). Needs macOS with Xcode tools.
set -euo pipefail
cd "$(dirname "$0")/../.."
OUT=${OUT:-build/macos}
VERSION=$(sed -n 's/^project(kolom VERSION \([0-9.]*\).*/\1/p' CMakeLists.txt)
APP="$OUT/Kolom.app"

OUT="$OUT" bridges/macos/test-keymap.sh

bins=()
for arch in arm64 x86_64; do
    rt=$([ "$arch" = arm64 ] && echo aarch64 || echo x86_64)-apple-darwin
    # The core's own link flags; cargo prints them only when it builds the library.
    cargo rustc --release -p kolom-core --crate-type staticlib --target "$rt" --target-dir "$OUT/cargo" \
        -- --print native-static-libs 2>"$OUT/rustc-$arch.log" || { cat "$OUT/rustc-$arch.log"; exit 1; }
    libs=$(sed -n 's/.*native-static-libs: //p' "$OUT/rustc-$arch.log" | tail -1)
    if [ -n "$libs" ]; then echo "$libs" >"$OUT/native-libs-$arch"; fi
    # shellcheck disable=SC2046 # one word per flag
    swiftc -O -target "$arch-apple-macos13" \
        -import-objc-header crates/kolom-core/include/kolom.h \
        bridges/macos/Sources/*.swift "$OUT/cargo/$rt/release/libkolom_core.a" \
        $(cat "$OUT/native-libs-$arch") -framework InputMethodKit -framework Carbon \
        -o "$OUT/Kolom-$arch"
    bins+=("$OUT/Kolom-$arch")
done

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create "${bins[@]}" -output "$APP/Contents/MacOS/Kolom"
sed "s/@VERSION@/$VERSION/g" bridges/macos/Info.plist >"$APP/Contents/Info.plist"
mkdir -p "$APP/Contents/Resources/en.lproj"
cp bridges/macos/InfoPlist.strings "$APP/Contents/Resources/en.lproj/"
swift bridges/macos/menu-icon.swift data/kolom.svg "$APP/Contents/Resources/kolom-menu.tiff"
codesign --force --sign - "$APP"
echo "built $APP ($VERSION)"
