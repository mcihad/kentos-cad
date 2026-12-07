#!/usr/bin/env python3
"""Geometri işlemleri (docs/adr/0201): the shared cases, written from the ADR without KentOS code.

Two files come out of it:

- fixtures/geoprocess/v1/cases.json: the core's rules. Tampon's pieces (their areas in closed form: a point's π d², a
  segment's 2 d L + π d², a convex area's A + P d + π d², a turn's sector and its inner kite, an arc's band; places
  inside and outside them at distances worked out here), Kes, the overlays and Birleştir (areas of straight edges as
  exact fractions, lengths, points), the problems Geçerliliği denetle finds and where, what Onar makes of them,
  Sadeleştir's vertices (Douglas–Peucker as ADR 0140 writes it), Koordinat sistemine dönüştür's vertices (PROJ, through
  pyproj, the registry's paths), and the shares Alan oranıyla paylaştır writes (Fraction × the double, half to even).
- fixtures/processing/v1/geometry.json (with geometry.kcad): the eleven tools run on a drawing, in the processing
  cases' format (fixtures/processing/README.md), their objects measured (`addedShapes`); and Topolojiyi kurallarla
  denetle (docs/adr/1980) on topology.kcad, five parcels and two rules: each pair of rectangles that overlap, the
  overlap's area and centroid; each edge shorter than the rule's length, its length and middle; in the rules' order.
  Asked to (docs/adr/2200), the findings go to an error layer as points: the drawing is in the v2 form, so the
  objects' lasting ids are known, and each finding's key is ADR 0524 §1's FNV-1a written again here. On geometry-z.kcad
  the tools meet objects with Zs (docs/adr/9407 §3, §4); geometry-z-kot.kcad is the same drawing with the project's
  heights said (Antalya height, the synthetic TG geoid of fixtures/geoid/v1).

Zs (docs/adr/9407 §3): a kept vertex keeps its own; one on an edge takes its share of the edge's plan length between
the edge's two (fractions); another object's vertex inside an area is on none of its edges and has none, and a result
that joins vertices with Zs and vertices without is written without them by the processing tools. Koordinat sistemine
dönüştür moves them by the heights' rule (docs/adr/9407 decision 32): they pass where the vertical datum stays; otherwise
the tool stops with the question unless they are turned (PROJ's 3D way through the geoid, geoid_cases.record's
pipeline with the grid under its SHA-256 name, checked a second way) or left behind.

Closed forms in mpmath at 50 digits; distances of sample places from a shape in mpmath (a point's, a segment's, an
arc's, a ring's boundary; inside by crossing number). A sample place stands at least 1 mm inside or outside.

    python3 scripts/fixtures/geoprocess_cases.py          # write
    python3 scripts/fixtures/geoprocess_cases.py --check  # compare
"""

import json
import math
import shutil
import sys
import tempfile
from fractions import Fraction as F
from pathlib import Path

import mpmath as mp

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crs_transform_cases import REGISTRY, system as crs_system, transformer as crs_transformer  # noqa: E402
import crs_vertical_cases as cv  # noqa: E402
import geoid_cases as G  # noqa: E402
import pyproj  # noqa: E402
from pyproj import Transformer  # noqa: E402

mp.mp.dps = 50

ROOT = Path(__file__).resolve().parents[2]
CORE_OUT = ROOT / "fixtures" / "geoprocess" / "v1" / "cases.json"
PROC_DIR = ROOT / "fixtures" / "processing" / "v1"
SOURCE = "scripts/fixtures/geoprocess_cases.py (docs/adr/0201)"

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


def zline(a, za, b, zb):
    return {"kind": "line", "a": jpz(a, za), "b": jpz(b, zb)}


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

def buffer_case(cid, title, shapes, distances, expect, side="both", rings=1, dissolve=False, unread=(), inward=(), empty=()):
    return {
        "id": cid,
        "title": title,
        "shapes": shapes,
        "distances": distances,
        "side": side,
        "rings": rings,
        "dissolve": dissolve,
        "expect": {"pieces": expect, "unread": list(unread), "inward": list(inward), "empty": list(empty)},
    }


def piece(source, ring, distance, area, inside, outside, parts=1, holes=0, dist=None, lo=0, hi=None):
    """A buffer piece; `dist` the place's distance from the object (mp), checked against the band (lo, hi]."""
    if dist is not None:
        for q in inside:
            d = dist(q)
            check(d > lo + mp.mpf("0.0009") and d < hi - mp.mpf("0.0009"), f"{distance}: {q} içeride değil ({d})")
        for q in outside:
            d = dist(q)
            check(d < lo - mp.mpf("0.0009") or d > hi + mp.mpf("0.0009"), f"{distance}: {q} dışarıda değil ({d})")
    return {
        "source": source,
        "ring": ring,
        "distance": distance,
        "parts": parts,
        "holes": holes,
        "area": num(area),
        "inside": [jp(q) for q in inside],
        "outside": [jp(q) for q in outside],
    }


def signed_left(p, a, b):
    """The place's distance to the left of the line a → b (plus on the left) and its parameter along it."""
    (px, py), (ax, ay), (bx, by) = mpp(p), mpp(a), mpp(b)
    dx, dy = bx - ax, by - ay
    length = mp.sqrt(dx * dx + dy * dy)
    t = ((px - ax) * dx + (py - ay) * dy) / (length * length)
    return (dx * (py - ay) - dy * (px - ax)) / length, t


def in_left_buffer(path, d, p):
    """The left buffer as ADR 0201 §2 builds it: each edge's strip on its left, and where the path turns right
    (away from the left) the disc's wedge between the two edges' left normals."""
    for a, b in zip(path, path[1:]):
        s, t = signed_left(p, a, b)
        if 0 <= t <= 1 and 0 <= s <= d:
            return True
    for a, v, b in zip(path, path[1:], path[2:]):
        (ax, ay), (vx, vy), (bx, by) = mpp(a), mpp(v), mpp(b)
        cross = (vx - ax) * (by - vy) - (vy - ay) * (bx - vx)
        if cross >= 0:
            continue
        if d_pt(p, v) > d:
            continue
        # Between the two left normals: on the left of the first edge's end line and of the second's start line.
        s1, t1 = signed_left(p, a, v)
        s2, t2 = signed_left(p, v, b)
        if t1 >= 1 and t2 <= 0:
            return True
    return False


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
    # Rings: k d about a point, the band between (k − 1) d and k d: π d² (2k − 1).
    ring_pieces = []
    for k in (1, 2, 3):
        inside = {1: [P(1, 0)], 2: [P(3, 0), P(0, "-3.999")], 3: [P("5.5", 0)]}[k]
        outside = {1: [P("2.001", 0)], 2: [P("1.999", 0), P("4.001", 0)], 3: [P("3.999", 0), P("6.001", 0)]}[k]
        ring_pieces.append(piece(0, k, str(2 * k), 4 * PI * (2 * k - 1), inside, outside, holes=0 if k == 1 else 1,
                                 dist=lambda q: d_pt(q, P(0, 0)), lo=2 * (k - 1) if k > 1 else -1, hi=2 * k))
    out.append(buffer_case("rings", "Halka sayısı 3: k. halka (k − 1)d ile kd arası, “Uzaklık” kd", [point(P(0, 0))], ["2"], ring_pieces, rings=3))
    # A decimal comma and rings: 2,5 → 2.5 and 5.0.
    out.append(buffer_case("rings-decimal", "Virgüllü uzaklık 2,5 ve iki halka: uzaklıklar 2.5 ve 5.0", [point(P(0, 0))], ["2,5"], [
        piece(0, 1, "2.5", PI * mp.mpf("6.25"), [P("2.499", 0)], [P("2.501", 0)]),
        piece(0, 2, "5.0", PI * (25 - mp.mpf("6.25")), [P("4.999", 0)], [P("2.499", 0), P("5.001", 0)], holes=1)], rings=2))
    # Birleştir: two objects' buffers as one; the same distance is written.
    out.append(buffer_case("dissolve", "Birleştir: iki noktanın tamponları tek alan, uzaklık aynıysa yazılır", [point(P(0, 0)), point(P(4, 0))], ["3", "3"], [
        piece(None, 1, "3", 18 * PI - lens, [P(2, "2.2")], [P(2, "2.3")], dist=two, hi=3)], dissolve=True))
    out.append(buffer_case("dissolve-mixed", "Birleştir, farklı uzaklıklar: iki parça, uzaklık yazılmaz", [point(P(0, 0)), point(P(10, 0))], ["1", "2"], [
        piece(None, 1, None, PI + 4 * PI, [P("0.999", 0), P("11.999", 0)], [P("1.001", 0), P("12.001", 0)], parts=2)], dissolve=True))
    # What is not written: a value that is no number, a path at a minus distance, an area shrunk past its middle; a
    # minus distance with more than one ring.
    out.append(buffer_case("left-out", "Okunamayan uzaklık, eksi uzaklıkta çizgi, ortasını aşan içe tampon yazılmaz",
                           [point(P(0, 0)), line(P(0, 0), P(10, 0)), polygon(rect(0, 0, 10, 10)), point(P(20, 0))], ["on", "-1", "-6", "1"], [
                               piece(3, 1, "1", PI, [P(20, "0.999")], [P(20, "1.001")])], unread=[0], empty=[1, 2]))
    out.append(buffer_case("inward-rings", "Eksi uzaklık ve birden çok halka: alınmaz", [polygon(rect(0, 0, 10, 10))], ["-1"], [], rings=2, inward=[0]))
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


def ring_area(ring):
    s = F(0)
    o = ring[0]
    for (ax, ay), (bx, by) in ring_segs(ring):
        s += (ax - o[0]) * (by - o[1]) - (bx - o[0]) * (ay - o[1])
    return abs(s) / 2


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


# ── Kesişim, Fark, Simetrik fark, Birleşim ────────────────────────────

def build_overlays():
    a = [polygon(rect(0, 0, 10, 10)), polygon(rect(20, 0, 30, 10))]
    b = [polygon(rect(5, -5, 25, 5))]
    # Kesişim's pieces: [5,10]×[0,5] and [20,25]×[0,5]; the rest of each A is 75; B less A is [5,25]×[−5,0] and [10,20]×[0,5].
    check(ring_area(rect(5, -5, 25, 5)) - 25 - 25 == 150, "B − A")
    meet = [{"a": 0, "b": 0, "share": 0.25, **measure("polygon", 1, area=25)}, {"a": 1, "b": 0, "share": 0.25, **measure("polygon", 1, area=25)}]
    rest = [{"a": 0, "b": None, "share": 0.75, **measure("polygon", 1, area=75)}, {"a": 1, "b": None, "share": 0.75, **measure("polygon", 1, area=75)}]
    other = [{"a": None, "b": 0, "share": None, **measure("polygon", 1, area=150)}]
    return [
        {"id": "intersection", "title": "Kesişim: her A nesnesi değdiği her B alanıyla bir parça, payı A'nın alanına oranı", "a": a, "b": b,
         "mode": "intersection", "expect": meet},
        {"id": "difference", "title": "Fark: her A nesnesinden B'nin birleşimi çıkar", "a": a, "b": b, "mode": "difference", "expect": rest},
        {"id": "sym-difference", "title": "Simetrik fark: A − B'nin parçaları, sonra B − A'nınkiler", "a": a, "b": b, "mode": "symDifference",
         "expect": rest + other},
        {"id": "union", "title": "Birleşim: kesişimler, sonra iki fark", "a": a, "b": b, "mode": "union", "expect": meet + rest + other},
        {"id": "intersection-path", "title": "Kesişim, yol: payı uzunluğunun oranı", "a": [polyline([P(-5, 2), P(35, 2)])], "b": b,
         "mode": "intersection", "expect": [{"a": 0, "b": 0, "share": 0.5, **measure("polyline", 1, length=20)}]},
        {"id": "intersection-points", "title": "Kesişim, noktalar: payı sayısının oranı", "a": [point(P(6, 2), [P(30, 30)])], "b": b,
         "mode": "intersection", "expect": [{"a": 0, "b": 0, "share": 0.5, **measure("point", 1, points=[P(6, 2)])}]},
        {"id": "intersection-two", "title": "Kesişim, örtüşen iki B alanı: her biriyle ayrı parça", "a": [polygon(rect(0, 0, 10, 10))],
         "b": [polygon(rect(5, 5, 15, 15)), polygon(rect(8, 8, 20, 20))], "mode": "intersection",
         "expect": [{"a": 0, "b": 0, "share": 0.25, **measure("polygon", 1, area=25)}, {"a": 0, "b": 1, "share": 0.04, **measure("polygon", 1, area=4)}]},
        {"id": "difference-covered", "title": "Fark, B'nin örttüğü A'dan parça kalmaz", "a": [polygon(rect(1, 1, 2, 2))], "b": [polygon(rect(0, 0, 10, 10))],
         "mode": "difference", "expect": []},
    ] + build_overlays_z(b)


