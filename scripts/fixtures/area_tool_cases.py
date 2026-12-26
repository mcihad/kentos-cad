#!/usr/bin/env python3
"""The area tools' shared cases (geometry-core's `ops::area_tools`), written without KentOS code.

fixtures/area-tools/v1/cases.json: the buffer's area (in closed form: a point's π d², a segment's 2 d L + π d², a convex
area's A + P d + π d², a turn's sector and its inner kite, an arc's band) with places inside and outside it at distances
worked out here, what is left of an object inside cutting areas (areas of straight edges as exact fractions, lengths,
points), and an object's problems and where they first show.

Zs (docs/adr/9407 §3): a kept vertex keeps its own; one on an edge takes its share of the edge's plan length between
the edge's two (fractions).

Closed forms in mpmath at 50 digits; distances of sample places from a shape in mpmath (a point's, a segment's, an
arc's, a ring's boundary; inside by crossing number). A sample place stands at least 1 mm inside or outside.

    python3 scripts/fixtures/area_tool_cases.py          # write
    python3 scripts/fixtures/area_tool_cases.py --check  # compare
"""

import json
import math
import sys
from fractions import Fraction as F
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50

ROOT = Path(__file__).resolve().parents[2]
CORE_OUT = ROOT / "fixtures" / "area-tools" / "v1" / "cases.json"
SOURCE = "scripts/fixtures/area_tool_cases.py"

E, N = 487000, 4420000
PI = mp.pi


def P(x, y):
    return (F(E) + F(x), F(N) + F(y))


def num(v):
    """A number as JSON: an integer when it is one, else the nearest double."""
    if isinstance(v, F):
        return int(v) if v.denominator == 1 else float(v)
    if isinstance(v, int):
        return v
    x = float(v)
    return int(x) if x == int(x) and abs(x) < 2**53 else x


def jp(p):
    return {"x": num(p[0]), "y": num(p[1])}


# ── Shapes as the contract writes them ────────────────────────────────

def polygon(pts, holes=(), bulges=None, parts=()):
    out = {"kind": "polygon", "pts": [jp(p) for p in pts]}
    if bulges:
        out["bulges"] = bulges
    if holes:
        out["holes"] = [{"pts": [jp(p) for p in h]} for h in holes]
    if parts:
        out["parts"] = [{"pts": [jp(p) for p in q]} for q in parts]
    return out


def rect(x0, y0, x1, y1):
    return [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]


def line(a, b):
    return {"kind": "line", "a": jp(a), "b": jp(b)}


def polyline(pts, parts=()):
    out = {"kind": "polyline", "pts": [jp(p) for p in pts]}
    if parts:
        out["parts"] = [{"pts": [jp(p) for p in q]} for q in parts]
    return out


def point(p, more=()):
    out = {"kind": "point", "p": jp(p)}
    if more:
        out["parts"] = [{"p": jp(q)} for q in more]
    return out


def circle(c, r):
    return {"kind": "circle", "c": jp(c), "r": num(r)}


def arc(c, r, a0, a1):
    """An arc counter-clockwise from a0 to a1 (radians, as doubles)."""
    return {"kind": "arc", "c": jp(c), "r": num(r), "a0": float(a0), "a1": float(a1)}


# ── Zs (docs/adr/9407 §3, §5) ──────────────────────────────────────────
# A point carries its Z, null for one without when another of its list has one. The reference for a Z on an edge is
# its share of the edge's plan length, in fractions; a vertex of another object inside an area is on none of its
# edges and has none.


def jpz(p, z):
    return {"x": num(p[0]), "y": num(p[1]), "z": None if z is None else num(z)}


def zpts(points, zs):
    return [jpz(p, z) for p, z in zip(points, zs, strict=True)]


def zpolygon(pts, zs):
    return {"kind": "polygon", "pts": zpts(pts, zs)}


def zpolyline(pts, zs):
    return {"kind": "polyline", "pts": zpts(pts, zs)}


def zpoint(p, z, more=()):
    out = {"kind": "point", "p": jpz(p, z)}
    if more:
        out["parts"] = [{"p": jpz(q, zq)} for q, zq in more]
    return out


