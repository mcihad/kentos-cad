#!/usr/bin/env python3
"""Writes fixtures/commands/v1/road.volumes.{edit,query}.json: the shared cases of KentOS Yol's earthwork volume commands
(plan/road.md Y8, docs/adr/0906), their expectations built here without KentOS code: the drawing and its corridors are
scripts/fixtures/road_corridor_command_cases.py's (each station's section, its cut and fill areas, the section
reference's); the volumes between sections by the average end area or the prismoidal formula with a middle section built
by the same reference; between the corridor's top surface and the terrain scripts/fixtures/road_volume_cases.py's
overlay in fractions, strip by strip. The desktop (crates/native/application/tests/all/fixtures.rs) and Python
(python/tests/test_command_cases.py) run them.

    uv run --no-project --python 3.11 --with triangle --with numpy --with mpmath --with pyproj \\
        python3 scripts/fixtures/road_volume_command_cases.py
    ... --check   # compares the files with the ones on disk
"""

import copy
import json
import math
import sys
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import road_alignment_cases as aref  # noqa: E402
import road_corridor_cases as cref  # noqa: E402
import road_curve_volume_cases as crv  # noqa: E402
import road_corridor_command_cases as ccmd  # noqa: E402
import road_grades  # noqa: E402
import road_pavement_cases as pvref  # noqa: E402
import road_profile_command_cases as pcmd  # noqa: E402
import road_section_command_cases as scmd  # noqa: E402
import road_template_cases as tref  # noqa: E402
import road_volume_cases as vref  # noqa: E402
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"

completed, failed, step, case = ccmd.completed, ccmd.failed, ccmd.step, ccmd.case
UNCHANGED, STEPPED, CONFLICT, BAD_REVISION = ccmd.UNCHANGED, ccmd.STEPPED, ccmd.CONFLICT, ccmd.BAD_REVISION
NOT_ROAD = failed("not_a_road_project", "Kübaj yalnız yol projesinde (KentOS Yol) olur; bu çizim yol projesi değil.")
CORRIDORS = ccmd.START

V1 = {"id": "v-1", "name": "Ana kübaj", "corridor": "c-1", "revision": 1, "method": "endArea",
      "factors": [{"from": 0.0, "to": 300.0, "cut": 1.25, "fill": 0.9}, {"from": 300.0, "to": 600.0, "cut": 1.2}]}
V2 = {"id": "v-2", "name": "Yan kübaj", "corridor": "c-2", "revision": 1, "method": "surfaces"}
START = [V1, V2]

TERRAIN = [[(pcmd.TIN.xy[k][0], pcmd.TIN.xy[k][1], pcmd.TIN.z[k]) for k in t] for t in pcmd.TIN.tris]


def setup(volumes=START, corridors=CORRIDORS, work="road"):
    base = ccmd.setup(corridors, work=work, volumes=volumes)
    base["name"] = "Yol kübajı"
    return base


def road_of(volumes, corridors=CORRIDORS):
    return ccmd.road_of(corridors, volumes=volumes)


class paved_templates:
    """The corridors' templates with a pavement while the block runs (docs/adr/0975 §2): the main road's four layers on a
    slope, the side road's two on a vertical edge; `flat_edge`: the side road's edge flatter than its shoulder."""

    def __init__(self, flat_edge=False):
        self.flat_edge = flat_edge

    def __enter__(self):
        self.saved = list(ccmd.TEMPLATES)
        side = {**scmd.PAVE_V, "edge": {"kind": "slope", "h": 30.0}} if self.flat_edge else scmd.PAVE_V
        ccmd.TEMPLATES[:] = [{**scmd.TK1, "pavement": scmd.PAVE}, {**scmd.TK2, "pavement": side}]
        return self

    def __exit__(self, *exc):
        ccmd.TEMPLATES[:] = self.saved
        return False


class Refused(Exception):
    def __init__(self, code, message, path=None):
        super().__init__(message)
        self.result = failed(code, message, path)


def warn(code, message):
    return {"code": code, "message": message, "path": "volume"}


def factors_at(v, m):
    rows = v.get("factors", [])
    for i, f in enumerate(rows):
        if f["from"] <= m and (m < f["to"] or (i + 1 == len(rows) and m <= f["to"])):
            if "densities" in f:
                # Docs/adr/0957: the cut's bank over loose, the fill's compacted over loose.
                d = f["densities"]
                return d["bank"] / d["loose"], d["compacted"] / d["loose"]
            return f.get("cut"), f.get("fill")
    return None, None


def section_row(c, r, s):
    """The section reference's row at station `s` of corridor `c`'s region `r`."""
    sup = c.get("superelevation")
    if sup:
        d = next(x for x in ccmd.SUPERS if x["id"] == sup)
        if ccmd.supcmd.build(d)[1]:
            sup = None
    # Docs/adr/0960: within a slope transition, the template as the corridor eases it there.
    tid, tl = ccmd.template_at(c, c["regions"].index(r), s, ccmd.TEMPLATES)
    fake = {"name": c["name"], "alignment": c["alignment"], "surface": c["surface"], "profile": c["profile"],
            "template": tid, "superelevation": sup, "left": c["left"], "right": c["right"]}
    return scmd.sections(fake, [s], tl)[0][0]


def mid_areas(c, r, s):
    """The cut and fill areas of the section at station `s` of corridor `c`'s region `r`; none where none is built."""
    row = section_row(c, r, s)
    return (row["cut"], row["fill"]) if "left" in row else None


def depth_at(v, s):
    rows = v.get("strip", [])
    for i, f in enumerate(rows):
        if f["from"] <= s and (s < f["to"] or (i + 1 == len(rows) and s <= f["to"])):
            return f["depth"]
    return 0.0


def template_here(c, r, s):
    """The region's template definition and the template as built at station `s` (the corridor's superelevation)."""
    tid, tl = ccmd.template_at(c, c["regions"].index(r), s, ccmd.TEMPLATES)
    t = next(x for x in tl if x["id"] == tid)
    plain = {"left": t["left"], "right": t.get("right") or t["left"]}
    sup = c.get("superelevation")
    if sup:
        d = next(x for x in ccmd.SUPERS if x["id"] == sup)
        if not ccmd.supcmd.build(d)[1]:
            return t, scmd.superelevated(plain, d, s)
    return t, plain


def rule_of(v):
    """The volume's rule (docs/adr/0975 §2): whether it measures from the formation and against the stripped ground."""
    rule = v.get("rule")
    if rule is None:
        return False, bool(v.get("strip"))
    return rule.startswith("formation"), rule.endswith("Topsoil")


def earthwork(c, r, s, v, names=()):
    """A section's cut, fill, topsoil and benches (docs/adr/0906 §6) in fractions as the volume's rule reads them
    (docs/adr/0975 §2): the design line against the terrain lowered by the topsoil depth when the rule strips; the topsoil
    the depth times the footprint where the terrain is, whichever the rule; the benches half their height times the
    width where the (rule's) terrain under a fill falls steeper than the bench's slope; with the template's pavement, each
    layer's area (by `names`, the report's layers) and, from the formation, the pavement under the ground added to the
    cut and the one above taken from the fill. None where no section is built; "unbuilt" where the pavement does not."""
    row = section_row(c, r, s)
    if "left" not in row:
        return None
    formation, topsoil = rule_of(v)
    depth = F(depth_at(v, s))
    used = depth if topsoil else F(0)
    design = [(F(o), F(z)) for o, z in reversed(row["left"]["points"])] + [(F(o), F(z)) for o, z in row["right"]["points"][1:]]
    ground = [{"offset": F(g["offset"]), "z": None if g.get("z") is None else F(g["z"]) - used, "gap": g["gap"]}
              for g in row["ground"]]
    cut, fill = tref.areas(design, ground)
    # The road's cut and fill centroids (docs/adr/0934): the regions as polygons, their shoelace moments.
    regions = crv.polygons(design, ground)
    moment = {k: sum((crv.shoelace(p)[1] for p in regions[k]), F(0)) for k in ("cut", "fill")}
    centroid = (float(moment["cut"] / cut) if cut else 0.0, float(moment["fill"] / fill) if fill else 0.0)
    t = [(g["offset"], g["z"], g["gap"]) for g in ground]
    lo, hi = design[0][0], design[-1][0]
    stops = sorted({p[0] for p in design} | {g["offset"] for g in ground if lo <= g["offset"] <= hi})

    def line(o):
        for a, b in zip(design, design[1:]):
            if a[0] <= o <= b[0]:
                return b[1] if a[0] == b[0] else a[1] + (b[1] - a[1]) * (o - a[0]) / (b[0] - a[0])

    covered = benched = F(0)
    bench = v.get("bench")
    for a, b in zip(stops, stops[1:]):
        if tref.height(t, (a + b) / 2) is None:
            continue
        ga, gb = tref.height(t, a), tref.height(t, b)
        if ga is None or gb is None:
            continue
        covered += b - a
        if bench is None or abs((gb - ga) / (b - a)) * 100 < F(bench["slope"]):
            continue
        fa, fb = line(a) - ga, line(b) - gb
        if fa > 0 and fb > 0:
            benched += b - a
        elif fa > 0:
            benched += (b - a) * fa / (fa - fb)
        elif fb > 0:
            benched += (b - a) * fb / (fb - fa)
    layers = [None] * len(names)
    tdef, here = template_here(c, r, s)
    if tdef.get("pavement"):
        built = {"left": row["left"], "right": row["right"]}
        gr = [{"offset": g["offset"], "z": g["z"], "gap": g["gap"]} for g in ground]
        pv = pvref.section_pavement(here, row["axis"], gr, tdef["pavement"], built, cut, fill)
        if pv is None:
            if formation:
                return "unbuilt"
            layers = "unbuilt-layers"
        else:
            layers = [None] * len(names)
            for l in pv["layers"]:
                layers[names.index(l["name"])] = l["area"]
            if formation:
                cut, fill = F(pv["formationCut"]), F(pv["formationFill"])
    out = {"cut": float(cut), "fill": float(fill), "strip": float(depth * covered), "bench": 0.0, "layers": layers,
           "centroid": centroid, "reach": (float(design[0][0]), float(design[-1][0])), "curvature": curvature(c, s)}
    if bench is not None:
        out["bench"] = float(benched * F(bench["height"]) / 2)
    return out


