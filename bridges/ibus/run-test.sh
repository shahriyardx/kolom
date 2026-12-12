#!/bin/sh
# Start a private D-Bus and ibus-daemon that knows the Kolom component file
# (with its exec pointed at the freshly built engine), then the test client.
# ibus starts the engine itself, as it does on a real desktop.
# Usage: run-test.sh ENGINE COMPONENT_XML TEST
set -eu
engine="$1"; xml="$2"; test="$3"
export HOME="$(mktemp -d)"
mkdir -p "$HOME/component"
sed "s|<exec>.*</exec>|<exec>$engine --ibus</exec>|" "$xml" > "$HOME/component/kolom.xml"
export IBUS_COMPONENT_PATH="$HOME/component"
exec dbus-run-session -- sh -c "
  ibus-daemon --panel=disable --single --daemonize --replace --cache=none
  # \`ibus address\` prints (null), and still succeeds, until the daemon is up.
  for i in \$(seq 100); do [ \"\$(ibus address 2>/dev/null)\" != \"(null)\" ] && break; sleep 0.1; done
  '$test'
"
