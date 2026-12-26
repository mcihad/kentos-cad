#!/usr/bin/env python3
"""Independent reference of the natural order names sort in.

Writes fixtures/natural-order/v1/cases.json from the rules alone, with Python's standard library and no KentOS code. The
geometry core (`text::natural`; crates/shared/geometry-core/tests/all/natural_order.rs) must give the same orders.

1. A text is tokens: each run of ASCII digits is a number, every other
   character a token of its own.
2. Token by token: two numbers by value (leading zeros do not count); a
   number before any other character; two characters folded the Turkish way
   (I to ı, İ to i, any other to its lowercase when that is one character):
   first what is not a letter (by code point), then letters in the order
   abcçdefgğhıijklmnoöpqrsştuüvwxyz, then other letters by code point.
3. The text with fewer tokens first; last, the texts as they are, by code point.
"""

import argparse
import json
import random
import re
import sys
from functools import cmp_to_key
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "natural-order" / "v1" / "cases.json"
ALPHABET = "abcçdefgğhıijklmnoöpqrsştuüvwxyz"
def cmp(a, b):
    return (a > b) - (a < b)


def fold(c):
    if c == "I":
        return "ı"
    if c == "İ":
        return "i"
    low = c.lower()
    return low if len(low) == 1 else c


def tokens(text):
    return re.findall(r"[0-9]+|.", text, re.S)


def rank(c):
    f = fold(c)
    if not f.isalpha():
        return (0, ord(f))
    i = ALPHABET.find(f)
    return (1, i) if i >= 0 else (2, ord(f))


def natural_cmp(a, b):
    ta, tb = tokens(a), tokens(b)
    for x, y in zip(ta, tb):
        xd, yd = x[0].isdigit() and x.isascii(), y[0].isdigit() and y.isascii()
        if xd and yd:
            o = cmp(int(x), int(y))
        elif xd:
            o = -1
        elif yd:
            o = 1
        else:
            o = cmp(rank(x), rank(y))
        if o:
            return o
    return cmp(len(ta), len(tb)) or cmp(a, b)


# ── Cases ──────────────────────────────────────────────────────────────

def natural_cases():
    hand = [
        ("sayılar değerleriyle", ["P10", "P2", "P1", "P02"]),
        ("bölü ve tire", ["101/10", "101/2", "101", "101/1", "101-1"]),
        ("sıfır dolgusu", ["A-10", "A-009", "A-9", "A-0010"]),
        ("Türkçe harfler", ["Kuzey", "köşe", "Kale", "Köşe", "KÖŞE", "çam", "Çam", "can", "dal"]),
        ("ı, i, I, İ", ["i", "I", "ı", "İ", "ii", "Iı"]),
        ("sayı, işaret, harf", ["PA", "P-1", "P1", "P.1", "P 1", "P_1"]),
        ("boş metin", ["a", "", "1", " "]),
        ("büyük sayılar", ["18446744073709551617", "18446744073709551616", "9", "0"]),
        ("başka harfler", ["β", "a", "ω", "z", "ß"]),
    ]
    rnd = random.Random(53)
    for seed in range(1, 11):
        names = [random_name(rnd) or "" for _ in range(rnd.randint(5, 25))]
        hand.append((f"rastgele adlar {seed}", names))
    return [{"name": n, "names": names, "expected": sorted(range(len(names)), key=cmp_to_key(lambda a, b, ns=names: natural_cmp(ns[a], ns[b]) or cmp(a, b)))} for n, names in hand]


WORDS = ["Köşe", "köşe", "Kuzey", "ılık", "İnce", "ince", "çam", "Çam", "şev", "ağaç", "S", "ST"]


def random_name(rnd):
    k = rnd.random()
    n = rnd.randint(0, 120)
    if k < 0.12:
        return None
    if k < 0.35:
        return str(n)
    if k < 0.5:
        return f"P{n}"
    if k < 0.62:
        return f"{100 + rnd.randint(0, 3)}/{n}"
    if k < 0.72:
        return f"A-{n:03d}"
    if k < 0.8:
        return f"  {n} "
    if k < 0.92:
        return rnd.choice(WORDS) + (str(n) if rnd.random() < 0.5 else "")
    return rnd.choice(["p" + str(n), "a-" + str(n), str(n).zfill(4)])


def build():
    return {
        "format": "kentos.natural-order-cases",
        "version": 1,
        "natural": natural_cases(),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--check", action="store_true", help="compare with the written file instead of writing it")
    args = ap.parse_args()
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if args.check:
        if OUT.read_text() != text:
            print(f"{OUT} güncel değil: python3 scripts/fixtures/natural_order_cases.py", file=sys.stderr)
            sys.exit(1)
        print(f"{OUT}: güncel")
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    data = json.loads(text)
    print(f"{OUT}: {len(data['natural'])} sıra")


if __name__ == "__main__":
    main()