def curvature(c, s):
    """The alignment's curvature at station s (left turns positive), the later element at a join."""
    import mpmath as mp
    els = pcmd.ALIGNED[c["alignment"]].els
    e, _ = aref.place_at(els, mp.mpf(s))
    return float(e.curvature(mp.mpf(s) - e.station))


def curved(e):
    """A section's cut and fill swept along its curve, A(1 + κe); None past the centre (docs/adr/0934)."""
    k = e["curvature"]
    inside = e["reach"][0] if k > 0 else e["reach"][1]
    if k != 0 and 1 + k * inside <= 0:
        return None
    return e["cut"] * (1 + k * e["centroid"][0]), e["fill"] * (1 + k * e["centroid"][1])


def bbox(t):
    return min(p[0] for p in t), min(p[1] for p in t), max(p[0] for p in t), max(p[1] for p in t)


def surfaces(design):
    """The volumes between a strip's triangles and the terrain, by the fraction reference (ground triangles whose box
    misses the strip's box left out: they meet nothing of it)."""
    if not design:
        return vref.between([], [])
    x0 = min(bbox(t)[0] for t in design)
    y0 = min(bbox(t)[1] for t in design)
    x1 = max(bbox(t)[2] for t in design)
    y1 = max(bbox(t)[3] for t in design)
    near = [g for g in TERRAIN if not (bbox(g)[2] < x0 or bbox(g)[0] > x1 or bbox(g)[3] < y0 or bbox(g)[1] > y1)]
    return vref.between(design, near)


def grid(design, cell, counted):
    """Docs/adr/0974: the volumes between a strip's triangles and the terrain on a regular grid, the midpoint rule: the
    cells `cell` m square on the project's multiples of `cell`, a centre inside a design triangle (its edges within
    10⁻⁹ m) measured once across the strips (`counted`); there the design's plane less the TIN reference's height,
    times the cell's area, to the fill when above, to the cut when below; a centre off the terrain uncovered."""
    out = {"cut": 0.0, "fill": 0.0, "cutArea": 0.0, "fillArea": 0.0, "uncovered": 0.0}
    area = cell * cell
    for t in design:
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = t
        d2 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
        if d2 == 0:
            continue
        corners = [(ax, ay), (bx, by), (cx, cy)] if d2 > 0 else [(ax, ay), (cx, cy), (bx, by)]

        def inside(px, py):
            for k in range(3):
                (x0, y0), (x1, y1) = corners[k], corners[(k + 1) % 3]
                if ((x1 - x0) * (py - y0) - (y1 - y0) * (px - x0)) / math.hypot(x1 - x0, y1 - y0) < -1e-9:
                    return False
            return True

        def plane(px, py):
            wa = ((bx - px) * (cy - py) - (by - py) * (cx - px)) / d2
            wb = ((cx - px) * (ay - py) - (cy - py) * (ax - px)) / d2
            return wa * az + wb * bz + (1 - wa - wb) * cz

        x0, y0, x1, y1 = bbox(t)
        for j in range(math.ceil(y0 / cell - 0.5), math.floor(y1 / cell - 0.5) + 1):
            for i in range(math.ceil(x0 / cell - 0.5), math.floor(x1 / cell - 0.5) + 1):
                px, py = (i + 0.5) * cell, (j + 0.5) * cell
                if not inside(px, py) or (i, j) in counted:
                    continue
                counted.add((i, j))
                g = pcmd.TIN.height(px, py)
                if g is None:
                    out["uncovered"] += area
                    continue
                dz = plane(px, py) - g
                if dz > 0:
                    out["fill"] += dz * area
                    out["fillArea"] += area
                elif dz < 0:
                    out["cut"] -= dz * area
                    out["cutArea"] += area
    return out


