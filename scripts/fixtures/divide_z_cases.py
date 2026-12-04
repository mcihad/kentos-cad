"""Böl's points and blocks at the object's Z there: shared cases of cad.entities.divide (docs/adr/9407 decisions 19
and 21).

    uv run --no-project --with mpmath python3 scripts/fixtures/divide_z_cases.py           # writes the file
    uv run --no-project --with mpmath python3 scripts/fixtures/divide_z_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.entities.divide.z.json. The rule, computed here without KentOS code, with exact
fractions, and along a spline and a NURBS curve with mpmath at 40 digits:

- A point or a block's insert takes the object's Z at its place. Along a line and a path the Z runs linearly over
  each edge, by the length along it (an arc edge's too), from the edge's start vertex's Z to its end vertex's (a
  closed path's closing edge from its last vertex to its first). An arc, a circle and an ellipse lie in their plane:
  every place takes its Z.
- An object without Zs gives none. A place at a vertex takes the vertex's own Z; a place inside an edge one of whose
  ends has no Z gets none. Böl then says how many places it put without one (`missing_z`, a warning).
- A spline and a NURBS curve with Zs are curves in space whose plan does not move with them (decision 21). A spline's
  span is the Barry–Goldman pyramid of its four points (an open curve's ends mirrored) on the centripetal knots of
  their places in plan, its Z the same pyramid of their Zs; a NURBS curve's point is its control points weighted by
  their basis functions (Cox–de Boor) and weights, its Z their Zs weighted alike. The places are at equal lengths in
  plan along the curve itself; the core takes them on its chords, each within 0.1 mm of the curve in space, so these
  cases compare within 0.2 mm (the core's came within 0.09 mm in plan and 0.02 mm in Z, 4 December 2026). A place
  inside a span built from a point without a Z (a NURBS curve: where a control point without one weighs) has none,
  and Böl says so (`missing_z`).

The objects are in TM coordinates (EPSG:5254, Y east 486 500 m, X north 4 412 300 m) at about 1043 m: the numbers
are chosen so the places and Zs on lines and paths are exact in binary. An arc's, a circle's and an ellipse's places
come through a cosine and compare within 10⁻⁸ m; a curve's within 0.2 mm (above).
"""
import copy
import json
import math
import sys
from fractions import Fraction as F
from pathlib import Path

import mpmath

sys.dont_write_bytecode = True
mpmath.mp.dps = 40

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.entities.divide.z.json"
STYLE = {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}
U = lambda i: f"$uidOf:{i}"  # noqa: E731
POST = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3101"
E, N = 486_500, 4_412_300
Z = F(104325, 100)


def num(v):
    v = float(v)
    return int(v) if v.is_integer() else v


def p(x, y, z=None):
    out = {"x": num(x), "y": num(y)}
    if z is not None:
        out["z"] = num(z)
    return out


def node(i, name):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": dict(STYLE), "children": []}


def base(i):
    return {"id": i, "layerId": "cizim", "attrs": {}}


