#!/usr/bin/env python3
"""The correctly rounded difference of two products' shared cases (docs/adr/9406 §5.1), without KentOS code.

diff_of_products(a, b, c, d) is the double nearest to a·b − c·d, a tie to the even one (IEEE 754 roundTiesToEven);
an exact zero difference is +0. The decision is made in exact rational arithmetic: the products are multiplied and
subtracted as fractions, and a double is the answer when the difference lies between the middles around it. No
floating-point operation decides a finite answer and no library is asked. With a zero factor one product is an exact
zero and the other is rounded once (its sign kept when it underflows); two exact zeros, an infinity or a NaN follow
IEEE 754's rules for a·b − c·d, written out with Python's own doubles.

The inputs: a drawing's numbers, a map's (cross products of nearly parallel rows of 4.4 · 10⁶ m coordinates), the
second product within a few units of the first, a symmetric 2×2's ps − q² for flat ellipses, ties built from integers
(the exact difference the middle of two doubles) and their neighbours, products far apart in size with the higher one
a tie, every range of exponents, the edges of the quick path's range (2⁻⁴⁷⁹ and 2⁵⁰⁰), subnormals, products past the
largest double and under the smallest, zeros of both signs, infinities and NaN.

  python3 scripts/fixtures/numeric_products.py          # writes fixtures/numeric/v1/products.json
  python3 scripts/fixtures/numeric_products.py --check  # fails when the file differs
"""

from __future__ import annotations

import json
import math
import struct
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/numeric/v1/products.json"
LARGEST = sys.float_info.max
SMALLEST = math.nextafter(0.0, 1.0)
# Past this the nearest double is infinite: the largest double's upper middle.
TOP = Fraction(LARGEST) + (Fraction(LARGEST) - Fraction(math.nextafter(LARGEST, 0.0))) / 2


def bits(x: float) -> str:
    return f"{struct.unpack('<Q', struct.pack('<d', x))[0]:016x}"


def double(b: int) -> float:
    return struct.unpack("<d", struct.pack("<Q", b))[0]


def even(x: float) -> bool:
    return struct.unpack("<Q", struct.pack("<d", x))[0] & 1 == 0


def holds(c: float, a: Fraction) -> bool:
    """Whether the non-negative double c is the nearest to a > 0, a tie to the even one."""
    if c == 0.0:
        return a <= Fraction(SMALLEST) / 2
    lo = (Fraction(c) + Fraction(math.nextafter(c, 0.0))) / 2
    hi = TOP if c == LARGEST else (Fraction(c) + Fraction(math.nextafter(c, math.inf))) / 2
    return (lo < a or (lo == a and even(c))) and (a < hi or (a == hi and even(c)))


def nearest(r: Fraction) -> float:
    """The double nearest to a non-zero r; ±inf past the largest's upper middle, ±0 under half the smallest."""
    a = abs(r)
    if a >= TOP:
        out = math.inf
    else:
        guess = float(a) if a <= Fraction(LARGEST) else LARGEST
        for c in (guess, math.nextafter(guess, 0.0), math.nextafter(guess, math.inf)):
            if math.isfinite(c) and holds(c, a):
                out = c
                break
        else:
            raise AssertionError(f"no double holds for {r}")
    return -out if r < 0 else out


def reference(a: float, b: float, c: float, d: float) -> float:
    """a·b − c·d, correctly rounded."""
    if not all(math.isfinite(v) for v in (a, b, c, d)):
        return a * b - c * d
    first, second = Fraction(a) * Fraction(b), Fraction(c) * Fraction(d)
    if first == 0 or second == 0:
        if first != 0:
            return nearest(first)
        if second != 0:
            return nearest(-second)
        return a * b - c * d  # two exact zeros: IEEE 754's sign of their difference
    r = first - second
    return 0.0 if r == 0 else nearest(r)


