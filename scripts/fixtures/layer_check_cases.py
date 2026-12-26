#!/usr/bin/env python3
"""The layer check's shared cases (geometry-core's `ops::layer_check`), written without KentOS code.

fixtures/layer-check/v1/cases.json: small layers, the rules over them and what each rule finds (the problem, the objects,
the place, the area).

How the reference works things out, independently of the core's overlay:

- Areas of straight edges along the axes are cut into the cells of their coordinates (every x and every y a corner has
  makes the grid; a cell is inside an area when its middle is, crossing number over the area's rings). Overlaps, gaps
  and unions are sets of cells; a piece is a group of cells joined by their sides (two groups meeting only at a corner
  are refused as a case); its area, perimeter (the sides it does not share), centroid and holes are exact fractions.
  Two circles' overlap is the lens in closed form.
- Ends and edges: fractions where they are exact, mpmath at 50 digits where a root comes in.

    python3 scripts/fixtures/layer_check_cases.py          # write
    python3 scripts/fixtures/layer_check_cases.py --check  # compare
"""

import json
import sys
from fractions import Fraction as F
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "layer-check" / "v1" / "cases.json"
SOURCE = "scripts/fixtures/layer_check_cases.py"

E, N = 487000, 4420000
T = F(1, 1000)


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


def mpf(v):
    return mp.mpf(v.numerator) / v.denominator if isinstance(v, F) else mp.mpf(v)


def check(cond, what):
    if not cond:
        raise SystemExit(f"başvuru tutarsız: {what}")


# ── Objects ────────────────────────────────────────────────────────────


class Obj:
    """An object of a case: its layer, its uid, the shape as the contract writes it and its geometry here:
    `areas` [(outer, [holes])], `paths` [[vertices]] (straight), `points`; `kind` the shape's kind."""

    def __init__(self, layer, shape, kind, areas=(), paths=(), points=()):
        self.layer = layer
        self.shape = shape
        self.kind = kind
        self.areas = list(areas)
        self.paths = [list(p) for p in paths]
        self.points = list(points)
        self.uid = None
        self.special = None


def area_obj(layer, pts, holes=(), parts=()):
    shape = {"kind": "polygon", "pts": [jp(p) for p in pts]}
    if holes:
        shape["holes"] = [{"pts": [jp(p) for p in h]} for h in holes]
    if parts:
        shape["parts"] = []
        for q in parts:
            part = {"pts": [jp(p) for p in q[0]]}
            if q[1]:
                part["holes"] = [{"pts": [jp(p) for p in h]} for h in q[1]]
            shape["parts"].append(part)
    areas = [(list(pts), [list(h) for h in holes])] + [(list(q[0]), [list(h) for h in q[1]]) for q in parts]
    return Obj(layer, shape, "polygon", areas=areas)


def rect(x0, y0, x1, y1):
    return [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]


def polyline_obj(layer, pts, parts=()):
    shape = {"kind": "polyline", "pts": [jp(p) for p in pts]}
    if parts:
        shape["parts"] = [{"pts": [jp(p) for p in q]} for q in parts]
    return Obj(layer, shape, "polyline", paths=[pts] + list(parts))


def circle_obj(layer, c, r):
    o = Obj(layer, {"kind": "circle", "c": jp(c), "r": num(F(r))}, "circle")
    o.special = ("circle", c, F(r))
    return o


def ring_edges(ring):
    return [(ring[i], ring[(i + 1) % len(ring)]) for i in range(len(ring))]


def path_edges(path):
    return [(path[i], path[i + 1]) for i in range(len(path) - 1)]


# ── The cells of axis-parallel areas ───────────────────────────────────

def axis_parallel(ring):
    return all(a[0] == b[0] or a[1] == b[1] for a, b in ring_edges(ring))


def inside_rings(rings, p):
    """Crossing number over all the rings (a cell's middle is never on an edge)."""
    inside = False
    for ring in rings:
        for a, b in ring_edges(ring):
            if (a[1] > p[1]) != (b[1] > p[1]):
                x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
                if x > p[0]:
                    inside = not inside
    return inside