ENTITIES = [
    # A line climbing 4 m over its 10 m.
    {"kind": "line", **base(1), "a": p(E, N, Z), "b": p(E + 10, N, Z + 4)},
    # A path of three vertices, 6 m then 4 m: 1043.25, 1046.25, 1044.25.
    {"kind": "polyline", **base(2), "pts": [p(E, N + 10, Z), p(E + 6, N + 10, Z + 3), p(E + 6, N + 14, Z + 1)]},
    # A square area, 4 m a side, its corners' Zs 1043.25, 1044.25, 1045.25, 1044.25.
    {"kind": "polygon", **base(3), "pts": [p(E + 20, N, Z), p(E + 24, N, Z + 1), p(E + 24, N + 4, Z + 2),
                                           p(E + 20, N + 4, Z + 1)]},
    {"kind": "arc", **base(4), "c": p(E + 30, N), "r": 4, "a0": 0, "a1": math.pi / 2, "z": num(Z)},
    {"kind": "circle", **base(5), "c": p(E + 30, N + 20), "r": 2, "z": num(Z + 2)},
    {"kind": "ellipse", **base(6), "c": p(E + 50, N), "major": p(4, 0), "ratio": 0.5, "t0": 0, "t1": 2 * math.pi,
     "z": num(Z - 1)},
    # A line whose end has no Z: an edge without both ends' Zs gives none.
    {"kind": "line", **base(7), "a": p(E, N + 30, Z), "b": {"x": E + 8, "y": N + 30, "z": None}},
    # A line in plan.
    {"kind": "line", **base(8), "a": p(E, N + 40), "b": p(E + 8, N + 40)},
    # A path whose one edge is a half circle (bulge 1) about (E + 62, N), 2 m from it, climbing 4 m along it.
    {"kind": "polyline", **base(9), "pts": [p(E + 60, N, Z), p(E + 64, N, Z + 4)], "bulges": [1, 0]},
    # A closed path, 4 m a side: its closing edge from its last vertex to its first.
    {"kind": "polyline", **base(10), "pts": [p(E + 60, N + 20, Z), p(E + 64, N + 20, Z + 2), p(E + 64, N + 24, Z + 4),
                                             p(E + 60, N + 24, Z + 2)], "closed": True},
    # A spline and a NURBS curve with Zs, a spline without.
    {"kind": "spline", **base(11), "pts": [p(E + 70, N, Z), p(E + 72, N + 2, Z + 1), p(E + 74, N, Z + 2)],
     "closed": False},
    {"kind": "nurbs", **base(12), "degree": 2,
     "ctrl": [p(E + 80, N, Z), p(E + 84, N + 4, Z + 1), p(E + 88, N, Z + 2), p(E + 92, N + 4, Z + 3)],
     "knots": [0, 0, 0, 0.5, 1, 1, 1]},
    {"kind": "spline", **base(13), "pts": [p(E + 70, N + 10), p(E + 72, N + 12), p(E + 74, N + 10)], "closed": False},
    # An arc in plan.
    {"kind": "arc", **base(14), "c": p(E + 30, N + 40), "r": 4, "a0": 0, "a1": math.pi / 2},
    # A path whose third vertex has no Z: 4 m edges at 1043.25, 1045.25, none, 1045.25.
    {"kind": "polyline", **base(15), "pts": [p(E, N + 50, Z), p(E + 4, N + 50, Z + 2),
                                             {"x": E + 8, "y": N + 50, "z": None}, p(E + 12, N + 50, Z + 2)]},
    # A spline winding over uneven steps, its Z rising and falling.
    {"kind": "spline", **base(16), "pts": [p(E + 100, N, Z), p(E + 110, N + 2, Z + F(13, 4)),
                                           p(E + 112, N + 15, Z + F(3, 4)), p(E + 140, N + 16, Z + F(15, 2)),
                                           p(E + 141, N, Z + F(23, 4))], "closed": False},
    # The same, a sixth point after it without a Z: the last two spans are built from it.
    {"kind": "spline", **base(17), "pts": [p(E + 100, N + 40, Z), p(E + 110, N + 42, Z + F(13, 4)),
                                           p(E + 112, N + 55, Z + F(3, 4)), p(E + 140, N + 56, Z + F(15, 2)),
                                           p(E + 141, N + 40, Z + F(23, 4)),
                                           {"x": E + 155, "y": N + 34, "z": None}], "closed": False},
    # A closed spline: its closing span from its last point to its first.
    {"kind": "spline", **base(18), "pts": [p(E + 100, N + 80, Z), p(E + 112, N + 82, Z + 2),
                                           p(E + 110, N + 95, Z + F(9, 2)), p(E + 98, N + 90, Z + 1)],
     "closed": True},
]
IDS = [e["id"] for e in ENTITIES]
NEXT = 19
BLOCKS = [
    {"id": POST, "name": "Direk", "base": p(0, 0),
     "entities": [{"kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": p(0, 0), "r": 0.3}]},
]
BY_ID = {e["id"]: e for e in ENTITIES}


def setup():
    return {
        "format": "kentos.document", "version": 1, "name": "Böl: kot",
        "settings": {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                     "plotScale": 500, "workspace": "cad"},
        "origin": p(E, N),
        "layers": [node("cizim", "Çizim"), node("nokta", "Nokta")],
        "activeLayer": "cizim",
        "entities": copy.deepcopy(ENTITIES),
        "styles": {"items": [], "categories": []},
        "blocks": copy.deepcopy(BLOCKS),
    }


