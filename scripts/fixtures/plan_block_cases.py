"""The shared cases of a zoning plan's blocks (docs/adr/9255 §3-§5): what the roads of a plan leave of its boundary.

    python3 scripts/fixtures/plan_block_cases.py           # writes the file
    python3 scripts/fixtures/plan_block_cases.py --check   # writes nothing; compares

Writes fixtures/plan-blocks/v1/cases.json. The rules are written here from the ADR on their own, not from an
implementation's output; the geometry core (crates/shared/geometry-core, `planBlocks`) is held to them within 1e-6 m.

No area is cut from another here. Each case says by hand which sides every block has, going round it with the block on
the left: a road's left or right side, the rim of a turning circle, the plan's boundary, a drawn area's edge, a dividing
line; and what stands between one side and the next: nothing, an arc or a cut. The program only meets one side with the
next (two lines, a line and a circle, two circles) and makes the corner there:

- A road's side is its centre line moved half its width to that side: a line stays a line, an arc a circle about the
  same centre. The block on a road's left runs with the road, the one on its right against it.
- A corner rounded with r: the circle of radius r that touches both sides, its centre r to the left of each (the block
  is on the left); it runs from the one touching point to the other.
- A corner cut by a and b: the point a along the first side from the corner and the one b along the next, joined
  straight; each side's distance is by the width of the road it faces.
- A corner that turns by less than 30 degrees is a bend of the roads' line, not a corner: nothing stands there.
- Corners that need more of a side than it has shrink by one factor: between two right angles a side of length L gives
  two corners of r the factor L / 2r.
- A block's ring starts at its lowest vertex (the least x, then the least y, to a tenth of a millimetre); blocks are in
  the order of those vertices, holes run the other way round.
"""
import json
import crmath as math  # correctly rounded: the same digits on every system (docs/adr/9303)
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/plan-blocks/v1/cases.json"


def P(p):
    return {"x": p[0], "y": p[1]}


# ── Sides ───────────────────────────────────────────────────────────────────────────────────────────────────────────


def line(a, b):
    """The directed line through a and b."""
    l = math.hypot(b[0] - a[0], b[1] - a[1])
    return ("line", a, ((b[0] - a[0]) / l, (b[1] - a[1]) / l))


def circle(c, r, ccw=True):
    return ("circle", c, r, ccw)


def left(a, b, w):
    """The left side of a straight road from a to b, w wide, with the block on it."""
    _, p, u = line(a, b)
    q = (p[0] - u[1] * w / 2, p[1] + u[0] * w / 2)
    return ("line", q, u)


def right(a, b, w):
    """The right side: the block on it runs against the road."""
    return left(b, a, w)


def within(side, d):
    """The side moved d to its left: where the centres of corners of radius d lie."""
    if side[0] == "line":
        _, p, u = side
        return ("line", (p[0] - u[1] * d, p[1] + u[0] * d), u)
    _, c, r, ccw = side
    return ("circle", c, r - d if ccw else r + d, ccw)


def meet(s, t, near):
    """Where two sides cross; of two crossings the one nearer to `near`."""
    if s[0] == "circle" and t[0] == "line":
        s, t = t, s
    if s[0] == "line" and t[0] == "line":
        (_, p, u), (_, q, v) = s, t
        den = u[0] * v[1] - u[1] * v[0]
        k = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / den
        return (p[0] + k * u[0], p[1] + k * u[1])
    if s[0] == "line":
        (_, p, u), (_, c, r, _) = s, t
        m = (c[0] - p[0]) * u[0] + (c[1] - p[1]) * u[1]
        f = (p[0] + m * u[0], p[1] + m * u[1])
        h = math.sqrt(max(0.0, r * r - ((f[0] - c[0]) * (f[0] - c[0]) + (f[1] - c[1]) * (f[1] - c[1]))))
        both = [(f[0] + k * u[0], f[1] + k * u[1]) for k in (-h, h)]
    else:
        (_, c, r, _), (_, d, q, _) = s, t
        l = math.hypot(d[0] - c[0], d[1] - c[1])
        a = (r * r - q * q + l * l) / (2 * l)
        h = math.sqrt(max(0.0, r * r - a * a))
        ux, uy = (d[0] - c[0]) / l, (d[1] - c[1]) / l
        both = [(c[0] + a * ux - k * uy, c[1] + a * uy + k * ux) for k in (-h, h)]
    return min(both, key=lambda x: math.hypot(x[0] - near[0], x[1] - near[1]))