class Grid:
    """The cells of every corner's x and y, with a margin of 2 m all round."""

    def __init__(self, objs):
        xs, ys = set(), set()
        for o in objs:
            for outer, holes in o.areas:
                for r in [outer] + holes:
                    check(axis_parallel(r), "hücreler yalnız eksenlere paralel kenarlarla")
                    for p in r:
                        xs.add(p[0])
                        ys.add(p[1])
        xs, ys = sorted(xs), sorted(ys)
        self.xs = [xs[0] - 2] + xs + [xs[-1] + 2]
        self.ys = [ys[0] - 2] + ys + [ys[-1] + 2]
        self.nx, self.ny = len(self.xs) - 1, len(self.ys) - 1

    def centre(self, c):
        i, j = c
        return ((self.xs[i] + self.xs[i + 1]) / 2, (self.ys[j] + self.ys[j + 1]) / 2)

    def cells(self, areas):
        out = set()
        for i in range(self.nx):
            for j in range(self.ny):
                m = self.centre((i, j))
                if any(inside_rings([outer] + holes, m) for outer, holes in areas):
                    out.add((i, j))
        return out

    def size(self, c):
        i, j = c
        return (self.xs[i + 1] - self.xs[i], self.ys[j + 1] - self.ys[j])

    def side(self, c, n):
        """The length of the side two neighbouring cells share."""
        w, h = self.size(c)
        return h if n[1] == c[1] else w

    def neighbours(self, c):
        i, j = c
        for n in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)):
            if 0 <= n[0] < self.nx and 0 <= n[1] < self.ny:
                yield n

    def all(self):
        return {(i, j) for i in range(self.nx) for j in range(self.ny)}

    def pieces(self, cells):
        """Groups of cells joined by their sides, in the order of their least cell."""
        left = set(cells)
        out = []
        for start in sorted(cells):
            if start not in left:
                continue
            group, stack = set(), [start]
            left.discard(start)
            while stack:
                c = stack.pop()
                group.add(c)
                for n in self.neighbours(c):
                    if n in left:
                        left.discard(n)
                        stack.append(n)
            out.append(group)
        # Two groups meeting only at a corner would be one ring touching itself: not a case.
        for g in out:
            for (i, j) in g:
                for di, dj in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
                    d = (i + di, j + dj)
                    if d in cells and d not in g and (i + di, j) not in cells and (i, j + dj) not in cells:
                        raise SystemExit("başvuru: iki parça yalnız köşede buluşuyor")
        return out

    def area(self, cells):
        return sum((w * h for w, h in map(self.size, cells)), F(0))

    def perimeter(self, cells):
        total = F(0)
        for c in cells:
            i, j = c
            for n in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)):
                if n not in cells:
                    total += self.side(c, n)
        return total

    def centroid(self, cells):
        a = self.area(cells)
        sx = sy = F(0)
        for c in cells:
            w, h = self.size(c)
            m = self.centre(c)
            sx += w * h * m[0]
            sy += w * h * m[1]
        return (sx / a, sy / a)

    def holes(self, cells):
        """Groups of cells outside the set that do not reach the grid's edge."""
        rest = self.all() - set(cells)
        n = 0
        for g in self.pieces(rest):
            if not any(i in (0, self.nx - 1) or j in (0, self.ny - 1) for i, j in g):
                n += 1
        return n

    def measure(self, cells):
        return {"parts": len(self.pieces(cells)), "holes": self.holes(cells), "area": self.area(cells)}


def width(grid, cells):
    return 2 * grid.area(cells) / grid.perimeter(cells)


def counted(grid, cells, t):
    """The pieces wider (2A/P) than the tolerance, in the order of their least cell."""
    return [g for g in grid.pieces(cells) if width(grid, g) > t]


def largest(grid, pieces):
    best = max(grid.area(g) for g in pieces)
    big = [g for g in pieces if grid.area(g) == best]
    check(len(big) == 1, "en büyük parça tek olmalı")
    return big[0]


# ── Findings ───────────────────────────────────────────────────────────

def finding(rule, problem, objects, at, measure, kind):
    return {
        "rule": rule,
        "problem": problem,
        "objects": objects,
        "at": {"x": float(mpf(at[0])), "y": float(mpf(at[1]))},
        "measure": None if measure is None else float(mpf(measure)),
        "measureKind": kind,
    }


def of_layer(objs, layer, kinds):
    return [i for i, o in enumerate(objs) if o.layer == layer and o.kind in kinds]


AREA = {"polygon", "circle"}
PATH = {"line", "polyline", "arc"}


def overlaps(objs, rule, pairs, t):
    grid = Grid([objs[k] for p in pairs for k in p])
    out = []
    for i, j in pairs:
        ci, cj = grid.cells(objs[i].areas), grid.cells(objs[j].areas)
        both = ci & cj
        pieces = counted(grid, both, t)
        if not pieces:
            continue
        big = largest(grid, pieces)
        out.append(finding(rule, "overlap", [i, j], grid.centroid(big), sum(grid.area(g) for g in pieces), "area"))
    return out


def intra_pairs(objs, idx):
    return [(a, b) for n, a in enumerate(idx) for b in idx[n + 1:]]


