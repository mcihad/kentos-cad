#!/usr/bin/env python3
"""The Zs an operation gives the vertices it keeps and makes (docs/adr/9407 §3), without KentOS code.

Each case is an object with its vertices' Zs, an operation and what it gives: its pieces, each piece's kind and its
vertices in order, each `[x, y, z, slope]`; an area operation's ring may start at any of its vertices (`cyclic`). A
vertex the operation keeps from the object has its own Z: its slope is null and the Z must be the same number. A vertex
it makes on an edge takes the edge's Z linearly along it, by length on a straight edge and by angle on an arc; a vertex
past an open end carries the end edge's grade on. Its slope is the edge's rise over its length in plan: a vertex the
operation finds a little off the exact place moves along the edge in space, and the harness allows its Z that slope
times how far off it is, and 10⁻⁹ m (`SAME_PLACE`) more. An edge with an end without a Z (old data's missing Z, §6)
gives none; an XY object stays XY.

Exact arithmetic: places, fractions along the edges and Zs are fractions; a place on an arc needs √2, taken from the
integers' square root to 200 bits. A slope bounds a tolerance; it is not a reference value.

Cases (plan/geometri.md GM-22, GM-23): Yönü çevir, Taşı, aynala, Ölçekle, köşe ekle (on a straight edge and an
arc), köşe sil, Sadeleştir, Patlat, Kır (at a point, between two points, round a ring, on an arc, with a missing Z, an
XY object, a level one, across edges whose lengths are not exact), Buda, Parçala (equal parts, a length), Pah and köşe
yuvarla at a path's corner, köşe yuvarla between two lines, the area operations (union, difference and intersection,
across an arc, a split by a line, XY areas: a crossing takes the Z of the first area's edge, a vertex of either area
its own), Uzat and Uzat-kısalt (a line at either end, a path's straight end and its arc end, an XY line, a level
path, a path shortened to two vertices), Ötele (a line, a path, a bevel and a mitre, a level path, an arc path, an
area), Birleştir (ends at one Z, ends at two, one straight line in space and one bent in Z, a ring closing at another
Z, ends within the tolerance, XY lines), tutamaç (a line's end, a path's vertex, an edge's middle let go off the
edge and on it, an area's closing edge's middle, a vertex with a missing Z, an XY path, a level one off its edge and on
it), Esnet (a line's end, a path's vertices, an area's, a level path), köşe ortaklığı (a moved vertex, one added on an
area's edge, a line's, beside a missing Z, on a level path and off the edge, one removed, an XY path), Bitişik alan
(corners on both areas' edges, one on an arc), Sürdür (from the last end, a line from its first, an XY line, a
drawn point on the end edge's extension), Biçim değiştir on a path (two meetings, one, an XY path), Kenarı kaydır (a
straight edge and an arc), Toplu alan (lines crossing in their middles, XY line work), Çizginin parçası (across a
vertex, on one edge), Rotayı kalibre et (vertices put where the marks fall), and the same far out on TM coordinates
(4,4·10⁶ m), a quarter turn, a difference, Uzat, Ötele, Birleştir, a grip, Esnet, köşe ortaklığı and Bitişik alan
among them.

  python3 scripts/fixtures/xyz_cases.py          # writes fixtures/geometry/v1/xyz/operations.json
  python3 scripts/fixtures/xyz_cases.py --check  # fails when the file differs
"""

from __future__ import annotations

import json
import math
import sys
from fractions import Fraction as F
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/geometry/v1/xyz/operations.json"

# TM coordinates: a place 512 km east (false easting included) and 4 412 km north.
EAST, NORTH = F(512000), F(4412000)


def sqrt(x: F, bits: int = 200) -> F:
    """√x to `bits` bits (floor), from the integers' square root."""
    scale = 1 << bits
    return F(math.isqrt(int(x * scale * scale)), scale)


def num(x: F | None) -> float | None:
    return None if x is None else float(x)


def along(za: F | None, zb: F | None, t: F) -> F | None:
    """The Z at fraction t of an edge from za to zb: none when an end has none."""
    if za is None or zb is None:
        return None
    return za + (zb - za) * t


def kept(x: F, y: F, z: F | None) -> list:
    """A vertex the operation keeps: its own Z, the same number."""
    return [float(x), float(y), num(z), None]


def made(x: F, y: F, z: F | None, slope: F | None) -> list:
    """A vertex the operation makes, with the slope of the edge it lies on."""
    return [float(x), float(y), num(z), None if z is None else float(abs(slope))]


def on_segment(a, b, t: F) -> list:
    """The vertex at fraction t of the straight edge a → b, both (x, y, z)."""
    (xa, ya, za), (xb, yb, zb) = a, b
    length = sqrt((xb - xa) ** 2 + (yb - ya) ** 2)
    z = along(za, zb, t)
    slope = None if z is None else (zb - za) / length
    return made(xa + (xb - xa) * t, ya + (yb - ya) * t, z, slope)


def piece(kind: str, *vertices: list) -> dict:
    return {"kind": kind, "vertices": list(vertices)}


def area(*vertices: list) -> dict:
    """An area operation's ring: counter-clockwise, its start the operation's choice (`cyclic`)."""
    return {"kind": "polygon", "vertices": list(vertices), "cyclic": True}


def line(a, b) -> dict:
    """A line's shape: its two ends and their Zs."""
    return {"kind": "line", "a": [float(a[0]), float(a[1])], "b": [float(b[0]), float(b[1])],
            "za": num(a[2]), "zb": num(b[2])}


def path(kind: str, pts, bulges=None, closed=False, level=False) -> dict:
    """A polyline's or an area's shape: its vertices, their Zs (none when none has one) and its bulges. `level`: its
    vertices are at one Z, held once (a contour's, a drawing plane's), not one per vertex."""
    zs = [num(p[2]) for p in pts]
    out = {"kind": kind, "pts": [[float(p[0]), float(p[1])] for p in pts]}
    if level:
        out["level"] = zs[0]
    else:
        out["zs"] = None if all(z is None for z in zs) else zs
    if bulges is not None:
        out["bulges"] = bulges
    if kind == "polyline":
        out["closed"] = closed
    return out


