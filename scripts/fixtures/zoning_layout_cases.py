#!/usr/bin/env python3
"""The shared cases of `cad.zoning.parcels.layout` (Parsellere böl), docs/adr/9255 §18, without KentOS code.

    python3 scripts/fixtures/zoning_layout_cases.py           # writes the file
    python3 scripts/fixtures/zoning_layout_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.parcels.layout.json. The plan is zoning_roads_cases.py's boundary with one road
10 m wide at x = 100; the blocks are convex, so a parcel is the block clipped by half-planes. What the ADR says, by hand:

- The front is the edge given, else the longest edge facing a road (its middle half the road's width from the axis;
  the first of equals), else the longest. u runs along it, n into the block (towards its centroid).
- The block's extent along u is cut square to it: `spread` makes ⌊extent / frontage⌋ equal strips, `last` cuts every
  frontage and gives the rest to the last strip, `separate` cuts every frontage and keeps the rest a strip of its own.
  Two rows: cut along the middle of the depth too.
- A parcel's ring runs counter-clockwise from its lowest vertex (least x, then least y). The parcels are numbered from 1
  clockwise round the block (the front row along the front, the back row back), from the parcel farthest north-west
  (the greatest y − x of its centroid; AADHY m.21), on the layer `parsel`, with Ada, Mahalle and
  Pafta from the block, Nitelik Arsa, Tapu alanı empty, Parsel and the label the number.
- PAİY m.6's least, for dwellings and commerce: frontage 6 m (≤ 4 storeys; + 0.60 a storey above 4; 12 m from 10)
  plus side gardens (ayrık 2, ikiz and blok 1, bitişik none; 3 m + 0.50 a storey above 4); depth 13 m + the front
  garden (OnCekme, else 5). Industry 30 m, fuel 40 m. A parcel below is named in a warning.
"""

import copy
import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.parcels.layout.json"
P, W, H = zr.P, zr.W, zr.H
ROAD = ((100.0, 0.0), (100.0, H), 10.0)
BLOCK = [(0.0, 0.0), (95.0, 0.0), (95.0, 100.0), (0.0, 100.0)]
CUT_BLOCK = zr.block_ring(0, 0, 95, 45, {"ur": (5, 5)})
# A block whose far edge runs slanted: equal areas are not equal widths.
SLANTED = [(0.0, 0.0), (95.0, 0.0), (95.0, 100.0), (30.0, 100.0)]
ATTRS = {"KararKimlik": "K1", "Kullanim": "gelisme-konut", "Nizam": "A", "KatAdedi": "3", "Ada": "101"}
EPS = 1e-9


def layers(locked=False, parcels=False):
    out = zr.layers()
    if locked or parcels:
        out.append({**zc.node("parsel", "Parsel sınırı"), "locked": locked})
    return out


# A side road along the block's north edge (docs/adr/9255 §34): the parcels at that end are corner parcels.
SIDE = ((0.0, 105.0), (200.0, 105.0), 10.0)


def setup(ring=None, attrs=None, extra=(), locked=False, side=False):
    ents = [zr.boundary(1), zr.road_entity(2, [ROAD[0], ROAD[1]], ROAD[2]),
            zr.block(3, ring or BLOCK, dict(ATTRS if attrs is None else attrs))]
    ents += list(extra)
    if side:
        ents.append(zr.road_entity(9, [SIDE[0], SIDE[1]], SIDE[2]))
    return zr.setup(ents, layer_tree=layers(locked, bool(extra)))


# ── Geometry ──────────────────────────────────────────────────────────────────────────────────────────────────


def shoelace(r):
    return sum(r[i][0] * r[(i + 1) % len(r)][1] - r[(i + 1) % len(r)][0] * r[i][1] for i in range(len(r))) / 2.0


def centroid(r):
    a = shoelace(r)
    cx = sum((r[i][0] + r[(i + 1) % len(r)][0]) * (r[i][0] * r[(i + 1) % len(r)][1] - r[(i + 1) % len(r)][0] * r[i][1])
             for i in range(len(r))) / (6 * a)
    cy = sum((r[i][1] + r[(i + 1) % len(r)][1]) * (r[i][0] * r[(i + 1) % len(r)][1] - r[(i + 1) % len(r)][0] * r[i][1])
             for i in range(len(r))) / (6 * a)
    return cx, cy


def clip(poly, f, keep):
    """The polygon where f(p) keeps (≥ 0 for keep=+1, ≤ 0 for -1): Sutherland–Hodgman against one line."""
    out = []
    for i in range(len(poly)):
        p, q = poly[i], poly[(i + 1) % len(poly)]
        fp, fq = keep * f(p), keep * f(q)
        if fp >= -EPS:
            out.append(p)
        if (fp > EPS and fq < -EPS) or (fp < -EPS and fq > EPS):
            k = fp / (fp - fq)
            out.append((p[0] + k * (q[0] - p[0]), p[1] + k * (q[1] - p[1])))
    return out


def tidy(r):
    """Without repeated or straight-through vertices, counter-clockwise from the lowest vertex."""
    pts = []
    for p in r:
        if not pts or abs(p[0] - pts[-1][0]) > 1e-7 or abs(p[1] - pts[-1][1]) > 1e-7:
            pts.append(p)
    if len(pts) > 1 and abs(pts[0][0] - pts[-1][0]) <= 1e-7 and abs(pts[0][1] - pts[-1][1]) <= 1e-7:
        pts.pop()
    changed = True
    while changed and len(pts) > 3:
        changed = False
        for i in range(len(pts)):
            a, b, c = pts[i - 1], pts[i], pts[(i + 1) % len(pts)]
            if abs((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])) < 1e-7:
                pts.pop(i)
                changed = True
                break
    if shoelace(pts) < 0:
        pts.reverse()
    pts = [(zr.plain(x), zr.plain(y)) for x, y in ((round(x, 9), round(y, 9)) for x, y in pts)]
    return zr.lowest_first(pts)


def seg_dist(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    l2 = dx * dx + dy * dy
    k = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2)) if l2 > 0 else 0.0
    return math.hypot(p[0] - (a[0] + k * dx), p[1] - (a[1] + k * dy))