def build_overlays_z(b):
    sq, sz = rect(0, 0, 10, 10), [10, 20, 30, 20]
    bz = [0, 0, 10, 10]  # B's ring (5,−5), (25,−5), (25,5), (5,5)
    br = rect(5, -5, 25, 5)

    def on_sq(i, p):
        return p, z_on(sq[i], sz[i], sq[(i + 1) % 4], sz[(i + 1) % 4], p)

    def on_b(i, p):
        return p, z_on(br[i], bz[i], br[(i + 1) % 4], bz[(i + 1) % 4], p)

    path, pz = [P(-5, 2), P(35, 2)], [0, 40]
    return [
        {"id": "intersection-z", "title": "Kesişim, kotlu A: B'nin A içindeki köşesinin Z'si yok", "a": [zpolygon(sq, sz)], "b": b,
         "mode": "intersection", "expect": [{"a": 0, "b": 0, "share": 0.25, **measure("polygon", 1, area=25),
                                             "corners": corners([on_sq(0, P(5, 0)), (P(10, 0), 20), on_sq(1, P(10, 5)), (P(5, 5), None)])}]},
        {"id": "intersection-z-second", "title": "Kesişim, kotlu B: Z'siz A'nın kenarındaki köşe B'nin Z'sini alır, B içindeki A köşesi almaz",
         "a": [polygon(sq)], "b": [zpolygon(br, bz)], "mode": "intersection",
         "expect": [{"a": 0, "b": 0, "share": 0.25, **measure("polygon", 1, area=25),
                     "corners": corners([on_b(3, P(5, 0)), (P(10, 0), None), on_b(2, P(10, 5)), (P(5, 5), 10)])}]},
        {"id": "difference-z", "title": "Fark, kotlu A: kalan köşeler Z'leriyle, B'nin köşesi Z'siz", "a": [zpolygon(sq, sz)], "b": b,
         "mode": "difference", "expect": [{"a": 0, "b": None, "share": 0.75, **measure("polygon", 1, area=75),
                                           "corners": corners([(P(0, 0), 10), on_sq(0, P(5, 0)), (P(5, 5), None), on_sq(1, P(10, 5)),
                                                               (P(10, 10), 30), (P(0, 10), 20)])}]},
        {"id": "intersection-path-z", "title": "Kesişim, kotlu yol: uçları kenarın Z'sinde", "a": [zpolyline(path, pz)], "b": b,
         "mode": "intersection", "expect": [{"a": 0, "b": 0, "share": 0.5, **measure("polyline", 1, length=20),
                                             "corners": corners([(P(5, 2), z_on(path[0], 0, path[1], 40, P(5, 2))),
                                                                 (P(25, 2), z_on(path[0], 0, path[1], 40, P(25, 2)))])}]},
        {"id": "intersection-points-z", "title": "Kesişim, kotlu noktalar: içerideki Z'siyle", "a": [zpoint(P(6, 2), 3, [(P(30, 30), 4)])], "b": b,
         "mode": "intersection", "expect": [{"a": 0, "b": 0, "share": 0.5, **measure("point", 1, points=[P(6, 2)]), "corners": corners([(P(6, 2), 3)])}]},
    ]


# ── Birleştir ──────────────────────────────────────────────────────────

def build_dissolves():
    three = [polygon(rect(0, 0, 10, 10)), polygon(rect(10, 0, 20, 10)), polygon(rect(30, 0, 40, 10))]
    frame = [polygon(rect(0, 0, 30, 10)), polygon(rect(0, 20, 30, 30)), polygon(rect(0, 10, 10, 20)), polygon(rect(20, 10, 30, 20))]
    lines = [line(P(0, 0), P(10, 0)), line(P(10, 0), P(10, 5))]
    return [
        {"id": "one-group", "title": "Tek grup, çok parçalı: ortak kenar kalkar, ayrık alan parça olur", "shapes": three, "groups": [0, 0, 0], "multi": True,
         "expect": [{"group": 0, **measure("polygon", 2, area=300)}]},
        {"id": "single-parts", "title": "Çok parçalı değil: her bağlı parça ayrı nesne, büyükten küçüğe", "shapes": three, "groups": [0, 0, 0], "multi": False,
         "expect": [{"group": 0, **measure("polygon", 1, area=200)}, {"group": 0, **measure("polygon", 1, area=100)}]},
        {"id": "groups", "title": "İki grup, ilk nesnelerinin sırasıyla", "shapes": three, "groups": [0, 1, 0], "multi": True,
         "expect": [{"group": 0, **measure("polygon", 2, area=200)}, {"group": 1, **measure("polygon", 1, area=100)}]},
        {"id": "frame", "title": "Bir boşluğu çevreleyen dört alan: delikli tek alan", "shapes": frame, "groups": [0, 0, 0, 0], "multi": True,
         "expect": [{"group": 0, **measure("polygon", 1, holes=1, area=800)}]},
        {"id": "lines", "title": "Çizgiler grubun çok parçalı çoklu çizgisi olur", "shapes": lines, "groups": [0, 0], "multi": True,
         "expect": [{"group": 0, **measure("polyline", 2, length=15)}]},
        {"id": "lines-single", "title": "Çizgiler, çok parçalı değil: sırasıyla ayrı", "shapes": lines, "groups": [0, 0], "multi": False,
         "expect": [{"group": 0, **measure("polyline", 1, length=10)}, {"group": 0, **measure("polyline", 1, length=5)}]},
        # Zs: the joined ring's vertices keep theirs, the first object's where two give one (docs/adr/9407 §3).
        {"id": "areas-z", "title": "Kotlu iki alan: ortak köşede ilk nesnenin Z'si", "groups": [0, 0], "multi": True,
         "shapes": [zpolygon(rect(0, 0, 10, 10), [1, 2, 3, 4]), zpolygon(rect(10, 0, 20, 10), [7, 5, 6, 8])],
         "expect": [{"group": 0, **measure("polygon", 1, area=200),
                     "corners": corners([(P(0, 0), 1), (P(10, 0), 2), (P(20, 0), 5), (P(20, 10), 6), (P(10, 10), 3), (P(0, 10), 4)])}]},
        {"id": "points-z", "title": "Kotlu ve kotsuz nokta tek nesnede: Z'siz olan null (karışık sonuç)", "groups": [0, 0], "multi": True,
         "shapes": [zpoint(P(0, 0), 1), point(P(5, 5))],
         "expect": [{"group": 0, **measure("point", 2, points=[P(0, 0), P(5, 5)]), "corners": corners([(P(0, 0), 1), (P(5, 5), None)])}]},
        {"id": "lines-z", "title": "Kotlu çizgiler: parçalar uçlarının Z'leriyle", "groups": [0, 0], "multi": True,
         "shapes": [zline(P(0, 0), 0, P(10, 0), 10), zline(P(10, 0), 10, P(10, 5), 15)],
         "expect": [{"group": 0, **measure("polyline", 2, length=15),
                     "corners": corners([(P(0, 0), 0), (P(10, 0), 10), (P(10, 0), 10), (P(10, 5), 15)])}]},
    ]


# ── Geçerliliği denetle, Onar ──────────────────────────────────────────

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
        # Two vertices at one place at two Zs are a vertical edge (Birleştir's), not a repeat (plan/geometri.md GM-46).
        {"id": "vertical-edge", "title": "Aynı yerde iki kotta iki köşe düşey kenardır: sorun yok",
         "shape": zpolygon([P(0, 0), P(10, 0), P(10, 0), P(10, 10), P(0, 10)], [0, 0, 3, 3, 0]), "expect": []},
        {"id": "repeated-z", "title": "Aynı yerde aynı kotta iki köşe yinelenendir",
         "shape": zpolygon([P(0, 0), P(10, 0), P(10, 0), P(10, 10), P(0, 10)], [0, 1, 1, 3, 0]), "expect": [problem("repeated", P(10, 0))]},
        {"id": "path-vertical-edge", "title": "Yolda düşey kenar: sorun yok",
         "shape": zpolyline([P(0, 0), P(5, 0), P(5, 0), P(10, 0)], [0, 0, 2, 2]), "expect": []},
    ]


def bow_at(x):
    return [P(x, 0), P(x + 10, 10), P(x + 10, 0), P(x, 10)]


