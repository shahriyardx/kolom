#!/bin/bash
# Check the macOS release zip. Usage: packaging/macos/check.sh <zip>
set -uo pipefail
zip=${1:?usage: check.sh <zip>}
t=$(mktemp -d)
ditto -x -k "$zip" "$t"
d=$(dirname "$(find "$t" -maxdepth 2 -name Kolom.app -print | head -1)")
im="$d/Kolom.app"
set_app="$d/Kolom Settings.app"
fail=0
check() {
    if eval "$2" >"$t/log" 2>&1; then echo "ok   $1"; else echo "FAIL $1"; tail -5 "$t/log"; fail=1; fi
}
both() { a=$(lipo -archs "$1") && [[ $a == *arm64* && $a == *x86_64* ]]; }
check 'both apps are there' 'test -x "$im/Contents/MacOS/Kolom" && test -x "$set_app/Contents/MacOS/kolom-settings"'
check 'input method runs on both CPUs' 'both "$im/Contents/MacOS/Kolom"'
check 'settings app runs on both CPUs' 'both "$set_app/Contents/MacOS/kolom-settings"'
check 'apps are signed' 'codesign --verify --deep --strict "$im" && codesign --verify --deep --strict "$set_app"'
check 'input method id' '/usr/libexec/PlistBuddy -c "Print :CFBundleIdentifier" "$im/Contents/Info.plist" | grep -qx io.github.shahriyardx.inputmethod.Kolom'
check 'input method icon' 'test -s "$im/Contents/Resources/kolom-menu.tiff"'
check 'licence notices' 'grep -q "^riti " "$d/THIRD-PARTY-LICENSES.txt" && grep -q "LESSER GENERAL PUBLIC LICENSE" "$d/LGPL-3.0.txt" && test -s "$d/LICENSE"'
check 'settings app QML loads' 'KOLOM_ROOT="$t/k" KOLOM_IME=macos-missing KOLOM_SHOT="$t/shot.png" QT_QPA_PLATFORM=offscreen "$set_app/Contents/MacOS/kolom-settings" && test -s "$t/shot.png"'
check 'settings app version' '"$set_app/Contents/MacOS/kolom-settings" --version | grep -q "^kolom-settings [0-9]"'
cp "$t/shot.png" "${SHOT_OUT:-/dev/null}" 2>/dev/null || true
if [ $fail = 0 ]; then echo PASSED; else echo FAILED; exit 1; fi
