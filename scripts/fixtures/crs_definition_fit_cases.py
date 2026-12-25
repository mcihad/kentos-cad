#!/usr/bin/env python3
"""A local coordinate system's plane from points known in both systems (docs/adr/0168 §1, §6), from the rules alone.

No KentOS code: by least squares, exact fractions of the float64 inputs in the pairs' centred frames
(scripts/fixtures/fit_cases.py), then written as the definition's plane: a similarity's shift east and north, turn
(degrees, counter-clockwise) and scale, or an affine's six coefficients (base east = a·east + b·north + c, base north =
d·east + e·north + f). A row is this system's east and north and the base's, as typed, and Kullan ("0" leaves it out).
Every pair's residual and m0 = √([vv] / (2n − u)), u 4 or 6. location_cases.py places its building with it.
"""

import math
import re
import sys
from fractions import Fraction as F
from pathlib import Path

import mpmath

sys.path.insert(0, str(Path(__file__).resolve().parent))
from fit_cases import fit  # noqa: E402  (the independent least-squares reference)

mpmath.mp.dps = 50

NUMBER = re.compile(r"^[-+]?(\d+(\.\d*)?|\.\d+)(e[-+]?\d+)?$", re.IGNORECASE)
KINDS = {"similarity": ("helmert", "Benzerlik"), "affine": ("affine", "Afin")}

TEXTS = {
    "skipped": "Satır {rows} hesaba katılmadı: dört değer de sayı olmalı (bu sistemde ve tabanda sağa ve yukarı).",
    "tooFew": "{kind} için en az {need} kullanılan ortak nokta gerekir; şimdi {n}.",
    "coincident": "Bu sistemdeki noktaların hepsi aynı yerde; düzlem bulunamaz.",
    "collinear": "Bu sistemdeki noktalar bir doğru üstünde; afin bulunamaz. Doğrunun dışında bir nokta ekleyin.",
}


def number(text):
    t = text.strip().replace(",", ".", 1)
    return float(t) if t and NUMBER.match(t) else None


def mp(x):
    return mpmath.mpf(x.numerator) / mpmath.mpf(x.denominator)


def solve(rows, plane):
    pairs, at, skipped = [], [], []
    for i, r in enumerate(rows):
        values = r[:4]
        if all(not v.strip() for v in values):
            continue
        read = [number(v) for v in values]
        if any(v is None for v in read):
            skipped.append(i)
            continue
        pairs.append({"source": {"x": read[0], "y": read[1]}, "target": {"x": read[2], "y": read[3]}, "used": r[4] != "0"})
        at.append(i)
    kind, word = KINDS[plane]
    got = fit(pairs, kind)
    if "error" in got:
        if got["error"] == "too_few":
            n = sum(1 for p in pairs if p["used"])
            return {"problem": TEXTS["tooFew"].format(kind=word, need=got["need"], n=n)}
        return {"problem": TEXTS[got["error"]]}
    # The centred solution again, exactly, for the plane's numbers.
    used = [p for p in pairs if p["used"]]
    n = len(used)
    x0 = sum(F(p["source"]["x"]) for p in used) / n
    y0 = sum(F(p["source"]["y"]) for p in used) / n
    X0 = sum(F(p["target"]["x"]) for p in used) / n
    Y0 = sum(F(p["target"]["y"]) for p in used) / n
    src = [(F(p["source"]["x"]) - x0, F(p["source"]["y"]) - y0) for p in used]
    dst = [(F(p["target"]["x"]) - X0, F(p["target"]["y"]) - Y0) for p in used]
    if plane == "similarity":
        s = sum(x * x + y * y for x, y in src)
        a = sum(x * X + y * Y for (x, y), (X, Y) in zip(src, dst)) / s
        b = sum(x * Y - y * X for (x, y), (X, Y) in zip(src, dst)) / s
        out_plane = {
            "kind": "similarity",
            "east": float(X0 - (a * x0 - b * y0)),
            "north": float(Y0 - (b * x0 + a * y0)),
            "rotation": float(mpmath.degrees(mpmath.atan2(mp(b), mp(a)))),
            "scale": float(mpmath.sqrt(mp(a * a + b * b))),
        }
    else:
        sxx = sum(x * x for x, _ in src)
        syy = sum(y * y for _, y in src)
        sxy = sum(x * y for x, y in src)
        det = sxx * syy - sxy * sxy
        sxX = sum(x * X for (x, _), (X, _) in zip(src, dst))
        syX = sum(y * X for (_, y), (X, _) in zip(src, dst))
        sxY = sum(x * Y for (x, _), (_, Y) in zip(src, dst))
        syY = sum(y * Y for (_, y), (_, Y) in zip(src, dst))
        a = (sxX * syy - syX * sxy) / det
        c = (syX * sxx - sxX * sxy) / det
        b = (sxY * syy - syY * sxy) / det
        d = (syY * sxx - sxY * sxy) / det
        out_plane = {
            "kind": "affine",
            "a": float(a),
            "b": float(c),
            "c": float(X0 - a * x0 - c * y0),
            "d": float(b),
            "e": float(d),
            "f": float(Y0 - b * x0 - d * y0),
        }
    return {"plane": out_plane, "rows": at, "skipped": skipped, "residuals": got["residuals"], "m0": got["m0"]}


def true_similarity(east, north, deg, scale):
    th = math.radians(deg)
    c, s = math.cos(th), math.sin(th)

    def apply(x, y):
        return (scale * (c * x - s * y) + east, scale * (s * x + c * y) + north)

    return apply


def rows_of(points, transform, noise=(), used=()):
    """Rows of site points carried by `transform`, the base written to the millimetre, with noise (m) added."""
    out = []
    for i, (x, y) in enumerate(points):
        X, Y = transform(x, y)
        dx, dy = noise[i] if i < len(noise) else (0.0, 0.0)
        out.append([f"{x:.3f}", f"{y:.3f}", f"{X + dx:.3f}", f"{Y + dy:.3f}", "0" if i in used else "1"])
    return out
