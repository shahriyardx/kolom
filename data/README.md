# Kolom word data

Made by `uv run tools/make-data/make_data.py`. Kolom's build turns these
files into FSTs (`crates/kolom-core/build.rs`).

| File | What | Source | Licence |
|---|---|---|---|
| `words.tsv.gz` | `word<TAB>class`: Bangla words and how common each is (1–255) | [wordfreq](https://github.com/rspeer/wordfreq) `large_bn`, by Robyn Speer, plus the word list of [upodesh](https://github.com/OpenBangla/upodesh) (OpenBangla, MIT) | CC-BY-SA 4.0 |
| `pairs.tsv.gz` | `word<TAB>next word<TAB>class`: word pairs from Bangla Wikipedia | [Bangla Wikipedia](https://bn.wikipedia.org) text dump | CC-BY-SA 4.0 |

These data files are shared under CC-BY-SA 4.0
(https://creativecommons.org/licenses/by-sa/4.0/); the rest of Kolom is
GPL-3.0-or-later.
