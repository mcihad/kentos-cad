"""Eğriyi düzenle with Zs: shared cases of cad.curves.edit (docs/adr/9407 decision 25).

    uv run --no-project --with mpmath python3 scripts/fixtures/curves_edit_z_cases.py           # writes the file
    uv run --no-project --with mpmath python3 scripts/fixtures/curves_edit_z_cases.py --check   # writes nothing

Writes fixtures/commands/v1/cad.curves.edit.z.json. The rule, computed here without KentOS code, with mpmath at 40
digits:

- A curve drawn through points (The NURBS Book §9.2.1, as ADR 0259 §3 builds it: chord-length parameters in plan,
  averaged knots; a closed curve periodic, its knots the parameters (odd degree) or their midpoints (even) repeated
  with period 1) passes each point at its Z: the collocation system is solved for the points' x, y and Z alike.
- With end tangents (§9.2.2, ADR 0303 §3) each given end adds a control point and the row of its derivative: in plan
  the unit direction times the chord length of the whole, its Z the end chord's grade (the Z between the end point
  and its neighbour over their distance in plan) times that length.
- A curve by its control points keeps their Zs; a closed one's first `degree` wrapped after the last with theirs. A
  control point removed takes its Z with it.
- A knot inserted (Boehm's rule) in homogeneous coordinates (w·x, w·y, w·z, w): the same curve in space.
- A polyline made of a curve's points takes the curve's Z at each: a curve of degree one is its control points; a
  curve at one Z is at it everywhere (its points are the plan's, ADR 0303's tessellation, curve_edit_cases.py).
- A fit point moved keeps its Z; removed, its Z goes; added on the curve, it takes the curve's Z there, off it none.
  Fit points with Zs and without give no Z to solve: without a choice the command asks (`mixed_dimensions`, status
  `needs_input`, nothing written), `work` gives the ones without the working elevation, `drop` writes the curve in
  plan and says what it lost (`elevation_lost`). Fit points without Zs draw the curve in plan, also said.
- A polyline's vertices with Zs and without made control points are kept as they are: the polyline mixed them.

The curves are at TM coordinates (EPSG:5254, Y east 486 500 m, X north 4 412 300 m) at about 1043 m; the core solves
them at those coordinates, whose last bit is 10⁻⁹ m: the cases compare within 10⁻⁶ (metres, parameters, weights).
"""
import copy
import json
import sys
from pathlib import Path

import mpmath

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from curve_edit_cases import tessellate  # noqa: E402

mpmath.mp.dps = 40

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.curves.edit.z.json"
STYLE = {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}
U = lambda i: f"$uidOf:{i}"  # noqa: E731
E, N = 486_500, 4_412_300
Z = mpmath.mpf("1043.25")
WORK = 1040.5
WITHIN = 1e-6
LABEL = "Eğriyi düzenle"
LOST = {"code": "elevation_lost", "message": "1 nesnenin kotu bu işlemde korunmadı.", "path": "changes"}


def m(v):
    return None if v is None else mpmath.mpf(v)


def num(v):
    v = float(v)
    return int(v) if v.is_integer() else v


XY = object()


def p(x, y, z=XY):
    """A point; `z` None writes `z: null` (a point of a Z list without one), left out writes none (an XY list's)."""
    out = {"x": num(x), "y": num(y)}
    if z is not XY:
        out["z"] = None if z is None else num(z)
    return out


def listed(xys, zs):
    """Points as a list holds them: a Z list (some point with a Z) writes each point's `z`, an XY list none."""
    if zs is None or all(z is None for z in zs):
        return [p(x, y) for x, y in xys]
    return [p(x, y, z) for (x, y), z in zip(xys, zs)]


def node(i, name):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": dict(STYLE), "children": []}


def base(i):
    return {"id": i, "layerId": "cizim", "attrs": {}}


# ── The curves' rules, in 40 digits ──


