#!/usr/bin/env python3
"""Writes fixtures/commands/v1/road.terrains.{create,edit,query}.json: the shared cases of KentOS Yol's terrain surface
commands (plan/road.md Y2.3, docs/adr/0900 §10–§11), their expectations built here without KentOS code: the sources
are read from the drawing by the definition's rules (ADR 0900 §10; an object whose vertices mix Zs and no Zs is left
out as `missing_z`, one with no Z as `no_height`, docs/adr/9407 decision 15), the surface is Shewchuk's Triangle's (the
`triangle` package, as scripts/fixtures/road_surface_cases.py), heights, areas and sections are exact fractions, the
digest is the canonical JSON's SHA-256 (scripts/fixtures/protocol_cases.py). The desktop
(crates/native/application/tests/all/fixtures.rs) and Python (python/tests/test_command_cases.py) run them.

    uv run --no-project --python 3.11 --with triangle --with numpy python3 scripts/fixtures/road_terrain_command_cases.py
    ... --check   # compares the files with the ones on disk
"""

import copy
import hashlib
import json
import sys
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import protocol_cases  # noqa: E402
import road_surface_cases as tri  # noqa: E402
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
ALGORITHM = "kentos.cdt/1"
TOLERANCE = 0.001

STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def U(n):
    return f"0192f5a0-7c3e-7d4a-9b1e-{n:012x}"


def node(id_, name, children=None):
    return {"id": id_, "name": name, "type": "group" if children is not None else "layer", "visible": True,
            "locked": False, "expanded": True, "style": dict(STYLE), "children": children or []}


def P(x, y):
    return {"x": float(x), "y": float(y)}


# The drawing: four corner points and an inner one on `zemin`, one without a height, a line on `zemin` that is no point;
# two breaklines on `kirik`; a boundary, an area void and a closed polyline void on `sinir`; an arc breakline, an open
# polyline and duplicate points on `0`; a point in the group `arazi` (layer `ek`).
ENTITIES = [
    ("point", "zemin", {"p": P(0, 0), "z": 100.0}),
    ("point", "zemin", {"p": P(40, 0), "z": 101.5}),
    ("point", "zemin", {"p": P(40, 30), "z": 103.25}),
    ("point", "zemin", {"p": P(0, 30), "z": 102.0}),
    ("point", "zemin", {"p": P(21, 24), "z": 102.75}),
    ("point", "zemin", {"p": P(10, 26)}),
    ("line", "zemin", {"a": P(1, 29), "b": P(3, 29)}),
    ("polyline", "kirik", {"pts": [P(5, 15), P(35, 15)], "zs": [101.0, 102.5]}),
    ("line", "kirik", {"a": P(10, 5), "b": P(30, 5), "za": 100.5, "zb": 101.25}),
    ("polygon", "sinir", {"pts": [P(2, 2), P(38, 2), P(38, 28), P(2, 28)]}),
    ("polygon", "sinir", {"pts": [P(18, 8), P(24, 8), P(24, 12), P(18, 12)]}),
    ("polyline", "sinir", {"pts": [P(28, 19), P(32, 19), P(32, 22), P(28, 22)], "closed": True}),
    ("polyline", "0", {"pts": [P(6, 25), P(14, 27)], "zs": [102.0, 102.5], "bulges": [0.25, 0.0]}),
    ("polyline", "0", {"pts": [P(26, 24), P(30, 24), P(30, 27)]}),
    ("point", "0", {"p": P(40, 30), "z": 103.75}),
    ("point", "ek", {"p": P(31, 10), "z": 101.75}),
    ("polygon", "0", {"pts": [P(-5, -5), P(45, -5), P(45, 35), P(-5, 35)]}),
    ("point", "0", {"p": P(20, 15), "z": 104.0}),
]
UIDS = [U(i + 1) for i in range(len(ENTITIES))]
(Z1, Z2, Z3, Z4, Z5, ZNONE, ZLINE, BL1, BL2, BOUND, VOID1, VOID2, ARC, OPEN, DUP, EK, BIG, ZCONF) = UIDS

LAYERS = [node("0", "0"), node("zemin", "Zemin"), node("kirik", "Kırık hatlar"), node("sinir", "Sınırlar"),
          node("arazi", "Arazi", [node("ek", "Ek noktalar")]), node("esyukselti", "Eş yükselti"),
          {**node("kilitli", "Kilitli"), "locked": True}, {**node("gizli", "Gizli"), "visible": False}]

# Yüzey yapıştır (docs/adr/3920): a pad on `dolgu`, its toe and its top closed breaklines (areas with heights); the toe is
# convex (the pad's hull) and the pad's triangulation is one (asserted where it is made). Only the paste cases' drawing
# holds them; the other cases' surfaces name neither the layer nor the objects.
PAD_TOE = [(10.0, 6.0, 101.0), (30.0, 7.0, 101.5), (29.0, 24.0, 102.5), (11.0, 23.0, 102.0)]
PAD_TOP = [(15.0, 11.0, 103.0), (25.0, 11.5, 103.0), (24.0, 19.0, 103.0), (16.0, 18.5, 103.0)]
PAD = [("polygon", "dolgu", {"pts": [P(x, y) for x, y, _ in ring], "zs": [z for _, _, z in ring]})
       for ring in (PAD_TOE, PAD_TOP)]
# Eksik kot (docs/adr/9407 decision 15), on `eksik`: a breakline with a vertex without a Z between two with, one with no
# Z at all, a line with one end's Z, an area whose hole has none; a multi-point with one point without a Z and one with
# none. Only the missing-Z cases' drawing holds them; the other cases name neither the layer nor the objects.
MISSING = [
    ("polyline", "eksik", {"pts": [P(6, 20), P(20, 20), P(34, 20)], "zs": [101.25, None, 102.75]}),
    ("polyline", "eksik", {"pts": [P(6, 22), P(34, 22)]}),
    ("line", "eksik", {"a": P(6, 17), "b": P(34, 17), "za": 101.0}),
    ("polygon", "eksik", {"pts": [P(14, 3), P(26, 3), P(26, 4), P(14, 4)], "zs": [100.5, 100.75, 100.75, 100.5],
                          "holes": [{"pts": [P(15, 3.25), P(16, 3.25), P(16, 3.75), P(15, 3.75)]}]}),
    ("point", "eksik", {"p": P(12, 10), "z": 101.0, "parts": [{"p": P(28, 25)}]}),
    ("point", "eksik", {"p": P(15, 27), "parts": [{"p": P(25, 27)}]}),
]
ALL_ENTITIES = ENTITIES + PAD + MISSING
ALL_UIDS = [U(i + 1) for i in range(len(ALL_ENTITIES))]
(M_PATH, M_PLAIN, M_LINE, M_HOLE, M_POINTS, M_PLAIN_POINTS) = ALL_UIDS[len(ENTITIES) + len(PAD):]
PAD_LAYERS = LAYERS + [node("dolgu", "Dolgu")]
MISSING_LAYERS = PAD_LAYERS + [node("eksik", "Eksik kotlar")]


def entity_json(slot, kind, layer, geo):
    return {"kind": kind, "id": slot, "layerId": layer, "attrs": {}, **copy.deepcopy(geo)}


def setup(surfaces=None, work="road", pad=False, missing=False):
    settings = {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                "plotScale": 1000.0, "workspace": "cad", "cadWork": work, "drawingFont": "barlow"}
    if surfaces:
        settings["road"] = {"surfaces": surfaces}
    entities = ALL_ENTITIES if missing else ENTITIES + PAD if pad else ENTITIES
    return {
        "format": "kentos.document", "version": 2, "name": "Yol yüzeyleri", "settings": settings,
        "origin": {"x": 0.0, "y": 0.0},
        "layers": copy.deepcopy(MISSING_LAYERS if missing else PAD_LAYERS if pad else LAYERS), "activeLayer": "0",
        "entities": [entity_json(i + 1, k, l, g) for i, (k, l, g) in enumerate(entities)],
        "uids": list(ALL_UIDS[:len(entities)]), "styles": {"items": [], "categories": []},
    }


# ── The sources (ADR 0900 §10) ──────────────────────────────────────────────────────────────────────────────────────

def find_node(nodes, id_):
    for n in nodes:
        if n["id"] == id_:
            return n
        hit = find_node(n["children"], id_)
        if hit:
            return hit
    return None


def layer_set(named):
    out, missing = set(), []
    for id_ in named:
        n = find_node(MISSING_LAYERS, id_)
        if n is None:
            missing.append(id_)
            continue
        stack = [n]
        while stack:
            m = stack.pop()
            out.add(m["id"])
            stack += m["children"]
    return out, missing


def xy(p):
    return (p["x"], p["y"])


def path_of(pts, zs, bulges):
    if bulges and any(b != 0 for b in bulges):
        return "arc_edge"
    if zs is None or len(zs) != len(pts) or any(z is None for z in zs):
        return "no_height"
    return [(p["x"], p["y"], z) for p, z in zip(pts, zs)]


def lines_of(kind, g):
    """A breakline object's paths (with whether each is closed), or why it gives none: a polyline's own path and its
    parts' (open), an area's rings and holes, part after part (closed)."""
    if kind == "line":
        if g.get("za") is None or g.get("zb") is None:
            return "no_height"
        return [([(g["a"]["x"], g["a"]["y"], g["za"]), (g["b"]["x"], g["b"]["y"], g["zb"])], False)]
    if kind == "polyline":
        runs = [(g, g.get("closed", False))] + [(q, False) for q in g.get("parts", [])]
    elif kind == "polygon":
        runs = [(r, True) for q in [g] + g.get("parts", []) for r in [q] + q.get("holes", [])]
    else:
        return None
    out = []
    for r, closed in runs:
        path = path_of(r["pts"], r.get("zs"), r.get("bulges"))
        if isinstance(path, str):
            return path
        out.append((path, closed))
    return out


def zs_of(kind, g):
    """Every vertex's Z (None without one) of an object with Zs: a point's and its parts', a line's ends, a path's,
    its holes' and its parts'."""
    def run(r):
        return r.get("zs") or [None] * len(r["pts"])

    if kind == "point":
        return [g.get("z")] + [q.get("z") for q in g.get("parts", [])]
    if kind == "line":
        return [g.get("za"), g.get("zb")]
    if kind in ("polyline", "polygon"):
        return [z for q in [g] + g.get("parts", []) for r in [q] + q.get("holes", []) for z in run(r)]
    return []


def mixes(kind, g):
    """Vertices with Zs and vertices without in one object (docs/adr/9407 §4)."""
    zs = zs_of(kind, g)
    return any(z is not None for z in zs) and any(z is None for z in zs)


def no_z(kind, g):
    """Why an object without every vertex's Z is left out: `missing_z` when it mixes, `no_height` when it has none."""
    return "missing_z" if mixes(kind, g) else "no_height"


def ring_of(kind, g):
    if kind == "polygon":
        pass
    elif kind == "polyline":
        if not g.get("closed"):
            return "not_closed"
    else:
        return "wrong_kind"
    if g.get("bulges") and any(b != 0 for b in g["bulges"]):
        return "arc_edge"
    if len(g["pts"]) < 3:
        return "too_few"
    return [xy(p) for p in g["pts"]]