def foot(side, p):
    """Where a circle about p touches the side."""
    if side[0] == "line":
        _, q, u = side
        m = (p[0] - q[0]) * u[0] + (p[1] - q[1]) * u[1]
        return (q[0] + m * u[0], q[1] + m * u[1])
    _, c, r, _ = side
    l = math.hypot(p[0] - c[0], p[1] - c[1])
    return (c[0] + (p[0] - c[0]) / l * r, c[1] + (p[1] - c[1]) / l * r)


def arc_bulge(c, a, b, ccw):
    """The bulge of the arc about c from a to b."""
    t = math.atan2(b[1] - c[1], b[0] - c[0]) - math.atan2(a[1] - c[1], a[0] - c[0])
    if ccw and t <= 0:
        t += 2 * math.pi
    if not ccw and t >= 0:
        t -= 2 * math.pi
    return math.tan(t / 4)


def ring(sides):
    """A block's ring: each entry (side, corner after it, where that corner is about); "here": the side goes on, with a
    vertex at that place."""
    n = len(sides)
    corners = []
    for i in range(n):
        side, corner, near = sides[i]
        after = sides[(i + 1) % n][0]
        if corner == "here":
            corners.append((near, near, 0.0))
            continue
        v = meet(side, after, near)
        if corner is None:
            corners.append((v, v, 0.0))
            continue
        kind, size, *rest = corner
        if kind == "round":
            c = meet(within(side, size), within(after, size), v)
            a, b = foot(side, c), foot(after, c)
            corners.append((a, b, arc_bulge(c, a, b, True)))
        else:
            assert side[0] == after[0] == "line", "a cut between straight sides"
            (u, w) = (side[2], after[2])
            then = rest[0]
            corners.append(((v[0] - u[0] * size, v[1] - u[1] * size), (v[0] + w[0] * then, v[1] + w[1] * then), 0.0))
    pts, bulges = [], []
    for i in range(n):
        # Corner i stands after side i; side i + 1 runs from it to the next.
        (a, b, bulge), after = corners[i], sides[(i + 1) % n][0]
        if a != b:
            pts.append(a)
            bulges.append(bulge)
        end = corners[(i + 1) % n][0]
        if math.hypot(end[0] - b[0], end[1] - b[1]) < 1e-9 and n > 1 and a != b:
            # The two corners share the whole side: they meet in one point.
            continue
        pts.append(b)
        bulges.append(arc_bulge(after[1], b, end, after[3]) if after[0] == "circle" else 0.0)
    return lowest(pts, bulges)


def order(p):
    """A place to a tenth of a millimetre, halves up."""
    return (math.floor(p[0] * 1e4 + 0.5), math.floor(p[1] * 1e4 + 0.5))


def first(r):
    return order((r["pts"][0]["x"], r["pts"][0]["y"]))


def lowest(pts, bulges):
    k = min(range(len(pts)), key=lambda i: order(pts[i]))
    pts, bulges = pts[k:] + pts[:k], bulges[k:] + bulges[:k]
    out = {"pts": [P(p) for p in pts]}
    if any(bulges):
        out["bulges"] = bulges
    return out


def polygon(*pts):
    return lowest(list(pts), [0.0] * len(pts))


def area(outer, *holes):
    return {"outer": outer, "holes": sorted(holes, key=first)}


def drawn(*pts):
    """An area as the plan has it (the boundary, a drawn area)."""
    return {"outer": {"pts": [P(p) for p in pts]}, "holes": []}


def road(w, *pts, bulges=None, closed=False, turns=(0.0, 0.0), corners=True):
    out = {"pts": [P(p) for p in pts], "closed": closed, "width": w, "turns": list(turns), "corners": corners}
    if bulges:
        out["bulges"] = bulges
    return out


def cut(*pts, bulges=None):
    out = {"pts": [P(p) for p in pts]}
    if bulges:
        out["bulges"] = bulges
    return out


