#!/usr/bin/env python3
"""The correctly rounded hypot3's shared cases (docs/adr/9406 §2), without KentOS code.

hypot3(x, y, z) is the double nearest to √(x² + y² + z²), a tie to the even one (IEEE 754 roundTiesToEven). As in
numeric_hypot.py the decision is made in exact rational arithmetic: the squares are summed as fractions, and a double
c is the answer when the sum lies between the squares of the two middles around c. No square root is taken to decide
and no library is asked.

The inputs: lengths as a drawing and a map have them (with elevations), every range of exponents, the second side 24
to 31 binades under the first (where the smaller sides stop mattering), the third 48 to 58 binades under the second
(where it stops mattering on its own), subnormals, values near the largest double, whole boxes, one side zero (the
plane's length), and ties: boxes 2k, 3k, 6k and k, 4k, 8k whose diagonal (7k, 9k) needs 54 bits and is odd.

  python3 scripts/fixtures/numeric_hypot3.py          # writes fixtures/numeric/v1/hypot3.json
  python3 scripts/fixtures/numeric_hypot3.py --check  # fails when the file differs
"""

from __future__ import annotations

import json
import math
import struct
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/numeric/v1/hypot3.json"
LARGEST = sys.float_info.max


def bits(x: float) -> str:
    return f"{struct.unpack('<Q', struct.pack('<d', x))[0]:016x}"


def double(b: int) -> float:
    return struct.unpack("<d", struct.pack("<Q", b))[0]


def even(x: float) -> bool:
    return struct.unpack("<Q", struct.pack("<d", x))[0] & 1 == 0


def holds(c: float, s: Fraction) -> bool:
    """Whether the non-negative double c is the nearest to √s, a tie to the even one."""
    if c == 0.0:
        above = Fraction(math.nextafter(0.0, 1.0)) / 2
        return s < above * above or (s == above * above)
    below = (Fraction(c) + Fraction(math.nextafter(c, 0.0))) / 2
    if c == LARGEST:
        # Past the largest double's upper middle the answer is infinite.
        above = Fraction(c) + (Fraction(c) - Fraction(math.nextafter(c, 0.0))) / 2
    else:
        above = (Fraction(c) + Fraction(math.nextafter(c, math.inf))) / 2
    lo, hi = below * below, above * above
    return (lo < s or (lo == s and even(c))) and (s < hi or (s == hi and even(c)))


