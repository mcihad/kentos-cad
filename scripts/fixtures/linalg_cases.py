#!/usr/bin/env python3
"""The linear algebra base's shared cases (docs/adr/9406, plan/geometri.md GM-02), without KentOS code.

Each operation of `kentos-linalg` is IEEE 754 arithmetic in a written order, so its answer is one double. Here the same
steps are taken in exact rational arithmetic and each step's exact value is rounded to the nearest double (a tie to the
even one) by comparing it with the middles between doubles: no floating-point operation decides a result. A length is
the nearest double to the exact one (numeric_hypot.py, numeric_hypot3.py). IEEE 754's special values (NaN, infinities,
the zero's sign) follow its rules, written out below.

  vec.json   Vec2 and Vec3: add, sub, neg, scale, dot, cross, perp, lerp, len, len2, dist, dist2, try_unit

The inputs: a drawing's coordinates, a map's (a projected grid's 4.4 · 10⁶ m and millimetres), a large and a small
component together, every range of exponents (products that overflow and underflow), subnormals, zeros of both signs,
NaN and infinities, and lengths at a tolerance's edge.

  python3 scripts/fixtures/linalg_cases.py          # writes fixtures/linalg/v1/*.json
  python3 scripts/fixtures/linalg_cases.py --check  # fails when a file differs
"""

from __future__ import annotations

import json
import math
import struct
import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from numeric_hypot import reference as hypot2  # noqa: E402  (the plane's correctly rounded length)
from numeric_hypot3 import reference as hypot3  # noqa: E402  (space's)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/linalg/v1"
LARGEST = sys.float_info.max
SMALLEST = math.nextafter(0.0, 1.0)
# Past this the nearest double is infinite: the largest double's upper middle.
TOP = Fraction(LARGEST) + (Fraction(LARGEST) - Fraction(math.nextafter(LARGEST, 0.0))) / 2
# kentos_num::tol's named tolerances the cases use, by name.
TOLERANCES = {"NO_LENGTH": 1e-12, "SAME_PLACE": 1e-9, "TOUCH": 1e-6, "PARALLEL": 1e-12}


def bits(x: float) -> str:
    return f"{struct.unpack('<Q', struct.pack('<d', x))[0]:016x}"


def double(b: int) -> float:
    return struct.unpack("<d", struct.pack("<Q", b))[0]


def even(x: float) -> bool:
    return struct.unpack("<Q", struct.pack("<d", x))[0] & 1 == 0


def sign(x: float) -> float:
    return math.copysign(1.0, x)


def holds(c: float, a: Fraction) -> bool:
    """Whether the non-negative double c is the nearest to a > 0, a tie to the even one."""
    if c == 0.0:
        half = Fraction(SMALLEST) / 2
        return a <= half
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


def add(a: float, b: float) -> float:
    if not (math.isfinite(a) and math.isfinite(b)):
        return a + b  # NaN, inf − inf = NaN, inf + x = inf: IEEE 754's rules
    s = Fraction(a) + Fraction(b)
    if s == 0:
        # An exact zero sum is +0 when rounding to nearest; −0 only when both are −0.
        return -0.0 if sign(a) < 0 and sign(b) < 0 else 0.0
    return nearest(s)


def sub(a: float, b: float) -> float:
    return add(a, -b)


def mul(a: float, b: float) -> float:
    if not (math.isfinite(a) and math.isfinite(b)):
        return a * b  # 0 · inf = NaN, x · inf = ±inf
    p = Fraction(a) * Fraction(b)
    if p == 0:
        return math.copysign(0.0, sign(a) * sign(b))
    return nearest(p)


def div(a: float, b: float) -> float:
    s = sign(a) * sign(b)
    if math.isnan(a) or math.isnan(b) or (a == 0 and b == 0) or (math.isinf(a) and math.isinf(b)):
        return math.nan
    if math.isinf(a) or b == 0:
        return math.copysign(math.inf, s)
    if math.isinf(b) or a == 0:
        return math.copysign(0.0, s)
    q = Fraction(a) / Fraction(b)
    out = nearest(q)
    return out if out != 0 else math.copysign(0.0, s)


def length(v: list[float]) -> float:
    if any(math.isinf(c) for c in v):
        return math.inf
    if any(math.isnan(c) for c in v):
        return math.nan
    return hypot2(*v) if len(v) == 2 else hypot3(*v)


