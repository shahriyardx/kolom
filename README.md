# Kolom (কলম)

Kolom is a Bangla phonetic keyboard for Linux. Type `ami` and get আমি.

- Works with **fcitx5** and **ibus**, on Wayland and X11.
- A settings app with plain switches, your own autocorrect words,
  the words Kolom learned from you, and a box to try typing.
- No emoji in the suggestions unless you turn them on.
- Copies your learned words and autocorrect from OpenBangla Keyboard.

The phonetic engine is [riti](https://github.com/OpenBangla/riti)
(MPL-2.0), the engine of OpenBangla Keyboard.

## Install

| System | Packages |
|---|---|
| Arch | `kolom`, plus `fcitx5-kolom` or `ibus-kolom` (`packaging/arch/PKGBUILD`) |
| Debian, Ubuntu | `kolom_*.deb`, plus `fcitx5-kolom_*.deb` or `ibus-kolom_*.deb` |
| Fedora | `kolom-*.rpm`, plus `fcitx5-kolom-*.rpm` or `ibus-kolom-*.rpm` |

The settings app is built against your exact Qt version. The .deb and .rpm
packages say so, so your package manager keeps them in step. On Arch,
rebuild `kolom` after a Qt update, as with other AUR packages that use Qt.

Then add Kolom as an input method:

- **fcitx5:** run `fcitx5 -rd`, open *Fcitx 5 Configuration*, add **Kolom**.
- **ibus (GNOME):** Settings → Keyboard → Input Sources → Add → Bangla → **Bangla (Kolom)**.

Open **Kolom** from your app menu to change settings.

## Keys

| Key | What it does |
|---|---|
| Space | Types the highlighted word and a space |
| Enter | Types the highlighted word |
| ← → ↑ ↓, Tab | Move the highlight |
| Backspace | Removes one letter (Ctrl+Backspace: the whole word) |
| Esc | Drops the word |

## Build from source

Needs Rust, CMake, a C++ compiler, Qt 6 (Quick, Controls), and the
fcitx5 and/or ibus development files.

```sh
cmake -B build -DCMAKE_INSTALL_PREFIX=/usr
cmake --build build
ctest --test-dir build
sudo cmake --install build
```

`-DENABLE_FCITX5=OFF`, `-DENABLE_IBUS=OFF` and `-DENABLE_SETTINGS=OFF` leave parts out.

Packages: `packaging/build-packages.sh deb|rpm|arch` builds them in a container
(podman) and `packaging/test-packages.sh` installs and checks them.

## Licence

GPL-3.0-or-later. riti is MPL-2.0.