def compute(v, corridors=CORRIDORS):
    """The volume's report and warnings; Refused where it does not compute."""
    c = next((x for x in corridors if x["id"] == v["corridor"]), None)
    if c is None:
        raise Refused("unknown_corridor", f"“{v['corridor']}” kimlikli koridor projede yok.", "corridor")
    try:
        cr, cwarns, _, regs = ccmd.make(c)
    except ccmd.Refused as r:
        raise Refused("invalid_volume", f"“{c['name']}” koridoru kurulamıyor: {r.result['error']['message']}",
                      "corridor") from None
    warnings = [w for w in cwarns if w["code"] == "corridor_stale"]
    raws = []
    areas = {"cut": 0.0, "fill": 0.0, "uncovered": 0.0}
    method = v["method"]
    if method == "surfaces" and c["surface"] != "t-1":
        raise Refused("invalid_volume", f"“{c['name']}” koridorunun yüzeyi kurulamıyor; yüzeyler arası hacim hesaplanamaz.",
                      "corridor")
    if method == "grid" and c["surface"] != "t-1":
        raise Refused("invalid_volume", f"“{c['name']}” koridorunun yüzeyi kurulamıyor; ızgara hacmi hesaplanamaz.",
                      "corridor")
    counted = set()
    tdefs = [next((x for x in ccmd.TEMPLATES if x["id"] == rg["template"]), {}) for rg in c["regions"]]
    formation, _ = rule_of(v)
    if formation:
        for rg, td in zip(c["regions"], tdefs):
            if not td.get("pavement"):
                words = "Formasyon–Zemin" if v["rule"] == "formationGround" else "Formasyon–Bitkisel Toprak"
                raise Refused("invalid_volume", f"{words} kuralı formasyonu ister: “{td.get('name', rg['template'])}” tip "
                                                "kesitinde üstyapı yok. Tip kesite üstyapı tabakalarını yazın.", "rule")
    names, materials = [], {}
    for td in tdefs:
        for l in (td.get("pavement") or {}).get("layers", []):
            if l["name"] not in names:
                names.append(l["name"])
                materials[l["name"]] = l.get("material")
    paved = bool(names)
    unbuilt = set()
    curve = bool(v.get("curve")) and method == "endArea"
    worked = bool(v.get("strip")) or v.get("bench") is not None or paved or v.get("rule") is not None or curve
    past = 0
    for ri, reg in enumerate(regs):
        region = c["regions"][ri]
        for x, y in zip(reg["crosses"], reg["crosses"][1:]):
            s0, s1 = x["station"], y["station"]
            length = s1 - s0
            a, b = x["section"], y["section"]
            vol = extra = plain = None
            lay = [None] * len(names) if paved else []
            if a is not None and b is not None and worked:
                def ew(at):
                    e = earthwork(c, region, at, v, names)
                    if e == "unbuilt":
                        unbuilt.add(at)
                        return None
                    if e is not None and e["layers"] == "unbuilt-layers":
                        unbuilt.add(at)
                        e["layers"] = [None] * len(names)
                    return e
                ea, eb = ew(s0), ew(s1)
                q = None
                if ea is not None and eb is not None:
                    keys = ("cut", "fill", "strip", "bench")
                    if method == "endArea":
                        q = {k: length * (ea[k] + eb[k]) / 2 for k in keys}
                        if curve:
                            xa, xb = curved(ea), curved(eb)
                            if xa is not None and xb is not None:
                                plain = (q["cut"], q["fill"])
                                q["cut"], q["fill"] = length * (xa[0] + xb[0]) / 2, length * (xa[1] + xb[1]) / 2
                            else:
                                past += 1
                        q["layers"] = [None if x is None or y is None else length * (x + y) / 2
                                       for x, y in zip(ea["layers"], eb["layers"])]
                    else:
                        em = ew((s0 + s1) / 2)
                        if em is not None:
                            q = {k: length * (ea[k] + 4 * em[k] + eb[k]) / 6 for k in keys}
                            q["layers"] = [None if None in (x, m, y) else length * (x + 4 * m + y) / 6
                                           for x, m, y in zip(ea["layers"], em["layers"], eb["layers"])]
                if q is not None:
                    vol, extra = (q["cut"], q["fill"]), (q["strip"], q["bench"])
                    if paved:
                        lay = q["layers"]
            elif a is not None and b is not None:
                if method == "endArea":
                    vol = (length * (a["cut"] + b["cut"]) / 2, length * (a["fill"] + b["fill"]) / 2)
                elif method == "prismoidal":
                    m = mid_areas(c, region, (s0 + s1) / 2)
                    if m is not None:
                        vol = (length * (a["cut"] + 4 * m[0] + b["cut"]) / 6,
                               length * (a["fill"] + 4 * m[1] + b["fill"]) / 6)
                else:
                    t = reg["template"]
                    got = cref.strip(cref.top(x, t), cref.top(y, t))
                    if not any(cref.area(g) <= 0 for g in got):
                        r = grid(got, v["cell"], counted) if method == "grid" else surfaces(got)
                        areas["cut"] += r["cutArea"]
                        areas["fill"] += r["fillArea"]
                        areas["uncovered"] += r["uncovered"]
                        vol = (r["cut"], r["fill"])
            raws.append((s0, s1, vol, extra, lay, plain))
    text = lambda s: ccmd.km_text(c["alignment"], s)  # noqa: E731
    cut = fill = fcut = ffill = strip = benched = 0.0
    unfactored = 0
    rows = []
    totals = [0.0] * len(names)
    for s0, s1, vol, extra, lay, _ in raws:
        cf, ff = factors_at(v, (s0 + s1) / 2)
        row = {"from": s0, "to": s1, "fromText": text(s0), "toText": text(s1)}
        if vol is not None:
            cut += vol[0]
            fill += vol[1]
            fcut += vol[0] * (cf if cf is not None else 1.0)
            ffill += vol[1] * (ff if ff is not None else 1.0)
            if cf is None or ff is None:
                unfactored += 1
            row["cut"], row["fill"] = vol
        if extra is not None:
            strip += extra[0]
            benched += extra[1]
            if v.get("strip"):
                row["strip"] = extra[0]
            if v.get("bench") is not None:
                row["bench"] = extra[1]
        if lay:
            row["layers"] = lay
            for k, x in enumerate(lay):
                totals[k] += 0.0 if x is None else x
        if cf is not None:
            row["cutFactor"] = cf
        if ff is not None:
            row["fillFactor"] = ff
        row.update({"totalCut": fcut, "totalFill": ffill, "mass": fcut - ffill})
        rows.append(row)
    gaps = sorted([list(g) for g in cr["gaps"]] + [[s0, s1] for s0, s1, vol, _, _, _ in raws if vol is None], key=lambda g: g[0])
    joined = []
    for g in gaps:
        if joined and g[0] <= joined[-1][1] + 1e-9:
            joined[-1][1] = max(joined[-1][1], g[1])
        else:
            joined.append(list(g))
    if joined:
        words = ", ".join(f"{text(g[0])} – {text(g[1])}" for g in joined[:8])
        more = f" ve {len(joined) - 8} aralık daha" if len(joined) > 8 else ""
        warnings.append(warn("volume_gap", f"“{v['name']}” kübajında hacmi olmayan aralıklar: {words}{more}."))
    if unbuilt:
        at = sorted(unbuilt)
        words = ", ".join(text(x) for x in at[:8])
        more = f" ve {len(at) - 8} kesit daha" if len(at) > 8 else ""
        warnings.append(warn("pavement_unbuilt", f"“{v['name']}” kübajında şu kesitlerde üstyapı kurulamadı (kenar şevi "
                                                 f"son bileşenden yatık ya da bileşensiz yan): {words}{more}."))
    if past:
        warnings.append(warn("volume_curve_past_centre", f"“{v['name']}” kübajında {past} aralığın bir kesiti kurbun "
                                                         "merkezini geçiyor; o aralıklar kurp düzeltmesiz sayıldı. Kesit "
                                                         "genişliğini kurbun yarıçapından küçük tutun."))
    if method in ("surfaces", "grid") and areas["uncovered"] > 1e-6:
        warnings.append(warn("volume_uncovered", f"“{v['name']}” kübajında tasarım yüzeyinin {areas['uncovered']:.3f} m²'sini "
                                                 "arazi örtmüyor; o alanın hacmi yok."))
    if unfactored:
        warnings.append(warn("volume_unfactored", f"“{v['name']}” kübajının {unfactored} aralığına kabarma ya da sıkışma "
                                                  "katsayısı verilmedi; orada düzeltilmiş hacim ham hacimdir."))
    report = {"id": v["id"], "name": v["name"], "revision": v.get("revision", 0), "corridor": v["corridor"],
              "method": method, "stale": cr["stale"], "rows": rows, "cut": cut, "fill": fill,
              "factoredCut": fcut, "factoredFill": ffill, "gaps": joined}
    if method in ("surfaces", "grid"):
        report.update({"cutArea": areas["cut"], "fillArea": areas["fill"], "uncovered": areas["uncovered"]})
    # Docs/adr/0974: the sampling step used, the grid's cell or the largest interval between two sections.
    if method == "grid":
        report["step"] = v["cell"]
    elif raws:
        report["step"] = max(s1 - s0 for s0, s1, *_ in raws)
    if v.get("strip"):
        report["strip"] = strip
    if v.get("bench") is not None:
        report["bench"] = benched
    if v.get("rule"):
        report["rule"] = v["rule"]
    if names:
        report["layers"] = [{"name": n, **({"material": materials[n]} if materials[n] else {}), "volume": tot}
                            for n, tot in zip(names, totals)]
    if curve:
        dc = sum(vol[0] - p[0] for _, _, vol, _, _, p in raws if vol is not None and p is not None)
        df = sum(vol[1] - p[1] for _, _, vol, _, _, p in raws if vol is not None and p is not None)
        report["curve"] = {"cut": dc, "fill": df, "plain": past}
    if v.get("approved"):
        approval = compare(v["approved"], report)
        a = v["approved"]
        if "sources" in a:
            # Docs/adr/1041: the sources that moved since the approval, against today's.
            road = road_of([v], corridors)
            now = ccmd.corridor_sources(next(c for c in corridors if c["id"] == v["corridor"]), road)
            ms = moved(a["sources"], now, a.get("algorithm"), algorithm_of(v, report))
            if ms:
                approval["moved"] = ms
        if approval["changed"]:
            warnings.append(warn("volume_changed", f"“{v['name']}” kübajı {v['approved']['at']} günü onaylanan hâlinden "
                                                   f"farklı: {len(approval['rows'])} aralık değişti; fark raporda."))
        report["approval"] = approval
    return report, warnings


SAME = 1e-6


def compare(a, now):
    """The approved figures against today's (docs/adr/0906 §5): the totals' changes and the stretches that changed (beyond
    1e-6 m³), are new or gone; stations the same within 1e-6 m."""
    today = [[r["from"], r["to"], r["cut"], r["fill"]] for r in now["rows"] if "cut" in r]
    same = lambda x, y: abs(x - y) <= SAME  # noqa: E731
    rows, used = [], [False] * len(today)
    for p in a["rows"]:
        i = next((k for k, t in enumerate(today) if same(t[0], p[0]) and same(t[1], p[1])), None)
        if i is None:
            rows.append({"from": p[0], "to": p[1], "approvedCut": p[2], "approvedFill": p[3]})
            continue
        used[i] = True
        t = today[i]
        if not same(t[2], p[2]) or not same(t[3], p[3]):
            rows.append({"from": p[0], "to": p[1], "approvedCut": p[2], "approvedFill": p[3], "cut": t[2], "fill": t[3]})
    rows += [{"from": t[0], "to": t[1], "cut": t[2], "fill": t[3]} for t, u in zip(today, used) if not u]
    rows.sort(key=lambda r: (r["from"], r["to"]))
    ch = [now["cut"] - a["cut"], now["fill"] - a["fill"], now["factoredCut"] - a["factoredCut"],
          now["factoredFill"] - a["factoredFill"]]
    return {"approved": a, "changed": bool(rows) or any(abs(c) > SAME for c in ch), "cutChange": ch[0],
            "fillChange": ch[1], "factoredCutChange": ch[2], "factoredFillChange": ch[3], "rows": rows}


def next_number(v):
    """An approval's number (docs/adr/0950): one after the volume's approvals so far, an unnumbered one counting."""
    approvals = list(v.get("history", [])) + ([v["approved"]] if v.get("approved") else [])
    return max([a.get("number", 0) for a in approvals] + [len(approvals)]) + 1


