FROM docker.io/library/ubuntu:26.04
COPY ubuntu-mirror.sh ca.crt /packaging/containers/
RUN . /packaging/containers/ubuntu-mirror.sh && apt-get update -qq \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      build-essential cmake pkg-config git ca-certificates rustc cargo dpkg-dev file \
      qt6-base-dev qt6-declarative-dev fcitx5-modules-dev libfcitx5core-dev libfcitx5utils-dev \
      libfcitx5config-dev extra-cmake-modules ibus libibus-1.0-dev dbus-daemon \
 && rm -rf /var/lib/apt/lists/*