def must_not_overlap(objs, rule, t):
    return overlaps(objs, rule["id"], intra_pairs(objs, of_layer(objs, rule["layer"], AREA)), t)


def gaps(objs, rule, t):
    idx = of_layer(objs, rule["layer"], AREA)
    grid = Grid([objs[i] for i in idx])
    cells = {i: grid.cells(objs[i].areas) for i in idx}
    union = set().union(*cells.values())
    out = []
    found = []
    for g in grid.pieces(grid.all() - union):
        if any(i in (0, grid.nx - 1) or j in (0, grid.ny - 1) for i, j in g):
            continue
        if width(grid, g) <= t:
            continue
        shared = {}
        for c in g:
            for n in grid.neighbours(c):
                if n in g:
                    continue
                for k in idx:
                    if n in cells[k]:
                        shared[k] = shared.get(k, F(0)) + grid.side(c, n)
        order = sorted(shared, key=lambda k: (-shared[k], idx.index(k)))
        c = grid.centroid(g)
        found.append((c, g, order))
    found.sort(key=lambda f: (-f[0][1], f[0][0]))
    for c, g, order in found:
        out.append(finding(rule["id"], "gap", order, c, grid.area(g), "area"))
    return out


def seg_cross(a, b, c, d):
    """Where segments ab and cd cross at one place inside both (fractions), else None."""
    r = (b[0] - a[0], b[1] - a[1])
    s = (d[0] - c[0], d[1] - c[1])
    den = r[0] * s[1] - r[1] * s[0]
    if den == 0:
        return None
    u = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / den
    v = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den
    if 0 < u < 1 and 0 < v < 1:
        return (a[0] + u * r[0], a[1] + u * r[1]), u
    return None


def validity(objs, rule, t):
    """The cases' problems: a ring or a path crossing itself (the first pair's first crossing), a repeated vertex."""
    out = []
    for i, o in enumerate(objs):
        if o.layer != rule["layer"] or o.kind not in AREA | PATH:
            continue
        rings = [(r, True) for outer, holes in o.areas for r in [outer] + holes] + [(p, False) for p in o.paths]
        for ring, closed in rings:
            n = len(ring)
            reps = [k for k in range(n if closed else n - 1) if ring[k] == ring[(k + 1) % n]]
            if reps:
                out.append(finding(rule["id"], "repeated", [i], ring[reps[0]], None, None))
                continue
            edges = ring_edges(ring) if closed else path_edges(ring)
            hit = None
            for x in range(len(edges)):
                for y in range(x + 2, len(edges)):
                    if closed and x == 0 and y == len(edges) - 1:
                        continue
                    c = seg_cross(*edges[x], *edges[y])
                    if c and (hit is None):
                        hit = c[0]
                if hit:
                    break
            if hit:
                kind = "ringCrossing" if closed else "pathCrossing"
                out.append(finding(rule["id"], kind, [i], hit, None, None))
    return out


RULES = {
    "mustNotOverlap": must_not_overlap,
    "mustNotHaveGaps": gaps,
    "mustBeValid": validity,
}


def run(objs, rules, t):
    return [f for rule in rules for f in RULES[rule["kind"]](objs, rule, t)]


# ── The cases ──────────────────────────────────────────────────────────

def uid_of(case, n):
    return f"0190{case:04x}-0000-7000-8000-{n:012x}"


def case(n, cid, title, objs, rules, t=T):
    for k, o in enumerate(objs):
        o.uid = uid_of(n, k + 1)
    return {
        "id": cid,
        "title": title,
        "tolerance": num(t),
        "objects": [{"layer": o.layer, "uid": o.uid, "shape": o.shape} for o in objs],
        "rules": rules,
        "findings": run(objs, rules, t),
    }


def rule(rid, kind, layer):
    return {"id": rid, "kind": kind, "layer": layer}