def z_on(a, za, b, zb, p):
    """The Z at `p` on the straight edge a→b: its share of the edge's plan length (the cases' edges are axis-parallel,
    so the share is a fraction of one coordinate)."""
    t = (p[0] - a[0]) / (b[0] - a[0]) if b[0] != a[0] else (p[1] - a[1]) / (b[1] - a[1])
    check(0 <= t <= 1 and (p[1] - a[1]) * (b[0] - a[0]) == (p[0] - a[0]) * (b[1] - a[1]), "kenarın üstünde")
    return F(za) + (F(zb) - F(za)) * t


def corners(items):
    """A result's vertices with their Zs, in no order (an overlay's ring starts where it starts): (place, Z or None),
    or a bare place for a result written without Zs."""
    return [jp(i) if not isinstance(i[0], tuple) else jpz(*i) for i in items]


# ── Distances (mpmath) ─────────────────────────────────────────────────

def mpp(p):
    return (mp.mpf(p[0].numerator) / p[0].denominator, mp.mpf(p[1].numerator) / p[1].denominator) if isinstance(p[0], F) else (mp.mpf(p[0]), mp.mpf(p[1]))


def d_seg(p, a, b):
    (px, py), (ax, ay), (bx, by) = mpp(p), mpp(a), mpp(b)
    dx, dy = bx - ax, by - ay
    l2 = dx * dx + dy * dy
    t = ((px - ax) * dx + (py - ay) * dy) / l2 if l2 else 0
    t = max(mp.mpf(0), min(mp.mpf(1), t))
    return mp.sqrt((px - ax - t * dx) ** 2 + (py - ay - t * dy) ** 2)


def d_arc(p, c, r, a0, a1):
    (px, py), (cx, cy) = mpp(p), mpp(c)
    ang = mp.atan2(py - cy, px - cx)
    sweep = mp.mpf(a1) - mp.mpf(a0)
    rel = (ang - mp.mpf(a0)) % (2 * PI)
    if rel <= sweep:
        return abs(mp.sqrt((px - cx) ** 2 + (py - cy) ** 2) - r)
    ends = [(cx + r * mp.cos(a), cy + r * mp.sin(a)) for a in (mp.mpf(a0), mp.mpf(a1))]
    return min(mp.sqrt((px - x) ** 2 + (py - y) ** 2) for x, y in ends)


def d_pt(p, q):
    (px, py), (qx, qy) = mpp(p), mpp(q)
    return mp.sqrt((px - qx) ** 2 + (py - qy) ** 2)


def ring_segs(ring):
    return [(ring[i], ring[(i + 1) % len(ring)]) for i in range(len(ring))]


def in_ring(ring, p):
    """Crossing number (the places are never on an edge)."""
    px, py = mpp(p)
    inside = False
    for a, b in ring_segs(ring):
        (ax, ay), (bx, by) = mpp(a), mpp(b)
        if (ay > py) != (by > py):
            x = ax + (py - ay) * (bx - ax) / (by - ay)
            if x > px:
                inside = not inside
    return inside


def d_rings(p, rings):
    return min(d_seg(p, a, b) for r in rings for a, b in ring_segs(r))


def check(cond, what):
    if not cond:
        raise SystemExit(f"başvuru tutarsız: {what}")


# ── Tampon ─────────────────────────────────────────────────────────────

def buffer_case(cid, title, shapes, distances, expect, side="both"):
    return {"id": cid, "title": title, "shape": shapes[0], "distance": num(F(distances[0])), "side": side, "expect": expect[0]}


def piece(source, ring, distance, area, inside, outside, parts=1, holes=0, dist=None, lo=0, hi=None):
    """The buffer; `dist` a place's distance from the object (mp), checked against the band (lo, hi]."""
    if dist is not None:
        for q in inside:
            d = dist(q)
            check(d > lo + mp.mpf("0.0009") and d < hi - mp.mpf("0.0009"), f"{distance}: {q} içeride değil ({d})")
        for q in outside:
            d = dist(q)
            check(d < lo - mp.mpf("0.0009") or d > hi + mp.mpf("0.0009"), f"{distance}: {q} dışarıda değil ({d})")
    return {
        "parts": parts,
        "holes": holes,
        "area": num(area),
        "inside": [jp(q) for q in inside],
        "outside": [jp(q) for q in outside],
    }


