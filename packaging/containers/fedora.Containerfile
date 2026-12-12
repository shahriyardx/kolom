FROM registry.fedoraproject.org/fedora:latest
RUN dnf -y install gcc gcc-c++ cmake make pkgconf-pkg-config git rust cargo \
        ibus ibus-devel fcitx5-devel dbus-daemon rpm-build \
        qt6-qtbase-devel qt6-qtdeclarative-devel \
    && dnf clean all