def gather(d, others=()):
    """The surface d's input, its pastes (docs/adr/3920) finding their surfaces among `others`."""
    by_uid = {u: (k, l, g) for u, (k, l, g) in zip(ALL_UIDS, ALL_ENTITIES)}
    left, points, breaklines = [], [], []
    for role in ("points", "breaklines"):
        src = d.get(role, {})
        layers, missing = layer_set(src.get("layers", []))
        uids = src.get("uids", [])
        left += [(m, role, "missing") for m in missing]
        left += [(u, role, "missing") for u in uids if u not in by_uid]
        for uid, (kind, layer, g) in zip(ALL_UIDS, ALL_ENTITIES):
            named = uid in uids
            if not named and layer not in layers:
                continue
            if role == "points":
                if kind != "point":
                    if named:
                        left.append((uid, role, "wrong_kind"))
                    continue
                lost = False
                for p, z in [(g["p"], g.get("z"))] + [(q["p"], q.get("z")) for q in g.get("parts", [])]:
                    if z is None:
                        lost = True
                    else:
                        points.append((p["x"], p["y"], z, uid))
                if lost:
                    left.append((uid, role, no_z(kind, g)))
            else:
                r = lines_of(kind, g)
                if r is None:
                    if named:
                        left.append((uid, role, "wrong_kind"))
                elif isinstance(r, str):
                    left.append((uid, role, no_z(kind, g) if r == "no_height" else r))
                else:
                    breaklines += [(pts, closed, uid) for pts, closed in r]

    # The edits (ADR 1560 §2), in their order: a point where no record is; a height for every point record and
    # breakline vertex at the place; the edges and the triangles taken out go to the surface.
    edges, removed = [], []
    breaklines = [([list(p) for p in pts], closed, s) for pts, closed, s in breaklines]
    for k, e in enumerate(d.get("edits", [])):
        eid = f"edits[{k}]"
        if e["op"] == "addPoint":
            here = (e["x"], e["y"])
            taken = any((x, y) == here for x, y, _, _ in points) or any(
                (p[0], p[1]) == here for pts, _, _ in breaklines for p in pts)
            if taken:
                left.append((eid, "edits", "occupied"))
            else:
                points.append((e["x"], e["y"], e["z"], eid))
        elif e["op"] == "setHeight":
            here, n = (e["x"], e["y"]), 0
            for i, (x, y, _, s) in enumerate(points):
                if (x, y) == here:
                    points[i] = (x, y, e["z"], s)
                    n += 1
            for pts, _, _ in breaklines:
                for p in pts:
                    if (p[0], p[1]) == here:
                        p[2] = e["z"]
                        n += 1
            if n == 0:
                left.append((eid, "edits", "no_point"))
        elif e["op"] == "addEdge":
            edges.append(((e["ax"], e["ay"]), (e["bx"], e["by"]), k))
        elif e["op"] == "paste":
            why, cover = pasted(d["id"], e["terrain"], others)
            if why:
                left.append((eid, "edits", why))
            else:
                points = [q for q in points if not cover.covers((q[0], q[1]))]
                breaklines = [r for b in breaklines for r in cover.runs(b)]
                points += [(x, y, z, eid) for x, y, z in cover.corners()]
                breaklines += [([list(a), list(b)], False, eid) for a, b in cover.edges()]
        else:
            removed.append(((e["x"], e["y"]), k))

    def ring(uid, role):
        if uid not in by_uid:
            left.append((uid, role, "missing"))
            return None
        r = ring_of(by_uid[uid][0], by_uid[uid][2])
        if isinstance(r, str):
            left.append((uid, role, r))
            return None
        return (r, uid)

    boundary = ring(d["boundary"], "boundary") if "boundary" in d else None
    voids = [r for r in (ring(v, "voids") for v in d.get("voids", [])) if r]
    return {"points": points, "breaklines": breaklines, "boundary": boundary, "voids": voids,
            "tolerance": d.get("tolerance"), "maxEdge": d.get("maxEdge"), "edges": edges, "removed": removed}, left


def digest(g):
    inp = {
        "points": [{"x": float(x), "y": float(y), "z": float(z), "source": s} for x, y, z, s in g["points"]],
        "breaklines": [{"points": [[float(c) for c in p] for p in pts], "closed": closed, "source": s}
                       for pts, closed, s in g["breaklines"]],
        "voids": [{"points": [[float(c) for c in p] for p in r], "source": s} for r, s in g["voids"]],
        "edge": {"kind": "maxEdge", "length": float(g["maxEdge"])} if g["maxEdge"] is not None else {"kind": "none"},
    }
    if g["boundary"]:
        r, s = g["boundary"]
        inp["boundary"] = {"points": [[float(c) for c in p] for p in r], "source": s}
    if g["tolerance"] is not None:
        inp["tolerance"] = float(g["tolerance"])
    if g.get("edges"):
        inp["edges"] = [{"from": [float(a[0]), float(a[1])], "to": [float(b[0]), float(b[1])], "edit": k}
                        for a, b, k in g["edges"]]
    if g.get("removed"):
        inp["removed"] = [{"at": [float(p[0]), float(p[1])], "edit": k} for p, k in g["removed"]]
    text = protocol_cases.canonical({"algorithm": ALGORITHM, "input": inp})
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


# ── The surface (Triangle, ADR 0900 §2–§7) ──────────────────────────────────────────────────────────────────────────

class Unbuildable(Exception):
    def __init__(self, code, at=None):
        super().__init__(code)
        self.code, self.at = code, at


def cross(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def build(g):
    tol = g["tolerance"] if g["tolerance"] is not None else TOLERANCE
    xy_, z, at, merged = [], [], {}, 0

    def corner(x, y, h):
        nonlocal merged
        if (x, y) in at:
            i = at[(x, y)]
            if abs(z[i] - h) > tol:
                raise Unbuildable("height_ambiguous", [x, y])
            merged += 1
            return i
        at[(x, y)] = len(xy_)
        xy_.append((x, y))
        z.append(h)
        return at[(x, y)]

    for x, y, h, _ in g["points"]:
        corner(x, y, h)
    segs, is_break = [], []
    for pts, closed, _ in g["breaklines"]:
        ids = [corner(x, y, h) for x, y, h in pts]
        n = len(ids)
        for k in range(n - 1 + (1 if closed else 0)):
            segs.append((ids[k], ids[(k + 1) % n]))
    if len(xy_) < 3 or all(cross(xy_[0], xy_[1], p) == 0 for p in xy_[2:]):
        raise Unbuildable("too_few_points")
    # A corner exactly on a breakline piece splits it; its height must be the piece's there.
    for a, b in segs:
        for i, c in enumerate(xy_):
            if i in (a, b) or cross(xy_[a], xy_[b], c) != 0:
                continue
            (ax, ay), (bx, by) = xy_[a], xy_[b]
            t = ((F(c[0]) - F(ax)) * (F(bx) - F(ax)) + (F(c[1]) - F(ay)) * (F(by) - F(ay))) / (
                (F(bx) - F(ax)) ** 2 + (F(by) - F(ay)) ** 2)
            if 0 < t < 1 and abs(z[i] - float(F(z[a]) + t * (F(z[b]) - F(z[a])))) > tol:
                raise Unbuildable("height_conflict", [c[0], c[1]])
    first = tri.triangulate(xy_, segs)
    rings = ([g["boundary"][0]] if g["boundary"] else []) + [r for r, _ in g["voids"]]
    for ring in rings:
        ids = []
        for p in ring:
            if p not in at:
                h = tri.barycentric(xy_, z, first, p)
                if h is None:
                    raise Unbuildable("boundary_outside", [p[0], p[1]])
                at[p] = len(xy_)
                xy_.append(p)
                z.append(h)
            ids.append(at[p])
        for k in range(len(ids)):
            segs.append((ids[k], ids[(k + 1) % len(ids)]))
    # Kenar ekle (ADR 1560 §2): between two corners (a ring's draped corner too), unless an end is no corner or it crosses a piece put in before.
    skipped = []
    for a_, b_, k in g.get("edges", []):
        if a_ not in at or b_ not in at or at[a_] == at[b_]:
            skipped.append((k, "no_corner"))
            continue
        a, b = at[a_], at[b_]
        if any(crosses(xy_, (a, b), s) for s in segs):
            skipped.append((k, "crosses"))
            continue
        segs.append((a, b))
    voids = [r for r, _ in g["voids"]]
    tris = tri.triangulate(xy_, segs, [tri.inside_point(v) for v in voids] or None, clip=bool(g["boundary"]))
    trimmed = 0
    if g["maxEdge"] is not None:
        tris, trimmed = tri.trim(xy_, tris, set(map(frozenset, segs)), g["maxEdge"])
    # Üçgen sil (ADR 1560 §2): the kept triangle strictly around each place goes; none there is said back.
    tris = [tuple(t) for t in tris]
    removed = 0
    for q, k in g.get("removed", []):
        hit = next((t for t in tris if strictly_around(xy_, t, q)), None)
        if hit is None:
            skipped.append((k, "no_triangle"))
        else:
            tris.remove(hit)
            removed += 1
    skipped.sort()
    pieces, split = tri.split_at_points(xy_, segs)
    return {"xy": xy_, "z": z, "tris": tris, "constrained": len({tuple(sorted(s)) for s in pieces}),
            "merged": merged, "split": split, "trimmed": trimmed, "voids": voids, "removed": removed,
            "skipped": skipped}


def orient(a, b, c):
    return (F(b[0]) - F(a[0])) * (F(c[1]) - F(a[1])) - (F(b[1]) - F(a[1])) * (F(c[0]) - F(a[0]))


def crosses(xy, e, p):
    """Whether segments e and p (corner pairs) cross or overlap anywhere but at a shared end (exact fractions)."""
    shared = len({p[0], p[1]} & {e[0], e[1]})
    if shared == 2:
        return True
    a, b, c, d = xy[e[0]], xy[e[1]], xy[p[0]], xy[p[1]]
    d1, d2, d3, d4 = orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b)
    if shared == 1:
        if d1 != 0 or d2 != 0:
            return False
        o, x = (a, b) if e[0] in p else (b, a)
        common = e[0] if e[0] in p else e[1]
        y = xy[p[1]] if p[0] == common else xy[p[0]]
        return (F(x[0]) - F(o[0])) * (F(y[0]) - F(o[0])) + (F(x[1]) - F(o[1])) * (F(y[1]) - F(o[1])) > 0

    def between(s, t, q):
        return min(s[0], t[0]) <= q[0] <= max(s[0], t[0]) and min(s[1], t[1]) <= q[1] <= max(s[1], t[1])
    if (d1 > 0 > d2 or d1 < 0 < d2) and (d3 > 0 > d4 or d3 < 0 < d4):
        return True
    return (d1 == 0 and between(a, b, c)) or (d2 == 0 and between(a, b, d)) or (
        d3 == 0 and between(c, d, a)) or (d4 == 0 and between(c, d, b))


def strictly_around(xy, t, q):
    a, b, c = [xy[i] for i in t]
    s1, s2, s3 = orient(a, b, q), orient(b, c, q), orient(c, a, q)
    return (s1 > 0 and s2 > 0 and s3 > 0) or (s1 < 0 and s2 < 0 and s3 < 0)


# ── Yüzey yapıştır (docs/adr/3920) ──────────────────────────────────────────────────────────────────────────────────

def reaches(others, start, target):
    """Whether `target` is pasted, at any depth, by the surface `start`."""
    todo, seen = [start], {start}
    while todo:
        cur = todo.pop()
        d = next((o for o in others if o["id"] == cur), None)
        for e in (d or {}).get("edits", []):
            if e["op"] == "paste":
                if e["terrain"] == target:
                    return True
                if e["terrain"] not in seen:
                    seen.add(e["terrain"])
                    todo.append(e["terrain"])
    return False


def pasted(into, terrain, others):
    """(why not, cover): the surface `terrain` as made on its own, or why it is not pasted."""
    d = next((o for o in others if o["id"] == terrain), None)
    if d is None:
        return "no_surface", None
    if terrain == into or reaches(others, terrain, into):
        return "cycle", None
    g, _ = gather(d, others)
    try:
        s = build(g)
    except Unbuildable:
        return "unbuildable", None
    one_triangulation(s, g)
    return None, Cover(s)


def incircle(a, b, c, d):
    """Positive when d is inside the circle through a, b, c (counter-clockwise), exactly."""
    m = [(F(p[0]) - F(d[0]), F(p[1]) - F(d[1])) for p in (a, b, c)]
    m = [(x, y, x * x + y * y) for x, y in m]
    return (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))