def build_buffers():
    out = []
    o = P(0, 0)
    # A point: π d².
    out.append(buffer_case("point", "Noktanın tamponu: yarıçapı d olan daire, π d²", [point(o)], ["2"], [
        piece(0, 1, "2", 4 * PI, [P("1.999", 0), P(0, "-1.999"), P("1.4", "1.4")], [P("2.001", 0), P("1.42", "1.42")],
              dist=lambda q: d_pt(q, o), hi=2)]))
    # A segment: 2 d L + π d².
    a, b = P(0, 0), P(10, 0)
    out.append(buffer_case("segment", "Doğru parçasının tamponu: kapsül, 2dL + πd²", [line(a, b)], ["1"], [
        piece(0, 1, "1", 20 + PI, [P(5, "0.999"), P("-0.7", "0.7"), P("10.7", "-0.7")], [P(5, "1.001"), P("-0.71", "0.71"), P("10.75", "0.75")],
              dist=lambda q: d_seg(q, a, b), hi=1)]))
    # A convex area: A + P d + π d².
    r = rect(0, 0, 10, 6)
    dist_area = lambda q, rings=(r,): 0 if in_ring(rings[0], q) and not any(in_ring(h, q) for h in rings[1:]) else d_rings(q, rings)  # noqa: E731
    out.append(buffer_case("area", "Dışbükey alanın tamponu: A + Pd + πd²", [polygon(r)], ["1"], [
        piece(0, 1, "1", 60 + 32 + PI, [P(5, "-0.999"), P("10.7", "6.7"), P(5, 3)], [P(5, "-1.001"), P("10.75", "6.75"), P("-1.001", 3)],
              dist=dist_area, lo=-1, hi=1)]))
    # Inward: the rectangle shrinks to (w − 2d)(h − 2d), its corners square.
    depth = lambda q: d_rings(q, [r]) if in_ring(r, q) else -d_rings(q, [r])  # noqa: E731
    out.append(buffer_case("inward", "Eksi uzaklık alanı içe küçültür: (w − 2d)(h − 2d), köşeler keskin", [polygon(r)], ["-1"], [
        piece(0, 1, "-1", 32, [P(5, 3), P("1.001", "1.001"), P("8.999", "4.999")], [P("0.999", 3), P(5, "5.001"), P(5, "0.5")])]))
    for q in [P(5, 3), P("1.001", "1.001"), P("8.999", "4.999")]:
        check(depth(q) > 1, f"içe tampon {q}")
    for q in [P("0.999", 3), P(5, "5.001"), P(5, "0.5")]:
        check(depth(q) < 1, f"içe tampon dışı {q}")
    # A square with a hole: its outside grows, its hole shrinks with square corners.
    outer, hole = rect(0, 0, 20, 20), rect(5, 5, 15, 15)
    holed = lambda q: 0 if in_ring(outer, q) and not in_ring(hole, q) else d_rings(q, [outer, hole])  # noqa: E731
    out.append(buffer_case("holed", "Delikli alanın tamponu: dışı büyür, deliği keskin köşelerle küçülür: 480 + π − 64", [polygon(outer, [hole])], ["1"], [
        piece(0, 1, "1", 416 + PI, [P("20.999", 10), P("5.999", 10), P("-0.5", "-0.5")], [P(10, 10), P("6.001", "6.001"), P("21.001", 10), P("-0.71", "-0.71")],
              holes=1, dist=holed, lo=-1, hi=1)]))
    # An L: two legs, a right-angle turn: 2 d (L1 + L2) + π d² + the outer sector (θ d² / 2) − the inner kite (d² tan θ/2).
    l = [P(0, 0), P(20, 0), P(20, 15)]
    d_l = lambda q: min(d_seg(q, l[0], l[1]), d_seg(q, l[1], l[2]))  # noqa: E731
    out.append(buffer_case("turn", "Dönen yolun tamponu: 2d(L1 + L2) + πd² + θd²/2 − d² tan(θ/2)", [polyline(l)], ["2"], [
        piece(0, 1, "2", 2 * 2 * 35 + 4 * PI + PI - 4, [P(10, "1.999"), P("21.999", 7), P("21.4", "-1.4")], [P(10, "2.001"), P("22.001", 7), P("21.42", "-1.42"), P("17.9", "2.1")],
              dist=d_l, hi=2)]))
    # One side of a segment: d L, its ends flat.
    left = [P(0, 0), P(10, 0)]
    out.append(buffer_case("left", "Tek yanlı tampon, Sol: dL, uçları düz", [line(*left)], ["1"], [
        piece(0, 1, "1", 10, [P(5, "0.5"), P("0.001", "0.999")], [P(5, "-0.5"), P("10.5", "0.5"), P("-0.5", "0.5"), P(5, "1.001")])], side="left"))
    # A right turn seen from the left: the outside of the turn, a quarter disc more.
    rt = [P(0, 0), P(10, 0), P(10, -8)]
    out.append(buffer_case("left-outside-turn", "Sol, sağa dönen yol: dönüşün dışında çeyrek daire eklenir, d(L1 + L2) + πd²/4", [polyline(rt)], ["1"], [
        piece(0, 1, "1", 18 + PI / 4, [P("10.5", "0.5"), P("10.5", -4), P(5, "0.5")], [P("10.75", "0.75"), P("9.5", -4), P("10.5", "-8.5")])], side="left"))
    # A left turn seen from the left: the two strips overlap in a d × d square.
    lt = [P(0, 0), P(10, 0), P(10, 8)]
    out.append(buffer_case("left-inside-turn", "Sol, sola dönen yol: şeritler dönüşün içinde örtüşür, d(L1 + L2) − d²", [polyline(lt)], ["1"], [
        piece(0, 1, "1", 17, [P("9.5", 4), P(5, "0.5")], [P("10.5", 4), P("10.5", "0.5"), P(5, "1.5")])], side="left"))
    # The right side of the same left turn is its outside.
    out.append(buffer_case("right-outside-turn", "Sağ, sola dönen yol: dönüşün dışı sağda, d(L1 + L2) + πd²/4", [polyline(lt)], ["1"], [
        piece(0, 1, "1", 18 + PI / 4, [P("10.5", "-0.5"), P("10.5", 4), P(5, "-0.5")], [P("10.75", "-0.75"), P("9.5", 4), P(5, "0.5")])], side="right"))
    # An arc: its band 2 φ r d and a half disc at each end.
    c = P(0, 0)
    arc_d = lambda q: d_arc(q, c, 5, 0, PI / 2)  # noqa: E731
    out.append(buffer_case("arc", "Yayın tamponu: halka dilimi 2φrd ve uçlarında yarım daireler, πd²", [arc(c, 5, 0, math.pi / 2)], ["1"], [
        piece(0, 1, "1", 2 * (PI / 2) * 5 + PI, [P(0, "5.999"), P("5.999", 0), P("-0.999", 5), P("4.2", "4.2")], [P("-1.001", 5), P("4.3", "4.3"), P(5, "-1.001"), P(1, 1)],
              dist=arc_d, hi=1)]))
    # A circle is an area: π (r + d)², inward π (r − d)².
    out.append(buffer_case("circle", "Dairenin tamponu: π(r + d)²", [circle(c, 5)], ["1"], [
        piece(0, 1, "1", 36 * PI, [P("5.999", 0), P(0, 0)], [P("6.001", 0)])]))
    out.append(buffer_case("circle-inward", "Daire içe: π(r − d)²", [circle(c, 5)], ["-1"], [
        piece(0, 1, "-1", 16 * PI, [P("3.999", 0)], [P("4.001", 0)])]))
    # Two points of one object, 4 m apart, d = 3: two discs less their lens.
    lens = 18 * mp.acos(mp.mpf(2) / 3) - 4 * mp.sqrt(5)
    two = lambda q: min(d_pt(q, P(0, 0)), d_pt(q, P(4, 0)))  # noqa: E731
    out.append(buffer_case("multipoint", "Çok noktalı nesne: iki daire birleşir, 18π − mercek", [point(P(0, 0), [P(4, 0)])], ["3"], [
        piece(0, 1, "3", 18 * PI - lens, [P(2, "2.2"), P(-2, 0)], [P(2, "2.3"), P("7.001", 0)], dist=two, hi=3)]))
    return out


