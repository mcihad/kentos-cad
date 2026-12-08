"""Zs by place (docs/adr/9407 decision 51): the independent reference of the core's `ops::z_places` for the processing
tools' generators (generate_cases.py, convert_cases.py, generalize_cases.py).

A result's vertex takes the Z of an input vertex at its place (the first input's to give one), else of an input's
straight edge it lies on (within a micrometre, linearly by its foot's fraction along the edge), else the inputs' level
when every vertex of theirs has the same Z. A result takes Zs only when every vertex finds one; otherwise it stays XY and
the tool counts it. Objects are the fixtures' dicts: a point's `p`/`z`/`parts`, a line's `a`/`b`/`za`/`zb`, a path's or
an area's `pts`/`zs`/`bulges`/`holes`/`parts`.
"""

import math

TOUCH = 1e-6


def _xy(p):
    """A place as two floats, from the fixtures' `{"x", "y"}` or a pair."""
    if isinstance(p, dict):
        return (float(p["x"]), float(p["y"]))
    return (float(p[0]), float(p[1]))


def _key(p):
    x, y = _xy(p)
    return (x + 0.0, y + 0.0)


def _paths(e):
    """An object's paths with their Zs: (points, zs, bulges, closed)."""
    k = e["kind"]
    if k == "line":
        return [([e["a"], e["b"]], [e.get("za"), e.get("zb")], None, False)]
    if k not in ("polyline", "polygon"):
        return []
    closed = k == "polygon" or e.get("closed", False)

    def path(r, closed_):
        zs = r.get("zs") or [None] * len(r["pts"])
        return (r["pts"], zs, r.get("bulges"), closed_)

    out = [path(e, closed)]
    for h in e.get("holes", []) or []:
        out.append(path(h, True))
    for q in e.get("parts", []) or []:
        out.append(path(q, k == "polygon"))
        for h in q.get("holes", []) or []:
            out.append(path(h, True))
    return out


def _dist_to_segment(p, a, b):
    p, a, b = _xy(p), _xy(a), _xy(b)
    dx, dy = b[0] - a[0], b[1] - a[1]
    dd = dx * dx + dy * dy
    t = 0.0 if dd == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / dd))
    return math.hypot(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dy))


def _z_on_segment(a, b, za, zb, p):
    p, a, b = _xy(p), _xy(a), _xy(b)
    dx, dy = b[0] - a[0], b[1] - a[1]
    dd = dx * dx + dy * dy
    if dd == 0:
        return za
    t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / dd
    if t == 0:
        return za
    if t == 1:
        return zb
    return za + (zb - za) * t


class ZPlaces:
    def __init__(self, objects):
        self.vertices = {}
        self.edges = []
        self.any = False
        seen = []

        def vertex(p, z):
            seen.append(z)
            if z is not None:
                self.any = True
                self.vertices.setdefault(_key(p), float(z))

        for e in objects:
            k = e["kind"]
            if k == "point":
                vertex(e["p"], e.get("z"))
                for q in e.get("parts", []) or []:
                    vertex(q["p"], q.get("z"))
            elif k in ("line", "polyline", "polygon"):
                for pts, zs, bulges, closed in _paths(e):
                    for p, z in zip(pts, zs):
                        vertex(p, z)
                    n = len(pts)
                    count = n if closed and n > 2 else max(n - 1, 0)
                    for i in range(count):
                        j = (i + 1) % n
                        straight = not bulges or i >= len(bulges) or bulges[i] == 0
                        if straight and zs[i] is not None and zs[j] is not None:
                            self.edges.append((pts[i], pts[j], float(zs[i]), float(zs[j])))
            elif k in ("circle", "arc", "ellipse"):
                seen.append(e.get("z"))
                self.any |= e.get("z") is not None
            else:
                seen.append(None)
        self.level = seen[0] if seen and seen[0] is not None and all(z == seen[0] for z in seen) else None

    def z_at(self, p):
        z = self.vertices.get(_key(p))
        if z is not None:
            return z
        for a, b, za, zb in self.edges:
            if _dist_to_segment(p, a, b) <= TOUCH:
                return _z_on_segment(a, b, za, zb, p)
        return self.level

    def lift(self, o):
        """The result `o` (a fixture dict) with its vertices' Zs when every one finds one: (o, 'plane' | 'carried' |
        'missing')."""
        if not self.any:
            return o, "plane"
        k = o["kind"]
        if k == "point":
            z = self.z_at(o["p"])
            return ({**o, "z": z}, "carried") if z is not None else (o, "missing")
        if k in ("circle", "arc", "ellipse"):
            return ({**o, "z": self.level}, "carried") if self.level is not None else (o, "missing")
        if k in ("polyline", "polygon"):
            found = [True]

            def ring(r):
                zs = [self.z_at(p) for p in r["pts"]]
                found[0] &= all(z is not None for z in zs)
                new = {**r, "zs": zs}
                if r.get("holes"):
                    new["holes"] = [ring(h) for h in r["holes"]]
                return new

            new = ring(o)
            if o.get("parts"):
                new["parts"] = [ring(q) for q in o["parts"]]
            return (new, "carried") if found[0] else (o, "missing")
        return o, "plane"


def missing_note(n):
    """The note about results written XY although their inputs have Zs."""
    return (
        f"{n} sonucun bir köşesi girdinin bir köşesinde ya da düz kenarında değil ve girdi tek kotta değil; "
        "kot uydurulmadığından Z'siz yazıldı."
    )
