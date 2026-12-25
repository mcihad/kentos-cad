#!/usr/bin/env python3
"""The chords of arcs, circles and bulged edges (docs/adr/sayisal-geometri.md; geometry-core's `ops::derive`), written
without KentOS code: how many, and how far from the arc.

    uv run --no-project --with mpmath python3 scripts/fixtures/cad_gis_derivation_cases.py           # writes the file
    uv run --no-project --with mpmath python3 scripts/fixtures/cad_gis_derivation_cases.py --check   # compares

An arc of radius r and sweep θ is cut into n chords of one angle, the least n whose sagitta 2·r·sin²(θ/(4n)) is within
the tolerance and whose angle is at most a quarter turn; a chord's sagitta is the farthest it comes from the arc. Here n
is found by a search upward from the quarter-turn count with mpmath at 50 digits (the code solves it in closed form and
steps up), the deviation is the sagitta at 50 digits, rounded once. A bulged edge's radius is L(1 + b²)/(4|b|) and its
sweep 4·atan(|b|).
"""
import json
import math
import sys
from pathlib import Path

from mpmath import atan, ceil, mp, mpf, pi, sin

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / "fixtures/gis-derivation/v1"
CHORDS = DIR / "chords.json"
TOL = 1e-4


# ── The chord rule ──────────────────────────────────────────────────────────

def sagitta(r, step):
    return 2 * r * sin(abs(step) / 4) ** 2


def chord_count(r, theta, tol):
    """The least n with sagitta(r, θ/n) ≤ tol and θ/n ≤ π/2, searched upward from the quarter-turn count."""
    r, theta, tol = mpf(r), abs(mpf(theta)), mpf(tol)
    lo = max(1, int(ceil(theta / (pi / 2))))
    ok = lambda n: sagitta(r, theta / n) <= tol  # noqa: E731
    if ok(lo):
        return lo
    hi = lo * 2
    while not ok(hi):
        hi *= 2
    while hi - lo > 1:  # sagitta falls as n grows
        mid = (lo + hi) // 2
        if ok(mid):
            hi = mid
        else:
            lo = mid
    return hi


CAP = 1 << 16  # ADR 0530 §2: no arc is cut into more chords than this; its deviation then says it is over the tolerance


def arc_row(name, r, theta, tol):
    needed = chord_count(r, theta, tol)
    n = min(needed, CAP)
    return {"name": name, "r": r, "sweep": theta, "tolerance": tol, "chords": n, "capped": needed > CAP,
            "deviation": float(sagitta(mpf(r), mpf(theta) / n))}


def bulge_arc(a, b, bulge):
    chord = mp.sqrt((mpf(b[0]) - a[0]) ** 2 + (mpf(b[1]) - a[1]) ** 2)
    bl = mpf(bulge)
    r = chord * (1 + bl * bl) / (4 * abs(bl))
    k = (1 - bl * bl) / (4 * bl)
    c = ((mpf(a[0]) + b[0]) / 2 - (mpf(b[1]) - a[1]) * k, (mpf(a[1]) + b[1]) / 2 + (mpf(b[0]) - a[0]) * k)
    return r, 4 * atan(bl), c


def bulge_row(name, a, b, bulge, tol):
    r, theta, c = bulge_arc(a, b, bulge)
    n = chord_count(r, abs(theta), tol)
    return {"name": name, "a": list(a), "b": list(b), "bulge": bulge, "tolerance": tol, "chords": n,
            "deviation": float(sagitta(r, abs(theta) / n)), "r": float(r), "center": [float(c[0]), float(c[1])],
            "sweep": float(theta)}


def path_row(name, pts, bulges, closed, tol):
    """A path: the points the chords make (an arc's n - 1 inside points, every vertex), and the farthest deviation."""
    n = len(pts)
    edges = n if closed else n - 1
    count, dev = 0, mpf(0)
    for i in range(edges):
        bl = bulges[i] if bulges and i < len(bulges) else 0
        count += 1
        if abs(bl) > 1e-12:
            r, theta, _ = bulge_arc(pts[i], pts[(i + 1) % n], bl)
            m = chord_count(r, abs(theta), tol)
            count += m - 1
            dev = max(dev, sagitta(r, abs(theta) / m))
    if not closed:
        count += 1
    return {"name": name, "pts": [list(p) for p in pts], "bulges": bulges, "closed": closed, "tolerance": tol,
            "count": count, "deviation": float(dev)}


def chords():
    arcs = []
    for r in (0.01, 0.5, 2.5, 18.75, 60.0, 1000.0):
        for tol in (1e-6, 1e-4, 1e-3, 0.05):
            arcs.append(arc_row(f"daire r={r} tolerans={tol}", r, 2 * math.pi, tol))
    for r, theta in ((60.0, 1.2), (5.0, math.pi), (100.0, 0.001), (3.0, 3 * math.pi / 2)):
        arcs.append(arc_row(f"yay r={r} süpürme={theta}", r, theta, 1e-4))
    arcs.append(arc_row("tolerans yarıçaptan büyük: dörde kesilir", 0.5, 2 * math.pi, 1.0))
    bulges = []
    for bl in (0.5, -0.5, 1.0, 0.3, -0.4, 0.2, 2.0):
        bulges.append(bulge_row(f"kenar kabarık={bl}", (487000.0, 4420000.0), (487030.0, 4420000.0), bl, 1e-4))
    bulges.append(bulge_row("küçük kenar ince tolerans", (0.0, 0.0), (0.4, 0.3), 0.7, 1e-6))
    paths = [
        path_row("düz yol", [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)], None, False, 1e-3),
        path_row("düz halka", [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)], None, True, 1e-3),
        path_row("iki yaylı açık yol", [(0.0, 0.0), (20.0, 0.0), (40.0, 10.0), (60.0, 10.0)], [0.3, 0, -0.4], False, 1e-4),
        path_row("yaylı kapalı halka", [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0)], [0.2, 0, 0], True, 1e-4),
        path_row("kapanış kenarı yaylı", [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], [0, 0, 0, 0.5], True, 1e-4),
    ]
    return {"format": "kentos.gis-derivation-chords", "version": 1,
            "note": "ADR 0530 §2. Zinciri sayısı ve sapma mpmath ile 50 basamakta (scripts/fixtures/cad_gis_derivation_cases.py), "
                    "KentOS kodu olmadan.",
            "arcs": arcs, "bulges": bulges, "paths": paths}


def main():
    text = json.dumps(xyz_wire.wire(chords()), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if not CHORDS.exists() or CHORDS.read_text() != text:
            sys.exit(f"{CHORDS} is not what the script writes; run it without --check and read the difference")
        print(f"{len(chords()['arcs'])} arcs, {len(chords()['bulges'])} bulges, {len(chords()['paths'])} paths ok")
        return
    CHORDS.write_text(text)
    print(f"wrote {CHORDS}")


if __name__ == "__main__":
    main()
