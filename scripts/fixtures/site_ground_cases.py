#!/usr/bin/env python3
"""The site ground's shared cases (docs/adr/8174 §5), from an independent reference in exact fractions; no KentOS code.

    python3 scripts/fixtures/site_ground_cases.py
    ... --check   # fails when fixtures/arch/v1/site-ground.json is not what this writes

- **surfaces:** points with heights; the Delaunay triangles are every triple whose circle holds no other point (the
  points are in general position, so the triangulation is unique; a regular grid's is not, so its case checks the
  heights on its plane and the triangle count only). A place's height is its triangle's plane; a line's section is its
  ends and every place it crosses a triangle's edge.
- **volumes:** two surfaces given as triangles with rational corners and a zone (a convex ring with convex holes): each
  graded triangle clipped by each natural triangle and by the zone (Sutherland-Hodgman), the difference split where it
  changes sign, each part's integral to the fill or the cut, a hole's taken away. The control example: a 10 x 10 m
  square, d = x - 5: 125 m3 cut and 125 m3 fill.
"""

import json
import random
import sys
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "fixtures" / "arch" / "v1" / "site-ground.json"


def area2(a, b, c):
    return (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])


def ccw(t):
    a = area2(t[0], t[1], t[2])
    if a == 0:
        return None
    return t if a > 0 else [t[0], t[2], t[1]]


def z_at(t, p):
    whole = area2(t[0], t[1], t[2])
    wa = area2(p, t[1], t[2]) / whole
    wb = area2(t[0], p, t[2]) / whole
    return wa * t[0][2] + wb * t[1][2] + (1 - wa - wb) * t[2][2]


# --- surfaces ---


def in_circle(a, b, c, d):
    """Positive when d is inside the circle of the counter-clockwise a, b, c."""
    m = [(p[0] - d[0], p[1] - d[1], (p[0] - d[0]) ** 2 + (p[1] - d[1]) ** 2) for p in (a, b, c)]
    return (m[0][0] * (m[1][1] * m[2][2] - m[2][1] * m[1][2]) - m[0][1] * (m[1][0] * m[2][2] - m[2][0] * m[1][2])
            + m[0][2] * (m[1][0] * m[2][1] - m[2][0] * m[1][1]))


def delaunay(mm):
    """The Delaunay triangles of points on the millimetre grid (integers), as index triples."""
    out = []
    for i, j, k in combinations(range(len(mm)), 3):
        turn = area2(mm[i], mm[j], mm[k])
        if turn == 0:
            continue
        t = (i, j, k) if turn > 0 else (i, k, j)
        a, b, c = (mm[v] for v in t)
        if all(v in t or in_circle(a, b, c, mm[v]) < 0 for v in range(len(mm))):
            out.append(t)
    return out


def height(tris, q):
    for t in tris:
        if all(area2(t[k], t[(k + 1) % 3], q) >= 0 for k in range(3)):
            return z_at(t, q)
    return None


def section(tris, p, q):
    """The places of p-q on the surface: (station fraction, height), its ends and its crossings with the edges."""
    d = (q[0] - p[0], q[1] - p[1])
    at = {F(0), F(1)}
    for t in tris:
        for k in range(3):
            a, b = t[k], t[(k + 1) % 3]
            r = (b[0] - a[0], b[1] - a[1])
            den = d[0] * r[1] - d[1] * r[0]
            if den == 0:
                continue
            ap = (a[0] - p[0], a[1] - p[1])
            s, u = (ap[0] * r[1] - ap[1] * r[0]) / den, (ap[0] * d[1] - ap[1] * d[0]) / den
            if 0 <= s <= 1 and 0 <= u <= 1:
                at.add(s)
    return [(s, height(tris, (p[0] + s * d[0], p[1] + s * d[1]))) for s in sorted(at)]


def surface_case(name, points, places, lines):
    """`points` on the millimetre grid as decimal text triples; places and lines as decimal text."""
    exact = [tuple(F(v) for v in p) for p in points]
    mm = [(int(p[0] * 1000), int(p[1] * 1000)) for p in exact]
    tris = [[exact[v] for v in t] for t in delaunay(mm)]
    area = sum(area2(*t) for t in tris) / 2
    num = lambda v: None if v is None else float(v)  # noqa: E731
    sections = []
    for p, q in lines:
        fp, fq = tuple(map(F, p)), tuple(map(F, q))
        length = (float((fq[0] - fp[0]) ** 2 + (fq[1] - fp[1]) ** 2)) ** 0.5
        sections.append({"from": [float(v) for v in fp], "to": [float(v) for v in fq],
                         "places": [[float(s) * length, num(z)] for s, z in section(tris, fp, fq)]})
    return {
        "name": name, "points": [[float(v) for v in p] for p in exact], "triangles": len(tris), "area": float(area),
        "heights": [{"at": [float(F(v)) for v in q], "z": num(height(tris, tuple(map(F, q))))} for q in places],
        "sections": sections,
    }