def build_repairs():
    def rep(cid, title, shape, parts, holes, vertices, area, problems, after):
        return {"id": cid, "title": title, "shape": shape,
                "expect": {"parts": parts, "holes": holes, "vertices": vertices, "area": None if area is None else [num(area[0]), num(area[1])],
                           "problems": problems, "after": after}}
    return [
        rep("valid", "Geçerli alan olduğu gibi kalır", polygon(rect(0, 0, 10, 10)), [1, 1], [0, 0], [4, 4], (100, 100), [],
            measure("polygon", 1, area=100)),
        rep("bow-tie", "Papyon iki üçgene ayrılır: yazıldığı gibi alanı 0, sonra 50", polygon([P(0, 0), P(10, 10), P(10, 0), P(0, 10)]), [1, 2], [0, 0], [4, 6],
            (0, 50), ["ringCrossing"], measure("polygon", 2, area=50)),
        rep("repeated", "Yinelenen köşe düşer", polygon([P(0, 0), P(10, 0), P(10, 0), P(10, 10), P(0, 10)]), [1, 1], [0, 0], [5, 4], (100, 100),
            ["repeated"], measure("polygon", 1, area=100)),
        rep("hole-outside", "Taşan delik dış halkayla kesilir: 84 → 92", polygon(rect(0, 0, 10, 10), [[P(8, 2), P(12, 2), P(12, 6), P(8, 6)]]),
            [1, 1], [1, 0], [8, 8], (84, 92), ["holeOutside"], measure("polygon", 1, area=92)),
        rep("holes-overlap", "Örtüşen delikler tek delik olur: 272 → 288", polygon(rect(0, 0, 20, 20), [rect(2, 2, 10, 10), rect(6, 6, 14, 14)]),
            [1, 1], [2, 1], [12, 12], (272, 288), ["holesOverlap"], measure("polygon", 1, holes=1, area=288)),
        rep("zero-area", "Alanı sıfır olan halkadan bir şey kalmaz", polygon([P(0, 0), P(5, 0), P(10, 0)]), [1, 0], [0, 0], [3, 0], (0, 0),
            ["zeroArea"], None),
        rep("path", "Yolun yinelenen köşesi düşer", polyline([P(0, 0), P(5, 0), P(5, 0), P(10, 0)]), [1, 1], [0, 0], [4, 3], None, ["repeated"],
            measure("polyline", 1, length=10)),
        rep("path-crossing", "Kendini kesen yol onarılmaz, olduğu gibi", polyline([P(0, 0), P(10, 0), P(10, 10), P(5, -5)]), [1, 1], [0, 0], [4, 4], None,
            ["pathCrossing"], measure("polyline", 1, length=10 + 10 + mp.sqrt(250))),
        # Zs: the halves keep their vertices' and the crossing takes its edges' (both 5 there, docs/adr/9407 §3).
        rep("bow-tie-z", "Kotlu papyon: üçgenler köşelerinin Z'leriyle, kesişme kenarların Z'sinde", zpolygon(bow_at(0), [0, 10, 0, 10]), [1, 2], [0, 0],
            [4, 6], (0, 50), ["ringCrossing"],
            {**measure("polygon", 2, area=50), "corners": corners([(P(0, 0), 0), (P(5, 5), z_on(P(0, 0), 0, P(10, 10), 10, P(5, 5))), (P(0, 10), 10),
                                                                    (P(10, 0), 0), (P(10, 10), 10), (P(5, 5), z_on(P(10, 0), 0, P(0, 10), 10, P(5, 5)))])}),
        # A vertical edge keeps both its Zs (plan/geometri.md GM-46): a path's as written, less the repeat at one height;
        # a rebuilt area's back beside the place the overlay keeps, in the order the triangle runs.
        rep("path-vertical-edge", "Yolun düşey kenarı iki Z'siyle kalır, aynı kottaki yinelenen köşe düşer",
            zpolyline([P(0, 0), P(5, 0), P(5, 0), P(5, 0), P(10, 0)], [0, 0, 2, 2, 2]), [1, 1], [0, 0], [5, 4], None, ["repeated"],
            {**measure("polyline", 1, length=10), "corners": corners([(P(0, 0), 0), (P(5, 0), 0), (P(5, 0), 2), (P(10, 0), 2)])}),
        rep("bow-tie-vertical-edge", "Düşey kenarlı kotlu papyon: üçgen iki Z'yi de tutar",
            zpolygon([P(0, 0), P(10, 10), P(10, 10), P(10, 0), P(0, 10)], [0, 10, 12, 0, 10]), [1, 2], [0, 0], [5, 7], (0, 50), ["ringCrossing"],
            {**measure("polygon", 2, area=50),
             "corners": corners([(P(0, 0), 0), (P(5, 5), z_on(P(0, 0), 0, P(10, 10), 10, P(5, 5))), (P(0, 10), 10), (P(10, 0), 0),
                                 (P(10, 10), 10), (P(10, 10), 12), (P(5, 5), z_on(P(10, 0), 0, P(0, 10), 10, P(5, 5)))])}),
    ]


# ── Sadeleştir ─────────────────────────────────────────────────────────

def dp(pts, tol, closed):
    """ADR 0140's Sadeleştir on straight edges: Douglas–Peucker between anchors (an open path's ends; a closed ring's
    first vertex and the one farthest from it), a vertex further than the tolerance from the chord kept; the largest
    distance of a removed vertex. Exact fractions, square roots in mpmath."""
    n = len(pts)
    keep = [False] * n
    if not closed:
        keep[0] = keep[-1] = True
    else:
        keep[0] = True
        far = max(range(1, n), key=lambda i: (pts[i][0] - pts[0][0]) ** 2 + (pts[i][1] - pts[0][1]) ** 2)
        keep[far] = True
    worst = [mp.mpf(0)]

    def thin(a, b):
        span = (b - a) % n
        if span < 2:
            return
        best, best_d = None, mp.mpf(-1)
        for k in range(1, span):
            i = (a + k) % n
            d = d_seg(pts[i], pts[a], pts[b])
            if d > best_d:
                best, best_d = i, d
        if best_d > mp.mpf(tol.numerator) / tol.denominator:
            keep[best] = True
            thin(a, best)
            thin(best, b)
        else:
            worst[0] = max(worst[0], best_d)

    anchors = [i for i in range(n) if keep[i]]
    runs = len(anchors) if closed else len(anchors) - 1
    for r in range(runs):
        thin(anchors[r], anchors[(r + 1) % len(anchors)])
    return [pts[i] for i in range(n) if keep[i]], worst[0]


def build_simplify():
    dent = [P(0, 0), P(5, F(2, 100)), P(10, 0), P(10, 10), P(0, 10)]
    kept, dev = dp(dent, F(5, 100), True)
    check(len(kept) == 4, "çentik")
    zig = [P(0, 0), P(5, F(1, 100)), P(10, 0), P(15, 5)]
    kept_z, dev_z = dp(zig, F(5, 100), False)
    check(len(kept_z) == 3, "zikzak")
    return [
        {"id": "dent", "title": "Alanın 2 cm'lik çentiği 5 cm toleransla düşer: 99.9 → 100", "shape": polygon(dent), "tolerance": 0.05,
         "expect": {"changed": True, "vertices": [5, 4], "area": [num(ring_area(dent)), num(ring_area(kept))], "deviation": num(dev),
                    "after": [jp(p) for p in kept]}},
        {"id": "path", "title": "Yolun 1 cm'lik kırığı düşer", "shape": polyline(zig), "tolerance": 0.05,
         "expect": {"changed": True, "vertices": [4, 3], "area": None, "deviation": num(dev_z), "after": [jp(p) for p in kept_z]}},
        {"id": "tight", "title": "Toleranstan büyük sapma kalır: değişmez", "shape": polygon(dent), "tolerance": 0.01,
         "expect": {"changed": False, "vertices": [5, 5], "area": [num(ring_area(dent)), num(ring_area(dent))], "deviation": 0, "after": None}},
        {"id": "path-z", "title": "Kotlu yol: kalan köşeler Z'leriyle", "shape": zpolyline(zig, [1, 2, 3, 4]), "tolerance": 0.05,
         "expect": {"changed": True, "vertices": [4, 3], "area": None, "deviation": num(dev_z),
                    "after": zpts(kept_z, [{zig[0]: 1, zig[2]: 3, zig[3]: 4}[p] for p in kept_z])}},
    ]


# ── Koordinat sistemine dönüştür ───────────────────────────────────────

SAGITTA = 0.001


def registry():
    return {s["srid"]: s for s in json.loads(REGISTRY.read_text())["systems"]}


def chords(c, r, a0, sweep):
    """An arc's chord ends after its start: n equal steps, n the least whole number with each chord within 1 mm."""
    step = 2 * math.acos(1 - SAGITTA / r)
    n = max(1, math.ceil(abs(sweep) / step))
    return [(c[0] + r * math.cos(a0 + sweep * k / n), c[1] + r * math.sin(a0 + sweep * k / n)) for k in range(1, n + 1)], n


def build_reprojections():
    reg = registry()
    out = []

    def case(cid, title, shape, src, dst, pts, chorded, zs=None):
        """`zs`: the vertices' Zs, which go through as they are (a change of height datum is plan/geometri.md GM-32's)."""
        t, _, _ = crs_transformer(reg[src], reg[dst])
        moved = [t.transform(float(x), float(y)) for x, y in pts]
        points = [{"x": x, "y": y} for x, y in moved]
        if zs is not None:
            points = [{**p, "z": num(z)} for p, z in zip(points, zs, strict=True)]
        out.append({"id": cid, "title": title, "shape": shape, "from": crs_system(reg[src]), "to": crs_system(reg[dst]),
                    "expect": {"points": points, "chorded": chorded}})

    # TUREF / TM30 → TUREF / TM33 (one datum: the projections alone).
    sq = [(F(470000), F(4420000)), (F(470100), F(4420000)), (F(470100), F(4420100)), (F(470000), F(4420100))]
    case("tm-zone", "TM30'dan TM33'e: köşeler tek tek", {"kind": "polygon", "pts": [jp(p) for p in sq]}, 5254, 5255, sq, 0)
    # WGS 84 latitude and longitude → TUREF / TM30 (EPSG's TUREF to WGS 84 (1)).
    lonlat = [(F("29.5"), F("39.75"))]
    case("geographic", "WGS 84 enlem ve boylamından TUREF / TM30'a", {"kind": "point", "p": jp(lonlat[0])}, 4326, 5254, lonlat, 0)
    # A circle in ED50 / TM30 → TUREF / TM30: its two half circles as chords within 1 mm.
    c, r = (480000.0, 4400000.0), 20.0
    half1, n1 = chords(c, r, 0.0, math.pi)
    half2, n2 = chords(c, r, math.pi, math.pi)
    ring = [(c[0] + r, c[1])] + half1 + half2[:-1]
    case("circle-datum", "ED50 / TM30'daki daire TUREF / TM30'a: iki yarım daire 1 mm içinde doğru parçaları",
         {"kind": "circle", "c": {"x": c[0], "y": c[1]}, "r": r}, 2320, 5254, ring, 2)
    check(len(ring) == n1 + n2, "dairenin köşeleri")
    # Zs (docs/adr/9407 §3): each vertex keeps its own; a circle's chords stand in its plane.
    road, rz = sq[:3], [F("900.5"), F("905.25"), 910]
    case("tm-zone-z", "Kotlu yol TM30'dan TM33'e: Z'ler olduğu gibi", zpolyline(road, rz), 5254, 5255, road, 0, rz)
    case("circle-datum-z", "Düzlemi kotlu daire: her doğru parçası ucu düzlemin Z'sinde",
         {"kind": "circle", "c": {"x": c[0], "y": c[1]}, "r": r, "z": 12.5}, 2320, 5254, ring, 2, [F("12.5")] * len(ring))
    return out


def build_reproject_refusals():
    reg = registry()
    t, _, _ = crs_transformer(reg[4326], reg[5254])
    x, y = t.transform(29.0, 95.0)
    check(not (math.isfinite(x) and math.isfinite(y)), "PROJ 95° enlemi dönüştürmemeli")
    return [
        {"id": "outside", "title": "Enlemi 90°'yi aşan köşe dönüştürülemez (PROJ da dönüştürmez)", "shape": {"kind": "point", "p": {"x": 29.0, "y": 95.0}},
         "from": crs_system(reg[4326]), "to": crs_system(reg[5254]), "expect": {"error": "outside"}},
    ]


# ── Alan oranıyla paylaştır ────────────────────────────────────────────

APPORTION = [("1000", 0.25), ("10.5", 0.25), ("7", 1 / 3), ("-3.10", 0.5), ("12,5", 0.4), ("abc", 0.5), ("0.125", 0.5), ("1", 1.0),
             ("999999999999999999.99", 0.1), ("2", 0.0)]


def apportion(value, share):
    t = value.strip().replace(",", ".")
    body = t.lstrip("+-")
    if not body or body.count(".") > 1 or not all(ch.isdigit() or ch == "." for ch in body) or body == ".":
        return None
    scale = len(body.split(".")[1]) if "." in body else 0
    exact = F(t) * F(share)
    q = round(exact * 10 ** (scale + 2))
    sign = "-" if q < 0 else ""
    digits = str(abs(q)).rjust(scale + 3, "0")
    s = scale + 2
    return f"{sign}{digits[:-s]}.{digits[-s:]}" if s else f"{sign}{digits}"


def build_core():
    return {
        "format": "kentos.geoprocess-cases",
        "version": 1,
        "source": SOURCE,
        "tolerance": {"area": 1e-6, "length": 1e-6, "point": 1e-6},
        "buffer": build_buffers(),
        "clip": build_clips(),
        "overlay": build_overlays(),
        "dissolve": build_dissolves(),
        "validity": build_validity(),
        "repair": build_repairs(),
        "simplify": build_simplify(),
        "reproject": build_reprojections() + build_reproject_refusals(),
        "apportion": [{"value": v, "share": s, "expect": apportion(v, s)} for v, s in APPORTION],
    }


# ── The processing cases' drawing (fixtures/processing/v1/geometry.kcad) ─────────────────────

