#!/bin/sh
# Builds the packages in a container and puts them in dist/.
# Usage: packaging/build-packages.sh deb|rpm|arch
set -eu
kind="$1"
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
install -m 644 "$(readlink -f /etc/ssl/certs/ca-certificates.crt)" "$here/containers/ca.crt"
mkdir -p "$repo/dist"
case "$kind" in
  deb) distro=ubuntu; gen=DEB ;;
  rpm) distro=fedora; gen=RPM ;;
  arch) exec "$here/arch/build.sh" ;;
esac
"$here/containers/build.sh" "$distro" sh -c "
  set -e
  cmake -B build-$distro -DCMAKE_INSTALL_PREFIX=/usr -DCMAKE_BUILD_TYPE=Release -DENABLE_FCITX5=ON -DENABLE_IBUS=ON -DENABLE_SETTINGS=ON >/dev/null
  cmake --build build-$distro
  ctest --test-dir build-$distro --output-on-failure
  cd build-$distro && cpack -G $gen && cp *.$kind /src/dist/"
ls "$repo/dist"
