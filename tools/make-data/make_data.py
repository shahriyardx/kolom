# /// script
# requires-python = ">=3.11"
# dependencies = ["msgpack"]
# ///
"""Builds data/words.tsv.gz, data/pairs.tsv.gz and data/english.tsv.gz. See data/README.md.

Run from the repository root:  uv run tools/make-data/make_data.py
Only the English file:  uv run tools/make-data/make_data.py english
"""
import bz2
import collections
import gzip
import json
import pathlib
import re
import sys
import urllib.error
import urllib.request
import zlib

import msgpack

from english import demo, spell

WORDFREQ = "https://raw.githubusercontent.com/rspeer/wordfreq/master/wordfreq/data/large_bn.msgpack.gz"
UPODESH = "https://raw.githubusercontent.com/OpenBangla/upodesh/main/data/source-words.txt"
WIKI = "https://dumps.wikimedia.org/bnwiki/latest/bnwiki-latest-pages-articles-multistream.xml.bz2"
WIKI_BYTES = 250_000_000  # the first 250 MB of the dump: plenty of pairs, a short download
TOP_PAIRS = 200_000
WORDFREQ_EN = "https://raw.githubusercontent.com/rspeer/wordfreq/master/wordfreq/data/large_en.msgpack.gz"
CMUDICT = "https://raw.githubusercontent.com/cmusphinx/cmudict/master/cmudict.dict"
# The plain .jsonl download stalls; the gzip copy (534 MB) streams in pieces.
WIKT_EN = "https://kaikki.org/dictionary/English/kaikki.org-dictionary-English.jsonl.gz"
WIKT_BN = "https://kaikki.org/dictionary/Bengali/kaikki.org-dictionary-Bengali.jsonl"
TOP_ENGLISH = 50_000
MIN_MEANING = 100  # a meaning must be a common Bangla word
# Function words: a Bangla meaning would mislead (to -> নিকট), so they get a spelling only.
STOP = set("""a an the to of in on at by for from with as into onto upon about
is am are was were be been being it its this that these those there here
i you he she we they me him her us them my your his our their mine yours
and or but if so than then not no nor do does did have has had will would
can could shall should may might must also very just""".split())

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


def ranged(url: str, step: int = 32 << 20):
    """The file at `url`, piece by piece: kaikki.org stalls long downloads,
    but 32 MB Range requests come through."""
    start = 0
    while True:
        req = urllib.request.Request(url, headers={"User-Agent": "kolom-make-data", "Range": f"bytes={start}-{start + step - 1}"})
        for attempt in range(5):
            try:
                with urllib.request.urlopen(req, timeout=120) as r:
                    data = r.read()
                break
            except urllib.error.HTTPError as e:
                if e.code == 416:  # the file ended exactly at the last piece
                    return
                raise
            except (OSError, TimeoutError):
                if attempt == 4:
                    raise
        yield data
        if len(data) < step:
            return
        start += step


def gz_lines(url: str):
    """Lines of a gzip file, downloaded with `ranged`."""
    d = zlib.decompressobj(wbits=31)
    rest = b""
    for chunk in ranged(url):
        rest += d.decompress(chunk)
        *lines, rest = rest.split(b"\n")
        yield from lines
    rest += d.flush()
    if rest.strip():
        yield rest


def english_meanings() -> dict[str, set[str]]:
    """English word -> Bangla words, from Wiktionary both ways."""
    out: dict[str, set[str]] = collections.defaultdict(set)
    for line in gz_lines(WIKT_EN):
        e = json.loads(line)
        for t in e.get("translations", []):
            if t.get("code") == "bn":
                out[e.get("word", "").lower()].add(norm(t.get("word", "").strip()))
    # Bengali entries' English glosses, reversed: ভালোবাসা "love".
    for line in fetch(WIKT_BN).decode().splitlines():
        e = json.loads(line)
        for s in e.get("senses", []):
            for g in s.get("glosses", []):
                for part in re.split(r"[;,]\s*", g.lower()):
                    part = re.sub(r"^(to|a|an|the) ", "", part.strip())
                    if re.fullmatch(r"[a-z]+", part):
                        out[part].add(norm(e.get("word", "")))
    return out


def english(known: dict[str, int]) -> list[tuple[str, str, list[str]]]:
    """(word, Bangla spelling, Bangla meanings) for the most common English words."""
    data = msgpack.unpackb(gzip.decompress(fetch(WORDFREQ_EN)), raw=False)
    top = [w for bucket in data[1:] for w in bucket if re.fullmatch(r"[a-z]{2,}", w)][:TOP_ENGLISH]
    cmu: dict[str, list[str]] = {}
    for line in fetch(CMUDICT).decode().splitlines():
        parts = line.split("#")[0].split()
        if parts and "(" not in parts[0]:
            cmu.setdefault(parts[0], parts[1:])
    means = english_meanings()
    out = []
    for w in top:
        if w not in cmu:
            continue
        sp = spell(w, cmu[w], known)
        ms = [] if w in STOP else sorted(
            {m for m in means.get(w, ()) if WORD.fullmatch(m) and known.get(m, 0) >= MIN_MEANING and m != sp},
            key=lambda m: (-known[m], m),
        )[:2]
        out.append((w, sp, ms))
    return out


def write_english(out: pathlib.Path, known: dict[str, int]) -> None:
    demo(known)
    e = english(known)
    with gzip.open(out / "english.tsv.gz", "wt", encoding="utf-8", compresslevel=9) as f:
        for w, sp, ms in e:
            f.write(f"{w}\t{sp}\t{'|'.join(ms)}\n")
    print(f"{len(e)} English words, {sum(1 for x in e if x[2])} with a meaning")


def main() -> None:
    out = pathlib.Path("data")
    out.mkdir(exist_ok=True)
    if sys.argv[1:] == ["english"]:
        # Only the English data, from the committed Bangla word list.
        known = {}
        with gzip.open(out / "words.tsv.gz", "rt", encoding="utf-8") as f:
            for line in f:
                word, cls = line.rstrip("\n").split("\t")
                known[word] = int(cls)
        write_english(out, known)
        return
    w = words()
    with gzip.open(out / "words.tsv.gz", "wt", encoding="utf-8", compresslevel=9) as f:
        for word in sorted(w):
            f.write(f"{word}\t{w[word]}\n")
    p = pairs(w)
    with gzip.open(out / "pairs.tsv.gz", "wt", encoding="utf-8", compresslevel=9) as f:
        for a, b, c in sorted(p):
            f.write(f"{a}\t{b}\t{c}\n")
    print(f"{len(w)} words, {len(p)} pairs")
    write_english(out, w)


if __name__ == "__main__":
    main()