# ── The objects as paths: places by exact length along them ──────────────────────────────────────────────────────

def fz(q):
    z = q.get("z")
    return None if z is None else F(z)


def straight(points, closed):
    """(length, closed, place(s) -> ((x, y), direction, z)) of a straight path whose lengths are whole metres. A place
    at an edge's end takes that vertex's own Z, inside it the line between both ends' Zs, none when one has none."""
    pts = [(F(q["x"]), F(q["y"]), fz(q)) for q in points]
    if closed:
        pts = pts + [pts[0]]
    edges = list(zip(pts, pts[1:]))
    lens = []
    for a, b in edges:
        d = math.hypot(b[0] - a[0], b[1] - a[1])
        assert float(d).is_integer(), "whole metres keep the places exact"
        lens.append(F(int(d)))

    def place(s):
        for (a, b), length in zip(edges, lens):
            if s <= length:
                t = s / length
                if t == 0:
                    z = a[2]
                elif t == 1:
                    z = b[2]
                else:
                    z = None if a[2] is None or b[2] is None else a[2] + (b[2] - a[2]) * t
                at = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                return at, math.atan2(b[1] - a[1], b[0] - a[0]), z
            s -= length
        raise AssertionError("past the end")
    return sum(lens), closed, place


# ── The curves: places by their length in plan along the curve itself (mpmath) ─────────────────────────────────────

def mp(v):
    return None if v is None else mpmath.mpf(v)


def poly(f, degree):
    """The coefficients (lowest first) of the polynomial of `degree` that f is on [0, 1], from its values at points
    inside it."""
    ws = [mpmath.mpf(j + 1) / (degree + 2) for j in range(degree + 1)]
    m = mpmath.matrix([[w ** k for k in range(degree + 1)] for w in ws])
    c = mpmath.lu_solve(m, mpmath.matrix([f(w) for w in ws]))
    return [c[k] for k in range(degree + 1)]


def value(c, w):
    return sum(ck * w ** k for k, ck in enumerate(c))


def slope(c, w):
    return sum(k * ck * w ** (k - 1) for k, ck in enumerate(c) if k)


def pyramid(v, t, u):
    """The Barry–Goldman pyramid of four values on knots t at u."""
    def lerp(a, b, ta, tb):
        return (a * (tb - u) + b * (u - ta)) / (tb - ta)
    a1, a2, a3 = lerp(v[0], v[1], t[0], t[1]), lerp(v[1], v[2], t[1], t[2]), lerp(v[2], v[3], t[2], t[3])
    return lerp(lerp(a1, a2, t[0], t[2]), lerp(a2, a3, t[1], t[3]), t[1], t[2])


def spline_pieces(e):
    """A spline's spans, each {x, y, z: cubic in w ∈ [0, 1], z0, z1}: the Barry–Goldman pyramids of its four points'
    places and Zs (an open curve's ends mirrored) on the centripetal knots of their places in plan, w running over the
    span's knot interval. A span built from a point without a Z has no z; its ends keep their points' own (z0, z1)."""
    pts = [(mp(q["x"]), mp(q["y"]), mp(q.get("z"))) for q in e["pts"]]
    closed, n = e.get("closed", False), len(pts)

    def mirror(a, b):
        return 2 * b[0] - a[0], 2 * b[1] - a[1], None if a[2] is None or b[2] is None else 2 * b[2] - a[2]

    def one(j):
        if closed:
            return pts[j % n]
        if j < 0:
            return mirror(pts[1], pts[0])
        if j >= n:
            return mirror(pts[n - 2], pts[n - 1])
        return pts[j]

    out = []
    for i in range(n if closed else n - 1):
        q = [one(i - 1), one(i), one(i + 1), one(i + 2)]
        t = [mpmath.mpf(0)]
        for a, b in zip(q, q[1:]):
            t.append(t[-1] + mpmath.sqrt(mpmath.hypot(b[0] - a[0], b[1] - a[1])))
        at = lambda w, t=t: t[1] + (t[2] - t[1]) * w  # noqa: E731
        piece = {c: poly(lambda w, c=c, q=q, t=t: pyramid([r[c] for r in q], t, at(w)), 3) for c in (0, 1)}
        zs = [r[2] for r in q]
        piece[2] = None if None in zs else poly(lambda w, q=q, t=t: pyramid([r[2] for r in q], t, at(w)), 3)
        out.append({"x": piece[0], "y": piece[1], "z": piece[2], "z0": q[1][2], "z1": q[2][2]})
    return out


