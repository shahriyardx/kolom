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

```sh
curl -fsSL https://raw.githubusercontent.com/shahriyardx/kolom/main/install.sh | sh
```

The script downloads the latest release for your system (Arch, Debian/Ubuntu
or Fedora, x86_64), with the add-on for your input method (fcitx5, ibus or
both), and installs it with your package manager. Then:

1. Open **Kolom** from your app menu.
2. On the General page, press **Add Kolom**.
3. Switch to Kolom with your input method key (often Ctrl+Space).

To remove Kolom:

```sh
curl -fsSL https://raw.githubusercontent.com/shahriyardx/kolom/main/install.sh | sh -s -- --uninstall
```

The settings app is built against an exact Qt version. After a Qt update on
your system, run the install command again to get a matching build.

## Keys

| Key | What it does |
|---|---|
| Space | Types the highlighted word and a space; then shows words that often come next |
| Enter | Types the highlighted word |
| ← → ↑ ↓, Tab | Move the highlight (Tab or ↓ goes into the next-word list) |
| 1–9 | Pick a word, when "Number keys pick" is on |
| Shift+Space | Types the English letters you typed |
| `\` | Starts an English word; Space or Enter ends it |
| Backspace | Removes one letter (Ctrl+Backspace: the whole word) |
| Ctrl+Delete | Forgets the highlighted word's pick and count |
| Esc | Drops the word, or closes the next-word list |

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
