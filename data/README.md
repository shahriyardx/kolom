# Kolom word data

Made by `uv run tools/make-data/make_data.py` (`... make_data.py english` remakes only
`english.tsv.gz`). Kolom's build turns these files into FSTs and a
word table it includes (`crates/kolom-core/build.rs`).

| File | What | Source | Licence |
|---|---|---|---|
| `words.tsv.gz` | `word<TAB>class`: Bangla words and how common each is (1–255) | [wordfreq](https://github.com/rspeer/wordfreq) `large_bn`, by Robyn Speer, plus the word list of [upodesh](https://github.com/OpenBangla/upodesh) (OpenBangla, MIT) | CC-BY-SA 4.0 |
| `pairs.tsv.gz` | `word<TAB>next word<TAB>class`: word pairs from Bangla Wikipedia | [Bangla Wikipedia](https://bn.wikipedia.org) text dump | CC-BY-SA 4.0 |
| `english.tsv.gz` | `word<TAB>Bangla spelling<TAB>meanings` for common English words | pronunciations: [CMUdict](https://github.com/cmusphinx/cmudict) (BSD-2-Clause, see `LICENSE-cmudict.txt`); word list: [wordfreq](https://github.com/rspeer/wordfreq) `large_en`; meanings: [Wiktionary](https://www.wiktionary.org) via [kaikki.org](https://kaikki.org) | CC-BY-SA 4.0 |

These data files are shared under CC-BY-SA 4.0
(https://creativecommons.org/licenses/by-sa/4.0/); the rest of Kolom is
GPL-3.0-or-later.