# ── Kes ────────────────────────────────────────────────────────────────

def measure(kind, parts, holes=0, area=None, length=None, points=None):
    out = {"kind": kind, "parts": parts, "holes": holes}
    if area is not None:
        out["area"] = num(area)
    if length is not None:
        out["length"] = num(length)
    if points is not None:
        out["points"] = [jp(p) for p in points]
    return out


def build_clips():
    sq = rect(0, 0, 10, 10)
    return [
        {"id": "area", "title": "Alan kesen alanla kesişir", "shapes": [polygon(sq)], "cut": [polygon(rect(5, -5, 15, 5))],
         "expect": [measure("polygon", 1, area=25)]},
        {"id": "path", "title": "Yol kesen alanların içinde kalan parçalarına bölünür", "shapes": [polyline([P(-5, 5), P(35, 5)])],
         "cut": [polygon(sq), polygon(rect(20, 0, 30, 10))], "expect": [measure("polyline", 2, length=20)]},
        {"id": "path-on-boundary", "title": "Sınırdaki parça içeride sayılır", "shapes": [line(P(-5, 0), P(15, 0))], "cut": [polygon(sq)],
         "expect": [measure("polyline", 1, length=10)]},
        {"id": "path-hole", "title": "Delikli kesen: delikteki parça düşer", "shapes": [line(P(-5, 10), P(25, 10))],
         "cut": [polygon(rect(0, 0, 20, 20), [rect(5, 5, 15, 15)])], "expect": [measure("polyline", 2, length=10)]},
        {"id": "arc", "title": "Yay, kesen alanın içindeki dörtte biri", "shapes": [arc(P(0, 0), 5, 0, math.pi)], "cut": [polygon(sq)],
         "expect": [measure("polyline", 1, length=5 * PI / 2)]},
        {"id": "points", "title": "İçinde ya da sınırında kalan noktalar", "shapes": [point(P(5, 5), [P(15, 5), P(10, 5)])], "cut": [polygon(sq)],
         "expect": [measure("point", 2, points=[P(5, 5), P(10, 5)])]},
        {"id": "outside", "title": "Kesen alanın dışındaki nesneden bir şey kalmaz", "shapes": [polygon(rect(50, 50, 60, 60))], "cut": [polygon(sq)],
         "expect": [None]},
        {"id": "joined", "title": "Kesen alanlar önce birleşir: örtüşen iki alan tek kesen", "shapes": [polygon(rect(0, 0, 30, 10))],
         "cut": [polygon(rect(0, 0, 15, 10)), polygon(rect(10, 0, 20, 10))], "expect": [measure("polygon", 1, area=200)]},
    ] + build_clips_z()