def ambiguous(s, g):
    """The quadrilaterals of the surface whose diagonal neither a piece of a breakline or ring nor the circle decides
    (their four corners on one circle): two triangulations of the corners and pieces differ only inside them. Each is
    (u, v, w, f): the diagonal u–v, the corners beside it. Every other edge two triangles share is strictly Delaunay."""
    at = {(x, y): i for i, (x, y) in enumerate(s["xy"])}
    pieces = set()
    for pts, closed, _ in g["breaklines"]:
        ids = [at[(p[0], p[1])] for p in pts]
        n = len(ids)
        pieces |= {frozenset((ids[k], ids[(k + 1) % n])) for k in range(n - 1 + (1 if closed else 0))}
    rings = ([g["boundary"][0]] if g["boundary"] else []) + [r for r, _ in g["voids"]]
    for ring in rings:
        ids = [at[tuple(p)] for p in ring]
        pieces |= {frozenset((ids[k], ids[(k + 1) % len(ids)])) for k in range(len(ids))}
    whole, _ = tri.split_at_points(s["xy"], [tuple(e) for e in pieces])
    pieces = {frozenset(e) for e in whole}
    opposite = {}
    for t in s["tris"]:
        for k in range(3):
            e = frozenset((t[k], t[(k + 1) % 3]))
            opposite.setdefault(e, []).append((t, t[(k + 2) % 3]))
    quads = []
    for e, sides in opposite.items():
        if len(sides) == 2 and e not in pieces:
            (t, w), (_, f) = sides
            a, b, c = [s["xy"][i] for i in ccw(s["xy"], t)]
            v = incircle(a, b, c, s["xy"][f])
            assert v <= 0, f"edge {sorted(s['xy'][i] for i in e)} is not Delaunay"
            if v == 0:
                u, x = sorted(e)
                quads.append((s["xy"][u], s["xy"][x], s["xy"][w], s["xy"][f]))
    return quads


def one_triangulation(s, g):
    """The surface's triangulation is the only one of its corners and pieces, so Triangle's and KentOS's are the same
    triangles (a pasted surface's: its edges are the input's, the digest's)."""
    quads = ambiguous(s, g)
    assert not quads, f"two triangulations: {quads}"


def decided(quads, q):
    """Whether the place is outside every quadrilateral two triangulations differ in (its edges round it are both's)."""
    for u, x, w, f in quads:
        inside = strictly_around([u, x, w], (0, 1, 2), q) or strictly_around([u, x, f], (0, 1, 2), q)
        on = orient(u, x, q) == 0 and min(u[0], x[0]) <= q[0] <= max(u[0], x[0]) and \
            min(u[1], x[1]) <= q[1] <= max(u[1], x[1]) and tuple(q) not in (tuple(u), tuple(x))
        if inside or on:
            return False
    return True


def ccw(xy, t):
    return t if orient(xy[t[0]], xy[t[1]], xy[t[2]]) > 0 else (t[0], t[2], t[1])


def meets(p, q, c, d):
    """Whether the closed pieces pq and cd meet, crossing or touching (exact)."""
    d1, d2, d3, d4 = orient(c, d, p), orient(c, d, q), orient(p, q, c), orient(p, q, d)
    if (d1 > 0 > d2 or d1 < 0 < d2) and (d3 > 0 > d4 or d3 < 0 < d4):
        return True

    def within(u, v, w):
        return min(u[0], v[0]) <= w[0] <= max(u[0], v[0]) and min(u[1], v[1]) <= w[1] <= max(u[1], v[1])
    return (d1 == 0 and within(c, d, p)) or (d2 == 0 and within(c, d, q)) or (d3 == 0 and within(p, q, c)) or (
        d4 == 0 and within(p, q, d))


class Cover:
    """A pasted surface: its kept triangles (counter-clockwise), the outline (the edges one of them alone has), its
    corners and edges."""

    def __init__(self, s):
        self.xy, self.z = s["xy"], s["z"]
        self.tris = [ccw(self.xy, t) for t in s["tris"]]
        count = {}
        for t in self.tris:
            for k in range(3):
                e = tuple(sorted((t[k], t[(k + 1) % 3])))
                count[e] = count.get(e, 0) + 1
        self.outline = [e for e, n in count.items() if n == 1]
        self.pairs = sorted(count)

    def covers(self, q):
        return any(orient(self.xy[a], self.xy[b], q) >= 0 and orient(self.xy[b], self.xy[c], q) >= 0
                   and orient(self.xy[c], self.xy[a], q) >= 0 for a, b, c in self.tris)

    def crosses(self, p, q):
        return any(meets(p, q, self.xy[i], self.xy[j]) for i, j in self.outline)

    def runs(self, b):
        pts, closed, source = b
        n = len(pts)
        if n < (3 if closed else 2):
            return [] if any(self.covers((c[0], c[1])) for c in pts) else [b]
        pieces = n if closed else n - 1
        keep = []
        for k in range(pieces):
            p, q = (pts[k][0], pts[k][1]), (pts[(k + 1) % n][0], pts[(k + 1) % n][1])
            keep.append(not self.covers(p) and not self.covers(q) and not self.crosses(p, q))
        if all(keep):
            return [b]
        start = keep.index(False) + 1 if closed else 0
        out, run = [], []
        for j in range(pieces):
            k = (start + j) % pieces
            if keep[k]:
                if not run:
                    run.append(pts[k])
                run.append(pts[(k + 1) % n])
            elif run:
                out.append((run, False, source))
                run = []
        if run:
            out.append((run, False, source))
        return out

    def corner(self, i):
        return (self.xy[i][0], self.xy[i][1], self.z[i])

    def corners(self):
        used = sorted({i for t in self.tris for i in t})
        return sorted((self.corner(i) for i in used), key=lambda c: (c[0], c[1]))

    def edges(self):
        out = []
        for i, j in self.pairs:
            a, b = self.corner(i), self.corner(j)
            out.append((a, b) if (a[0], a[1]) <= (b[0], b[1]) else (b, a))
        return sorted(out, key=lambda e: (e[0][0], e[0][1], e[1][0], e[1][1]))


def figures(s):
    area = F(0)
    used = set()
    for t in s["tris"]:
        (ax, ay), (bx, by), (cx, cy) = [(F(s["xy"][i][0]), F(s["xy"][i][1])) for i in t]
        area += ((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)) / 2
        used.update(t)
    hs = [s["z"][i] for i in used]
    out = {"vertices": len(s["xy"]), "triangles": len(s["tris"]), "constrained": s["constrained"], "area": float(area),
           "merged": s["merged"], "split": s["split"], "trimmed": s["trimmed"]}
    if s.get("removed"):
        out["removed"] = s["removed"]
    if hs:
        out["minZ"], out["maxZ"] = float(min(hs)), float(max(hs))
    return out


def inside_ring(ring, q):
    x, y = F(q[0]), F(q[1])
    c = False
    n = len(ring)
    for i in range(n):
        (ax, ay), (bx, by) = ring[i], ring[(i + 1) % n]
        ax, ay, bx, by = F(ax), F(ay), F(bx), F(by)
        if (ay > y) != (by > y) and x < ax + (y - ay) * (bx - ax) / (by - ay):
            c = not c
    return c


def strictly_in(s, q):
    """The kept triangle q lies strictly inside, or None (on an edge or a corner two planes meet)."""
    qx, qy = F(q[0]), F(q[1])
    for t in s["tris"]:
        (ax, ay), (bx, by), (cx, cy) = [(F(s["xy"][i][0]), F(s["xy"][i][1])) for i in t]
        d = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
        wa = ((bx - qx) * (cy - qy) - (by - qy) * (cx - qx)) / d
        wb = ((cx - qx) * (ay - qy) - (cy - qy) * (ax - qx)) / d
        if wa > 0 and wb > 0 and 1 - wa - wb > 0:
            return t
    return None


def slope_of(s, t):
    """The plane's rise over run and the azimuth it falls towards (clockwise from north), exact then rounded."""
    import math
    (ax, ay, az), (bx, by, bz), (cx, cy, cz) = [[F(c) for c in (*s["xy"][i], s["z"][i])] for i in t]
    ux, uy, uz, vx, vy, vz = bx - ax, by - ay, bz - az, cx - ax, cy - ay, cz - az
    d = ux * vy - uy * vx
    gx, gy = (uz * vy - uy * vz) / d, (ux * vz - uz * vx) / d
    slope = math.hypot(float(gx), float(gy))
    if slope == 0:
        return slope, None
    az_ = math.atan2(float(-gx), float(-gy))
    return slope, az_ + 2 * math.pi if az_ < 0 else az_


def height(s, q):
    h = tri.barycentric(s["xy"], s["z"], s["tris"], q)
    if h is not None:
        out = {"x": float(q[0]), "y": float(q[1]), "z": h, "place": "inside"}
        t = strictly_in(s, q)
        if t is not None:
            slope, aspect = slope_of(s, t)
            out["slope"] = slope
            if aspect is not None:
                out["aspect"] = aspect
            # Docs/adr/1033: the triangle the height is read on, its corners by x then y; its longest plan edge; the
            # plan distance to its nearest corner.
            import math
            c = sorted([[s["xy"][i][0], s["xy"][i][1], s["z"][i]] for i in t], key=lambda v: (v[0], v[1]))
            out["corners"] = c
            out["longest"] = max(math.hypot(c[k][0] - c[(k + 1) % 3][0], c[k][1] - c[(k + 1) % 3][1]) for k in range(3))
            out["corner"] = min(math.hypot(v[0] - q[0], v[1] - q[1]) for v in c)
        return out
    place = "void" if any(inside_ring(v, q) for v in s["voids"]) else "outside"
    return {"x": float(q[0]), "y": float(q[1]), "place": place}


def section(s, line):
    edges = set()
    for t in s["tris"]:
        for k in range(3):
            edges.add(tuple(sorted((t[k], t[(k + 1) % 3]))))
    pts = [[F(c) for c in s["xy"][i]] for i in range(len(s["xy"]))]
    out, station = [], 0.0
    for k in range(len(line) - 1):
        p, q = [F(c) for c in line[k]], [F(c) for c in line[k + 1]]
        d = [q[0] - p[0], q[1] - p[1]]
        length = float(d[0] ** 2 + d[1] ** 2) ** 0.5
        if length == 0:
            continue
        at = [(F(0), None), (F(1), None)]
        for ia, ib in sorted(edges):
            a, b = pts[ia], pts[ib]
            r = [b[0] - a[0], b[1] - a[1]]
            denom = d[0] * r[1] - d[1] * r[0]
            ap = [a[0] - p[0], a[1] - p[1]]
            if denom == 0:
                if ap[0] * d[1] - ap[1] * d[0] != 0:
                    continue
                for c, zc in ((a, s["z"][ia]), (b, s["z"][ib])):
                    t = ((c[0] - p[0]) * d[0] + (c[1] - p[1]) * d[1]) / (d[0] ** 2 + d[1] ** 2)
                    if 0 <= t <= 1:
                        at.append((t, zc))
                continue
            t = (ap[0] * r[1] - ap[1] * r[0]) / denom
            u = (ap[0] * d[1] - ap[1] * d[0]) / denom
            if 0 <= t <= 1 and 0 <= u <= 1:
                at.append((t, float(F(s["z"][ia]) + u * (F(s["z"][ib]) - F(s["z"][ia])))))
        at.sort(key=lambda e: e[0])
        kept = []
        for t, zz in at:
            if kept and t == kept[-1][0]:
                if kept[-1][1] is None:
                    kept[-1] = (t, zz)
                continue
            kept.append((t, zz))
        for i, (t, zz) in enumerate(kept):
            if out and i == 0:
                continue
            x, y = p[0] + t * d[0], p[1] + t * d[1]
            if zz is None:
                zz = tri.barycentric(s["xy"], s["z"], s["tris"], (x, y))
            point = {"station": station + float(t) * length, "x": float(x), "y": float(y)}
            if zz is not None:
                point["z"] = zz
            if i > 0:
                mid = (t + kept[i - 1][0]) / 2
                if tri.barycentric(s["xy"], s["z"], s["tris"], (p[0] + mid * d[0], p[1] + mid * d[1])) is None:
                    point["gap"] = True
            out.append(point)
        station += length
    return out


# ── The answers ─────────────────────────────────────────────────────────────────────────────────────────────────────

ROLE = {"points": "nokta", "breaklines": "kırık hat", "boundary": "sınır", "voids": "boşluk", "edits": "düzenleme"}
WHY = {"missing": "çizimde yok", "no_height": "kotu yok",
       "missing_z": "kotu eksik (Z'li ve Z'siz köşe bir arada); Kot ver › Yol boyunca doldur ile doldurun",
       "arc_edge": "yaylı kenarı var", "wrong_kind": "türü uymuyor",
       "not_closed": "kapalı değil", "too_few": "köşesi az",
       "occupied": "o yerde zaten bir kayıt var; kotunu Kot değiştir ile verin",
       "no_point": "o yerde nokta ya da kırık hat köşesi yok", "no_corner": "bir ucu yüzeyin köşesi değil",
       "crosses": "bir kırık hatla, halkayla ya da önceki bir kenarla kesişiyor", "no_triangle": "o yerde yüzeyin üçgeni yok",
       "no_surface": "projede bu kimlikli yüzey yok",
       "cycle": "yapıştırılan yüzey, doğrudan ya da başka bir yüzey üzerinden, bu yüzeyi yapıştırıyor",
       "unbuildable": "yapıştırılan yüzey kaynaklarından kurulamıyor"}
