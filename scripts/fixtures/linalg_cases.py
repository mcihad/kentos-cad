#!/usr/bin/env python3
"""The linear algebra base's shared cases (docs/adr/9406, plan/geometri.md GM-02), without KentOS code.

Each operation of `kentos-linalg` is IEEE 754 arithmetic in a written order, so its answer is one double. Here the same
steps are taken in exact rational arithmetic and each step's exact value is rounded to the nearest double (a tie to the
even one) by comparing it with the middles between doubles: no floating-point operation decides a result. A length is
the nearest double to the exact one (numeric_hypot.py, numeric_hypot3.py). IEEE 754's special values (NaN, infinities,
the zero's sign) follow its rules, written out below.

  vec.json     Vec2 and Vec3: add, sub, neg, scale, dot, cross, perp, lerp, mid, cross_at and rotate (the plane's), len,
               len2, dist, dist2, try_unit
  mat.json     det2, det3, Mat2 and Mat3 (apply, mul), Mat4 (column by column: mul, apply)
  affine.json  the plane's map (compose, apply, apply_linear, determinant, rotation, scaling, mirror, from_raster),
               space's (apply, then, determinant, inverse) and rotation_zyx
  small.json   solve under each pivot rule, sym2_eigen, sym_eigen (cyclic Jacobi)
  sym2.json    a symmetric 2×2's exact eigenvalues, each the nearest double: flat ellipses of either sign,
               an adjustment's error ellipse, the sums of squares of points along a line at map coordinates
  dense.json   Cholesky under each rule (factor, solve, L⁻¹, A⁻¹), LU under each pivot rule (two right sides)
  sparse.json  reverse Cuthill–McKee; the envelope's Cholesky under each rule (factor, solve, the inverse's entries
               within the envelope); sparse rows' Gram factor under each rule (kept, dropped and lengthless rows, a
               solve, the least-norm solution, a vector's part outside the rows' span)

A sine, a cosine and an atan2 are taken from mpmath at 320 bits, turned into an exact fraction and rounded once; the
same at 640 bits must give the same double, else the script stops. A square root is the nearest double to an integer
square root's exact fraction.

The inputs: a drawing's coordinates, a map's (a projected grid's 4.4 · 10⁶ m and millimetres), a large and a small
component together, every range of exponents (products that overflow and underflow), subnormals, zeros of both signs,
NaN and infinities, and lengths at a tolerance's edge; for the systems also nearly dependent rows, a projective fit's
normal equations (blocks of exact zeros) and multipliers of ±0 against a right side of −0.

  python3 scripts/fixtures/linalg_cases.py          # writes fixtures/linalg/v1/*.json
  python3 scripts/fixtures/linalg_cases.py --check  # fails when a file differs
"""

from __future__ import annotations

import heapq
import json
import math
import struct
import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from numeric_hypot import reference as hypot2  # noqa: E402  (the plane's correctly rounded length)
from numeric_hypot3 import reference as hypot3  # noqa: E402  (space's)
from numeric_products import reference as diff_of_products  # noqa: E402  (a·b − c·d, correctly rounded)

import mpmath  # noqa: E402  (a sine and a cosine at 320 and 640 bits)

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
    if op == "mid":
        return [div(add(x, y), 2.0) for x, y in zip(a, b)]
    if op == "cross_at":
        return cross(difference(a, b), difference(a, s))
    if op == "rotate":
        sn, cs = trig(s)
        return [sub(mul(a[0], cs), mul(a[1], sn)), add(mul(a[0], sn), mul(a[1], cs))]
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
    # The plane's midpoint, (a + b) / 2 with the sum rounded first; its own sequence, so the cases above stay as they
    # were. Two of the largest give infinity (the sum overflows); an odd subnormal sum halves to the even neighbour.
    m = Sequence()
    m.seed = 0x510E527FADE682D1
    for kind in KINDS:
        for _ in range(30):
            a = vector(m, kind, 2)
            rows.append((kind, "mid", a, vector(m, kind, 2), None))
    # The cross product at a point o, (a − o) × (b − o): o is the case's a, a its b, b its number. Its own sequence.
    c = Sequence()
    c.seed = 0x1F83D9ABFB41BD6B
    for kind in KINDS:
        for _ in range(30):
            o = vector(c, kind, 2)
            a = vector(c, kind, 2)
            rows.append((kind, "cross_at", o, a, vector(c, kind, 2)))
    # The plane's turn by an angle, (x·c − y·s, x·s + y·c) with c and s its cosine and sine, each the nearest double.
    # Its own sequence; the angles are the plane maps' (affine.json).
    r = Sequence()
    r.seed = 0x5BE0CD19137E2179
    for kind in KINDS:
        for _ in range(30):
            rows.append((kind, "rotate", vector(r, kind, 2), None, angle(r, kind)))
    out = []
    for kind, op, a, b, s in rows:
        want = answer(op, a, b, s)
        number = [bits(x) for x in s] if isinstance(s, list) else s if isinstance(s, str) or s is None else bits(s)
        out.append([kind, op, [bits(x) for x in a], None if b is None else [bits(x) for x in b], number, shown(want)])
    return out


def shown(v):
    if v is None:
        return None
    if isinstance(v, list):
        return [shown(x) for x in v]
    return "nan" if math.isnan(v) else bits(v)


def trig(x: float) -> tuple[float, float]:
    """sin x and cos x, each the nearest double: mpmath at 320 bits, exactly as a fraction, rounded once; 640 bits
    must agree. NaN for an angle that is not finite."""
    if not math.isfinite(x):
        return math.nan, math.nan
    out = []
    for prec in (320, 640):
        with mpmath.workprec(prec):
            pair = []
            for f in (mpmath.sin, mpmath.cos):
                v = f(mpmath.mpf(x))
                # The value exactly: (−1)^negative · mantissa · 2^exponent (mpmath keeps the sign apart).
                negative, man, exp, _ = v._mpf_
                r = (-1) ** negative * Fraction(int(man)) * Fraction(2) ** int(exp) if man else Fraction(0)
                pair.append(nearest(r) if r != 0 else 0.0 * sign(x))
            out.append(tuple(pair))
    assert out[0] == out[1] or any(map(math.isnan, out[0])), f"sin/cos of {x!r} differ between 320 and 640 bits"
    return out[0]


def det2(a, b, c, d):
    return sub(mul(a, d), mul(b, c))


def det3(m):
    """Rows m (3×3), expanded along the first row in the written order."""
    x = sub(mul(m[1][1], m[2][2]), mul(m[1][2], m[2][1]))
    y = sub(mul(m[1][0], m[2][2]), mul(m[1][2], m[2][0]))
    z = sub(mul(m[1][0], m[2][1]), mul(m[1][1], m[2][0]))
    return add(sub(mul(m[0][0], x), mul(m[0][1], y)), mul(m[0][2], z))


def rows(flat, n):
    return [flat[n * r:n * r + n] for r in range(n)]


def chain(terms):
    """Left to right: ((t0 + t1) + t2) + …"""
    s = terms[0]
    for x in terms[1:]:
        s = add(s, x)
    return s