def basis(k, i, p, u):
    """The B-spline basis function N(i, p) at u inside the domain (Cox–de Boor, 0/0 as 0)."""
    if p == 0:
        return mpmath.mpf(1) if k[i] <= u < k[i + 1] else mpmath.mpf(0)
    left = (u - k[i]) / (k[i + p] - k[i]) * basis(k, i, p - 1, u) if k[i + p] > k[i] else 0
    right = (k[i + p + 1] - u) / (k[i + p + 1] - k[i + 1]) * basis(k, i + 1, p - 1, u) if k[i + p + 1] > k[i + 1] else 0
    return left + right


def nurbs_pieces(e):
    """A NURBS curve without weights between its distinct knots, each {x, y, z: polynomial of its degree in w}: its
    control points' places and Zs weighted by their basis functions. A piece one of whose weighing points has no Z has
    no z."""
    p, k = e["degree"], [mp(v) for v in e["knots"]]
    assert "weights" not in e, "the cases' NURBS curve has none"
    ctrl = [(mp(q["x"]), mp(q["y"]), mp(q.get("z"))) for q in e["ctrl"]]
    breaks = sorted(set(k[p:len(ctrl) + 1]))
    out = []
    for a, b in zip(breaks, breaks[1:]):
        u = lambda w, a=a, b=b: a + (b - a) * w  # noqa: E731
        span = [i for i in range(len(ctrl)) if k[i] < b and k[i + p + 1] > a]
        coord = lambda c, w: sum(basis(k, i, p, u(w)) * ctrl[i][c] for i in span)  # noqa: E731
        piece = {"x": poly(lambda w: coord(0, w), p), "y": poly(lambda w: coord(1, w), p), "z": None}
        if all(ctrl[i][2] is not None for i in span):
            piece["z"] = poly(lambda w: coord(2, w), p)
        piece["z0"] = piece["z1"] = None
        out.append(piece)
    return out


def along(pieces, closed):
    """(length, closed, place(s) -> ((x, y), direction, z)) of a curve made of `pieces`, measured in plan along the
    curve itself: a piece's z inside it, its own at its ends where it has none inside."""
    speed = lambda c, w: mpmath.hypot(slope(c["x"], w), slope(c["y"], w))  # noqa: E731
    lens = [mpmath.quad(lambda w, c=c: speed(c, w), [0, 1]) for c in pieces]

    def place(s):
        for c, length in zip(pieces, lens):
            if s <= length:
                if s == 0:
                    w = mpmath.mpf(0)
                elif s == length:
                    w = mpmath.mpf(1)
                else:
                    w = mpmath.findroot(lambda w: mpmath.quad(lambda v: speed(c, v), [0, w]) - s, s / length)
                at = (value(c["x"], w), value(c["y"], w))
                d = math.atan2(float(slope(c["y"], w)), float(slope(c["x"], w)))
                if c["z"] is not None:
                    return at, d, value(c["z"], w)
                return at, d, c["z0"] if w == 0 else c["z1"] if w == 1 else None
            s -= length
        raise AssertionError("past the end")
    return sum(lens), closed, place


def path(e):
    k = e["kind"]
    if k == "line":
        return straight([e["a"], e["b"]], False)
    if k in ("polyline", "polygon"):
        return straight(e["pts"], k == "polygon" or e.get("closed", False))
    if k == "spline":
        return along(spline_pieces(e), e.get("closed", False))
    if k == "nurbs":
        return along(nurbs_pieces(e), False)
    raise AssertionError(k)