# ── Rules ───────────────────────────────────────────────────────────────────────────────────────────────────────────

# Below 12 m a corner of 5 m, below 16 m 8 m, from there 10 m; rounded by the larger of the two roads' measures.
ROUND = {"round": True, "steps": [{"below": 12.0, "size": 5.0}, {"below": 16.0, "size": 8.0}], "beyond": 10.0}
# Cut, as a development area's corners are: 5 m back where the road is narrower than 20 m, 7 m where it is not.
CUTS = {"round": False, "steps": [{"below": 20.0, "size": 5.0}], "beyond": 7.0}
NONE = {"round": False, "steps": [], "beyond": 0.0}
R5, R8, R10 = ("round", 5.0), ("round", 8.0), ("round", 10.0)

CASES = []


def case(name, want, roads=(), boundary=(), fixed=(), cuts=(), rule=ROUND, outline=(), crumbs=0, corners=(0, 0)):
    want = sorted(want, key=lambda a: first(a["outer"]))
    CASES.append({"name": name, "roads": list(roads), "boundary": list(boundary), "fixed": list(fixed), "cuts": list(cuts),
                  "rule": rule, "want": {"blocks": want, "outline": list(outline), "crumbs": crumbs, "corners": list(corners)}})


def box(x0, y0, x1, y1):
    return drawn((x0, y0), (x1, y0), (x1, y1), (x0, y1))