def p(x, y, z=None):
    return (F(x), F(y), None if z is None else F(z))


def far(x, y, z=None):
    """A place far out on TM coordinates."""
    return (EAST + F(x), NORTH + F(y), None if z is None else F(z))


def xy(v) -> list:
    return [float(v[0]), float(v[1])]


def moved(m, v):
    """Vertex v under the plane's affine m = [a, b, c, d, e, f] (x′ = a·x + c·y + e, y′ = b·x + d·y + f): its Z
    stays."""
    a, b, c, d, e, f = (F(k) for k in m)
    return (a * v[0] + c * v[1] + e, b * v[0] + d * v[1] + f, v[2])


def affine(m) -> list:
    return [float(k) for k in m]


def cases() -> list[dict]:
    out = []

    def case(id_: str, shape: dict, op: dict, pieces: list[dict]) -> None:
        out.append({"id": id_, "shape": shape, "op": op, "pieces": pieces})

    # ── Yönü çevir: every vertex keeps its Z, in the other order ──
    a, b, c = p(0, 0, 10), p(10, 0, 20), p(10, 10, F(41, 2))
    case("reverse-line", line(a, b), {"kind": "reverse"},
         [piece("line", kept(*b), kept(*a))])
    case("reverse-polyline", path("polyline", [a, b, c]), {"kind": "reverse"},
         [piece("polyline", kept(*c), kept(*b), kept(*a))])
    gap = p(10, 0)
    case("reverse-missing-z", path("polyline", [a, gap, c]), {"kind": "reverse"},
         [piece("polyline", kept(*c), kept(*gap), kept(*a))])
    ring = [p(0, 0, 1), p(10, 0, 2), p(10, 10, 3), p(0, 10, 4)]
    case("reverse-area", path("polygon", ring), {"kind": "reverse"},
         [piece("polygon", *(kept(*v) for v in reversed(ring)))])

    # ── Taşı, aynala, Ölçekle (and a copy, the same move): in plan, every vertex keeps its Z; Ölçekle scales none ──
    shift, mirror, double = [1, 0, 0, 1, 100, -50], [-1, 0, 0, 1, 20, 0], [2, 0, 0, 2, 0, 0]
    case("move-a-polyline", path("polyline", [a, b, c]), {"kind": "transform", "m": affine(shift)},
         [piece("polyline", *(kept(*moved(shift, v)) for v in (a, b, c)))])
    case("mirror-an-area", path("polygon", ring), {"kind": "transform", "m": affine(mirror)},
         [piece("polygon", *(kept(*moved(mirror, v)) for v in ring))])
    case("scale-a-line", line(a, b), {"kind": "transform", "m": affine(double)},
         [piece("line", kept(*moved(double, a)), kept(*moved(double, b)))])

    # ── Köşe ekle: on a straight edge by length, on an arc by angle ──
    case("insert-on-a-line", line(a, b), {"kind": "insert", "edge": 0, "at": [2.5, 0]},
         [piece("polyline", kept(*a), on_segment(a, b, F(1, 4)), kept(*b))])
    case("insert-on-a-polyline", path("polyline", [a, b, c]), {"kind": "insert", "edge": 1, "at": [10, 7.5]},
         [piece("polyline", kept(*a), kept(*b), on_segment(b, c, F(3, 4)), kept(*c))])
    # A half circle from (0,0) to (10,0), bulge 1: centre (5,0), radius 5, counter-clockwise from π through 3π/2
    # (5,−5) to 2π. Its vertex at a quarter of the sweep is at 5π/4: (5 − 5√2/2, −5√2/2), Z a quarter of the way.
    h = sqrt(F(2)) / 2
    s0, s1 = p(0, 0, 0), p(10, 0, 8)
    quarter = (5 - 5 * h, -5 * h)
    arc_slope = F(8) / (5 * F(314159265358979323846, 10**20))  # rise over 5π; bounds a tolerance only
    case("insert-on-an-arc", path("polyline", [s0, s1], bulges=[1.0, 0.0]),
         {"kind": "insert", "edge": 0, "at": [float(quarter[0]), float(quarter[1])]},
         [piece("polyline", kept(*s0), made(quarter[0], quarter[1], F(2), arc_slope), kept(*s1))])

    # ── Köşe sil: the others keep theirs ──
    d = p(5, 5, 7)
    case("remove-a-vertex", path("polyline", [a, d, b]), {"kind": "remove", "index": 1},
         [piece("polyline", kept(*a), kept(*b))])

    # ── Sadeleştir: the vertices kept keep their Zs ──
    run = [p(0, 0, 0), p(1, 0, 5), p(2, 0, 1), p(3, 4, 2), p(4, 0, 3), p(5, 0, 9), p(6, 0, 4)]
    case("simplify", path("polyline", run), {"kind": "simplify", "tolerance": 0.01},
         [piece("polyline", kept(*run[0]), kept(*run[2]), kept(*run[3]), kept(*run[4]), kept(*run[6]))])

    # ── Patlat: each straight edge a line with its ends' Zs; an arc has no Z ──
    e1, e2, e3 = p(0, 0, 1), p(10, 0, 2), p(20, 0, 3)
    case("explode", path("polyline", [e1, e2, e3, p(20, 10, 4)], bulges=[0.0, 0.0, 1.0, 0.0]),
         {"kind": "explode"},
         [piece("line", kept(*e1), kept(*e2)), piece("line", kept(*e2), kept(*e3)), piece("arc")])

    # ── Kır ──
    case("break-a-line-at-a-point", line(a, b), {"kind": "break", "p1": [2.5, 0], "p2": [2.5, 0]},
         [piece("line", kept(*a), on_segment(a, b, F(1, 4))),
          piece("line", on_segment(a, b, F(1, 4)), kept(*b))])
    case("break-a-polyline-between-two-points", path("polyline", [a, b, c]),
         {"kind": "break", "p1": [5, 0], "p2": [10, 2]},
         [piece("line", kept(*a), on_segment(a, b, F(1, 2))),
          piece("line", on_segment(b, c, F(1, 5)), kept(*c))])
    # A counter-clockwise ring: the part from p1 to p2 counter-clockwise goes; the rest runs from p2 round to p1.
    case("break-a-ring", path("polygon", ring), {"kind": "break", "p1": [5, 0], "p2": [10, 5]},
         [piece("polyline", on_segment(ring[1], ring[2], F(1, 2)), kept(*ring[2]), kept(*ring[3]), kept(*ring[0]),
                on_segment(ring[0], ring[1], F(1, 2)))])
    mid, s2 = (F(5), F(-5)), p(20, 0, 10)
    case("break-on-an-arc", path("polyline", [s0, s1, s2], bulges=[1.0, 0.0, 0.0]),
         {"kind": "break", "p1": [5, -5], "p2": [5, -5]},
         [piece("polyline", kept(*s0), made(mid[0], mid[1], F(4), arc_slope)),
          piece("polyline", made(mid[0], mid[1], F(4), arc_slope), kept(*s1), kept(*s2))])
    case("break-by-a-missing-z", path("polyline", [a, gap, c]), {"kind": "break", "p1": [5, 0], "p2": [5, 0]},
         [piece("line", kept(*a), on_segment(a, gap, F(1, 2))),
          piece("polyline", on_segment(a, gap, F(1, 2)), kept(*gap), kept(*c))])
    flat_a, flat_b = p(0, 0), p(10, 0)
    cut = p(4, 0)
    case("break-an-xy-line", line(flat_a, flat_b), {"kind": "break", "p1": [4, 0], "p2": [4, 0]},
         [piece("line", kept(*flat_a), kept(*cut)), piece("line", kept(*cut), kept(*flat_b))])
    lv = [p(0, 0, F(1255, 10)), p(10, 0, F(1255, 10)), p(10, 10, F(1255, 10))]
    level = made(F(10), F(3), F(1255, 10), F(0))
    case("break-a-level-polyline", path("polyline", lv, level=True), {"kind": "break", "p1": [10, 3], "p2": [10, 3]},
         [piece("polyline", kept(*lv[0]), kept(*lv[1]), level), piece("line", level, kept(*lv[2]))])
    # Edges whose lengths are not exact: the running length to the end of the third edge, less its start, is 1 − 2⁻⁵³
    # of the edge's length (√10 after √2 + √5), and a piece running through the vertex still keeps the vertex's Z.
    uneven = [p(0, 0, F(1, 2)), p(1, 1, F(15, 100)), p(3, 2, F(35, 100)), p(4, 5, F(28, 10)), p(7, 6, F(325, 100))]
    across = on_segment(uneven[3], uneven[4], F(1, 2))
    case("break-across-uneven-edges", path("polyline", uneven),
         {"kind": "break", "p1": [5.5, 5.5], "p2": [5.5, 5.5]},
         [piece("polyline", *(kept(*v) for v in uneven[:4]), across), piece("line", across, kept(*uneven[4]))])

    # ── Buda: the cut where the boundary crosses, the picked part gone ──
    case("trim", path("polyline", [a, b, c]),
         {"kind": "trim", "pick": [1, 0], "boundary": [[4, -5], [4, 5]]},
         [piece("polyline", on_segment(a, b, F(2, 5)), kept(*b), kept(*c))])

    # ── Parçala ──
    t3 = (p(0, 0, 0), p(9, 0, 3))
    case("split-in-equal-parts", line(*t3), {"kind": "split", "parts": 3},
         [piece("line", kept(*t3[0]), on_segment(*t3, F(1, 3))),
          piece("line", on_segment(*t3, F(1, 3)), on_segment(*t3, F(2, 3))),
          piece("line", on_segment(*t3, F(2, 3)), kept(*t3[1]))])
    case("split-by-a-length", path("polyline", [a, b, c]), {"kind": "split", "length": 12},
         [piece("polyline", kept(*a), kept(*b), on_segment(b, c, F(1, 5))),
          piece("line", on_segment(b, c, F(1, 5)), kept(*c))])

    # ── Pah and köşe yuvarla at a path's corner: the ends where the cut meets each edge ──
    case("chamfer-a-corner", path("polyline", [a, b, c]), {"kind": "chamfer", "index": 1, "d1": 2, "d2": 3},
         [piece("polyline", kept(*a), on_segment(b, a, F(1, 5)), on_segment(b, c, F(3, 10)), kept(*c))])
    case("fillet-a-corner", path("polyline", [a, b, c]), {"kind": "fillet", "index": 1, "radius": 2},
         [piece("polyline", kept(*a), on_segment(b, a, F(1, 5)), on_segment(b, c, F(1, 5)), kept(*c))])

    # ── Alan işlemleri: a crossing takes its Z from the subject's edge (the first area), a vertex of either area
    # its own ──
    other = [p(5, 5, 10), p(15, 5, 20), p(15, 15, 30), p(5, 15, 40)]
    right, top = on_segment(ring[1], ring[2], F(1, 2)), on_segment(ring[2], ring[3], F(1, 2))
    case("union-of-two-areas", path("polygon", ring), {"kind": "union", "with": path("polygon", other)},
         [area(kept(*ring[0]), kept(*ring[1]), right, kept(*other[1]), kept(*other[2]), kept(*other[3]), top,
               kept(*ring[3]))])
    case("subtract-an-area", path("polygon", ring), {"kind": "subtract", "with": path("polygon", other)},
         [area(kept(*ring[0]), kept(*ring[1]), right, kept(*other[0]), top, kept(*ring[3]))])
    case("intersect-two-areas", path("polygon", ring), {"kind": "intersect", "with": path("polygon", other)},
         [area(kept(*other[0]), right, kept(*ring[2]), top)])
    # Across an arc: the half disc below (0,0)–(10,0) less everything east of x = 5. The cut meets the arc at half
    # its sweep, (5, −5), and the closing edge at its middle, (5, 0).
    disc = [p(0, 0, 0), p(10, 0, 8)]
    east = [p(5, -20, 100), p(20, -20, 100), p(20, 20, 100), p(5, 20, 100)]
    case("subtract-across-an-arc", path("polygon", disc, bulges=[1.0, 0.0]),
         {"kind": "subtract", "with": path("polygon", east)},
         [area(kept(*disc[0]), made(F(5), F(-5), F(4), arc_slope), on_segment(disc[1], disc[0], F(1, 2)))])
    # Split by an XY line: the pieces' new vertices are on the area's edges, smallest piece first.
    low, high = on_segment(ring[0], ring[1], F(2, 5)), on_segment(ring[2], ring[3], F(3, 5))
    case("split-an-area-by-a-line", path("polygon", ring),
         {"kind": "split-area", "line": line(p(4, -5), p(4, 15))},
         [area(kept(*ring[0]), low, high, kept(*ring[3])), area(low, kept(*ring[1]), kept(*ring[2]), high)])
    flat = [p(0, 0), p(10, 0), p(10, 10), p(0, 10)]
    flat_other = [p(5, 5), p(15, 5), p(15, 15), p(5, 15)]
    case("union-of-xy-areas", path("polygon", flat), {"kind": "union", "with": path("polygon", flat_other)},
         [area(kept(*flat[0]), kept(*flat[1]), made(F(10), F(5), None, None), kept(*flat_other[1]),
               kept(*flat_other[2]), kept(*flat_other[3]), made(F(5), F(10), None, None), kept(*flat[3]))])

    # ── Köşe yuvarla between two lines: each line's new end along it, the arc without a Z ──
    l1, l2 = (p(0, 0, 0), p(11, 0, 11)), (p(12, 1, 1), p(12, 10, 10))
    case("fillet-two-lines", line(*l1),
         {"kind": "fillet-lines", "pick1": [2, 0], "second": line(*l2), "pick2": [12, 8], "radius": 2},
         [piece("line", kept(*l1[0]), on_segment(*l1, F(10, 11))),
          piece("line", on_segment(*l2, F(1, 9)), kept(*l2[1])),
          piece("arc")])

    # ── Uzat and Uzat-kısalt: the end that moves past the object's end carries its end edge's grade on, by length on
    # a straight edge and by angle on an arc; where Uzat-kısalt shortens, the cut is on the edge ──
    up = (p(0, 0, 10), p(10, 0, 20))
    case("extend-a-line", line(*up), {"kind": "extend", "pick": [9, 0], "boundary": [[14, -5], [14, 5]]},
         [piece("line", kept(*up[0]), on_segment(*up, F(7, 5)))])
    case("extend-a-line-back", line(*up), {"kind": "extend", "pick": [1, 0], "boundary": [[-3, -5], [-3, 5]]},
         [piece("line", on_segment(*up, F(-3, 10)), kept(*up[1]))])
    case("extend-a-polyline", path("polyline", [a, b, c]),
         {"kind": "extend", "pick": [10, 9], "boundary": [[5, 12], [15, 12]]},
         [piece("polyline", kept(*a), kept(*b), on_segment(b, c, F(6, 5)))])
    # The half circle from (0,0) round (5,−5) to (10,0) goes on round its circle to x = 5: (5, 5), at 3/2 of its
    # sweep, its Z 3/2 of the way.
    case("extend-an-arc-end", path("polyline", [s0, s1], bulges=[1.0, 0.0]),
         {"kind": "extend", "pick": [9.9, 0.5], "boundary": [[5, 0.1], [5, 10]]},
         [piece("polyline", kept(*s0), made(F(5), F(5), F(12), arc_slope))])
    case("extend-an-xy-line", line(flat_a, flat_b), {"kind": "extend", "pick": [9, 0], "boundary": [[14, -5], [14, 5]]},
         [piece("line", kept(*flat_a), made(F(14), F(0), None, None))])
    case("extend-a-level-polyline", path("polyline", lv, level=True),
         {"kind": "extend", "pick": [10, 9], "boundary": [[5, 12], [15, 12]]},
         [piece("polyline", kept(*lv[0]), kept(*lv[1]), made(F(10), F(12), F(1255, 10), F(0)))])
    case("lengthen-a-line", line(*up), {"kind": "lengthen", "atEnd": True, "delta": 4},
         [piece("line", kept(*up[0]), on_segment(*up, F(7, 5)))])
    case("lengthen-a-line-at-its-start", line(*up), {"kind": "lengthen", "atEnd": False, "delta": 3},
         [piece("line", on_segment(*up, F(-3, 10)), kept(*up[1]))])
    case("lengthen-a-polyline", path("polyline", [a, b, c]), {"kind": "lengthen", "atEnd": True, "delta": 2},
         [piece("polyline", kept(*a), kept(*b), on_segment(b, c, F(6, 5)))])
    # Round the arc's circle by a quarter turn's length, 5π/2 (an input, as the user would type it): to (5, 5).
    case("lengthen-an-arc-end", path("polyline", [s0, s1], bulges=[1.0, 0.0]),
         {"kind": "lengthen", "atEnd": True, "delta": 5 * math.pi / 2},
         [piece("polyline", kept(*s0), made(F(5), F(5), F(12), arc_slope))])
    # Shortened to 5 m: cut in the first edge's middle, a polyline of two vertices still.
    case("shorten-to-two-vertices", path("polyline", [a, b, c]), {"kind": "lengthen", "atEnd": True, "total": 5},
         [piece("polyline", kept(*a), on_segment(a, b, F(1, 2)))])

    # ── Ötele: each vertex of the copy takes its counterpart's Z, the source vertex it is made at: a mitre's and both
    # ends of a bevel the corner's, an open path's ends its ends' ──
    case("offset-a-line", line(*up), {"kind": "offset", "distance": 2, "through": [5, 1]},
         [piece("line", kept(F(0), F(2), up[0][2]), kept(F(10), F(2), up[1][2]))])
    case("offset-a-polyline", path("polyline", [a, b, c]), {"kind": "offset", "distance": 1, "through": [5, 1]},
         [piece("polyline", kept(F(0), F(1), a[2]), kept(F(9), F(1), b[2]), kept(F(9), F(10), c[2]))])
    # A hairpin bend, then a right angle, offset 1 m to the right: the bend's mitre would reach 20 m out, so it is
    # bevelled, both ends of the bevel at the bend's Z; the right angle's mitre at its corner's Z. Edge 1→2 runs along
    # (−10, 1), its copy 1/√101 · (1, 10) off it.
    hair = [p(0, 0, 0), p(10, 0, 10), p(0, 1, 20), p(0, 11, 30)]
    r101 = sqrt(F(101))
    case("offset-a-bevel-and-a-mitre", path("polyline", hair),
         {"kind": "offset", "distance": 1, "through": [5, -1]},
         [piece("polyline", kept(F(0), F(-1), hair[0][2]), kept(F(10), F(-1), hair[1][2]),
                kept(10 + 1 / r101, 10 / r101, hair[1][2]), kept(F(1), F(9, 10) + r101 / 10, hair[2][2]),
                kept(F(1), F(11), hair[3][2]))])
    case("offset-a-level-polyline", path("polyline", lv, level=True),
         {"kind": "offset", "distance": 1, "through": [5, 1]},
         [piece("polyline", kept(F(0), F(1), lv[0][2]), kept(F(9), F(1), lv[1][2]), kept(F(9), F(10), lv[2][2]))])
    # The half circle's copy 1 m outside it: its arc 6 m round the same centre, its ends at its ends' Zs.
    case("offset-an-arc-path", path("polyline", [s0, s1], bulges=[1.0, 0.0]),
         {"kind": "offset", "distance": 1, "through": [5, -7]},
         [piece("polyline", kept(F(-1), F(0), s0[2]), kept(F(11), F(0), s1[2]))])
    case("offset-an-area", path("polygon", ring), {"kind": "offset", "distance": 1, "through": [5, 5]},
         [piece("polygon", kept(F(1), F(1), ring[0][2]), kept(F(9), F(1), ring[1][2]), kept(F(9), F(9), ring[2][2]),
                kept(F(1), F(9), ring[3][2]))])

    # ── Birleştir: every vertex keeps its Z. Ends that meet at one Z are one vertex; at two, both stay, the second at the
    # first's place, an edge straight up between them. A run of lines is one line only when straight in space ──
    def join(*others, tolerance=0.001):
        return {"kind": "join", "others": list(others), "tolerance": tolerance}

    j0, j1, j2 = p(0, 0, 10), p(10, 0, 20), p(10, 10, 30)
    case("join-ends-at-one-z", line(j0, j1), join(line(j1, j2)),
         [piece("polyline", kept(*j0), kept(*j1), kept(*j2))])
    j1b = p(10, 0, 25)
    case("join-ends-at-two-zs", line(j0, j1), join(line(j1b, j2)),
         [piece("polyline", kept(*j0), kept(*j1), kept(*j1b), kept(*j2))])
    r0, r1, r2 = p(0, 0, 0), p(10, 0, 5), p(20, 0, 10)
    case("join-a-straight-run-in-space", line(r0, r1), join(line(r1, r2)),
         [piece("line", kept(*r0), kept(*r2))])
    r2b = p(20, 0, 20)
    case("join-a-straight-run-bent-in-z", line(r0, r1), join(line(r1, r2b)),
         [piece("polyline", kept(*r0), kept(*r1), kept(*r2b))])
    t0, t1, t2, t3 = p(0, 0, 1), p(10, 0, 2), p(0, 10, 3), p(0, 0, 4)
    case("join-a-ring-closing-at-another-z", line(t0, t1), join(line(t1, t2), line(t2, t3)),
         [piece("polygon", kept(*t0), kept(*t1), kept(*t2), kept(*t3))])
    # Ends 0,5 m apart joined within 1 m: the second's first vertex goes to the chain's end, with its own Z.
    w1 = p(F(21, 2), 0, 25)
    case("join-within-the-tolerance", line(j0, j1), join(line(w1, p(F(21, 2), 10, 30)), tolerance=1),
         [piece("polyline", kept(*j0), kept(*j1), kept(j1[0], j1[1], w1[2]), kept(F(21, 2), F(10), F(30)))])
    case("join-xy-lines", line(flat_a, flat_b), join(line(flat_b, p(10, 10))),
         [piece("polyline", kept(*flat_a), kept(*flat_b), kept(F(10), F(10), None))])

    # ── Tutamaç, a plane grip: the vertex moves in plan and keeps its Z; an edge's middle, dragged, is a new vertex
    # where it is let go: on the edge at the edge's Z there, off it without one, as a drawn point (docs/adr/0160 §4,
    # 9407 decision 8). A path's grips are its vertices, then its edges' middles ──
    case("grip-a-line-end", line(*up), {"kind": "grip", "index": 1, "to": [12, 3]},
         [piece("line", kept(*up[0]), kept(F(12), F(3), up[1][2]))])
    case("grip-a-path-vertex", path("polyline", [a, b, c]), {"kind": "grip", "index": 1, "to": [11, 1]},
         [piece("polyline", kept(*a), kept(F(11), F(1), b[2]), kept(*c))])
    case("grip-an-edge-middle", path("polyline", [a, b, c]), {"kind": "grip", "index": 4, "to": [12, 5]},
         [piece("polyline", kept(*a), kept(*b), made(F(12), F(5), None, None), kept(*c))])
    case("grip-an-edge-middle-on-the-edge", path("polyline", [a, b, c]), {"kind": "grip", "index": 4, "to": [10, 4]},
         [piece("polyline", kept(*a), kept(*b), on_segment(b, c, F(2, 5)), kept(*c))])
    # A ring of four: its closing edge, from its last vertex to its first, is edge 3, its middle grip 4 + 3.
    case("grip-a-closing-edge-middle", path("polygon", ring), {"kind": "grip", "index": 7, "to": [-2, 5]},
         [piece("polygon", *(kept(*v) for v in ring),
                made(F(-2), F(5), None, None))])
    case("grip-a-vertex-with-a-missing-z", path("polyline", [a, gap, c]), {"kind": "grip", "index": 1, "to": [10, 1]},
         [piece("polyline", kept(*a), kept(F(10), F(1), None), kept(*c))])
    case("grip-beside-a-missing-z", path("polyline", [a, gap, c]), {"kind": "grip", "index": 3, "to": [5, -2]},
         [piece("polyline", kept(*a), made(F(5), F(-2), None, None), kept(*gap), kept(*c))])
    case("grip-an-xy-path", path("polyline", [flat_a, flat_b, p(10, 10)]), {"kind": "grip", "index": 1, "to": [11, 1]},
         [piece("polyline", kept(*flat_a), kept(F(11), F(1), None), kept(F(10), F(10), None))])
    # Off a level path's edge too: the level is its vertices', and the place is not on it.
    case("grip-a-level-path", path("polyline", lv, level=True), {"kind": "grip", "index": 3, "to": [5, -2]},
         [piece("polyline", kept(*lv[0]), made(F(5), F(-2), None, None), kept(*lv[1]), kept(*lv[2]))])
    case("grip-a-level-path-on-the-edge", path("polyline", lv, level=True), {"kind": "grip", "index": 3, "to": [3, 0]},
         [piece("polyline", kept(*lv[0]), on_segment(lv[0], lv[1], F(3, 10)), kept(*lv[1]), kept(*lv[2]))])

    # ── Esnet: the vertices in the window move in plan, each with its Z; the others stay ──
    case("stretch-a-line-end", line(*up), {"kind": "stretch", "window": [[9, -1], [11, 1]], "by": [2, 3]},
         [piece("line", kept(*up[0]), kept(F(12), F(3), up[1][2]))])
    case("stretch-a-path", path("polyline", [a, b, c]), {"kind": "stretch", "window": [[9, -1], [11, 11]], "by": [1, 1]},
         [piece("polyline", kept(*a), kept(F(11), F(1), b[2]), kept(F(11), F(11), c[2]))])
    case("stretch-an-area", path("polygon", ring), {"kind": "stretch", "window": [[9, -1], [11, 11]], "by": [5, 0]},
         [piece("polygon", kept(*ring[0]), kept(F(15), F(0), ring[1][2]), kept(F(15), F(10), ring[2][2]),
                kept(*ring[3]))])
    case("stretch-a-level-path", path("polyline", lv, level=True),
         {"kind": "stretch", "window": [[-1, -1], [1, 1]], "by": [-2, 0]},
         [piece("polyline", kept(F(-2), F(0), lv[0][2]), kept(*lv[1]), kept(*lv[2]))])

    # ── Köşe ortaklığı (Topoloji): a neighbour's moved vertex keeps its Z, the move in plan; one added on its straight
    # edge takes the edge's Z there; one removed leaves the others theirs ──
    def topology(*changes):
        return {"kind": "topology", "changes": list(changes)}

    def at(v):
        """A change's point, written as the command writes it: an object."""
        return {"x": float(v[0]), "y": float(v[1])}

    def move(v, to):
        return {"kind": "move", "at": at(v), "to": at(to)}

    def add(u, w, q):
        return {"kind": "insert", "a": at(u), "b": at(w), "p": at(q)}

    def drop(v, before, after):
        return {"kind": "remove", "at": at(v), "prev": at(before), "next": at(after)}

    case("topology-move", path("polyline", [a, b, c]), topology(move(b, (11, 1))),
         [piece("polyline", kept(*a), kept(F(11), F(1), b[2]), kept(*c))])
    case("topology-insert-on-an-area", path("polygon", ring), topology(add(ring[1], ring[2], (10, 5))),
         [piece("polygon", kept(*ring[0]), kept(*ring[1]), on_segment(ring[1], ring[2], F(1, 2)), kept(*ring[2]),
                kept(*ring[3]))])
    case("topology-insert-on-a-line", line(*up), topology(add(up[0], up[1], (F(5, 2), 0))),
         [piece("polyline", kept(*up[0]), on_segment(*up, F(1, 4)), kept(*up[1]))])
    case("topology-remove", path("polyline", [a, d, b]), topology(drop(d, a, b)),
         [piece("polyline", kept(*a), kept(*b))])
    case("topology-insert-beside-a-missing-z", path("polyline", [a, gap, c]), topology(add(a, gap, (5, 0))),
         [piece("polyline", kept(*a), on_segment(a, gap, F(1, 2)), kept(*gap), kept(*c))])
    case("topology-insert-on-a-level-path", path("polyline", lv, level=True), topology(add(lv[0], lv[1], (4, 0))),
         [piece("polyline", kept(*lv[0]), on_segment(lv[0], lv[1], F(2, 5)), kept(*lv[1]), kept(*lv[2]))])
    # A neighbour's vertex put off its edge has no Z, as the edited object's (docs/adr/0160 §4).
    case("topology-insert-off-the-edge", path("polyline", [a, b, c]), topology(add(b, c, (12, 5))),
         [piece("polyline", kept(*a), kept(*b), made(F(12), F(5), None, None), kept(*c))])
    case("topology-xy", path("polyline", [flat_a, flat_b, p(10, 10)]), topology(add(flat_a, flat_b, (4, 0))),
         [piece("polyline", kept(*flat_a), kept(F(4), F(0), None), kept(*flat_b), kept(F(10), F(10), None))])

    # ── Bitişik alan with Topoloji: the new area's corner on the neighbour's edge is added to the neighbour with that
    # edge's Z there, the neighbour's corner on the new area's edge to the new area with its own Z (decision 50; the
    # new area's edge's there only where the neighbour has none); on an arc by angle ──
    new = [p(10, -2, 50), p(20, -2, 60), p(20, 8, 70), p(10, 8, 80)]
    case("adjoin-corners", path("polygon", ring), {"kind": "adjoin", "area": path("polygon", new)},
         [piece("polygon", kept(*ring[0]), kept(*ring[1]), on_segment(ring[1], ring[2], F(4, 5)), kept(*ring[2]),
                kept(*ring[3])),
          area(*(kept(*v) for v in new), kept(*ring[1]))])
    # The new area's corner (5, −5) on the half disc's arc, at half its sweep: halfway up by angle.
    tri = [p(5, -5, 100), p(5, -10, 100), p(15, -10, 100)]
    case("adjoin-on-an-arc", path("polygon", disc, bulges=[1.0, 0.0]), {"kind": "adjoin", "area": path("polygon", tri)},
         [piece("polygon", kept(*disc[0]), made(F(5), F(-5), F(4), arc_slope), kept(*disc[1])),
          area(*(kept(*v) for v in tri))])

    # ── Sürdür: the object's vertices keep their Zs; a drawn point is in plan, without one (the drawing's Z is GM-25's,
    # the mixture GM-24's) ──
    case("continue-a-path", path("polyline", [a, b, c]),
         {"kind": "continue", "fromFirst": False, "drawn": [xy(c), [20, 10], [20, 20]]},
         [piece("polyline", kept(*a), kept(*b), kept(*c), kept(F(20), F(10), None), kept(F(20), F(20), None))])
    case("continue-a-line-from-its-first-end", line(*up),
         {"kind": "continue", "fromFirst": True, "drawn": [xy(up[0]), [-5, 0], [-5, 5]]},
         [piece("polyline", kept(F(-5), F(5), None), kept(F(-5), F(0), None), kept(*up[0]), kept(*up[1]))])
    case("continue-an-xy-line", line(flat_a, flat_b),
         {"kind": "continue", "fromFirst": False, "drawn": [xy(flat_b), [10, 10]]},
         [piece("polyline", kept(*flat_a), kept(*flat_b), kept(F(10), F(10), None))])

    # ── Biçim değiştir on a path: a vertex kept keeps its Z, a meeting takes its edge's there; the sketch is drawn in
    # plan, its points without one ──
    case("reshape-a-path", path("polyline", [a, b, c]),
         {"kind": "reshape", "sketch": [[2, -1], [2, 2], [6, 2], [6, -1]]},
         [piece("polyline", kept(*a), on_segment(a, b, F(1, 5)), kept(F(2), F(2), None), kept(F(6), F(2), None),
                on_segment(a, b, F(3, 5)), kept(*b), kept(*c))])
    # One meeting, the sketch's snapped start: the shorter side goes, the sketch's longer side goes on from the cut.
    case("reshape-a-line-from-one-meeting", line(*up), {"kind": "reshape", "sketch": [[8, 0], [8, 5], [15, 5]]},
         [piece("polyline", kept(*up[0]), on_segment(*up, F(4, 5)), kept(F(8), F(5), None), kept(F(15), F(5), None))])
    case("reshape-an-xy-path", path("polyline", [flat_a, flat_b, p(10, 10)]),
         {"kind": "reshape", "sketch": [[2, -1], [2, 2], [6, 2], [6, -1]]},
         [piece("polyline", kept(*flat_a), kept(F(2), F(0), None), kept(F(2), F(2), None), kept(F(6), F(2), None),
                kept(F(6), F(0), None), kept(*flat_b), kept(F(10), F(10), None))])

    # ── Kenarı kaydır: the edge's two vertices slide in plan and keep their Zs, on a straight edge and on an arc ──
    case("edge-shift", path("polygon", ring), {"kind": "edge-shift", "ring": 0, "edge": 1, "distance": 2},
         [piece("polygon", kept(*ring[0]), kept(F(12), F(0), ring[1][2]), kept(F(12), F(10), ring[2][2]),
                kept(*ring[3]))])
    # A quarter disc about (0, 0): its arc 2 m out is the circle of radius 12, meeting the two radii at (12, 0) and
    # (0, 12). The arc's bulge, tan(π/8) = √2 − 1, is an input.
    sector = [p(0, 0, 1), p(10, 0, 2), p(0, 10, 3)]
    case("edge-shift-an-arc", path("polygon", sector, bulges=[0.0, math.sqrt(2) - 1, 0.0]),
         {"kind": "edge-shift", "ring": 0, "edge": 1, "distance": 2},
         [piece("polygon", kept(*sector[0]), kept(F(12), F(0), sector[1][2]), kept(F(0), F(12), sector[2][2]))])

    # A drawn point on the straight extension of the end edge has no Z either: it is the drawing's, not the edge's
    # (decision 10).
    case("continue-onto-the-extension", path("polyline", [a, b, c]),
         {"kind": "continue", "fromFirst": False, "drawn": [xy(c), [10, 20]]},
         [piece("polyline", kept(*a), kept(*b), kept(*c), kept(F(10), F(20), None))])

    # ── Toplu alan: a region's corner where lines end keeps their Z; where two lines cross in their middles it takes
    # the Z of the first line's edge in the drawing's order; XY line work closes an XY area ──
    g0, g1 = p(0, 0, 10), p(12, 0, 22)
    g2, g3, g4 = p(10, -2, 8), p(10, 10, 20), p(0, 10, 30)
    case("polygonize-line-work", line(g0, g1),
         {"kind": "polygonize", "others": [line(g2, g3), line(g3, g4), line(g4, g0)]},
         [area(kept(*g0), on_segment(g0, g1, F(5, 6)), kept(*g3), kept(*g4))])
    q0, q1, q2, q3 = p(0, 0), p(10, 0), p(10, 10), p(0, 10)
    case("polygonize-xy-line-work", line(q0, q1),
         {"kind": "polygonize", "others": [line(q1, q2), line(q2, q3), line(q3, q0)]},
         [area(kept(*q0), kept(*q1), kept(*q2), kept(*q3))])

    # ── Çizginin parçası: a cut takes its edge's Z there, a vertex inside keeps its own; a piece on one straight edge
    # is a line ──
    case("substring-across-a-vertex", path("polyline", [a, b, c]), {"kind": "substring", "from": 5, "to": 15},
         [piece("polyline", on_segment(a, b, F(1, 2)), kept(*b), on_segment(b, c, F(1, 2)))])
    case("substring-on-one-edge", path("polyline", [a, b, c]), {"kind": "substring", "from": 12, "to": 18},
         [piece("line", on_segment(b, c, F(1, 5)), on_segment(b, c, F(4, 5)))])

    # ── Rotayı kalibre et: a vertex put where a mark falls takes its edge's Z there; the route's own keep theirs ──
    case("calibrate-a-route", path("polyline", [a, b, c]), {"kind": "calibrate", "marks": [[5, 0, 0], [10, 5, 100]]},
         [piece("polyline", kept(*a), on_segment(a, b, F(1, 2)), kept(*b), on_segment(b, c, F(1, 2)), kept(*c))])

    # ── Far out on TM coordinates ──
    fa, fb, fc = far(F(1, 4), F(1, 8), F(10005, 10)), far(F(41, 4), F(1, 8), F(10105, 10)), far(F(41, 4), F(81, 8), 1012)
    case("far-break", line(fa, fb), {"kind": "break", "p1": xy(far(F(11, 4), F(1, 8))), "p2": xy(far(F(11, 4), F(1, 8)))},
         [piece("line", kept(*fa), on_segment(fa, fb, F(1, 4))),
          piece("line", on_segment(fa, fb, F(1, 4)), kept(*fb))])
    case("far-insert", path("polyline", [fa, fb, fc]), {"kind": "insert", "edge": 1, "at": xy(far(F(41, 4), F(41, 8)))},
         [piece("polyline", kept(*fa), kept(*fb), on_segment(fb, fc, F(1, 2)), kept(*fc))])
    case("far-chamfer", path("polyline", [fa, fb, fc]), {"kind": "chamfer", "index": 1, "d1": 1, "d2": 1},
         [piece("polyline", kept(*fa), on_segment(fb, fa, F(1, 10)), on_segment(fb, fc, F(1, 10)), kept(*fc))])
    case("far-extend", line(fa, fb),
         {"kind": "extend", "pick": xy(far(10, F(1, 8))), "boundary": [xy(far(F(61, 4), -5)), xy(far(F(61, 4), 5))]},
         [piece("line", kept(*fa), on_segment(fa, fb, F(3, 2)))])
    case("far-offset", line(fa, fb), {"kind": "offset", "distance": 1, "through": xy(far(5, 1))},
         [piece("line", kept(fa[0], fa[1] + 1, fa[2]), kept(fb[0], fb[1] + 1, fb[2]))])
    case("far-join", line(fa, fb), join(line(fb, fc)), [piece("polyline", kept(*fa), kept(*fb), kept(*fc))])
    # The middle of the edge fb → fc let go 1 m south, on the edge: its Z there; 1 m east, off it: none.
    case("far-grip", path("polyline", [fa, fb, fc]), {"kind": "grip", "index": 4, "to": xy(far(F(41, 4), F(33, 8)))},
         [piece("polyline", kept(*fa), kept(*fb), on_segment(fb, fc, F(2, 5)), kept(*fc))])
    case("far-grip-off-the-edge", path("polyline", [fa, fb, fc]),
         {"kind": "grip", "index": 4, "to": xy(far(F(45, 4), F(41, 8)))},
         [piece("polyline", kept(*fa), kept(*fb), made(EAST + F(45, 4), NORTH + F(41, 8), None, None), kept(*fc))])
    case("far-stretch", line(fa, fb), {"kind": "stretch", "window": [xy(far(10, -1)), xy(far(11, 1))], "by": [1, 2]},
         [piece("line", kept(*fa), kept(fb[0] + 1, fb[1] + 2, fb[2]))])
    far_ring = [far(0, 0, 1001), far(10, 0, 1002), far(10, 10, 1003), far(0, 10, 1004)]
    far_other = [far(5, 5, 1010), far(15, 5, 1020), far(15, 15, 1030), far(5, 15, 1040)]
    case("far-subtract", path("polygon", far_ring), {"kind": "subtract", "with": path("polygon", far_other)},
         [area(kept(*far_ring[0]), kept(*far_ring[1]), on_segment(far_ring[1], far_ring[2], F(1, 2)),
               kept(*far_other[0]), on_segment(far_ring[2], far_ring[3], F(1, 2)), kept(*far_ring[3]))])
    case("far-topology-insert", path("polyline", [fa, fb, fc]), topology(add(fb, fc, xy(far(F(41, 4), F(41, 8))))),
         [piece("polyline", kept(*fa), kept(*fb), on_segment(fb, fc, F(1, 2)), kept(*fc))])
    far_new = [far(10, -2, 1050), far(20, -2, 1060), far(20, 8, 1070), far(10, 8, 1080)]
    case("far-adjoin", path("polygon", far_ring), {"kind": "adjoin", "area": path("polygon", far_new)},
         [piece("polygon", kept(*far_ring[0]), kept(*far_ring[1]), on_segment(far_ring[1], far_ring[2], F(4, 5)),
                kept(*far_ring[2]), kept(*far_ring[3])),
          area(*(kept(*v) for v in far_new), kept(*far_ring[1]))])
    # A quarter turn about the place (EAST, NORTH): x′ = −y + (E + N), y′ = x + (N − E).
    turn = [0, 1, -1, 0, EAST + NORTH, NORTH - EAST]
    case("far-rotate", path("polyline", [fa, fb, fc]), {"kind": "transform", "m": affine(turn)},
         [piece("polyline", *(kept(*moved(turn, v)) for v in (fa, fb, fc)))])
    return out


def document() -> str:
    data = {
        "about": "The Zs an operation gives the vertices it keeps and makes (docs/adr/9407 §3); "
                 "scripts/fixtures/xyz_cases.py, exact fractions, no KentOS code.",
        "cases": cases(),
    }
    return json.dumps(data, indent=1, ensure_ascii=False) + "\n"


def main() -> int:
    text = document()
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT.relative_to(ROOT)} differs; run scripts/fixtures/xyz_cases.py", file=sys.stderr)
            return 1
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(json.loads(text)['cases'])} cases")
    return 0


if __name__ == "__main__":
    sys.exit(main())