PROBLEM = {
    "too_few_points": "kotlu yer üçten az ya da hepsi bir doğru üstünde",
    "height_ambiguous": "bir yerde iki farklı kot var",
    "height_conflict": "bir nokta bir kırık hattın üstünde ama kotu hattınkinden farklı",
    "boundary_outside": "sınırın ya da bir boşluğun köşesi noktaların dışında",
}


def rust_float(v):
    return str(int(v)) if float(v).is_integer() else repr(float(v))


def made(d, others=()):
    """(gathered, left, digest, surface or Unbuildable); its pastes find their surfaces among `others`."""
    g, left = gather(d, others)
    try:
        s = build(g)
    except Unbuildable as e:
        s = e
    return g, left, digest(g), s


def all_left(d, others=()):
    """What the gathering left, then the edits the surface could not do (ADR 1560)."""
    _, left, _, s = made(d, others)
    if not isinstance(s, Unbuildable):
        left = left + [(f"edits[{k}]", "edits", why) for k, why in s["skipped"]]
    return left


def report(d, others=()):
    _, _, dig, s = made(d, others)
    left = all_left(d, others)
    unbuildable = isinstance(s, Unbuildable)
    built = d.get("built")
    state = "unbuildable" if unbuildable else ("new" if built is None else "current" if built == dig else "stale")
    out = {"id": d["id"], "name": d["name"], "state": state, "digest": dig}
    if built is not None:
        out["built"] = built
    if left:
        out["left"] = [{"id": i, "role": r, "why": w} for i, r, w in left]
    if unbuildable:
        out["problem"] = {"code": s.code, "message": PROBLEM[s.code], **({"at": s.at} if s.at else {})}
    else:
        out["figures"] = figures(s)
        # Docs/adr/1036: the algorithm that made the triangles.
        out["algorithm"] = "kentos.cdt/1"
    return out


def left_message(i, r, w):
    """A source or an edit not used, in the user's words; a multi-point whose points mix Zs and no Zs is used in part
    (docs/adr/9407 decision 15)."""
    if (r, w) == ("points", "missing_z"):
        return (f"{i} (nokta) kısmen kullanıldı: Z'li noktaları alındı, Z'siz noktalarının kotu yok. Çoklu noktayı "
                "Patlat ile ayırıp Z'siz noktalara kotu Kot ver › Sabit ile verin.")
    return f"{i} ({ROLE[r]}) kullanılamadı: {WHY[w]}."


def warnings(d, others=()):
    left = all_left(d, others)
    return [{"code": "terrain_source_left", "message": left_message(i, r, w), "path": r} for i, r, w in left]


def unbuildable_error(d):
    _, _, _, s = made(d)
    place = f" (yer: {rust_float(s.at[0])}, {rust_float(s.at[1])})" if s.at else ""
    return failed("terrain_unbuildable", f"Kaynaklardan yüzey kurulamıyor: {PROBLEM[s.code]}{place}.")


def accepted(d, others=()):
    d = copy.deepcopy(d)
    d["built"] = made(d, others)[2]
    return d


def completed(output, warns=()):
    return {"status": "completed", "output": output, "warnings": list(warns)}


def failed(code, message, path=None):
    e = {"code": code, "message": message}
    if path is not None:
        e["path"] = path
    return {"status": "failed", "error": e}


def step(op, input_, result, expect=None, within=None):
    s = {"op": op, "input": input_, "result": result}
    if expect is not None:
        s["expect"] = expect
    if within is not None:
        s["within"] = within
    return s