def build():
    W, H = 200.0, 120.0
    # The boundary's sides, the plan on their left.
    south, east = line((0, 0), (W, 0)), line((W, 0), (W, H))
    north, west = line((W, H), (0, H)), line((0, H), (0, 0))
    B = [box(0, 0, W, H)]
    S = lambda side, corner=None, near=(0.0, 0.0): (side, corner, near)

    case("bir yol sınırı boydan boya böler", [
        area(polygon((0, 0), (W, 0), (W, 55), (0, 55))), area(polygon((0, 65), (W, 65), (W, H), (0, H)))],
        roads=[road(10, (0, 60), (W, 60))], boundary=B)

    def crossing(corner, h=((0, 60), (W, 60)), v=((80, 0), (80, H)), wh=10, wv=20, other=None):
        """The four blocks round two roads that cross, each with one corner between them: `corner` where the block goes
        round it from the second road to the first, `other` from the first to the second."""
        (a, b), (c, d) = h, v
        other = other or corner
        return [
            area(ring([S(south), S(left(c, d, wv), corner), S(right(a, b, wh)), S(west)])),
            area(ring([S(south), S(east), S(right(a, b, wh), other), S(right(c, d, wv))])),
            area(ring([S(left(a, b, wh)), S(east), S(north), S(right(c, d, wv), corner)])),
            area(ring([S(left(a, b, wh), other), S(left(c, d, wv)), S(north), S(west)])),
        ]

    two = [road(10, (0, 60), (W, 60)), road(20, (80, 0), (80, H))]
    case("iki yol dik kesişir, köşeler yuvarlanır", crossing(R10), roads=two, boundary=B, corners=(4, 0))
    case("köşeler kırılır, her kenar kendi yoluna göre", crossing(("cut", 7.0, 5.0), other=("cut", 5.0, 7.0)), roads=two,
         boundary=B, rule=CUTS, corners=(4, 0))
    case("köşe kuralı yok", crossing(None), roads=two, boundary=B, rule=NONE)
    case("yaya yolunun köşeleri kırılmaz", crossing(None, wv=3), boundary=B, rule=CUTS,
         roads=[road(10, (0, 60), (W, 60)), road(3, (80, 0), (80, H), corners=False)])
    slant = ((60, 0), (110, H))
    case("iki yol çapraz kesişir", crossing(R8, v=slant, wv=12), roads=[road(10, (0, 60), (W, 60)), road(12, *slant)],
         boundary=B, corners=(4, 0))

    # A road that ends on another: the far side of the other road is whole, wherever the hand stopped.
    main, end = ((0, 60), (W, 60)), ((80, 0), (80, 60))
    tee = [
        area(ring([S(south), S(left(*end, 15), R8), S(right(*main, 10)), S(west)])),
        area(ring([S(south), S(east), S(right(*main, 10), R8), S(right(*end, 15))])),
        area(polygon((0, 65), (W, 65), (W, H), (0, H))),
    ]
    for name, y in (("bir yol öbürünün aksında biter", 60.0), ("yolun ucu öbürünün içinde, aksına varmadan", 57.0),
                    ("yolun ucu öbürüne varmadan biter", 50.0), ("yolun ucu öbürünü az geçer", 68.0)):
        case(name, tee, roads=[road(10, *main), road(15, (80, 0), (80, y))], boundary=B, corners=(2, 0))

    # 13 m short of the other's edge is more than half the road's own width: the road ends there, flat.
    case("yolun ucu öbüründen uzakta biter", [
        area(ring([S(south), S(line((72.5, 0), (72.5, 42))), S(line((72.5, 42), (87.5, 42))), S(line((87.5, 42), (87.5, 0))),
                   S(south), S(east), S(right(*main, 10)), S(west)])),
        area(polygon((0, 65), (W, 65), (W, H), (0, H)))],
        roads=[road(10, *main), road(15, (80, 0), (80, 42))], boundary=B)

    # A wide road that ends on a narrow one at a slant: nothing of its flat end beyond the narrow one.
    wide = ((20, 0), (100, 60))
    case("geniş yol dar yolda eğik biter", [
        # Its left side meets the west edge: the boundary's corner is under the road.
        area(ring([S(left(*wide, 30), R10), S(right(*main, 6)), S(west)])),
        area(ring([S(south), S(east), S(right(*main, 6), R10), S(right(*wide, 30))])),
        area(polygon((0, 63), (W, 63), (W, H), (0, H)))],
        roads=[road(6, *main), road(30, *wide)], boundary=B, corners=(2, 0))

    # A bend: the inner side's corner is made, the outer side's is the two sides' own.
    case("yol köşe yapar", [
        area(ring([S(south), S(right((100, 60), (100, 0), 10), R5), S(right((0, 60), (100, 60), 10)), S(west)])),
        area(ring([S(left((0, 60), (100, 60), 10)), S(left((100, 60), (100, 0), 10)), S(south), S(east), S(north), S(west)]))],
        roads=[road(10, (0, 60), (100, 60), (100, 0))], boundary=B, corners=(1, 0))

    # Three roads of three widths from one point.
    v = (90.0, 50.0)
    case("üç yol bir noktada buluşur", [
        area(ring([S(south), S(left((90, 0), v, 20), R10), S(right((0, 60), v, 10)), S(west)])),
        area(ring([S(south), S(east), S(right(v, (W, 90), 12), R10), S(right((90, 0), v, 20))])),
        # The north side turns by 26 degrees only.
        area(ring([S(left((0, 60), v, 10)), S(left(v, (W, 90), 12)), S(east), S(north), S(west)]))],
        roads=[road(10, (0, 60), v), road(20, (90, 0), v), road(12, v, (W, 90))], boundary=B, corners=(2, 0))

    # An arc: a quarter circle about (0, 0) of radius 80 from (80, 0) to (0, 80), crossed by a straight road.
    quarter = road(10, (80, 0), (0, 80), bulges=[math.tan(math.pi / 8), 0.0])
    o = (0.0, 0.0)
    through = ((0, 40), (W, 40))
    case("yay biçimli yol düz yolu keser", [
        area(ring([S(south, None, (75, 0)), S(circle(o, 75), R5, (65, 35)), S(right(*through, 10)), S(west)])),
        area(ring([S(left(*through, 10), R5, (60, 45)), S(circle(o, 75), None, (0, 75)), S(west)])),
        area(ring([S(south), S(east), S(right(*through, 10), R5, (77, 35)), S(circle(o, 85, False), None, (85, 0))])),
        area(ring([S(left(*through, 10)), S(east), S(north), S(west, None, (0, 85)), S(circle(o, 85, False), R5, (72, 45))]))],
        roads=[quarter, road(10, *through)], boundary=B, corners=(4, 0))

    # A roundabout: a closed ring road with its island, two roads that end on its centre line.
    c = (100.0, 60.0)
    ring_road = road(12, (70, 60), (130, 60), bulges=[1.0, 1.0], closed=True)
    rim = circle(c, 36, False)
    case("dönel kavşak", [
        area({"pts": [P((76, 60)), P((124, 60))], "bulges": [1.0, 1.0]}),
        area(ring([S(south), S(east), S(right((130, 60), (W, 60), 10), R8, (135, 55)), S(rim, R8, (65, 55)),
                   S(right((0, 60), (70, 60), 10)), S(west)])),
        area(ring([S(left((0, 60), (70, 60), 10), R8, (65, 65)), S(rim, R8, (135, 65)), S(left((130, 60), (W, 60), 10)),
                   S(east), S(north), S(west)]))],
        roads=[ring_road, road(10, (0, 60), (70, 60)), road(10, (130, 60), (W, 60))], boundary=B, corners=(4, 0))

    # A dead end with a turning circle, its neck's corners made between the road and its own circle; the circle has a
    # vertex where the road's centre line leaves it.
    t = (80.0, 70.0)
    case("çıkmaz yolun dönüş alanı", [
        area(ring([S(south), S(left((80, 0), t, 7), R5, (76.5, 62)), S(circle(t, 9, False), "here", (80.0, 79.0)),
                   S(circle(t, 9, False), R5, (83.5, 62)),
                   S(right((80, 0), t, 7)), S(south), S(east), S(north), S(west)]))],
        roads=[road(7, (80, 0), t, turns=(0.0, 9.0))], boundary=B, corners=(2, 0))

    # Areas drawn by hand: one inside a block is its hole, one at a corner takes the corner.
    case("elle çizilmiş alan adanın içinde", [
        area(polygon((0, 0), (W, 0), (W, 55), (0, 55)), polygon((20, 10), (20, 30), (60, 30), (60, 10))),
        area(polygon((0, 65), (W, 65), (W, H), (0, H)))],
        roads=[road(10, (0, 60), (W, 60))], boundary=B, fixed=[box(20, 10, 60, 30)])
    sw, se, ne, nw = crossing(R10)
    taken = ring([S(south), S(line((40, 0), (40, 30))), S(line((40, 30), (70, 30))), S(left((80, 0), (80, H), 20), R10),
                  S(right(*main, 10)), S(west)])
    case("elle çizilmiş alan yola dayanır", [area(taken), se, ne, nw], roads=two, boundary=B, fixed=[box(40, 0, 70, 30)],
         corners=(4, 0))

    # Dividing lines: across the block; short of both its edges (they go on); one that meets another.
    halves = [area(polygon((0, 0), (120, 0), (120, H), (0, H))), area(polygon((120, 0), (W, 0), (W, H), (120, H)))]
    case("çizgi sınırı böler", halves, boundary=B, cuts=[cut((120, 0), (120, H))])
    case("bölme çizgisinin uçları ada kenarına varır", halves, boundary=B, cuts=[cut((120, 30), (120, 70))])
    case("bölme çizgisi öbürüne varır", [
        halves[0], area(polygon((120, 0), (W, 0), (W, 50), (120, 50))),
        area(polygon((120, 50), (W, 50), (W, H), (120, H)))],
        boundary=B, cuts=[cut((120, 0), (120, H)), cut((150, 50), (170, 50))])
    case("bölme çizgisi yolu değil adaları böler", [
        area(polygon((0, 0), (120, 0), (120, 55), (0, 55))), area(polygon((120, 0), (W, 0), (W, 55), (120, 55))),
        area(polygon((0, 65), (120, 65), (120, H), (0, H))), area(polygon((120, 65), (W, 65), (W, H), (120, H)))],
        roads=[road(10, (0, 60), (W, 60))], boundary=B, cuts=[cut((120, 0), (120, H))])

    # Without a boundary: what the roads close round is a block, the rest is the roads' outer edge.
    loop = [(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)]
    inner = [(left(a, b, 10)) for a, b in zip(loop, loop[1:] + loop[:1])]
    case("sınır yokken yolların çevirdiği ada", [area(ring([S(s, R5) for s in inner]))],
         roads=[road(10, *loop, closed=True)], outline=[polygon((-5, -5), (105, -5), (105, 65), (-5, 65))], corners=(4, 0))
    four = [road(10, a, b) for a, b in zip(loop, loop[1:] + loop[:1])]
    case("dört ayrı yol aynı adayı çevirir", [area(ring([S(s, R5) for s in inner]))],
         roads=four, outline=[polygon((-5, -5), (105, -5), (105, 65), (-5, 65))], corners=(4, 0))

    # A block 6 m deep between two roads: the corners shrink to 3 m, by 6 / (5 + 5).
    case("köşelere yer yoksa küçülür", [
        area(ring([S(south), S(left((80, 0), (80, H), 10), R5), S(right((0, 49), (W, 49), 10)), S(west)])),
        area(ring([S(south), S(east), S(right((0, 49), (W, 49), 10), R5), S(right((80, 0), (80, H), 10))])),
        area(ring([S(left((0, 49), (W, 49), 10), ("round", 3.0)), S(left((80, 0), (80, H), 10), ("round", 3.0)), S(right((0, 65), (W, 65), 10)), S(west)])),
        area(ring([S(left((0, 49), (W, 49), 10)), S(east), S(right((0, 65), (W, 65), 10), ("round", 3.0)), S(right((80, 0), (80, H), 10), ("round", 3.0))])),
        area(ring([S(left((0, 65), (W, 65), 10), R5), S(left((80, 0), (80, H), 10)), S(north), S(west)])),
        area(ring([S(left((0, 65), (W, 65), 10)), S(east), S(north), S(right((80, 0), (80, H), 10), R5)]))],
        roads=[road(10, (0, 49), (W, 49)), road(10, (0, 65), (W, 65)), road(10, (80, 0), (80, H))], boundary=B, corners=(4, 4))

    # The boundary slanted to the road: its flat end's corners lie on the boundary, not short of it.
    E = [drawn((0, 0), (W, 0), (W + 60, H), (0, H))]
    case("yol eğik sınırda biter", [
        area(polygon((0, 0), (W, 0), (W + 27.5, 55), (0, 55))), area(polygon((0, 65), (W + 32.5, 65), (W + 60, H), (0, H)))],
        roads=[road(10, (0, 60), (W + 30, 60))], boundary=E)

    # A boundary with a hole (a place the plan leaves out).
    holed = [{"outer": {"pts": [P(p) for p in ((0, 0), (W, 0), (W, H), (0, H))]},
              "holes": [{"pts": [P(p) for p in ((20, 80), (20, 100), (60, 100), (60, 80))]}]}]
    case("delikli plan sınırı", [
        area(polygon((0, 0), (W, 0), (W, 55), (0, 55))),
        area(polygon((0, 65), (W, 65), (W, H), (0, H)), polygon((20, 80), (20, 100), (60, 100), (60, 80)))],
        roads=[road(10, (0, 60), (W, 60))], boundary=holed)

    # The same crossing where a national grid has its numbers.
    at = (486532.25, 4423118.5)
    moved = lambda p: (p[0] + at[0], p[1] + at[1])
    m = lambda a, b: (moved(a), moved(b))
    far = crossing(R10)
    for a in far:
        a["outer"]["pts"] = [P(moved((p["x"], p["y"]))) for p in a["outer"]["pts"]]
    case("ülke koordinatlarında kesişme", far,
         roads=[road(10, *m((0, 60), (W, 60))), road(20, *m((80, 0), (80, H)))],
         boundary=[drawn(*(moved(p) for p in ((0, 0), (W, 0), (W, H), (0, H))))], corners=(4, 0))

    # A road of three stretches in one line: its vertices make no vertex on a block, and no corner is short of room.
    case("düz giden yolun köşesiz noktaları", crossing(R10), boundary=B, corners=(4, 0),
         roads=[road(10, (0, 60), (68, 60), (92, 60), (W, 60)), road(20, (80, 0), (80, 52), (80, H))])
    return CASES


def main():
    text = json.dumps({"version": 1, "cases": build()}, ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        if OUT.read_text(encoding="utf-8") != text:
            raise SystemExit("plan block cases differ: run scripts/fixtures/plan_block_cases.py")
        print("plan block cases match")
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(CASES)} cases written")


if __name__ == "__main__":
    main()
