#!/bin/sh
# Run a command in the repo inside a build container.
#   packaging/containers/build.sh fedora cmake -B build-fedora ...
set -eu
distro="$1"; shift
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
image="localhost/kolom-build:$distro"
podman image exists "$image" || podman build -t "$image" -f "$here/$distro.Containerfile" "$here"
exec podman run --rm -v "$repo:/src:Z" -v "kolom-cargo-$distro:/root/.cargo/registry" -w /src "$image" "$@"
