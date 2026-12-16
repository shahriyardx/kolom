#!/bin/sh
# Install Kolom from the latest GitHub release.
#
#   curl -fsSL https://raw.githubusercontent.com/shahriyardx/kolom/main/install.sh | sh
#   sh install.sh --uninstall
#
# Picks the package type for your system (Arch, Debian/Ubuntu, Fedora) and the
# add-on for the input method you have (fcitx5, ibus, or both). Asks for your
# sudo password to install.
#
# For testing: KOLOM_RELEASE_URL=<folder or URL with the files> and
# KOLOM_IM=fcitx5|ibus|both override the download place and the add-on choice.
# KOLOM_ZIP=<path to kolom-macos-<version>.zip> installs that zip on macOS.
set -eu

REPO=shahriyardx/kolom

say() { printf '%s\n' "$*"; }
die() { printf 'Kolom: %s\n' "$*" >&2; exit 1; }

as_root() {
    if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi
}

# The newest release tag. The "latest" page redirects to .../tag/<version>;
# the API has a low rate limit.
latest_tag() {
    tag=$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" | sed -n 's|.*/tag/||p')
    [ -n "$tag" ] || die "could not find the latest release on GitHub. Check your internet connection."
    printf '%s' "$tag"
}

# macOS: two apps in your home folder. No sudo.
if [ "$(uname -s)" = Darwin ]; then
    im_dir="$HOME/Library/Input Methods"
    apps_dir="$HOME/Applications"
    if [ "${1:-}" = "--uninstall" ]; then
        pkill -x Kolom 2>/dev/null || true
        rm -rf "$im_dir/Kolom.app" "$apps_dir/Kolom Settings.app"
        say "Kolom is removed. Your words and settings stay in ~/Library/Application Support/kolom."
        exit 0
    fi
    macos=$(sw_vers -productVersion)
    [ "${macos%%.*}" -ge 13 ] || die "Kolom needs macOS 13 or newer (this is macOS $macos)."
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT INT TERM
    zip="${KOLOM_ZIP:-}"
    if [ -z "$zip" ]; then
        command -v curl >/dev/null 2>&1 || die "curl is needed."
        tag=$(latest_tag)
        zip="$tmp/kolom-macos-${tag#v}.zip"
        say "Downloading Kolom ${tag#v} for macOS..."
        curl -fL --progress-bar -o "$zip" "https://github.com/$REPO/releases/download/$tag/kolom-macos-${tag#v}.zip" \
            || die "download failed. This release may have no macOS version yet."
    fi
    ditto -x -k "$zip" "$tmp/x" || die "could not unpack $zip."
    found=$(find "$tmp/x" -maxdepth 2 -name Kolom.app -print | head -1)
    [ -n "$found" ] || die "the download has no Kolom.app."
    from=$(dirname "$found")
    pkill -x Kolom 2>/dev/null || true
    mkdir -p "$im_dir" "$apps_dir"
    rm -rf "$im_dir/Kolom.app" "$apps_dir/Kolom Settings.app"
    ditto "$from/Kolom.app" "$im_dir/Kolom.app"
    ditto "$from/Kolom Settings.app" "$apps_dir/Kolom Settings.app"
    if "$im_dir/Kolom.app/Contents/MacOS/Kolom" --install; then
        next="Pick Kolom from the input menu in the menu bar, or press the Globe key."
    else
        next="Add Kolom yourself: System Settings → Keyboard → Input Sources → Edit → + → Bangla → Kolom. If it is not there, log out and in again."
    fi
    cat <<EOF

Kolom is installed.

  1. $next
  2. Type ami and press Space: you get আমি.
  3. Settings: open "Kolom Settings" from Applications.

To remove it: curl -fsSL https://raw.githubusercontent.com/$REPO/main/install.sh | sh -s -- --uninstall
EOF
    exit 0
fi

restart_input_method() {
    if pgrep -x fcitx5 >/dev/null 2>&1; then
        say "Restarting fcitx5..."
        (fcitx5 -r -d >/dev/null 2>&1 &) || true
    fi
    if pgrep -x ibus-daemon >/dev/null 2>&1; then
        say "Restarting ibus..."
        ibus restart >/dev/null 2>&1 || true
    fi
}