def approval_of(v, now, at, note=None, corridors=None):
    """The approval of `v` computed as `now`; with `corridors`, as `road.volumes.approve` writes it since docs/adr/1041:
    with its corridor's chain as the road has it and its method's algorithm."""
    out = {"revision": v.get("revision", 0), "at": at, "number": next_number(v), "cut": now["cut"], "fill": now["fill"],
           "factoredCut": now["factoredCut"], "factoredFill": now["factoredFill"],
           "rows": [[r["from"], r["to"], r["cut"], r["fill"]] for r in now["rows"] if "cut" in r]}
    if note is not None:
        out["note"] = note
    for k in ("strip", "bench"):
        if k in now:
            out[k] = now[k]
    if corridors is not None:
        out["sources"] = ccmd.corridor_sources(next(c for c in corridors if c["id"] == v["corridor"]),
                                               road_of([v], corridors))
        if algorithm_of(v, now):
            out["algorithm"] = algorithm_of(v, now)
    return out


def approved(v, at="2026-11-03", note=None, corridors=CORRIDORS, signed=False):
    """The volume approved as it computes with `corridors`; an approval it had goes to its history, ended by this one
    (docs/adr/0950). `signed`: as `road.volumes.approve` writes it since docs/adr/1041, with what it is computed from
    and by which algorithm; else as an approval made before."""
    out = {**v, "approved": approval_of(v, compute(v, corridors)[0], at, note, corridors if signed else None)}
    if v.get("approved"):
        out["history"] = list(v.get("history", [])) + [{**v["approved"], "ended": {"at": at}}]
    return out


def revoked(v, at=None, note=None):
    """The volume's approval taken off into its history (docs/adr/0950)."""
    end = {"revoked": True}
    if at is not None:
        end["at"] = at
    if note is not None:
        end["note"] = note
    out = {k: val for k, val in v.items() if k != "approved"}
    out["history"] = list(v.get("history", [])) + [{**v["approved"], "ended": end}]
    return out


def broken(v, why):
    return {"id": v["id"], "name": v["name"], "revision": v.get("revision", 0), "corridor": v["corridor"],
            "method": v["method"], "stale": False, "rows": [], "cut": 0.0, "fill": 0.0, "factoredCut": 0.0,
            "factoredFill": 0.0, "gaps": [], "problem": why}


def report(v, corridors=CORRIDORS):
    try:
        return compute(v, corridors)[0]
    except Refused as r:
        return broken(v, r.result["error"]["message"])


def listed(volumes):
    return [{"id": v["id"], "name": v["name"], "corridor": v["corridor"], "method": v["method"],
             "revision": v.get("revision", 0), "approved": bool(v.get("approved"))} for v in volumes]


def file(command, title, base, cases):
    return {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1, "title": title,
            "note": "scripts/fixtures/road_volume_command_cases.py yazar; çizim ve koridorlar "
                    "road_corridor_command_cases.py'nin, kesitlerin alanları enkesit başvurusunun, yüzeyler arası hacim "
                    "road_volume_cases.py'nin kesirli bindirmesidir; KentOS kodu yok. `expect.road` projenin yol "
                    "ayarlarıdır. Kübaj geri alma geçmişinde tutulan bir proje ayarıdır; sonucu her okumada hesaplanır.",
            "setup": base, "cases": cases}


# ── road.volumes.edit ──────────────────────────────────────────────────────────────────────────────────────────────