def least(attrs):
    use = attrs.get("Kullanim", "")
    num = lambda k: float(attrs[k].replace(",", ".")) if k in attrs else None  # noqa: E731
    front = num("OnCekme")
    depth = 13.0 + (front if front is not None else 5.0)
    if use.startswith("sanayi") or use == "kucuk-sanayi":
        return 30.0, depth
    if use == "akaryakit":
        return 40.0, depth
    if use not in ("konut", "gelisme-konut", "yerlesik-konut", "ticaret", "ticaret-konut", "ticaret-turizm",
                   "ticaret-turizm-konut"):
        return None
    storeys = max(num("KatAdedi") or 4.0, 1.0)
    above = max(storeys - 4.0, 0.0)
    base = 12.0 if storeys >= 10 else 6.0 + 0.6 * above
    side = 3.0 + 0.5 * above
    sides = {"B": 0.0, "I": 1.0, "BL": 1.0}.get(attrs.get("Nizam", ""), 2.0)
    return base + sides * side, depth


def least_corner(attrs):
    """PAİY m.6/2: a corner parcel takes the front garden in place of the side garden on its road side."""
    lst = least(attrs)
    if lst is None:
        return None
    use = attrs.get("Kullanim", "")
    if use.startswith("sanayi") or use == "kucuk-sanayi" or use == "akaryakit" or attrs.get("Nizam") == "B":
        return lst[0]
    num = lambda k: float(attrs[k].replace(",", ".")) if k in attrs else None  # noqa: E731
    storeys = max(num("KatAdedi") or 4.0, 1.0)
    side = 3.0 + 0.5 * max(storeys - 4.0, 0.0)
    front = num("OnCekme") if num("OnCekme") is not None else 5.0
    return lst[0] - side + front


def faces(a, b, roads):
    m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    return any(abs(seg_dist(m, ra, rb) - w / 2) < 0.05 for ra, rb, w in roads)


def layout(ring, attrs, frontage, front=None, rows=1, remainder="spread", area=None, roads=(ROAD,), wider=False):
    n = len(ring)
    length = lambda i: math.dist(ring[i], ring[(i + 1) % n])  # noqa: E731
    if front is None:
        facing = [i for i in range(n) if faces(ring[i], ring[(i + 1) % n], roads)]
        pool = facing or list(range(n))
        front = pool[0]
        for i in pool[1:]:
            if length(i) > length(front):
                front = i
    a, b = ring[front], ring[(front + 1) % n]
    L = length(front)
    ux, uy = (b[0] - a[0]) / L, (b[1] - a[1]) / L
    c = centroid(ring)
    nx, ny = (-uy, ux) if (c[0] - a[0]) * -uy + (c[1] - a[1]) * ux >= 0 else (uy, -ux)
    s = lambda p: (p[0] - a[0]) * ux + (p[1] - a[1]) * uy  # noqa: E731
    t = lambda p: (p[0] - a[0]) * nx + (p[1] - a[1]) * ny  # noqa: E731
    smin, smax = min(map(s, ring)), max(map(s, ring))
    tmin, tmax = min(map(t, ring)), max(map(t, ring))
    span = smax - smin
    if area is not None:
        # The cuts where the block's area before them reaches the running totals (docs/adr/9255 §33), by halving.
        total = abs(shoelace(ring))
        strip = area * rows
        whole = max(math.floor(total / strip + 1e-9), 1)
        if remainder == "spread":
            goals = [k * total / whole for k in range(1, whole)]
        elif remainder == "last":
            goals = [k * strip for k in range(1, whole)]
        else:
            goals = [k * strip for k in range(1, whole + 1) if total - k * strip > 1e-6 * total]

        def before(c):
            part = clip(list(ring), lambda p_: s(p_) - c, -1)
            return abs(shoelace(part)) if len(part) >= 3 else 0.0

        cuts = []
        for goal in goals:
            lo, hi = smin, smax
            for _ in range(200):
                mid = (lo + hi) / 2
                if before(mid) < goal:
                    lo = mid
                else:
                    hi = mid
            cuts.append((lo + hi) / 2)
    else:
        extra = 0.0
        if wider and least(attrs) is not None:
            extra = max(least_corner(attrs) - least(attrs)[0], 0.0)

        def end_faces(at_end):
            return any(at_end(ring[i]) and at_end(ring[(i + 1) % n]) and faces(ring[i], ring[(i + 1) % n], roads)
                       for i in range(n))

        lead = extra if extra > 0 and end_faces(lambda q: s(q) - smin < 1e-6) else 0.0
        tail = extra if extra > 0 and end_faces(lambda q: smax - s(q) < 1e-6) else 0.0
        start, sp = smin + lead, max(span - lead - tail, 0.0)
        whole = max(math.floor(sp / frontage + 1e-9), 1)
        if remainder == "spread":
            cuts = [start + k * sp / whole for k in range(1, whole)]
        elif remainder == "last":
            cuts = [start + k * frontage for k in range(1, whole)]
        else:
            cuts = [x for x in (start + k * frontage for k in range(1, whole + 1)) if start + sp - x > 1e-6]
    bounds = [smin - 1] + cuts + [smax + 1]
    rows_t = [(tmin - 1, tmax + 1)] if rows == 1 else [(tmin - 1, (tmin + tmax) / 2), ((tmin + tmax) / 2, tmax + 1)]
    pieces = []
    for lo, hi in zip(bounds, bounds[1:]):
        for tlo, thi in rows_t:
            poly = list(ring)
            poly = clip(poly, lambda p, lo=lo: s(p) - lo, 1)
            poly = clip(poly, lambda p, hi=hi: s(p) - hi, -1)
            poly = clip(poly, lambda p, tlo=tlo: t(p) - tlo, 1)
            poly = clip(poly, lambda p, thi=thi: t(p) - thi, -1)
            if len(poly) >= 3 and abs(shoelace(poly)) > 1e-6:
                pieces.append(tidy(poly))
    # Clockwise round the block: the ring runs counter-clockwise, so the front row against u, the back row with it;
    # then from the parcel farthest north-west.
    mid = (tmin + tmax) / 2

    def key(r):
        back = rows == 2 and t(centroid(r)) > mid
        along = s(centroid(r))
        return (1 if back else 0, along if back else -along)

    pieces.sort(key=key)
    first = 0
    for i in range(1, len(pieces)):
        if centroid(pieces[i])[1] - centroid(pieces[i])[0] > centroid(pieces[first])[1] - centroid(pieces[first])[0] + 1e-9:
            first = i
    pieces = pieces[first:] + pieces[:first]
    short = []
    lst = least(attrs)
    corners = [sum(faces(r[k], r[(k + 1) % len(r)], roads) for k in range(len(r))) >= 2 for r in pieces]
    if lst:
        corner_wide = least_corner(attrs)
        for i, r in enumerate(pieces):
            wide = max(map(s, r)) - min(map(s, r))
            deep = max(map(t, r)) - min(map(t, r))
            if wide + 1e-6 < (corner_wide if corners[i] else lst[0]) or deep + 1e-6 < lst[1]:
                short.append(str(i + 1))
        if any(corners) and corner_wide != lst[0]:
            lst = (f"{zr.number_text(lst[0])} m, köşe parselde {zr.number_text(corner_wide)}", lst[1])
    return pieces, short, lst