def build_clips_z():
    road, rz = [P(-5, 5), P(5, 5), P(35, 5)], [100, 110, 140]
    sq, sz = rect(0, 0, 10, 10), [10, 20, 30, 20]

    def on_road(x):
        i = 0 if x <= 5 else 1
        return P(x, 5), z_on(road[i], rz[i], road[i + 1], rz[i + 1], P(x, 5))

    def on_sq(i, p):
        return p, z_on(sq[i], sz[i], sq[(i + 1) % 4], sz[(i + 1) % 4], p)

    return [
        {"id": "path-z", "title": "Kotlu yol: tutulan köşe kendi Z'sini, kesim noktası kenarın Z'sini alır",
         "shapes": [zpolyline(road, rz)], "cut": [polygon(sq), polygon(rect(20, 0, 30, 10))],
         "expect": [{**measure("polyline", 2, length=20), "corners": corners([on_road(0), (P(5, 5), 110), on_road(10), on_road(20), on_road(30)])}]},
        {"id": "area-z", "title": "Kotlu alan, kesim kenarlarında: bütün köşeler Z'li",
         "shapes": [zpolygon(sq, sz)], "cut": [polygon(rect(5, -5, 15, 15))],
         "expect": [{**measure("polygon", 1, area=50), "corners": corners([on_sq(0, P(5, 0)), (P(10, 0), 20), (P(10, 10), 30), on_sq(2, P(5, 10))])}]},
        {"id": "area-z-corner", "title": "Kotlu alan: içine düşen kesen köşesinin Z'si yok (karışık sonuç)",
         "shapes": [zpolygon(sq, sz)], "cut": [polygon(rect(5, -5, 15, 5))],
         "expect": [{**measure("polygon", 1, area=25), "corners": corners([on_sq(0, P(5, 0)), (P(10, 0), 20), on_sq(1, P(10, 5)), (P(5, 5), None)])}]},
        {"id": "arc-z", "title": "Düzlemi kotlu yayın parçası: her köşe düzlemin Z'sinde",
         "shapes": [{**arc(P(0, 0), 5, 0, math.pi), "z": 12}], "cut": [polygon(sq)],
         "expect": [{**measure("polyline", 1, length=5 * PI / 2), "corners": corners([(P(5, 0), 12), (P(0, 5), 12)])}]},
        {"id": "points-z", "title": "Kotlu noktalar Z'leriyle kalır",
         "shapes": [zpoint(P(5, 5), 7, [(P(15, 5), 8), (P(10, 5), 9)])], "cut": [polygon(sq)],
         "expect": [{**measure("point", 2, points=[P(5, 5), P(10, 5)]), "corners": corners([(P(5, 5), 7), (P(10, 5), 9)])}]},
    ]


