#!/bin/sh
# Installs the build into a temporary folder and checks every file is there.
# Usage: install-layout.sh BUILD_DIR WITH_FCITX5 WITH_IBUS WITH_SETTINGS
set -eu
build="$1"; fcitx5="$2"; ibus="$3"; settings="${4:-ON}"
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT
DESTDIR="$root" cmake --install "$build" --prefix /usr >/dev/null
want="usr/share/applications/kolom-settings.desktop
usr/share/icons/hicolor/scalable/apps/kolom.svg"
[ "$settings" = ON ] && want="$want
usr/bin/kolom-settings"
[ "$fcitx5" = ON ] && want="$want
fcitx5/addon/kolom.conf
fcitx5/inputmethod/kolom.conf
fcitx5/kolom.so"
[ "$ibus" = ON ] && want="$want
/ibus-engine-kolom
usr/share/ibus/component/kolom.xml"
fail=0
echo "$want" | while read -r f; do
  found="$(cd "$root" && find . -path "*$f" | head -1)"
  [ -n "$found" ] || { echo "missing: $f"; exit 1; }
done || fail=1
[ "$settings" != ON ] || "$root/usr/bin/kolom-settings" --version | grep -Eq '^kolom-settings [0-9]+\.[0-9]+\.[0-9]+$' || { echo "bad --version"; fail=1; }
if [ "$ibus" = ON ]; then
  engine="$(cd "$root" && find . -name ibus-engine-kolom | sed 's|^\.||')"
  grep -q "<exec>$engine --ibus</exec>" "$root/usr/share/ibus/component/kolom.xml" || { echo "bad ibus exec"; fail=1; }
fi
[ $fail = 0 ] && echo "install layout ok"
exit $fail
