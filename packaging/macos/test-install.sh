#!/bin/sh
# Test install.sh's macOS branch on Linux, with fake macOS tools.
# Usage: sh packaging/macos/test-install.sh
set -u
cd "$(dirname "$0")/../.."
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
bin="$root/bin"
mkdir -p "$bin"
log="$root/log"

# Fake tools: uname says Darwin, sw_vers says $FAKE_MACOS, ditto copies and unzips.
cat >"$bin/uname" <<'EOS'
#!/bin/sh
[ "${1:-}" = -s ] && { echo Darwin; exit 0; }
exec /usr/bin/uname "$@"
EOS
cat >"$bin/sw_vers" <<'EOS'
#!/bin/sh
echo "${FAKE_MACOS:-14.5}"
EOS
cat >"$bin/pkill" <<'EOS'
#!/bin/sh
echo "pkill $*" >>"$FAKE_LOG"
EOS
cat >"$bin/ditto" <<'EOS'
#!/bin/sh
if [ "$1" = -x ]; then python3 -m zipfile -e "$3" "$4"; chmod -R u+x "$4"; else cp -R "$1" "$2"; fi
EOS
chmod +x "$bin"/*

# A release zip with fake apps. The fake input method logs --install and exits $FAKE_INSTALL.
make_zip() {
    v="$root/src/kolom-macos-9.9.9"
    rm -rf "$root/src" && mkdir -p "$v/Kolom.app/Contents/MacOS" "$v/Kolom Settings.app/Contents/MacOS"
    printf '#!/bin/sh\necho "install $*" >>"$FAKE_LOG"\n[ "${FAKE_INSTALL:-0}" = 0 ] && echo "Kolom is on." || { echo "macOS did not add Kolom (error -50)." >&2; exit 1; }\n' \
        >"$v/Kolom.app/Contents/MacOS/Kolom"
    echo "$1" >"$v/Kolom.app/Contents/marker"
    echo settings >"$v/Kolom Settings.app/Contents/MacOS/kolom-settings"
    rm -f "$root/kolom.zip"
    (cd "$root/src" && python3 -m zipfile -c "$root/kolom.zip" kolom-macos-9.9.9)
}

fail=0
check() { if eval "$2"; then echo "ok   $1"; else echo "FAIL $1"; fail=1; fi; }
home="$root/my home"
im="$home/Library/Input Methods/Kolom.app"
settings="$home/Applications/Kolom Settings.app"
run() { HOME="$home" PATH="$bin:$PATH" FAKE_LOG="$log" KOLOM_ZIP="$root/kolom.zip" sh install.sh "$@" >"$root/out" 2>&1; }

mkdir -p "$home"
make_zip new
check 'installs both apps' 'run && test -x "$im/Contents/MacOS/Kolom" && test -f "$settings/Contents/MacOS/kolom-settings"'
check 'turns Kolom on' 'grep -q "install --install" "$log" && grep -q "Kolom is on." "$root/out"'
check 'quits a running Kolom first' 'grep -q "pkill -x Kolom" "$log"'

echo stale >"$im/Contents/stale"
make_zip newer
check 'replaces an old install fully' 'run && grep -q newer "$im/Contents/marker" && ! test -e "$im/Contents/stale"'

check 'a failed --install still installs and says where to add Kolom' \
    '(export FAKE_INSTALL=1; run) && grep -q "Input Sources" "$root/out"'

rm -rf "$home/Library" "$home/Applications"
check 'macOS 12 is refused' '! (export FAKE_MACOS=12.7; run) && grep -q "macOS 13" "$root/out" && ! test -e "$im"'

run
mkdir -p "$home/Library/Application Support/kolom" && echo keep >"$home/Library/Application Support/kolom/config.toml"
check 'uninstall removes both apps' 'run --uninstall && ! test -e "$im" && ! test -e "$settings"'
check 'uninstall keeps words and settings' 'test -s "$home/Library/Application Support/kolom/config.toml" && grep -q "Application Support/kolom" "$root/out"'

[ $fail = 0 ] && echo PASSED || { echo FAILED; cat "$root/out"; exit 1; }
