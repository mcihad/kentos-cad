#!/usr/bin/env python3
"""The transverse Mercator cases of the geometry core's projection (docs/adr/0165 §3) and of a site's place (0721 §3).

`fixtures/geodesy/v1/tm-forward.json` holds points (latitude, longitude) and
where PROJ puts them on the grids of the registry's transverse Mercator
systems: TUREF's TM3 zones (GRS80, k = 1), ED50's (International 1924) and
the UTM zones (k = 0.9996). PROJ's `tmerc` (Poder and Engsager's Krüger
series) is the independent reference: no KentOS code. The Rust core
(crates/shared/geometry-core/tests/all/geodesy.rs) reads the same file and
agrees with it to a micrometre.

`fixtures/geodesy/v1/tm-place.json` holds points of a drawing on projected systems — the registry's, one whose origin is
not on the equator, a local plane laid on a grid by a similarity or an affine transform — with PROJ's latitude and
longitude there and true north: PROJ's meridian convergence (`get_factors`), turned into the local plane by its matrix.

    python3 scripts/fixtures/tm_cases.py           # writes the files
    python3 scripts/fixtures/tm_cases.py --check   # compares them with PROJ
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

from pyproj import Proj

ROOT = Path(__file__).resolve().parents[2]
FILE = ROOT / "fixtures" / "geodesy" / "v1" / "tm-forward.json"
PLACE = ROOT / "fixtures" / "geodesy" / "v1" / "tm-place.json"

ELLIPSOIDS = {"GRS80": (6378137.0, 298.257222101), "intl": (6378388.0, 297.0), "WGS84": (6378137.0, 298.257223563)}

# (name, central meridian, scale factor, false easting, ellipsoid)
GRIDS = [
    ("TUREF / TM27", 27, 1.0, 500000.0, "GRS80"),
    ("TUREF / TM30", 30, 1.0, 500000.0, "GRS80"),
    ("TUREF / TM33", 33, 1.0, 500000.0, "GRS80"),
    ("TUREF / TM36", 36, 1.0, 500000.0, "GRS80"),
    ("TUREF / TM39", 39, 1.0, 500000.0, "GRS80"),
    ("TUREF / TM42", 42, 1.0, 500000.0, "GRS80"),
    ("TUREF / TM45", 45, 1.0, 500000.0, "GRS80"),
    ("ED50 / TM30", 30, 1.0, 500000.0, "intl"),
    ("ED50 / UTM 35N", 27, 0.9996, 500000.0, "intl"),
    ("WGS 84 / UTM 36N", 33, 0.9996, 500000.0, "WGS84"),
]

# Province centres in each grid's zone, its edges (1.5° and 3° off the meridian),
# the equator and the far north; latitudes and longitudes in degrees.
OFFSETS = [(36.0, 0.0), (37.25, -1.5), (39.9, 1.5), (41.5, -0.75), (42.1, 3.0), (0.0, 0.5), (60.0, -2.0), (-12.5, 1.0)]


def proj_of(cm: float, k: float, fe: float, ellps: str) -> Proj:
    a, rf = ELLIPSOIDS[ellps]
    return Proj(f"+proj=tmerc +lat_0=0 +lon_0={cm} +k={k} +x_0={fe} +y_0=0 +a={a} +rf={rf} +units=m +no_defs")


def build() -> dict:
    cases = []
    for name, cm, k, fe, ellps in GRIDS:
        a, rf = ELLIPSOIDS[ellps]
        p = proj_of(cm, k, fe, ellps)
        for lat, off in OFFSETS:
            lon = cm + off
            east, north = p(lon, lat)
            cases.append({
                "grid": name,
                "tm": {"centralMeridian": cm, "scaleFactor": k, "falseEasting": fe, "falseNorthing": 0.0, "semiMajor": a, "inverseFlattening": rf},
                "lat": lat,
                "lon": lon,
                "east": east,
                "north": north,
            })
    return {
        "format": "kentos.tm-forward-cases",
        "version": 1,
        "note": "PROJ 9's tmerc (pyproj); within 1e-6 m of it is the same point. Written by scripts/fixtures/tm_cases.py.",
        "cases": cases,
    }


# (name, central meridian, scale, false easting, false northing, latitude of origin, ellipsoid, local plane)
SIMILARITY = {"kind": "similarity", "east": 587312.345, "north": 4400612.789, "rotation": 23.5, "scale": 0.99989}
AFFINE = {"kind": "affine", "a": 1.00002, "b": -0.0003, "c": 412345.0, "d": 0.00025, "e": 0.99998, "f": 4512345.0}
SYSTEMS = [
    ("TUREF / TM30", 30.0, 1.0, 500000.0, 0.0, 0.0, "GRS80", None),
    ("TUREF / TM36", 36.0, 1.0, 500000.0, 0.0, 0.0, "GRS80", None),
    ("ED50 / TM33", 33.0, 1.0, 500000.0, 0.0, 0.0, "intl", None),
    ("ED50 / UTM 35N", 27.0, 0.9996, 500000.0, 0.0, 0.0, "intl", None),
    ("WGS 84 / UTM 36N", 33.0, 0.9996, 500000.0, 0.0, 0.0, "WGS84", None),
    ("Origin 39° N", 33.0, 0.99998, 200000.0, 100000.0, 39.0, "GRS80", None),
    ("Local, similarity on TM36", 36.0, 1.0, 500000.0, 0.0, 0.0, "GRS80", SIMILARITY),
    ("Local, affine on TM30", 30.0, 1.0, 500000.0, 0.0, 0.0, "GRS80", AFFINE),
]
# On a grid: the central meridian, a zone's edges and between; on a local plane: a site's corners.
GRID_POINTS = [(500000.0, 4320000.0), (412345.678, 4512345.678), (628500.25, 3990100.5), (371500.0, 4655000.125)]
ORIGIN_POINTS = [(200000.0, 100000.0), (112345.678, 312345.678), (328500.25, -90100.5)]
LOCAL_POINTS = [(0.0, 0.0), (60.0, 5.0), (-1234.5, 876.25), (15000.0, -9000.0)]


def linear(plane: dict) -> tuple[list[float], list[float]]:
    """The plane's matrix (a, b, d, e) and its shift (c, f)."""
    if plane["kind"] == "affine":
        return [plane["a"], plane["b"], plane["d"], plane["e"]], [plane["c"], plane["f"]]
    th, s = math.radians(plane["rotation"]), plane["scale"]
    return [s * math.cos(th), -s * math.sin(th), s * math.sin(th), s * math.cos(th)], [plane["east"], plane["north"]]