def parcel(eid, number, ring, block_attrs):
    attrs = {"Ada": "", "Mahalle": "", "Nitelik": "Arsa", "Pafta": "", "Parsel": number, "Tapu alanı (m²)": ""}
    for k in ("Ada", "Mahalle", "Pafta"):
        if k in block_attrs:
            attrs[k] = block_attrs[k]
    return {"kind": "polygon", "id": eid, "layerId": "parsel", "attrs": attrs, "label": number,
            "pts": [P(x, y) for x, y in ring]}


def a_in(area, **extra):
    """Parsellere böl by a parcel's area (docs/adr/9255 §33)."""
    out = {"block": zc.uid(3), "area": zr.plain(area)}
    out.update(extra)
    return out


def l_in(frontage, **extra):
    out = {"block": zc.uid(3), "frontage": zr.plain(frontage)}
    out.update(extra)
    return out


def laid(name, step_input, ring=None, attrs=None, extra=(), front=None, rows=1, remainder="spread", side=False):
    ring = ring or BLOCK
    attrs = dict(ATTRS if attrs is None else attrs)
    roads = (ROAD, SIDE) if side else (ROAD,)
    pieces, short, lst = layout(ring, attrs, step_input.get("frontage", 0), front, rows, remainder,
                                step_input.get("area"), roads, step_input.get("cornerWider", False))
    s_ = setup(ring, attrs, extra, side=side)
    base_ids = [e["id"] for e in s_["entities"]]
    removed = [e["id"] for e in extra]
    start = max(base_ids) + 1
    ids = list(range(start, start + len(pieces)))
    entities = {str(i): parcel(i, str(k + 1), r, attrs) for k, (i, r) in enumerate(zip(ids, pieces))}
    warnings = []
    if short:
        warnings.append(zr.warning("parcel_below_least",
                                   f"{len(short)} parsel Planlı Alanlar İmar Yönetmeliği m.6'nın en küçük cephesini ({lst[0] if isinstance(lst[0], str) else zr.number_text(lst[0])} m) ya da derinliğini ({zr.number_text(lst[1])} m) tutmuyor: {', '.join(short)}. Yine bölündü.",
                                   "frontage"))
    out = {"uids": [f"$uidOf:{i}" for i in ids], "numbers": [str(k + 1) for k in range(len(pieces))],
           "areas": [abs(shoelace(r)) for r in pieces], "short": short, "removed": len(removed),
           "revision": "$current"}
    expect = {"ids": sorted((set(base_ids) - set(removed)) | set(ids)), "entities": entities, "canUndo": True,
              "dirty": True, "revision": "changed"}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings), "expect": expect,
         "within": 1e-6},
        {"op": "undo", "returns": "Parsellere böl", "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}


# ── The box method (docs/adr/9255 §51) ─────────────────────────────────────────────────────────────────────────


def hull(points):
    """Counter-clockwise from the lowest point (the westmost of equal ones), no points on the edges."""
    pts = sorted(set(points), key=lambda q: (q[1], q[0]))

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for q in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], q) <= 0:
            lower.pop()
        lower.append(q)
    for q in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], q) <= 0:
            upper.pop()
        upper.append(q)
    return lower[:-1] + upper[:-1]


def least_box(ring):
    """The rotated box of least area: one side on a hull edge, the first edge's of equals. Its centre, its two unit
    directions and their extents."""
    h = hull(ring)
    best = None
    for i in range(len(h)):
        a, b = h[i], h[(i + 1) % len(h)]
        L = math.dist(a, b)
        u = ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
        w = (-u[1], u[0])
        us = [q[0] * u[0] + q[1] * u[1] for q in h]
        ws = [q[0] * w[0] + q[1] * w[1] for q in h]
        area = (max(us) - min(us)) * (max(ws) - min(ws))
        if best is None or area < best[0] - 1e-9:
            cu, cw = (max(us) + min(us)) / 2, (max(ws) + min(ws)) / 2
            centre = (u[0] * cu + w[0] * cw, u[1] * cu + w[1] * cw)
            best = (area, centre, u, max(us) - min(us), w, max(ws) - min(ws))
    return best[1:]


def frontage(r, fronts):
    total = 0.0
    for k in range(len(r)):
        p, q = r[k], r[(k + 1) % len(r)]
        if any(seg_dist(p, a, b) <= 1e-6 and seg_dist(q, a, b) <= 1e-6 for a, b in fronts):
            total += math.dist(p, q)
    return total