# ── Sorunlar ────────────────────────────────────────────

def first_crossing(pts, closed):
    """ADR 0201 §6's first crossing of a ring or a path: the first pair (i < j) of its edges that cross, touch or run
    over each other but for neighbours at their shared vertex, and the place first along edge i. Exact fractions."""
    edges = [(pts[k], pts[(k + 1) % len(pts)]) for k in range(len(pts) if closed else len(pts) - 1)]
    edges = [(a, b) for a, b in edges if a != b]
    n = len(edges)
    for i in range(n):
        for j in range(i + 1, n):
            shared = []
            if j == i + 1:
                shared.append(edges[i][1])
            if closed and i == 0 and j == n - 1:
                shared.append(edges[j][1])
            hits = seg_meet(edges[i], edges[j])
            hits = [(t, p) for t, p in hits if p not in shared]
            if hits:
                return min(hits)[1]
    return None


def seg_meet(e, f):
    """Where segment e meets segment f, as (parameter along e, place): a crossing or touch, or the start along e of
    their overlap when they lie on one line."""
    (a, b), (c, d) = e, f
    rx, ry = b[0] - a[0], b[1] - a[1]
    sx, sy = d[0] - c[0], d[1] - c[1]
    den = rx * sy - ry * sx
    qx, qy = c[0] - a[0], c[1] - a[1]
    if den != 0:
        t = (qx * sy - qy * sx) / den
        u = (qx * ry - qy * rx) / den
        if 0 <= t <= 1 and 0 <= u <= 1:
            return [(t, (a[0] + t * rx, a[1] + t * ry))]
        return []
    if qx * ry - qy * rx != 0:
        return []
    l2 = rx * rx + ry * ry
    tc = (qx * rx + qy * ry) / l2
    td = ((d[0] - a[0]) * rx + (d[1] - a[1]) * ry) / l2
    lo, hi = max(F(0), min(tc, td)), min(F(1), max(tc, td))
    if hi > lo:
        return [(lo, (a[0] + lo * rx, a[1] + lo * ry))]
    if hi == lo:
        return [(lo, (a[0] + lo * rx, a[1] + lo * ry))]
    return []


def problem(kind, at):
    return {"problem": kind, "at": jp(at)}