def style(color, weight=0.25, **more):
    return {"color": color, "lineType": "continuous", "lineWeight": weight, **more}


def layer(i, name, st, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": locked, "expanded": True, "style": st, "children": []}


LAYERS = [
    layer("cizim", "Çizim", style("fg")),
    layer("parsel", "Parsel", style("#E5484D", 0.35, fill="#E5484D1F")),
    layer("imar", "İmar adaları", style("#3E63DD", 0.25, fill="#3E63DD1F")),
    layer("yol", "Yol", style("fg", 0.5)),
    layer("agac", "Ağaç", style("#30A46C", point={"symbol": "ring", "size": 6})),
    layer("hatali", "Hatalı", style("#FFC53D")),
    layer("sinir", "Sınır", style("#8C9AAA")),
    layer("eski", "Eski pafta (ED50)", style("#AD7F58")),
]


def ent(i, kind, layer_id, attrs, **geom):
    return {"kind": kind, "id": i, "layerId": layer_id, "attrs": attrs, **geom}


def pts(points):
    return [jp(p) for p in points]


# ED50 / TM30 coordinates of the old sheet's objects (not of the drawing's origin).
OLD_SQUARE = [(F(470000), F(4420000)), (F(470100), F(4420000)), (F(470100), F(4420100)), (F(470000), F(4420100))]
OLD_WELL = ((470200.0, 4420200.0), 10.0)

ENTITIES = [
    ent(1, "polygon", "parsel", {"Ada": "101", "Parsel": "1", "Değer": "1000.00", "Tür": "Konut"}, pts=pts(rect(0, 0, 20, 30))),
    ent(2, "polygon", "parsel", {"Ada": "101", "Parsel": "2", "Değer": "1500", "Tür": "Konut"}, pts=pts(rect(20, 0, 45, 30))),
    ent(3, "polygon", "parsel", {"Ada": "101", "Parsel": "3", "Değer": "bilinmiyor", "Tür": "Ticaret"}, pts=pts(rect(45, 0, 60, 30))),
    ent(4, "polygon", "parsel", {"Ada": "102", "Parsel": "4", "Değer": "800,5", "Tür": "Konut"}, pts=pts(rect(0, 40, 30, 60))),
    ent(5, "polygon", "imar", {"Ada": "Y1", "Kullanım": "Yol"}, pts=pts(rect(10, 10, 50, 20))),
    ent(6, "polygon", "imar", {"Ada": "Y2", "Kullanım": "Park"}, pts=pts(rect(25, 45, 35, 70))),
    ent(7, "line", "yol", {"Ad": "Cumhuriyet Caddesi"}, a=jp(P(-10, -5)), b=jp(P(70, -5))),
    ent(8, "polyline", "yol", {"Ad": "Okul Sokağı"}, pts=pts([P(5, -10), P(5, 35), P(65, 35)])),
    ent(9, "point", "agac", {"Tür": "Çam", "Yarıçap": "1,5"}, p=jp(P(5, 25)), z=1203.5),
    ent(10, "point", "agac", {"Tür": "Meşe", "Yarıçap": "geniş"}, p=jp(P(30, 5))),
    ent(11, "point", "agac", {"Tür": "Çınar", "Yarıçap": "3"}, p=jp(P(100, 100))),
    ent(12, "polygon", "hatali", {"Ad": "Papyon"}, pts=pts(bow_at(70))),
    ent(13, "polygon", "hatali", {"Ad": "Yinelenen köşe"}, pts=pts([P(85, 0), P(95, 0), P(95, 0), P(95, 10), P(85, 10)])),
    ent(14, "polygon", "hatali", {"Ad": "Taşan delik"}, pts=pts(rect(100, 0, 110, 10)), holes=[{"pts": pts([P(108, 2), P(112, 2), P(112, 6), P(108, 6)])}]),
    ent(15, "polyline", "hatali", {"Ad": "Yinelenen çizgi"}, pts=pts([P(70, 20), P(75, 20), P(75, 20), P(80, 20)])),
    ent(16, "polyline", "hatali", {"Ad": "Kendini kesen"}, pts=pts([P(85, 20), P(95, 20), P(95, 30), P(90, 15)])),
    ent(17, "polygon", "hatali", {"Ad": "Geçerli"}, pts=pts(rect(120, 0, 130, 10))),
    ent(18, "polygon", "sinir", {"Ad": "Çentikli"}, pts=pts([P(0, 100), P(5, F("100.02")), P(10, 100), P(10, 110), P(0, 110)])),
    ent(19, "polyline", "sinir", {"Ad": "Kırıklı"}, pts=pts([P(20, 100), P(25, F("100.01")), P(30, 100), P(35, 105)])),
    ent(20, "polygon", "eski", {"Ad": "Eski parsel"}, pts=[jp(p) for p in OLD_SQUARE]),
    ent(21, "circle", "eski", {"Ad": "Eski kuyu"}, c={"x": OLD_WELL[0][0], "y": OLD_WELL[0][1]}, r=OLD_WELL[1]),
]

DOCUMENT = {
    "format": "kentos.document",
    "version": 1,
    "name": "İşlem durumları: geometri işlemleri",
    "settings": {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad", "plotScale": 1000,
                 "workspace": "gis", "drawingFont": "barlow"},
    "origin": {"x": E, "y": N},
    "layers": LAYERS,
    "activeLayer": "cizim",
    "entities": ENTITIES,
    "styles": {"items": [], "categories": []},
}


# ── The drawing with Zs (fixtures/processing/v1/geometry-z.kcad; docs/adr/9407 §3, §4) ─────────
# Parcels without Zs cut and meet objects with them: a road, an area whose cut stands on its own edges, one a parcel's
# corner stands inside (its result joins vertices with Zs and without and is written without), two areas of one
# block sharing an edge, a point with a Z and one without, a kinked boundary, a bow tie, an old road in ED50 and a road
# that already mixes (old data: its result is left as it comes, docs/adr/9407 decision 12).

Z_ROAD, Z_ROAD_Z = [P(-5, 15), P(10, 15), P(65, 15)], [100, 115, 126]
Z_UP, Z_UP_Z = rect(40, 5, 50, 25), [10, 20, 30, 20]
Z_OVER, Z_OVER_Z = rect(40, 25, 50, 35), [1, 2, 3, 4]
Z_BLOCK = [(rect(80, 0, 90, 10), [1, 2, 3, 4]), (rect(90, 0, 100, 10), [7, 5, 6, 8])]
Z_ZIG, Z_ZIG_Z = [P(20, 100), P(25, F("100.01")), P(30, 100), P(35, 105)], [1, 2, 3, 4]
Z_BOW, Z_BOW_Z = bow_at(110), [0, 10, 0, 10]
# A vertical edge at (140, 0): two vertices at one place at 0 and 3, no repeat (plan/geometri.md GM-46).
Z_RISE, Z_RISE_Z = [P(130, 0), P(140, 0), P(140, 0), P(140, 10), P(130, 10)], [0, 0, 3, 3, 0]
Z_OLD, Z_OLD_Z = OLD_SQUARE[:3], [F("900.5"), F("905.25"), 910]
Z_MIXED, Z_MIXED_Z = [P(-5, 20), P(10, 20), P(30, 20)], [100, None, 120]  # already mixed: old data (ADR 9407 decision 12)

Z_ENTITIES = [
    ent(1, "polygon", "parsel", {"Parsel": "1"}, pts=pts(rect(0, 0, 20, 30))),
    ent(2, "polygon", "parsel", {"Parsel": "2"}, pts=pts(rect(20, 0, 45, 30))),
    ent(3, "polyline", "kotlu", {"Ad": "Kotlu yol"}, pts=zpts(Z_ROAD, Z_ROAD_Z)),
    ent(4, "polygon", "kotlu", {"Ad": "Kesimi kenarında"}, pts=zpts(Z_UP, Z_UP_Z)),
    ent(5, "polygon", "kotlu", {"Ad": "Parsel köşesi içinde"}, pts=zpts(Z_OVER, Z_OVER_Z)),
    ent(6, "polygon", "ada", {"Ada": "A"}, pts=zpts(*Z_BLOCK[0])),
    ent(7, "polygon", "ada", {"Ada": "A"}, pts=zpts(*Z_BLOCK[1])),
    ent(8, "point", "ada", {"Ada": "B"}, p=jpz(P(70, 0), 5)),
    ent(9, "point", "ada", {"Ada": "B"}, p=jp(P(75, 0))),
    ent(10, "polyline", "sinir", {"Ad": "Kotlu kırık"}, pts=zpts(Z_ZIG, Z_ZIG_Z)),
    ent(11, "polygon", "hatali", {"Ad": "Kotlu papyon"}, pts=zpts(Z_BOW, Z_BOW_Z)),
    ent(12, "polyline", "eski", {"Ad": "Eski yol"}, pts=zpts(Z_OLD, Z_OLD_Z)),
    ent(13, "polyline", "karisik", {"Ad": "Eksik kotlu yol"}, pts=zpts(Z_MIXED, Z_MIXED_Z)),
    ent(14, "polygon", "hatali", {"Ad": "Düşey kenarlı"}, pts=zpts(Z_RISE, Z_RISE_Z)),
]

Z_DOCUMENT = {
    **DOCUMENT,
    "name": "İşlem durumları: kotlu nesneler",
    "layers": [layer("cizim", "Çizim", style("fg")), layer("parsel", "Parsel", style("#E5484D", 0.35, fill="#E5484D1F")),
               layer("kotlu", "Kotlu", style("#3E63DD", 0.25, fill="#3E63DD1F")), layer("ada", "Kotlu ada", style("#30A46C", 0.25, fill="#30A46C1F")),
               layer("sinir", "Sınır", style("#8C9AAA")), layer("hatali", "Hatalı", style("#FFC53D")),
               layer("eski", "Eski pafta (ED50)", style("#AD7F58")), layer("karisik", "Eksik kotlu", style("#E93D82"))],
    "entities": Z_ENTITIES,
}


# Topolojiyi kurallarla denetle's drawing (docs/adr/1980): the parcels of cad.topology.check's cases, the rules on them.
TOPO_PARCELS = [
    [(0, 0), (10, 0), (10, 10), (0, 10)],
    [(8, 2), (18, 2), (18, 8), (8, 8)],
    [(20, 0), (30, 0), (30, 10), (20, 10)],
    [(29, 0), (40, 0), (40, 10), (29, 10)],
    [(50, 0), (60, 0), (60, 10), (50.5, 10), (50, 10)],
]
TOPO_SHORT = 1.0
TOPO_UIDS = [f"0192f5c0-2200-7000-8000-{k:012x}" for k in range(1, len(TOPO_PARCELS) + 1)]
TOPO_DOCUMENT = {
    "format": "kentos.document",
    "version": 2,
    "name": "İşlem durumları: topoloji kuralları",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad", "plotScale": 1000,
                 "workspace": "hybrid", "drawingFont": "barlow",
                 "topology": {"tolerance": 0.001, "rules": [{"id": "r1", "kind": "mustNotOverlap", "layer": "parsel"},
                                                            {"id": "r2", "kind": "mustNotHaveShortEdges", "layer": "parsel",
                                                             "value": TOPO_SHORT}]}},
    "origin": {"x": E, "y": N},
    "layers": [{"id": "parsel", "name": "Parsel", "type": "layer", "visible": True, "locked": False, "expanded": True,
                "style": {"color": "#E5484D", "lineType": "continuous", "lineWeight": 0.35}, "children": []}],
    "activeLayer": "parsel",
    "entities": [{"kind": "polygon", "id": k + 1, "layerId": "parsel", "attrs": {}, "pts": [{"x": E + x, "y": N + y} for x, y in pts]}
                 for k, pts in enumerate(TOPO_PARCELS)],
    # The v2 form (docs/adr/2200): the objects' lasting ids are the ones written here, so the error layer's fields and
    # the findings' keys are known.
    "uids": TOPO_UIDS,
    "styles": {"items": [], "categories": []},
}


