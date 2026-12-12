#!/bin/sh
# Builds the Arch packages in a clean Arch container and puts them in dist/.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
mkdir -p "$repo/dist"
exec podman run --rm -v "$repo:/src:ro,Z" -v "$repo/dist:/dist:Z" ghcr.io/archlinux/archlinux:latest sh -c '
  set -e
  pacman -Syu --noconfirm --needed base-devel git cmake rust qt6-base qt6-declarative fcitx5 ibus >/dev/null
  useradd -m b
  cp -r /src/packaging/arch /home/b/arch && chown -R b /home/b/arch
  git config --system --add safe.directory "*"
  su b -c "cd /home/b/arch && KOLOM_SRC=/src makepkg --noconfirm"
  cp /home/b/arch/*.pkg.tar.zst /dist/'
