# /// script
# requires-python = ">=3.11"
# dependencies = ["msgpack"]
# ///
"""Builds data/words.tsv.gz and data/pairs.tsv.gz. See data/README.md.

Run from the repository root:  uv run tools/make-data/make_data.py
"""
import bz2
import collections
import gzip
import pathlib
import re
import urllib.request

import msgpack

WORDFREQ = "https://raw.githubusercontent.com/rspeer/wordfreq/master/wordfreq/data/large_bn.msgpack.gz"
UPODESH = "https://raw.githubusercontent.com/OpenBangla/upodesh/main/data/source-words.txt"
WIKI = "https://dumps.wikimedia.org/bnwiki/latest/bnwiki-latest-pages-articles-multistream.xml.bz2"
WIKI_BYTES = 250_000_000  # the first 250 MB of the dump: plenty of pairs, a short download
TOP_PAIRS = 200_000

# A Bangla word: Bengali-block letters and signs, no digits (U+09E6-09EF).
WORD = re.compile(r"[ঀ-৥ৰ-৿]+")
# Words separated by spaces only: a run of words inside one sentence.
RUN = re.compile(r"[ঀ-৥ৰ-৿]+(?:[ \t]+[ঀ-৥ৰ-৿]+)*")
COMPOSE = {"য়": "য়", "ড়": "ড়", "ঢ়": "ঢ়"}


def norm(word: str) -> str:
    for a, b in COMPOSE.items():
        word = word.replace(a, b)
    return word


def fetch(url: str, limit: int | None = None) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": "kolom-make-data"})
    if limit:
        req.add_header("Range", f"bytes=0-{limit - 1}")
    with urllib.request.urlopen(req) as r:
        return r.read()


def words() -> dict[str, int]:
    """word -> frequency class 1-255 (255 most common)."""
    data = msgpack.unpackb(gzip.decompress(fetch(WORDFREQ)), raw=False)
    out: dict[str, int] = {}
    # data[0] is a header; data[i] holds the words whose frequency is 10^(-i/100).
    for i, bucket in enumerate(data[1:], start=1):
        cls = max(1, min(255, round(255 * (900 - i) / 800)))
        for w in bucket:
            w = norm(w)
            if WORD.fullmatch(w) and w not in out:
                out[w] = cls
    for w in fetch(UPODESH).decode().split():
        w = norm(w)
        if WORD.fullmatch(w):
            out.setdefault(w, 1)
    return out


def wiki_text():
    """Text of the first WIKI_BYTES of the multistream dump, stream by stream."""
    raw = fetch(WIKI, WIKI_BYTES)
    while raw:
        d = bz2.BZ2Decompressor()
        try:
            chunk = d.decompress(raw)
        except (EOFError, OSError):
            return
        if not d.eof:
            return  # the cut-off last stream
        yield chunk.decode("utf-8", "ignore")
        raw = d.unused_data


def pairs(known: dict[str, int]) -> list[tuple[str, str, int]]:
    counts: collections.Counter[tuple[str, str]] = collections.Counter()
    for text in wiki_text():
        for run in RUN.findall(text):
            ws = [norm(w) for w in run.split()]
            for a, b in zip(ws, ws[1:]):
                if a in known and b in known:
                    counts[(a, b)] += 1
    top = counts.most_common(TOP_PAIRS)
    best = top[0][1] if top else 1
    import math
    return [(a, b, max(1, round(255 * math.log1p(c) / math.log1p(best)))) for (a, b), c in top]


def main() -> None:
    out = pathlib.Path("data")
    out.mkdir(exist_ok=True)
    w = words()
    with gzip.open(out / "words.tsv.gz", "wt", encoding="utf-8", compresslevel=9) as f:
        for word in sorted(w):
            f.write(f"{word}\t{w[word]}\n")
    p = pairs(w)
    with gzip.open(out / "pairs.tsv.gz", "wt", encoding="utf-8", compresslevel=9) as f:
        for a, b, c in sorted(p):
            f.write(f"{a}\t{b}\t{c}\n")
    print(f"{len(w)} words, {len(p)} pairs")


if __name__ == "__main__":
    main()