def places(e, parts=None, step=None, start=None, from_end=False, ends="none"):
    """The places of `parts` equal parts, or every `step` metres from `start` (`step` itself when none) below the
    length, with the ends as asked (the rule of divide_place_cases.py). A curve's lengths are mpmath's numbers."""
    length, closed, place = path(e)
    num = mpmath.mpf if isinstance(length, mpmath.mpf) else F
    if parts is not None:
        ss = [length * k / parts for k in range(0 if closed else 1, parts)]
    else:
        ss, s = [], num(step) if start is None else num(start)
        while s < length:
            ss.append(s)
            s += num(step)
    if not closed:
        head = ends in (("start", "both") if not from_end else ("end", "both"))
        tail = ends in (("end", "both") if not from_end else ("start", "both"))
        if head:
            ss = [num(0)] + ss
        if tail:
            ss = ss + [length]
    return [place(length - s if from_end else s) for s in ss]


# ── Cases ──────────────────────────────────────────────────────────────────────────────────────────────────────────

def point(at, z):
    """A point: its Z is its place's (`{x, y, z}`, docs/adr/9407 decision 16)."""
    return {"kind": "point", "id": 0, "layerId": "nokta", "attrs": {}, "p": p(*at, z)}


def insert(at, rotation, z):
    out = {"kind": "insert", "id": 0, "layerId": "nokta", "attrs": {}, "block": POST, "p": p(*at), "scale": 1,
           "rotation": num(rotation)}
    if z is not None:
        out["z"] = num(z)
    return out


def made(uid, block=False, **kw):
    return [insert(at, direction, z) if block else point(at, z) for at, direction, z in places(BY_ID[uid], **kw)]


def inp(uid, division, **more):
    return {"uid": U(uid), "division": division, "layerId": "nokta", **more}


PARTS = lambda n: {"kind": "parts", "count": n}  # noqa: E731
STEP = lambda d: {"kind": "step", "length": num(d)}  # noqa: E731


def holds_z(e):
    """Whether the object has a Z anywhere: a plane's, a line end's, a vertex's or a control point's."""
    places = [e] + [e[k] for k in ("a", "b") if k in e] + e.get("pts", []) + e.get("ctrl", [])
    return any(q.get("z") is not None for q in places)


def without(entities):
    """Böl's word when a place got no Z on an object that has some (`missing_z`)."""
    n = sum(1 for e in entities if "z" not in (e["p"] if e["kind"] == "point" else e))
    return [{"code": "missing_z", "message": f"Nesnenin {n} yerinde kotu yok: oraya konanlar kotsuz. Kot ver ile eksik "
             "kotları tamamlayıp yeniden bölün.", "path": "uid"}] if n else []


def case(name, uid, division, entities, undo=False, exact=False, within=1e-9, **more):
    """`within`: how far the plan's places may be from these (metres). An exact case's are binary fractions; an arc's,
    a circle's and an ellipse's go through a cosine and a few steps at 4.4·10⁶ m, where a double's step is 10⁻⁹ m."""
    i = inp(uid, division, **more)
    warnings = without(entities) if holds_z(BY_ID[uid]) else []
    plan = {"op": "plan", "input": i, "within": within,
            "result": {"status": "completed", "warnings": warnings,
                       "output": {"entities": entities, "revision": "$current"}},
            "expect": {"revision": "same"}}
    ids = list(range(NEXT, NEXT + len(entities)))
    written = {"op": "execute", "input": i,
               "result": {"status": "completed", "warnings": warnings,
                          "output": {"created": [U(n) for n in ids], "ids": ids, "revision": "$current"}},
               "expect": {"ids": IDS + ids, "revision": "changed", "canUndo": True}}
    if exact:
        written["expect"]["entities"] = {str(n): {**e, "id": n} for n, e in zip(ids, entities)}
    steps = [plan, written]
    if undo:
        steps.append({"op": "undo", "returns": "Böl", "expect": {"ids": IDS}})
    return {"name": name, "steps": steps}


# A curve's places are on the core's chords, each within 0.1 mm of the curve in space, at equal lengths along them.
CURVE = 2e-4