# Package type, from /etc/os-release.
[ -r /etc/os-release ] || die "cannot tell which Linux this is (/etc/os-release is missing)."
. /etc/os-release
ids=" ${ID:-} ${ID_LIKE:-} "
case "$ids" in
    *" arch "*) kind=arch ;;
    *" debian "* | *" ubuntu "*) kind=deb ;;
    *" fedora "* | *" rhel "*) kind=rpm ;;
    *) die "your system (${PRETTY_NAME:-$ID}) is not supported yet. Kolom has packages for Arch, Debian/Ubuntu and Fedora." ;;
esac

if [ "${1:-}" = "--uninstall" ]; then
    say "Removing Kolom..."
    installed=""
    for p in fcitx5-kolom ibus-kolom kolom; do
        case $kind in
            arch) pacman -Q "$p" >/dev/null 2>&1 && installed="$installed $p" ;;
            deb) dpkg -s "$p" >/dev/null 2>&1 && installed="$installed $p" ;;
            rpm) rpm -q "$p" >/dev/null 2>&1 && installed="$installed $p" ;;
        esac
    done
    [ -n "$installed" ] || die "Kolom is not installed."
    # shellcheck disable=SC2086 # one word per package
    case $kind in
        arch) as_root pacman -R --noconfirm $installed ;;
        deb) as_root apt-get remove -y $installed ;;
        rpm) as_root dnf remove -y $installed ;;
    esac
    restart_input_method
    say "Kolom is removed."
    exit 0
fi

[ "$(uname -m)" = x86_64 ] || die "Kolom has packages for x86_64 only (this is $(uname -m))."
command -v curl >/dev/null 2>&1 || die "curl is needed. Install it, then run this again."

# Which add-ons: the input methods this system has.
im="${KOLOM_IM:-}"
if [ -z "$im" ]; then
    has_fcitx5=no has_ibus=no
    command -v fcitx5 >/dev/null 2>&1 && has_fcitx5=yes
    command -v ibus-daemon >/dev/null 2>&1 && has_ibus=yes
    case "$has_fcitx5$has_ibus" in
        yesyes) im=both ;;
        yesno) im=fcitx5 ;;
        noyes) im=ibus ;;
        *) die "Kolom types through fcitx5 or ibus, and neither is installed. Install one (fcitx5 is a good choice), then run this again." ;;
    esac
fi
case "$im" in
    fcitx5) addons="fcitx5-kolom" ;;
    ibus) addons="ibus-kolom" ;;
    both) addons="fcitx5-kolom ibus-kolom" ;;
    *) die "KOLOM_IM must be fcitx5, ibus or both." ;;
esac

# The newest release and its version.
base="${KOLOM_RELEASE_URL:-}"
if [ -z "$base" ]; then
    tag=$(latest_tag)
    base="https://github.com/$REPO/releases/download/$tag"
    version="${tag#v}"
else
    version="${KOLOM_VERSION:-0.1.3}"
fi

file_for() {
    case $kind in
        arch) printf '%s-%s-1-x86_64.pkg.tar.zst' "$1" "$version" ;;
        deb) printf '%s_%s_amd64.deb' "$1" "$version" ;;
        rpm) printf '%s-%s-1.x86_64.rpm' "$1" "$version" ;;
    esac
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

say "Downloading Kolom $version ($kind; add-ons: $addons)..."
files=""
for p in kolom $addons; do
    f=$(file_for "$p")
    curl -fL --progress-bar -o "$tmp/$f" "$base/$f" || die "download failed: $base/$f"
    files="$files $tmp/$f"
done

say "Installing (your password may be asked)..."
# shellcheck disable=SC2086 # one word per file
case $kind in
    arch) as_root pacman -U --noconfirm --needed $files ;;
    deb) as_root apt-get install -y $files ;;
    rpm) as_root dnf install -y $files ;;
esac

restart_input_method

cat <<'EOF'

Kolom is installed.

  1. Open "Kolom" from your app menu.
  2. On the General page, press "Add Kolom".
  3. Switch to Kolom with your input method key (often Ctrl+Space).
  4. Type ami and press Space: you get আমি.

To remove it: curl -fsSL https://raw.githubusercontent.com/shahriyardx/kolom/main/install.sh | sh -s -- --uninstall
EOF