def build_place() -> dict:
    cases = []
    for name, cm, k, fe, fnorth, lat0, ellps, plane in SYSTEMS:
        a, rf = ELLIPSOIDS[ellps]
        p = Proj(f"+proj=tmerc +lat_0={lat0} +lon_0={cm} +k={k} +x_0={fe} +y_0={fnorth} +a={a} +rf={rf} +units=m +no_defs")
        for x, y in LOCAL_POINTS if plane else ORIGIN_POINTS if lat0 else GRID_POINTS:
            east, north = x, y
            if plane:
                (m11, m12, m21, m22), (c, f) = linear(plane)
                east, north = m11 * x + m12 * y + c, m21 * x + m22 * y + f
            lon, lat = p(east, north, inverse=True)
            gamma = math.radians(p.get_factors(lon, lat).meridian_convergence)
            # The meridian's direction on the grid, northwards; on the local plane by the inverse of its matrix.
            de, dn = -math.sin(gamma), math.cos(gamma)
            if plane:
                det = m11 * m22 - m12 * m21
                de, dn = (m22 * de - m12 * dn) / det, (-m21 * de + m11 * dn) / det
            cases.append({
                "name": name,
                "tm": {"centralMeridian": cm, "scaleFactor": k, "falseEasting": fe, "falseNorthing": fnorth, "semiMajor": a, "inverseFlattening": rf},
                "latitudeOfOrigin": lat0,
                "plane": plane,
                "x": x,
                "y": y,
                "lat": lat,
                "lon": lon,
                "trueNorth": math.atan2(-de, dn),
            })
    return {
        "format": "kentos.tm-place-cases",
        "version": 1,
        "note": "PROJ 9's tmerc and get_factors (pyproj): latitude and longitude in degrees, true north in radians counter-clockwise from the drawing's up. Written by scripts/fixtures/tm_cases.py.",
        "cases": cases,
    }


def place_differs(have: dict, want: dict) -> bool:
    near = all(abs(have[k] - want[k]) <= tol for k, tol in (("lat", 1e-12), ("lon", 1e-12), ("trueNorth", 1e-10)))
    return not near or any(have[k] != want[k] for k in ("name", "tm", "latitudeOfOrigin", "plane", "x", "y"))


def main() -> int:
    data, place = build(), build_place()
    if "--check" in sys.argv[1:]:
        have = json.loads(FILE.read_text(encoding="utf-8"))
        bad = [
            f"{w['grid']} {w['lat']},{w['lon']}"
            for h, w in zip(have["cases"], data["cases"])
            if abs(h["east"] - w["east"]) > 1e-9 or abs(h["north"] - w["north"]) > 1e-9 or h["tm"] != w["tm"]
        ]
        if len(have["cases"]) != len(data["cases"]) or bad:
            print(f"✗ {FILE.name}: {len(bad)} cases differ from PROJ: {bad[:5]}")
            return 1
        print(f"✓ {FILE.name}: {len(data['cases'])} cases as PROJ puts them")
        have = json.loads(PLACE.read_text(encoding="utf-8"))["cases"]
        bad = [f"{w['name']} {w['x']},{w['y']}" for h, w in zip(have, place["cases"]) if place_differs(h, w)]
        if len(have) != len(place["cases"]) or bad:
            print(f"✗ {PLACE.name}: {len(bad)} cases differ from PROJ: {bad[:5]}")
            return 1
        print(f"✓ {PLACE.name}: {len(have)} cases as PROJ puts them")
        return 0
    FILE.write_text(json.dumps(data, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"wrote {FILE.relative_to(ROOT)}: {len(data['cases'])} cases")
    PLACE.write_text(json.dumps(place, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"wrote {PLACE.relative_to(ROOT)}: {len(place['cases'])} cases")
    return 0


if __name__ == "__main__":
    sys.exit(main())