def edit_cases():
    cases = []

    def written(after, target):
        out = {"volumes": listed(after), "revision": "$current"}
        if target:
            out["volume"] = report(next(v for v in after if v["id"] == target))
        return out

    def ok(name, input_, after, target, op="execute", undo=False):
        writes = op == "execute" and after != START
        result = completed(None) if op == "validate" else completed(written(after, target))
        expect = {**STEPPED, "road": road_of(after)} if writes else {**UNCHANGED, "road": road_of(START)}
        steps = [step(op, input_, result, expect)]
        if undo:
            steps.append({"op": "undo", "returns": "Kübaj", "expect": {"road": road_of(START), "canRedo": True}})
        cases.append(case(name, steps))

    def no(name, input_, result, setup_=None):
        road = setup_["settings"].get("road") if setup_ is not None else road_of(START)
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road})], setup_))

    def rulefail(words, path=None):
        return failed("invalid_volume", f"Kübaj hesabı kurallarına uymuyor: {words}.", path)

    def put(i, v):
        out = list(START)
        out[i] = v
        return out

    def new(id_, **kw):
        v = {"id": id_, "name": "Yeni kübaj", "corridor": "c-1", "revision": 1, "method": "endArea"}
        v.update(kw)
        return v

    base = {"operation": "set", "name": "Yeni kübaj", "corridor": "c-1", "method": "endArea"}
    ok("Yeni kübaj: kimliği ilk boş v-3", base, START + [new("v-3")], "v-3")
    ok("Koridor adıyla, kendi kimliğiyle", {**base, "volume": "kendi", "corridor": "YAN koridor"},
       START + [new("kendi", corridor="c-2")], "kendi")
    ok("Prizmoidal yöntem", {**base, "method": "prismoidal"}, START + [new("v-3", method="prismoidal")], "v-3")
    ok("Yüzeyler arası yöntem", {**base, "method": "surfaces"}, START + [new("v-3", method="surfaces")], "v-3")
    # Docs/adr/0974: the grid with its cell; a method other than the grid takes the cell off.
    ok("Izgara yöntemi, 2 m hücre", {**base, "method": "grid", "cell": 2.0}, START + [new("v-3", method="grid", cell=2.0)],
       "v-3")
    f2 = [{"from": 0.0, "to": 150.0, "cut": 1.3, "fill": 0.85}, {"from": 150.0, "to": 600.0, "fill": 0.95}]
    ok("Katsayılar km aralıklarına", {**base, "factors": f2}, START + [new("v-3", factors=f2)], "v-3")
    # Docs/adr/0957: a row's soil densities and its source.
    fd = [{"from": 0.0, "to": 300.0, "densities": {"bank": 1.8, "loose": 1.45, "compacted": 1.95},
           "source": "Zemin etüdü raporu, SK-3"}, {"from": 300.0, "to": 600.0, "cut": 1.2, "fill": 1.08, "source": "KGM tablosu"}]
    ok("Yoğunluklar ve kaynaklar", {**base, "factors": fd}, START + [new("v-3", factors=fd)], "v-3")
    ok("Adı değişir", {"operation": "set", "volume": "v-1", "name": "Kübaj A"}, put(0, {**V1, "name": "Kübaj A", "revision": 2}), "v-1")
    ok("Yöntem değişir", {"operation": "set", "volume": "Ana kübaj", "method": "prismoidal"},
       put(0, {**V1, "method": "prismoidal", "revision": 2}), "v-1")
    ok("Katsayılar kaldırılır", {"operation": "set", "volume": "v-1", "factors": []},
       put(0, {k: val for k, val in V1.items() if k != "factors"} | {"revision": 2}), "v-1")
    ok("Aynı koridor yeniden verilir", {"operation": "set", "volume": "v-2", "corridor": "c-2", "name": "Yan kübaj"}, START, "v-2")
    ok("Aynı değerler: değişiklik yok, adım yok", {"operation": "set", "volume": "v-1", "name": "Ana kübaj"}, START, "v-1")
    ok("Kübaj silinir", {"operation": "remove", "volume": "v-2"}, [V1], None)
    ok("Silme tek geri alma adımı", {"operation": "remove", "volume": "Ana kübaj"}, [V2], None, undo=True)
    ok("Plan yazmaz", {"operation": "set", "volume": "v-1", "name": "Kübaj A"},
       put(0, {**V1, "name": "Kübaj A", "revision": 2}), "v-1", op="plan")
    ok("Doğrulama yazmaz", {"operation": "set", "volume": "v-2", "method": "endArea"},
       put(1, {**V2, "method": "endArea", "revision": 2}), "v-2", op="validate")

    strips = [{"from": 0.0, "to": 300.0, "depth": 0.3}, {"from": 300.0, "to": 600.0, "depth": 0.2}]
    bench = {"slope": 12.0, "height": 0.5}
    ok("Sıyırma ve diş kazısıyla yeni kübaj", {**base, "strip": strips, "bench": bench},
       START + [new("v-3", strip=strips, bench=bench)], "v-3")
    ok("Sıyırma eklenir", {"operation": "set", "volume": "v-1", "strip": strips[:1]},
       put(0, {**V1, "strip": strips[:1], "revision": 2}), "v-1")
    vb = {**V1, "bench": bench, "revision": 1}
    cases.append(case("Diş kazısı null ile kaldırılır", [step(
        "execute", {"operation": "set", "volume": "v-1", "bench": None},
        completed({"volumes": listed([{**V1, "revision": 2}, V2]), "revision": "$current", "volume": report({**V1, "revision": 2})}),
        {**STEPPED, "road": road_of([{**V1, "revision": 2}, V2])})], setup([vb, V2])))
    # Rules (docs/adr/0975 §2): Netpro's Yol/Formasyon against Zemin/Bitkisel Toprak.
    ok("Yol–Zemin kuralı açıkça", {"operation": "set", "volume": "v-1", "rule": "roadGround"},
       put(0, {**V1, "rule": "roadGround", "revision": 2}), "v-1")
    ok("Yol–Bitkisel Toprak, sıyırmayla", {**base, "strip": strips, "rule": "roadTopsoil"},
       START + [new("v-3", strip=strips, rule="roadTopsoil")], "v-3")
    no("Bitkisel toprak kuralı sıyırmasız", {"operation": "set", "volume": "v-1", "rule": "roadTopsoil"},
       rulefail("Yol–Bitkisel Toprak kuralı bitkisel toprak sıyırması ister: önce sıyırma kalınlıklarını (strip) verin", "rule"))
    no("Yüzeyler arasında formasyon kuralı", {"operation": "set", "volume": "v-2", "rule": "formationGround"},
       rulefail("Formasyon–Zemin kuralı yalnız kesit yöntemleriyle (ortalama alan, prizmoidal) hesaplanır", "rule"))
    no("Üstyapısız tip kesitte formasyon kuralı", {"operation": "set", "volume": "v-1", "rule": "formationGround"},
       failed("invalid_volume", "Formasyon–Zemin kuralı formasyonu ister: “Tip 1” tip kesitinde üstyapı yok. Tip kesite "
                                "üstyapı tabakalarını yazın.", "rule"))
    with paved_templates():
        cases.append(case("Üstyapılı tip kesitlerde Formasyon–Zemin yazılır", [step(
            "execute", {"operation": "set", "volume": "v-1", "rule": "formationGround"},
            completed({"volumes": listed([{**V1, "rule": "formationGround", "revision": 2}, V2]), "revision": "$current",
                       "volume": report({**V1, "rule": "formationGround", "revision": 2})}),
            {**STEPPED, "road": road_of([{**V1, "rule": "formationGround", "revision": 2}, V2])})], setup()))
    no("Yol projesi değil", {"operation": "remove", "volume": "v-1"}, NOT_ROAD, setup(work="map"))
    no("Yeniden bağlanmaz", {"operation": "rebind", "volume": "v-1"},
       failed("invalid_volume", "Kübaj hesabı koridorunu izler, yeniden bağlanmaz; koridoru aksa yeniden bağlayın.", "operation"))
    no("Olmayan kübaj silinmez", {"operation": "remove", "volume": "yok"},
       failed("unknown_volume", "“yok” kimlikli ya da adlı kübaj hesabı projede yok.", "volume"))
    no("Olmayan koridor", {**base, "corridor": "yok"},
       failed("unknown_corridor", "“yok” kimlikli ya da adlı koridor projede yok.", "corridor"))
    no("Başka koridora bağlanmaz", {"operation": "set", "volume": "v-1", "corridor": "c-2"},
       failed("invalid_volume", "“Ana kübaj” kübaj hesabının koridoru değiştirilmez; başka koridor için yeni bir kübaj "
                                "hesabı yazın.", "corridor"))
    no("Değiştirilecek bir şey yok", {"operation": "set", "volume": "v-1"},
       failed("invalid_volume", "Değiştirilecek bir şey yok: name, method, factors, strip, bench, rule ya da curve verin."))
    no("Yeni kübajın yöntemi yok", {k: val for k, val in base.items() if k != "method"},
       failed("invalid_volume", "Yeni kübaj hesabı için name, corridor ve method verilmeli.", "method"))
    no("Aynı ad", {**base, "name": "YAN kübaj"}, rulefail("bu adda başka bir kübaj hesabı var", "name"))
    no("Yoğunluklu satıra katsayı", {**base, "factors": [{"from": 0.0, "to": 100.0, "cut": 1.2,
                                                         "densities": {"bank": 1.8, "loose": 1.45, "compacted": 1.95}}]},
       rulefail("yoğunluk verilen satıra katsayı yazılmaz; katsayılar yoğunluklardan çıkar", "factors[0]"))
    no("Aralık dışı yoğunluk", {**base, "factors": [{"from": 0.0, "to": 100.0,
                                                    "densities": {"bank": 5.0, "loose": 1.45, "compacted": 1.95}}]},
       rulefail("yoğunluk 0,5 ile 4 t/m³ arası olur", "factors[0]"))
    no("Boş kaynak", {**base, "factors": [{"from": 0.0, "to": 100.0, "cut": 1.2, "source": " "}]},
       rulefail("katsayının kaynağı boş olmaz, en çok 200 karakter", "factors[0]"))
    no("Sıfır katsayı", {**base, "factors": [{"from": 0.0, "to": 100.0, "cut": 0.0}]},
       rulefail("katsayı 0'dan büyük, en çok 10 olur", "factors[0]"))
    no("On'dan büyük katsayı", {**base, "factors": [{"from": 0.0, "to": 100.0, "fill": 12.0}]},
       rulefail("katsayı 0'dan büyük, en çok 10 olur", "factors[0]"))
    no("Binen katsayı satırları", {**base, "factors": [{"from": 0.0, "to": 200.0, "cut": 1.2},
                                                      {"from": 150.0, "to": 300.0, "cut": 1.1}]},
       rulefail("katsayı satırları artan km'lerle, birbirine binmeden yazılır", "factors[1]"))
    no("Boş katsayı satırı", {**base, "factors": [{"from": 100.0, "to": 100.0, "cut": 1.2}]},
       rulefail("katsayı satırının sonu başından sonra olmalı", "factors[0]"))
    broken_corr = dict(ccmd.C1)
    broken_corr["regions"] = [{"from": 0.0, "to": 100.0, "template": "tk-1"}, {"from": 50.0, "to": 200.0, "template": "tk-1"}]
    no("Kurulamayan koridorun kübajı", base,
       failed("invalid_volume", "“Ana koridor” koridoru kurulamıyor: 1. ve 2. bölge kesişiyor; bölgeler en çok uç uca gelir.",
              "corridor"), setup(START, [broken_corr, ccmd.C2]))
    no("Kurulamayan yüzeyle yüzeyler arası", {**base, "method": "surfaces"},
       failed("invalid_volume", "“Ana koridor” koridorunun yüzeyi kurulamıyor; yüzeyler arası hacim hesaplanamaz.", "corridor"),
       setup(START, [{**ccmd.C1, "surface": "t-2"}, ccmd.C2]))
    no("Hücresiz ızgara", {**base, "method": "grid"},
       rulefail("ızgara yöntemi 0,01 ile 1000 m arası bir hücre boyu (cell) ister", "cell"))
    no("Sıfır hücreli ızgara", {**base, "method": "grid", "cell": 0.0},
       rulefail("ızgara yöntemi 0,01 ile 1000 m arası bir hücre boyu (cell) ister", "cell"))
    no("Ortalama alanda hücre olmaz", {**base, "cell": 2.0}, rulefail("hücre boyu yalnız ızgara yönteminin", "cell"))
    no("Izgarada sıyırma olmaz", {**base, "method": "grid", "cell": 2.0, "strip": strips},
       rulefail("sıyırma ve diş kazısı yalnız kesit yöntemleriyle (ortalama alan, prizmoidal) hesaplanır", "method"))
    no("Kurulamayan yüzeyle ızgara", {**base, "method": "grid", "cell": 2.0},
       failed("invalid_volume", "“Ana koridor” koridorunun yüzeyi kurulamıyor; ızgara hacmi hesaplanamaz.", "corridor"),
       setup(START, [{**ccmd.C1, "surface": "t-2"}, ccmd.C2]))
    no("Yüzeyler arasında sıyırma olmaz", {"operation": "set", "volume": "v-2", "strip": strips},
       rulefail("sıyırma ve diş kazısı yalnız kesit yöntemleriyle (ortalama alan, prizmoidal) hesaplanır", "method"))
    no("Binen sıyırma satırları", {**base, "strip": [{"from": 0.0, "to": 200.0, "depth": 0.3},
                                                    {"from": 100.0, "to": 300.0, "depth": 0.3}]},
       rulefail("sıyırma satırları artan km'lerle, birbirine binmeden yazılır", "strip[1]"))
    no("Çok kalın bitkisel toprak", {**base, "strip": [{"from": 0.0, "to": 200.0, "depth": 6.0}]},
       rulefail("bitkisel toprak kalınlığı 0'dan büyük, en çok 5 m olur", "strip[0]"))
    no("Sıfır eğimli diş kazısı", {**base, "bench": {"slope": 0.0, "height": 0.5}},
       rulefail("diş kazısının eğimi oranla 0'dan büyük, en çok 10 (%1000); basamak yüksekliği 0'dan büyük, en çok 10 m olur", "bench"))
    a1 = approved(V1)
    no("Onaylı kübaj değişmez", {"operation": "set", "volume": "v-1", "name": "Kübaj A"},
       failed("volume_approved", "“Ana kübaj” kübajı onaylı; değiştirmek ya da silmek için önce onayı kaldırın.", "volume"),
       setup([a1, V2]))
    no("Onaylı kübaj silinmez", {"operation": "remove", "volume": "Ana kübaj"},
       failed("volume_approved", "“Ana kübaj” kübajı onaylı; değiştirmek ya da silmek için önce onayı kaldırın.", "volume"),
       setup([a1, V2]))
    gone = revoked(a1, "2026-11-06")
    no("Onay geçmişi olan kübaj silinmez", {"operation": "remove", "volume": "v-1"},
       failed("volume_approved", "“Ana kübaj” kübajının 1 onaylı hâli geçmişte; onay geçmişi silinmez. Kübajı "
                                 "bırakıp yenisini yazın.", "volume"), setup([gone, V2]))
    used = setup()
    used["settings"]["road"]["hauls"] = [{"id": "h-1", "name": "Ana Brükner", "volume": "v-1", "revision": 1}]
    no("Brüknerin kullandığı kübaj silinmez", {"operation": "remove", "volume": "v-1"},
       failed("volume_in_use", "“Ana kübaj” kübajını şu Brüknerler kullanıyor: Ana Brükner; önce onları silin.", "volume"), used)
    no("Geçersiz beklenen sürüm", {"operation": "remove", "volume": "v-2", "expectedRevision": "on"}, BAD_REVISION)
    no("Eski sürüme göre hazırlanmış", {"operation": "remove", "volume": "v-2", "expectedRevision": "41"}, CONFLICT)
    # Docs/adr/0934: the curve correction, the average end area method only.
    ok("Kurp düzeltmesi açılır", {"operation": "set", "volume": "v-1", "curve": True},
       put(0, {**V1, "curve": True, "revision": 2}), "v-1")
    ok("Kurp düzeltmeli yeni kübaj", {**base, "curve": True}, START + [new("v-3", curve=True)], "v-3")
    no("Prizmoidalde kurp düzeltmesi yok", {**base, "method": "prismoidal", "curve": True},
       rulefail("kurp düzeltmesi yalnız ortalama alan yönteminde olur", "curve"))
    no("Yüzeyler arasında kurp düzeltmesi yok", {"operation": "set", "volume": "v-2", "curve": True},
       rulefail("kurp düzeltmesi yalnız ortalama alan yönteminde olur", "curve"))
    return file("road.volumes.edit", "Kübaj hesabını düzenle", setup(), cases)