def dot(a: list[float], b: list[float]) -> float:
    s = mul(a[0], b[0])
    for x, y in zip(a[1:], b[1:]):
        s = add(s, mul(x, y))
    return s


def cross(a: list[float], b: list[float]):
    if len(a) == 2:
        return sub(mul(a[0], b[1]), mul(a[1], b[0]))
    return [sub(mul(a[1], b[2]), mul(a[2], b[1])),
            sub(mul(a[2], b[0]), mul(a[0], b[2])),
            sub(mul(a[0], b[1]), mul(a[1], b[0]))]


def difference(a: list[float], b: list[float]) -> list[float]:
    return [sub(y, x) for x, y in zip(a, b)]


def unit(a: list[float], tol: float):
    n = length(a)
    if not (n > tol and math.isfinite(n)):
        return None
    return [div(x, n) for x in a]


def answer(op: str, a: list[float], b: list[float], s):
    if op == "add":
        return [add(x, y) for x, y in zip(a, b)]
    if op == "sub":
        return [sub(x, y) for x, y in zip(a, b)]
    if op == "neg":
        return [-x for x in a]
    if op == "scale":
        return [mul(x, s) for x in a]
    if op == "dot":
        return dot(a, b)
    if op == "cross":
        return cross(a, b)
    if op == "perp":
        return [-a[1], a[0]]
    if op == "lerp":
        return [add(x, mul(sub(y, x), s)) for x, y in zip(a, b)]
    if op == "len":
        return length(a)
    if op == "len2":
        return dot(a, a)
    if op == "dist":
        return length(difference(a, b))
    if op == "dist2":
        d = difference(a, b)
        return dot(d, d)
    if op == "unit":
        return unit(a, TOLERANCES[s])
    raise AssertionError(op)


