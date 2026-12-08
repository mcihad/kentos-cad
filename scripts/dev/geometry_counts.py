#!/usr/bin/env python3
"""The geometry's own copies of the linear algebra base only become rarer (docs/adr/9406 §4, plan/geometri.md GM-07).

Three things are counted in the computing crates, outside test code; a count never grows:

1. `helpers`: a local vector helper, a free function named as the base's operations are (`sub`, `dot`, `cross`,
   `unit`, `len`, `lerp`, `mid`…) over a point type (`Vec2`, `[f64; 2]`, `[f64; 3]`, a tuple of two or three).
   What stays has its reason in the plan (a different rule, another job under the same name).
2. `nested`: a dense matrix as `Vec<Vec<f64>>`, a row per allocation; `kentos_linalg::Dense` is one.
3. `segments`: a point's distance to a segment written again (`dist_to_segment`, `segment_distance`…; docs/adr/9407
   decision 53): the core's `geometry::dist_to_segment` is the one. A function under such a name that only calls it
   on its own point type is no copy, nor is the core's own.
4. `roots`: a length written as a square root (`(a * a + b * b).sqrt()`, three terms, `dot(v, v).sqrt()`, the
   squares as `powi(a, 2)`); `kentos_num::hypot` / `hypot3` is the nearest double to it on every platform.

The interface's crates (pixels, float32), the vendored code and the base itself are left out, as in platform_math.py;
so is geometry-core's `vec2.rs`, which names the base's functions for the core's modules.

    python3 scripts/dev/geometry_counts.py            # the check (make guard)
    python3 scripts/dev/geometry_counts.py --write    # lowers the baseline to today's counts; writes nothing when one grew
    python3 scripts/dev/geometry_counts.py --list helpers   # where a count comes from
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASELINE = Path(__file__).with_suffix(".baseline.json")

LEFT_OUT = (
    "crates/vendor/", "crates/shared/geographiclib-rs/", "crates/shared/num/", "crates/shared/linalg/", "crates/ui/",
    "crates/sheet-ui/", "crates/model-view-ui/", "crates/render/", "crates/imza/", "apps/ui-showcase/",
    "apps/launcher/", "apps/imza-", "crates/shared/geometry-core/src/vec2.rs",
)
TEST_MOD = re.compile(r"#\[cfg\(test\)\]\s*\n\s*mod\s+\w+\s*\{")

FN = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+([a-z_0-9]+)\s*(?:<[^>]*>)?\s*\(([^)]*)\)", re.M)
NAMES = set("sub add dot cross len length norm unit normalize normalized lerp scale dist dist2 dist_sq perp mid midpoint "
            "neg left turn rotate length_sq sq sq_len hypot3 dist3 cross3 dot3 sub3 add3 unit3".split())
# `\b` only before the names: `[` and `(` are not word characters.
VEC = re.compile(r"\b(?:Vec2|CoreVec2|Pt|P|V|V3|P3|Point)\b|\[f(?:64|32);\s*[23]\]|\(f64,\s*f64(?:,\s*f64)?\)")
NESTED = re.compile(r"Vec<Vec<f64>>")
SEGMENT_NAMES = {"dist_to_segment", "distance_to_segment", "segment_distance", "point_segment_distance", "seg_dist",
                 "point_to_segment", "point_segment_dist", "dist_point_segment"}
SEGMENT_CORE = "crates/shared/geometry-core/src/geometry.rs"
SEGMENT_CALL = "geometry::dist_to_segment("
TERM = r"[\w\.\[\]\(\)]+?\s*\*\s*[\w\.\[\]\(\)]+?"
# A square as `powi(x, 2)`: its argument may hold one level of parentheses and run over lines.
SQUARE = r"(?:\w+::)*powi\(\s*[^()]*?(?:\([^()]*\)[^()]*?)*,\s*2\s*\)"
ROOTS = (
    re.compile(r"\(\s*" + TERM + r"\s*\+\s*" + TERM + r"\s*\)\s*\.sqrt\(\)"),
    re.compile(r"\(\s*" + TERM + r"\s*\+\s*" + TERM + r"\s*\+\s*" + TERM + r"\s*\)\s*\.sqrt\(\)"),
    re.compile(r"dot\(\s*(\w+)\s*,\s*\1\s*\)\s*\.sqrt\(\)"),
    re.compile(r"\(\s*" + SQUARE + r"(?:\s*\+\s*" + SQUARE + r"){1,2}\s*\)\s*\.sqrt\(\)"),
)


def is_test(path: str) -> bool:
    name = path.rsplit("/", 1)[-1]
    return "/tests/" in path or "/benches/" in path or name.endswith(("tests.rs", "_tests.rs", "_scenes.rs"))


def sources() -> dict[str, str]:
    """Each computing source's text up to its own test module."""
    out = subprocess.run(["git", "ls-files", "--", "crates", "apps"], cwd=ROOT, capture_output=True, text=True,
                         check=True).stdout
    texts = {}
    for f in out.splitlines():
        if not f.endswith(".rs") or f.startswith(LEFT_OUT) or is_test(f):
            continue
        try:
            t = (ROOT / f).read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError):
            continue
        m = TEST_MOD.search(t)
        texts[f] = t[: m.start()] if m else t
    return texts