class Sequence:
    """A fixed sequence (a linear congruential step, Knuth's MMIX constants): the same cases on every run."""

    def __init__(self) -> None:
        self.seed = 0x14057B7EF767814F

    def next(self) -> int:
        self.seed = (self.seed * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return self.seed

    def unit(self) -> float:
        return (self.next() >> 11) / float(1 << 53)

    def between(self, a: float, b: float) -> float:
        return a + (b - a) * self.unit()

    def signed(self, v: float) -> float:
        return -v if self.next() >> 63 else v


def tie(q: Sequence, scale: int, offset: int) -> tuple[float, float, float, float]:
    """a·b − c·d whose exact value is the middle of two doubles (offset 0), or a whole number of the products' units
    beside it: a and b of 53 bits, c the distance of a·b from the middle (a whole number under 2⁵³), d = 1; then a and
    c moved by 2^scale, b by nothing."""
    while True:
        x, y = (q.next() >> 11) | (1 << 52), (q.next() >> 11) | (1 << 52)
        p = x * y
        step = 1 << (p.bit_length() - 54)
        middle = (p // (2 * step)) * 2 * step + step
        if middle.bit_length() != p.bit_length():
            continue
        gap = p - middle + offset
        if abs(gap) < (1 << 53):
            break
    return math.ldexp(float(x), scale), float(y), math.ldexp(float(gap), scale), 1.0


def cases() -> list[tuple[str, float, float, float, float]]:
    q = Sequence()
    out: list[tuple[str, float, float, float, float]] = []
    a = float((1 << 27) + 1)
    for t in ((3.0, 4.0, 2.0, 5.0), (-3.0, 4.0, 2.0, -5.0), (-3.0, 4.0, 6.0, -2.0), (a, a, -1.0, 1.0),
              (a, a, -3.0, 1.0), (1.0 + 2.0 ** -30, 1.0 + 2.0 ** -30, 1.0 + 2.0 ** -29, 1.0),
              (486512.375, 3 * 4420187.5 + 2.0 ** -20, 4420187.5, 3 * 486512.375), (1e200, 1e200, 1e200, 1e200),
              (LARGEST, 2.0, LARGEST, 1.0), (LARGEST, 2.0, -LARGEST, 1.0), (LARGEST, LARGEST, LARGEST, LARGEST)):
        out.append(("tam", *t))
    for _ in range(1500):
        out.append(("çizim", *(q.between(-1e3, 1e3) for _ in range(4))))
    for _ in range(1500):
        # A cross product of two rows of millimetre coordinates of a 3° zone, the second nearly a multiple of the
        # first: x₁·y₂ − y₁·x₂.
        x1 = 486_512.34 + round(q.between(0, 1e3), 3)
        y1 = 4_420_187.52 + round(q.between(0, 1e3), 3)
        k = q.between(0.5, 3.0)
        out.append(("harita", x1, y1 * k + q.signed(q.between(0, 1e-3)), y1, x1 * k))
    for _ in range(1500):
        # The second product within a few units of the first.
        x = q.between(1.0, 2.0) * 2.0 ** int(q.between(-450, 450))
        y = q.signed(q.between(1.0, 2.0))
        eps = 2.0 ** -52
        out.append(("yakın çarpımlar", x, y, x * (1 + int(q.unit() * 64) * eps), y * (1 - int(q.unit() * 64) * eps)))
    for _ in range(800):
        # p·s − q·q of a symmetric 2×2 with eigenvalues λ and λ·2⁻ᵏ turned by an angle, at a drawing's and a map's
        # scale: a flat ellipse. The turn's cosine and sine are (1 − t²)/(1 + t²) and 2t/(1 + t²), so only IEEE 754's
        # arithmetic makes the inputs.
        big = q.between(1.0, 2.0) * 2.0 ** int(q.between(-20, 40))
        small = big * q.between(1.0, 2.0) * 2.0 ** -int(q.between(3, 57))
        t = q.between(-1.0, 1.0)
        c, s = (1 - t * t) / (1 + t * t), 2 * t / (1 + t * t)
        pp = big * c * c + small * s * s
        ss = big * s * s + small * c * c
        qq = (big - small) * s * c
        out.append(("kare farkı", pp, ss, qq, qq))
    # In the quick path's range, and (a and c past it) by the integers, under it and above it.
    for low, high, count in ((-400, 400, 300), (-1000, -560, 150), (450, 900, 150)):
        for _ in range(count):
            out.append(("eşit uzaklık", *tie(q, int(q.between(low, high)), 0)))
    for _ in range(300):
        out.append(("eşit uzaklığa yakın", *tie(q, int(q.between(-600, 400)), q.signed(1 + int(q.unit() * 3)))))
    for _ in range(400):
        # The higher product an odd integer of 54 bits, the middle of two doubles; the lower one 90 to 140 binades
        # under it, of either sign, decides.
        while True:
            x, y = (q.next() >> 37) | (1 << 26) | 1, (q.next() >> 37) | (1 << 26) | 1
            if (x * y).bit_length() == 54:
                break
        scale = int(q.between(-900, 900))
        apart = int(q.between(90, 140))
        lower = q.signed(q.between(1.0, 2.0)) * 2.0 ** (scale - apart)
        out.append(("uzak çarpımlar", float(x) * 2.0 ** scale, float(y), lower, q.between(1.0, 2.0)))
    for _ in range(1500):
        v = [double(q.next() & 0x7FEFFFFFFFFFFFFF) for _ in range(4)]
        out.append(("her üs", *(q.signed(x) for x in v)))
    lo, hi = 2.0 ** -479, 2.0 ** 500
    edges = (lo, math.nextafter(lo, 0.0), math.nextafter(lo, 1.0), hi, math.nextafter(hi, 0.0),
             math.nextafter(hi, math.inf))
    for _ in range(400):
        # At the edges of the quick path's range (2⁻⁴⁷⁹ and 2⁵⁰⁰, a unit to each side); every other case the second
        # product near the first.
        v = [q.signed(edges[q.next() % len(edges)]) * (1.0 if q.next() & 1 else q.between(1.0, 1.5)) for _ in range(4)]
        if q.next() & 1:
            v[2] = v[0] * (1 + 2.0 ** -40)
            v[3] = v[1]
        out.append(("hızlı yol sınırı", *v))
    for _ in range(400):
        out.append(("subnormal", double(q.next() >> 12), q.signed(q.between(0.5, 4.0)), double(q.next() >> 12),
                    q.signed(q.between(0.5, 4.0))))
    for _ in range(200):
        out.append(("subnormal ve büyük", double(q.next() >> 12), q.between(1.0, 2.0) * 2.0 ** int(q.between(900, 1023)),
                    double(q.next() >> 12), q.between(1.0, 2.0) * 2.0 ** int(q.between(900, 1023))))
    for _ in range(300):
        # Products past the largest double, their difference past it or not.
        x, y = LARGEST * q.between(0.25, 1.0), q.between(1.0, 8.0)
        out.append(("en büyüğün ötesi", x, y, x * q.between(0.9, 1.1), q.signed(y)))
    for _ in range(300):
        # Products under the smallest normal double: the difference subnormal or zero.
        x, y = q.between(1.0, 2.0) * 2.0 ** int(q.between(-600, -500)), q.between(1.0, 2.0) * 2.0 ** -500
        out.append(("en küçüğün altı", x, y, q.signed(x * q.between(0.99, 1.01)), y))
    zeros = [0.0, -0.0]
    for x in zeros:
        for y in zeros:
            out.append(("sıfır", x, 1.0, y, 1.0))
            out.append(("sıfır", x, -2.5, 1e-200, y))
    for _ in range(40):
        out.append(("sıfır", q.signed(0.0), q.between(-10, 10), q.signed(1e-200), q.signed(1e-200)))
        out.append(("sıfır", q.signed(1e-200), q.signed(1e-200), q.signed(0.0), q.between(-10, 10)))
        out.append(("sıfır", q.between(-10, 10), q.between(-10, 10), 0.0, math.inf if q.next() & 1 else 1.0))
    special = [math.nan, math.inf, -math.inf, 0.0, -0.0, 1.0, -2.5, LARGEST]
    for _ in range(200):
        out.append(("özel", *(special[q.next() % len(special)] for _ in range(4))))
    return out


def document() -> dict:
    rows = []
    for kind, a, b, c, d in cases():
        rows.append([kind, bits(a), bits(b), bits(c), bits(d), bits(reference(a, b, c, d))])
    kinds: dict[str, int] = {}
    for r in rows:
        kinds[r[0]] = kinds.get(r[0], 0) + 1
    return {
        "format": "kentos.numeric-products",
        "version": 1,
        "note": "diff_of_products(a, b, c, d) = a·b − c·d'nin en yakın çift duyarlıklı sayısı (eşit uzaklıkta çift "
                "olan; IEEE 754), tam sıfır fark +0. Üreteç: scripts/fixtures/numeric_products.py (docs/adr/9406 "
                "§5.1); karar kesirlerle verilir, hiçbir kitaplık sorulmaz. Her durum: tür, a, b, c, d ve beklenen "
                "değer, IEEE 754 bitleri onaltılık yazıyla.",
        "counts": kinds,
        "cases": rows,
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
        print(f"çarpım farkı durumları güncel: {len(document()['cases'])} durum.")
        return 0
    OUT.write_text(new, encoding="utf-8")
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(document()['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