class Sequence:
    """A fixed sequence (a linear congruential step, Knuth's MMIX constants): the same cases on every run."""

    def __init__(self) -> None:
        self.seed = 0x6A09E667F3BCC909

    def next(self) -> int:
        self.seed = (self.seed * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return self.seed

    def unit(self) -> float:
        return (self.next() >> 11) / float(1 << 53)

    def between(self, a: float, b: float) -> float:
        return a + (b - a) * self.unit()

    def pick(self, items):
        return items[self.next() % len(items)]

    def signed(self, x: float) -> float:
        return x if self.next() & 1 else -x


def vector(q: Sequence, kind: str, n: int) -> list[float]:
    if kind == "çizim":
        return [q.between(-1e3, 1e3), q.between(-1e3, 1e3), q.between(-1e2, 1e2)][:n]
    if kind == "harita":
        # A 3° Transverse Mercator zone's coordinates to the millimetre, elevations to the millimetre.
        return [486512.34 + round(q.between(0, 1e3), 3), 4420187.52 + round(q.between(0, 1e3), 3),
                round(q.between(800, 1600), 3)][:n]
    if kind == "büyük ve küçük":
        return [q.pick([q.signed(4.4e6 * q.between(0.9, 1.1)), q.between(-1e-3, 1e-3)]) for _ in range(n)]
    if kind == "her üs":
        return [q.signed(double(q.next() & 0x7FEFFFFFFFFFFFFF)) for _ in range(n)]
    if kind == "subnormal":
        return [q.signed(double(q.next() >> (12 + int(q.unit() * 40)))) for _ in range(n)]
    if kind == "sıfır":
        return [q.pick([0.0, -0.0, 0.0, -0.0, q.between(-1.0, 1.0)]) for _ in range(n)]
    if kind == "özel":
        return [q.pick([math.nan, math.inf, -math.inf, LARGEST, -LARGEST, 1.0, -0.0, 2.5]) for _ in range(n)]
    raise AssertionError(kind)


KINDS = ("çizim", "harita", "büyük ve küçük", "her üs", "subnormal", "sıfır", "özel")
PAIR_OPS = ("add", "sub", "dot", "cross", "dist", "dist2")
ONE_OPS = ("neg", "len", "len2")


def scalar(q: Sequence, kind: str) -> float:
    if kind == "özel":
        return q.pick([math.nan, math.inf, 0.0, -0.0, 1.0, 1e308])
    if kind == "her üs":
        return q.signed(double(q.next() & 0x7FEFFFFFFFFFFFFF))
    return q.pick([0.0, 1.0, -1.0, 0.5, q.between(-2.0, 2.0), q.between(0.0, 1.0)])


def fraction(q: Sequence) -> float:
    return q.pick([0.0, 1.0, 0.5, q.between(0.0, 1.0), q.between(0.0, 1.0), q.between(-0.5, 1.5), 1.0 / 3.0])


def vec_cases() -> list[list]:
    q = Sequence()
    rows: list[tuple] = []
    for kind in KINDS:
        for n in (2, 3):
            for _ in range(30):
                a, b = vector(q, kind, n), vector(q, kind, n)
                for op in PAIR_OPS:
                    rows.append((kind, op, a, b, None))
                for op in ONE_OPS:
                    rows.append((kind, op, a, None, None))
                if n == 2:
                    rows.append((kind, "perp", a, None, None))
                rows.append((kind, "scale", a, None, scalar(q, kind)))
                rows.append((kind, "lerp", a, b, fraction(q)))
                rows.append((kind, "unit", a, None, q.pick(sorted(TOLERANCES))))
    # Lengths at a tolerance's edge: a direction scaled to just under, at and just over it.
    for name, tol in sorted(TOLERANCES.items()):
        for n in (2, 3):
            for _ in range(40):
                d = [q.between(-1.0, 1.0) for _ in range(n)]
                l = length(d)
                if l == 0:
                    continue
                target = tol * q.pick([0.5, 1.0, 1.0, 2.0]) * (1 + q.pick([-2, -1, 0, 1, 2]) * 2.0 ** -52)
                rows.append(("tolerans sınırı", "unit", [x / l * target for x in d], None, name))
    out = []
    for kind, op, a, b, s in rows:
        want = answer(op, a, b, s)
        out.append([kind, op, [bits(x) for x in a], None if b is None else [bits(x) for x in b],
                    s if isinstance(s, str) or s is None else bits(s), shown(want)])
    return out


def shown(v):
    if v is None:
        return None
    if isinstance(v, list):
        return [shown(x) for x in v]
    return "nan" if math.isnan(v) else bits(v)


def document(cases: list[list]) -> dict:
    counts: dict[str, int] = {}
    for c in cases:
        counts[c[1]] = counts.get(c[1], 0) + 1
    return {
        "format": "kentos.linalg-vec",
        "version": 1,
        "note": "kentos-linalg'ın Vec2 ve Vec3 işlemleri (docs/adr/9406). Üreteç: scripts/fixtures/linalg_cases.py; "
                "her adım kesirlerle tam hesaplanır ve en yakın çift duyarlıklı sayıya (eşit uzaklıkta çift olana) "
                "yuvarlanır, uzunluk doğru yuvarlanır, özel değerler IEEE 754'ün kuralıdır. Her durum: tür, işlem, a, "
                "b (yoksa null), sayı (ölçek, oran ya da toleransın adı; yoksa null), beklenen (sayı, sayılar ya da "
                "yön yoksa null). Sayılar IEEE 754 bitleri onaltılık yazıyla; NaN \"nan\".",
        "tolerances": {k: bits(v) for k, v in sorted(TOLERANCES.items())},
        "counts": counts,
        "cases": cases,
    }


def text(doc: dict) -> str:
    head = json.dumps({k: v for k, v in doc.items() if k != "cases"}, ensure_ascii=False, indent=1)[:-2]
    rows = ",\n".join("  " + json.dumps(c, ensure_ascii=False) for c in doc["cases"])
    return f'{head},\n "cases": [\n{rows}\n ]\n}}\n'


def files() -> dict[str, str]:
    return {"vec.json": text(document(vec_cases()))}


def main() -> int:
    new = files()
    if "--check" in sys.argv[1:]:
        stale = [name for name, body in new.items()
                 if not (OUT / name).exists() or (OUT / name).read_text(encoding="utf-8") != body]
        if stale:
            print(f"güncel değil: {', '.join(stale)}; python3 {Path(__file__).relative_to(ROOT)} ile yeniden yazın.")
            return 1
        print(f"lineer cebir durumları güncel: {', '.join(sorted(new))}.")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    for name, body in new.items():
        (OUT / name).write_text(body, encoding="utf-8")
        print(f"yazıldı: {(OUT / name).relative_to(ROOT)} ({body.count(chr(10) + '  [')} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