# ── road.volumes.query ─────────────────────────────────────────────────────────────────────────────────────────────

RULE_WORDS = {"roadGround": "Yol–Zemin", "formationGround": "Formasyon–Zemin", "roadTopsoil": "Yol–Bitkisel Toprak",
              "formationTopsoil": "Formasyon–Bitkisel Toprak"}


# Docs/adr/1040: the methods' algorithms by name and version; the end area corrected on curves is its own.
ALGORITHMS = {"endArea": "kentos.end-area/1", "prismoidal": "kentos.prismoidal/1",
              "surfaces": "kentos.tin-overlay/1", "grid": "kentos.grid-midpoint/1"}


def algorithm_of(v, r):
    """Docs/adr/1040: the method's algorithm of `v` as its report `r` computed it; none without a row."""
    if not r.get("rows"):
        return None
    return "kentos.end-area-curved/1" if v["method"] == "endArea" and "curve" in r else ALGORITHMS[v["method"]]


def moved(then, now, algorithm_then, algorithm_now):
    """Docs/adr/1041: the sources that moved since an approval, kind by kind: each of the approval's against today's by
    its id (a template no longer named: no `now`; one named anew: no `then`), the surface by its digest, the algorithm
    by its version under its name; values as text."""
    out = []

    def pair(kind, a, b):
        bd = dict(b)
        for i, val in a:
            if bd.get(i) != val:
                out.append({"source": kind, "id": i, "then": val, **({"now": bd[i]} if i in bd else {})})
        ad = dict(a)
        out.extend({"source": kind, "id": i, "now": w} for i, w in b if i not in ad)

    def rev(r):
        return (r["id"], str(r["revision"]))
    pair("corridor", [rev(then["corridor"])], [rev(now["corridor"])])
    pair("alignment", [rev(then["alignment"])], [rev(now["alignment"])])
    pair("profile", [rev(then["profile"])], [rev(now["profile"])])
    pair("template", [rev(t) for t in then["templates"]], [rev(t) for t in now["templates"]])
    pair("superelevation", [rev(x) for x in [then.get("superelevation")] if x], [rev(x) for x in [now.get("superelevation")] if x])
    pair("surface", [(x["id"], x["digest"]) for x in [then["surface"]] if "digest" in x],
         [(x["id"], x["digest"]) for x in [now["surface"]] if "digest" in x])
    pair("algorithm", [tuple(t.split("/", 1)) for t in [algorithm_then] if t], [tuple(t.split("/", 1)) for t in [algorithm_now] if t])
    return out


def with_basis(v, r, road, doc=None):
    """Docs/adr/1037: what the volume measures. Its rule, or the default: the road's top against the ground, against
    the stripped ground where it strips; the lines by the rule's name; the sides by the method; the stations of its
    rows; the cut in place, the fill compacted; its method's algorithm (docs/adr/1040). Docs/adr/1040: what it is
    computed from, its corridor's chain as `road` has it now (scripts/fixtures/road_corridor_command_cases.py's)."""
    c = next(x for x in road["corridors"] if x["id"] == v["corridor"])
    r = {**r, "sources": ccmd.corridor_sources(c, road, doc)}
    if not r.get("rows"):
        return r
    rule = v.get("rule") or ("roadTopsoil" if v.get("strip") else "roadGround")
    algorithm = algorithm_of(v, r)
    basis = {"name": RULE_WORDS[rule], "given": v.get("rule") is not None, "version": "kentos.volume-rule/1",
             "top": "formation" if rule.startswith("formation") else "road",
             "bottom": "topsoil" if rule.endswith("Topsoil") else "ground",
             "sides": "daylights" if v["method"] in ("endArea", "prismoidal") else "corridor",
             "from": r["rows"][0]["from"], "to": r["rows"][-1]["to"], "cut": "inPlace", "fill": "compacted",
             "algorithm": algorithm}
    return {**r, "basis": basis}