def finding_key(rule, uids, at, tolerance=0.001):
    """A finding's lasting key (docs/adr/0524 §1): FNV-1a over the rule, the objects' ids and the place rounded to the
    tolerance (JS round, half up), each part closed by 0xff; 16 hex digits."""
    h = 0xcbf29ce484222325
    prime, mask = 0x100000001b3, (1 << 64) - 1

    def eat(bs):
        nonlocal h
        for b in bs:
            h ^= b
            h = (h * prime) & mask
        h ^= 0xff
        h = (h * prime) & mask
    eat(rule.encode())
    for u in uids:
        eat(u.encode())
    for v in at:
        eat(int(math.floor(v / tolerance + 0.5)).to_bytes(8, "little", signed=True))
    return f"{h:016x}"


def topology_rows(rules):
    """The findings by hand, in the rules' order: an overlap of two rectangles (their boxes' meet) at its centroid with
    its area; an edge shorter than the rule's length at its middle with its length."""
    rows = []
    if "r1" in rules:
        boxes = [(min(x for x, _ in p), min(y for _, y in p), max(x for x, _ in p), max(y for _, y in p)) for p in TOPO_PARCELS[:4]]
        for i in range(len(boxes)):
            for j in range(i + 1, len(boxes)):
                x0, y0 = max(boxes[i][0], boxes[j][0]), max(boxes[i][1], boxes[j][1])
                x1, y1 = min(boxes[i][2], boxes[j][2]), min(boxes[i][3], boxes[j][3])
                if x1 > x0 and y1 > y0:
                    rows.append(["r1", "Çakışma", "Değerlendirilmedi", f"#{i + 1}, #{j + 1}", f"{E + (x0 + x1) / 2:.3f}",
                                 f"{N + (y0 + y1) / 2:.3f}", f"{(x1 - x0) * (y1 - y0):.2f} m²", ""])
    if "r2" in rules:
        for k, p in enumerate(TOPO_PARCELS):
            for a, b in zip(p, p[1:] + p[:1]):
                d = math.hypot(b[0] - a[0], b[1] - a[1])
                if d < TOPO_SHORT:
                    rows.append(["r2", "Kısa kenar", "Değerlendirilmedi", f"#{k + 1}", f"{E + (a[0] + b[0]) / 2:.3f}",
                                 f"{N + (a[1] + b[1]) / 2:.3f}", f"{d:.3f} m", ""])
    return rows


def exact_place(row):
    """A finding's place exactly, not as the table writes it: an overlap's box centre, a short edge's middle."""
    rule = row[0]
    if rule == "r1":
        i, j = (int(t[1:]) - 1 for t in row[3].split(", "))
        boxes = [(min(x for x, _ in p), min(y for _, y in p), max(x for x, _ in p), max(y for _, y in p)) for p in TOPO_PARCELS]
        x0, y0 = max(boxes[i][0], boxes[j][0]), max(boxes[i][1], boxes[j][1])
        x1, y1 = min(boxes[i][2], boxes[j][2]), min(boxes[i][3], boxes[j][3])
        return (E + (x0 + x1) / 2, N + (y0 + y1) / 2)
    k = int(row[3][1:]) - 1
    p = TOPO_PARCELS[k]
    for a, b in zip(p, p[1:] + p[:1]):
        if math.hypot(b[0] - a[0], b[1] - a[1]) < TOPO_SHORT:
            return (E + (a[0] + b[0]) / 2, N + (a[1] + b[1]) / 2)
    raise AssertionError(row)


def topology_case(cid, title, values, rules):
    rows = topology_rows(rules)
    ids = sorted({int(t[1:]) for r in rows for t in r[3].split(", ")})
    said = f"{len(rules)} kural {len(TOPO_PARCELS)} nesnede {len(rows)} bulgu verdi ({len(rows)} değerlendirilmedi); bulgulu nesneler seçildi."
    return {"id": cid, "title": title, "document": "topology.kcad", "run": {"tool": "topology.check"}, "values": values,
            "expect": ok(said, None, [], [], outputs={"count": len(rows), "open": len(rows), "objects": ids,
                                                     "findings": {"columns": ["Kural", "Sorun", "Durum", "Nesneler", "Doğu",
                                                                              "Kuzey", "Ölçü", "Gerekçe"], "rows": rows}},
                         selection=ids)}


def layer_id(name):
    """A new layer's id as the runner makes it: “islem-” and the name folded, lower case, other characters as “-”."""
    fold = str.maketrans("çğıöşüÇĞİÖŞÜâîû", "cgiosuCGIOSUaiu")
    out, dash = "", False
    for ch in name.translate(fold).lower():
        if "a" <= ch <= "z" or "0" <= ch <= "9":
            out += ch
            dash = False
        elif not dash:
            out += "-"
            dash = True
    return "islem-" + out


def new_layer(name, color):
    return {"id": layer_id(name), "name": name, "style": {"color": color, "lineType": "continuous", "lineWeight": 0.25, "fill": color + "26"}}


def buffer_layer(rings=False):
    """Tampon's new layer: its own values are numbers there (docs/adr/1070), Halka only when it draws rings."""
    layer = new_layer("Tampon", "#0090FF")
    layer["fields"] = [{"name": "Uzaklık", "kind": "decimal", "unit": "m"}]
    if rings:
        layer["fields"].append({"name": "Halka", "kind": "integer", "min": "1"})
    return layer


def shape(kind, layer_name, attrs, parts=1, holes=0, area=None, length=None, points=None, vertices=None, corners=None):
    """`vertices` in order, `corners` in no order (an overlay's ring starts where it starts), each with its Z when it
    has one."""
    out = {"kind": kind, "layerId": layer_id(layer_name), "attrs": attrs, "parts": parts, "holes": holes}
    if area is not None:
        out["area"] = num(area)
    if length is not None:
        out["length"] = num(length)
    if points is not None:
        out["points"] = [jp(p) for p in points]
    if vertices is not None:
        out["vertices"] = vertices
    if corners is not None:
        out["corners"] = corners
    return out


ATTRS = {e["id"]: e["attrs"] for e in ENTITIES}
LAY = lambda i: {"scope": "layer", "layerId": i}  # noqa: E731


def proc_case(cid, title, tool, values, expect, selection=None, document="geometry.kcad"):
    out = {"id": cid, "title": title, "document": document, "run": {"tool": tool}, "values": values, "expect": expect}
    if selection is not None:
        out["selection"] = selection
    return out


def ok(summary, undo, layers, shapes, log=(), outputs=None, selection=None):
    out = {"status": "ok", "summary": summary, "undo": undo, "layers": layers, "addedShapes": shapes}
    if log:
        out["log"] = [{"level": "warn", "text": t} for t in log]
    if outputs is not None:
        out["outputs"] = outputs
    if selection is not None:
        out["selection"] = selection
    return out


def share_text(value, area, whole):
    """Alan oranıyla paylaştır's text: the share as the core computes it (the piece's area over the whole's, doubles)."""
    return apportion(value, float(area) / float(whole))


HEIGHTS = "1 nesnenin kotları sonuca taşınmadı."
UNMIXED = "1 sonuç Z'siz yazıldı: Z'li ve Z'siz köşeleri birleşiyordu."