def reference(x: float, y: float, z: float) -> float:
    """hypot3(x, y, z), correctly rounded, for finite x, y and z."""
    s = Fraction(x) * Fraction(x) + Fraction(y) * Fraction(y) + Fraction(z) * Fraction(z)
    if s == 0:
        return 0.0
    top = Fraction(LARGEST) + (Fraction(LARGEST) - Fraction(math.nextafter(LARGEST, 0.0))) / 2
    if s >= top * top:
        return math.inf
    # A first guess from the integer square root of the sum scaled by an even power of two, then its neighbours.
    shift = 2 * max(0, 70 - (s.numerator.bit_length() - s.denominator.bit_length()) // 2)
    root = math.isqrt((s.numerator << shift) // s.denominator)
    guess = float(Fraction(root, 1 << (shift // 2)))
    for c in (guess, math.nextafter(guess, 0.0), math.nextafter(guess, math.inf)):
        if math.isfinite(c) and holds(c, s):
            return c
    raise AssertionError(f"no double holds for hypot3({x!r}, {y!r}, {z!r})")


class Sequence:
    """A fixed sequence (a linear congruential step, Knuth's MMIX constants): the same cases on every run."""

    def __init__(self) -> None:
        self.seed = 0x2545F4914F6CDD1D

    def next(self) -> int:
        self.seed = (self.seed * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return self.seed

    def unit(self) -> float:
        return (self.next() >> 11) / float(1 << 53)

    def between(self, a: float, b: float) -> float:
        return a + (b - a) * self.unit()


def triples() -> list[tuple[str, float, float, float]]:
    q = Sequence()
    out: list[tuple[str, float, float, float]] = []
    for t in ((1.0, 2.0, 2.0), (2.0, 3.0, 6.0), (1.0, 4.0, 8.0), (4.0, 4.0, 7.0), (2.0, 6.0, 9.0), (0.0, 0.0, 0.0),
              (-1.0, -2.0, -2.0), (1.0, 1.0, 1.0), (1e-8, 1.0, 1e-8), (12.0, 15.0, 16.0)):
        out.append(("tam", *t))
    for _ in range(100):
        out.append(("bir kenar sıfır", q.between(-1e3, 1e3), q.between(-1e3, 1e3), 0.0))
    for _ in range(1500):
        out.append(("çizim", q.between(-1e3, 1e3), q.between(-1e3, 1e3), q.between(-1e2, 1e2)))
    for _ in range(1500):
        # Differences of millimetre coordinates in a 3° Transverse Mercator zone, elevations to the millimetre.
        e1, n1 = 486512.34 + round(q.between(0, 1e3), 3), 4420187.52 + round(q.between(0, 1e3), 3)
        e2, n2 = 486512.34 + round(q.between(0, 1e3), 3), 4420187.52 + round(q.between(0, 1e3), 3)
        z1, z2 = round(q.between(800, 1600), 3), round(q.between(800, 1600), 3)
        out.append(("harita", e2 - e1, n2 - n1, z2 - z1))
    for _ in range(1200):
        a = double(q.next() & 0x7FEFFFFFFFFFFFFF)
        b = a * 2.0 ** (-int(q.unit() * 30)) * q.between(0.5, 1.0)
        c = b * 2.0 ** (-int(q.unit() * 70)) * q.between(0.5, 1.0)
        if all(math.isfinite(v) for v in (a, b, c)):
            out.append(("her üs", a, b, c))
    for apart in range(24, 32):
        for _ in range(40):
            a = q.between(1.0, 2.0) * 2.0 ** int(q.between(-200, 200))
            b = a * 2.0 ** (-apart) * q.between(0.5, 2.0)
            out.append((f"ikinci {apart} üs altta", a, b, b * q.between(0.0, 1.0)))
    for apart in range(48, 59):
        for _ in range(40):
            a = q.between(1.0, 2.0) * 2.0 ** int(q.between(-200, 200))
            b = a * q.between(0.25, 1.0)
            out.append((f"üçüncü {apart} üs altta", a, b, b * 2.0 ** (-apart) * q.between(0.5, 2.0)))
    for _ in range(400):
        out.append(("subnormal", double(q.next() >> 12), double(q.next() >> 12),
                    double(q.next() >> (12 + int(q.unit() * 30)))))
    for _ in range(200):
        out.append(("subnormal ve küçük", double(q.next() >> 12),
                    q.between(1.0, 2.0) * 2.0 ** int(q.between(-1074, -1000)),
                    q.between(1.0, 2.0) * 2.0 ** int(q.between(-1074, -1000))))
    for _ in range(300):
        out.append(("en büyüğe yakın", LARGEST * q.between(0.3, 0.6), LARGEST * q.between(0.0, 0.6),
                    LARGEST * q.between(0.0, 0.6)))
    for (p, r, s, d), count in (((2, 3, 6, 7), 300), ((1, 4, 8, 9), 100)):
        made = 0
        while made < count:
            # p·k, r·k, s·k with d·k odd and of 54 bits: the exact length is the middle of two doubles.
            k = (q.next() >> 13) | 1
            if s * k < (1 << 53) and (1 << 53) < d * k < (1 << 54):
                scale = 2.0 ** int(q.between(-900, 900))
                out.append(("eşit uzaklık", float(p * k) * scale, float(r * k) * scale, float(s * k) * scale))
                made += 1
    return out


def document() -> dict:
    cases = []
    for kind, x, y, z in triples():
        cases.append([kind, bits(x), bits(y), bits(z), bits(reference(x, y, z))])
    kinds: dict[str, int] = {}
    for c in cases:
        kinds[c[0]] = kinds.get(c[0], 0) + 1
    return {
        "format": "kentos.numeric-hypot3",
        "version": 1,
        "note": "hypot3(x, y, z) = √(x² + y² + z²)'nin en yakın çift duyarlıklı sayısı (eşit uzaklıkta çift olan; "
                "IEEE 754). Üreteç: scripts/fixtures/numeric_hypot3.py (docs/adr/9406 §2); karar kesirlerle, "
                "karelerin tam karşılaştırmasıyla verilir, hiçbir kitaplık sorulmaz. Her durum: tür, x, y, z ve "
                "beklenen değer, IEEE 754 bitleri onaltılık yazıyla.",
        "counts": kinds,
        "cases": cases,
    }


def text() -> str:
    doc = document()
    head = json.dumps({k: v for k, v in doc.items() if k != "cases"}, ensure_ascii=False, indent=1)[:-2]
    rows = ",\n".join("  " + json.dumps(c, ensure_ascii=False) for c in doc["cases"])
    return f'{head},\n "cases": [\n{rows}\n ]\n}}\n'


def main() -> int:
    new = text()
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != new:
            print(f"{OUT.relative_to(ROOT)} güncel değil: python3 {Path(__file__).relative_to(ROOT)} ile yeniden yazın.")
            return 1
        print(f"hypot3 durumları güncel: {len(document()['cases'])} durum.")
        return 0
    OUT.write_text(new, encoding="utf-8")
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(document()['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