def build_validity():
    bow = [P(0, 0), P(10, 10), P(10, 0), P(0, 10)]
    check(first_crossing(bow, True) == P(5, 5), "papyon")
    spike = [P(0, 0), P(10, 0), P(10, 10), P(10, 5), P(0, 5)]
    check(first_crossing(spike, True) == P(10, 5), "diken")
    loop = [P(0, 0), P(10, 0), P(10, 10), P(5, -5)]
    at = first_crossing(loop, False)
    check(at == P(F(20, 3), 0), "kendini kesen yol")
    return [
        {"id": "square", "title": "Geçerli alan: sorun yok", "shape": polygon(rect(0, 0, 10, 10)), "expect": []},
        {"id": "circle", "title": "Daire: sorun yok", "shape": circle(P(0, 0), 5), "expect": []},
        {"id": "closed-path", "title": "Başladığı yerde biten yol kendini kesmez", "shape": polyline([P(0, 0), P(10, 0), P(10, 10), P(0, 0)]), "expect": []},
        {"id": "bow-tie", "title": "Papyon: halka kendini (5, 5)'te keser", "shape": polygon(bow), "expect": [problem("ringCrossing", P(5, 5))]},
        {"id": "repeated", "title": "Yinelenen köşe, ilk yerinde", "shape": polygon([P(0, 0), P(10, 0), P(10, 0), P(10, 10), P(0, 10)]),
         "expect": [problem("repeated", P(10, 0))]},
        {"id": "repeated-closing", "title": "Son köşe ilkiyle aynı: kapanışta yinelenen köşe", "shape": polygon([P(0, 0), P(10, 0), P(10, 10), P(0, 0)]),
         "expect": [problem("repeated", P(0, 0))]},
        {"id": "zero-area", "title": "Bir doğru üstündeki köşeler: alanı sıfır olan halka", "shape": polygon([P(0, 0), P(5, 0), P(10, 0)]),
         "expect": [problem("zeroArea", P(0, 0))]},
        {"id": "spike", "title": "Geri dönen kenar: halka kendi üstünden geçer", "shape": polygon(spike), "expect": [problem("ringCrossing", P(10, 5))]},
        {"id": "hole-outside", "title": "Dış halkadan taşan delik, ilk dışarıdaki köşesinde",
         "shape": polygon(rect(0, 0, 10, 10), [[P(8, 2), P(12, 2), P(12, 6), P(8, 6)]]), "expect": [problem("holeOutside", P(12, 2))]},
        {"id": "holes-overlap", "title": "Örtüşen delikler, birincinin kenarının ikinciyi kestiği yerde",
         "shape": polygon(rect(0, 0, 20, 20), [rect(2, 2, 10, 10), rect(6, 6, 14, 14)]), "expect": [problem("holesOverlap", P(10, 6))]},
        {"id": "hole-inside-hole", "title": "Deliğin içindeki delik: köşesi öbürünün içinde",
         "shape": polygon(rect(0, 0, 20, 20), [rect(2, 2, 18, 18), rect(5, 5, 8, 8)]), "expect": [problem("holesOverlap", P(5, 5))]},
        {"id": "path-crossing", "title": "Kendini kesen yol, ilk kenarın üstünde", "shape": polyline(loop), "expect": [problem("pathCrossing", at)]},
        {"id": "path-repeated", "title": "Yolda yinelenen köşe", "shape": polyline([P(0, 0), P(5, 0), P(5, 0), P(10, 0)]), "expect": [problem("repeated", P(5, 0))]},
        {"id": "parts", "title": "Çok parçalı alan: her parça kendi sorunlarıyla, sırasıyla", "shape": polygon(rect(0, 0, 10, 10), parts=[bow_at(20)]),
         "expect": [problem("ringCrossing", P(25, 5))]},
        # Two vertices at one place at two Zs are a vertical edge (Birleştir's), not a repeat.
        {"id": "vertical-edge", "title": "Aynı yerde iki kotta iki köşe düşey kenardır: sorun yok",
         "shape": zpolygon([P(0, 0), P(10, 0), P(10, 0), P(10, 10), P(0, 10)], [0, 0, 3, 3, 0]), "expect": []},
        {"id": "repeated-z", "title": "Aynı yerde aynı kotta iki köşe yinelenendir",
         "shape": zpolygon([P(0, 0), P(10, 0), P(10, 0), P(10, 10), P(0, 10)], [0, 1, 1, 3, 0]), "expect": [problem("repeated", P(10, 0))]},
        {"id": "path-vertical-edge", "title": "Yolda düşey kenar: sorun yok",
         "shape": zpolyline([P(0, 0), P(5, 0), P(5, 0), P(10, 0)], [0, 0, 2, 2]), "expect": []},
    ]


def bow_at(x):
    return [P(x, 0), P(x + 10, 10), P(x + 10, 0), P(x, 10)]


# ── Dosya ──────────────────────────────────────────────────────────────

def build_core():
    return {
        "format": "kentos.area-tool-cases",
        "version": 1,
        "source": SOURCE,
        "tolerance": {"area": 1e-6, "length": 1e-6, "point": 1e-6},
        "buffer": build_buffers(),
        "clip": build_clips(),
        "validity": build_validity(),
    }


def pts(points):
    return [jp(p) for p in points]


def main():
    core = json.dumps(build_core(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        if not CORE_OUT.exists() or CORE_OUT.read_text() != core:
            print(f"{CORE_OUT.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print("alan işlerinin durumları tutarlı: fixtures/area-tools/v1/cases.json")
        return 0
    CORE_OUT.parent.mkdir(parents=True, exist_ok=True)
    CORE_OUT.write_text(core)
    print(f"yazıldı: {CORE_OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