def build_processing_z():
    """The tools on the drawing with Zs: a kept vertex keeps its Z, one on an edge takes the edge's there (the core
    cases' rule); a result that joins vertices with Zs and vertices without is written without them and said."""
    zc = lambda name, values, expect, tool, title: proc_case(name, title, tool, values, expect, document="geometry-z.kcad")  # noqa: E731
    a = {e["id"]: e["attrs"] for e in Z_ENTITIES}
    road = lambda x: (P(x, 15), z_on(Z_ROAD[0], Z_ROAD_Z[0], Z_ROAD[1], Z_ROAD_Z[1], P(x, 15)) if x <= 10  # noqa: E731
                      else z_on(Z_ROAD[1], Z_ROAD_Z[1], Z_ROAD[2], Z_ROAD_Z[2], P(x, 15)))
    up = lambda i, p: (p, z_on(Z_UP[i], Z_UP_Z[i], Z_UP[(i + 1) % 4], Z_UP_Z[(i + 1) % 4], p))  # noqa: E731
    up_kept = corners([(P(40, 5), 10), up(0, P(45, 5)), up(2, P(45, 25)), (P(40, 25), 20)])
    over_plane = corners([P(40, 25), P(45, 25), P(45, 30), P(40, 30)])
    kesim = new_layer("Kırpılan", "#30A46C")
    meet = new_layer("Kesişim", "#F76B15")
    zig_kept, zig_dev = dp(Z_ZIG, F(5, 100), False)
    zig_z = dict(zip(Z_ZIG, Z_ZIG_Z))
    reg = registry()
    t, _, _ = crs_transformer(reg[2320], reg[5254])
    old_moved = [{"x": x, "y": y, "z": num(z)} for (x, y), z in
                 zip((t.transform(float(px), float(py)) for px, py in Z_OLD), Z_OLD_Z, strict=True)]
    bow = lambda q, r, p: (p, z_on(Z_BOW[q], Z_BOW_Z[q], Z_BOW[r], Z_BOW_Z[r], p))  # noqa: E731
    return [
        zc("clip-z", {"input": LAY("kotlu"), "cut": LAY("parsel")},
           ok("3 nesne kırpılarak yazıldı.", "Kırp", [kesim],
              [shape("polyline", "Kırpılan", a[3], length=45, corners=corners([road(0), (P(10, 15), 115), road(45)])),
               shape("polygon", "Kırpılan", a[4], area=100, corners=up_kept),
               shape("polygon", "Kırpılan", a[5], area=25, corners=over_plane)], [UNMIXED], {"count": 3}),
           "geometry.clip", "Kırp, kotlu nesneler Z'siz parsellerle: kesim kenarın Z'sinde; parsel köşesi içine düşen alan Z'siz yazılır"),
        zc("clip-mixed", {"input": LAY("karisik"), "cut": LAY("parsel")},
           ok("1 nesne kırpılarak yazıldı.", "Kırp", [kesim],
              [shape("polyline", "Kırpılan", a[13], length=30, corners=corners([(P(0, 20), None), (P(10, 20), None), (P(30, 20), 120)]))],
              [], {"count": 1}),
           "geometry.clip", "Kırp, zaten eksik kotlu yol: sonucu olduğu gibi karışık, Z'si eksik köşenin yanındaki kesim Z'siz (eski veri)"),
        zc("intersection-z", {"input": LAY("kotlu"), "overlay": LAY("parsel"), "prefix": ""},
           ok("4 kesişim parçası yazıldı.", "Kesişim", [meet],
              [shape("polyline", "Kesişim", {**a[3], **a[1]}, length=20, corners=corners([road(0), (P(10, 15), 115), road(20)])),
               shape("polyline", "Kesişim", {**a[3], **a[2]}, length=25, corners=corners([road(20), road(45)])),
               shape("polygon", "Kesişim", {**a[4], **a[2]}, area=100, corners=up_kept),
               shape("polygon", "Kesişim", {**a[5], **a[2]}, area=25, corners=over_plane)], [UNMIXED], {"count": 4}),
           "geometry.intersection", "Kesişim, kotlu nesneler Z'siz parsellerle: parçalar Z'leriyle; karışan parça Z'siz"),
        zc("dissolve-z", {"input": LAY("ada"), "group": "Ada"},
           ok("4 nesne 2 grupta birleştirildi; 2 nesne yazıldı.", "Gruplayarak birleştir", [new_layer("Birleştirilen", "#6E56CF")],
              [shape("polygon", "Birleştirilen", {"Ada": "A", "Nesne sayısı": "2"}, area=200,
                     corners=corners([(P(80, 0), 1), (P(90, 0), 2), (P(100, 0), 5), (P(100, 10), 6), (P(90, 10), 3), (P(80, 10), 4)])),
               shape("point", "Birleştirilen", {"Ada": "B", "Nesne sayısı": "2"}, parts=2, points=[P(70, 0), P(75, 0)],
                     corners=corners([P(70, 0), P(75, 0)]))], [UNMIXED], {"count": 2}),
           "geometry.dissolve", "Gruplayarak birleştir: kotlu ada Z'leriyle, ortak köşede ilk nesneninki; kotlu ve kotsuz nokta Z'siz"),
        zc("simplify-z", {"input": LAY("sinir"), "tolerance": 0.05},
           ok(f"1 nesne yazıldı; 1 nesnede 1 köşe atıldı, en büyük sapma {float(zig_dev):.3f} m.", "Sadeleştir",
              [new_layer("Sadeleştirilen", "#AD7F58")],
              [shape("polyline", "Sadeleştirilen", a[10], length=sum(d_pt(p, q) for p, q in zip(zig_kept, zig_kept[1:])),
                     vertices=zpts(zig_kept, [zig_z[p] for p in zig_kept]))],
              [], {"count": 1, "report": {"columns": ["Nesne", "Köşe (önce)", "Köşe (sonra)", "Alan değişimi (m²)", "Alan değişimi (%)",
                                                       "En büyük sapma (m)"], "rows": [["#10", "4", "3", "", "", f"{float(zig_dev):.3f}"]]}}),
           "geometry.simplify", "Sadeleştir, kotlu kırık: kalan köşeler Z'leriyle"),
        zc("repair-z", {"input": LAY("hatali")},
           ok("2 nesne yazıldı; 1 nesne onarıldı.", "Onar", [new_layer("Onarılan", "#12A594")],
              [shape("polygon", "Onarılan", a[11], parts=2, area=50,
                     corners=corners([(Z_BOW[0], 0), bow(0, 1, P(115, 5)), (Z_BOW[3], 10), (Z_BOW[2], 0), (Z_BOW[1], 10), bow(2, 3, P(115, 5))])),
               shape("polygon", "Onarılan", a[14], area=100, corners=corners(list(zip(Z_RISE, Z_RISE_Z))))],
              [], {"count": 1, "report": {"columns": ["Nesne", "Önce", "Sonra", "Değişiklik"],
                                          "rows": [["#11", "1 parça, 0 delik, 0.00 m²", "2 parça, 0 delik, 50.00 m²", "Kendini kesen halka"]]}}),
           "geometry.repair", "Onar, kotlu papyon: üçgenler Z'leriyle, kesişme kenarların Z'sinde; düşey kenarlı alan iki Z'siyle olduğu gibi"),
        zc("validity-z", {"input": LAY("hatali")},
           {"status": "ok", "summary": "2 nesneden 1 nesnede 1 sorun bulundu; sorunlu nesneler seçildi.", "undo": None, "layers": [],
            "addedShapes": [], "selection": [11],
            "outputs": {"count": 1, "invalid": [11], "problems": {"columns": ["Nesne", "Katman", "Sorun", "Doğu", "Kuzey"],
                                                                 "rows": [["#11", "Hatalı", "Kendini kesen halka",
                                                                           f"{float(P(115, 5)[0]):.3f}", f"{float(P(115, 5)[1]):.3f}"]]}}},
           "geometry.validity", "Geçerliliği denetle, kotlu: papyon kendini keser; düşey kenar yinelenen köşe değildir"),
        # The road's Zs by the heights' rule (docs/adr/9407 decision 32): ED50 to TUREF shifts the datum, and neither the
        # objects' heights nor the project's are said.
        zc("reproject-z", {"input": LAY("eski"), "source": "2320"},
           {"status": "error", "message": f"1 nesnenin Z'si var ve datum değişiyor; {NEITHER_SAID} ya da Z'leri bırakın "
                                          f"({ZS_DROP}). Z'ler bir varsayımla taşınmaz."},
           "geometry.reproject", "Koordinat sistemine dönüştür, kotlu eski yol, kotlar söylenmemiş: datum değişiyor, araç "
                                 "Z'leri sormak için durur"),
        zc("reproject-z-drop", {"input": LAY("eski"), "source": "2320", "z": "drop"},
           ok("1 nesne dönüştürüldü: EPSG:2320 → EPSG:5254.", "Koordinat sistemine dönüştür", [new_layer("Dönüştürülen", "#AB4ABA")],
              [shape("polyline", "Dönüştürülen", a[12], vertices=[{"x": v["x"], "y": v["y"]} for v in old_moved])],
              [f"1 nesnenin Z'leri bırakılır ({ZS_DROP}); nesneler Z'siz yazılır."], {"count": 1}),
           "geometry.reproject", "Koordinat sistemine dönüştür, Z'ler › Bırakılsın: köşeler PROJ'la, yol Z'siz ve söylenerek"),
        zc("reproject-z-geoid-unsaid", {"input": LAY("eski"), "source": "2320", "z": "geoid"},
           {"status": "error", "message": f"Z'ler çevrilemiyor: {NEITHER_SAID} ya da Z'leri bırakın ({ZS_DROP})."},
           "geometry.reproject", "Koordinat sistemine dönüştür, Z'ler › Çevrilsin, kotlar söylenmemiş: çevrilemez, varsayım yok"),
    ]


# The rule's words as the tool says them (docs/adr/9407 decision 32): its choices by their names.
ZS_DROP = "Z'ler › Bırakılsın"
NEITHER_SAID = ("ne nesnelerin Z'lerinin ne de projenin kotlarının ne olduğu söylenmedi. Projenin kotlarını Proje ayarları "
                "› Kotlar ve epok'ta, nesnelerinkini “Nesnelerin kotları” ile söyleyin")
# The drawing with Zs whose project says its heights: Antalya height by the synthetic TG geoid (fixtures/geoid/v1/tg.gtx,
# geoid_cases.py).
Z_HEIGHTS_DOCUMENT = {**Z_DOCUMENT, "name": "İşlem durumları: kotlu nesneler, projenin kotları",
                      "settings": {**DOCUMENT["settings"], "heights": G.PROJECT_HEIGHTS}}
HEIGHTS_TITLE = "ortometrik, Antalya height (EPSG:5775), geoit TG-20 (sentetik)"


def through_tg(points, zs):
    """ED50 / TM30's ellipsoidal heights into the project's Antalya heights: PROJ's pipeline of the transformation's
    record (the 3D Helmert in Earth-centred coordinates, `vgridshift` with the TG grid under its SHA-256 name), checked
    a second way (PROJ's 3D operation, the script's own bilinear N, H = h − N) within 1e-6 m."""
    pipeline = Transformer.from_pipeline(G.record(2320, 5254, False, None, G.TG, None)["pipeline"])
    t3 = cv.proj_3d(2320, 5254)
    out = []
    for (x, y), z in zip(points, zs, strict=True):
        px, py, pz = pipeline.transform(float(x), float(y), float(z))
        ox, oy, oh = t3(float(x), float(y), float(z))
        lon, lat = G.geographic(5254, ox, oy)
        oh -= G.own_n("tg.gtx", lon, lat)
        assert abs(ox - px) < 1e-6 and abs(oy - py) < 1e-6 and abs(oh - pz) < 1e-6, (ox - px, oy - py, oh - pz)
        out.append({"x": px, "y": py, "z": pz})
    return out


def build_reproject_heights():
    """Koordinat sistemine dönüştür on the drawing whose project says its heights (docs/adr/9407 decision 32): the
    objects' heights unsaid asks; said as the project's, the Zs pass; ellipsoidal, the run asks, and turned, the road's
    points and heights go PROJ's 3D way through the geoid."""
    zc = lambda name, values, expect, title: proc_case(name, title, "geometry.reproject", values, expect,  # noqa: E731
                                                       document="geometry-z-kot.kcad")
    a = {e["id"]: e["attrs"] for e in Z_ENTITIES}
    reg = registry()
    t, _, _ = crs_transformer(reg[2320], reg[5254])
    kept = [{"x": x, "y": y, "z": num(z)} for (x, y), z in
            zip((t.transform(float(px), float(py)) for px, py in Z_OLD), Z_OLD_Z, strict=True)]
    layer = [new_layer("Dönüştürülen", "#AB4ABA")]
    done = "1 nesne dönüştürüldü: EPSG:2320 → EPSG:5254."
    undo = "Koordinat sistemine dönüştür"
    old = {"input": LAY("eski"), "source": "2320"}
    return [
        zc("reproject-z-unsaid", old,
           {"status": "error", "message": "1 nesnenin Z'si var ve datum değişiyor; nesnelerin Z'lerinin ne olduğu "
                                          f"söylenmedi (projenin kotları: {HEIGHTS_TITLE}). Z'lerin ne olduğunu söyleyin "
                                          "(“Nesnelerin kotları”; projeninkiyle aynıysa olduğu gibi geçer, değilse çevrilir) "
                                          f"ya da Z'leri bırakın ({ZS_DROP}). Z'ler bir varsayımla taşınmaz."},
           "Koordinat sistemine dönüştür, projenin kotları söylenmiş, nesnelerinki söylenmemiş: araç projenin kotlarını "
           "anarak durur"),
        zc("reproject-z-same", {**old, "heights": "project"},
           ok(done, undo, layer, [shape("polyline", "Dönüştürülen", a[12], vertices=kept)], [], {"count": 1}) | {
               "log": [{"level": "info", "text": "1 nesnenin Z'si olduğu gibi kaldı: düşey datum değişmiyor."}]},
           "Koordinat sistemine dönüştür, nesnelerin kotları projeninkiyle aynı: datum değişse de Z'ler olduğu gibi"),
        zc("reproject-z-asks", {**old, "heights": "ellipsoidal"},
           {"status": "error", "message": "1 nesnenin Z'si var ve Z'lerin düşey datumu değişiyor: elipsoit yüksekliği → "
                                          f"{HEIGHTS_TITLE}. Z'ler sessizce taşınmaz: çevrilsin (Z'ler › Çevrilsin; "
                                          "ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla) ya da "
                                          f"bırakılsın ({ZS_DROP})."},
           "Koordinat sistemine dönüştür, elipsoit yükseklikleri, Z'ler › Sorulsun: düşey datum değişiyor, araç durur"),
        zc("reproject-z-geoid", {**old, "heights": "ellipsoidal", "z": "geoid"},
           ok(done, undo, layer, [shape("polyline", "Dönüştürülen", a[12], vertices=through_tg(Z_OLD, Z_OLD_Z))], [],
              {"count": 1}) | {
               "log": [{"level": "info", "text": "1 nesnenin Z'si çevrildi: ortometrik kot geoit modeliyle, elipsoit "
                                                 "yüksekliği datum kaymasıyla."}]},
           "Koordinat sistemine dönüştür, elipsoit yükseklikleri, Z'ler › Çevrilsin: datum kaymasıyla TUREF'in "
           "elipsoidine, TG-20 geoidiyle Antalya kotuna; köşeler PROJ'un 3B yoluyla"),
    ]