def mat_answer(op, args):
    if op == "det2":
        return det2(*args[0])
    if op == "det3":
        return det3(rows(args[0], 3))
    if op in ("mat2_apply", "mat3_apply"):
        n = 2 if op == "mat2_apply" else 3
        m, v = rows(args[0], n), args[1]
        return [chain([mul(m[r][k], v[k]) for k in range(n)]) for r in range(n)]
    if op in ("mat2_mul", "mat3_mul"):
        n = 2 if op == "mat2_mul" else 3
        a, b = rows(args[0], n), rows(args[1], n)
        return [chain([mul(a[r][k], b[k][c]) for k in range(n)]) for r in range(n) for c in range(n)]
    if op == "mat4_mul":
        a, b = args
        at = lambda m, r, c: m[c * 4 + r]  # noqa: E731  column by column
        return [chain([mul(at(a, i % 4, k), at(b, k, i // 4)) for k in range(4)]) for i in range(16)]
    if op == "mat4_apply":
        m, v = args
        at = lambda r, c: m[c * 4 + r]  # noqa: E731
        return [chain([mul(at(r, 0), v[0]), mul(at(r, 1), v[1]), mul(at(r, 2), v[2]), at(r, 3)]) for r in range(4)]
    raise AssertionError(op)


def given_or(x, fallback):
    return fallback if (x == 0 or math.isnan(x)) else x


def affine_answer(op, args):
    if op == "compose":
        a2, b2, c2, d2, e2, f2 = args[0]
        a1, b1, c1, d1, e1, f1 = args[1]
        return [add(mul(a2, a1), mul(c2, b1)), add(mul(b2, a1), mul(d2, b1)), add(mul(a2, c1), mul(c2, d1)),
                add(mul(b2, c1), mul(d2, d1)), chain([mul(a2, e1), mul(c2, f1), e2]),
                chain([mul(b2, e1), mul(d2, f1), f2])]
    if op == "apply":
        m, (x, y) = args
        return [chain([mul(m[0], x), mul(m[2], y), m[4]]), chain([mul(m[1], x), mul(m[3], y), m[5]])]
    if op == "apply_linear":
        m, (x, y) = args
        return [add(mul(m[0], x), mul(m[2], y)), add(mul(m[1], x), mul(m[3], y))]
    if op == "determinant":
        m = args[0]
        return sub(mul(m[0], m[3]), mul(m[1], m[2]))
    if op == "rotation":
        (angle,), (ox, oy) = args
        s, c = trig(angle)
        return [c, s, -s, c, add(sub(ox, mul(c, ox)), mul(s, oy)), sub(sub(oy, mul(s, ox)), mul(c, oy))]
    if op == "scaling":
        (s,), (ox, oy) = args
        return [s, 0.0, 0.0, s, mul(ox, sub(1.0, s)), mul(oy, sub(1.0, s))]
    if op == "mirror":
        (px, py), (qx, qy) = args
        dx, dy = sub(qx, px), sub(qy, py)
        l2 = given_or(add(mul(dx, dx), mul(dy, dy)), 1.0)
        a = div(sub(mul(dx, dx), mul(dy, dy)), l2)
        b = div(mul(mul(2.0, dx), dy), l2)
        return [a, b, b, -a, sub(sub(px, mul(a, px)), mul(b, py)), add(sub(py, mul(b, px)), mul(a, py))]
    if op == "from_raster":
        x0, a, b, y0, c, d = args[0]
        return [a, c, b, d, x0, y0]
    if op == "affine3_apply":
        m, (x, y, z) = args
        return [chain([mul(m[4 * r], x), mul(m[4 * r + 1], y), mul(m[4 * r + 2], z), m[4 * r + 3]]) for r in range(3)]
    if op == "affine3_then":
        b, a = args  # self, after
        out = []
        for k in range(12):
            i, j = k // 4, k % 4
            s = chain([mul(a[4 * i], b[j]), mul(a[4 * i + 1], b[4 + j]), mul(a[4 * i + 2], b[8 + j])])
            out.append(add(s, a[4 * i + 3]) if j == 3 else s)
        return out
    if op == "affine3_determinant":
        m = args[0]
        return det3([m[0:3], m[4:7], m[8:11]])
    if op == "affine3_inverse":
        m = args[0]
        d = det3([m[0:3], m[4:7], m[8:11]])
        if not (d != 0 and math.isfinite(d)):
            return None
        pairs = [((5, 10), (6, 9)), ((2, 9), (1, 10)), ((1, 6), (2, 5)), ((6, 8), (4, 10)), ((0, 10), (2, 8)),
                 ((2, 4), (0, 6)), ((4, 9), (5, 8)), ((1, 8), (0, 9)), ((0, 5), (1, 4))]
        i = [div(sub(mul(m[p], m[q]), mul(m[r], m[s])), d) for (p, q), (r, s) in pairs]
        t = [-chain([mul(i[3 * r], m[3]), mul(i[3 * r + 1], m[7]), mul(i[3 * r + 2], m[11])]) for r in range(3)]
        return [i[0], i[1], i[2], t[0], i[3], i[4], i[5], t[1], i[6], i[7], i[8], t[2]]
    if op == "rotation_zyx":
        x, y, z = args[0]
        sa, ca = trig(x)
        sb, cb = trig(y)
        sg, cg = trig(z)
        return [mul(cg, cb), add(mul(-sg, ca), mul(mul(cg, sb), sa)), add(mul(sg, sa), mul(mul(cg, sb), ca)),
                mul(sg, cb), add(mul(cg, ca), mul(mul(sg, sb), sa)), add(mul(-cg, sa), mul(mul(sg, sb), ca)),
                -sb, mul(cb, sa), mul(cb, ca)]
    raise AssertionError(op)


def numbers(q: Sequence, kind: str, n: int) -> list[float]:
    """n numbers of a kind: a drawing's, a map's (a translation's 4.4 · 10⁶ m among a rotation's), and the rest as
    vector() gives them."""
    if kind == "harita":
        return [q.pick([q.between(-1.0, 1.0), 4_420_187.52 + round(q.between(0, 1e3), 3),
                        486_512.34 + round(q.between(0, 1e3), 3)]) for _ in range(n)]
    if kind == "tekile yakın":
        # Rows nearly dependent: the second and third a multiple of the first plus a whisker.
        base = [q.between(-10.0, 10.0) for _ in range(n)]
        return [x * (1 + q.pick([0.0, 2.0 ** -40, -(2.0 ** -52)])) for x in base]
    out: list[float] = []
    while len(out) < n:
        out += vector(q, kind, 3)
    return out[:n]


MAT_KINDS = ("çizim", "harita", "büyük ve küçük", "her üs", "subnormal", "sıfır", "özel", "tekile yakın")


def mat_cases() -> list[list]:
    q = Sequence()
    q.seed = 0xBB67AE8584CAA73B
    shapes = {"det2": (4,), "det3": (9,), "mat2_apply": (4, 2), "mat2_mul": (4, 4), "mat3_apply": (9, 3),
              "mat3_mul": (9, 9), "mat4_mul": (16, 16), "mat4_apply": (16, 3)}
    out = []
    for kind in MAT_KINDS:
        for op, shape in shapes.items():
            for _ in range(20):
                args = [numbers(q, kind, n) for n in shape]
                if kind == "tekile yakın" and op == "det3":
                    r0 = args[0][0:3]
                    k1, k2 = q.between(-3.0, 3.0), q.between(-3.0, 3.0)
                    args[0] = r0 + [x * k1 for x in r0] + [x * k2 * (1 + q.pick([0.0, 2.0 ** -45])) for x in r0]
                out.append([kind, op, [[bits(x) for x in a] for a in args], shown(mat_answer(op, args))])
    return out


AFFINE_SHAPES = {"compose": (6, 6), "apply": (6, 2), "apply_linear": (6, 2), "determinant": (6,), "rotation": (1, 2),
                 "scaling": (1, 2), "mirror": (2, 2), "from_raster": (6,), "affine3_apply": (12, 3),
                 "affine3_then": (12, 12), "affine3_determinant": (12,), "affine3_inverse": (12,),
                 "rotation_zyx": (3,)}


def angle(q: Sequence, kind: str) -> float:
    if kind == "özel":
        return q.pick([math.nan, math.inf, -math.inf, 0.0, -0.0, math.pi])
    if kind == "her üs":
        return q.signed(q.between(1.0, 2.0) * 2.0 ** int(q.between(-60, 60)))
    if kind == "sıfır":
        return q.pick([0.0, -0.0])
    return q.pick([q.between(-math.pi, math.pi), q.between(-1e-3, 1e-3), math.pi / 2, -math.pi, math.pi / 6,
                   q.between(-100.0, 100.0)])


def affine_cases() -> list[list]:
    q = Sequence()
    q.seed = 0x3C6EF372FE94F82B
    out = []
    for kind in MAT_KINDS:
        for op, shape in AFFINE_SHAPES.items():
            for _ in range(20):
                if op == "rotation":
                    args = [[angle(q, kind)], numbers(q, kind, 2)]
                elif op == "rotation_zyx":
                    args = [[angle(q, kind), angle(q, kind), angle(q, kind)]]
                elif op == "scaling":
                    args = [[q.pick([2.0, 0.5, -1.0, q.between(0.1, 10.0)] if kind != "özel" else [math.nan, 0.0])],
                            numbers(q, kind, 2)]
                else:
                    args = [numbers(q, kind, n) for n in shape]
                out.append([kind, op, [[bits(x) for x in a] for a in args], shown(affine_answer(op, args))])
    return out


def total(terms):
    """Rust's f64 `sum()`: from −0.0, left to right."""
    s = -0.0
    for x in terms:
        s = add(s, x)
    return s


def root(x: float) -> float:
    """The nearest double to √x from an integer square root, no floating-point operation deciding it; IEEE 754's
    √(±0) = ±0, √inf = inf and NaN below zero."""
    if math.isnan(x) or x < 0:
        return math.nan
    if x == 0 or math.isinf(x):
        return x
    r = Fraction(x)
    scale = 1 << 120
    m = r.numerator * r.denominator * scale * scale
    i = math.isqrt(m)
    # √x = √m / (denominator · scale) lies in [i, i + 1) of those steps. Every double near it and every middle
    # between two is a whole number of steps, so a root that is not whole rounds as i + ½ does.
    return nearest(Fraction(2 * i + (i * i != m), 2 * r.denominator * scale))


def signum(x: float) -> float:
    """f64::signum: ±1 by the sign bit (−0 gives −1), NaN for NaN."""
    return math.nan if math.isnan(x) else sign(x)


def maximum(a: float, b: float) -> float:
    """kentos_num::maximum: NaN when either is one, +0 after −0."""
    if math.isnan(a) or math.isnan(b):
        return math.nan
    if a == b:
        return b if sign(a) < 0 else a
    return a if a > b else b


def exactly(v) -> Fraction:
    """An mpmath number as the fraction it is (mpmath keeps the sign apart from the mantissa)."""
    negative, man, exp, _ = v._mpf_
    return (-1) ** negative * Fraction(int(man)) * Fraction(2) ** int(exp) if man else Fraction(0)


def rounded(f) -> float:
    """f() at 320 bits as the nearest double; the same at 640 bits must agree."""
    out = []
    for prec in (320, 640):
        with mpmath.workprec(prec):
            out.append(nearest(exactly(f())))
    assert out[0] == out[1], "320 and 640 bits differ"
    return out[0]


PI = rounded(lambda: mpmath.pi)
HALF_PI = rounded(lambda: mpmath.pi / 2)
QUARTER_PI = rounded(lambda: mpmath.pi / 4)
THREE_QUARTER_PI = rounded(lambda: 3 * mpmath.pi / 4)


def arctan2(y: float, x: float) -> float:
    """atan2(y, x), the nearest double: IEEE 754's special values written out, the rest from mpmath (rounded())."""
    if math.isnan(y) or math.isnan(x):
        return math.nan
    if y == 0:
        return y if sign(x) > 0 else math.copysign(PI, y)
    if math.isinf(y):
        if math.isinf(x):
            return math.copysign(QUARTER_PI if x > 0 else THREE_QUARTER_PI, y)
        return math.copysign(HALF_PI, y)
    if x == 0:
        return math.copysign(HALF_PI, y)
    if math.isinf(x):
        return math.copysign(0.0, y) if x > 0 else math.copysign(PI, y)
    return rounded(lambda: mpmath.atan2(mpmath.mpf(y), mpmath.mpf(x)))


def threshold(rule: str, share: float, a) -> float:
    """Pivot::threshold, read from the matrix before elimination."""
    if rule == "exact":
        return 0.0
    if rule == "absolute":
        return share
    entries = [a[i][i] for i in range(len(a))] if rule == "diagonal" else [x for row in a for x in row]
    largest = 0.0
    for x in entries:
        largest = maximum(largest, abs(x))
    return mul(share, largest)


def size(x: float):
    """|x| in total_cmp's order: a NaN above +inf."""
    return (1, 0.0) if math.isnan(x) else (0, abs(x))


def solve(a, b, rule: str, share: float):
    """small::solve: partial pivoting (the last of the largest), a zero multiplier's row left as it is, the back
    substitution summed from −0 in column order; None for a pivot not above the threshold or a solution not finite."""
    n = len(b)
    a, b = [row[:] for row in a], b[:]
    least = threshold(rule, share, a)
    for col in range(n):
        p = col
        for i in range(col + 1, n):
            if size(a[i][col]) >= size(a[p][col]):
                p = i
        if not (abs(a[p][col]) > least):
            return None
        a[col], a[p] = a[p], a[col]
        b[col], b[p] = b[p], b[col]
        for r in range(col + 1, n):
            f = div(a[r][col], a[col][col])
            if f != 0:
                for k in range(col, n):
                    a[r][k] = sub(a[r][k], mul(f, a[col][k]))
                b[r] = sub(b[r], mul(f, b[col]))
    x = [0.0] * n
    for i in reversed(range(n)):
        x[i] = div(sub(b[i], total([mul(a[i][k], x[k]) for k in range(i + 1, n)])), a[i][i])
    return x if all(math.isfinite(v) for v in x) else None


def over_determinant(p: float, q: float, s: float, first: float):
    """The eigenvalue that is not `first`: the determinant ps − q², correctly rounded, over it, when the determinant is
    a normal double or finite beside a first of at least ½; else none."""
    det = diff_of_products(p, s, q, q)
    normal = math.isfinite(det) and abs(det) >= 2.0 ** -1022
    if (normal or (math.isfinite(det) and abs(first) >= 0.5)) and first != 0:
        return div(det, first)
    return None


def sym2(p: float, q: float, s: float) -> list[float]:
    """sym2_eigen: m ± r, the one of the larger size by the closed form and the other by the determinant over it."""
    mid = div(add(p, s), 2.0)
    r = length([div(sub(p, s), 2.0), q])
    angle = mul(0.5, arctan2(mul(2.0, q), sub(p, s)))
    if mid >= 0:
        larger = add(mid, r)
        smaller = over_determinant(p, q, s, larger)
        return [larger, sub(mid, r) if smaller is None else smaller, angle]
    smaller = sub(mid, r)
    larger = over_determinant(p, q, s, smaller)
    return [add(mid, r) if larger is None else larger, smaller, angle]


def turn_columns(m, p: int, q: int, c: float, s: float) -> None:
    for row in m:
        mp, mq = row[p], row[q]
        row[p] = sub(mul(c, mp), mul(s, mq))
        row[q] = add(mul(s, mp), mul(c, mq))


def ascending(x: float):
    """total_cmp's order of a number that is not NaN: −0 below +0."""
    return (x, 0 if sign(x) < 0 else 1)


def jacobi(m) -> list[float]:
    """small::sym_eigen: the eigenvalues ascending, then the eigenvectors' matrix row by row."""
    n = len(m)
    a = [row[:] for row in m]
    v = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    for _ in range(100):
        if total([mul(a[i][j], a[i][j]) for i in range(n) for j in range(n) if j != i]) <= 1e-300:
            break
        for p in range(n):
            for q in range(p + 1, n):
                if a[p][q] == 0:
                    continue
                theta = div(sub(a[q][q], a[p][p]), mul(2.0, a[p][q]))
                if theta == 0:
                    t = 1.0
                else:
                    t = div(signum(theta), add(abs(theta), root(add(mul(theta, theta), 1.0))))
                c = div(1.0, root(add(mul(t, t), 1.0)))
                s = mul(t, c)
                turn_columns(a, p, q, c, s)
                rp, rq = a[p][:], a[q][:]
                for k in range(n):
                    a[p][k] = sub(mul(c, rp[k]), mul(s, rq[k]))
                    a[q][k] = add(mul(s, rp[k]), mul(c, rq[k]))
                turn_columns(v, p, q, c, s)
    assert not any(math.isnan(a[i][i]) for i in range(n)), "a NaN eigenvalue's place is its sign's, the processor's"
    order = sorted(range(n), key=lambda i: ascending(a[i][i]))
    return [a[i][i] for i in order] + [v[r][i] for r in range(n) for i in order]


SOLVE_RULES = {"solve_exact": ("exact", (None,)), "solve_absolute": ("absolute", (1e-12, 1e-6, 1.0)),
               "solve_diagonal": ("diagonal", (1e-12, 1e-6)), "solve_largest": ("largest", (1e-13, 1e-12))}


def system(q: Sequence, kind: str, n: int):
    """n equations of a kind: a drawing's, a map's and the rest as numbers() gives them; nearly dependent rows (the
    last ones a multiple of the first plus a whisker near the rules' shares); and normal equations AᵀA x = Aᵀb of a
    projective fit's rows, whose blocks are exact zeros."""
    if kind == "tekile yakın":
        first = [q.between(-10.0, 10.0) for _ in range(n)]
        rows_ = [first]
        for r in range(1, n):
            if r < n - 2:
                rows_.append([q.between(-10.0, 10.0) for _ in range(n)])
            else:
                k, w = q.between(-3.0, 3.0), q.pick([0.0, 1e-13, 1e-12, 2e-12, 1e-11, 2.0 ** -40])
                rows_.append([k * x + w * q.between(-1.0, 1.0) for x in first])
        return rows_, [q.between(-10.0, 10.0) for _ in range(n)]
    if kind == "normal denklemler":
        m = 2 * n
        design, rhs = [], []
        for _ in range(m // 2):
            x, y = q.between(-1.0, 1.0), q.between(-1.0, 1.0)
            tx, ty = q.between(-1.0, 1.0), q.between(-1.0, 1.0)
            # Past eight unknowns, two second-order terms (no further draws, so the smaller systems stay as they were).
            whole = [x, y, 1.0, 0.0, 0.0, 0.0, -x * tx, -y * tx, x * x, 0.0]
            design += [whole[:n], ([0.0, 0.0, 0.0, x, y, 1.0, -x * ty, -y * ty, 0.0, y * y])[:n]]
            rhs += [tx, ty]
        ata = [[0.0] * n for _ in range(n)]
        atb = [0.0] * n
        for row, r in zip(design, rhs):
            for i in range(n):
                atb[i] += row[i] * r
                for j in range(n):
                    ata[i][j] += row[i] * row[j]
        return ata, atb
    if kind == "sıfır çarpanı":
        # Zeros of both signs under the diagonal make multipliers of ±0, and a right side of −0 and negatives is where
        # subtracting zero times a row would turn a −0 into +0: the row is left as it is.
        a = [[q.pick([1.0, -2.0, 0.5, q.between(-4.0, 4.0)]) if j >= i else q.pick([0.0, -0.0, 0.0, q.between(-1, 1)])
              for j in range(n)] for i in range(n)]
        return a, [q.pick([-0.0, 0.0, -1.5, 2.0, q.between(-3.0, 3.0)]) for _ in range(n)]
    flat = numbers(q, kind, n * n + n)
    return rows(flat[:n * n], n), flat[n * n:]


def symmetric(q: Sequence, kind: str, n: int):
    """A symmetric n × n of a kind: the upper triangle as numbers() gives it, mirrored; or only a diagonal; or
    eigenvalues repeated (Q·diag·Qᵀ of a turn, rounded on the way)."""
    if kind == "köşegen":
        return [[q.between(-10.0, 10.0) if i == j else 0.0 for j in range(n)] for i in range(n)]
    if kind == "katlı":
        values = [q.pick([1.0, 2.0])] * (n - 1) + [q.between(-3.0, 3.0)]
        turn = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
        for p in range(n):
            for r in range(p + 1, n):
                c, s = trig(q.between(-math.pi, math.pi))[::-1]
                for row in turn:
                    row[p], row[r] = c * row[p] - s * row[r], s * row[p] + c * row[r]
        m = [[sum(turn[i][k] * values[k] * turn[j][k] for k in range(n)) for j in range(n)] for i in range(n)]
    elif kind == "geniş üs":
        m = rows([q.signed(q.between(1.0, 2.0) * 2.0 ** int(q.between(-120, 120))) for _ in range(n * n)], n)
    else:
        m = rows(numbers(q, kind, n * n), n)
    # Symmetric exactly: the upper triangle mirrored.
    return [[m[min(i, j)][max(i, j)] for j in range(n)] for i in range(n)]


SOLVE_KINDS = MAT_KINDS + ("normal denklemler", "sıfır çarpanı")
EIGEN_KINDS = ("çizim", "harita", "büyük ve küçük", "geniş üs", "subnormal", "sıfır", "tekile yakın", "köşegen",
               "katlı")
SYM2_KINDS = MAT_KINDS


def small_cases() -> list[list]:
    q = Sequence()
    q.seed = 0xA54FF53A5F1D36F1
    out = []
    for kind in SOLVE_KINDS:
        for n in (1, 2, 3, 4, 6, 8):
            for op, (rule, shares) in SOLVE_RULES.items():
                for _ in range(4):
                    a, b = system(q, kind, n)
                    share = q.pick(shares)
                    args = [[x for row in a for x in row], b] + ([] if share is None else [[share]])
                    out.append([kind, op, [[bits(x) for x in v] for v in args], shown(solve(a, b, rule, share))])
    for kind in SYM2_KINDS:
        for _ in range(40):
            p, qq, s = numbers(q, kind, 3)
            out.append([kind, "sym2_eigen", [[bits(p), bits(qq), bits(s)]], shown(sym2(p, qq, s))])
    for kind in EIGEN_KINDS:
        for n, count in ((2, 8), (3, 8), (4, 4), (6, 3)):
            for _ in range(count):
                m = symmetric(q, kind, n)
                out.append([kind, "sym_eigen", [[bits(x) for row in m for x in row]], shown(jacobi(m))])
    return out



def near(x: Fraction) -> float:
    return 0.0 if x == 0 else nearest(x)


def root_between(d: Fraction, extra: int) -> tuple[Fraction, Fraction]:
    """Two fractions around √d ≥ 0, `extra` bits past d's own size apart; equal when d is a fraction's square."""
    n, m = d.numerator * d.denominator, d.denominator
    shift = max(0, extra - (n.bit_length() // 2))
    r = math.isqrt(n << (2 * shift))
    unit = m << shift
    if r * r == n << (2 * shift):
        return Fraction(r, unit), Fraction(r, unit)
    return Fraction(r, unit), Fraction(r + 1, unit)


def exact_eigen(p: float, q: float, s: float) -> list[float]:
    """The doubles nearest to the exact eigenvalues of [[p, q], [q, s]], larger first: m ± √D, m = (p + s)/2,
    D = ((p − s)/2)² + q². The one of the larger size is m + √D when m ≥ 0 (m − √D when not), the other the
    determinant ps − q² over it; √D is bracketed by integer square roots, more bits each time, until both ends of
    each eigenvalue round to one double."""
    pp, qq, ss = Fraction(p), Fraction(q), Fraction(s)
    m = (pp + ss) / 2
    d = ((pp - ss) / 2) ** 2 + qq * qq
    det = pp * ss - qq * qq
    extra = 160
    while True:
        lo, hi = root_between(d, extra)
        big = (m + lo, m + hi) if m >= 0 else (m - hi, m - lo)
        if big[0] == 0 and big[1] == 0:
            other = (Fraction(0), Fraction(0))
        else:
            # big does not hold zero: |big| ≥ √D ≥ |p − s|/2 and ≥ |m|, not both zero.
            ends = [det / big[0], det / big[1]]
            other = (min(ends), max(ends))
        one = (near(big[0]), near(big[1]))
        two = (near(other[0]), near(other[1]))
        if one[0] == one[1] and two[0] == two[1]:
            return [one[0], two[0]] if m >= 0 else [two[0], one[0]]
        extra *= 2


SYM2_EXACT_KINDS = ("yassı elips", "eksi yassı elips", "işaretleri ayrı", "hata elipsi", "büyük koordinat", "çizim",
                    "köşegen", "katlı")


def turned(q: Sequence, big: float, small: float) -> tuple[float, float, float]:
    """[[p, q], [q, s]] with eigenvalues big and small, turned by an angle whose cosine and sine are (1 − t²)/(1 + t²)
    and 2t/(1 + t²): only IEEE 754's arithmetic makes the entries."""
    t = q.between(-1.0, 1.0)
    c, s = (1 - t * t) / (1 + t * t), 2 * t / (1 + t * t)
    return big * c * c + small * s * s, (big - small) * s * c, big * s * s + small * c * c


def sym2_exact_cases() -> list[list]:
    q = Sequence()
    q.seed = 0x510E527FADE682D1
    out = []
    for kind in SYM2_EXACT_KINDS:
        for _ in range(150):
            if kind in ("yassı elips", "eksi yassı elips", "işaretleri ayrı"):
                big = q.between(1.0, 2.0) * 2.0 ** int(q.between(-30, 40))
                small = big * q.between(1.0, 2.0) * 2.0 ** -int(q.between(3, 60))
                if kind == "işaretleri ayrı":
                    small = -small
                p, qq, s = turned(q, big, small)
                if kind == "eksi yassı elips":
                    p, qq, s = -p, -qq, -s
            elif kind == "hata elipsi":
                # A point's covariance in m² from an adjustment, the two coordinates nearly fully correlated.
                p, s = q.between(1.0, 9.0) * 1e-6, q.between(1.0, 9.0) * 1e-6
                rho = q.signed(1.0 - q.between(1.0, 2.0) * 2.0 ** -int(q.between(2, 50)))
                p, qq, s = p, rho * math.sqrt(p * s), s
            elif kind == "büyük koordinat":
                # The sums of squares of 30 points of a 3° zone along a line, to the millimetre, about their mean:
                # a standard deviational ellipse's.
                x0, y0 = 486512.34 + round(q.between(0, 1e3), 3), 4420187.52 + round(q.between(0, 1e3), 3)
                dx, dy = q.between(-20.0, 20.0), q.between(-20.0, 20.0)
                spread = q.pick([0.0, 0.001, 0.01])
                pts = [(round(x0 + i * dx + q.between(-spread, spread), 3), round(y0 + i * dy + q.between(-spread, spread), 3))
                       for i in range(30)]
                # Added left to right in doubles (Python's sum() compensates since 3.12).
                mx = my = p = s = qq = 0.0
                for x, y in pts:
                    mx, my = mx + x, my + y
                mx, my = mx / 30, my / 30
                for x, y in pts:
                    p, s, qq = p + (x - mx) * (x - mx), s + (y - my) * (y - my), qq + (x - mx) * (y - my)
            elif kind == "çizim":
                p, qq, s = (q.between(-1e3, 1e3) for _ in range(3))
            elif kind == "köşegen":
                p, qq, s = q.between(-1e3, 1e3), q.pick([0.0, -0.0]), q.between(-1e3, 1e3)
            else:
                v = q.between(-1e3, 1e3)
                p, qq, s = v, q.pick([0.0, v * 2.0 ** -int(q.between(20, 60))]), v
            out.append([kind, "sym2_exact", [[bits(p), bits(qq), bits(s)]], shown(exact_eigen(p, qq, s))])
    return out

def cholesky(a, rule: str, share):
    """dense::Cholesky::factor: column by column, each product subtracted in turn; (L, None) or (None, the column)."""
    n = len(a)
    l = [[0.0] * n for _ in range(n)]
    largest = 0.0
    if rule == "largest":
        for i in range(n):
            largest = maximum(largest, abs(a[i][i]))
        largest = mul(share, largest)
    for k in range(n):
        s = a[k][k]
        for j in range(k):
            s = sub(s, mul(l[k][j], l[k][j]))
        least = 0.0 if rule == "positive" else mul(share, a[k][k]) if rule == "own" else largest
        if not (s > least):
            return None, k
        d = root(s)
        l[k][k] = d
        for i in range(k + 1, n):
            t = a[i][k]
            for j in range(k):
                t = sub(t, mul(l[i][j], l[k][j]))
            l[i][k] = div(t, d)
    return l, None


def forward(l, y):
    for i in range(len(y)):
        t = y[i]
        for j in range(i):
            t = sub(t, mul(l[i][j], y[j]))
        y[i] = div(t, l[i][i])


def cholesky_solve(l, b):
    y = b[:]
    forward(l, y)
    for i in reversed(range(len(y))):
        t = y[i]
        for j in range(i + 1, len(y)):
            t = sub(t, mul(l[j][i], y[j]))
        y[i] = div(t, l[i][i])
    return y


def lower_inverse(l):
    n = len(l)
    w = [[0.0] * n for _ in range(n)]
    for c in range(n):
        for r in range(c, n):
            s = 1.0 if r == c else 0.0
            for k in range(c, r):
                s = sub(s, mul(l[r][k], w[k][c]))
            w[r][c] = div(s, l[r][r])
    return w


def inverse(l):
    n = len(l)
    w = lower_inverse(l)
    q = [[0.0] * n for _ in range(n)]
    for i in range(n):
        for j in range(i + 1):
            t = 0.0
            for k in range(i, n):
                t = add(t, mul(w[k][i], w[k][j]))
            q[i][j] = q[j][i] = t
    return q


def lu_factor(a, rule: str, share):
    """dense::Lu::factor: the last of the largest pivots, rows swapped whole, a zero multiplier's row left."""
    n = len(a)
    lu, piv = [row[:] for row in a], list(range(n))
    least = threshold(rule, share, lu)
    for k in range(n):
        p = k
        for i in range(k + 1, n):
            if size(lu[i][k]) >= size(lu[p][k]):
                p = i
        if not (abs(lu[p][k]) > least):
            return None
        lu[k], lu[p] = lu[p], lu[k]
        piv[k], piv[p] = piv[p], piv[k]
        d = lu[k][k]
        for r in range(k + 1, n):
            f = div(lu[r][k], d)
            lu[r][k] = f
            if f != 0:
                for c in range(k + 1, n):
                    lu[r][c] = sub(lu[r][c], mul(f, lu[k][c]))
    return lu, piv


def lu_solve(factors, b):
    lu, piv = factors
    n = len(b)
    t = [b[p] for p in piv]
    for r in range(n):
        s = t[r]
        for c in range(r):
            if lu[r][c] != 0:
                s = sub(s, mul(lu[r][c], t[c]))
        t[r] = s
    for r in reversed(range(n)):
        s = t[r]
        for c in range(r + 1, n):
            s = sub(s, mul(lu[r][c], t[c]))
        t[r] = div(s, lu[r][r])
    return t


def flat(m) -> list[float]:
    return [x for row in m for x in row]


def definite(q: Sequence, kind: str, n: int):
    """An n × n for a Cholesky factor: B·Bᵀ plus a little diagonal (a drawing's, a map's or mixed sizes), the same
    with too few columns (nearly singular), a symmetric one that is not definite, one with zeros of both signs, one
    with NaN or infinities; its upper triangle is not read."""
    if kind in ("pozitif tanımlı", "harita", "tekile yakın"):
        cols = n if kind != "tekile yakın" else max(1, n - 1)
        if kind == "harita":
            b = [[q.pick([q.between(-1.0, 1.0), 4.4e3 * q.between(0.9, 1.1), q.between(-1e-3, 1e-3)])
                  for _ in range(cols)] for _ in range(n)]
        else:
            b = [[q.between(-3.0, 3.0) for _ in range(cols)] for _ in range(n)]
        whisker = q.pick([1e-3, 1.0]) if kind != "tekile yakın" else q.pick([0.0, 1e-14, 1e-11, 1e-9])
        return [[sum(b[i][k] * b[j][k] for k in range(cols)) + (whisker if i == j else 0.0) for j in range(n)]
                for i in range(n)]
    if kind == "belirsiz":
        m = rows([q.between(-2.0, 2.0) for _ in range(n * n)], n)
        return [[m[min(i, j)][max(i, j)] for j in range(n)] for i in range(n)]
    if kind == "sıfır":
        return [[q.between(1.0, 4.0) if i == j else q.pick([0.0, -0.0, 0.0, q.between(-0.3, 0.3)])
                 for j in range(n)] for i in range(n)]
    if kind == "üçgenin üstü dolu":
        lower = definite(q, "pozitif tanımlı", n)
        return [[lower[i][j] if j <= i else q.pick([math.nan, 1e300, -7.0]) for j in range(n)] for i in range(n)]
    if kind == "özel":
        m = definite(q, "pozitif tanımlı", n)
        i, j = q.next() % n, q.next() % n
        m[max(i, j)][min(i, j)] = q.pick([math.nan, math.inf, -math.inf])
        return m
    raise AssertionError(kind)


def kriging(q: Sequence, n: int):
    """A kriging system on a grid of points (so distances repeat and pivots tie): a linear variogram's γ off the
    diagonal, zero on it, bordered by ones."""
    m = n - 1
    step = q.pick([1.0, 10.0, 2.5])
    pts = [((i % 3) * step, (i // 3) * step) for i in range(m)]
    a = [[0.0] * n for _ in range(n)]
    for i in range(m):
        for j in range(m):
            if i != j:
                a[i][j] = q.pick([1.0, 0.5]) * math.hypot(pts[i][0] - pts[j][0], pts[i][1] - pts[j][1])
        a[i][m] = a[m][i] = 1.0
    return a


DEFINITE_RULES = {"cholesky_positive": ("positive", (None,)), "cholesky_own": ("own", (1e-10, 1e-12)),
                  "cholesky_largest": ("largest", (1e-12,))}
LU_RULES = {"lu_exact": ("exact", (None,)), "lu_absolute": ("absolute", (1e-12, 1.0)),
            "lu_diagonal": ("diagonal", (1e-12,)), "lu_largest": ("largest", (1e-13, 1e-12))}
DEFINITE_KINDS = ("pozitif tanımlı", "harita", "tekile yakın", "belirsiz", "sıfır", "üçgenin üstü dolu", "özel")
LU_KINDS = SOLVE_KINDS + ("kriging",)


def dense_cases() -> list[list]:
    q = Sequence()
    q.seed = 0x9B05688C2B3E6C1F
    out = []
    for kind in DEFINITE_KINDS:
        for n in (1, 2, 3, 4, 5, 7, 10):
            for op, (rule, shares) in DEFINITE_RULES.items():
                for _ in range(2):
                    a = definite(q, kind, n)
                    b = [q.between(-5.0, 5.0) for _ in range(n)]
                    share = q.pick(shares)
                    l, column = cholesky(a, rule, share)
                    want = {"refused": column} if l is None else {
                        "l": shown(flat(l)), "solve": shown(cholesky_solve(l, b)),
                        "lower_inverse": shown(flat(lower_inverse(l))), "inverse": shown(flat(inverse(l)))}
                    args = [flat(a), b] + ([] if share is None else [[share]])
                    out.append([kind, op, [[bits(x) for x in v] for v in args], want])
    for kind in LU_KINDS:
        for n in (1, 2, 3, 4, 6, 8, 10):
            for op, (rule, shares) in LU_RULES.items():
                for _ in range(2):
                    if kind == "kriging":
                        a, b = kriging(q, max(n, 2)), None
                    else:
                        a, b = system(q, kind, n)
                    size_ = len(a)
                    b = b if b is not None else [q.between(0.0, 30.0) for _ in range(size_ - 1)] + [1.0]
                    c = [q.pick([-0.0, q.between(-3.0, 3.0)]) for _ in range(size_)]
                    share = q.pick(shares)
                    factors = lu_factor(a, rule, share)
                    want = None if factors is None else {"x": shown(lu_solve(factors, b)),
                                                         "y": shown(lu_solve(factors, c))}
                    args = [flat(a), b, c] + ([] if share is None else [[share]])
                    out.append([kind, op, [[bits(x) for x in v] for v in args], want])
    return out


def rcm(neighbours):
    """sparse::reverse_cuthill_mckee, step for step: the same levels and the same ties."""
    n = len(neighbours)

    def degree(v):
        return len(neighbours[v])

    def levels(root):
        mark, out = {root}, [[root]]
        while True:
            nxt = []
            for v in out[-1]:
                for w in neighbours[v]:
                    if w not in mark:
                        mark.add(w)
                        nxt.append(w)
            if not nxt:
                return out
            out.append(nxt)

    seen, order = [False] * n, []
    for first in range(n):
        if seen[first]:
            continue
        root = min((v for level in levels(first) for v in level), key=lambda v: (degree(v), v))
        depth = len(levels(root))
        while True:
            far = min(levels(root)[-1], key=lambda v: (degree(v), v))
            deeper = len(levels(far))
            if deeper <= depth:
                break
            root, depth = far, deeper
        seen[root] = True
        k = len(order)
        order.append(root)
        while k < len(order):
            for w in sorted((w for w in neighbours[order[k]] if not seen[w]), key=lambda w: (degree(w), w)):
                seen[w] = True
                order.append(w)
            k += 1
    order.reverse()
    return order


def shuffled(q: Sequence, n: int) -> list[int]:
    """0..n in an order the sequence picks (Fisher and Yates)."""
    out = list(range(n))
    for i in reversed(range(1, n)):
        j = q.next() % (i + 1)
        out[i], out[j] = out[j], out[i]
    return out


def graph(q: Sequence, kind: str, n: int) -> list[list[int]]:
    """n nodes' neighbours, each list ascending and each neighbour once: a ring with chords, a grid with some
    diagonals (a survey network's), random joins, pieces and lone nodes numbered across each other, a star."""
    g = [set() for _ in range(n)]

    def join(a, b):
        if a != b:
            g[a].add(b)
            g[b].add(a)

    if kind == "halka":
        step = q.pick([2, 3, 5])
        for i in range(n):
            join(i, (i + 1) % n)
            join(i, (i + step) % n)
    elif kind == "ızgara":
        w = q.pick([2, 3, 4, 5])
        for i in range(n):
            if (i + 1) % w and i + 1 < n:
                join(i, i + 1)
            if i + w < n:
                join(i, i + w)
            if q.next() % 3 == 0 and (i + 1) % w and i + w + 1 < n:
                join(i, i + w + 1)
    elif kind == "rastgele":
        for i in range(n):
            for _ in range(q.next() % 3):
                join(i, q.next() % n)
    elif kind == "parçalı":
        label = shuffled(q, n)
        i = 0
        while i < n:
            size = 1 + q.next() % 5
            for a in range(i, min(n, i + size) - 1):
                join(label[a], label[a + 1])
            if size > 2 and i + size <= n and q.next() & 1:
                join(label[i], label[i + size - 1])
            i += size
    elif kind == "yıldız":
        hub = q.next() % max(n, 1)
        for i in range(n):
            join(hub, i)
    else:
        raise AssertionError(kind)
    return [sorted(s) for s in g]


GRAPH_KINDS = ("halka", "ızgara", "rastgele", "parçalı", "yıldız")


def envelope_of(g):
    """The order reverse Cuthill–McKee gives g, each node's place in it, and each row's first column."""
    order = rcm(g)
    at = [0] * len(g)
    for p, v in enumerate(order):
        at[v] = p
    first = list(range(len(g)))
    for i, near in enumerate(g):
        for j in near:
            if at[j] < at[i]:
                first[at[i]] = min(first[at[i]], at[j])
    return at, first


def network(q: Sequence, kind: str, g, at, first):
    """The rows within the envelope (row p holds columns first[p]..=p) of a symmetric matrix on g in the order `at`:
    each join's weight off the diagonal with its sign turned, the weights' sum and a little more on it (a network
    tied at every node; a survey network's weights 1/σ² tied at one node; the same untied but for a whisker; some
    weights negative; most weights nought; one entry NaN or infinite). Each entry is as Envelope::add leaves it on a
    zero: 0 + v."""
    n = len(g)
    rows_ = [[0.0] * (p + 1 - first[p]) for p in range(n)]

    def put(i, j, v):
        p, c = max(at[i], at[j]), min(at[i], at[j])
        rows_[p][c - first[p]] = add(rows_[p][c - first[p]], v)

    for i in range(n):
        for j in g[i]:
            if j > i:
                if kind == "harita":
                    s = q.between(1e-3, 2e-2)
                    w = 1.0 / (s * s)
                elif kind == "belirsiz":
                    w = q.between(-1.0, 2.0)
                elif kind == "sıfır":
                    w = q.pick([0.0, 0.0, q.between(0.5, 3.0)])
                else:
                    w = q.between(0.5, 3.0)
                put(i, j, -w)
                put(i, i, w)
                put(j, j, w)
    for i in range(n):
        if kind in ("ağ", "sıfır", "özel", "belirsiz"):
            put(i, i, q.pick([1e-3, 0.5, 1.0]))
        elif kind == "harita" and i == 0:
            put(i, i, 1e6)
        elif kind == "tekile yakın" and i == 0:
            put(i, i, q.pick([0.0, 1e-14, 1e-11, 1e-9]))
    if kind == "özel":
        p = q.next() % n
        c = first[p] + q.next() % (p + 1 - first[p])
        rows_[p][c - first[p]] = q.pick([math.nan, math.inf, -math.inf])
    return rows_


def envelope_cholesky(first, rows_, rule: str, share):
    """sparse::Envelope::cholesky: row by row in place, each entry less its two rows' products in column order over
    the earlier diagonal, the diagonal less its row's squares; (L's rows, None) or (None, the refused row)."""
    n = len(first)
    l = [row[:] for row in rows_]
    largest = 0.0
    if rule == "largest":
        for i in range(n):
            largest = maximum(largest, abs(rows_[i][-1]))
        largest = mul(share, largest)
    for i in range(n):
        fi = first[i]
        for j in range(fi, i):
            fj = first[j]
            s = l[i][j - fi]
            for k in range(max(fi, fj), j):
                s = sub(s, mul(l[i][k - fi], l[j][k - fj]))
            l[i][j - fi] = div(s, l[j][j - fj])
        diagonal = l[i][i - fi]
        s = diagonal
        for k in range(fi, i):
            s = sub(s, mul(l[i][k - fi], l[i][k - fi]))
        least = 0.0 if rule == "positive" else mul(share, diagonal) if rule == "own" else largest
        if not (s > least):
            return None, i
        l[i][i - fi] = root(s)
    return l, None


def envelope_solve(first, l, b):
    """EnvelopeFactor::solve: forward with L, then back: each row divided by its diagonal, then taken from the rows
    it reaches."""
    y = b[:]
    for i in range(len(y)):
        t = y[i]
        for k in range(first[i], i):
            t = sub(t, mul(l[i][k - first[i]], y[k]))
        y[i] = div(t, l[i][i - first[i]])
    for i in reversed(range(len(y))):
        y[i] = div(y[i], l[i][i - first[i]])
        for k in range(first[i], i):
            y[k] = sub(y[k], mul(l[i][k - first[i]], y[i]))
    return y


def envelope_inverse(first, l):
    """EnvelopeFactor::inverse: the Takahashi equations from the last column back, k over the rows below j whose
    envelope reaches it, ascending; an entry outside the envelope read as 0."""
    n = len(first)
    below = [[] for _ in range(n)]
    for i in range(n):
        for j in range(first[i], i):
            below[j].append(i)
    z = [[0.0] * (i + 1 - first[i]) for i in range(n)]

    def entry(i, j):
        r, c = (i, j) if i >= j else (j, i)
        return z[r][c - first[r]] if c >= first[r] else 0.0

    for j in reversed(range(n)):
        ljj = l[j][j - first[j]]
        for i in below[j]:
            s = 0.0
            for k in below[j]:
                s = add(s, mul(l[k][j - first[k]], entry(i, k)))
            z[i][j - first[i]] = div(-s, ljj)
        s = 0.0
        for k in below[j]:
            s = add(s, mul(l[k][j - first[k]], z[k][j - first[k]]))
        z[j][j - first[j]] = div(sub(div(1.0, ljj), s), ljj)
    return z


def gram_dot(a, b) -> float:
    """Two sparse rows' product: their shared columns' products added in column order, from +0."""
    i = j = 0
    s = 0.0
    while i < len(a) and j < len(b):
        if a[i][0] < b[j][0]:
            i += 1
        elif a[i][0] > b[j][0]:
            j += 1
        else:
            s = add(s, mul(a[i][1], b[j][1]))
            i += 1
            j += 1
    return s


def has_length(own: float) -> bool:
    return math.isfinite(own) and own != 0


def gram_factor(rows_, columns: int, rule: str, share):
    """sparse::GramFactor::new: row by row; a row's products with the kept rows it shares a column with, then the
    sparse forward solve over the kept positions it reaches, smallest first (a value of zero skipped)."""
    largest = 0.0
    if rule == "largest":
        for row in rows_:
            own = gram_dot(row, row)
            if has_length(own):
                largest = maximum(largest, abs(own))
        largest = mul(share, largest)
    below, pivots, kept, dropped, zero = [], [], [], [], []
    touching = [[] for _ in range(columns)]
    for i, row in enumerate(rows_):
        own = gram_dot(row, row)
        if not has_length(own):
            zero.append(i)
            continue
        z, heap = {}, []
        for c, _ in row:
            for k in touching[c]:
                if k not in z:
                    z[k] = gram_dot(row, rows_[kept[k]])
                    heapq.heappush(heap, k)
        left, entries = own, []
        while heap:
            k = heapq.heappop(heap)
            zk = z[k]
            if zk == 0:
                continue
            lk = div(zk, pivots[k])
            left = sub(left, mul(zk, lk))
            entries.append((k, lk))
            for j, ljk in below[k]:
                if j not in z:
                    z[j] = 0.0
                    heapq.heappush(heap, j)
                z[j] = sub(z[j], mul(ljk, zk))
        least = 0.0 if rule == "positive" else mul(share, own) if rule == "own" else largest
        if not (left > least):
            dropped.append(i)
            continue
        at = len(kept)
        for k, lk in entries:
            below[k].append((at, lk))
        below.append([])
        pivots.append(left)
        kept.append(i)
        for c, _ in row:
            touching[c].append(at)
    return below, pivots, kept, dropped, zero


def gram_solve(below, pivots, b):
    """GramFactor::solve: forward with L (a zero value skipped), over the pivots, back with Lᵀ (each row's products
    summed as Rust sums, then subtracted once)."""
    y = b[:]
    for k in range(len(y)):
        if y[k] != 0:
            for j, lk in below[k]:
                y[j] = sub(y[j], mul(lk, y[k]))
    for k in range(len(y)):
        y[k] = div(y[k], pivots[k])
    for k in reversed(range(len(y))):
        y[k] = sub(y[k], total([mul(lk, y[j]) for j, lk in below[k]]))
    return y


def least_norm(factor, rows_, b, columns: int):
    """GramFactor::least_norm: the kept rows' shares added column by column."""
    below, pivots, kept, _, _ = factor
    y = gram_solve(below, pivots, b)
    x = [0.0] * columns
    for k, i in enumerate(kept):
        for c, v in rows_[i]:
            x[c] = add(x[c], mul(y[k], v))
    return x


def null_part(factor, rows_, v):
    """GramFactor::null_part: v less the least-norm x whose kept rows' products are v's."""
    b = [total([mul(x, v[c]) for c, x in rows_[i]]) for i in factor[2]]
    along = least_norm(factor, rows_, b, len(v))
    return [sub(a, w) for a, w in zip(v, along)]


def tidy(row) -> list:
    """A row's entries by column ascending, each column once (a repeated one's values added)."""
    out: dict[int, float] = {}
    for c, v in row:
        out[c] = out[c] + v if c in out else v
    return sorted(out.items())


def constraint_rows(q: Sequence, kind: str, m: int):
    """m rows of a constraint solver's Jacobian on points (x, y each a column): a coincidence's two rows, a
    horizontal's and a vertical's, a distance's unit direction, a fix; some repeat what came before. The map's
    points are a projected grid's, a distance's direction is of their difference."""
    points = max(2, m // 2 + 1)
    if kind == "harita":
        xy = [(486_512.34 + round(q.between(0, 1e3), 3), 4_420_187.52 + round(q.between(0, 1e3), 3))
              for _ in range(points)]
    else:
        xy = [(q.between(-1e3, 1e3), q.between(-1e3, 1e3)) for _ in range(points)]
    rows_ = []
    while len(rows_) < m:
        a, b = q.next() % points, q.next() % points
        rule = q.pick(["çakışık", "yatay", "düşey", "uzaklık", "sabit"])
        if rule == "çakışık":
            rows_.append(tidy([(2 * a, 1.0), (2 * b, -1.0)]))
            rows_.append(tidy([(2 * a + 1, 1.0), (2 * b + 1, -1.0)]))
        elif rule == "yatay":
            rows_.append(tidy([(2 * a + 1, 1.0), (2 * b + 1, -1.0)]))
        elif rule == "düşey":
            rows_.append(tidy([(2 * a, 1.0), (2 * b, -1.0)]))
        elif rule == "uzaklık":
            dx, dy = xy[b][0] - xy[a][0], xy[b][1] - xy[a][1]
            d = math.hypot(dx, dy) or 1.0
            ux, uy = dx / d, dy / d
            rows_.append(tidy([(2 * a, -ux), (2 * a + 1, -uy), (2 * b, ux), (2 * b + 1, uy)]))
        else:
            rows_.append(tidy([(2 * a + q.next() % 2, 1.0)]))
    if kind == "harita":
        # The solver weighs its unknowns (an arc's angles by its radius): each column scaled.
        scale = [q.pick([1.0, 1.0, 1e-3, 250.0]) for _ in range(2 * points)]
        rows_ = [[(c, v * scale[c]) for c, v in row] for row in rows_]
    return rows_[:m], 2 * points


def gram_rows(q: Sequence, kind: str, m: int):
    """m sparse rows of a kind and their number of columns: independent ones; some the sum of two before (small
    whole numbers and halves, so the sum is exact); the same with a whisker; rows of no length (empty, zeros of both
    signs, NaN, infinite) among others; a constraint solver's on a drawing's points and on a map's."""
    if kind in ("kısıt", "harita"):
        return constraint_rows(q, kind, m)
    columns = q.pick([max(1, m // 2), m, m + 3, 2 * m])
    rows_ = []
    for i in range(m):
        combine = kind in ("bağımlı", "yakın bağımlı") and i >= 2 and q.next() % 3 == 0
        if combine:
            r1, r2 = rows_[q.next() % i], rows_[q.next() % i]
            a, b = q.pick([1.0, -1.0, 2.0]), q.pick([1.0, -1.0, 0.5])
            row = tidy([(c, a * v) for c, v in r1] + [(c, b * v) for c, v in r2])
            if kind == "yakın bağımlı" and row:
                k = q.next() % len(row)
                c, v = row[k]
                row[k] = (c, v * (1 + q.pick([1e-9, 1e-7, 1e-6, 1e-5])))
        else:
            width = 1 + q.next() % min(4, columns)
            if kind in ("bağımlı", "yakın bağımlı"):
                values = lambda: q.pick([-2.0, -1.0, -0.5, 0.5, 1.0, 2.0, 3.0])  # noqa: E731
            else:
                values = lambda: q.between(-3.0, 3.0)  # noqa: E731
            row = tidy([(q.next() % columns, values()) for _ in range(width)])
            if kind == "sıfır" and q.next() % 3 == 0:
                row = q.pick([[], [(row[0][0], 0.0)], [(c, q.pick([0.0, -0.0])) for c, _ in row],
                              [(c, q.pick([math.nan, math.inf, 1.0])) for c, _ in row]])
        rows_.append(row)
    return rows_, columns


ENVELOPE_RULES = {"envelope_positive": ("positive", (None,)), "envelope_own": ("own", (1e-10, 1e-12)),
                  "envelope_largest": ("largest", (1e-12, 1e-14))}
GRAM_RULES = {"gram_positive": ("positive", (None,)), "gram_own": ("own", (1e-14, 1e-10)),
              "gram_largest": ("largest", (1e-14, 1e-12))}
NETWORK_KINDS = ("ağ", "harita", "tekile yakın", "belirsiz", "sıfır", "özel")
GRAM_KINDS = ("bağımsız", "bağımlı", "yakın bağımlı", "sıfır", "kısıt", "harita")


def sparse_cases() -> list[list]:
    q = Sequence()
    q.seed = 0x3C6EF372FE94F82B
    out = []
    for kind in GRAPH_KINDS:
        for n in (0, 1, 2, 5, 9, 16, 30, 47):
            for _ in range(2):
                g = graph(q, kind, n)
                out.append([kind, "rcm", [g], rcm(g)])
    for kind in NETWORK_KINDS:
        for n in (1, 2, 3, 5, 8, 13, 21, 30):
            for op, (rule, shares) in ENVELOPE_RULES.items():
                for _ in range(2):
                    g = graph(q, q.pick(("halka", "ızgara", "rastgele")) if kind != "harita" else "ızgara", n)
                    at, first = envelope_of(g)
                    rows_ = network(q, kind, g, at, first)
                    b = [q.between(-5.0, 5.0) for _ in range(n)]
                    share = q.pick(shares)
                    l, refused = envelope_cholesky(first, rows_, rule, share)
                    want = {"refused": refused} if l is None else {
                        "l": shown(flat(l)), "solve": shown(envelope_solve(first, l, b)),
                        "inverse": shown(flat(envelope_inverse(first, l)))}
                    args = [first, [bits(x) for x in flat(rows_)], [bits(x) for x in b]]
                    out.append([kind, op, args + ([] if share is None else [[bits(share)]]), want])
    for kind in GRAM_KINDS:
        for m in (1, 2, 3, 5, 8, 13, 21, 34):
            for op, (rule, shares) in GRAM_RULES.items():
                for _ in range(2):
                    rows_, columns = gram_rows(q, kind, m)
                    r = [q.between(-1.0, 1.0) for _ in rows_]
                    v = [1.0 + q.unit() for _ in range(columns)]
                    share = q.pick(shares)
                    factor = gram_factor(rows_, columns, rule, share)
                    below, pivots, kept, dropped, zero = factor
                    b = [r[i] for i in kept]
                    want = {"kept": kept, "dropped": dropped, "zero": zero,
                            "y": shown(gram_solve(below, pivots, b)), "x": shown(least_norm(factor, rows_, b, columns)),
                            "null": shown(null_part(factor, rows_, v))}
                    args = [[[[c, bits(x)] for c, x in row] for row in rows_], [columns], [bits(x) for x in r],
                            [bits(x) for x in v]]
                    out.append([kind, op, args + ([] if share is None else [[bits(share)]]), want])
    return out


COMMON = ("Üreteç: scripts/fixtures/linalg_cases.py (docs/adr/9406); her adım kesirlerle tam hesaplanır ve en yakın "
          "çift duyarlıklı sayıya (eşit uzaklıkta çift olana) yuvarlanır, özel değerler IEEE 754'ün kuralıdır. Sayılar "
          "IEEE 754 bitleri onaltılık yazıyla; NaN \"nan\".")
NOTES = {
    "vec": "kentos-linalg'ın Vec2 ve Vec3 işlemleri; uzunluk doğru yuvarlanır. Her durum: tür, işlem, a, b (yoksa "
           "null), sayı (ölçek, oran, toleransın adı, cross_at'in üçüncü noktası ya da rotate'in açısı; yoksa "
           "null), beklenen (sayı, sayılar ya da yön yoksa null). rotate'in sinüsü ve kosinüsü mpmath'ten 320 bitle, "
           "bir kez yuvarlanarak (640 bitle aynı). ",
    "mat": "kentos-linalg'ın küçük matrisleri: det2, det3, Mat2 ve Mat3 satır satır, Mat4 sütun sütun. Her durum: tür, "
           "işlem, girdiler (her biri bir sayı listesi), beklenen (sayı ya da sayılar). ",
    "affine": "kentos-linalg'ın afin dönüşümleri: düzlemin [a, b, c, d, e, f]'si, rasterin sırasından çeviri, uzayın "
              "satır satır 12 sayısı ve Rz·Ry·Rx; sinüs ve kosinüs mpmath'ten 320 bitle, bir kez yuvarlanarak (640 "
              "bitle aynı). Her durum: tür, işlem, girdiler (her biri bir sayı listesi), beklenen (sayı, sayılar ya da "
              "ters yoksa null). ",
    "sym2": "Simetrik 2×2'nin kesin özdeğerleri (docs/adr/9406 §5.1): her durumda en yakın çift duyarlıklı sayı, "
            "önce büyük. Kökü tam sayı kökleriyle iki yandan sıkıştırılır, iki uç aynı sayıya yuvarlanana dek. "
            "sym2_eigen'in yanıtı bunlardan birkaç birim uzaklıktadır; sınama o sınırı okur. Her durum: tür, işlem, "
            "girdiler (p, q, s), beklenen (büyük, küçük). Bu dosyanın sayıları adımların değil, kesin değerin "
            "yuvarlanmışıdır. ",
    "small": "kentos-linalg'ın küçük sistemleri: kısmi pivotlu Gauss yok etmesi (pivot kuralı işlemin adında: tam, "
             "mutlak, köşegene ya da en büyük sayıya göre; pay girdilerin sonuncusu), simetrik 2×2'nin özdeğerleri ve "
             "ekseni (atan2 mpmath'ten 320 bitle, bir kez yuvarlanarak; 640 bitle aynı), simetrik N×N'nin özdeğerleri "
             "ve özvektörleri (döngülü Jacobi; karekök tam sayı kökünden). Her durum: tür, işlem, girdiler (matris "
             "satır satır, sağ yan, pay), beklenen (çözüm; tekilse ya da sonlu değilse null; büyük ve küçük özdeğer "
             "ve açı; artan özdeğerler ve özvektörlerin matrisi satır satır). ",
    "dense": "kentos-linalg'ın yoğun sistemleri: Cholesky çarpanı (kural işlemin adında: artı, kendi köşegenine ya da en "
             "büyük köşegene göre; yalnız alt üçgen okunur), çözümü, L⁻¹ ve A⁻¹; kısmi pivotlu LU (eşit pivotların "
             "sonuncusu, sıfır çarpanlı satır olduğu gibi kalır) ve iki sağ yanın çözümü. Karekök tam sayı kökünden. "
             "Her durum: tür, işlem, girdiler (matris satır satır, sağ yan(lar), pay), beklenen (Cholesky: l, solve, "
             "lower_inverse, inverse ya da reddedilen sütun refused; LU: x ve y ya da null). ",
    "sparse": "kentos-linalg'ın seyrek sistemleri: ters Cuthill–McKee sırası; zarfta tutulan simetrik matrisin Cholesky "
              "çarpanı (kural işlemin adında: artı, kendi köşegenine ya da en büyük köşegene göre), çözümü ve tersin "
              "zarftaki girdileri (Takahashi denklemleri); seyrek satırların Gram çarpanı (satır sırasıyla LDLᵀ; kural "
              "aynı biçimde) ve onunla en küçük normlu çözüm. Karekök tam sayı kökünden. Her durum: tür, işlem, "
              "girdiler, beklenen. Sıra: girdi komşu listeleri, beklenen düğümlerin yeni sırası. Zarf: girdiler her "
              "satırın ilk sütunu, zarftaki girdiler satır satır, sağ yan, pay; beklenen l, solve ve inverse (zarftaki "
              "girdiler satır satır) ya da reddedilen satır refused. Gram: girdiler satırlar ([sütun, sayı] listeleri), "
              "sütun sayısı, satır başına r, sütun başına v, pay; beklenen kept, dropped, zero, y (tutulan satırların "
              "r'siyle solve), x (aynı b'yle en küçük normlu çözüm), null (v'nin satırların açıklığı dışındaki "
              "parçası). ",
}


def document(name: str, cases: list[list]) -> dict:
    counts: dict[str, int] = {}
    for c in cases:
        counts[c[1]] = counts.get(c[1], 0) + 1
    doc = {"format": f"kentos.linalg-{name}", "version": 1, "note": NOTES[name] + COMMON}
    if name == "vec":
        doc["tolerances"] = {k: bits(v) for k, v in sorted(TOLERANCES.items())}
    doc["counts"] = counts
    doc["cases"] = cases
    return doc


def text(doc: dict) -> str:
    head = json.dumps({k: v for k, v in doc.items() if k != "cases"}, ensure_ascii=False, indent=1)[:-2]
    rows = ",\n".join("  " + json.dumps(c, ensure_ascii=False) for c in doc["cases"])
    return f'{head},\n "cases": [\n{rows}\n ]\n}}\n'


def files() -> dict[str, str]:
    return {
        "vec.json": text(document("vec", vec_cases())),
        "mat.json": text(document("mat", mat_cases())),
        "affine.json": text(document("affine", affine_cases())),
        "small.json": text(document("small", small_cases())),
        "sym2.json": text(document("sym2", sym2_exact_cases())),
        "dense.json": text(document("dense", dense_cases())),
        "sparse.json": text(document("sparse", sparse_cases())),
    }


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