def ground(x, y):
    """The scattered points' ground, to the millimetre."""
    z = 100 + F(x) / 20 - F(y) / 50 + 3 * ((F(x) - 50) / 50) ** 2
    return f"{float(z):.3f}"


def surfaces():
    rng = random.Random(900)
    at = lambda lo, hi: f"{rng.randint(lo * 1000, hi * 1000) / 1000:.3f}"  # noqa: E731
    out = []
    for name, east, north in (("dağınık noktalar", 0, 0), ("dağınık noktalar, büyük koordinatta", 487000, 4430000)):
        pts = []
        for _ in range(45):
            x, y = at(0, 100), at(0, 100)
            pts.append((str(F(x) + east), str(F(y) + north), ground(x, y)))
        spot = lambda x, y, e=east, n=north: (str(F(x) + e), str(F(y) + n))  # noqa: E731
        places = [spot(at(15, 85), at(15, 85)) for _ in range(10)] + [spot("150", "50"), spot("-3", "-3")]
        lines = [(spot("20", "30"), spot("81.5", "64.25")), (spot("-20", "47.3"), spot("130", "52.1"))]
        out.append(surface_case(name, pts, places, lines))
    grid = [[float(i * 10), float(j * 10), 200 + 5.0 * i - 2.5 * j] for i in range(6) for j in range(6)]
    plane = lambda x, y: 200 + 0.5 * x - 0.25 * y if 0 <= x <= 50 and 0 <= y <= 50 else None  # noqa: E731
    out.append({"name": "düzlemde ızgara", "points": grid, "triangles": 50, "area": 2500.0,
                "heights": [{"at": [x, y], "z": plane(x, y)} for x, y in ((13.0, 27.0), (45.0, 5.0), (50.0, 50.0), (60.0, 10.0))],
                "sections": []})
    base = [[0.0, 0.0, 1.0], [10.0, 0.0, 2.0], [10.0, 10.0, 3.0], [0.0, 10.0, 4.0]]
    out.append({"name": "aynı yer, bir milimetre içinde aynı kot: tek nokta", "points": base + [[10.0, 10.0, 3.0004]],
                "triangles": 2, "area": 100.0, "heights": [{"at": [10.0, 10.0], "z": 3.0}], "sections": []})
    out.append({"name": "aynı yerde iki kot", "points": base + [[10.0, 10.0, 3.5]], "none": True})
    out.append({"name": "az nokta", "points": base[:2], "none": True})
    out.append({"name": "bir doğru üzerinde", "points": [[0.0, 0.0, 1.0], [5.0, 5.0, 1.0], [9.0, 9.0, 2.0]], "none": True})
    return out


# --- volumes ---


def clip(poly, a, b):
    out = []
    for i, p in enumerate(poly):
        q = poly[(i + 1) % len(poly)]
        sp, sq = area2(a, b, p), area2(a, b, q)
        if sp >= 0:
            out.append(p)
        if (sp > 0 > sq) or (sp < 0 < sq):
            t = sp / (sp - sq)
            out.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
    return out


def clip_ring(poly, ring):
    """`poly` inside the convex counter-clockwise `ring`."""
    for k in range(len(ring)):
        poly = clip(poly, ring[k], ring[(k + 1) % len(ring)])
        if len(poly) < 3:
            return []
    return poly


def split(poly, above):
    keep = (lambda d: d >= 0) if above else (lambda d: d <= 0)
    out = []
    for i, (p, dp) in enumerate(poly):
        q, dq = poly[(i + 1) % len(poly)]
        if keep(dp):
            out.append((p, dp))
        if (dp > 0 > dq) or (dp < 0 < dq):
            t = dp / (dp - dq)
            out.append(((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t), F(0)))
    return out


def integral(poly):
    a = v = F(0)
    for i in range(1, len(poly) - 1):
        s = area2(poly[0][0], poly[i][0], poly[i + 1][0]) / 2
        a += s
        v += s * (poly[0][1] + poly[i][1] + poly[i + 1][1]) / 3
    return a, v