def found() -> dict[str, list[str]]:
    """Every counted place, by counter: `path:line: what`."""
    out: dict[str, list[str]] = {"helpers": [], "nested": [], "segments": [], "roots": []}
    for f, t in sorted(sources().items()):
        def at(i: int) -> int:
            return t.count("\n", 0, i) + 1

        for m in FN.finditer(t):
            name, args = m.group(1), m.group(2)
            if name in NAMES and VEC.search(args) and "self" not in args:
                out["helpers"].append(f"{f}:{at(m.start())}: fn {name}")
            if name in SEGMENT_NAMES and VEC.search(args) and f != SEGMENT_CORE:
                body = t[m.end(): t.find("\n}", m.end())]
                if SEGMENT_CALL not in body:
                    out["segments"].append(f"{f}:{at(m.start())}: fn {name}")
        out["nested"] += [f"{f}:{at(m.start())}: Vec<Vec<f64>>" for m in NESTED.finditer(t)]
        roots = {m.start(): m.group(0) for p in ROOTS for m in p.finditer(t)}
        out["roots"] += [f"{f}:{at(i)}: {' '.join(text.split())}" for i, text in sorted(roots.items())]
    return out


def main() -> int:
    places = found()
    counts = {k: len(v) for k, v in places.items()}
    if "--list" in sys.argv[1:]:
        which = sys.argv[sys.argv.index("--list") + 1:]
        for k in which or counts:
            print("\n".join(places[k]))
        return 0
    first = not BASELINE.exists()
    base = {} if first else json.loads(BASELINE.read_text(encoding="utf-8"))
    grew = {} if first else {k: (base.get(k, 0), n) for k, n in counts.items() if n > base.get(k, 0)}
    if "--write" in sys.argv[1:]:
        if grew:
            print(f"Taban yazılmadı, sayı arttı: {grew}")
            return 1
        BASELINE.write_text(json.dumps(counts, indent=1) + "\n", encoding="utf-8")
        print(f"Geometri sayılarının tabanı: {counts}")
        return 0
    if first:
        print("Taban yok: python3 scripts/dev/geometry_counts.py --write ile yazın.")
        return 1
    if grew:
        print("Geometrinin ortak temelden kopyası arttı (docs/adr/9406 §4): " +
              ", ".join(f"{k} {old} → {new}" for k, (old, new) in grew.items()) +
              ". Ortak işlemi kullanın: kentos_linalg::Vec2/Vec3, Dense, kentos_num::hypot/hypot3, "
              "kentos_geometry_core::geometry::dist_to_segment. "
              "Yerler: python3 scripts/dev/geometry_counts.py --list <sayaç>.")
        return 1
    lower = {k: (base[k], n) for k, n in counts.items() if n < base.get(k, n)}
    note = f"; azalan (tabanı düşürün: --write): {lower}" if lower else ""
    print(f"Geometrinin ortak temelden kopyaları tabanda: {counts}{note}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