def build_processing():
    a = ATTRS
    buf, rings = "#0090FF", "Tampon"
    cases = [
        proc_case("buffer-points", "Tampon, noktalar 2 m: üç daire, π d²; kotlu nokta söylenir", "geometry.buffer",
                  {"input": LAY("agac"), "distance": 2},
                  ok("3 nesnenin tamponu yazıldı (3 alan).", "Tampon", [buffer_layer()],
                     [shape("polygon", "Tampon", {**a[i], "Uzaklık": "2"}, area=4 * PI) for i in (9, 10, 11)], [HEIGHTS], {"count": 3})),
        proc_case("buffer-rings", "Tampon, iki halka, birleştirerek: halka başına tek alan, “Uzaklık” ve “Halka”", "geometry.buffer",
                  {"input": LAY("agac"), "distance": 2, "rings": 2, "dissolve": True},
                  ok("3 nesnenin tamponu birleştirilerek yazıldı (2 alan).", "Tampon", [buffer_layer(True)],
                     [shape("polygon", "Tampon", {"Uzaklık": "2", "Halka": "1"}, parts=3, area=12 * PI),
                      shape("polygon", "Tampon", {"Uzaklık": "4", "Halka": "2"}, parts=3, holes=3, area=36 * PI)], [HEIGHTS], {"count": 2})),
        proc_case("buffer-inward", "Tampon, eksi uzaklık: parseller 1 m içe küçülür", "geometry.buffer",
                  {"input": LAY("parsel"), "distance": -1},
                  ok("4 nesnenin tamponu yazıldı (4 alan).", "Tampon", [buffer_layer()],
                     [shape("polygon", "Tampon", {**a[i], "Uzaklık": "-1"}, area=ar) for i, ar in ((1, 18 * 28), (2, 23 * 28), (3, 13 * 28), (4, 28 * 18))], [],
                     {"count": 4})),
        proc_case("buffer-field", "Tampon, Uzaklık alanından: virgüllü değer okunur, okunamayan söylenir", "geometry.buffer",
                  {"input": LAY("agac"), "distanceField": "Yarıçap"},
                  ok("2 nesnenin tamponu yazıldı (2 alan).", "Tampon", [buffer_layer()],
                     [shape("polygon", "Tampon", {**a[9], "Uzaklık": "1.5"}, area=PI * mp.mpf("2.25")),
                      shape("polygon", "Tampon", {**a[11], "Uzaklık": "3"}, area=9 * PI)],
                     [HEIGHTS, "1 nesnenin uzaklığı “Yarıçap” alanından sayı olarak okunamadı; alınmadı."], {"count": 2})),
        proc_case("buffer-left", "Tampon, Sol: sağa dönen sokağın solu, dönüşte çeyrek daire, uçları düz", "geometry.buffer",
                  {"input": {"scope": "selection"}, "distance": 1, "side": "left"},
                  ok("1 nesnenin tamponu yazıldı (1 alan).", "Tampon", [buffer_layer()],
                     [shape("polygon", "Tampon", {**a[8], "Uzaklık": "1"}, area=45 + 60 + PI / 4)], [], {"count": 1}), selection=[8]),
        proc_case("buffer-right", "Tampon, Sağ: sağa dönen sokağın içi, iki şeridin ortak 1 m²'si bir kez (docs/adr/0741)",
                  "geometry.buffer", {"input": {"scope": "selection"}, "distance": 1, "side": "right"},
                  ok("1 nesnenin tamponu yazıldı (1 alan).", "Tampon", [buffer_layer()],
                     [shape("polygon", "Tampon", {**a[8], "Uzaklık": "1"}, area=45 + 60 - 1)], [], {"count": 1}), selection=[8]),
        proc_case("refuse-buffer-rings", "Eksi uzaklıkla birden çok halka çizilmez", "geometry.buffer",
                  {"input": LAY("parsel"), "distance": -1, "rings": 2},
                  {"status": "invalid", "issues": [{"message": "Halkalar yalnız artı uzaklıkla çizilir; Halka sayısını 1 yapın ya da uzaklığı artı yazın."}]}),
        proc_case("clip-roads", "Kırp, yollar parsellerle: sokağın parseldeki parçası; caddeden bir şey kalmaz", "geometry.clip",
                  {"input": LAY("yol"), "cut": LAY("parsel")},
                  ok("1 nesne kırpılarak yazıldı.", "Kırp", [new_layer("Kırpılan", "#30A46C")],
                     [shape("polyline", "Kırpılan", a[8], length=30)], ["1 nesnenin sonucu boş; yazılmadı."], {"count": 1})),
        proc_case("clip-trees", "Kırp, ağaçlar parsellerle: içerideki iki ağaç, kotlu olan Z'siyle (docs/adr/9407 §3)", "geometry.clip",
                  {"input": LAY("agac"), "cut": LAY("parsel")},
                  ok("2 nesne kırpılarak yazıldı.", "Kırp", [new_layer("Kırpılan", "#30A46C")],
                     [shape("point", "Kırpılan", a[9], parts=1, points=[P(5, 25)], vertices=[jpz(P(5, 25), F("1203.5"))]),
                      shape("point", "Kırpılan", a[10], parts=1, points=[P(30, 5)], vertices=[jp(P(30, 5))])],
                     ["1 nesnenin sonucu boş; yazılmadı."], {"count": 2})),
        proc_case("dissolve-ada", "Gruplayarak birleştir, Ada'ya göre: komşu parseller tek alan, Değer toplanır", "geometry.dissolve",
                  {"input": LAY("parsel"), "group": "Ada", "sums": "Değer"},
                  ok("4 nesne 2 grupta birleştirildi; 2 nesne yazıldı.", "Gruplayarak birleştir", [new_layer("Birleştirilen", "#6E56CF")],
                     [shape("polygon", "Birleştirilen", {"Ada": "101", "Nesne sayısı": "3", "Değer": "2500.00"}, area=1800),
                      shape("polygon", "Birleştirilen", {"Ada": "102", "Nesne sayısı": "1", "Değer": "800.5"}, area=600)],
                     ["1 değer sayı olarak okunamadığı için toplanmadı."], {"count": 2})),
        proc_case("dissolve-parts", "Gruplayarak birleştir, gruplamasız ve tek parçalı: büyükten küçüğe iki nesne", "geometry.dissolve",
                  {"input": LAY("parsel"), "multi": False},
                  ok("4 nesne birleştirildi; 2 nesne yazıldı.", "Gruplayarak birleştir", [new_layer("Birleştirilen", "#6E56CF")],
                     [shape("polygon", "Birleştirilen", {"Nesne sayısı": "4"}, area=1800), shape("polygon", "Birleştirilen", {"Nesne sayısı": "4"}, area=600)],
                     [], {"count": 2})),
    ]
    # Kesişim: each parcel with the zoning area it meets; Değer apportioned by the piece's share of the parcel.
    meets = [(1, 5, 100, 600), (2, 5, 250, 750), (3, 5, 50, 450), (4, 6, 75, 600)]

    def apportioned(i, area, whole):
        attrs = dict(a[i])
        s = share_text(attrs["Değer"], area, whole)
        if s is not None:
            attrs["Değer"] = s
        return attrs

    def second(attrs, j, prefix):
        out = dict(attrs)
        for k, v in a[j].items():
            name = prefix + k
            if name in out:
                n = 2
                while f"{name} ({n})" in out:
                    n += 1
                name = f"{name} ({n})"
            out[name] = v
        return out

    cases.append(proc_case("intersection", "Kesişim, parseller imar adalarıyla: önek boş, aynı ad “Ada (2)”; Değer alan oranıyla", "geometry.intersection",
                           {"input": LAY("parsel"), "overlay": LAY("imar"), "prefix": "", "apportion": "Değer"},
                           ok("4 kesişim parçası yazıldı.", "Kesişim", [new_layer("Kesişim", "#F76B15")],
                              [shape("polygon", "Kesişim", second(apportioned(i, ar, w), j, ""), area=ar) for i, j, ar, w in meets],
                              ["1 değer sayı olarak okunamadığı için paylaştırılmadı."], {"count": 4})))
    rest = [(1, 500, 600, 1), (2, 500, 750, 2), (3, 400, 450, 1), (4, 525, 600, 1)]
    cases.append(proc_case("difference", "Fark, parsellerden imar adaları: ortasından kesilen parsel iki parça", "geometry.difference",
                           {"input": LAY("parsel"), "overlay": LAY("imar")},
                           ok("4 nesnenin farkı yazıldı.", "Fark", [new_layer("Fark", "#E5484D")],
                              [shape("polygon", "Fark", a[i], parts=parts, area=ar) for i, ar, _, parts in rest], [], {"count": 4})))
    cases.append(proc_case("sym-difference", "Simetrik fark: parsellerin adaların dışı, parkın parsel dışı; yol adası tümüyle örtülü", "geometry.symDifference",
                           {"input": LAY("parsel"), "overlay": LAY("imar"), "prefix": "İmar "},
                           ok("5 parça yazıldı: 4 birinci, 1 ikinci alanlardan.", "Simetrik fark", [new_layer("Simetrik fark", "#E93D82")],
                              [shape("polygon", "Simetrik fark", a[i], parts=parts, area=ar) for i, ar, _, parts in rest]
                              + [shape("polygon", "Simetrik fark", second({}, 6, "İmar "), area=250 - 75)],
                              ["1 nesnenin sonucu boş; yazılmadı."], {"count": 5})))
    cases.append(proc_case("union", "Birleşim: ortaklar iki tarafın, kalanlar kendi tarafının öznitelikleriyle; Değer paylaşılır", "geometry.union",
                           {"input": LAY("parsel"), "overlay": LAY("imar"), "prefix": "İmar ", "apportion": "Değer"},
                           ok("9 parça yazıldı: 4 ortak, 4 yalnız birinci, 1 yalnız ikinci alanlarda.", "Birleşim", [new_layer("Birleşim", "#3E63DD")],
                              [shape("polygon", "Birleşim", second(apportioned(i, ar, w), j, "İmar "), area=ar) for i, j, ar, w in meets]
                              + [shape("polygon", "Birleşim", apportioned(i, ar, w), parts=parts, area=ar) for i, ar, w, parts in rest]
                              + [shape("polygon", "Birleşim", second({}, 6, "İmar "), area=250 - 75)],
                              ["2 değer sayı olarak okunamadığı için paylaştırılmadı."], {"count": 9})))
    # Geçerliliği denetle: the problems of the faulty layer and where they first show (the core cases' rules).
    def at(p):
        return [f"{float(p[0]):.3f}", f"{float(p[1]):.3f}"]
    found = [(12, "Kendini kesen halka", P(75, 5)), (13, "Yinelenen köşe", P(95, 0)), (14, "Delik dış halkanın dışına taşıyor", P(112, 2)),
             (15, "Yinelenen köşe", P(75, 20)), (16, "Kendini kesen yol", first_crossing([P(85, 20), P(95, 20), P(95, 30), P(90, 15)], False))]
    check(found[4][2] == P(F(275, 3), 20), "kendini kesen yolun yeri")
    rows = [[f"#{i}", "Hatalı", t, *at(p)] for i, t, p in found]
    cases.append(proc_case("validity", "Geçerliliği denetle: beş nesnede beş sorun, yerleriyle; sorunlular seçilir, çizim değişmez", "geometry.validity",
                           {"input": LAY("hatali")},
                           {"status": "ok", "summary": "6 nesneden 5 nesnede 5 sorun bulundu; sorunlu nesneler seçildi.", "undo": None, "layers": [], "addedShapes": [],
                            "selection": [12, 13, 14, 15, 16],
                            "outputs": {"count": 5, "invalid": [12, 13, 14, 15, 16], "problems": {"columns": ["Nesne", "Katman", "Sorun", "Doğu", "Kuzey"], "rows": rows}}}))
    report = [
        ["#12", "1 parça, 0 delik, 0.00 m²", "2 parça, 0 delik, 50.00 m²", "Kendini kesen halka"],
        ["#13", "1 parça, 0 delik, 100.00 m²", "1 parça, 0 delik, 100.00 m²", "Yinelenen köşe"],
        ["#14", "1 parça, 1 delik, 84.00 m²", "1 parça, 0 delik, 92.00 m²", "Delik dış halkanın dışına taşıyor"],
        ["#15", "4 köşe", "3 köşe", "Yinelenen köşe"],
        ["#16", "4 köşe", "4 köşe", "Kendini kesen yol (onarılmaz)"],
    ]
    cases.append(proc_case("repair", "Onar: papyon iki üçgen, yinelenen köşe düşer, taşan delik kesilir; kendini kesen yol olduğu gibi", "geometry.repair",
                           {"input": LAY("hatali")},
                           ok("6 nesne yazıldı; 4 nesne onarıldı.", "Onar", [new_layer("Onarılan", "#12A594")],
                              [shape("polygon", "Onarılan", a[12], parts=2, area=50), shape("polygon", "Onarılan", a[13], area=100),
                               shape("polygon", "Onarılan", a[14], area=92), shape("polyline", "Onarılan", a[15], length=10),
                               shape("polyline", "Onarılan", a[16], length=10 + 10 + mp.sqrt(250)), shape("polygon", "Onarılan", a[17], area=100)],
                              ["1 kendini kesen yol onarılmadı; olduğu gibi yazıldı."],
                              {"count": 4, "report": {"columns": ["Nesne", "Önce", "Sonra", "Değişiklik"], "rows": report}})))
    # Sadeleştir: the dent and the kink go (the core cases' rule); the area's change and the deviation.
    dent = [P(0, 100), P(5, F("100.02")), P(10, 100), P(10, 110), P(0, 110)]
    kept, dev = dp(dent, F(5, 100), True)
    zig = [P(20, 100), P(25, F("100.01")), P(30, 100), P(35, 105)]
    kept_z, dev_z = dp(zig, F(5, 100), False)
    before, after = ring_area(dent), ring_area(kept)
    change = float(after) - float(before)
    rows = [["#18", "5", "4", f"{change:.2f}", f"{change / float(before) * 100:.2f}", f"{float(dev):.3f}"], ["#19", "4", "3", "", "", f"{float(dev_z):.3f}"]]
    cases.append(proc_case("simplify", "Sadeleştir 5 cm: alanın çentiği ve çizginin kırığı düşer; rapor", "geometry.simplify",
                           {"input": LAY("sinir"), "tolerance": 0.05},
                           ok(f"2 nesne yazıldı; 2 nesnede 2 köşe atıldı, en büyük sapma {float(max(dev, dev_z)):.3f} m.", "Sadeleştir",
                              [new_layer("Sadeleştirilen", "#AD7F58")],
                              [shape("polygon", "Sadeleştirilen", a[18], area=after, vertices=[jp(p) for p in kept]),
                               shape("polyline", "Sadeleştirilen", a[19], length=sum(d_pt(p, q) for p, q in zip(kept_z, kept_z[1:])),
                                     vertices=[jp(p) for p in kept_z])],
                              [], {"count": 2, "report": {"columns": ["Nesne", "Köşe (önce)", "Köşe (sonra)", "Alan değişimi (m²)", "Alan değişimi (%)",
                                                                       "En büyük sapma (m)"], "rows": rows}})))
    # Koordinat sistemine dönüştür: the old sheet's square and well from ED50 / TM30 to the project's TUREF / TM30 (PROJ).
    reg = registry()
    t, _, _ = crs_transformer(reg[2320], reg[5254])
    moved = lambda ps: [{"x": x, "y": y} for x, y in (t.transform(float(px), float(py)) for px, py in ps)]  # noqa: E731
    (cx, cy), r = OLD_WELL
    h1, _ = chords((cx, cy), r, 0.0, math.pi)
    h2, _ = chords((cx, cy), r, math.pi, math.pi)
    well = [(cx + r, cy)] + h1 + h2[:-1]
    sq_moved, well_moved = moved(OLD_SQUARE), moved(well)
    cases.append(proc_case("reproject", "Koordinat sistemine dönüştür, ED50 / TM30'dan: köşeler PROJ'la, kuyu 1 mm içinde doğru parçalarıyla", "geometry.reproject",
                           {"input": LAY("eski"), "source": "2320"},
                           ok("2 nesne dönüştürüldü: EPSG:2320 → EPSG:5254.", "Koordinat sistemine dönüştür", [new_layer("Dönüştürülen", "#AB4ABA")],
                              [shape("polygon", "Dönüştürülen", a[20], vertices=sq_moved), shape("polygon", "Dönüştürülen", a[21], vertices=well_moved)],
                              ["1 nesnenin yayları 1 mm içinde doğru parçalarına çevrildi."], {"count": 2})))
    cases.append(proc_case("refuse-reproject-same", "Kaynak sistem projeninkiyle aynıysa çalışmaz", "geometry.reproject",
                           {"input": LAY("eski"), "source": "5254"},
                           {"status": "error", "message": "Kaynak sistem projenin sistemiyle aynı; dönüştürülecek bir şey yok."}))
    # The defaults the tools take from the drawing (the ADR's parameters): a features input's first scope a layer, the
    # active one, unless the tool says otherwise; a new output layer named for the tool.
    active = {"scope": "layer", "layerId": "cizim"}
    tools = {
        "geometry.buffer": {"input": active, "distance": 5, "side": "both", "rings": 1, "dissolve": False, "distanceField": "",
                            "layer": {"newName": "Tampon"}},
        "geometry.clip": {"input": active, "cut": {"scope": "selection"}, "layer": {"newName": "Kırpılan"}},
        "geometry.dissolve": {"input": active, "group": "", "sums": "", "multi": True, "layer": {"newName": "Birleştirilen"}},
        "geometry.intersection": {"input": active, "overlay": active, "prefix": "", "apportion": "", "layer": {"newName": "Kesişim"}},
        "geometry.difference": {"input": active, "overlay": active, "layer": {"newName": "Fark"}},
        "geometry.symDifference": {"input": active, "overlay": active, "prefix": "", "layer": {"newName": "Simetrik fark"}},
        "geometry.union": {"input": active, "overlay": active, "prefix": "", "apportion": "", "layer": {"newName": "Birleşim"}},
        "geometry.validity": {"input": active},
        "geometry.repair": {"input": active, "layer": {"newName": "Onarılan"}},
        "geometry.simplify": {"input": active, "tolerance": 0.1, "layer": {"newName": "Sadeleştirilen"}},
        "geometry.reproject": {"input": active, "source": "4326", "heights": "unknown", "z": "ask",
                               "layer": {"newName": "Dönüştürülen"}},
    }
    defaults = {"lengthDecimals": 3, "areaDecimals": 2, "angleUnit": "grad", "plotScale": 1000, "drawingFont": "barlow", "activeLayer": "cizim", "measureHeightMm": 2}
    # Topolojiyi kurallarla denetle (docs/adr/1980): the project's rules from the toolbox, cad.topology.check's findings.
    cases.append(topology_case("topology-check", "Topolojiyi kurallarla denetle: iki çakışma ve kısa kenar, yer ve ölçüleriyle; bulgulu nesneler seçilir, çizim değişmez",
                               {}, ["r1", "r2"]))
    cases.append(topology_case("topology-check-one-rule", "Topolojiyi kurallarla denetle: yalnız kısa kenar kuralı", {"rules": "r2"}, ["r2"]))
    # docs/adr/2200: the findings written as points on an error layer, their fields the table's with the lasting ids.
    rows = topology_rows(["r1", "r2"])
    errors = []
    for r in rows:
        objs = [TOPO_UIDS[int(t[1:]) - 1] for t in r[3].split(", ")]
        at = (float(r[4]), float(r[5]))
        attrs = {"Kural": r[0], "Sorun": r[1], "Durum": r[2], "Nesneler": ", ".join(objs), "Ölçü": r[6],
                 "Anahtar": finding_key(r[0], objs, exact_place(r))}
        errors.append(shape("point", "Topoloji bulguları", attrs, parts=1, points=[exact_place(r)]))
    said = f"2 kural {len(TOPO_PARCELS)} nesnede {len(rows)} bulgu verdi ({len(rows)} değerlendirilmedi); {len(rows)} bulgu hata katmanına yazıldı."
    cases.append({"id": "topology-check-errors", "title": "Topolojiyi kurallarla denetle: bulgular yerlerinde nokta olarak hata katmanına yazılır, tek geri alma adımı",
                  "document": "topology.kcad", "run": {"tool": "topology.check"},
                  "values": {"write": True, "layer": {"newName": "Topoloji bulguları"}},
                  "expect": ok(said, "Topolojiyi kurallarla denetle",
                               [{"id": layer_id("Topoloji bulguları"), "name": "Topoloji bulguları",
                                 "style": {"color": "#E5484D", "lineType": "continuous", "lineWeight": 0.25,
                                           "point": {"symbol": "ring", "size": 10}}}], errors,
                               outputs={"count": len(rows), "open": len(rows),
                                        "objects": sorted({int(t[1:]) for r in rows for t in r[3].split(", ")}),
                                        "findings": {"columns": ["Kural", "Sorun", "Durum", "Nesneler", "Doğu", "Kuzey",
                                                                 "Ölçü", "Gerekçe"], "rows": rows}})})
    cases.append({"id": "refuse-topology-rule", "title": "Projede olmayan kural söylenir", "document": "topology.kcad",
                  "run": {"tool": "topology.check"}, "values": {"rules": "r9"},
                  "expect": {"status": "error", "message": "Projede “r9” kimlikli topoloji kuralı yok."}})
    topo_defaults = {**defaults, "activeLayer": "parsel"}
    cases.extend(build_processing_z())
    cases.extend(build_reproject_heights())
    return {
        "format": "kentos.processing-cases",
        "version": 1,
        "tolerance": 1e-6,
        "measureTolerance": 1e-6,
        "documents": {"geometry.kcad": {"defaults": defaults, "tools": tools},
                      "geometry-z.kcad": {"defaults": defaults, "tools": {}},
                      "geometry-z-kot.kcad": {"defaults": defaults, "tools": {}},
                      "topology.kcad": {"defaults": topo_defaults, "tools": {"topology.check": {"rules": "", "exceptions": False,
                                                                                               "write": False,
                                                                                               "layer": {"newName": "Topoloji bulguları"}}}}},
        "cases": cases,
    }