UNCHANGED = {"canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
WRITTEN = {"canUndo": False, "canRedo": False, "dirty": True, "revision": "changed"}
NOT_ROAD = failed("not_a_road_project", "Arazi yüzeyi Harita ve Yol projelerinde olur (KentOS Harita, KentOS Yol); bu çizim ikisinden biri değil.")
CONFLICT = {"status": "conflict", "error": {
    "code": "revision_conflict", "message": "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın.",
    "path": "expectedRevision", "revision": "$current"}}
W = 1e-9


def road_of(surfaces):
    return {"surfaces": surfaces} if surfaces else None


OLD = accepted({"id": "t-1", "name": "Eski zemin", "points": {"uids": [Z1, Z2, Z3, Z4]}})


def file(command, title, note, base, cases):
    return {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1, "title": title,
            "note": note, "setup": base, "cases": cases}


# ── road.terrains.create ────────────────────────────────────────────────────────────────────────────────────────────

def create_cases():
    cases = []

    def written(name, input_, d, note=None, op="execute"):
        """A create that writes d (the new definition, accepted) after OLD."""
        d = accepted(d)
        out = {"surfaces": [OLD, d], "surface": report(d), "revision": "$current"}
        expect = {**WRITTEN, "road": road_of([OLD, d])} if op == "execute" else {**UNCHANGED, "road": road_of([OLD])}
        result = completed(out, warnings(d)) if op != "validate" else completed(None, warnings(d))
        cases.append({"name": name, **({"note": note} if note else {}), "steps": [step(op, input_, result, expect, W)]})

    def refused(name, input_, result, setup_=None, expect=None):
        c = {"name": name, "steps": [step("execute", input_, result, expect or {**UNCHANGED, "road": road_of([OLD])})]}
        if setup_ is not None:
            c["setup"] = setup_
        cases.append(c)

    pts = {"layers": ["zemin"]}
    brk = {"layers": ["kirik"]}
    written("Noktalar katmanından: kimliği ilk boş t-2, kabul edilmiş", {"name": "Mevcut zemin", "points": pts},
            {"id": "t-2", "name": "Mevcut zemin", "points": pts},
            "kotsuz nokta kullanılamaz (terrain_source_left), katmandaki çizgi nokta sayılmaz")
    written("Noktalar ve kırık hatlar", {"name": "Zemin", "points": pts, "breaklines": brk},
            {"id": "t-2", "name": "Zemin", "points": pts, "breaklines": brk})
    written("Sınırla", {"name": "Zemin", "points": pts, "breaklines": brk, "boundary": BOUND},
            {"id": "t-2", "name": "Zemin", "points": pts, "breaklines": brk, "boundary": BOUND})
    written("Sınır ve iki boşluk: alan ve kapalı çoklu çizgi",
            {"name": "Zemin", "points": pts, "breaklines": brk, "boundary": BOUND, "voids": [VOID1, VOID2]},
            {"id": "t-2", "name": "Zemin", "points": pts, "breaklines": brk, "boundary": BOUND, "voids": [VOID1, VOID2]})
    written("En uzun dış kenar 35 m: dış üçgenler atılır", {"name": "Zemin", "points": pts, "maxEdge": 35.0},
            {"id": "t-2", "name": "Zemin", "points": pts, "maxEdge": 35.0})
    written("Kendi kimliği ve toleransı", {"name": "Zemin", "id": "zemin-a", "points": pts, "tolerance": 0.01},
            {"id": "zemin-a", "name": "Zemin", "points": pts, "tolerance": 0.01})
    written("Grup kaynağı: grubun katmanının noktası da", {"name": "Zemin", "points": {"layers": ["zemin", "arazi"]}},
            {"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin", "arazi"]}})
    written("Nesne kimlikleriyle noktalar", {"name": "Zemin", "points": {"uids": [Z1, Z2, Z3, Z4, Z5]}},
            {"id": "t-2", "name": "Zemin", "points": {"uids": [Z1, Z2, Z3, Z4, Z5]}})
    written("Çizimde olmayan katman ve nesne: uyarıyla kurulur",
            {"name": "Zemin", "points": {"layers": ["zemin", "yok"], "uids": [U(999)]}},
            {"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin", "yok"], "uids": [U(999)]}})
    written("Nokta listesinde çizgi: türü uymuyor", {"name": "Zemin", "points": {"layers": ["zemin"], "uids": [BL2]}},
            {"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin"], "uids": [BL2]}})
    written("Yaylı kırık hat ve kotsuz kırık hat kullanılmaz",
            {"name": "Zemin", "points": pts, "breaklines": {"uids": [BL1, ARC, OPEN]}},
            {"id": "t-2", "name": "Zemin", "points": pts, "breaklines": {"uids": [BL1, ARC, OPEN]}})
    written("Açık çoklu çizgi boşluk olmaz, olmayan sınır yok sayılır",
            {"name": "Zemin", "points": pts, "boundary": U(998), "voids": [OPEN, VOID1]},
            {"id": "t-2", "name": "Zemin", "points": pts, "boundary": U(998), "voids": [OPEN, VOID1]})
    written("Aynı yerde aynı kot: tek köşe", {"name": "Zemin", "points": {"layers": ["zemin"], "uids": [DUP]}, "tolerance": 0.5},
            {"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin"], "uids": [DUP]}, "tolerance": 0.5})
    written("Plan yazmaz", {"name": "Zemin", "points": pts}, {"id": "t-2", "name": "Zemin", "points": pts}, op="plan")
    # Docs/adr/9407 decision 15: an object whose vertices mix Zs and no Zs is left out as `missing_z`, one with no Z as
    # `no_height`; a multi-point's points with Zs are taken.
    eksik = {"layers": ["kirik", "eksik"]}
    written("Eksik kot: Z'li ve Z'siz köşesi bir arada kırık hat kullanılmaz (missing_z), Z'siz olanın kotu yok",
            {"name": "Zemin", "points": pts, "breaklines": eksik},
            {"id": "t-2", "name": "Zemin", "points": pts, "breaklines": eksik},
            "eksik kotlu yol, tek ucu Z'li çizgi ve deliği Z'siz alan missing_z; hiç Z'si olmayan yol no_height")
    pts_eksik = {"layers": ["zemin", "eksik"]}
    written("Eksik kot: çoklu noktanın Z'li noktası alınır, Z'sizi söylenir",
            {"name": "Zemin", "points": pts_eksik}, {"id": "t-2", "name": "Zemin", "points": pts_eksik},
            "bir noktası Z'siz çoklu nokta missing_z, hiç Z'si olmayan no_height")
    # ADR 1520: a Harita project holds surfaces too, as a Yol project does.
    written("Harita projesinde de yüzey kurulur", {"name": "Zemin", "points": pts}, {"id": "t-2", "name": "Zemin", "points": pts})
    cases[-1]["setup"] = setup([OLD], work="map")
    written("Doğrulama yazmaz", {"name": "Zemin", "points": pts}, {"id": "t-2", "name": "Zemin", "points": pts},
            op="validate")
    refused("Yol projesi değil", {"name": "Zemin", "points": pts}, NOT_ROAD, setup(work="architecture"), {**UNCHANGED, "road": None})
    refused("Boş ad", {"name": "", "points": pts},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: yüzeyin adı boş olmamalı, başında ve sonunda boşluk olmamalı, en çok 120 karakter.", "name"))
    refused("Aynı ad, büyük küçük harf ayrımsız", {"name": "eski ZEMIN", "points": pts},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: bu adda başka bir yüzey var.", "name"))
    refused("Aynı kimlik", {"name": "Zemin", "id": "t-1", "points": pts},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: bu kimlikte başka bir yüzey var.", "id"))
    refused("Kaynaksız", {"name": "Zemin"},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: yüzeyin noktası ya da kırık hattı olmalı.", "points"))
    refused("Tolerans 1 m'den büyük", {"name": "Zemin", "points": pts, "tolerance": 2.0},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: kot toleransı 0'dan büyük, en çok 1 m olmalı.", "tolerance"))
    refused("Sınır boşluk da", {"name": "Zemin", "points": pts, "boundary": BOUND, "voids": [BOUND]},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: sınır aynı zamanda boşluk olamaz.", "voids"))
    refused("Geçersiz beklenen sürüm", {"name": "Zemin", "points": pts, "expectedRevision": "on"},
            failed("invalid_revision", "Beklenen sürüm “on” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision"))
    refused("Eski sürüme göre hazırlanmış", {"name": "Zemin", "points": pts, "expectedRevision": "41"}, CONFLICT)
    for name, d in [
        ("İki nokta yüzey olmaz", {"name": "Zemin", "points": {"uids": [Z1, Z2]}}),
        ("Bir yerde iki kot", {"name": "Zemin", "points": {"layers": ["zemin"], "uids": [DUP]}}),
        ("Kırık hattın üstünde başka kotlu nokta", {"name": "Zemin", "points": {"layers": ["zemin"], "uids": [ZCONF]},
                                                   "breaklines": {"uids": [BL1]}}),
        ("Sınır noktaların dışında", {"name": "Zemin", "points": pts, "boundary": BIG}),
    ]:
        refused(f"Kurulamıyor: {name.lower()}", d, unbuildable_error({"id": "t-2", **d}))
    return file("road.terrains.create", "Arazi yüzeyi oluştur (plan/road.md Y2.3, ADR 0900 §11)",
                "scripts/fixtures/road_terrain_command_cases.py yazar; kaynaklar ADR 0900 §10'un kuralıyla okunur, yüzey "
                "Triangle'ındır, ölçüler kesirlerle, özet kanonik JSON'un SHA-256'sıdır; KentOS kodu yok. `expect.road` "
                "projenin yol ayarlarıdır. Yüzey proje ayarıdır: geri alma adımı yazılmaz. Çizimde eksik kotlu nesneler "
                "`eksik` katmanındadır; yalnız eksik kot durumları onu adlandırır.",
                setup([OLD], missing=True), cases)


# ── road.terrains.edit ──────────────────────────────────────────────────────────────────────────────────────────────

def edit_cases():
    base = accepted({"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin"]}, "breaklines": {"layers": ["kirik"]},
                     "boundary": BOUND})
    stale = {**base, "id": "t-3", "name": "Eskimiş", "built": "0" * 64}
    weak = {"id": "t-4", "name": "Az nokta", "points": {"uids": [Z1, Z2]}}
    start = [OLD, base, stale, weak]
    cases = []

    def case(name, input_, after, surface, warns=None, op="execute", note=None):
        if warns is None:
            # A set or an accept says what its surface could not use; a remove says nothing.
            d = next((x for x in after if surface and x["id"] == surface["id"]), None)
            warns = warnings(d) if d else []
        out = {"surfaces": after, "revision": "$current"}
        if surface is not None:
            out["surface"] = surface
        # A write that leaves the settings as they were changes nothing: the drawing stays clean.
        writes = op == "execute" and after != start
        expect = {**WRITTEN, "road": road_of(after)} if writes else {**UNCHANGED, "road": road_of(start)}
        result = completed(out, warns) if op != "validate" else completed(None, warns)
        cases.append({"name": name, **({"note": note} if note else {}), "steps": [step(op, input_, result, expect, W)]})

    def refused(name, input_, result, setup_=None, road=start):
        c = {"name": name, "steps": [step("execute", input_, result, {**UNCHANGED, "road": road_of(road)})]}
        if setup_ is not None:
            c["setup"] = setup_
        cases.append(c)

    def put(i, d):
        out = list(start)
        out[i] = d
        return out

    renamed = {**base, "name": "Mevcut zemin"}
    del renamed["built"]
    kept = {**renamed, "built": base["built"]}
    case("Adı değişir, özet kalır: güncel", {"operation": "set", "surface": renamed}, put(1, kept), report(kept))
    widened = {k: v for k, v in base.items() if k != "built"}
    widened["voids"] = [VOID1]
    w2 = {**widened, "built": base["built"]}
    case("Boşluk eklenir: kabul edilene dek eskidi", {"operation": "set", "surface": widened}, put(1, w2), report(w2))
    me = {k: v for k, v in base.items() if k != "built"}
    me["maxEdge"] = 25.0
    me2 = {**me, "built": base["built"]}
    case("Kenar yöntemi değişir: eskidi", {"operation": "set", "surface": me}, put(1, me2), report(me2))
    # The edits (ADR 1560): each made on the surface of the sources, in their order; one that no longer fits is said.
    def edited(name, edits, note=None):
        e = {k: v for k, v in base.items() if k != "built"}
        e["edits"] = edits
        e2 = {**e, "built": base["built"]}
        case(name, {"operation": "set", "surface": e}, put(1, e2), report(e2), note=note)
    edited("Nokta ekle: boş bir yere", [{"op": "addPoint", "x": 20.0, "y": 25.0, "z": 102.9}])
    edited("Nokta ekle: kaydı olan yere eklenmez, söylenir", [{"op": "addPoint", "x": 21.0, "y": 24.0, "z": 99.0}])
    edited("Kot değiştir: noktanın kotu", [{"op": "setHeight", "x": 21.0, "y": 24.0, "z": 103.5}])
    edited("Kot değiştir: kırık hattın köşesi", [{"op": "setHeight", "x": 35.0, "y": 15.0, "z": 102.25}])
    edited("Kot değiştir: o yerde nokta yok", [{"op": "setHeight", "x": 25.0, "y": 25.0, "z": 103.0}])
    edited("Sırayla: eklenen noktanın kotu değişir",
           [{"op": "addPoint", "x": 25.0, "y": 20.0, "z": 102.0}, {"op": "setHeight", "x": 25.0, "y": 20.0, "z": 102.5}])
    edited("Kenar ekle: iki köşe arasında", [{"op": "addEdge", "ax": 21.0, "ay": 24.0, "bx": 35.0, "by": 15.0}])
    edited("Kenar ekle: kırık hattı kesen kenar yapılmaz", [{"op": "addEdge", "ax": 21.0, "ay": 24.0, "bx": 10.0, "by": 5.0}])
    edited("Kenar ekle: sınıra oturtulan köşeden", [{"op": "addEdge", "ax": 2.0, "ay": 28.0, "bx": 21.0, "by": 24.0}])
    edited("Kenar ekle: sınırı kesen kenar yapılmaz", [{"op": "addEdge", "ax": 0.0, "ay": 0.0, "bx": 21.0, "by": 24.0}])
    edited("Kenar ekle: bir ucu köşe değil", [{"op": "addEdge", "ax": 21.0, "ay": 24.0, "bx": 25.0, "by": 25.0}])
    edited("Kenar ekle: önceki kenarı kesen yapılmaz",
           [{"op": "addEdge", "ax": 21.0, "ay": 24.0, "bx": 35.0, "by": 15.0},
            {"op": "addEdge", "ax": 30.0, "ay": 5.0, "bx": 40.0, "by": 30.0}],
           "ikincisi birincisini kesmiyorsa yapılır; kesiyorsa söylenir")
    edited("Üçgen sil: içerideki üçgen", [{"op": "removeTriangle", "x": 20.0, "y": 20.0}])
    edited("Üçgen sil: dışarıda üçgen yok", [{"op": "removeTriangle", "x": 50.0, "y": 50.0}])
    edited("Üçgen sil: aynı yer iki kez", [{"op": "removeTriangle", "x": 20.0, "y": 20.0},
                                          {"op": "removeTriangle", "x": 20.0, "y": 20.0}])
    edited("Dört düzenleme birlikte",
           [{"op": "addPoint", "x": 20.0, "y": 25.0, "z": 102.9}, {"op": "setHeight", "x": 21.0, "y": 24.0, "z": 103.5},
            {"op": "addEdge", "ax": 21.0, "ay": 24.0, "bx": 35.0, "by": 15.0},
            {"op": "removeTriangle", "x": 6.0, "y": 10.0}])
    lost = {k: v for k, v in base.items() if k != "built"}
    lost["points"] = {"layers": ["zemin", "yok"]}
    lost2 = {**lost, "built": base["built"]}
    case("Olmayan katman: uyarıyla yazılır", {"operation": "set", "surface": lost}, put(1, lost2), report(lost2))
    acc = accepted(stale)
    case("Eskimiş yüzey kabul edilir", {"operation": "accept", "id": "t-3"}, put(2, acc), report(acc))
    case("Güncel yüzeyi kabul etmek bir şey değiştirmez", {"operation": "accept", "id": "t-2"}, start, report(base))
    case("Kaldır", {"operation": "remove", "id": "t-3"}, [OLD, base, weak], None)
    case("Plan yazmaz", {"operation": "accept", "id": "t-3"}, put(2, acc), report(acc), op="plan")
    case("Doğrulama yazmaz", {"operation": "remove", "id": "t-1"}, [base, stale, weak], None, op="validate")
    cases.append({"name": "Son yüzey kalkınca yol ayarı da kalkar", "setup": setup([OLD]),
                  "steps": [step("execute", {"operation": "remove", "id": "t-1"},
                                 completed({"surfaces": [], "revision": "$current"}), {**WRITTEN, "road": None})]})
    refused("Yol projesi değil", {"operation": "remove", "id": "t-1"}, NOT_ROAD, setup(work="architecture"), None)
    refused("set'te yüzey yok", {"operation": "set"}, failed("no_terrain", "Yazılacak yüzeyin tanımını (surface) verin.", "surface"))
    refused("accept'te kimlik yok", {"operation": "accept"}, failed("no_id", "Yüzeyin kimliğini (id) verin.", "id"))
    refused("remove'da boş kimlik", {"operation": "remove", "id": ""}, failed("no_id", "Yüzeyin kimliğini (id) verin.", "id"))
    refused("set özet yazmaz", {"operation": "set", "surface": base},
            failed("invalid_terrain", "Özet (built) yazılmaz; yüzeyi kabul etmek için accept kullanın.", "surface.built"))
    refused("set'te geçersiz en uzun kenar", {"operation": "set", "surface": {**renamed, "maxEdge": -1.0}},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: en uzun dış kenar 0'dan büyük olmalı.", "surface.maxEdge"))
    zero = {k: v for k, v in renamed.items()}
    zero["edits"] = [{"op": "addEdge", "ax": 1.0, "ay": 2.0, "bx": 1.0, "by": 2.0}]
    refused("set'te iki ucu aynı yerde kenar", {"operation": "set", "surface": zero},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: kenarın iki ucu aynı yerde.", "surface.edits[0]"))
    refused("set'te olmayan yüzey", {"operation": "set", "surface": {**renamed, "id": "t-9", "name": "Yeni"}},
            failed("unknown_terrain", "“t-9” kimlikli yüzey projede yok. Var olan bir yüzeyin kimliğini verin.", "surface.id"))
    refused("accept'te olmayan yüzey", {"operation": "accept", "id": "t-9"},
            failed("unknown_terrain", "“t-9” kimlikli yüzey projede yok. Var olan bir yüzeyin kimliğini verin.", "id"))
    refused("Kurulamayan yüzey kabul edilmez", {"operation": "accept", "id": "t-4"}, unbuildable_error(weak))
    refused("Eski sürüme göre hazırlanmış", {"operation": "accept", "id": "t-3", "expectedRevision": "41"}, CONFLICT)
    refused("Geçersiz beklenen sürüm", {"operation": "remove", "id": "t-3", "expectedRevision": "-1"},
            failed("invalid_revision", "Beklenen sürüm “-1” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision"))
    # Yüzey yapıştır (docs/adr/3920): the pad (its own surface, t-5) pasted into the ground; the drawing holds the pad.
    pad = accepted({"id": "t-5", "name": "Dolgu", "breaklines": {"layers": ["dolgu"]}})
    pstart = start + [pad]

    def pasting(name, edits, note=None, list_=None):
        lst = list_ or pstart
        e = {k: v for k, v in base.items() if k != "built"}
        e["edits"] = edits
        e2 = {**e, "built": base["built"]}
        after = [e2 if x["id"] == "t-2" else x for x in lst]
        out = {"surfaces": after, "surface": report(e2, lst), "revision": "$current"}
        cases.append({"name": name, **({"note": note} if note else {}), "setup": setup(lst, pad=True),
                      "steps": [step("execute", {"operation": "set", "surface": e}, completed(out, warnings(e2, lst)),
                                     {**WRITTEN, "road": road_of(after)}, W)]})
    pasting("Yüzey yapıştır: dolgu yüzeyi zemine yapıştırılır", [{"op": "paste", "terrain": "t-5"}],
            "dolgunun altındaki kayıtlar ve onu kesen kırık hat gider; dolgunun köşeleri ve kenarları gelir, üçgenleri "
            "aynen kurulur")
    pasting("Yüzey yapıştır: sonra verilen kot dolgunun köşesinde",
            [{"op": "paste", "terrain": "t-5"}, {"op": "setHeight", "x": 15.0, "y": 11.0, "z": 103.25}])
    pasting("Yüzey yapıştır: önce eklenen nokta dolgunun altında kalır",
            [{"op": "addPoint", "x": 20.0, "y": 20.0, "z": 99.0}, {"op": "paste", "terrain": "t-5"}])
    pasting("Yüzey yapıştır: olmayan yüzey söylenir", [{"op": "paste", "terrain": "t-9"}])
    pasting("Yüzey yapıştır: kurulamayan yüzey söylenir", [{"op": "paste", "terrain": "t-4"}])
    # Not accepted: the ground it pastes has two triangulations (the breaklines' ends are on one circle), so its digest
    # is not one; the case does not make it.
    back = {"id": "t-5", "name": "Dolgu", "breaklines": {"layers": ["dolgu"]}, "edits": [{"op": "paste", "terrain": "t-2"}]}
    cstart = start + [back]
    pasting("Yüzey yapıştır: geri yapıştıran yüzey döngü olur", [{"op": "paste", "terrain": "t-5"}],
            "dolgu zemini yapıştırıyor; zemin dolguyu yapıştıramaz, kendi kaynaklarıyla kurulur", cstart)
    refused("set'te kendini yapıştıran yüzey", {"operation": "set", "surface": {**renamed, "edits": [{"op": "paste", "terrain": "t-2"}]}},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: yüzey kendini yapıştıramaz.", "surface.edits[0]"))
    refused("set'te kimliksiz yapıştırma", {"operation": "set", "surface": {**renamed, "edits": [{"op": "paste", "terrain": " "}]}},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: yapıştırılacak yüzeyin kimliği boş.", "surface.edits[0]"))
    return file("road.terrains.edit", "Arazi yüzeyini düzenle (plan/road.md Y2.3, ADR 0900 §11)",
                "scripts/fixtures/road_terrain_command_cases.py yazar; KentOS kodu yok. `expect.road` projenin yol ayarlarıdır.",
                setup(start), cases)


# ── road.terrains.query ─────────────────────────────────────────────────────────────────────────────────────────────

def query_cases():
    full = accepted({"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin"]}, "breaklines": {"layers": ["kirik"]},
                     "boundary": BOUND, "voids": [VOID1, VOID2]})
    open_ = accepted({"id": "t-3", "name": "Açık zemin", "points": {"layers": ["zemin", "arazi"]}, "maxEdge": 35.0})
    stale = {**open_, "id": "t-4", "name": "Eskimiş", "built": "f" * 64}
    weak = {"id": "t-5", "name": "Az nokta", "points": {"uids": [Z1, Z2]}}
    fresh = {"id": "t-6", "name": "Yeni", "points": {"layers": ["zemin"]}}
    start = [OLD, full, open_, stale, weak, fresh]
    cases = []
    s_full = build(gather(full)[0])
    s_open = build(gather(open_)[0])

    def q(name, input_, out, note=None):
        # Docs/adr/1033: how heights and sections were read, said when the surface gave either.
        if ("at" in input_ or "along" in input_) and ("heights" in out or "section" in out):
            out = {**out, "interpolation": "linear"}
        cases.append({"name": name, **({"note": note} if note else {}),
                      "steps": [step("execute", input_, completed(out), {**UNCHANGED, "road": road_of(start)}, W)]})

    def refused(name, input_, result, setup_=None):
        c = {"name": name, "steps": [step("execute", input_, result, {**UNCHANGED})]}
        if setup_ is not None:
            c["setup"] = setup_
        cases.append(c)

    q("Bütün yüzeyler ve durumları", {}, {"surfaces": [report(d) for d in start]},
      "güncel, eskimiş, kurulamayan ve hiç kabul edilmemiş yüzey")
    q("Kimliğiyle bir yüzey", {"surface": "t-2"}, {"surfaces": [report(full)]})
    q("Adıyla, büyük küçük harf ayrımsız", {"surface": "açık ZEMİN".replace("İ", "i")}, {"surfaces": [report(open_)]})
    places = [[20.0, 15.0], [10.0, 10.0], [21.0, 10.0], [30.0, 20.5], [1.0, 1.0], [50.0, 50.0], [12.5, 7.25]]
    q("Kotlar: içeride, boşlukta, sınırın dışında", {"surface": "t-2", "at": places},
      {"surfaces": [report(full)], "heights": [height(s_full, p) for p in places]})
    q("Kırık hattın üstünde kot hattınkidir", {"surface": "t-2", "at": [[20.0, 5.0], [11.0, 15.0]]},
      {"surfaces": [report(full)], "heights": [height(s_full, p) for p in [[20.0, 5.0], [11.0, 15.0]]]})
    q("Köşede kot noktanın kotudur", {"surface": "t-3", "at": [[21.0, 24.0], [31.0, 10.0]]},
      {"surfaces": [report(open_)], "heights": [height(s_open, p) for p in [[21.0, 24.0], [31.0, 10.0]]]})
    for name, line, s, d in [
        ("Kesit: boşluğu geçen hat", [[3.0, 10.0], [37.0, 10.0]], s_full, full),
        ("Kesit: sınırın dışından başlayıp biten hat", [[-1.0, 20.0], [41.0, 20.0]], s_full, full),
        ("Kesit: iki parçalı hat", [[4.0, 4.0], [20.0, 20.0], [36.0, 4.0]], s_full, full),
        ("Kesit: kırık hat boyunca", [[5.0, 15.0], [35.0, 15.0]], s_full, full),
        ("Kesit: açık zeminde çapraz", [[0.0, 0.0], [40.0, 30.0]], s_open, open_),
        ("Kesit: bütünüyle dışarıda", [[50.0, 0.0], [60.0, 10.0]], s_full, full),
        ("Kesit: sıfır boylu parça atlanır", [[4.0, 25.0], [4.0, 25.0], [36.0, 25.0]], s_full, full),
    ]:
        q(name, {"surface": d["id"], "along": line}, {"surfaces": [report(d)], "section": section(s, line)})
    q("Kot ve kesit birlikte", {"surface": "t-3", "at": [[20.0, 15.0]], "along": [[0.0, 15.0], [40.0, 15.0]]},
      {"surfaces": [report(open_)], "heights": [height(s_open, [20.0, 15.0])],
       "section": section(s_open, [[0.0, 15.0], [40.0, 15.0]])})
    edited = accepted({**{k: v for k, v in full.items() if k != "built"}, "id": "t-7", "name": "Düzenlenmiş",
                       "edits": [{"op": "addPoint", "x": 25.0, "y": 25.0, "z": 104.5},
                                 {"op": "removeTriangle", "x": 6.0, "y": 10.0}]})
    s_edit = build(gather(edited)[0])
    eplaces = [[25.0, 25.0], [6.0, 10.0], [24.0, 24.0]]
    cases.append({"name": "Düzenlenmiş yüzeyde kot: eklenen nokta, silinen üçgen",
                  "setup": setup(start + [edited]),
                  "steps": [step("execute", {"surface": "t-7", "at": eplaces},
                                 completed({"surfaces": [report(edited)], "heights": [height(s_edit, p) for p in eplaces],
                                            "interpolation": "linear"}),
                                 {**UNCHANGED, "road": road_of(start + [edited])}, W)]})
    q("Kurulamayan yüzeyde kot yok", {"surface": "t-5", "at": [[10.0, 10.0]]}, {"surfaces": [report(weak)]})
    q("Kesit: sınırın ve boşluğun kenarı boyunca", {"surface": "t-2", "along": [[2.0, 2.0], [38.0, 2.0], [38.0, 28.0]]},
      {"surfaces": [report(full)], "section": section(s_full, [[2.0, 2.0], [38.0, 2.0], [38.0, 28.0]])})
    refused("Yol projesi değil", {}, NOT_ROAD, setup(work="architecture"))
    refused("Olmayan yüzey", {"surface": "yok"}, failed("unknown_terrain", "“yok” kimlikli ya da adlı yüzey projede yok.", "surface"))
    refused("Yüzeysiz kot", {"at": [[1.0, 1.0]]},
            failed("no_terrain", "Kot ve kesit bir yüzeyde sorulur: yüzeyin kimliğini ya da adını (surface) verin.", "surface"))
    refused("Tek yerli hat", {"surface": "t-2", "along": [[1.0, 1.0]]},
            failed("invalid_places", "Kesit hattı en az iki yerden oluşur.", "along"))
    # Yüzey yapıştır (docs/adr/3920): the ground with the pad pasted; on the pad its own planes, round it the ground's.
    pad = accepted({"id": "t-8", "name": "Dolgu", "breaklines": {"layers": ["dolgu"]}})
    son = {"id": "t-9", "name": "Son zemin", "points": {"layers": ["zemin"]}, "breaklines": {"layers": ["kirik"]},
           "boundary": BOUND, "edits": [{"op": "paste", "terrain": "t-8"}]}
    pstart = start + [pad, son]
    son = accepted(son, pstart)
    pstart = start + [pad, son]
    g_son = gather(son, pstart)[0]
    s_son = build(g_son)
    pplaces = [[20.0, 15.0], [12.5, 8.0], [35.0, 25.0], [21.0, 24.0], [5.0, 15.0]]
    # The ground's boundary corners (2, 2), (38, 2) and its breakline's ends (10, 5), (30, 5) are on one circle: the
    # strip between has two triangulations; no place asked is in it.
    quads = ambiguous(s_son, g_son)
    assert all(decided(quads, q) for q in pplaces), quads
    cases.append({"name": "Yapıştırılmış yüzeyde kot: dolgunun üstünde, şevinde, dışında",
                  "note": "dolgunun üstü 103 m; şevi dolgunun düzlemleri; dışarıda zeminin üçgenleri, dolguyu kesen "
                          "kırık hat yok",
                  "setup": setup(pstart, pad=True),
                  "steps": [step("execute", {"surface": "t-9", "at": pplaces},
                                 completed({"surfaces": [report(son, pstart)],
                                            "heights": [height(s_son, q) for q in pplaces], "interpolation": "linear"}),
                                 {**UNCHANGED, "road": road_of(pstart)}, W)]})
    return file("road.terrains.query", "Arazi yüzeyini sorgula (plan/road.md Y2.3, ADR 0900 §11)",
                "scripts/fixtures/road_terrain_command_cases.py yazar; kotlar ve kesitler kesirlerle Triangle'ın üçgenleri "
                "üstünde; KentOS kodu yok. Sorgu hiçbir şey yazmaz.",
                setup(start), cases)


# ── road.terrains.contours ──────────────────────────────────────────────────────────────────────────────────────

def contours(s, interval, base, major):
    """Each level from base by interval within the kept corners' heights; a level crosses an edge whose corners lie on
    its two sides (a corner on it counts above); pieces chained by their edges; a line from its fixed place."""
    import math
    used = {i for t in s["tris"] for i in t}
    lo, hi = min(s["z"][i] for i in used), max(s["z"][i] for i in used)
    first, last = math.ceil((lo - base) / interval), math.floor((hi - base) / interval)
    out = []
    for k in range(first, last + 1):
        z = base + k * interval
        above = lambda i: s["z"][i] >= z
        def cross(a, b):
            (ax, ay), (bx, by) = s["xy"][a], s["xy"][b]
            t = (F(z) - F(s["z"][a])) / (F(s["z"][b]) - F(s["z"][a]))
            return (float(F(ax) + t * (F(bx) - F(ax))), float(F(ay) + t * (F(by) - F(ay))))
        pieces = []
        for t in s["tris"]:
            e = [tuple(sorted((a, b))) for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])) if above(a) != above(b)]
            if len(e) == 2:
                pieces.append(e)
        at = {}
        for i, p in enumerate(pieces):
            for e in p:
                at.setdefault(e, []).append(i)
        used_p = [False] * len(pieces)
        order = sorted(range(len(pieces)), key=lambda i: min(len(at[e]) for e in pieces[i]))
        lines = []
        for start in order:
            if used_p[start]:
                continue
            e0, e1 = pieces[start]
            frm = e0 if len(at[e0]) == 1 else e1 if len(at[e1]) == 1 else e0
            chain, piece, edge = [frm], start, frm
            while True:
                used_p[piece] = True
                edge = pieces[piece][1] if pieces[piece][0] == edge else pieces[piece][0]
                chain.append(edge)
                nxt = [i for i in at[edge] if not used_p[i]]
                if not nxt:
                    break
                piece = nxt[0]
            pts = [cross(*e) for e in chain]
            closed = len(chain) > 2 and chain[0] == chain[-1]
            # A line through a corner on the level meets it twice: one place.
            pts = [p for i, p in enumerate(pts) if i == 0 or p != pts[i - 1]]
            if closed and len(pts) > 1 and pts[0] == pts[-1]:
                pts = pts[:-1]
            # A level touching the surface at a corner only draws no line.
            if len(pts) < (3 if closed else 2):
                continue
            if closed:
                n = len(pts)
                s0 = min(range(n), key=lambda i: pts[i])
                fwd = pts[(s0 + 1) % n] < pts[(s0 - 1) % n]
                pts = [pts[(s0 + j) % n] if fwd else pts[(s0 - j) % n] for j in range(n)]
            elif pts[-1] < pts[0]:
                pts.reverse()
            lines.append({"z": z, "major": major > 0 and k % major == 0, "closed": closed, "points": [list(p) for p in pts]})
        lines.sort(key=lambda l: tuple(l["points"][0]))
        out += lines
    return out


def contour_cases():
    full = accepted({"id": "t-2", "name": "Zemin", "points": {"layers": ["zemin"]}, "breaklines": {"layers": ["kirik"]},
                     "boundary": BOUND, "voids": [VOID1, VOID2]})
    open_ = accepted({"id": "t-3", "name": "Açık zemin", "points": {"layers": ["zemin", "arazi"]}, "maxEdge": 35.0})
    weak = {"id": "t-5", "name": "Az nokta", "points": {"uids": [Z1, Z2]}}
    start = [OLD, full, open_, weak]
    s_full, s_open = build(gather(full)[0]), build(gather(open_)[0])
    n = len(ENTITIES)
    cases = []

    def drawn(name, input_, s, interval, base=0.0, major=5, warns=(), op="execute", layer="esyukselti", note=None):
        lines = contours(s, interval, base, major)
        written = op == "execute"
        out = {"lines": lines, "revision": "$current"}
        if written:
            out["uids"] = "$any"
        expect = ({"canUndo": True, "canRedo": False, "dirty": True, "revision": "changed",
                   "ids": list(range(1, n + len(lines) + 1)), "road": road_of(start)}
                  if written else {**UNCHANGED, "ids": list(range(1, n + 1))})
        result = completed(out, warns) if op != "validate" else completed(None, warns)
        cases.append({"name": name, **({"note": note} if note else {}),
                      "steps": [step(op, {"layerId": layer, **input_}, result, expect, W)]})

    def refused(name, input_, result, setup_=None):
        c = {"name": name, "steps": [step("execute", {"layerId": "esyukselti", **input_}, result,
                                          {**UNCHANGED, "ids": list(range(1, n + 1))})]}
        if setup_ is not None:
            c["setup"] = setup_
        cases.append(c)

    drawn("Yarım metrede bir, her beşinci ana eğri", {"surface": "t-2", "interval": 0.5}, s_full, 0.5,
          note="sınır ve boşluklar yüzeyin dışında: eğri onlarda kesilir")
    drawn("Çeyrek metre: köşelerden geçen düzeyler", {"surface": "t-3", "interval": 0.25}, s_open, 0.25)
    drawn("Metrede bir, ana eğri yok", {"surface": "t-2", "interval": 1.0, "majorEvery": 0}, s_full, 1.0, major=0)
    drawn("Taban kotu 100,25", {"surface": "t-3", "interval": 0.5, "base": 100.25}, s_open, 0.5, base=100.25)
    drawn("Her ikinci düzey ana", {"surface": "t-2", "interval": 0.25, "majorEvery": 2}, s_full, 0.25, major=2)
    drawn("Adıyla, büyük küçük harf ayrımsız", {"surface": "AÇIk zemin".lower().replace("açik", "açık"), "interval": 0.5},
          s_open, 0.5)
    drawn("Eksi taban kotu", {"surface": "t-2", "interval": 0.5, "base": -0.5, "majorEvery": 3}, s_full, 0.5, base=-0.5,
          major=3)
    drawn("Geniş aralık: tek düzey", {"surface": "t-3", "interval": 2.0}, s_open, 2.0)
    drawn("Plan yazmaz", {"surface": "t-2", "interval": 0.5}, s_full, 0.5, op="plan")
    drawn("Doğrulama yazmaz", {"surface": "t-3", "interval": 1.0}, s_open, 1.0, op="validate")
    drawn("Gizli katmana uyarıyla", {"surface": "t-3", "interval": 1.0}, s_open, 1.0, layer="gizli",
          warns=[{"code": "layer_hidden", "message": "“Gizli” katmanı gizli; çizilen nesne görünmeyecek.", "path": "layerId"}])
    bad = failed("invalid_contours", "Eş yükselti aralığı 0'dan büyük bir sayı, taban kotu sonlu bir sayı olmalı.", "interval")
    refused("Yol projesi değil", {"surface": "t-2", "interval": 0.5}, NOT_ROAD, setup(work="architecture"))
    refused("Sıfır aralık", {"surface": "t-2", "interval": 0.0}, bad)
    refused("Eksi aralık", {"surface": "t-2", "interval": -1.0}, bad)
    refused("Çok sık düzey", {"surface": "t-3", "interval": 0.0001},
            failed("invalid_contours", "Bu aralıkla yüzeyi 10 000'den çok düzey keser; aralığı büyütün.", "interval"))
    refused("Kesen düzey yok", {"surface": "t-2", "interval": 10.0},
            failed("no_contours", "Bu aralıkla yüzeyi kesen eş yükselti eğrisi yok; aralığı ya da taban kotunu değiştirin.", "interval"))
    refused("Olmayan katman", {"surface": "t-2", "interval": 0.5, "layerId": "yok"},
            failed("layer_not_found", "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"))
    refused("Grup katman değil", {"surface": "t-2", "interval": 0.5, "layerId": "arazi"},
            failed("not_a_layer", "“Arazi” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"))
    refused("Kilitli katman", {"surface": "t-2", "interval": 0.5, "layerId": "kilitli"},
            failed("layer_locked", "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId"))
    refused("Olmayan yüzey", {"surface": "yok", "interval": 0.5},
            failed("unknown_terrain", "“yok” kimlikli ya da adlı yüzey projede yok.", "surface"))
    refused("Kurulamayan yüzey", {"surface": "t-5", "interval": 0.5}, unbuildable_error(weak))
    refused("Eski sürüme göre hazırlanmış", {"surface": "t-2", "interval": 0.5, "expectedRevision": "41"}, CONFLICT)
    refused("Geçersiz beklenen sürüm", {"surface": "t-2", "interval": 0.5, "expectedRevision": "x"},
            failed("invalid_revision", "Beklenen sürüm “x” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision"))
    return file("road.terrains.contours", "Eş yükselti eğrileri (plan/road.md Y2.5, ADR 0900 §13)",
                "scripts/fixtures/road_terrain_command_cases.py yazar; eğriler Triangle'ın üçgenleri üstünde kesirlerle, "
                "zincirler ve sıraları ADR'nin kuralıyla; KentOS kodu yok. Yazma tek geri alma adımıdır.",
                setup(start), cases)


# ── file.import.landxml ─────────────────────────────────────────────────────────────────────────────────────────

LX = ROOT / "fixtures/landxml/v1"
NS = "http://www.landxml.org/schema/LandXML-1.2"


def lx_points(seed, n, spread=40.0):
    import random
    r = random.Random(seed)
    pts = [(0.0, 0.0), (spread, 0.0), (spread, spread * 0.75), (0.0, spread * 0.75)]
    while len(pts) < n:
        p = (round(r.uniform(1, spread - 1), 2), round(r.uniform(1, spread * 0.75 - 1), 2))
        if p not in pts:
            pts.append(p)
    return [(x, y, round(100 + 0.05 * x + 0.03 * y + 0.4 * ((x - 20) / 20) ** 2, 3)) for x, y in pts]


def lx_text(surfaces, unit="meter", system="Metric", root="LandXML"):
    """A LandXML 1.2 file: each surface (name, points [(id, x, y, z)], faces [(ids, ignored)], breaklines
    [[(x, y, z)]], boundaries [(kind, [(x, y)])]); coordinates written northing first."""
    import xml.etree.ElementTree as ET
    def num(v):
        return repr(float(v))
    land = ET.Element(root, {"xmlns": NS, "version": "1.2"})
    ET.SubElement(ET.SubElement(land, "Units"), system, {"linearUnit": unit})
    ss = ET.SubElement(land, "Surfaces")
    for sf in surfaces:
        el = ET.SubElement(ss, "Surface", {"name": sf["name"]})
        if sf.get("breaklines") or sf.get("boundaries"):
            src = ET.SubElement(el, "SourceData")
            if sf.get("boundaries"):
                bs = ET.SubElement(src, "Boundaries")
                for kind, ring in sf["boundaries"]:
                    b = ET.SubElement(bs, "Boundary", {"bndType": kind})
                    closed = ring + [ring[0]]
                    ET.SubElement(b, "PntList2D").text = " ".join(f"{num(y)} {num(x)}" for x, y in closed)
            if sf.get("breaklines"):
                bl = ET.SubElement(src, "Breaklines")
                for line in sf["breaklines"]:
                    b = ET.SubElement(bl, "Breakline")
                    ET.SubElement(b, "PntList3D").text = " ".join(f"{num(y)} {num(x)} {num(z)}" for x, y, z in line)
        d = ET.SubElement(el, "Definition", {"surfType": "TIN"})
        if sf.get("points") is not None:
            pn = ET.SubElement(d, "Pnts")
            for pid, x, y, z in sf["points"]:
                ET.SubElement(pn, "P", {"id": str(pid)}).text = sf.get("raw", {}).get(pid, f"{num(y)} {num(x)} {num(z)}")
        if sf.get("faces"):
            fc = ET.SubElement(d, "Faces")
            for ids, ignored in sf["faces"]:
                ET.SubElement(fc, "F", {"i": "1"} if ignored else {}).text = " ".join(str(i) for i in ids)
    return '<?xml version="1.0" encoding="UTF-8"?>\n' + ET.tostring(land, encoding="unicode") + "\n"


def lx_faces(points):
    """The points' own Delaunay (Triangle), the file's TIN."""
    xy = [(x, y) for _, x, y, _ in points]
    return [([points[i][0] for i in t], False) for t in tri.triangulate(xy, [])]


def lx_files():
    """The fixture files: name → (text, its surfaces as KentOS reads them: metres, x east)."""
    base = [(i + 1, x, y, z) for i, (x, y, z) in enumerate(lx_points(7, 14))]
    files = {}
    files["zemin.xml"] = [{"name": "Mevcut zemin", "points": base, "faces": lx_faces(base)}]
    bl = [(5.0, 15.0, 101.2), (35.0, 15.0, 102.9)]
    # No point of the base on the breakline's line (y = 15): its height would be checked against the line's.
    pts = [p for p in base if p[2] != 15.0]
    files["kirikli.xml"] = [{"name": "Zemin", "points": pts, "faces": lx_faces(pts),
                             "breaklines": [bl],
                             "boundaries": [("outer", [(2.0, 2.0), (38.0, 2.0), (38.0, 28.0), (2.0, 28.0)]),
                                            ("void", [(18.0, 20.0), (24.0, 20.0), (24.0, 24.0), (18.0, 24.0)])]}]
    files["iki-yuzey.xml"] = [{"name": "EG", "points": base, "faces": lx_faces(base)},
                              {"name": "FG", "points": base[:8], "faces": lx_faces(base[:8])}]
    ign = lx_faces(base)
    files["gizli-ucgen.xml"] = [{"name": "Zemin", "points": base, "faces": [(f, k % 3 == 0) for k, (f, _) in enumerate(ign)]}]
    files["eksik.xml"] = [{"name": "Zemin", "points": base + [(3, 1.0, 1.0, 1.0)],
                           "faces": lx_faces(base) + [([1, 2, 99], False)],
                           "boundaries": [("outer", [(2.0, 2.0), (38.0, 2.0), (38.0, 28.0), (2.0, 28.0)]),
                                          ("outer", [(3.0, 3.0), (30.0, 3.0), (30.0, 20.0)])]}]
    files["cift-kot.xml"] = [{"name": "Zemin", "points": base + [(99, base[5][1], base[5][2], base[5][3] + 1.0)]}]
    files["az.xml"] = [{"name": "Zemin", "points": base[:2]}]
    files["noktasiz.xml"] = [{"name": "Zemin", "points": []}]
    files["bos.xml"] = []
    files["bozuk-sayi.xml"] = [{"name": "Zemin", "points": base[:3], "raw": {2: "on iki"}}]
    return files, base


def lx_write(check):
    files, _ = lx_files()
    texts = {name: lx_text(sfs) for name, sfs in files.items()}
    files_ft = [{"name": "Zemin", "points": [(i, x, y, z) for i, x, y, z in lx_files()[1]], "faces": []}]
    texts["fit.xml"] = lx_text(files_ft, unit="foot", system="Imperial")
    texts["kok.xml"] = lx_text([], root="Kok")
    texts["bozuk.xml"] = "<LandXML><Surfaces>\n"
    bad = False
    for name, text in texts.items():
        path = LX / name
        if check:
            if not path.exists() or path.read_text("utf-8") != text:
                print(f"güncel değil: {path.relative_to(ROOT)}")
                bad = True
        else:
            LX.mkdir(parents=True, exist_ok=True)
            path.write_text(text, "utf-8")
    return bad


def lx_import(sf, metres=1.0):
    """The answer's output and the definition's shape for a file surface sf (file units), as file.import.landxml
    takes it: points, breaklines, the first outer boundary, the voids; the surface made again; the faces compared."""
    k = metres
    seen, kept_pts = set(), []
    for pid, x, y, z in sf["points"]:
        if pid in seen:
            continue
        seen.add(pid)
        kept_pts.append((pid, x * k, y * k, z * k))
    lines = [[(x * k, y * k, z * k) for x, y, z in l] for l in sf.get("breaklines", [])]
    outers = [r for kind, r in sf.get("boundaries", []) if kind == "outer"]
    voids = [r for kind, r in sf.get("boundaries", []) if kind == "void"]
    outer = [(x * k, y * k) for x, y in outers[0]] if outers else None
    voids = [[(x * k, y * k) for x, y in r] for r in voids]
    g = {"points": [(x, y, z, None) for _, x, y, z in kept_pts], "breaklines": [(l, False, None) for l in lines],
         "boundary": (outer, None) if outer else None, "voids": [(r, None) for r in voids], "tolerance": None,
         "maxEdge": None}
    surf = build(g)
    at = {pid: (x, y, z) for pid, x, y, z in kept_pts}
    faces = [f for f in sf.get("faces", []) if all(i in at for i in f[0])]
    kept = [f for f in faces if not f[1]]
    differs = None
    for ids, _ in kept:
        a, b, c = [at[i] for i in ids]
        cx, cy, cz = (a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0
        h = tri.barycentric(surf["xy"], surf["z"], surf["tris"], (cx, cy))
        if h is not None:
            differs = abs(h - cz) if differs is None else max(differs, abs(h - cz))
    return {"points": len(kept_pts), "breaklines": len(lines), "boundary": outer is not None, "voids": len(voids),
            "faces": len(kept), "ignored": len(faces) - len(kept), "differs": differs, "figures": figures(surf),
            "objects": len(kept_pts) + len(lines) + (1 if outer else 0) + len(voids)}


def landxml_cases():
    files, base = lx_files()
    n = len(ENTITIES)
    start = [OLD]
    cases = []

    def taken(name, input_, sf, unit="meter", metres=1.0, kentos_name=None, warns=(), op="execute", layer="zemin",
              note=None):
        r = lx_import(sf, metres)
        terrain = {"id": "t-2", "name": kentos_name or sf["name"], "state": "current", "digest": "$any", "built": "$any",
                   "figures": r["figures"], "algorithm": "kentos.cdt/1"}
        out = {"surface": sf["name"], "unit": unit, "points": r["points"], "breaklines": r["breaklines"],
               "boundary": r["boundary"], "voids": r["voids"], "faces": r["faces"], "ignored": r["ignored"],
               "terrain": terrain, "revision": "$current"}
        if r["differs"] is not None:
            out["differs"] = r["differs"]
        definition = {"id": "t-2", "name": kentos_name or sf["name"], "points": {"uids": "$any"}, "built": "$any"}
        if r["breaklines"]:
            definition["breaklines"] = {"uids": "$any"}
        if r["boundary"]:
            definition["boundary"] = "$any"
        if r["voids"]:
            definition["voids"] = "$any"
        if op == "execute":
            out["uids"] = "$any"
            expect = {"canUndo": True, "canRedo": False, "dirty": True, "revision": "changed",
                      "ids": list(range(1, n + r["objects"] + 1)), "road": road_of([OLD, definition])}
        else:
            expect = {**UNCHANGED, "ids": list(range(1, n + 1)), "road": road_of(start)}
        result = completed(out, warns) if op != "validate" else completed(None, warns)
        cases.append({"name": name, **({"note": note} if note else {}),
                      "steps": [step(op, {"layerId": layer, **input_}, result, expect, W)]})

    def refused(name, input_, result, setup_=None, road=start):
        c = {"name": name, "steps": [step("execute", {"layerId": "zemin", **input_}, result,
                                          {**UNCHANGED, "ids": list(range(1, n + 1)), "road": road_of(road)})]}
        if setup_ is not None:
            c["setup"] = setup_
        cases.append(c)

    f = lambda name: f"$fixture:landxml/v1/{name}"
    taken("Noktaları ve üçgenleriyle bir yüzey", {"path": f("zemin.xml")}, files["zemin.xml"][0],
          note="dosyanın üçgenleri noktaların Delaunay'ı: yeniden kurulan yüzey aynı, fark sıfıra yakın")
    taken("Kırık hat, dış sınır ve boşluk; kendi adıyla", {"path": f("kirikli.xml"), "name": "Arazi"},
          files["kirikli.xml"][0], kentos_name="Arazi",
          note="dosyanın üçgenleri kırık hatsız: yeniden kurulan yüzey kırık hatta ondan ayrılır")
    taken("Ayak birimli dosya metreye çevrilir", {"path": f("fit.xml")},
          {"name": "Zemin", "points": base, "faces": []}, unit="foot", metres=0.3048)
    taken("İki yüzeyden adı verilen", {"path": f("iki-yuzey.xml"), "surface": "FG"}, files["iki-yuzey.xml"][1])
    taken("İki yüzeyden ilki", {"path": f("iki-yuzey.xml")}, files["iki-yuzey.xml"][0])
    taken("Yok sayılan üçgenler karşılaştırılmaz", {"path": f("gizli-ucgen.xml")}, files["gizli-ucgen.xml"][0])
    eksik = files["eksik.xml"][0]
    taken("Eksik nokta, iki kez yazılmış kimlik, ikinci dış sınır: uyarıyla", {"path": f("eksik.xml")}, eksik,
          warns=[{"code": "landxml_left", "message": "1 üçgen dosyada olmayan bir noktayı anıyor; alınmadı.", "path": "path"},
                 {"code": "landxml_left", "message": "1 nokta kimliği iki kez yazılmış; ikincisi alınmadı.", "path": "path"},
                 {"code": "landxml_left", "message": "Dosyada birden çok dış sınır var; yalnız ilki alındı.", "path": "path"}])
    taken("Gizli katmana uyarıyla", {"path": f("zemin.xml")}, files["zemin.xml"][0], layer="gizli",
          warns=[{"code": "layer_hidden", "message": "“Gizli” katmanı gizli; çizilen nesne görünmeyecek.", "path": "layerId"}])
    taken("Plan yazmaz", {"path": f("zemin.xml")}, files["zemin.xml"][0], op="plan")
    taken("Doğrulama yazmaz", {"path": f("kirikli.xml")}, files["kirikli.xml"][0], op="validate")
    refused("Yol projesi değil", {"path": f("zemin.xml")}, NOT_ROAD, setup(work="architecture"), None)
    refused("Dosya yok", {"path": f("yok.xml")},
            failed("file_not_found", f("yok.xml") + " yok; dosyanın yolunu denetleyin.", "path"))
    for name, words in [("bozuk.xml", "XML olarak okunamadı"), ("kok.xml", "kökü LandXML değil"),
                        ("bozuk-sayi.xml", "bir koordinat sayı olarak okunamadı")]:
        # A root other than LandXML is another format's file (plan/bakim.md BK-54); unreadable XML and numbers broken.
        code = "import_wrong_format" if name == "kok.xml" else "import_unreadable"
        refused(f"Okunamayan dosya: {words}", {"path": f(name)},
                failed(code, f"{f(name)} LandXML olarak okunamadı: {words}.", "path"))
    refused("Yüzeysiz dosya", {"path": f("bos.xml")}, failed("landxml_no_surface", "Dosyada yüzey yok.", "path"))
    refused("Dosyada olmayan yüzey adı", {"path": f("iki-yuzey.xml"), "surface": "XG"},
            failed("landxml_no_surface", "“XG” adlı yüzey dosyada yok; dosyanın yüzeyleri: “EG”, “FG”.", "surface"))
    refused("Noktasız yüzey", {"path": f("noktasiz.xml")},
            failed("landxml_no_surface", "“Zemin” yüzeyinin noktası yok.", "surface"))
    refused("Olmayan katman", {"path": f("zemin.xml"), "layerId": "yok"},
            failed("layer_not_found", "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"))
    refused("Grup katman değil", {"path": f("zemin.xml"), "layerId": "arazi"},
            failed("not_a_layer", "“Arazi” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"))
    refused("Geçersiz beklenen sürüm", {"path": f("zemin.xml"), "expectedRevision": "?"},
            failed("invalid_revision", "Beklenen sürüm “?” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision"))
    refused("Kilitli katman", {"path": f("zemin.xml"), "layerId": "kilitli"},
            failed("layer_locked", "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId"))
    refused("Aynı adlı yüzey var", {"path": f("zemin.xml"), "name": "eski zemin"},
            failed("invalid_terrain", "Yüzey kurallarına uymuyor: bu adda başka bir yüzey var.", "name"))
    refused("Eski sürüme göre hazırlanmış", {"path": f("zemin.xml"), "expectedRevision": "41"}, CONFLICT)
    for name, d in [("Bir yerde iki kot", "cift-kot.xml"), ("İki nokta yüzey olmaz", "az.xml")]:
        sf = files[d][0]
        g = {"points": [(x, y, z, None) for _, x, y, z in sf["points"]], "breaklines": [], "boundary": None,
             "voids": [], "tolerance": None, "maxEdge": None}
        try:
            build(g)
            raise AssertionError(d)
        except Unbuildable as e:
            place = f" (yer: {rust_float(e.at[0])}, {rust_float(e.at[1])})" if e.at else ""
            refused(f"Kurulamıyor: {name.lower()}", {"path": f(d)},
                    failed("terrain_unbuildable", f"Kaynaklardan yüzey kurulamıyor: {PROBLEM[e.code]}{place}."))
    return file("file.import.landxml", "LandXML al (plan/road.md Y2.5, ADR 0900 §14)",
                "scripts/fixtures/road_terrain_command_cases.py yazar; LandXML dosyalarını (fixtures/landxml/v1) "
                "ElementTree ile yazar, yüzeyi Triangle ile yeniden kurar, üçgenlerin ağırlık merkezlerindeki farkı "
                "kesirlerle hesaplar; KentOS kodu yok. Nesneler tek geri alma adımı, yüzey tanımı proje ayarıdır.",
                setup(start), cases)


def main():
    if lx_write("--check" in sys.argv[1:]):
        sys.exit(1)
    files = {"road.terrains.create.json": create_cases(), "road.terrains.edit.json": edit_cases(),
             "road.terrains.query.json": query_cases(), "road.terrains.contours.json": contour_cases(),
             "file.import.landxml.json": landxml_cases()}
    check = "--check" in sys.argv[1:]
    bad = False
    for name, data in files.items():
        text = json.dumps(xyz_wire.wire(data), ensure_ascii=False, indent=2) + "\n"
        path = OUT / name
        if check:
            if not path.exists() or path.read_text("utf-8") != text:
                print(f"güncel değil: {path.relative_to(ROOT)}")
                bad = True
        else:
            path.write_text(text, "utf-8")
            print(f"yazıldı: {path.relative_to(ROOT)} ({len(data['cases'])} durum)")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