def half_circle(uid, parts):
    """The places of a path whose one edge is a half circle (bulge 1, counter-clockwise from its first vertex): at
    fraction k/n of its length the angle about its centre turns by π·k/n, and the Z is k/n of the way up."""
    e = BY_ID[uid]
    a, b = e["pts"]
    cx, cy, r = (a["x"] + b["x"]) / 2, (a["y"] + b["y"]) / 2, (b["x"] - a["x"]) / 2
    za, zb = F(a["z"]), F(b["z"])
    out = []
    for k in range(1, parts):
        ang = math.pi + math.pi * k / parts
        out.append(point((cx + r * math.cos(ang), cy + r * math.sin(ang)), za + (zb - za) * F(k, parts)))
    return out


def round_places(uid, parts, block=False):
    """An arc's, a circle's or an ellipse's places, each at its plane's Z (none for one in plan): the XY of
    divide_place_cases.py's rule."""
    e = BY_ID[uid]
    z = None if e.get("z") is None else F(e["z"])
    out = []
    if e["kind"] == "arc":
        c, r = e["c"], e["r"]
        for k in range(1, parts):
            ang = e["a0"] + (e["a1"] - e["a0"]) * k / parts
            at = (c["x"] + r * math.cos(ang), c["y"] + r * math.sin(ang))
            direction = math.atan2(math.cos(ang), -math.sin(ang))
            out.append(insert(at, direction, z) if block else point(at, z))
    elif e["kind"] == "circle":
        c, r = e["c"], e["r"]
        for k in range(parts):
            ang = 2 * math.pi * k / parts
            at = (c["x"] + r * math.cos(ang), c["y"] + r * math.sin(ang))
            direction = math.atan2(math.cos(ang), -math.sin(ang))
            out.append(insert(at, direction, z) if block else point(at, z))
    else:
        # A full ellipse at four parts: its quarter points by symmetry (equal lengths between them).
        c, a = e["c"], e["major"]["x"]
        b = a * e["ratio"]
        for k, (dx, dy) in enumerate([(a, 0), (0, b), (-a, 0), (0, -b)][:parts]):
            out.append(point((c["x"] + dx, c["y"] + dy), z))
    return out