def built_with_grids():
    """The processing cases, PROJ reading the TG grid by the name the transformation's record gives it: its SHA-256."""
    tmp = Path(tempfile.mkdtemp(prefix="kentos-geoprocess-z-"))
    shutil.copy(G.GRIDS / "tg.gtx", tmp / f"{G.sha(G.GRIDS / 'tg.gtx')}.gtx")
    pyproj.datadir.append_data_dir(str(tmp))
    try:
        return build_processing()
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    core = json.dumps(build_core(), ensure_ascii=False, indent=1) + "\n"
    proc = json.dumps(built_with_grids(), ensure_ascii=False, indent=1) + "\n"
    doc = json.dumps(DOCUMENT, ensure_ascii=False, indent=1) + "\n"
    topo = json.dumps(TOPO_DOCUMENT, ensure_ascii=False, indent=1) + "\n"
    zdoc = json.dumps(Z_DOCUMENT, ensure_ascii=False, indent=1) + "\n"
    zkot = json.dumps(Z_HEIGHTS_DOCUMENT, ensure_ascii=False, indent=1) + "\n"
    outs = [(CORE_OUT, core), (PROC_DIR / "geometry.json", proc), (PROC_DIR / "geometry.kcad", doc),
            (PROC_DIR / "geometry-z.kcad", zdoc), (PROC_DIR / "geometry-z-kot.kcad", zkot),
            (PROC_DIR / "topology.kcad", topo)]
    if "--check" in sys.argv[1:]:
        bad = [p for p, t in outs if not p.exists() or p.read_text() != t]
        for p in bad:
            print(f"{p.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
        if bad:
            return 1
        print("geometri işlemlerinin durumları tutarlı: fixtures/geoprocess/v1/cases.json, fixtures/processing/v1/geometry*")
        return 0
    for p, t in outs:
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(t)
        print(f"yazıldı: {p.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