def query_cases():
    cases = []

    def q(name, input_, volumes=START, corridors=CORRIDORS, op="execute"):
        one = input_.get("volume")
        road = road_of(volumes, corridors)
        if one is None:
            reports, warns = [], []
            for v in volumes:
                try:
                    r, w = compute(v, corridors)
                    reports.append(with_basis(v, r, road))
                    warns += w
                except Refused as e:
                    reports.append(broken(v, e.result["error"]["message"]))
            out = {"volumes": reports}
        else:
            v = next(x for x in volumes if x["id"] == one or x["name"].lower() == one.lower())
            r, warns = compute(v, corridors)
            out = {"volumes": [with_basis(v, r, road)]}
        result = completed(None, warns) if op == "validate" else completed(out, warns)
        default = volumes is START and corridors is CORRIDORS and ccmd.TEMPLATES == [scmd.TK1, scmd.TK2]
        cases.append(case(name, [step(op, input_, result, {**UNCHANGED, "road": road_of(volumes, corridors)})],
                          None if default else setup(volumes, corridors)))

    def no(name, input_, result, volumes=START, corridors=CORRIDORS, setup_=None):
        road = None if setup_ is not None else road_of(volumes, corridors)
        default = volumes is START and corridors is CORRIDORS
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road})],
                          setup_ or (None if default else setup(volumes, corridors))))

    def v(**kw):
        out = copy.deepcopy(V1)
        for k, val in kw.items():
            if val is None:
                out.pop(k, None)
            else:
                out[k] = val
        return out

    q("Bütün kübajlar; eskiyen koridor uyarılır", {})
    q("Bir kübaj adıyla", {"volume": "ANA kübaj"})
    q("Yüzeyler arası kübaj", {"volume": "v-2"})
    q("Prizmoidal", {"volume": "v-1"}, [v(method="prismoidal"), V2])
    q("Ana koridorda yüzeyler arası", {"volume": "v-1"}, [v(method="surfaces"), V2])
    # Docs/adr/0974: the grid at 2 m and 1 m against the surfaces' overlay on the same corridor.
    q("Ana koridorda ızgara, 2 m hücre", {"volume": "v-1"}, [v(method="grid", cell=2.0), V2])
    q("Ana koridorda ızgara, 1 m hücre", {"volume": "v-1"}, [v(method="grid", cell=1.0), V2])
    q("Katsayısız: düzeltilmiş ham", {"volume": "v-1"}, [v(factors=None), V2])
    q("Katsayı yalnız bir aralıkta", {"volume": "v-1"}, [v(factors=[{"from": 100.0, "to": 200.0, "cut": 1.3, "fill": 0.9}]), V2])
    q("Son katsayı satırının sonu dahil", {"volume": "v-1"}, [v(factors=[{"from": 0.0, "to": 600.0, "cut": 1.1, "fill": 1.05}]), V2])
    c_gap = {**ccmd.C1, "regions": [{"from": 0.0, "to": 150.0, "template": "tk-1"}, {"from": 250.0, "to": 400.0, "template": "tk-2"}]}
    q("Koridorun boşluğu hacimsiz", {"volume": "v-1"}, START, [c_gap, ccmd.C2])
    c_narrow = {**ccmd.C1, "left": 6.0, "right": 6.0}
    q("Dar şerit: açık yanlarda da kesit alanı", {"volume": "v-1"}, START, [c_narrow, ccmd.C2])
    c_out = {**ccmd.C1, "profile": "b-3", "regions": [{"from": 50.0, "to": 450.0, "template": "tk-1"}]}
    q("Boykesitin dışı hacimsiz", {"volume": "v-1"}, START, [c_out, ccmd.C2])
    q("Boykesitin dışı, yüzeyler arası", {"volume": "v-1"}, [v(method="surfaces"), V2], [c_out, ccmd.C2])
    c_wide = {**ccmd.C1, "left": 120.0, "right": 120.0, "regions": [{"from": 0.0, "to": 200.0, "template": "tk-1"}]}
    q("Arazinin örtmediği tasarım", {"volume": "v-1"}, [v(method="surfaces"), V2], [c_wide, ccmd.C2])
    q("Devere bağlı koridor, prizmoidal", {"volume": "v-2"}, [V1, {**V2, "method": "prismoidal"}])
    strips = [{"from": 0.0, "to": 300.0, "depth": 0.3}, {"from": 300.0, "to": 600.0, "depth": 0.2}]
    q("Sıyırma: bitkisel toprak ve indirilmiş zemine göre kübaj", {"volume": "v-1"}, [v(strip=strips), V2])
    q("Diş kazısı", {"volume": "v-1"}, [v(bench={"slope": 3.0, "height": 0.5}), V2])
    q("Prizmoidal, sıyırma ve diş kazısı", {"volume": "v-1"},
      [v(method="prismoidal", strip=strips[:1], bench={"slope": 2.0, "height": 0.6}), V2])
    q("Sıyırma yalnız bir aralıkta", {"volume": "v-1"}, [v(strip=[{"from": 150.0, "to": 250.0, "depth": 0.25}]), V2])
    # Docs/adr/0960: the second region's slopes ease from the first's over 40 m; the middle sections and the worked
    # sections are taken as the corridor eases them.
    c_eased = {**ccmd.C1, "regions": [ccmd.C1["regions"][0], {**ccmd.C1["regions"][1], "transition": 40.0}]}
    q("Şev geçişli koridor", {"volume": "v-1"}, START, [c_eased, ccmd.C2])
    q("Şev geçişli koridor, prizmoidal", {"volume": "v-1"}, [v(method="prismoidal"), V2], [c_eased, ccmd.C2])
    q("Şev geçişli koridor, sıyırma ve diş kazısı", {"volume": "v-1"},
      [v(strip=[{"from": 0.0, "to": 600.0, "depth": 0.3}], bench={"slope": 3.0, "height": 0.5}), V2], [c_eased, ccmd.C2])
    q("Dik eşikte diş kazısı yok", {"volume": "v-1"}, [v(bench={"slope": 900.0, "height": 0.5}), V2])
    q("Devere bağlı koridorda sıyırma", {"volume": "v-2"}, [V1, {**V2, "method": "endArea", "strip": strips}])
    q("Onaylı ve değişmemiş: uyarı yok", {"volume": "v-1"}, [approved(V1, note="Uygulama projesi"), V2])
    c_dense = {**ccmd.C1, "tangent": 20.0}
    q("Onaydan sonra koridor sıklaştı: fark", {"volume": "v-1"}, [approved(V1), V2], [c_dense, ccmd.C2])
    c_short = {**ccmd.C1, "regions": [{"from": 0.0, "to": 300.0, "template": "tk-1"}]}
    q("Onaydan sonra bölge kısaldı: kalkan aralıklar", {"volume": "v-1"}, [approved(V1), V2], [c_short, ccmd.C2])
    # Docs/adr/1041: an approval that keeps its sources says which moved since: the corridor written again (its
    # revision up, the same geometry: the figures the same); the corridor made denser and written again (both); the
    # ground the approval read (the drawing before its first ground point) against today's; an older algorithm.
    signed = approved(V1, signed=True)
    q("Onaydan sonra koridor yeniden yazıldı: kaynak değişti, rakam aynı", {"volume": "v-1"}, [signed, V2],
      [{**ccmd.C1, "revision": ccmd.C1.get("revision", 0) + 1}, ccmd.C2])
    q("Onaydan sonra koridor sıklaştı: kaynak ve rakam değişti", {"volume": "v-1"}, [signed, V2],
      [{**c_dense, "revision": c_dense.get("revision", 0) + 1}, ccmd.C2])
    doc = setup([signed, V2])
    before = {**doc, "entities": doc["entities"][1:], "uids": doc["uids"][1:]}
    ground = copy.deepcopy(signed)
    ground["approved"]["sources"]["surface"]["digest"] = pcmd.surface_source(doc["settings"]["road"], "t-1", before)["digest"]
    q("Onaydan sonra arazi değişti: özeti", {"volume": "v-1"}, [ground, V2])
    older = copy.deepcopy(signed)
    older["approved"]["algorithm"] = "kentos.end-area/0"
    q("Onaylayan algoritmanın eski sürümü", {"volume": "v-1"}, [older, V2])
    # Rules and pavement layers (docs/adr/0975 §2), on templates with a pavement.
    with paved_templates():
        q("Üstyapılı tip kesitler: tabaka hacimleri, Yol–Zemin", {"volume": "v-1"})
        q("Formasyon–Zemin", {"volume": "v-1"}, [v(rule="formationGround"), V2])
        q("Formasyon–Zemin, prizmoidal", {"volume": "v-1"}, [v(rule="formationGround", method="prismoidal"), V2])
        q("Formasyon–Bitkisel Toprak", {"volume": "v-1"}, [v(rule="formationTopsoil", strip=strips), V2])
        q("Yol–Bitkisel Toprak açıkça", {"volume": "v-1"}, [v(rule="roadTopsoil", strip=strips), V2])
        q("Yol–Zemin: sıyırma ayrı kalem, kübaj doğal zemine", {"volume": "v-1"}, [v(rule="roadGround", strip=strips), V2])
        q("Devere bağlı koridorda Formasyon–Zemin", {"volume": "v-2"}, [V1, {**V2, "method": "endArea", "rule": "formationGround"}])
    with paved_templates(flat_edge=True):
        q("Banketten yatık kenar: formasyon kurulmaz, hacimsiz, uyarı", {"volume": "v-1"}, [v(rule="formationGround"), V2])
        q("Banketten yatık kenar, Yol–Zemin: tabakası yok, hacmi var", {"volume": "v-1"})
    q("Plan cevabı verir", {"volume": "v-1"}, op="plan")
    q("Doğrulama uyarıları verir", {"volume": "v-2"}, op="validate")
    q("Kübaj yok: boş liste", {}, [])
    broken_corr = {**ccmd.C1, "regions": [{"from": 0.0, "to": 100.0, "template": "tk-1"},
                                          {"from": 50.0, "to": 200.0, "template": "tk-1"}]}
    q("Hesaplanamayan kübaj raporda nedeniyle", {}, START, [broken_corr, ccmd.C2])

    no("Yol projesi değil", {}, NOT_ROAD, setup_=setup(work="map"))
    no("Olmayan kübaj", {"volume": "yok"}, failed("unknown_volume", "“yok” kimlikli ya da adlı kübaj hesabı projede yok.", "volume"))
    no("Hesaplanamayan kübajın sorusu", {"volume": "v-1"},
       failed("invalid_volume", "“Ana koridor” koridoru kurulamıyor: 1. ve 2. bölge kesişiyor; bölgeler en çok uç uca gelir.",
              "corridor"), START, [broken_corr, ccmd.C2])
    no("Kurulamayan yüzeyle yüzeyler arası", {"volume": "v-2"},
       failed("invalid_volume", "“Yan koridor” koridorunun yüzeyi kurulamıyor; yüzeyler arası hacim hesaplanamaz.", "corridor"),
       START, [ccmd.C1, {**ccmd.C2, "surface": "t-2"}])
    # Docs/adr/0934: the curve correction on the main corridor's curve; with the topsoil stripped; the factors apply.
    q("Kurp düzeltmesi: momentlerle etkin alan", {"volume": "v-1"}, [{**V1, "curve": True}, V2])
    q("Kurp düzeltmesi, sıyırmayla", {"volume": "v-1"},
      [{**V1, "curve": True, "strip": [{"from": 0.0, "to": 600.0, "depth": 0.3}], "rule": "roadTopsoil"}, V2])
    q("Kurp düzeltmesi, diş kazısıyla", {"volume": "v-1"}, [{**V1, "curve": True, "bench": {"slope": 12.0, "height": 0.5}}, V2])
    # Docs/adr/1040: the ground accepted from today's drawing says the same digest twice; accepted before a point was
    # added (the drawing without its first ground point), it says the one it was accepted from beside today's.
    doc = setup()
    assert doc["entities"][0]["layerId"] == "zemin" and doc["entities"][0].get("z") is not None
    before = {**doc, "entities": doc["entities"][1:], "uids": doc["uids"][1:]}
    for name_, of in (("Kabul edilmiş arazinin özeti", doc), ("Kabulden sonra değişen arazinin özeti", before)):
        accepted = copy.deepcopy(doc)
        accepted["settings"]["road"]["surfaces"][0]["built"] = pcmd.surface_source(
            accepted["settings"]["road"], "t-1", of)["digest"]
        road = accepted["settings"]["road"]
        r, warns = compute(V1)
        out = {"volumes": [with_basis(V1, r, road)]}
        cases.append(case(name_, [step("execute", {"volume": "v-1"}, completed(out, warns), {**UNCHANGED, "road": road})],
                          accepted))
    return file("road.volumes.query", "Kübajı sorgula", setup(), cases)


