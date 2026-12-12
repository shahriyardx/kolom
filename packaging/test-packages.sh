#!/bin/sh
# Installs the packages from dist/ into a clean container and checks them.
# Usage: packaging/test-packages.sh deb|rpm|arch
# The container images leave out documentation; the installs here keep it,
# as real systems do, so the licence files can be checked.
set -eu
kind="$1"
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
case "$kind" in
  deb)  image=docker.io/library/ubuntu:26.04
        install='rm -f /etc/dpkg/dpkg.cfg.d/excludes && . /packaging/containers/ubuntu-mirror.sh && apt-get update -qq && apt-get install -y -qq /dist/*.deb dbus-daemon' ;;
  rpm)  image=registry.fedoraproject.org/fedora:latest
        install='dnf -y -q --setopt=tsflags= install /dist/*.rpm dbus-daemon' ;;
  arch) image=ghcr.io/archlinux/archlinux:latest
        install='sed -i "/^NoExtract/d" /etc/pacman.conf && pacman -Sy --noconfirm --needed dbus >/dev/null && pacman -U --noconfirm /dist/*.pkg.tar.zst' ;;
esac
exec podman run --rm -v "$repo/dist:/dist:ro,Z" -v "$here:/packaging:ro,Z" "$image" sh -c "
set -eu
$install >/tmp/install.log 2>&1 || { tail -30 /tmp/install.log; exit 1; }
fail=0
check() { if eval \"\$2\" >/tmp/check.log 2>&1; then echo \"ok   \$1\"; else echo \"FAIL \$1\"; tail -5 /tmp/check.log; fail=1; fi; }
check 'settings app runs' 'kolom-settings --version | grep -q "^kolom-settings [0-9]"'
check 'settings app QML loads' 'cd /tmp && KOLOM_ROOT=/tmp/k KOLOM_SHOT=/tmp/shot.png QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software timeout 30 kolom-settings && test -s /tmp/shot.png'
check 'fcitx5 add-on links' 'so=\$(find / -path /proc -prune -o -name kolom.so -path \"*fcitx5*\" -print | head -1); test -n \"\$so\" && ! ldd \"\$so\" | grep -q \"not found\"'
check 'ibus finds the engine' 'HOME=/tmp/h dbus-run-session -- sh -c \"ibus-daemon --panel=disable --daemonize --cache=none; for i in \\\$(seq 100); do [ \\\"\\\$(ibus address)\\\" != \\\"(null)\\\" ] && break; sleep 0.1; done; ibus list-engine | grep -q kolom\"'
check 'licence notices installed' 'test -s /usr/share/doc/kolom/LICENSE && grep -q \"Mozilla Public License\" /usr/share/doc/kolom/THIRD-PARTY-LICENSES.txt && grep -q \"^riti \" /usr/share/doc/kolom/THIRD-PARTY-LICENSES.txt'
check 'settings app asks for its Qt version' 'case $kind in deb) dpkg -s kolom | grep -q \"qt6-declarative-private-abi (= \";; rpm) rpm -q --requires kolom | grep -q \"^qt6-qtdeclarative = \";; arch) true;; esac'
check 'bridges need kolom' 'case $kind in deb) dpkg -s fcitx5-kolom ibus-kolom | grep -q \"Depends:.*kolom (= \";; rpm) rpm -q --requires fcitx5-kolom ibus-kolom | grep -q \"^kolom = \";; arch) pacman -Qi fcitx5-kolom ibus-kolom | grep -q \"Depends On.*kolom=\";; esac'
[ \$fail = 0 ] && echo PASSED || echo FAILED
exit \$fail
"
