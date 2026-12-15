#!/usr/bin/env python3
"""Writes packaging/THIRD-PARTY-LICENSES.txt: every Rust crate built into
Kolom, with its licence and the licence texts it ships.

Run from the repository root after changing dependencies:
    python3 tools/third-party-licenses.py
`--check` exits 1 when the committed file is out of date (a ctest runs it).
"""
import json
import pathlib
import subprocess
import sys

OUT = pathlib.Path("packaging/THIRD-PARTY-LICENSES.txt")
NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT")
# Standard texts for crates that ship no licence file (SPDX copies on the
# machine that runs this script).
SPDX = pathlib.Path("/usr/share/licenses/spdx")


def crates() -> list[dict]:
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--offline", "--locked",
             "--filter-platform", "x86_64-unknown-linux-gnu"],
            check=True, capture_output=True, text=True,
        ).stdout
    )
    members = set(meta["workspace_members"])
    return sorted((p for p in meta["packages"] if p["id"] not in members), key=lambda p: (p["name"], p["version"]))


def texts(pkg: dict) -> list[str]:
    root = pathlib.Path(pkg["manifest_path"]).parent
    found = []
    for f in sorted(root.iterdir()):
        if f.is_file() and f.name.upper().startswith(NAMES):
            found.append(f.read_text(encoding="utf-8", errors="replace").strip())
    return found


def render() -> str:
    lines = [
        "Third-party software in Kolom",
        "=============================",
        "",
        "Kolom is GPL-3.0-or-later. It is built with these Rust crates; each keeps",
        "its own licence. riti (MPL-2.0) is the phonetic engine; its source is at",
        "https://github.com/OpenBangla/riti (the commit is in Kolom's Cargo.lock).",
        "Kolom's word data is CC-BY-SA 4.0; see data/README.md in Kolom's source.",
        "Its English spellings use the CMU Pronouncing Dictionary (notice below).",
        "",
    ]
    by_text: dict[str, list[str]] = {}
    for p in crates():
        source = p.get("repository") or p.get("source") or ""
        lines.append(f"{p['name']} {p['version']}  {p.get('license') or 'see licence text'}  {source}")
        found = texts(p)
        if not found:
            # No licence file in the crate: the standard text of each licence
            # it names, with its authors as the copyright holders.
            authors = ", ".join(p.get("authors") or []) or p["name"] + " authors"
            for spdx in (p.get("license") or "").replace("(", " ").replace(")", " ").split():
                f = SPDX / f"{spdx}.txt"
                if f.exists():
                    found.append(f"Copyright (c) {authors}\n\n" + f.read_text(encoding="utf-8").strip())
        if not found:
            sys.exit(f"no licence text for {p['name']} {p['version']}")
        for t in found:
            by_text.setdefault(t, []).append(f"{p['name']} {p['version']}")
    lines += ["", "Licence texts", "============="]
    for text, users in sorted(by_text.items(), key=lambda kv: kv[1][0]):
        lines += ["", "-" * 72, "Used by: " + ", ".join(users), "-" * 72, "", text]
    cmu = pathlib.Path("data/LICENSE-cmudict.txt").read_text(encoding="utf-8").strip()
    lines += ["", "-" * 72, "Used by: Kolom's English word data (the CMU Pronouncing Dictionary)", "-" * 72, "", cmu]
    return "\n".join(lines) + "\n"


def main() -> None:
    if "--check" in sys.argv and not SPDX.is_dir():
        # Package builds in containers lack the SPDX texts: ctest shows "skipped".
        print("skipped: no SPDX licence texts on this machine")
        sys.exit(77)
    try:
        text = render()
    except subprocess.CalledProcessError as e:
        if "--check" in sys.argv:
            # cargo cannot list the crates offline here (a package build): skip.
            print("skipped: cargo metadata failed:", e.stderr.strip()[:200])
            sys.exit(77)
        raise
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT} is out of date: run python3 tools/third-party-licenses.py")
            sys.exit(1)
        print(f"{OUT} is up to date")
        return
    OUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