# ── road.volumes.approve ───────────────────────────────────────────────────────────────────────────────────────────

def approve_cases():
    cases = []

    def loose(volumes, corridors):
        """The road settings with each approval written as "$any": its figures are the volume's, which the output
        compares within the step's tolerance (a sum's last bit is the core's)."""
        road = road_of(volumes, corridors)
        figures = ("cut", "fill", "factoredCut", "factoredFill", "strip", "bench", "rows")
        for v in road.get("volumes", []):
            for a in ([v["approved"]] if "approved" in v else []) + v.get("history", []):
                for k in figures:
                    if k in a:
                        a[k] = "$any"
        return road

    def ok(name, input_, after, target, start=START, corridors=CORRIDORS, op="execute", undo=False):
        writes = op == "execute" and after != start
        out = {"volumes": listed(after), "revision": "$current",
               "volume": report(next(v for v in after if v["id"] == target), corridors)}
        result = completed(None) if op == "validate" else completed(out)
        default = start is START and corridors is CORRIDORS
        expect = {**STEPPED, "road": loose(after, corridors)} if writes else {**UNCHANGED, "road": loose(start, corridors)}
        steps = [step(op, input_, result, expect)]
        if undo:
            steps.append({"op": "undo", "returns": "Kübaj onayı", "expect": {"road": loose(start, corridors), "canRedo": True}})
        cases.append(case(name, steps, None if default else setup(start, corridors)))

    def no(name, input_, result, start=START, corridors=CORRIDORS, setup_=None):
        default = start is START and corridors is CORRIDORS
        road = setup_["settings"].get("road") if setup_ is not None else road_of(start, corridors)
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road})],
                          setup_ or (None if default else setup(start, corridors))))

    day = "2026-11-03"
    ok("Kübaj onaylanır", {"volume": "v-1", "at": day}, [approved(V1, day, signed=True), V2], "v-1")
    ok("Notla, adıyla", {"volume": "ANA kübaj", "at": day, "note": "Uygulama projesi"},
       [approved(V1, day, "Uygulama projesi", signed=True), V2], "v-1")
    ok("Yüzeyler arası kübaj onaylanır", {"volume": "v-2", "at": "2026-10-30"}, [V1, approved(V2, "2026-10-30", signed=True)], "v-2")
    vs = {**V1, "strip": [{"from": 0.0, "to": 600.0, "depth": 0.3}], "bench": {"slope": 3.0, "height": 0.5}}
    ok("Sıyırma ve diş kazısıyla onay", {"volume": "v-1", "at": day}, [approved(vs, day, signed=True), V2], "v-1", start=[vs, V2])
    a1 = approved(V1, day)
    ok("Onay kaldırılır, geçmişe yazılır", {"volume": "v-1", "revoke": True}, [revoked(a1), V2], "v-1", start=[a1, V2])
    ok("Kaldırma günü ve nedeniyle", {"volume": "v-1", "revoke": True, "at": "2026-11-06", "note": "Zemin raporu değişti"},
       [revoked(a1, "2026-11-06", "Zemin raporu değişti"), V2], "v-1", start=[a1, V2])
    ok("Yeniden onay eskisinin yerine geçer, eskisi geçmişte", {"volume": "v-1", "at": "2026-11-04"},
       [approved(a1, "2026-11-04", signed=True), V2], "v-1", start=[a1, V2])
    r1 = revoked(a1, "2026-11-06")
    ok("Kaldırılmış onaydan sonra ikinci onay", {"volume": "v-1", "at": "2026-11-07", "note": "2. hakediş"},
       [approved(r1, "2026-11-07", "2. hakediş", signed=True), V2], "v-1", start=[r1, V2])
    a3 = approved(approved(a1, "2026-11-04"), "2026-11-05")
    ok("Üçüncü onay: geçmiş sırayla", {"volume": "v-1", "at": "2026-11-08"}, [approved(a3, "2026-11-08", signed=True), V2], "v-1",
       start=[a3, V2])
    legacy = {**a1, "approved": {k: val for k, val in a1["approved"].items() if k != "number"}}
    ok("Numarasız eski onayın yerine gelen ikinci olur", {"volume": "v-1", "at": "2026-11-04"},
       [approved(legacy, "2026-11-04", signed=True), V2], "v-1", start=[legacy, V2])
    ok("Onay tek geri alma adımı", {"volume": "v-1", "at": day}, [approved(V1, day, signed=True), V2], "v-1", undo=True)
    ok("Onaylı kübajın kaynağı değişince yeni onay farkı sıfırlar", {"volume": "v-1", "at": "2026-11-05"},
       [approved(a1, "2026-11-05", corridors=[{**ccmd.C1, "tangent": 20.0}, ccmd.C2], signed=True), V2], "v-1",
       start=[a1, V2], corridors=[{**ccmd.C1, "tangent": 20.0}, ccmd.C2])
    a2 = approved(V2, "2026-10-30")
    ok("Yüzeyler arası kübajın onayı kaldırılır", {"volume": "Yan kübaj", "revoke": True}, [V1, revoked(a2)], "v-2",
       start=[V1, a2])
    ok("Plan yazmaz", {"volume": "v-1", "at": day}, [approved(V1, day, signed=True), V2], "v-1", op="plan")
    ok("Doğrulama yazmaz", {"volume": "v-1", "at": day}, [approved(V1, day, signed=True), V2], "v-1", op="validate")

    no("Yol projesi değil", {"volume": "v-1", "at": day}, NOT_ROAD, setup_=setup(work="map"))
    no("Olmayan kübaj", {"volume": "yok", "at": day},
       failed("unknown_volume", "“yok” kimlikli ya da adlı kübaj hesabı projede yok.", "volume"))
    no("Onaylı olmayanın onayı kaldırılmaz", {"volume": "v-1", "revoke": True},
       failed("volume_not_approved", "“Ana kübaj” kübajı onaylı değil; kaldırılacak onay yok.", "volume"))
    no("Günsüz onay", {"volume": "v-1"}, failed("invalid_volume", "Onay için günü (at, YYYY-AA-GG) verin.", "at"))
    no("Bozuk gün", {"volume": "v-1", "at": "3 Kasım 2026"},
       failed("invalid_volume", "Kübaj onayı kurallarına uymuyor: onay günü YYYY-AA-GG biçiminde olmalı.", "approved"))
    no("Uzun not", {"volume": "v-1", "at": day, "note": "x" * 501},
       failed("invalid_volume", "Kübaj onayı kurallarına uymuyor: onay notu en çok 500 karakter olur.", "approved"))
    broken_corr = {**ccmd.C1, "regions": [{"from": 0.0, "to": 100.0, "template": "tk-1"},
                                          {"from": 50.0, "to": 200.0, "template": "tk-1"}]}
    no("Hesaplanamayan kübaj onaylanmaz", {"volume": "v-1", "at": day},
       failed("invalid_volume", "“Ana koridor” koridoru kurulamıyor: 1. ve 2. bölge kesişiyor; bölgeler en çok uç uca gelir.",
              "corridor"), START, [broken_corr, ccmd.C2])
    no("Geçersiz beklenen sürüm", {"volume": "v-1", "at": day, "expectedRevision": "on"}, BAD_REVISION)
    no("Eski sürüme göre hazırlanmış", {"volume": "v-1", "at": day, "expectedRevision": "41"}, CONFLICT)
    return file("road.volumes.approve", "Kübajı onayla", setup(), cases)


def main():
    files = {"road.volumes.edit.json": edit_cases(), "road.volumes.query.json": query_cases(),
             "road.volumes.approve.json": approve_cases()}
    check = "--check" in sys.argv[1:]
    bad = []
    for name, data in files.items():
        data = road_grades.fixture(data)
        text = json.dumps(xyz_wire.wire(data), ensure_ascii=False, indent=1) + "\n"
        path = OUT / name
        if check:
            if not path.exists() or path.read_text() != text:
                bad.append(name)
        else:
            path.write_text(text)
            print(f"written {path} ({len(data['cases'])} cases)")
    if bad:
        sys.exit(f"not current: {', '.join(bad)}")
    if check:
        print("road volume cases are current")


if __name__ == "__main__":
    main()