def box_layout(ring, attrs, target, least_front, roads=(ROAD,)):
    """The box method on a convex block, by hand: halve across the box's longer side through its centre, else along
    it, each half fronting a road by at least `least_front`; a piece under twice the target stays."""
    n = len(ring)
    fronts = [(ring[i], ring[(i + 1) % n]) for i in range(n) if faces(ring[i], ring[(i + 1) % n], roads)]
    queue, done = [list(ring)], []
    while queue:
        piece = queue.pop(0)
        if abs(shoelace(piece)) < 2 * target:
            done.append(piece)
            continue
        c, u, lu, w, lw = least_box(piece)
        long_, short = (u, w) if lu >= lw else (w, u)
        cut = None
        for d in (short, long_):
            side = lambda q, d=d: d[0] * (q[1] - c[1]) - d[1] * (q[0] - c[0])  # noqa: E731
            halves = [clip(list(piece), side, 1), clip(list(piece), side, -1)]
            halves = [hh for hh in halves if len(hh) >= 3 and abs(shoelace(hh)) > 1e-6]
            if len(halves) == 2 and all(frontage(hh, fronts) > 1e-6 and frontage(hh, fronts) + 1e-6 >= least_front
                                        for hh in halves):
                cut = halves
                break
        if cut:
            queue += cut
        else:
            done.append(piece)
    pieces = [tidy(r) for r in done]

    # Clockwise round the block: by where each piece's longest road frontage lies along the block's ring
    # (counter-clockwise from its first vertex), the farthest first; then from the parcel farthest north-west.
    def place(r):
        edges = [(r[k], r[(k + 1) % len(r)]) for k in range(len(r))]
        on = [e for e in edges if any(seg_dist(e[0], a, b) <= 1e-6 and seg_dist(e[1], a, b) <= 1e-6 for a, b in fronts)]
        if on:
            a, b = max(on, key=lambda e: math.dist(e[0], e[1]))
            mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        else:
            mid = centroid(r)
        along, best = 0.0, (math.inf, 0.0)
        for i in range(n):
            a, b = ring[i], ring[(i + 1) % n]
            L = math.dist(a, b)
            k = max(0.0, min(1.0, ((mid[0] - a[0]) * (b[0] - a[0]) + (mid[1] - a[1]) * (b[1] - a[1])) / (L * L)))
            d = math.dist(mid, (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k))
            if d < best[0]:
                best = (d, along + k * L)
            along += L
        return best[1]
    pieces.sort(key=place, reverse=True)
    first = 0
    for i in range(1, len(pieces)):
        if centroid(pieces[i])[1] - centroid(pieces[i])[0] > centroid(pieces[first])[1] - centroid(pieces[first])[0] + 1e-9:
            first = i
    pieces = pieces[first:] + pieces[:first]
    short = []
    lst = least(attrs)
    if lst:
        for i, r in enumerate(pieces):
            wide = frontage(r, fronts)
            deep = abs(shoelace(r)) / wide if wide > 0 else 0.0
            if wide + 1e-6 < lst[0] or deep + 1e-6 < lst[1]:
                short.append(str(i + 1))
    return pieces, short, lst


