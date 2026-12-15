"""English word -> Bangla spelling, from its CMUdict pronunciation.

spell(word, phones, known) picks, among the spellings the sound rules allow,
the one most common in Bangla text (`known`: word -> frequency class), or
the rules' first choice when none is known. Check the rules with:

    uv run tools/make-data/english.py
"""
import gzip
import itertools
import pathlib
import re

CAP = 1024  # spellings tried per word

CONS = {
    "B": ["ব"], "CH": ["চ"], "D": ["ড"], "DH": ["দ"], "F": ["ফ"], "G": ["গ"],
    "HH": ["হ"], "JH": ["জ"], "K": ["ক"], "L": ["ল"], "M": ["ম"], "N": ["ন"],
    "NG": ["ং"], "P": ["প"], "R": ["র"], "S": ["স", "শ"], "SH": ["শ"], "T": ["ট"],
    "TH": ["থ"], "V": ["ভ"], "Z": ["জ"], "ZH": ["জ"],
}
# vowel -> (independent forms, signs after a consonant; "" is the inherent vowel)
VOWELS = {
    "AA": (["আ"], ["া"]),
    "AE": (["অ্যা"], ["্যা"]),
    "AH": (["অ", "আ"], ["", "া", "ি"]),
    "AO": (["অ", "ও"], ["", "ো", "া"]),
    "AW": (["আউ"], ["াউ"]),
    "AY": (["আই"], ["াই"]),
    "EH": (["এ"], ["ে"]),
    "ER": (["আ"], ["া", ""]),  # followed by an R consonant: ার, ার্, র
    "EY": (["এ", "এই"], ["ে", "েই"]),
    "IH": (["ই", "এ"], ["ি", "ে"]),
    "IY": (["ই", "ঈ"], ["ি", "ী"]),
    "OW": (["ও"], ["ো"]),
    "OY": (["অয়"], ["য়"]),
    "UH": (["উ"], ["ু"]),
    "UW": (["উ"], ["ু", "ূ"]),
}


def units(word: str, phones: list[str]) -> list[tuple]:
    """("V", vowel, stress) and ("C", consonant) for each sound."""
    ph = [p.rstrip("012") for p in phones]
    stress = [p[-1] if p[-1].isdigit() else "" for p in phones]
    if re.search(r"iz(e|es|ed|ing|ation|ations)$", word):
        # Bangla writes -ize/-ization from the spelling: াইজ.
        for i in range(len(ph) - 1, 0, -1):
            if ph[i] == "Z" and ph[i - 1] in ("AH", "IH"):
                ph[i - 1] = "AY"
                break
    out: list[tuple] = []
    for p, s in zip(ph, stress):
        if p == "ER":
            out += [("V", "ER", s), ("C", "R")]
        elif p in VOWELS:
            out.append(("V", p, s))
        else:
            out.append(("C", p))
    return out


def choices(us: list[tuple]) -> list[list[str]]:
    """The Bangla choices for each sound, in context."""
    res: list[list[str]] = []
    prev, last = "start", ""  # kind of the last written sound; the last consonant
    for i, u in enumerate(us):
        vowel_next = i + 1 < len(us) and us[i + 1][0] == "V"
        if u[0] == "V":
            ind, sign = VOWELS[u[1]]
            if u[1] == "AH" and u[2] == "1":
                sign = ["া"]
            res.append(sign if prev == "C" else ind)
            prev = "V"
            continue
        p = u[1]
        if p in ("Y", "W") and vowel_next:
            if prev == "C" and p == "Y" and us[i + 1][1] not in ("UW", "UH"):
                res.append(["িয়"])  # অপিনিয়ন
                prev, last = "C", p
            elif prev == "C":
                res.append(["ি" if p == "Y" else "ু"])  # পিউ, কুইক
                prev = "V"
            elif p == "Y" and prev == "start":
                res.append(["ই"])  # ইউ
                prev = "V"
            else:
                res.append(["য়" if p == "Y" else "ওয়"])  # ওয়াটার
                prev, last = "C", p
            continue
        if p in ("Y", "W"):
            res.append(["ই" if p == "Y" else "ও"])
            prev = "V"
            continue
        letters = CONS[p]
        if p == "Z" and i == len(us) - 1:
            letters = ["স", "জ"]  # plural -s: বুকস
        elif p == "Z":
            letters = ["জ", "স"]
        if prev == "C" and last != "NG":
            # Two consonants: joined at the start (স্কুল); in the middle Bangla
            # writes both ways (কম্পিউটার, ইনফরমেশন).
            marks = ["্"] if all(x[0] == "C" for x in us[:i]) else ["", "্"]
        else:
            marks = [""]
        res.append([m + c for m in marks for c in letters])
        prev, last = "C", p
    return res


def spell(word: str, phones: list[str], known: dict[str, int]) -> str:
    spellings = ["".join(c) for c in itertools.islice(itertools.product(*choices(units(word, phones))), CAP)]
    found = [s for s in spellings if known.get(s, 0) > 0]
    return max(found, key=lambda s: known[s]) if found else spellings[0]


CHECKS = {
    "love": ("L AH1 V", "লাভ"),
    "organization": ("AO2 R G AH0 N AH0 Z EY1 SH AH0 N", "অর্গানাইজেশন"),
    "computer": ("K AH0 M P Y UW1 T ER0", "কম্পিউটার"),
    "university": ("Y UW2 N AH0 V ER1 S AH0 T IY0", "ইউনিভার্সিটি"),
    "table": ("T EY1 B AH0 L", "টেবিল"),
    "school": ("S K UW1 L", "স্কুল"),
    "phone": ("F OW1 N", "ফোন"),
    "happy": ("HH AE1 P IY0", "হ্যাপি"),
}


def demo(known: dict[str, int]) -> None:
    for word, (phones, want) in CHECKS.items():
        got = spell(word, phones.split(), known)
        assert got == want, f"{word}: {got} != {want}"
    # With no Bangla text to choose from, the rules' first choices still spell.
    assert spell("love", ["L", "AH1", "V"], {}) == "লাভ"
    assert spell("quick", ["K", "W", "IH1", "K"], {}) == "কুইক"
    print("english.py: spelling checks pass")


if __name__ == "__main__":
    words = {}
    for line in gzip.open(pathlib.Path("data/words.tsv.gz"), "rt", encoding="utf-8"):
        w, c = line.rstrip("\n").split("\t")
        words[w] = int(c)
    demo(words)