def between(graded, natural, outer, holes):
    out = {k: F(0) for k in ("cut", "fill", "covered")}
    exact = lambda s: [t for t in (ccw([tuple(map(F, p)) for p in t]) for t in s) if t]  # noqa: E731
    rings = [(1, [tuple(map(F, p)) for p in outer])] + [(-1, [tuple(map(F, p)) for p in h]) for h in holes]
    natural = exact(natural)
    for d in exact(graded):
        for g in natural:
            piece = clip_ring([(p[0], p[1]) for p in d], g)
            for sign, ring in rings if piece else ():
                part = [(p, z_at(d, p) - z_at(g, p)) for p in clip_ring(piece, ring)]
                out["covered"] += sign * integral(part)[0]
                out["fill"] += sign * integral(split(part, True))[1]
                out["cut"] -= sign * integral(split(part, False))[1]
    return {k: float(v) for k, v in out.items()}


def square(x0, y0, x1, y1, z):
    """A rectangle as two triangles; z(x, y) gives each corner's height."""
    a, b, c, d = (x0, y0), (x1, y0), (x1, y1), (x0, y1)
    p = lambda q: [q[0], q[1], z(q[0], q[1])]  # noqa: E731
    return [[p(a), p(b), p(c)], [p(a), p(c), p(d)]]


def grid(x0, y0, step, n, m, z):
    out = []
    for i in range(n):
        for j in range(m):
            out += square(x0 + i * step, y0 + j * step, x0 + (i + 1) * step, y0 + (j + 1) * step, z)
    return out


def fan(cx, cy, r, cz, rz):
    """A square round a raised centre: four triangles."""
    c = [cx, cy, cz]
    k = [[cx - r, cy - r, rz], [cx + r, cy - r, rz], [cx + r, cy + r, rz], [cx - r, cy + r, rz]]
    return [[c, k[i], k[(i + 1) % 4]] for i in range(4)]


def box(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def volume_cases():
    flat = lambda x, y: 100  # noqa: E731
    wide = box(-50, -50, 50, 50)
    out = [
        ("Kontrol örneği: d = x − 5", square(0, 0, 10, 10, lambda x, y: 100 + x - 5), square(0, 0, 10, 10, flat), wide, []),
        ("Eğik düzlem, köşegende sıfır", square(0, 0, 10, 10, flat), square(0, 0, 10, 10, lambda x, y: 95 + F(x + y, 2)), wide, []),
        ("Yükseltilmiş merkezli zemin", square(0, 0, 10, 10, lambda x, y: 101), fan(5, 5, 5, 103, 100), wide, []),
        ("Zemin yarısını örter", square(0, 0, 10, 10, lambda x, y: 101), square(0, 0, 5, 10, flat), wide, []),
        ("Parselin dışı ve bina oturumu sayılmaz", grid(0, 0, 5, 4, 4, lambda x, y: 100 + F(x - y, 8)),
         grid(0, 0, 4, 5, 5, lambda x, y: 99 + F(x * x, 200)), [(2, 1), (18, 3), (16, 17), (3, 15)], [box(6, 6, 11, 12)]),
        ("Saat yönündeki üçgenler", [[t[0], t[2], t[1]] for t in square(0, 0, 6, 4, lambda x, y: 100 + F(y, 2))],
         [[t[0], t[2], t[1]] for t in square(0, 0, 6, 4, flat)], wide, []),
    ]
    rng = random.Random(7)
    for k in range(3):
        n = 3 + k
        hz = {(i, j): F(rng.randint(-300, 300), 100) for i in range(n + 1) for j in range(n + 1)}

        def g(x, y, hz=hz, n=n):
            return 100 + hz[(round(x / F(9, n)), round(y / F(9, n)))]

        natural = grid(0, 0, F(9, n), n, n, g)
        graded = grid(F(1, 2), F(1, 3), F(8, n + 1), n + 1, n + 1, lambda x, y, k=k: 100 + F(k - 1, 2) + F(x, 9) - F(y, 13))
        out.append((f"Rastgele zemin {k + 1}", graded, natural, [(1, 2), (8, 1), (7, 8), (2, 7)], [[(3, 3), (6, 4), (4, 6)]]))
    return out


def frac(v):
    return [[str(F(x)) for x in p] for p in v]


def make():
    return {
        "surfaces": surfaces(),
        "volumes": [
            {"name": n, "graded": [frac(t) for t in d], "natural": [frac(t) for t in g], "outer": frac(o),
             "holes": [frac(h) for h in hs], **between(d, g, o, hs)}
            for n, d, g, o, hs in volume_cases()
        ],
    }


def main():
    text = json.dumps(make(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT} is not what {Path(__file__).name} writes")
        print("site ground cases are current")
        return
    OUT.write_text(text, encoding="utf-8")
    print(f"written {OUT}")


if __name__ == "__main__":
    main()