def chord(a, b):
    return mpmath.sqrt((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2)


def fit_degree(asked, n):
    return max(1, min(asked, n - 1))


def basis_all(k, pp, u, count):
    """N(i, pp) at u for i < count (Cox–de Boor, 0/0 as 0); at the domain's end, k[count], its last span closed."""
    hi = k[count]

    def first(i):
        if k[i] <= u < k[i + 1] or (u == hi and k[i] < k[i + 1] == hi):
            return mpmath.mpf(1)
        return mpmath.mpf(0)

    b = [first(i) for i in range(len(k) - 1)]
    for q in range(1, pp + 1):
        nxt = []
        for i in range(len(k) - 1 - q):
            left = (u - k[i]) / (k[i + q] - k[i]) * b[i] if k[i + q] > k[i] else 0
            right = (k[i + q + 1] - u) / (k[i + q + 1] - k[i + 1]) * b[i + 1] if k[i + q + 1] > k[i + 1] else 0
            nxt.append(left + right)
        b = nxt
    return b[:count]


def solve(rows, rhs):
    """The columns of `rhs` solved on the rows."""
    a = mpmath.matrix(rows)
    return [list(mpmath.lu_solve(a, mpmath.matrix(col))) for col in rhs]


def params(q):
    d = [chord(q[k - 1], q[k]) for k in range(1, len(q))]
    total = sum(d)
    t = [mpmath.mpf(0)]
    for k in range(1, len(q) - 1):
        t.append(t[-1] + d[k - 1] / total)
    t.append(mpmath.mpf(1))
    return d, total, t


def averaged(t, pp):
    n = len(t)
    return [mpmath.mpf(0)] * (pp + 1) + [sum(t[j:j + pp]) / pp for j in range(1, n - pp)] + [mpmath.mpf(1)] * (pp + 1)


def curve(pp, ctrl, zs, knots, weights=None):
    return {"p": pp, "ctrl": ctrl, "zs": zs, "U": knots, "w": weights}


def through_open(q, zs, degree):
    """The open curve through q, each point at its Z (None: in plan)."""
    n = len(q)
    pp = fit_degree(degree, n)
    _, _, t = params(q)
    k = averaged(t, pp)
    rows = [basis_all(k, pp, t[j], n) for j in range(n)]
    cols = [[x for x, _ in q], [y for _, y in q]] + ([zs] if zs is not None else [])
    sol = solve(rows, cols)
    return curve(pp, list(zip(sol[0], sol[1])), sol[2] if zs is not None else [None] * n, k)


def unit(v):
    length = mpmath.sqrt(m(v[0]) ** 2 + m(v[1]) ** 2)
    return m(v[0]) / length, m(v[1]) / length


def through_tangents(q, zs, degree, s, e):
    """The open curve through q leaving along s and arriving along e (either None), each point at its Z."""
    n = len(q)
    d, total, t = params(q)
    ext = [t[0]] + ([t[0]] if s else []) + t[1:n - 1] + ([t[n - 1]] if e else []) + [t[n - 1]]
    mm = len(ext)
    pp = fit_degree(degree, mm)
    k = averaged(ext, pp)
    zs_ = zs if zs is not None else [0] * n
    rows, rhs = [], []

    def point(j):
        rows.append(basis_all(k, pp, t[j], mm))
        rhs.append((q[j][0], q[j][1], zs_[j]))

    def derivative(at, f, direction, grade):
        row = [mpmath.mpf(0)] * mm
        row[at], row[at + 1] = -f, f
        rows.append(row)
        ux, uy = unit(direction)
        rhs.append((ux * total, uy * total, grade * total))

    point(0)
    if s:
        derivative(0, pp / (k[pp + 1] - k[1]), s, (zs_[1] - zs_[0]) / d[0])
    for j in range(1, n - 1):
        point(j)
    if e:
        derivative(mm - 2, pp / (k[mm - 1 + pp] - k[mm - 1]), e, (zs_[n - 1] - zs_[n - 2]) / d[n - 2])
    point(n - 1)
    sol = solve(rows, [[r[c] for r in rhs] for c in range(3)])
    return curve(pp, list(zip(sol[0], sol[1])), sol[2] if zs is not None else [None] * mm, k)


def through_closed(q, zs, degree):
    """The closed (periodic) curve through q, each point at its Z: its first `degree` control points wrapped."""
    n = len(q)
    pp = fit_degree(degree, n)
    d = [chord(q[j], q[(j + 1) % n]) for j in range(n)]
    total = sum(d)
    t = [mpmath.mpf(0)]
    for j in range(1, n):
        t.append(t[-1] + d[j - 1] / total)
    t.append(mpmath.mpf(1))
    base_ = [t[i] if pp % 2 == 1 else (t[i] + t[i + 1]) / 2 for i in range(n)]
    k = [base_[(j - pp) % n] + (j - pp) // n for j in range(n + 2 * pp + 1)]
    rows = []
    for j in range(n):
        tj = t[j] if t[j] >= base_[0] else t[j] + 1
        row = [mpmath.mpf(0)] * n
        for i, v in enumerate(basis_all(k, pp, tj, n + pp)):
            row[i % n] += v
        rows.append(row)
    cols = [[x for x, _ in q], [y for _, y in q]] + ([zs] if zs is not None else [])
    sol = solve(rows, cols)
    wrap = range(n + pp)
    return curve(pp, [(sol[0][i % n], sol[1][i % n]) for i in wrap],
                 [sol[2][i % n] for i in wrap] if zs is not None else [None] * (n + pp), k)


def clamped(pp, n):
    return [0] * (pp + 1) + list(range(1, n - pp)) + [n - pp] * (pp + 1)


def by_control(pp, ctrl, zs, weights, closed):
    n = len(ctrl)
    if closed:
        wrap = range(n + pp)
        return curve(pp, [ctrl[i % n] for i in wrap], [zs[i % n] for i in wrap], list(range(n + 2 * pp + 1)),
                     [weights[i % n] for i in wrap] if weights else None)
    return curve(pp, list(ctrl), list(zs), clamped(pp, n), list(weights) if weights else None)


def at(c, u):
    """The curve's place and Z at u: its control points weighted by their basis functions (and weights)."""
    count = len(c["ctrl"])
    k = [m(v) for v in c["U"]]
    b = basis_all(k, c["p"], m(u), count)
    w = [m(v) for v in c["w"]] if c["w"] else [mpmath.mpf(1)] * count
    den = sum(bi * wi for bi, wi in zip(b, w))
    x = sum(bi * wi * m(q[0]) for bi, wi, q in zip(b, w, c["ctrl"])) / den
    y = sum(bi * wi * m(q[1]) for bi, wi, q in zip(b, w, c["ctrl"])) / den
    z = sum(bi * wi * m(zz) for bi, wi, zz in zip(b, w, c["zs"])) / den
    return x, y, z


def insert(c, u):
    """Boehm's rule: u inserted once, in homogeneous coordinates (w·x, w·y, w·z, w)."""
    pp, k = c["p"], [m(v) for v in c["U"]]
    w = [m(v) for v in c["w"]] if c["w"] else [mpmath.mpf(1)] * len(c["ctrl"])
    hw = [(wi * m(q[0]), wi * m(q[1]), wi * m(z), wi) for q, z, wi in zip(c["ctrl"], c["zs"], w)]
    u = m(u)
    s = max(i for i in range(pp, len(hw)) if k[i] <= u)
    out = []
    for i in range(len(hw) + 1):
        if i <= s - pp:
            out.append(hw[i])
        elif i > s:
            out.append(hw[i - 1])
        else:
            a = (u - k[i]) / (k[i + pp] - k[i])
            out.append(tuple(a * x + (1 - a) * y for x, y in zip(hw[i], hw[i - 1])))
    return curve(pp, [(q[0] / q[3], q[1] / q[3]) for q in out], [q[2] / q[3] for q in out],
                 k[:s + 1] + [u] + k[s + 1:], [q[3] for q in out] if c["w"] else None)


# ── The drawing ──


def moved(c, dy):
    """A curve's control points at TM coordinates, `dy` north of the first."""
    return {**c, "ctrl": [(E + x, N + dy + y) for x, y in c["ctrl"]]}


def nurbs(i, c, fit=None, fit_zs=None, closed=False, ctrl_zs=True):
    """A NURBS object as the document holds it: its control points (with their Zs unless `ctrl_zs` is false), knots,
    weights, closed and periodic, fit points with their Zs."""
    out = {"kind": "nurbs", **base(i), "degree": c["p"],
           "ctrl": listed(c["ctrl"], c["zs"] if ctrl_zs else None), "knots": [num(v) for v in c["U"]]}
    if c["w"]:
        out["weights"] = [num(v) for v in c["w"]]
    if closed:
        out["closed"] = out["periodic"] = True
    if fit is not None:
        out["fit"] = listed(fit, fit_zs)
    return out


def stored(e):
    """A NURBS object's curve as the document holds it, its numbers the doubles written."""
    return curve(e["degree"], [(q["x"], q["y"]) for q in e["ctrl"]], [q.get("z") for q in e["ctrl"]], e["knots"],
                 e.get("weights"))


def at_tm(q, dy):
    return [(E + x, N + dy + y) for x, y in q]


# The open fit curve: a stream bed falling and rising.
PLAN1 = [(0, 0), (12, 7.5), (25, 3), (38, 11), (52, 6.25)]
ZS1 = [Z, Z + mpmath.mpf("1.5"), Z + mpmath.mpf("0.75"), Z + mpmath.mpf("2.25"), Z + 1]
# The closed fit curve: a pond's edge.
PLAN4 = [(60, 10), (80, 8), (86, 22), (70, 30), (56, 22)]
ZS4 = [Z, Z + mpmath.mpf("0.5"), Z + 2, Z + mpmath.mpf("1.25"), Z + mpmath.mpf("0.25")]
COLUMNS = [(0, 40), (8, 46), (16, 38), (24, 47), (32, 41), (40, 44)]
ZS5 = [Z, Z + mpmath.mpf("0.5"), Z + mpmath.mpf("1.75"), Z + 1, Z + mpmath.mpf("2.5"), Z + 2]
SQUARE = [(60, 40), (70, 40), (70, 50), (60, 50)]
ZS6 = [Z, Z + 1, Z + 2, Z + 1]
POLY = [(0, 0), (10, 4), (20, -2), (30, 5), (40, 0)]
ZS7 = [Z, Z + mpmath.mpf("0.8"), Z + mpmath.mpf("1.6"), Z + mpmath.mpf("1.2"), Z + 2]
RING = [(0, 0), (20, 0), (24, 12), (10, 20), (-4, 10)]
ZS8 = [Z, Z + mpmath.mpf("0.4"), Z + 1, Z + mpmath.mpf("0.6"), Z + mpmath.mpf("0.2")]
LINE4 = [(0, 0), (10, 5), (20, 0), (30, 6)]
ZS10 = [Z, Z + mpmath.mpf("1.5"), Z + mpmath.mpf("0.5"), Z + 3]

DY = {1: 0, 2: 100, 3: 200, 4: 300, 5: 400, 6: 500, 7: 600, 8: 700, 9: 800, 10: 900, 11: 1000}

FIT1 = moved(through_open([(m(x), m(y)) for x, y in PLAN1], ZS1, 3), DY[1])
FIT2 = moved(through_open([(m(x), m(y)) for x, y in PLAN1], ZS1, 3), DY[2])
FIT3 = moved(through_open([(m(x), m(y)) for x, y in PLAN1], None, 3), DY[3])
FIT4 = moved(through_closed([(m(x), m(y)) for x, y in PLAN4], ZS4, 3), DY[4])
MIXED3 = ZS1[:2] + [None] + ZS1[3:]

ENTITIES = [
    nurbs(1, FIT1, at_tm(PLAN1, DY[1]), ZS1),
    # Its control points with Zs, its fit points without.
    nurbs(2, FIT2, at_tm(PLAN1, DY[2]), None),
    # Its middle fit point without a Z (written before the rule), its control points in plan.
    nurbs(3, FIT3, at_tm(PLAN1, DY[3]), MIXED3),
    nurbs(4, FIT4, at_tm(PLAN4, DY[4]), ZS4, closed=True),
    nurbs(5, moved(by_control(3, COLUMNS, ZS5, None, False), DY[5])),
    nurbs(6, moved(by_control(2, SQUARE, ZS6, [1, 2, 1, 0.5], True), DY[6]), closed=True),
    {"kind": "polyline", **base(7), "pts": listed(at_tm(POLY, DY[7]), ZS7)},
    {"kind": "polyline", **base(8), "pts": listed(at_tm(RING, DY[8]), ZS8), "closed": True},
    # Its middle vertex without a Z (written before the rule).
    {"kind": "polyline", **base(9), "pts": listed(at_tm(POLY, DY[9]), ZS7[:2] + [None] + ZS7[3:])},
    nurbs(10, moved(by_control(1, LINE4, ZS10, None, False), DY[10])),
    # Every control point at one Z.
    nurbs(11, moved(by_control(3, COLUMNS, [Z] * 6, None, False), DY[11])),
]
IDS = [e["id"] for e in ENTITIES]
BY_ID = {e["id"]: e for e in ENTITIES}


def setup():
    return {
        "format": "kentos.document", "version": 1, "name": "Eğriyi düzenle: kot",
        "settings": {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                     "plotScale": 500, "workspace": "cad", "workingElevation": WORK},
        "origin": p(E, N),
        "layers": [node("cizim", "Çizim")],
        "activeLayer": "cizim",
        "entities": copy.deepcopy(ENTITIES),
        "styles": {"items": [], "categories": []},
    }


# ── The written objects ──


def written_nurbs(c, closed=False, fit=None, fit_zs=None, tangents=None):
    """The fields a NURBS object written by the edit holds."""
    return {"kind": "nurbs", "degree": c["p"], "ctrl": listed(c["ctrl"], c["zs"]),
            "knots": [num(v) for v in c["U"]], "weights": [num(v) for v in c["w"]] if c["w"] else None,
            "closed": True if closed else None, "periodic": True if closed else None,
            "fit": listed(fit, fit_zs) if fit is not None else None, "tangents": tangents}


def written_polyline(pts, zs, closed=False):
    return {"kind": "polyline", "pts": listed(pts, zs), "closed": True if closed else None, "bulges": None}


def tm(q, i):
    """Local points at curve `i`'s TM place."""
    return at_tm(q, DY[i])


def local(q, i):
    """TM points (as the document holds them) back to the curve's local frame, in 40 digits."""
    return [(m(x) - E, m(y) - N - DY[i]) for x, y in q]


def done(name, i, inp, fields, warnings=(), undo=False):
    steps = [{"op": "execute", "input": {"uid": U(i), **inp}, "within": WITHIN,
              "result": {"status": "completed", "warnings": list(warnings),
                         "output": {"changed": [U(i)], "created": [], "removed": [], "revision": "$current"}},
              "expect": {"ids": IDS, "fields": {str(i): fields}, "revision": "changed", "canUndo": True}}]
    if undo:
        steps.append({"op": "undo", "returns": LABEL,
                      "expect": {"ids": IDS, "entities": {str(i): BY_ID[i]}, "canUndo": False}})
    return {"name": name, "steps": steps}


def asked(name, i, inp):
    message = (f"1 nesnede Z'li ve Z'siz köşeler birleşiyor; sonuç sessizce seçilmez. Z'siz köşelere projenin "
               f"çalışma kotunu ({WORK}) vermek için mixedDimensions: \"work\", nesneyi Z'siz yazmak için \"drop\" "
               f"verin.")
    return {"name": name, "steps": [{
        "op": "execute", "input": {"uid": U(i), **inp},
        "result": {"status": "needs_input", "error": {"code": "mixed_dimensions", "message": message,
                                                      "path": "mixedDimensions", "uids": [U(i)]}},
        "expect": {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}}]}


def refit(i, pts, zs, closed=False, tangents=None):
    """The curve `i`'s fit points (local) drawn again through, each at its Z, and the fields written."""
    q = [(m(x), m(y)) for x, y in pts]
    if closed:
        c = through_closed(q, zs, 3)
    elif tangents:
        c = through_tangents(q, zs, 3, *tangents)
    else:
        c = through_open(q, zs, 3)
    kept = None if not tangents else [None if t is None else p(*t) for t in tangents]
    return written_nurbs(moved(c, DY[i]), closed, tm(pts, i), zs, kept)


def cases():
    out = []
    # ── Fit points with Zs ──
    moved1 = PLAN1[:2] + [(25, -1)] + PLAN1[3:]
    out.append(done("Geçiş noktası taşınır: eğri noktalardan Z'leriyle geçer, taşınan nokta Z'sini korur; geri alınır",
                    1, {"edit": {"kind": "moveFit", "index": 2, "at": p(E + 25, N + DY[1] - 1)}},
                    refit(1, moved1, ZS1), undo=True))
    # A point of the curve as written, a third of its way along.
    c1 = stored(BY_ID[1])
    x, y, z = at(c1, mpmath.mpf("0.3"))
    _, _, t1 = params([(m(a), m(b)) for a, b in PLAN1])
    k = sum(1 for t in t1 if t < mpmath.mpf("0.3"))
    lx, ly = x - E, y - N - DY[1]
    on = [(lx, ly)]
    out.append(done("Eğrinin üstüne eklenen geçiş noktası eğrinin oradaki Z'sini alır", 1,
                    {"edit": {"kind": "addFit", "index": k, "at": p(x, y)}},
                    refit(1, PLAN1[:k] + on + PLAN1[k:], ZS1[:k] + [z] + ZS1[k:])))
    off = (25, 20)
    off_at = p(E + off[0], N + DY[1] + off[1])
    out.append(asked("Eğrinin dışına eklenen geçiş noktasının Z'si yok: Z'li noktalarla birleşmeden önce sorulur, "
                     "hiçbir şey yazılmaz", 1, {"edit": {"kind": "addFit", "index": 2, "at": off_at}}))
    out.append(done("Eğrinin dışına eklenen nokta mixedDimensions: work ile çalışma kotunu alır", 1,
                    {"edit": {"kind": "addFit", "index": 2, "at": off_at}, "mixedDimensions": "work"},
                    refit(1, PLAN1[:2] + [off] + PLAN1[2:], ZS1[:2] + [m(WORK)] + ZS1[2:])))
    out.append(done("mixedDimensions: drop ile eğri planda yazılır ve korunmayan kot söylenir", 1,
                    {"edit": {"kind": "addFit", "index": 2, "at": off_at}, "mixedDimensions": "drop"},
                    refit(1, PLAN1[:2] + [off] + PLAN1[2:], None), warnings=[LOST]))
    out.append(done("Geçiş noktası silinir: Z'si de gider, eğri kalanlardan Z'leriyle geçer", 1,
                    {"edit": {"kind": "removeFit", "index": 1}},
                    refit(1, PLAN1[:1] + PLAN1[2:], ZS1[:1] + ZS1[2:])))
    out.append(done("Uç teğetleri: eğri planda doğrultularla, Z'de uç kirişlerinin eğimiyle başlar ve biter", 1,
                    {"edit": {"kind": "tangents", "start": p(1, 1), "end": p(1, -0.5)}},
                    refit(1, PLAN1, ZS1, tangents=[(1, 1), (1, -0.5)])))
    out.append(done("Yalnız başlangıç teğeti: bir denetim noktası eklenir, Z'si ilk kirişin eğimiyle", 1,
                    {"edit": {"kind": "tangents", "start": p(0, 1)}},
                    refit(1, PLAN1, ZS1, tangents=[(0, 1), None])))
    out.append(done("Geçiş noktalı eğri kapanır: kapalı eğri noktalardan Z'leriyle geçer", 1,
                    {"edit": {"kind": "close"}}, refit(1, PLAN1, ZS1, closed=True)))
    # ── Fit points without Zs, or some without ──
    out.append(done("Geçiş noktaları Z'siz eğri yeniden kurulunca planda yazılır; denetim noktalarının kotu "
                    "korunmadı denir", 2, {"edit": {"kind": "moveFit", "index": 2, "at": p(E + 25, N + DY[2] - 1)}},
                    refit(2, moved1, None), warnings=[LOST]))
    move3 = {"kind": "moveFit", "index": 1, "at": p(E + 12, N + DY[3] + 9)}
    moved3 = PLAN1[:1] + [(12, 9)] + PLAN1[2:]
    out.append(asked("Bir geçiş noktası Z'siz eğri yeniden kurulacaksa sorulur: Z'li ve Z'siz noktalardan Z "
                     "çözülmez", 3, {"edit": move3}))
    out.append(done("mixedDimensions: work ile Z'siz geçiş noktası çalışma kotunu alır, eğri hepsinden Z'leriyle "
                    "geçer", 3, {"edit": move3, "mixedDimensions": "work"},
                    refit(3, moved3, MIXED3[:2] + [m(WORK)] + MIXED3[3:])))
    out.append(done("mixedDimensions: drop ile eğri planda yazılır", 3, {"edit": move3, "mixedDimensions": "drop"},
                    refit(3, moved3, None), warnings=[LOST]))
    # ── A closed fit curve ──
    # Halfway along the closed curve as written: after the fit points whose parameters (in plan, round the ring)
    # are below it.
    c4 = stored(BY_ID[4])
    lo = m(c4["U"][c4["p"]])
    x, y, z = at(c4, lo + mpmath.mpf("0.5"))
    lx, ly = x - E, y - N - DY[4]
    ring = [(m(a), m(b)) for a, b in PLAN4]
    d4 = [chord(ring[j], ring[(j + 1) % len(ring)]) for j in range(len(ring))]
    k4 = sum(1 for j in range(len(ring)) if sum(d4[:j]) / sum(d4) < mpmath.mpf("0.5"))
    out.append(done("Kapalı eğrinin üstüne eklenen geçiş noktası: eğri kapalı kalır, nokta eğrinin Z'sinde", 4,
                    {"edit": {"kind": "addFit", "index": k4, "at": p(x, y)}},
                    refit(4, PLAN4[:k4] + [(lx, ly)] + PLAN4[k4:], ZS4[:k4] + [z] + ZS4[k4:], closed=True)))
    out.append(done("Kapalı geçiş noktalı eğri açılır: açık eğri aynı noktalardan Z'leriyle geçer", 4,
                    {"edit": {"kind": "open"}}, refit(4, PLAN4, ZS4)))
    # ── Control points ──
    c5 = by_control(3, COLUMNS, ZS5, None, False)
    out.append(done("Denetim noktası silinir: kalanlar Z'leriyle, düğümler uçlara sıkıştırılmış", 5,
                    {"edit": {"kind": "removeControl", "index": 2}},
                    written_nurbs(moved(by_control(3, COLUMNS[:2] + COLUMNS[3:], ZS5[:2] + ZS5[3:], None, False),
                                        DY[5]))))
    out.append(done("Denetim noktalı eğri kapanır: ilk derece kadar nokta Z'leriyle sona sarılır", 5,
                    {"edit": {"kind": "close"}},
                    written_nurbs(moved(by_control(3, COLUMNS, ZS5, None, True), DY[5]), closed=True)))
    out.append(done("Düğüm eklenir: eğri uzayda aynı, yeni denetim noktasının Z'si yeri gibi", 5,
                    {"edit": {"kind": "insertKnot", "at": 1.5}}, written_nurbs(moved(insert(c5, 1.5), DY[5]))))
    out.append(done("Denetim noktası taşınır: her nokta Z'sini korur", 5,
                    {"edit": {"kind": "moveControl", "index": 3, "at": p(E + 24, N + DY[5] + 50)}},
                    written_nurbs(moved(curve(3, COLUMNS[:3] + [(24, 50)] + COLUMNS[4:], ZS5,
                                              clamped(3, 6)), DY[5]))))
    out.append(done("Kapalı ağırlıklı eğri açılır: çizilen denetim noktaları Z'leri ve ağırlıklarıyla uçlara "
                    "sıkıştırılır", 6, {"edit": {"kind": "open"}},
                    written_nurbs(moved(by_control(2, SQUARE, ZS6, [1, 2, 1, 0.5], False), DY[6]))))
    out.append(done("Kapalı ağırlıklı eğriden denetim noktası silinir: kalan üç nokta Z'leriyle sarılır", 6,
                    {"edit": {"kind": "removeControl", "index": 1}},
                    written_nurbs(moved(by_control(2, SQUARE[:1] + SQUARE[2:], ZS6[:1] + ZS6[2:], [1, 1, 0.5], True),
                                        DY[6]), closed=True)))
    # ── A polyline made a curve ──
    out.append(done("Eğriye çevir (denetim): köşeler Z'leriyle denetim noktaları olur", 7,
                    {"edit": {"kind": "toSpline"}},
                    written_nurbs(moved(by_control(3, POLY, ZS7, None, False), DY[7]))))
    out.append(done("Eğriye çevir (geçiş): eğri köşelerden Z'leriyle geçer", 7,
                    {"edit": {"kind": "toSpline", "through": True}}, refit(7, POLY, ZS7)))
    out.append(done("Kapalı çoklu çizgi köşelerinden Z'leriyle geçen kapalı eğri olur", 8,
                    {"edit": {"kind": "toSpline", "through": True}}, refit(8, RING, ZS8, closed=True)))
    out.append(done("Kapalı çoklu çizgi denetim noktalarıyla: ilk derece kadar köşe Z'leriyle sona sarılır", 8,
                    {"edit": {"kind": "toSpline"}},
                    written_nurbs(moved(by_control(3, RING, ZS8, None, True), DY[8]), closed=True)))
    zs9 = ZS7[:2] + [None] + ZS7[3:]
    out.append(asked("Bir köşesi Z'siz çoklu çizgiden geçen eğri için sorulur", 9,
                     {"edit": {"kind": "toSpline", "through": True}}))
    out.append(done("mixedDimensions: work ile Z'siz köşe çalışma kotunu alır, eğri köşelerden Z'leriyle geçer", 9,
                    {"edit": {"kind": "toSpline", "through": True}, "mixedDimensions": "work"},
                    refit(9, POLY, zs9[:2] + [m(WORK)] + zs9[3:])))
    out.append(done("Bir köşesi Z'siz çoklu çizgi denetim noktalarıyla eğri olur: Z'ler olduğu gibi taşınır, "
                    "sorulmaz", 9, {"edit": {"kind": "toSpline"}},
                    written_nurbs(moved(by_control(3, POLY, zs9, None, False), DY[9]))))
    # ── A curve made a polyline ──
    out.append(done("Birinci derece eğri çoklu çizgiye çevrilir: denetim noktaları Z'leriyle", 10,
                    {"edit": {"kind": "toPolyline", "tolerance": 0.01}},
                    written_polyline(tm(LINE4, 10), ZS10)))
    c11 = stored(BY_ID[11])
    pts, _ = tessellate((3, [(float(q[0]), float(q[1])) for q in c11["ctrl"]], [float(v) for v in c11["U"]], None),
                        0.01)
    out.append(done("Tek kotlu eğri çoklu çizgiye çevrilir: her nokta o kotta", 11,
                    {"edit": {"kind": "toPolyline", "tolerance": 0.01}},
                    written_polyline(pts, [Z] * len(pts))))
    out.append(done("Tek kotlu eğriye düğüm eklenir: bütün denetim noktaları o kotta", 11,
                    {"edit": {"kind": "insertKnot", "at": 2.5}},
                    written_nurbs(moved(insert(by_control(3, COLUMNS, [Z] * 6, None, False), 2.5), DY[11]))))
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.curves.edit", "commandVersion": 1,
            "title": "Eğriyi düzenle: noktalar Z'lerini korur",
            "note": "ADR 9407 karar 25. Bağımsız başvuru: scripts/fixtures/curves_edit_z_cases.py (mpmath ile; "
                    "eğri noktalardan Z'leriyle geçer, düğüm eklemesi homojen koordinatlarda).",
            "setup": setup(), "cases": cases()}


def main():
    check = "--check" in sys.argv[1:]
    data = build()
    text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
    if check:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT} eski: betiği --check'siz çalıştırın", file=sys.stderr)
            return 1
        print(f"{OUT} tutarlı: {len(data['cases'])} durum")
        return 0
    OUT.write_text(text)
    print(f"yazıldı: {OUT} ({len(data['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