def build():
    cases = []

    # 1. Two parcels overlap in a 2 × 6 m strip; a third touches nothing.
    objs = [area_obj("parsel", rect(0, 0, 10, 10)), area_obj("parsel", rect(8, 2, 18, 8)), area_obj("parsel", rect(20, 0, 30, 10))]
    rules = [rule("r1", "mustNotOverlap", "parsel")]
    cases.append(case(1, "overlap", "Çakışmamalı: iki parselin 2 × 6 m'lik ortak parçası", objs, rules))

    # 2. A 0.4 mm overlap is noise at a 1 mm tolerance; a 2 mm one is not.
    objs = [area_obj("parsel", rect(0, 0, 10, 10)), area_obj("parsel", rect(F("9.9996"), 0, 20, 10)), area_obj("parsel", rect(F("19.998"), 0, 30, 10))]
    cases.append(case(2, "overlap-noise", "Çakışmamalı: toleranstan dar (0,4 mm) parça sayılmaz, 2 mm'lik sayılır", objs, [rule("r1", "mustNotOverlap", "parsel")]))

    # 3. A U-shaped parcel overlaps a strip in two pieces; the larger one gives the place.
    u = [P(0, 0), P(30, 0), P(30, 10), P(20, 10), P(20, 4), P(10, 4), P(10, 10), P(0, 10)]
    objs = [area_obj("parsel", u), area_obj("parsel", rect(5, 6, 26, 12))]
    cases.append(case(3, "overlap-pieces", "Çakışmamalı: iki ayrı parça; ölçü ikisinin toplamı, yer büyüğünün ağırlık merkezi", objs, [rule("r1", "mustNotOverlap", "parsel")]))

    # 4. Gaps: a block with its middle missing (one neighbour 2 m nearer), a pinwheel's 0.5 mm hole (noise), a parcel's hole with an island.
    s = F(5, 10000)
    objs = [
        area_obj("parsel", rect(0, 0, 10, 10)),
        area_obj("parsel", rect(10, 0, 20, 10)),
        area_obj("parsel", rect(20, 0, 30, 10)),
        area_obj("parsel", rect(0, 10, 10, 20)),
        area_obj("parsel", rect(18, 10, 30, 20)),
        area_obj("parsel", rect(0, 20, 10, 30)),
        area_obj("parsel", rect(10, 20, 20, 30)),
        area_obj("parsel", rect(20, 20, 30, 30)),
        area_obj("parsel", rect(40, 0, 50 + s, 10)),
        area_obj("parsel", rect(50 + s, 0, 60, 10 + s)),
        area_obj("parsel", rect(50, 10 + s, 60, 20)),
        area_obj("parsel", rect(40, 10, 50, 20)),
        area_obj("parsel", rect(70, 0, 90, 20), holes=[rect(75, 5, 85, 15)]),
        area_obj("parsel", rect(78, 8, 82, 12)),
    ]
    cases.append(case(4, "gaps", "Boşluk olmamalı: ortası eksik ada (komşular ortak sınırlarıyla), 0,5 mm'lik gürültü, delikteki ada; kuzeyden güneye", objs,
                      [rule("r1", "mustNotHaveGaps", "parsel")]))

    # 5. Validity: a bow tie, a repeated vertex, a path crossing itself.
    objs = [
        area_obj("parsel", [P(0, 0), P(10, 10), P(10, 0), P(0, 10)]),
        area_obj("parsel", [P(20, 0), P(30, 0), P(30, 0), P(30, 10), P(20, 10)]),
        polyline_obj("parsel", [P(40, 0), P(50, 10), P(50, 0), P(40, 10)]),
    ]
    rules = [rule("r1", "mustBeValid", "parsel")]
    cases.append(case(5, "validity", "Geçerli olmalı: papyon, yinelenen köşe, kendini kesen yol", objs, rules))

    # 6. Two circles overlap: the lens in closed form.
    r, d = mp.mpf(5), mp.mpf(6)
    lens = 2 * r * r * mp.acos(d / (2 * r)) - (d / 2) * mp.sqrt(4 * r * r - d * d)
    objs = [circle_obj("parsel", P(0, 0), 5), circle_obj("parsel", P(6, 0), 5)]
    rules = [rule("r1", "mustNotOverlap", "parsel")]
    circles = {
        "id": "circles",
        "title": "Çakışmamalı: iki dairenin merceği (kapalı biçim)",
        "tolerance": num(T),
        "objects": [],
        "rules": rules,
        "findings": [finding("r1", "overlap", [0, 1], P(3, 0), lens, "area")],
    }
    for k, o in enumerate(objs):
        o.uid = uid_of(6, k + 1)
        circles["objects"].append({"layer": o.layer, "uid": o.uid, "shape": o.shape})
    cases.append(circles)

    return cases


def main():
    data = {
        "format": "kentos.layer-check-cases",
        "version": 1,
        "source": SOURCE,
        "note": "Konumlar ve ölçüler 1e-6 göreli payla karşılaştırılır.",
        "cases": build(),
    }
    text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        old = OUT.read_text() if OUT.exists() else ""
        if old != text:
            raise SystemExit(f"{OUT.relative_to(ROOT)} güncel değil; betiği --check'siz çalıştırın")
        print(f"{OUT.relative_to(ROOT)} güncel ({len(data['cases'])} durum)")
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)} yazıldı ({len(data['cases'])} durum)")


if __name__ == "__main__":
    main()