def laid_box(name, step_input, ring=None, attrs=None, side=False):
    ring = ring or BLOCK
    attrs = dict(ATTRS if attrs is None else attrs)
    roads = (ROAD, SIDE) if side else (ROAD,)
    pieces, short, lst = box_layout(ring, attrs, step_input["area"], step_input.get("frontage", 0), roads)
    s_ = setup(ring, attrs, side=side)
    base_ids = [e["id"] for e in s_["entities"]]
    start = max(base_ids) + 1
    ids = list(range(start, start + len(pieces)))
    entities = {str(i): parcel(i, str(k + 1), r, attrs) for k, (i, r) in enumerate(zip(ids, pieces))}
    warnings = []
    if short:
        warnings.append(zr.warning("parcel_below_least",
                                   f"{len(short)} parsel Planlı Alanlar İmar Yönetmeliği m.6'nın en küçük cephesini ({zr.number_text(lst[0])} m) ya da derinliğini ({zr.number_text(lst[1])} m) tutmuyor: {', '.join(short)}. Yine bölündü.",
                                   "frontage"))
    out = {"uids": [f"$uidOf:{i}" for i in ids], "numbers": [str(k + 1) for k in range(len(pieces))],
           "areas": [abs(shoelace(r)) for r in pieces], "short": short, "removed": 0, "revision": "$current"}
    expect = {"ids": sorted(set(base_ids) | set(ids)), "entities": entities, "canUndo": True, "dirty": True,
              "revision": "changed"}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings), "expect": expect,
         "within": 1e-6},
        {"op": "undo", "returns": "Parsellere böl", "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}


# ── The skeleton method (docs/adr/9255 §54) ────────────────────────────────────────────────────────────────────
# Roads round the block 0..95 × 0..100: east the plan's road, the others outside the plan's boundary.
WEST = ((-5.0, -10.0), (-5.0, 110.0), 10.0)
SOUTH = ((-10.0, -5.0), (110.0, -5.0), 10.0)
NORTH = ((-10.0, 105.0), (110.0, 105.0), 10.0)
WIDE_NORTH = ((-10.0, 110.0), (110.0, 110.0), 20.0)
# The largest measure of the plan's corner rule (zoning_roads_cases.RULE): a cut corner's ends lie no farther from the
# sharp corner.
REACH = 7.0


def sk_setup(ring, roads, attrs=None, holes=None):
    """The block with the east road (entity 2) and the other roads (9, 10, …)."""
    ents = [zr.boundary(1), zr.road_entity(2, [ROAD[0], ROAD[1]], ROAD[2]),
            zr.block(3, ring, dict(ATTRS if attrs is None else attrs), holes)]
    ents += [zr.road_entity(9 + k, [a, b], w) for k, (a, b, w) in enumerate(roads)]
    return zr.setup(ents, layer_tree=layers())


def road_of(a, b, roads):
    """The road an edge faces (its middle half the road's width from the axis): its index and width; none."""
    m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    for k, (ra, rb, w) in enumerate(roads):
        if abs(seg_dist(m, ra, rb) - w / 2) < 0.05:
            return k, w
    return None


def unit(a, b):
    L = math.dist(a, b)
    return ((b[0] - a[0]) / L, (b[1] - a[1]) / L)


def cross2(u, v):
    return u[0] * v[1] - u[1] * v[0]


def restore(ring, facing):
    """The block's corners cut between two roads made sharp again: an edge facing no road between two that face one,
    turning left, the lines of the two meeting ahead of both no farther than REACH from its ends. The polygon and the
    block edge each of its edges runs along."""
    n = len(ring)
    cut = {}
    for i in range(n):
        if facing[i] is None and facing[i - 1] is not None and facing[(i + 1) % n] is not None:
            a, b = ring[i], ring[(i + 1) % n]
            d1, d2 = unit(ring[i - 1], a), unit(b, ring[(i + 2) % n])
            c = cross2(d1, d2)
            if c > 1e-12:
                ba = (b[0] - a[0], b[1] - a[1])
                s, u = cross2(ba, d2) / c, cross2(d1, ba) / c
                if 0 < s <= REACH + 1e-9 and 0 < u <= REACH + 1e-9:
                    cut[i] = (a[0] + d1[0] * s, a[1] + d1[1] * s)
    poly, origin = [], []
    for j in range(n):
        if j in cut:
            poly.append(cut[j])
            origin.append((j + 1) % n)
        elif (j - 1) % n not in cut:
            poly.append(ring[j])
            origin.append(j)
    return poly, origin


def sk_faces(poly, moving):
    """Each moving edge's face of a convex polygon: the points it reaches first, every moving edge at speed 1 (the
    least distance to its line); the polygon clipped by a half-plane for each other moving edge."""
    n = len(poly)

    def d(k, p):
        a, u = poly[k], unit(poly[k], poly[(k + 1) % n])
        return (p[0] - a[0]) * -u[1] + (p[1] - a[1]) * u[0]
    out = {}
    for k in range(n):
        if moving[k]:
            f = list(poly)
            for j in range(n):
                if j != k and moving[j]:
                    f = clip(f, lambda p, j=j, k=k: d(j, p) - d(k, p), 1)
            out[k] = f
    return out, d


def merge_parts(parts):
    """Convex pieces that share whole edges as one ring."""
    parts = [list(p) for p in parts]
    ring = parts.pop(0)
    near = lambda p, q: math.dist(p, q) < 1e-7  # noqa: E731
    while parts:
        for pi, other in enumerate(parts):
            done = False
            for i in range(len(ring)):
                a, b = ring[i], ring[(i + 1) % len(ring)]
                m = len(other)
                for j in range(m):
                    if near(other[j], b) and near(other[(j + 1) % m], a):
                        ring = ring[:i + 1] + [other[(j + 2 + k) % m] for k in range(m - 2)] + ring[i + 1:]
                        done = True
                        break
                if done:
                    break
            if done:
                parts.pop(pi)
                break
        else:
            raise AssertionError(f"pieces do not share an edge: {ring} {parts}")
    return ring


def on_edges(r, edges):
    """How long the ring runs along the segments."""
    total = 0.0
    for k in range(len(r)):
        p, q = r[k], r[(k + 1) % len(r)]
        if any(seg_dist(p, a, b) <= 1e-6 and seg_dist(q, a, b) <= 1e-6 for a, b in edges):
            total += math.dist(p, q)
    return total


def skeleton_layout(ring, attrs, frontage_, roads, remainder="spread", wider=False):
    """The skeleton method on a convex block, by hand (docs/adr/9255 §54): every edge facing a road its strip (its
    face of the straight skeleton), a corner given to the wider road (the longer edge of equals, the edge before it of
    equal ones) and squared: the strip losing it is cut square to its front from the end of the corner's diagonal. Each
    strip is cut square to its front every frontage along what of the front is left to it."""
    n = len(ring)
    facing = [road_of(ring[i], ring[(i + 1) % n], roads) for i in range(n)]
    poly, origin = restore(ring, facing)
    m = len(poly)
    road = [facing[o] for o in origin]
    moving = [r is not None for r in road]
    for i in range(m):
        if moving[i] and moving[i - 1] and road[i][0] == road[i - 1][0]:
            raise AssertionError("one front of two edges: not in these cases")
    faces_, d = sk_faces(poly, moving)
    length = lambda k: math.dist(poly[k], poly[(k + 1) % m])  # noqa: E731
    strips = {k: [f] for k, f in faces_.items() if len(f) >= 3}
    lost, won = {}, set()
    for v in range(m):
        ei, eo = (v - 1) % m, v
        if not (moving[ei] and moving[eo]):
            continue
        if cross2(unit(poly[ei], poly[v]), unit(poly[v], poly[(v + 1) % m])) <= 1e-12:
            continue
        wi, wo = road[ei][1], road[eo][1]
        if abs(wi - wo) > 1e-9:
            win = ei if wi > wo else eo
        elif abs(length(ei) - length(eo)) > 1e-9:
            win = ei if length(ei) > length(eo) else eo
        else:
            win = ei
        lose = eo if win == ei else ei
        shared = [q for q in faces_[lose] if any(math.dist(q, r) < 1e-7 for r in faces_[win])]
        top = max(shared, key=lambda q: d(lose, q))
        a, u = poly[lose], unit(poly[lose], poly[(lose + 1) % m])
        s_ = (top[0] - a[0]) * u[0] + (top[1] - a[1]) * u[1]
        foot = (a[0] + u[0] * s_, a[1] + u[1] * s_)
        f = s_ if lose == eo else length(lose) - s_
        end = "start" if lose == eo else "end"
        other = lost.get((lose, "end" if end == "start" else "start"), 0.0)
        if not (1e-9 < f < length(lose) - 1e-9) or f + other > length(lose) + 1e-9:
            continue
        lost[(lose, end)] = f
        won.add((win, "end" if win == ei else "start"))
        g = lambda p, foot=foot, top=top: cross2((top[0] - foot[0], top[1] - foot[1]), (p[0] - foot[0], p[1] - foot[1]))  # noqa: E731
        keep = 1 if g(poly[v]) > 0 else -1
        moved = [clip(list(p), g, keep) for p in strips.get(lose, [])]
        rest = [clip(list(p), g, -keep) for p in strips.get(lose, [])]
        strips[win] += [p for p in moved if len(p) >= 3 and abs(shoelace(p)) > 1e-9]
        strips[lose] = [p for p in rest if len(p) >= 3 and abs(shoelace(p)) > 1e-9]
    extra = 0.0
    if wider and least(attrs) is not None:
        extra = max(least_corner(attrs) - least(attrs)[0], 0.0)
    pieces = []
    count = 0
    for k in sorted(strips):
        if not strips[k]:
            continue
        L = length(k)
        lead = extra if (k, "start") in won else 0.0
        tail = extra if (k, "end") in won else 0.0
        from_ = lost.get((k, "start"), 0.0) + lead
        span = max(L - lost.get((k, "end"), 0.0) - tail - from_, 0.0)
        cuts = []
        if span > 1e-9:
            whole = max(math.floor(span / frontage_ + 1e-9), 1)
            if remainder == "spread":
                cuts = [from_ + i * span / whole for i in range(1, whole)]
            elif remainder == "last":
                cuts = [from_ + i * frontage_ for i in range(1, whole)]
            else:
                cuts = [c for c in (from_ + i * frontage_ for i in range(1, whole + 1)) if from_ + span - c > 1e-6]
        count += len(cuts) + 1
        a, u = poly[k], unit(poly[k], poly[(k + 1) % m])
        s = lambda p, a=a, u=u: (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]  # noqa: E731
        bounds = [-math.inf] + cuts + [math.inf]
        for lo, hi in zip(bounds, bounds[1:]):
            parts = []
            for part in strips[k]:
                q = list(part)
                if lo > -math.inf:
                    q = clip(q, lambda p, lo=lo, s=s: s(p) - lo, 1)
                if hi < math.inf:
                    q = clip(q, lambda p, hi=hi, s=s: s(p) - hi, -1)
                if len(q) >= 3 and abs(shoelace(q)) > 1e-9:
                    parts.append(q)
            if parts:
                pieces.append((merge_parts(parts), k))
    if count > 500:
        return None, count
    fronts_p = [(poly[k], poly[(k + 1) % m]) for k in range(m) if moving[k]]
    out = []
    for r, k in pieces:
        assert on_edges(r, fronts_p) > 1e-6, r
        wide = on_edges(r, [(poly[k], poly[(k + 1) % m])])
        final = r
        if poly != ring:
            for i in range(n):
                a, b = ring[i], ring[(i + 1) % n]
                final = clip(final, lambda p, a=a, b=b: cross2((b[0] - a[0], b[1] - a[1]), (p[0] - a[0], p[1] - a[1])), 1)
        out.append((tidy(final), wide))
    return out, count


def sk_laid(name, step_input, roads, ring=None, attrs=None):
    """A case of the skeleton method: what skeleton_layout gives, numbered as the box method numbers."""
    ring = ring or BLOCK
    attrs = dict(ATTRS if attrs is None else attrs)
    every = [ROAD] + list(roads)
    laid_, _ = skeleton_layout(ring, attrs, step_input["frontage"], every, step_input.get("remainder", "spread"),
                               step_input.get("cornerWider", False))
    n = len(ring)
    fronts = [(ring[i], ring[(i + 1) % n]) for i in range(n) if faces(ring[i], ring[(i + 1) % n], every)]
    pieces = [r for r, _ in laid_]
    wides = {id(r): w for r, w in laid_}

    def place(r):
        edges = [(r[k], r[(k + 1) % len(r)]) for k in range(len(r))]
        on = [e for e in edges if any(seg_dist(e[0], a, b) <= 1e-6 and seg_dist(e[1], a, b) <= 1e-6 for a, b in fronts)]
        if on:
            a, b = max(on, key=lambda e: math.dist(e[0], e[1]))
            mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        else:
            mid = centroid(r)
        along, best = 0.0, (math.inf, 0.0)
        for i in range(n):
            a, b = ring[i], ring[(i + 1) % n]
            L = math.dist(a, b)
            k = max(0.0, min(1.0, ((mid[0] - a[0]) * (b[0] - a[0]) + (mid[1] - a[1]) * (b[1] - a[1])) / (L * L)))
            d = math.dist(mid, (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k))
            if d < best[0]:
                best = (d, along + k * L)
            along += L
        return best[1]
    pieces.sort(key=place, reverse=True)
    first = 0
    for i in range(1, len(pieces)):
        if centroid(pieces[i])[1] - centroid(pieces[i])[0] > centroid(pieces[first])[1] - centroid(pieces[first])[0] + 1e-9:
            first = i
    pieces = pieces[first:] + pieces[:first]
    short = []
    lst = least(attrs)
    warnings = []
    if lst:
        corner_wide = least_corner(attrs)
        corners = [sum(faces(r[k], r[(k + 1) % len(r)], every) for k in range(len(r))) >= 2 for r in pieces]
        for i, r in enumerate(pieces):
            wide = wides[id(r)]
            deep = abs(shoelace(r)) / wide if wide > 0 else 0.0
            if wide + 1e-6 < (corner_wide if corners[i] else lst[0]) or deep + 1e-6 < lst[1]:
                short.append(str(i + 1))
        if short:
            text = (f"{zr.number_text(lst[0])} m, köşe parselde {zr.number_text(corner_wide)} m"
                    if any(corners) and corner_wide != lst[0] else f"{zr.number_text(lst[0])} m")
            warnings.append(zr.warning("parcel_below_least",
                                       f"{len(short)} parsel Planlı Alanlar İmar Yönetmeliği m.6'nın en küçük cephesini ({text}) ya da derinliğini ({zr.number_text(lst[1])} m) tutmuyor: {', '.join(short)}. Yine bölündü.",
                                       "frontage"))
    s_ = sk_setup(ring, roads, attrs)
    base_ids = [e["id"] for e in s_["entities"]]
    start = max(base_ids) + 1
    ids = list(range(start, start + len(pieces)))
    entities = {str(i): parcel(i, str(k + 1), r, attrs) for k, (i, r) in enumerate(zip(ids, pieces))}
    out = {"uids": [f"$uidOf:{i}" for i in ids], "numbers": [str(k + 1) for k in range(len(pieces))],
           "areas": [abs(shoelace(r)) for r in pieces], "short": short, "removed": 0, "revision": "$current"}
    expect = {"ids": sorted(set(base_ids) | set(ids)), "entities": entities, "canUndo": True, "dirty": True,
              "revision": "changed"}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings), "expect": expect,
         "within": 1e-6},
        {"op": "undo", "returns": "Parsellere böl", "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}


BASE = setup()
IDS = [1, 2, 3]


def refused(name, step_input, code, message, path, non_finite=None, setup_=None):
    ids = [e["id"] for e in setup_["entities"]] if setup_ is not None else IDS
    c = zr.refused(name, step_input, code, message, path, ids, non_finite)
    c["setup"] = setup_ if setup_ is not None else BASE
    return c


def cases():
    out = [
        laid("Yola bakan cephe, 12 m: sekiz eşit parsel, kuzeybatıdan saat yönünde; adım “Parsellere böl”", l_in(12)),
        laid("İki sıra: on altı parsel, arka sıra öbür yana bakar", l_in(12, rows=2), rows=2),
        laid("Artık son parsele", l_in(12, remainder="last"), remainder="last"),
        laid("Artık ayrı parsel: dar kalan uyarıyla", l_in(12, remainder="separate"), remainder="separate"),
        laid("Cephe kenarı verilir: alttaki 95 m'lik kenar", l_in(19, front=0), front=0),
        laid("Dar parseller yönetmeliğin en küçüğünü tutmaz: uyarıyla", l_in(10)),
        laid("Bitişik nizamda 6 m yeter", l_in(10), attrs={**ATTRS, "Nizam": "B"}),
        laid("8 kat ayrık: en küçük cephe 18,40 m", l_in(12.5), attrs={**ATTRS, "KatAdedi": "8"}),
        laid("Ön çekme 3 m: en küçük derinlik 16 m", l_in(12, rows=2), attrs={**ATTRS, "OnCekme": "3"}, rows=2),
        laid("Park: yönetmelik en küçük vermez", l_in(5), attrs={"KararKimlik": "K1", "Kullanim": "park"}),
        laid("Sanayi: en küçük cephe 30 m", l_in(25), attrs={**ATTRS, "Kullanim": "sanayi"}),
        laid("Köşesi kırık ada: köşedeki parsel kırığı alır", l_in(19), ring=CUT_BLOCK),
        laid("Parsel alanı 1000 m²: eşit alanlı dokuz parsel, cephe kullanılmaz", a_in(1000)),
        laid("Parsel alanı 1200 m², artık son parsele", a_in(1200, remainder="last"), remainder="last"),
        laid("Parsel alanı 1200 m², artık ayrı parsel", a_in(1200, remainder="separate"), remainder="separate"),
        laid("İki sıra, parsel alanı 500 m²", a_in(500, rows=2), rows=2),
        laid("Eğik kenarlı adada eşit alanlı parseller: kesimler eşit aralıklı değil", a_in(800), ring=SLANTED),
        laid("Yan yola bakan uç parsel köşe parselidir: en küçük cephesi 14 m", l_in(12), side=True),
        laid("Köşe parseli geniş: yan yola bakan uç şerit 2 m geniş, artık son parsele",
             l_in(12, remainder="last", cornerWider=True), remainder="last", side=True),
        laid("Köşe parseli geniş, eşit dağıtım: kalan şeritler eşit", l_in(12, cornerWider=True), side=True),
        laid("Köşe parseli geniş ama yan yol yok: hiçbir şerit genişlemez", l_in(12, cornerWider=True)),
        laid("Bitişik nizamda köşe parseli de 6 m", l_in(10), attrs={**ATTRS, "Nizam": "B"}, side=True),
        laid("Önceki parseller aynı adımda kalkar",
             l_in(25), extra=[{"kind": "polygon", "id": 4, "layerId": "parsel", "attrs": {"Parsel": "1"},
                               "pts": [P(10, 10), P(40, 10), P(40, 40), P(10, 40)]}]),
    ]
    # The box method (docs/adr/9255 §51), its pieces worked out by hand above.
    four, _, _ = box_layout(BLOCK, ATTRS, 1500, 6)
    assert len(four) == 4 and all(abs(abs(shoelace(r)) - 2375) < 1e-9 for r in four), four
    two, _, _ = box_layout(BLOCK, ATTRS, 1500, 30)
    assert len(two) == 2, two
    out += [
        laid_box("Kutu yöntemi, 1500 m²: ada uzun kenarına dik ortadan bölünür, yola çıkmayan bölme döner",
                 {"block": zc.uid(3), "method": "box", "area": 1500, "frontage": 6}),
        laid_box("Kutu yöntemi, en az cephe 30 m: 25 m cephe bırakacak bölme yapılmaz",
                 {"block": zc.uid(3), "method": "box", "area": 1500, "frontage": 30}),
        laid_box("Kutu yöntemi, eğik kenarlı ada", {"block": zc.uid(3), "method": "box", "area": 1500, "frontage": 6},
                 ring=SLANTED),
        laid_box("Kutu yöntemi, köşesi kırık ada", {"block": zc.uid(3), "method": "box", "area": 1000, "frontage": 6},
                 ring=CUT_BLOCK),
        # Roads east and north: both cuts keep every half on a road; the cut across the longer side comes first.
        laid_box("Kutu yöntemi, iki yola bakan ada: önce uzun kenara dik kesim",
                 {"block": zc.uid(3), "method": "box", "area": 1500, "frontage": 6}, side=True),
        refused("Kutu yöntemi parsel alanı ister", {"block": zc.uid(3), "method": "box", "frontage": 6},
                "invalid_input", "Kutu yöntemi parsel alanıyla böler; parsel alanını (area) verin.", "area"),
        refused("Kutu yönteminde cephe eksi olamaz", {"block": zc.uid(3), "method": "box", "area": 1500, "frontage": -1},
                "invalid_input",
                "Kutu yönteminde cephe her parselin yola bakan en az boyudur; 0 ya da daha büyük olmalı, verilen -1.",
                "frontage"),
        refused("Yola bakmayan ada kutu yöntemiyle bölünmez", {"block": zc.uid(3), "method": "box", "area": 500},
                "invalid_input", "Adanın yola bakan kenarı yok; kutu yöntemi her parseli bir yola çıkarır.", "block",
                setup_=setup([(10.0, 10.0), (60.0, 10.0), (60.0, 60.0), (10.0, 60.0)])),
    ]
    # The skeleton method (docs/adr/9255 §54), its strips worked out by hand above.
    every = [NORTH, WEST, SOUTH]
    cut = zr.block_ring(0, 0, 95, 100, {"ll": (5, 5), "lr": (5, 7), "ur": (5, 5), "ul": (7, 5)})
    four, _ = skeleton_layout(BLOCK, ATTRS, 12, [ROAD] + every)
    assert len(four) == 16 and all(abs(abs(shoelace(r)) - 593.75) < 1e-9 for r, _ in four), four
    big, count = skeleton_layout(BLOCK, ATTRS, 0.1, [ROAD] + every)
    assert big is None and count == 2000, count
    out += [
        sk_laid("İskelet yöntemi, dört yanı yol: köşeler uzun kenarın yoluna, şeritler cepheye dik",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, every),
        sk_laid("İskelet yöntemi, kuzey yolu geniş: üst köşeler geniş yola geçer",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, [WIDE_NORTH, WEST, SOUTH]),
        sk_laid("İskelet yöntemi, güneyi plan sınırı: yan şeritler sınıra dayanır",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, [NORTH, WEST]),
        sk_laid("İskelet yöntemi, artık son parsele",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 15, "remainder": "last"}, every),
        sk_laid("İskelet yöntemi, artık ayrı parsel",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 15, "remainder": "separate"}, every),
        sk_laid("İskelet yöntemi, köşe parseli geniş: köşeyi alan şeridin uçları 2 m geniş",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12, "cornerWider": True}, every),
        sk_laid("İskelet yöntemi, kırık köşeli ada: köşe kırığı köşe parselinden düşer",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, every, ring=cut),
        sk_laid("İskelet yöntemi, kırık köşe kuralın ölçüsünden büyük: o köşe dikleşmez",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, every,
                ring=zr.block_ring(0, 0, 95, 100, {"ll": (10, 10)})),
        sk_laid("İskelet yöntemi, sanayi: en küçük cephe 30 m",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 25}, every,
                attrs={**ATTRS, "Kullanim": "sanayi"}),
        refused("İskelet yöntemi parsel alanı almaz",
                {"block": zc.uid(3), "method": "skeleton", "area": 500, "frontage": 12}, "invalid_input",
                "İskelet yöntemi parselleri cepheyle böler; parsel alanı verilmez. Alanla bölmek için şerit ya da kutu "
                "yöntemini seçin.", "area"),
        refused("İskelet yönteminde cephe 0'dan büyük", {"block": zc.uid(3), "method": "skeleton", "frontage": 0},
                "invalid_input", "İskelet yönteminde cephe 0'dan büyük olmalı; verilen 0.", "frontage"),
        refused("Yola bakmayan ada iskelet yöntemiyle bölünmez",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, "invalid_input",
                "Adanın yola bakan kenarı yok; iskelet yöntemi her parseli bir yola çıkarır.", "block",
                setup_=setup([(10.0, 10.0), (60.0, 10.0), (60.0, 60.0), (10.0, 60.0)])),
        refused("Delikli ada iskelet yöntemiyle bölünmez",
                {"block": zc.uid(3), "method": "skeleton", "frontage": 12}, "invalid_input",
                "Delikli ada iskelet yöntemiyle bölünmez; şerit ya da kutu yöntemini seçin.", "block",
                setup_=sk_setup(BLOCK, every, holes=[zr.hole_ring(40, 40, 50, 50)])),
        refused("İskelet yöntemi, beş yüz parselden çok", {"block": zc.uid(3), "method": "skeleton", "frontage": 0.1},
                "invalid_input", "Ada 2000 parsele bölünür; bir komutta en çok 500. Daha geniş bir cephe verin.",
                "frontage", setup_=sk_setup(BLOCK, every)),
    ]
    out += [
        refused("Kimlik UUID değil", {"block": "K1", "frontage": 12}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir.", "block"),
        refused("Olmayan ada", {"block": zc.uid(99), "frontage": 12}, "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok.", "block"),
        refused("Yol ada değil", {"block": zc.uid(2), "frontage": 12}, "not_a_decision",
                "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; parsel adaya verilir.", "block"),
        refused("Cephe sonlu değil", l_in(12), "not_finite",
                zr.not_finite_text("Cephe", "Metre olarak sonlu bir sayı verin."), "frontage", {"frontage": "NaN"}),
        refused("Cephe 0", l_in(0), "invalid_input",
                "Cephe 0'dan büyük, en çok cephe kenarı kadar (100 m) olmalı; verilen 0.", "frontage"),
        refused("Cephe kenardan uzun", l_in(150), "invalid_input",
                "Cephe 0'dan büyük, en çok cephe kenarı kadar (100 m) olmalı; verilen 150.", "frontage"),
        refused("Üç sıra", l_in(12, rows=3), "invalid_input", "Sıra 1 ya da 2 olur; verilen 3.", "rows"),
        refused("Parsel alanı 0", a_in(0), "invalid_input",
                "Parsel alanı 0'dan büyük, en çok adanın bir sırası kadar (9500 m²) olmalı; verilen 0.", "area"),
        refused("Parsel alanı adanın bir sırasından büyük", a_in(5000, rows=2), "invalid_input",
                "Parsel alanı 0'dan büyük, en çok adanın bir sırası kadar (4750 m²) olmalı; verilen 5000.", "area"),
        refused("Parsel alanı sonlu değil", a_in(1000), "not_finite",
                zr.not_finite_text("Parsel alanı", "Metrekare olarak sonlu bir sayı verin."), "area", {"area": "NaN"}),
        refused("Olmayan kenar", l_in(12, front=9), "invalid_input",
                "Adanın dış halkasında 4 kenar var; 9. kenar yok (0'dan sayılır).", "front"),
        refused("Beş yüz parselden çok", l_in(0.1, rows=2), "invalid_input",
                "Ada 2000 parsele bölünür; bir komutta en çok 500. Daha geniş bir cephe verin.", "frontage"),
        refused("Beklenen sürüm sayı değil", l_in(12, expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision"),
        refused("Parsel katmanı kilitli", l_in(12), "layer_locked",
                "“Parsel sınırı” katmanı kilitli; Parsel bu katmana yazar. Kilidi Katmanlar panelinden açın.", None,
                setup_=setup(locked=True)),
    ]
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": BASE, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": l_in(12), "result": "$any"},
        {"op": "execute", "input": l_in(25, expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.parcels.layout",
            "commandVersion": 1, "title": "Parsellere böl",
            "note": "Written by scripts/fixtures/zoning_layout_cases.py from docs/adr/9255 §18; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning layout cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
