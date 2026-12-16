#!/bin/sh
# Build and run the key-mapping checks. On macOS with swiftc, or with
# KEYMAP_IN_CONTAINER=1 in a Linux Swift container (podman).
set -eu
cd "$(dirname "$0")/../.."
out=${OUT:-build/macos}
mkdir -p "$out"
if [ "${KEYMAP_IN_CONTAINER:-}" = 1 ]; then
    exec podman run --rm -v "$PWD":/src:Z -w /src docker.io/library/swift:6.0 \
        sh -c 'swiftc -import-objc-header crates/kolom-core/include/kolom.h bridges/macos/Sources/KeyMap.swift bridges/macos/Tests/main.swift -o /tmp/keymap-tests && /tmp/keymap-tests'
fi
swiftc -import-objc-header crates/kolom-core/include/kolom.h \
    bridges/macos/Sources/KeyMap.swift bridges/macos/Tests/main.swift -o "$out/keymap-tests"
"$out/keymap-tests"