def cases():
    line = made(1, parts=4)
    return [
        case("Çizgi dört parçaya: noktalar çizginin o yerdeki kotunda (1044,25, 1045,25, 1046,25); adım “Böl”", 1,
             PARTS(4), line, undo=True, exact=True),
        case("Çizgi, blokla: Direkler de o yerin kotunda", 1, PARTS(4), made(1, parts=4, block=True),
             block={"name": "Direk"}, exact=True),
        case("Çizgi sondan ölçülerek: kotlar sondan başa", 1, PARTS(4), made(1, parts=4, from_end=True), fromEnd=True,
             exact=True),
        case("Çizgi ve uçlar ikisi: uçlardaki noktalar uçların kendi kotunda", 1, PARTS(4),
             made(1, parts=4, ends="both"), ends="both", exact=True),
        case("Çizgi 2,5 m aralıkla (Ölç): noktalar 2,5, 5 ve 7,5 m'de, kotları 1044,25, 1045,25, 1046,25", 1,
             STEP(2.5), made(1, step=2.5), exact=True),
        case("Çoklu çizgi beş parçaya: kot her kenarda kendi uçlarının kotları arasında doğrusal, köşedeki nokta "
             "köşenin kotunda", 2, PARTS(5), made(2, parts=5), exact=True),
        case("Çoklu çizgi iki parçaya, uçlar ikisi: uçlar ilk ve son köşenin kotunda, ortadaki nokta ilk kenarda", 2,
             PARTS(2), made(2, parts=2, ends="both"), ends="both"),
        case("Çoklu çizgi 4 m aralıkla, başlangıç 1: köşeyi geçen nokta ikinci kenarın kotunda", 2, STEP(4),
             made(2, step=4, start=1), start=1, exact=True),
        case("Alan sekiz parçaya: kapanan kenar son köşeden ilk köşeye", 3, PARTS(8), made(3, parts=8), exact=True),
        case("Çoklu çizgi, blokla ve sondan ölçülerek: Direkler kenarların kotunda ve yönünde", 2, PARTS(4),
             made(2, parts=4, block=True, from_end=True), block={"name": "Direk"}, fromEnd=True),
        case("Kapalı çoklu çizgi dört parçaya: noktalar köşelerde, köşelerin kotunda", 10, PARTS(4), made(10, parts=4),
             exact=True),
        case("Kapalı çoklu çizgi sekiz parçaya: kapanan kenarın ortası son ve ilk köşenin kotlarının ortasında", 10,
             PARTS(8), made(10, parts=8), exact=True),
        case("Yaylı kenar dört parçaya: kot yay boyunca doğrusal (1044,25, 1045,25, 1046,25)", 9, PARTS(4),
             half_circle(9, 4), within=1e-8),
        case("Yay üç parçaya: noktalar yayın düzleminde", 4, PARTS(3), round_places(4, 3), within=1e-8),
        case("Daire dört parçaya, blokla: Direkler dairenin düzleminde", 5, PARTS(4), round_places(5, 4, block=True),
             block={"name": "Direk"}, within=1e-8),
        case("Elips dört parçaya: noktalar elipsin düzleminde", 6, PARTS(4), round_places(6, 4), within=1e-8),
        case("Düzlemdeki yay: noktalar düzlemde, uyarı yok", 14, PARTS(3), round_places(14, 3), within=1e-8),
        case("Ucu kotsuz çizgi: kotu bilinmeyen yerdeki nokta kotsuz, Böl bunu söyler", 7, PARTS(4), made(7, parts=4),
             exact=True),
        case("Bir köşesi kotsuz çoklu çizgi: o köşenin kenarlarındaki noktalar kotsuz, köşesi kotlu olan yerler kotlu",
             15, PARTS(6), made(15, parts=6), exact=True),
        case("Düzlemdeki çizgi: noktalar düzlemde, uyarı yok", 8, PARTS(4), made(8, parts=4), exact=True),
        case("Kotlu spline dört parçaya: noktalar eğrinin o yerdeki kotunda", 11, PARTS(4), made(11, parts=4),
             within=CURVE),
        case("Kotlu NURBS dört parçaya: noktalar eğrinin o yerdeki kotunda", 12, PARTS(4), made(12, parts=4),
             within=CURVE),
        case("Kotlu NURBS 3 m aralıkla (Ölç): noktalar eğri boyunca planda 3, 6, 9… m'de, eğrinin kotunda", 12,
             STEP(3), made(12, step=3), within=CURVE),
        case("Kotsuz spline: noktalar düzlemde, uyarı yok", 13, PARTS(4), made(13, parts=4), within=CURVE),
        case("İnişli çıkışlı spline yedi parçaya, uçlar ikisi: kot eğri boyunca, uçlar noktaların kendi kotunda", 16,
             PARTS(7), made(16, parts=7, ends="both"), ends="both", within=CURVE),
        case("Son noktası kotsuz spline dokuz parçaya: son iki aralığındaki yerler kotsuz, Böl bunu söyler", 17,
             PARTS(9), made(17, parts=9), within=CURVE),
        case("Kapalı kotlu spline beş parçaya: kapanan aralık son noktadan ilk noktaya", 18, PARTS(5),
             made(18, parts=5), within=CURVE),
    ]


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.entities.divide", "commandVersion": 1,
            "title": "Böl: noktalar ve bloklar nesnenin o yerdeki kotunda",
            "note": "ADR 9407 karar 19 ve 21. Bağımsız başvuru: scripts/fixtures/divide_z_cases.py (kesirlerle; "
                    "eğrilerde mpmath ile).",
            "setup": setup(), "cases": cases()}


def main():
    check = "--check" in sys.argv[1:]
    out = OUT
    for a in sys.argv[1:]:
        if a.startswith("--out="):
            out = Path(a.split("=", 1)[1])
    data = build()
    text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
    if check:
        if not out.exists() or out.read_text() != text:
            print(f"{out} eski: betiği --check'siz çalıştırın", file=sys.stderr)
            return 1
        print(f"{out} tutarlı: {len(data['cases'])} durum")
        return 0
    out.write_text(text)
    print(f"yazıldı: {out} ({len(data['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
