#!/usr/bin/env python3
"""Writes fixtures/commands/v1/road.profiles.{create,edit,query}.json: the shared cases of KentOS Yol's vertical
alignment commands (plan/road.md Y4, docs/adr/0902), their expectations built here without KentOS code: the alignment
is scripts/fixtures/road_alignment_cases.py's (mpmath at 40 digits), the vertical alignment
scripts/fixtures/road_vertical_cases.py's (exact fractions, circles in mpmath), the surface Shewchuk's Triangle's and
the terrain profile's crossings scripts/fixtures/road_profile_cases.py's (a 5 cm walk refined by bisection at 40
digits). The desktop (crates/native/application/tests/all/fixtures.rs) and Python (python/tests/test_command_cases.py)
run them.

    uv run --no-project --python 3.11 --with triangle --with numpy --with mpmath --with pyproj \\
        python3 scripts/fixtures/road_profile_command_cases.py
    ... --check   # compares the files with the ones on disk
"""

import copy
import json
import crmath as math  # correctly rounded: the same digits on every system (docs/adr/9303)
import random
import sys
from pathlib import Path

import mpmath as mp

sys.path.insert(0, str(Path(__file__).resolve().parent))
import road_alignment_cases as aref  # noqa: E402
import road_alignment_command_cases as acmd  # noqa: E402
import road_profile_cases as pref  # noqa: E402
import road_grades  # noqa: E402  (docs/adr/0977: grades written as KentOS holds them)
import road_surface_cases as tri  # noqa: E402
import road_vertical_cases as vref  # noqa: E402
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
ALGORITHM = "kentos.profile/1"
W = 1e-6
STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}

completed, failed, step = acmd.completed, acmd.failed, acmd.step
UNCHANGED, STEPPED, CONFLICT, BAD_REVISION = acmd.UNCHANGED, acmd.STEPPED, acmd.CONFLICT, acmd.BAD_REVISION
NOT_ROAD = failed("not_a_road_project", "Boykesit yalnız yol projesinde (KentOS Yol) olur; bu çizim yol projesi değil.")


def U(n):
    return f"0192f5a0-7c3e-7d4a-9b1e-{n:012x}"


def node(id_, name):
    return {"id": id_, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": dict(STYLE), "children": []}


# ── The drawing: 120 points with heights on `zemin` (road_profile_cases.py's second case), none on `bos` ─────────────

def points():
    rng = random.Random(2)
    out = []
    for _ in range(120):
        x = round(rng.random() * 600, 3)
        y = round(rng.random() * 400, 3)
        z = round(100 + 0.02 * x + 0.01 * y + 4 * math.sin(x / 37) + rng.random(), 3)
        out.append((x, y, z))
    return out


POINTS = points()
TIN = pref.Tin([(x, y) for x, y, _ in POINTS], [z for _, _, z in POINTS], tri.triangulate([(x, y) for x, y, _ in POINTS], []))
LAYERS = [node("0", "0"), node("zemin", "Zemin"), node("bos", "Boş")]
ENTITIES = [{"kind": "point", "id": i + 1, "layerId": "zemin", "attrs": {}, "p": {"x": x, "y": y}, "z": z}
            for i, (x, y, z) in enumerate(POINTS)]
UIDS = [U(i + 1) for i in range(len(ENTITIES))]

SURFACES = [{"id": "t-1", "name": "Mevcut zemin", "points": {"layers": ["zemin"]}},
            {"id": "t-2", "name": "Kurulamaz", "points": {"layers": ["bos"]}}]
P = aref.pi
MAIN_PIS = [acmd.pi("a", 20, 50), acmd.pi("p1", 300, 60, 150, 40, 40), acmd.pi("b", 560, 360)]
SIDE_PIS = [acmd.pi("a", 30, 380), acmd.pi("b", 580, 20)]
ALIGNMENTS = [{"id": "g-1", "name": "Ana aks", "revision": 1, "pis": MAIN_PIS, "stationing": {"start": 1000.0}},
              {"id": "g-2", "name": "Yan aks", "revision": 3, "pis": SIDE_PIS},
              {"id": "g-3", "name": "Sağ kenar", "revision": 1, "offsetOf": {"alignment": "g-1", "offset": 5.0}}]



def surface_source(road, sid, doc=None):
    """Docs/adr/1040: terrain surface `sid` of `road` as a road answer names it: its id, the digest of what it is made
    of now and the digest it was last accepted from. The digest is scripts/fixtures/road_terrain_command_cases.py's
    over the drawing's points with an elevation on its points layers (and their sublayers) or named by uid, in the
    drawing's order; `doc` is the drawing (none: this file's). None where `road` has no such surface; a surface made of
    anything but points is not this helper's."""
    import road_terrain_command_cases as tcmd  # noqa: PLC0415 (the terrain reference's digest)
    s = next((x for x in (road or {}).get("surfaces", []) if x["id"] == sid), None)
    if s is None:
        return {"id": sid}
    assert set(s) <= {"id", "name", "points", "built", "tolerance", "maxEdge"}, s
    assert set(s.get("points", {})) <= {"layers", "uids"}, s
    tree = doc["layers"] if doc else LAYERS
    entities = doc["entities"] if doc else ENTITIES
    uids = doc["uids"] if doc else UIDS
    layers = set()

    def under(nodes, inside):
        for n in nodes:
            hit = inside or n["id"] in s["points"].get("layers", [])
            if hit:
                layers.add(n["id"])
            under(n.get("children", []), hit)
    under(tree, False)
    named = set(s["points"].get("uids", []))
    points = [(e["p"]["x"], e["p"]["y"], e["z"], u) for e, u in zip(entities, uids)
              if (u in named or e["layerId"] in layers) and e["kind"] == "point" and e.get("z") is not None]
    out = {"id": sid, "digest": tcmd.digest({"points": points, "breaklines": [], "voids": [], "boundary": None,
                                             "tolerance": s.get("tolerance"), "maxEdge": s.get("maxEdge")})}
    if s.get("built"):
        out["built"] = s["built"]
    return out

def pv(id_, s, z, **curve):
    out = {"id": id_, "station": float(s), "elevation": float(z)}
    out.update({k: float(v) for k, v in curve.items()})
    return out


MAIN_PVIS = [pv("a", 0, 102), pv("v1", 170, 101.5, length=80), pv("v2", 340, 111, radius=1200),
             pv("v3", 520, 106, lengthIn=50, lengthOut=35), pv("b", 669, 113)]
MAIN = {"id": "b-1", "name": "Proje kotu", "alignment": "g-1", "alignmentRevision": 1, "revision": 1,
        "pvis": MAIN_PVIS, "surface": "t-1"}
SIDE = {"id": "b-2", "name": "Yan kot", "alignment": "g-2", "alignmentRevision": 2, "revision": 4,
        "pvis": [pv("a", 0, 110), pv("v1", 300, 104, length=120), pv("b", 650, 112)], "surface": "t-1"}
PART = {"id": "b-3", "name": "Kısmi kot", "alignment": "g-1", "alignmentRevision": 1, "revision": 1,
        "pvis": [pv("a", 100, 104), pv("b", 400, 110)]}


def setup(profiles=(), work="road", surfaces=SURFACES, layers=None, supers=None):
    settings = {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                "plotScale": 1000.0, "workspace": "cad", "cadWork": work, "drawingFont": "barlow"}
    if work == "road":
        settings["road"] = road_of(list(profiles), surfaces, supers)
    return {"format": "kentos.document", "version": 2, "name": "Yol boykesitleri", "settings": settings,
            "origin": {"x": 0.0, "y": 0.0}, "layers": copy.deepcopy(layers or LAYERS), "activeLayer": "0",
            "entities": copy.deepcopy(ENTITIES), "uids": list(UIDS), "styles": {"items": [], "categories": []}}


def road_of(profiles, surfaces=SURFACES, supers=None):
    if profiles is None:
        return None
    out = {"surfaces": copy.deepcopy(surfaces), "alignments": copy.deepcopy(ALIGNMENTS)}
    if profiles:
        out["profiles"] = copy.deepcopy(profiles)
    if supers:
        out["superelevations"] = copy.deepcopy(supers)
    return out


# Docs/adr/0980: a superelevation schedule by rows on the main alignment, for KGM's Dever band (percent, as this
# reference writes slopes; the fixture's writer turns them into grades).
DEVER = {"id": "d-1", "name": "Ana dever", "alignment": "g-1", "alignmentRevision": 1, "revision": 1,
         "normalLeft": -2.5, "normalRight": -2.5,
         "method": {"method": "stations", "rows": [{"station": 150.0, "left": -2.5, "right": -2.5},
                                                   {"station": 200.0, "left": -6.0, "right": 6.0},
                                                   {"station": 300.0, "left": -6.0, "right": 6.0},
                                                   {"station": 350.0, "left": -2.5, "right": -2.5}]}}


# ── The geometry, by the references ───────────────────────────────────────────────────────────────────────────────

ALIGNED = {a["id"]: acmd.build(ALIGNMENTS, a) for a in ALIGNMENTS if "offsetOf" not in a}
REV = {a["id"]: a["revision"] for a in ALIGNMENTS}


def to_vref(pvis):
    out = []
    for p in pvis:
        c = None
        if p.get("radius"):
            c = vref.circ(p["radius"])
        elif p.get("length"):
            c = vref.par(p["length"])
        elif p.get("lengthIn") or p.get("lengthOut"):
            c = vref.asym(p.get("lengthIn", 0), p.get("lengthOut", 0))
        out.append(vref.pvi(p["id"], p["station"], p["elevation"], c))
    return out


def solve(d):
    return vref.solve(to_vref(d["pvis"]))


def curve_radius(p, g_in, g_out):
    """Docs/adr/0961: the vertical curve's least radius H. A parabola z = g·t + Δg·t²/(2L) has z'' = Δg/L: H = L/|Δg|.
    An asymmetric one's halves meet at the PVI with the grade (g_in·l1 + g_out·l2)/L, so z'' is Δg·l2/(l1·L) on the
    first and Δg·l1/(l2·L) on the second: H = L/|Δg|·min(l1/l2, l2/l1). A circle's is its radius."""
    dg = abs(g_out - g_in)
    if dg == 0:
        return None
    if p.get("radius"):
        return float(p["radius"])
    if p.get("length"):
        return p["length"] / dg
    if not (p.get("lengthIn") and p.get("lengthOut")):
        return None  # a kink without a curve
    l1, l2 = p["lengthIn"], p["lengthOut"]
    return (l1 + l2) / dg * min(l1 / l2, l2 / l1)


_PIECES = {}


def _pieces(d):
    """The profile's pieces between its PVIs and its curves' ends, each with its length in space ∫ √(1 + z′²) ds by
    mpmath's tanh–sinh quadrature over the reference's own grades — not the closed forms KentOS uses (docs/adr/0968)."""
    key = json.dumps(d["pvis"], sort_keys=True)
    if key in _PIECES:
        return _PIECES[key]
    curves, _, S, G = solve(d)
    cuts = sorted({vref.mpf(x) for x in S} | {vref.mpf(c[0]) for c in curves.values()} | {vref.mpf(c[1]) for c in curves.values()})

    def grade(q):
        for b_, e_, ev, _, _ in curves.values():
            if vref.mpf(b_) <= q <= vref.mpf(e_):
                return ev(q)[1]
        i = next(i for i in range(len(S) - 1) if vref.mpf(S[i]) <= q <= vref.mpf(S[i + 1]))
        return vref.mpf(G[i])

    f = lambda q: mp.sqrt(1 + grade(q) ** 2)
    out = (cuts, f, [mp.quad(f, [a_, b_]) for a_, b_ in zip(cuts, cuts[1:])])
    _PIECES[key] = out
    return out


def length3d_to(d, s):
    """The red line's length in space from the first PVI to `s`; none off the profile."""
    cuts, f, whole = _pieces(d)
    s = mp.mpf(s)
    if s < cuts[0] or s > cuts[-1]:
        return None
    total = mp.mpf(0)
    for (a_, b_), w in zip(zip(cuts, cuts[1:]), whole):
        if s >= b_:
            total += w
        elif s > a_:
            total += mp.quad(f, [a_, s])
    return float(total)


def report(d):
    b = ALIGNED[d["alignment"]]
    pvis = d["pvis"]
    curves, _, _, _ = solve(d)
    rows = vref.report(to_vref(pvis), curves)
    out_curves = []
    for r in rows:
        p = next(x for x in pvis if x["id"] == r["pvi"])
        kind = "circle" if p.get("radius") else ("parabola" if p.get("length") else "asymmetric")
        c = {"pvi": r["pvi"], "kind": kind, "gIn": r["gIn"], "gOut": r["gOut"], "start": r["start"], "end": r["end"],
             "length": r["end"][0] - r["start"][0], "a": r["a"], "k": r["k"], "crest": r["crest"]}
        h = curve_radius(p, r["gIn"], r["gOut"])
        if h is not None:
            c["curveRadius"] = h
        if kind == "circle":
            c["radius"] = p["radius"]
        if r["extreme"] is not None:
            c["extreme"] = r["extreme"]
        out_curves.append(c)
    now = REV[d["alignment"]]
    first, last = pvis[0]["station"], pvis[-1]["station"]
    out = {"id": d["id"], "name": d["name"], "revision": d.get("revision", 0), "alignment": d["alignment"],
           "alignmentRevision": d.get("alignmentRevision", 0), "alignmentNow": now,
           "stale": now != d.get("alignmentRevision", 0),
           "stations": [first, last], "kms": [float(aref.km_of(b.regions, first)), float(aref.km_of(b.regions, last))],
           "length3d": length3d_to(d, last),
           "grades": [{"between": [a["id"], c["id"]], "stations": [a["station"], c["station"]],
                       "grade": (c["elevation"] - a["elevation"]) / (c["station"] - a["station"])}
                      for a, c in zip(pvis, pvis[1:])],
           "curves": out_curves, "algorithm": ALGORITHM}
    if d.get("surface"):
        out["surface"] = d["surface"]
    return out


def listed(profiles):
    return [{"id": p["id"], "name": p["name"], "alignment": p["alignment"], "revision": p.get("revision", 0),
             "stale": REV[p["alignment"]] != p.get("alignmentRevision", 0)} for p in profiles]


def written(profiles, target):
    out = {"profiles": listed(profiles), "revision": "$current"}
    if target:
        out["profile"] = report(next(p for p in profiles if p["id"] == target))
    return out


def black_at(b, s):
    x, y = pref.point_at(b.els, mp.mpf(s))
    return TIN.height(float(x), float(y))


def at(d, s, surface=True):
    b = ALIGNED[d["alignment"]]
    km = aref.km_of(b.regions, mp.mpf(s))
    _, ev, _, _ = solve(d)
    red = ev(s)
    out = {"station": float(s), "km": float(km), "kmText": acmd.km_text(km)}
    if red is not None:
        out["red"], out["grade"] = red[0], red[1]
        # Docs/adr/0966: the rate of change of grade z″ and the plane curve's radius (1 + z′²)^{3/2}/|z″|.
        out["rate"] = red[2]
        if red[2] != 0:
            out["radius"] = (1 + red[1] ** 2) ** 1.5 / abs(red[2])
        out["along3d"] = length3d_to(d, s)
    black = black_at(b, s) if surface and d.get("surface") == "t-1" else None
    if black is not None:
        out["black"] = black
    if red is not None and black is not None:
        out["difference"] = red[0] - black
    return out


def ticks(b, step_):
    out = []
    for i, r in enumerate(b.regions):
        ka, kb = r[1], r[1] + r[2] * (r[3] - r[0])
        k = mp.ceil(min(ka, kb) / step_) * step_
        here = []
        while k <= max(ka, kb) + mp.mpf("1e-9"):
            s = r[0] + r[2] * (k - r[1])
            last = i == len(b.regions) - 1
            if s >= r[0] - mp.mpf("1e-9") and (s < r[3] - mp.mpf("1e-9") or (last and s <= r[3] + mp.mpf("1e-9"))):
                here.append(min(max(s, r[0]), r[3]))
            k += step_
        out += [float(s) for s in sorted(here)]
    return out


def ground(alignment):
    """The terrain profile's points: crossings (their edge's height), the elements' ends and the alignment's ends (the
    surface's height there); each says whether the stretch before it is off the surface."""
    b = ALIGNED[alignment]
    cross = pref.profile(TIN, b.els, b.length)
    marks = [(0.0, None)] + [(float(e.station), None) for e in b.els[1:]] + [(float(b.length), None)]
    allp = sorted(marks + [(s, z) for s, z in cross], key=lambda t: t[0])
    kept = []
    for s, z in allp:
        if kept and s - kept[-1][0] < 1e-9:
            if kept[-1][1] is None:
                kept[-1] = (kept[-1][0], z)
            continue
        kept.append((s, z))
    out = []
    for i, (s, z) in enumerate(kept):
        if i == 0:
            gap = False
        else:
            mid = (kept[i - 1][0] + s) / 2
            gap = black_at(b, mid) is None
        crossing = z is not None
        zz = z if z is not None else black_at(b, s)
        row = {"station": s, "gap": gap, "crossing": crossing}
        if zz is not None:
            row["z"] = zz
        out.append(row)
    return out


def fmt(v):
    return str(int(v)) if float(v).is_integer() else repr(float(v))


def rule(words, path=None):
    return failed("invalid_road_profile", f"Boykesit kurallarına uymuyor: {words}.", path)


def vertical_refusal(d):
    pvis = d["pvis"]
    idx = {p["id"]: i for i, p in enumerate(pvis)}
    try:
        solve(d)
    except vref.Refused as r:
        e = r.kw
        k = e["kind"]
        if k == "NotIncreasing":
            return failed("invalid_road_profile", f"{e['pvi']} PVI'sinin km'si bir öncekinden büyük olmalı.",
                          f"pvis[{idx[e['pvi']]}].station")
        if k == "BadCurve":
            return failed("invalid_road_profile",
                          f"{e['pvi']} PVI'sinde kurp olamaz: başlangıçta ve bitişte kurp yok, eğimi değişmeyen PVI'de "
                          "kurp yok, boy ve yarıçap 0'dan büyük olur.", f"pvis[{idx[e['pvi']]}]")
        if k == "Overlap":
            carries = lambda id_: any(pvis[idx[id_]].get(f) for f in ("length", "lengthIn", "lengthOut", "radius"))
            who = e["b"] if carries(e["b"]) else e["a"]
            return failed("profile_curves_overlap",
                          f"{e['a']}–{e['b']} arasına düşey kurplar sığmıyor: kolları {e['excess']:.3f} m uzun. Kurp "
                          "boyunu ya da yarıçapı küçültün, PVI'ları uzaklaştırın.", f"pvis[{idx[who]}]")
        raise ValueError(k)
    length = float(ALIGNED[d["alignment"]].length)
    for i, p in enumerate(pvis):
        if p["station"] < -1e-9 or p["station"] > length + 1e-9:
            return failed("invalid_road_profile",
                          f"{p['id']} PVI'si aksın dışında: aksın km'si 0 ile {length:.3f} m arası.",
                          f"pvis[{i}].station")
    raise AssertionError("builds")


def file(command, title, base, cases):
    return {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1, "title": title,
            "note": "scripts/fixtures/road_profile_command_cases.py yazar; aks road_alignment_cases.py'nin, düşey "
                    "güzergâh road_vertical_cases.py'nin (kesirler ve mpmath), yüzey Triangle'ın, arazi boykesiti "
                    "road_profile_cases.py'nin başvurusundandır; KentOS kodu yok. `expect.road` projenin yol "
                    "ayarlarıdır. Boykesit geri alma geçmişinde tutulan bir proje ayarıdır.",
            "setup": base, "cases": cases}


def case(name, steps, setup_=None):
    c = {"name": name, "steps": steps}
    if setup_ is not None:
        c["setup"] = setup_
    return c


# ── road.profiles.create ───────────────────────────────────────────────────────────────────────────────────────────

def create_cases():
    start = [PART]
    cases = []

    def ok(name, input_, d, op="execute", undo=False, before=start, setup_=None):
        after = before + [d]
        out = written(after, d["id"])
        if op == "validate":
            result, expect = completed(None), {**UNCHANGED, "road": road_of(before)}
        elif op == "plan":
            result, expect = completed(out), {**UNCHANGED, "road": road_of(before)}
        else:
            result, expect = completed(out), {**STEPPED, "road": road_of(after)}
        steps = [step(op, input_, result, expect)]
        if undo:
            steps.append({"op": "undo", "returns": "Boykesit oluştur", "expect": {"road": road_of(before), "canRedo": True}})
        cases.append(case(name, steps, setup_))

    def no(name, input_, result, before=start, setup_=None):
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road_of(before)})], setup_))

    def made(id_, name, alignment, pvis, surface=None, rev=None):
        d = {"id": id_, "name": name, "alignment": alignment, "alignmentRevision": rev or REV[alignment],
             "revision": 1, "pvis": pvis}
        if surface:
            d["surface"] = surface
        return d

    ok("Parabol, çember ve asimetrik kurp, yüzeyle: kimliği ilk boş b-1",
       {"name": "Proje kotu", "alignment": "g-1", "surface": "t-1", "pvis": MAIN_PVIS},
       made("b-1", "Proje kotu", "g-1", MAIN_PVIS, "t-1"))
    ok("Aksın ve yüzeyin adıyla, büyük küçük harf ayrımsız",
       {"name": "Proje kotu", "alignment": "ANA aks", "surface": "mevcut ZEMIN", "pvis": MAIN_PVIS},
       made("b-1", "Proje kotu", "g-1", MAIN_PVIS, "t-1"))
    ok("Kendi kimliğiyle", {"name": "Proje kotu", "id": "proje", "alignment": "g-1", "pvis": MAIN_PVIS},
       made("proje", "Proje kotu", "g-1", MAIN_PVIS))
    two = [pv("a", 0, 100), pv("b", 600, 106)]
    ok("Yalnız eğim: iki PVI", {"name": "Düz", "alignment": "g-1", "pvis": two}, made("b-1", "Düz", "g-1", two))
    kink = [pv("a", 0, 100), pv("v1", 250, 104), pv("b", 600, 99)]
    ok("Kurpsuz kırık PVI", {"name": "Kırık", "alignment": "g-1", "pvis": kink}, made("b-1", "Kırık", "g-1", kink))
    side = [pv("a", 0, 110), pv("v1", 300, 104, length=120), pv("b", 650, 112)]
    ok("Yan aks: aksın 3. revizyonunu tutar", {"name": "Yan kot", "alignment": "g-2", "surface": "t-1", "pvis": side},
       made("b-1", "Yan kot", "g-2", side, "t-1"))
    ok("Boş yüzey yazılmaz", {"name": "Düz", "alignment": "g-1", "surface": "", "pvis": two},
       made("b-1", "Düz", "g-1", two))
    ends = [pv("a", 0, 100), pv("v1", 334.693, 108, radius=3000), pv("b", float(ALIGNED["g-1"].length), 101)]
    ok("Aksın başından sonuna", {"name": "Uçtan uca", "alignment": "g-1", "pvis": ends},
       made("b-1", "Uçtan uca", "g-1", ends))
    sag = [pv("a", 50, 108), pv("v1", 300, 100, lengthIn=120, lengthOut=60), pv("b", 500, 104)]
    ok("Asimetrik çukur, en alçak nokta içinde", {"name": "Çukur", "alignment": "g-1", "pvis": sag},
       made("b-1", "Çukur", "g-1", sag))
    ok("Plan yazmaz", {"name": "Proje kotu", "alignment": "g-1", "pvis": MAIN_PVIS},
       made("b-1", "Proje kotu", "g-1", MAIN_PVIS), op="plan")
    ok("Doğrulama yazmaz", {"name": "Proje kotu", "alignment": "g-1", "pvis": MAIN_PVIS},
       made("b-1", "Proje kotu", "g-1", MAIN_PVIS), op="validate")
    ok("Tek geri alma adımı", {"name": "Proje kotu", "alignment": "g-1", "pvis": MAIN_PVIS},
       made("b-1", "Proje kotu", "g-1", MAIN_PVIS), undo=True)
    ok("İlk boşluk: b-1 varken b-2", {"name": "İkinci", "alignment": "g-1", "pvis": two},
       made("b-2", "İkinci", "g-1", two), before=[MAIN, PART], setup_=setup([MAIN, PART]))

    no("Yol projesi değil", {"name": "x", "alignment": "g-1", "pvis": two}, NOT_ROAD, before=None,
       setup_=setup(work="map"))
    no("Olmayan aks", {"name": "x", "alignment": "yok", "pvis": two},
       failed("unknown_alignment", "“yok” kimlikli ya da adlı aks projede yok.", "alignment"))
    no("Olmayan yüzey", {"name": "x", "alignment": "g-1", "surface": "yok", "pvis": two},
       failed("unknown_terrain", "“yok” kimlikli ya da adlı yüzey projede yok.", "surface"))
    no("Paralel aksa bağlanmaz", {"name": "x", "alignment": "g-3", "pvis": two},
       rule("boykesit yalnız PI'larıyla kurulan aksa bağlanır", "alignment"))
    no("Boş ad", {"name": "", "alignment": "g-1", "pvis": two},
       rule("boykesitin adı boş olmamalı, başında ve sonunda boşluk olmamalı, en çok 120 karakter", "name"))
    no("Aynı ad", {"name": "kısmi KOT", "alignment": "g-1", "pvis": two}, rule("bu adda başka bir boykesit var", "name"))
    no("Aynı kimlik", {"name": "x", "id": "b-3", "alignment": "g-1", "pvis": two},
       rule("bu kimlikte başka bir boykesit var", "id"))
    no("Tek PVI", {"name": "x", "alignment": "g-1", "pvis": [pv("a", 0, 100)]},
       rule("boykesitin 2 ile 10000 arası PVI'si olur", "pvis"))
    no("İki PVI'nin kimliği aynı", {"name": "x", "alignment": "g-1", "pvis": [pv("a", 0, 100), pv("a", 100, 101)]},
       rule("PVI'nin kimliği boykesitte tek ve boşluksuz olmalı", "pvis[1].id"))
    no("Bir PVI'de iki kurp türü",
       {"name": "x", "alignment": "g-1", "pvis": [pv("a", 0, 100), pv("v1", 300, 94, length=100, radius=2000), pv("b", 600, 100)]},
       rule("bir PVI'de tek kurp olur: length, lengthIn ile lengthOut ya da radius", "pvis[1].length"))
    no("Asimetrik kurbun tek kolu",
       {"name": "x", "alignment": "g-1", "pvis": [pv("a", 0, 100), pv("v1", 300, 94, lengthIn=100), pv("b", 600, 100)]},
       rule("asimetrik kurbun iki kolu birlikte verilir", "pvis[1].lengthIn"))
    no("Eksi yarıçap",
       {"name": "x", "alignment": "g-1", "pvis": [pv("a", 0, 100), pv("v1", 300, 94, radius=-5), pv("b", 600, 100)]},
       rule("kurp boyu ve yarıçap eksi olamaz", "pvis[1].length"))
    for title, pvis in [
        ("Km geri gidiyor", [pv("a", 0, 100), pv("v1", 300, 94), pv("b", 250, 106)]),
        ("Başlangıçta kurp", [pv("a", 0, 100, length=50), pv("b", 300, 94)]),
        ("Eğimi değişmeyen PVI'de kurp", [pv("a", 0, 100), pv("v1", 300, 106, length=100), pv("b", 600, 112)]),
        ("İki kurp biniyor", [pv("a", 0, 100), pv("v1", 200, 104, length=160), pv("v2", 300, 102, length=100), pv("b", 500, 106)]),
        ("Kurp başlangıçtan taşıyor", [pv("a", 0, 100), pv("v1", 50, 101, length=160), pv("b", 500, 96)]),
        ("Kurp bitişten taşıyor", [pv("a", 0, 100), pv("v1", 450, 109, lengthIn=50, lengthOut=80), pv("b", 500, 106)]),
        ("PVI aksın dışında", [pv("a", 0, 100), pv("v1", 300, 104), pv("b", 700, 106)]),
    ]:
        d = {"alignment": "g-1", "pvis": pvis}
        no(title, {"name": "x", "alignment": "g-1", "pvis": pvis}, vertical_refusal(d))
    no("Geçersiz beklenen sürüm", {"name": "x", "alignment": "g-1", "pvis": two, "expectedRevision": "on"}, BAD_REVISION)
    no("Eski sürüme göre hazırlanmış", {"name": "x", "alignment": "g-1", "pvis": two, "expectedRevision": "41"}, CONFLICT)
    return file("road.profiles.create", "Boykesit oluştur", setup(start), cases)


# ── road.profiles.edit ─────────────────────────────────────────────────────────────────────────────────────────────

def edit_cases():
    start = [MAIN, SIDE, PART]
    cases = []

    def ok(name, input_, after, target, op="execute", undo=False):
        out = written(after, target)
        writes = op == "execute" and after != start
        result = completed(None) if op == "validate" else completed(out)
        expect = {**STEPPED, "road": road_of(after)} if writes else {**UNCHANGED, "road": road_of(start)}
        steps = [step(op, input_, result, expect)]
        if undo:
            steps.append({"op": "undo", "returns": "Boykesiti düzenle", "expect": {"road": road_of(start), "canRedo": True}})
        cases.append(case(name, steps))

    def no(name, input_, result, setup_=None, before=start):
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road_of(before)})], setup_))

    def put(i, d):
        out = list(start)
        out[i] = d
        return out

    ok("Adı değişir", {"profile": "b-1", "operation": "set", "name": "Kırmızı kot"},
       put(0, {**MAIN, "name": "Kırmızı kot", "revision": 2}), "b-1")
    moved = [dict(p) for p in MAIN_PVIS]
    moved[2] = pv("v2", 340, 110, radius=1500)
    ok("PVI'ler değişir: çemberin yarıçapı ve kotu", {"profile": "b-1", "operation": "set", "pvis": moved},
       put(0, {**MAIN, "pvis": moved, "revision": 2}), "b-1")
    nosurf = {k: v for k, v in MAIN.items() if k != "surface"}
    ok("Boş yüzey yüzeyi kaldırır", {"profile": "b-1", "operation": "set", "surface": ""},
       put(0, {**nosurf, "revision": 2}), "b-1")
    ok("Yüzey adıyla verilir", {"profile": "b-3", "operation": "set", "surface": "Mevcut zemin"},
       put(2, {**PART, "surface": "t-1", "revision": 2}), "b-3")
    ok("Boykesit adıyla, büyük küçük harf ayrımsız", {"profile": "PROJE kotu", "operation": "set", "name": "Kot"},
       put(0, {**MAIN, "name": "Kot", "revision": 2}), "b-1")
    # Docs/adr/0946: what the road crosses (schema 172).
    crossings = [{"name": "Üst geçit", "station": 150.0, "side": "above", "elevation": 109.0, "clearance": 5.2},
                 {"name": "Kutu menfez", "station": 430.0, "side": "below", "elevation": 104.0, "clearance": 0.8}]
    ok("Kesişmeler yazılır", {"profile": "b-1", "operation": "set", "crossings": crossings},
       put(0, {**MAIN, "crossings": crossings, "revision": 2}), "b-1")
    crossed = [{**MAIN, "crossings": crossings}, SIDE, PART]
    cases.append(case("Boş liste kesişmeleri kaldırır", [step(
        "execute", {"profile": "b-1", "operation": "set", "crossings": []},
        completed(written([{**MAIN, "revision": 2}, SIDE, PART], "b-1")),
        {**STEPPED, "road": road_of([{**MAIN, "revision": 2}, SIDE, PART])})], setup(crossed)))
    ok("Aynı değerler: değişiklik yok, adım yok", {"profile": "b-1", "operation": "set", "name": "Proje kotu"},
       start, "b-1")
    ok("Eskiyen boykesit aksa yeniden bağlanır", {"profile": "b-2", "operation": "rebind"},
       put(1, {**SIDE, "alignmentRevision": 3, "revision": 5}), "b-2")
    ok("Güncel boykesiti bağlamak bir şey değiştirmez", {"profile": "b-1", "operation": "rebind"}, start, "b-1")
    ok("Boykesit silinir", {"profile": "b-3", "operation": "remove"}, [MAIN, SIDE], None)
    ok("Silme tek geri alma adımı", {"profile": "b-1", "operation": "remove"}, [SIDE, PART], None, undo=True)
    ok("Düzenleme tek geri alma adımı", {"profile": "b-1", "operation": "set", "name": "Kot"},
       put(0, {**MAIN, "name": "Kot", "revision": 2}), "b-1", undo=True)
    ok("Plan yazmaz", {"profile": "b-1", "operation": "set", "name": "Kot"},
       put(0, {**MAIN, "name": "Kot", "revision": 2}), "b-1", op="plan")
    ok("Doğrulama yazmaz", {"profile": "b-2", "operation": "rebind"},
       put(1, {**SIDE, "alignmentRevision": 3, "revision": 5}), "b-2", op="validate")

    no("Yol projesi değil", {"profile": "b-1", "operation": "remove"}, NOT_ROAD, setup(work="map"), before=None)
    # A sample line set uses the profile (docs/adr/0903 §6): it goes first.
    kset = {"id": "k-1", "name": "Enkesitler", "alignment": "g-1", "alignmentRevision": 1, "revision": 1,
            "profile": "b-1", "left": 25.0, "right": 25.0, "stations": {"method": "stations", "stations": [100.0]}}
    used = setup(start)
    used["settings"]["road"]["sections"] = [kset]
    cases.append(case("Kesit takımının kullandığı boykesit silinmez", [step(
        "execute", {"profile": "b-1", "operation": "remove"},
        failed("profile_in_use", "“Proje kotu” boykesitini şu kesit takımları kullanıyor: Enkesitler. Önce takımlardan "
                                 "kaldırın.", "profile"),
        {**UNCHANGED, "road": {**road_of(start), "sections": [kset]}})], used))
    no("Olmayan boykesit", {"profile": "yok", "operation": "remove"},
       failed("unknown_road_profile", "“yok” kimlikli ya da adlı boykesit projede yok.", "profile"))
    no("Değiştirilecek bir şey yok", {"profile": "b-1", "operation": "set"},
       failed("invalid_road_profile", "Değiştirilecek bir şey yok: name, pvis, surface ya da crossings verin."))
    no("Olmayan yüzey", {"profile": "b-1", "operation": "set", "surface": "yok"},
       failed("unknown_terrain", "“yok” kimlikli ya da adlı yüzey projede yok.", "surface"))
    no("Başka boykesitin adı", {"profile": "b-1", "operation": "set", "name": "yan KOT"},
       rule("bu adda başka bir boykesit var", "name"))
    no("Tek PVI", {"profile": "b-1", "operation": "set", "pvis": [pv("a", 0, 100)]},
       rule("boykesitin 2 ile 10000 arası PVI'si olur", "pvis"))
    for title, pvis in [
        ("Kurplar biniyor", [pv("a", 0, 100), pv("v1", 200, 104, length=160), pv("v2", 300, 102, length=100), pv("b", 500, 106)]),
        ("PVI aksın dışında", [pv("a", -5, 100), pv("b", 300, 104)]),
        ("Bitişte kurp", [pv("a", 0, 100), pv("b", 300, 104, radius=500)]),
    ]:
        no(title, {"profile": "b-1", "operation": "set", "pvis": pvis}, vertical_refusal({"alignment": "g-1", "pvis": pvis}))
    no("Adsız kesişme", {"profile": "b-1", "operation": "set",
                         "crossings": [{"name": " ", "station": 10.0, "side": "above", "elevation": 108.0, "clearance": 5.0}]},
       rule("kesişmenin adı boş olmamalı, başında ve sonunda boşluk olmamalı, en çok 120 karakter", "crossings[0]"))
    no("Çok büyük açıklık", {"profile": "b-1", "operation": "set",
                             "crossings": [{"name": "Köprü", "station": 10.0, "side": "above", "elevation": 108.0,
                                            "clearance": 150.0}]},
       rule("açıklık ya da örtü 0 ile 100 m arası olur", "crossings[0]"))
    no("Geçersiz beklenen sürüm", {"profile": "b-1", "operation": "remove", "expectedRevision": "on"}, BAD_REVISION)
    no("Eski sürüme göre hazırlanmış", {"profile": "b-1", "operation": "remove", "expectedRevision": "41"}, CONFLICT)
    return file("road.profiles.edit", "Boykesiti düzenle", setup(start), cases)


# ── road.profiles.query ────────────────────────────────────────────────────────────────────────────────────────────

def stale_warning(d):
    return {"code": "profile_stale",
            "message": f"“{d['name']}” boykesitinin aksı değişti (boykesit {d['alignmentRevision']}. revizyona göre "
                       f"kurulu, aks şimdi {REV[d['alignment']]}.); PVI'ları denetleyip aksa yeniden bağlayın.",
            "path": "profile"}


def gone_warning(d, why):
    return {"code": "profile_surface_gone", "message": f"“{d['name']}” boykesitinin yüzeyi {why}; siyah kot verilmedi.",
            "path": "profile"}


def query_cases():
    start = [MAIN, SIDE, PART]
    cases = []

    def q(name, input_, out, warns=(), setup_=None, before=start, op="execute"):
        result = completed(None, warns) if op == "validate" else completed(out, warns)
        cases.append(case(name, [step(op, input_, result, {**UNCHANGED, "road": road_of(before)})], setup_))

    def no(name, input_, result, setup_=None, before=start):
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road_of(before)})], setup_))

    def one(d, **extra):
        return {"profiles": [report(d)], "at": extra.get("at", []), "ticks": extra.get("ticks", []),
                "terrain": extra.get("terrain", [])}

    q("Bütün boykesitler; eskiyen uyarılır", {}, {"profiles": [report(d) for d in start], "at": [], "ticks": [],
                                                  "terrain": []}, [stale_warning(SIDE)])
    q("Bir boykesit adıyla", {"profile": "proje KOTU"}, one(MAIN))
    curves, _, _, _ = solve(MAIN)
    marks = [0.0, 100.0, 130.0, 170.0, 210.0, 250.0, 340.0, 470.0, 520.0, 555.0, 600.0, 669.0,
             float(ALIGNED["g-1"].length)]
    q("Kırmızı ve siyah kot: eğimde, kurpların başında, ortasında ve sonunda, aksın sonunda",
      {"profile": "b-1", "stations": marks}, one(MAIN, at=[at(MAIN, s) for s in marks]))
    q("Her 50 m'nin kotu", {"profile": "b-1", "every": 50.0},
      one(MAIN, ticks=[at(MAIN, s) for s in ticks(ALIGNED["g-1"], 50)]))
    q("Arazi boykesiti: kesişimler, eleman uçları, yüzeyin dışı", {"profile": "b-1", "terrain": True},
      one(MAIN, terrain=ground("g-1")))
    q("Arazi boykesiti ve km'ler birlikte", {"profile": "b-1", "terrain": True, "every": 100.0},
      one(MAIN, terrain=ground("g-1"), ticks=[at(MAIN, s) for s in ticks(ALIGNED["g-1"], 100)]))
    part = [50.0, 100.0, 250.0, 400.0, 500.0]
    q("Kısmi boykesit: ilk ve son PVI'nin dışında kırmızı kot yok, yüzeysiz siyah kot yok",
      {"profile": "b-3", "stations": part}, one(PART, at=[at(PART, s) for s in part]))
    q("Eskiyen boykesit uyarılır, yine sorulur", {"profile": "b-2", "stations": [0.0, 300.0, 650.0]},
      one(SIDE, at=[at(SIDE, s) for s in (0.0, 300.0, 650.0)]), [stale_warning(SIDE)])
    q("Yan aksın arazi boykesiti", {"profile": "Yan kot", "terrain": True}, one(SIDE, terrain=ground("g-2")),
      [stale_warning(SIDE)])
    elems = [float(e.station) for e in ALIGNED["g-1"].els]
    q("Elemanların başında", {"profile": "b-1", "stations": elems}, one(MAIN, at=[at(MAIN, s) for s in elems]))
    # Docs/adr/0966: the curvature at a point: on a grade none, in the parabola r = A/L, on the circle its radius
    # 1200 m wherever on it, in each arm of the asymmetric curve its own r.
    curv = [100.0, 150.0, 170.0, 320.0, 340.0, 360.0, 500.0, 540.0]
    q("Noktada eğrilik: eğimde, parabolde, dairede, asimetrik kollarda", {"profile": "b-1", "stations": curv},
      one(MAIN, at=[at(MAIN, s) for s in curv]))
    # Docs/adr/0968: the length in space apart from the km. On a 15 % grade 150 m of km is 150·√1.0225 = 151.678 m;
    # the parabola and the circle by quadrature; every row's along3d and the report's length3d.
    steep = {"id": "b-4", "name": "Dik kot", "alignment": "g-2", "alignmentRevision": 3, "revision": 1,
             "pvis": [pv("a", 0, 100), pv("v1", 200, 130, length=100), pv("v2", 400, 110, radius=500),
                      pv("b", 600, 140)]}
    assert abs(length3d_to(steep, 150.0) - 150 * math.sqrt(1.0225)) < 1e-9
    places = [0.0, 150.0, 200.0, 250.0, 400.0, 600.0]
    q("3B boy: dik eğimde km'den uzun, kurplarda integral", {"profile": "b-4", "stations": places},
      {"profiles": [report(steep)], "at": [at(steep, x) for x in places], "ticks": [], "terrain": []},
      (), setup([MAIN, SIDE, PART, steep]), [MAIN, SIDE, PART, steep])
    broken = {**MAIN, "surface": "t-2"}
    q("Kurulamayan yüzey: siyah kot yok, uyarı", {"profile": "b-1", "stations": [100.0, 300.0]},
      {"profiles": [report(broken)], "at": [at(broken, s, False) for s in (100.0, 300.0)], "ticks": [], "terrain": []},
      [gone_warning(broken, "“Kurulamaz” kurulamıyor")], setup([broken, SIDE, PART]), [broken, SIDE, PART])
    missing = {**MAIN, "surface": "t-yok"}
    q("Projede olmayan yüzey: siyah kot yok, uyarı", {"profile": "b-1", "stations": [100.0]},
      {"profiles": [report(missing)], "at": [at(missing, 100.0, False)], "ticks": [], "terrain": []},
      [gone_warning(missing, "(t-yok) projede yok")], setup([missing, SIDE, PART]), [missing, SIDE, PART])
    q("Kurulamayan yüzeyde arazi boykesiti boş", {"profile": "b-1", "terrain": True},
      {"profiles": [report(broken)], "at": [], "ticks": [], "terrain": []},
      [gone_warning(broken, "“Kurulamaz” kurulamıyor")], setup([broken, SIDE, PART]), [broken, SIDE, PART])
    q("Doğrulama uyarıları verir", {"profile": "b-2"}, None, [stale_warning(SIDE)], op="validate")
    q("Plan cevabı verir", {"profile": "b-1", "stations": [200.0]}, one(MAIN, at=[at(MAIN, 200.0)]), op="plan")
    q("Boykesit yok: boş liste", {}, {"profiles": [], "at": [], "ticks": [], "terrain": []}, setup_=setup([]), before=[])

    length = float(ALIGNED["g-1"].length)
    no("Yol projesi değil", {}, NOT_ROAD, setup(work="map"), before=None)
    no("Olmayan boykesit", {"profile": "yok"}, failed("unknown_road_profile", "“yok” kimlikli ya da adlı boykesit projede yok.", "profile"))
    no("Aksın dışındaki km", {"profile": "b-1", "stations": [10.0, 700.0]},
       failed("station_outside", f"{fmt(700.0)} m aksın üstünde değil (aks {length:.3f} m).", "stations[1]"))
    no("Eksi km", {"profile": "b-1", "stations": [-1.0]},
       failed("station_outside", f"{fmt(-1.0)} m aksın üstünde değil (aks {length:.3f} m).", "stations[0]"))
    no("Sıfır aralık", {"profile": "b-1", "every": 0.0},
       failed("invalid_places", "Km'ler sonlu sayılar, every 0'dan büyük olmalı.", "stations"))
    no("Boykesitsiz soru", {"stations": [10.0]},
       failed("invalid_places", "Kot bir boykesitte sorulur: boykesitin kimliğini ya da adını (profile) verin.", "profile"))
    no("Yüzeysiz boykesitin arazisi", {"profile": "b-3", "terrain": True},
       failed("no_terrain", "“Kısmi kot” boykesitinin yüzeyi yok: arazi boykesiti için önce bir yüzey verin.", "terrain"))
    return file("road.profiles.query", "Boykesiti sorgula", setup(start), cases)


# ── road.profiles.draw ─────────────────────────────────────────────────────────────────────────────────────────────

DRAW_LAYERS = LAYERS + [{**node("kilitli", "Kilitli"), "locked": True}, {**node("gizli", "Gizli"), "visible": False},
                        {**node("grup", "Yol"), "type": "group", "children": [node("yol-boykesit", "Yol boykesit")]}]


def grid_of(height):
    return next((g for g in (1, 2, 5, 10, 20, 50, 100, 200, 500, 1000) if height / g <= 10), 1000)


def split_parts(ev, all_bounds, extremes, points, s0, s1, span):
    """Docs/adr/0990, KGM's kot taşıma: from each part's start the farthest whole metre (scanned one by one) up to which
    the design line (its exact elevations) and the terrain's points with their straight line at the ends keep a metre
    inside a frame `span` high whose datum is a grid step under the lowest less a metre. None: the first metre does not
    fit."""
    g = grid_of(span)

    def terrain_at(q):
        hit = [z for sq, z in points if abs(sq - q) <= 1e-9 and z is not None]
        if hit:
            return hit[0]
        for (sa, za), (sb, zb) in zip(points, points[1:]):
            if sa < q < sb:
                return None if za is None or zb is None else za + (zb - za) * (q - sa) / (sb - sa)
        return None

    def fits(a, b):
        zs = [ev(q)[0] for q in all_bounds if a - 1e-9 < q < b + 1e-9] + [ev(a)[0], ev(b)[0]]
        zs += [z for q, z in extremes if a - 1e-9 < q < b + 1e-9]
        zs += [z for q, z in points if z is not None and a - 1e-9 < q < b + 1e-9]
        zs += [z for z in (terrain_at(a), terrain_at(b)) if z is not None]
        base = math.floor((min(zs) - 1.0) / g) * g
        return base if max(zs) + 1.0 <= base + span + 1e-9 else None

    parts, a = [], s0
    while True:
        base = fits(a, s1)
        if base is not None:
            parts.append((a, s1, base))
            return parts
        best, m = None, math.floor(a) + 1.0
        while m < s1 - 1e-9:
            got = fits(a, m)
            if got is None:
                break
            best = (m, got)
            m += 1.0
        if best is None:
            return None, a, min(math.floor(a) + 1.0, s1)
        parts.append((a, best[0], best[1]))
        a = best[0]


def drawing(d, at_, every=50.0, datum=None, ex=10.0, surface_ok=True, frm=None, to=None, bands=None, dever=None,
            span=None):
    """What the drawing says (frame, datum, top, grid, columns) and how many objects it writes; `frm` and `to` a view of
    the stations between them only (docs/adr/0908 §10); `span` a frame that high, split (docs/adr/0990)."""
    b = ALIGNED[d["alignment"]]
    pvis = d["pvis"]
    s0, s1 = pvis[0]["station"], pvis[-1]["station"]
    s0, s1 = (s0 if frm is None else frm), (s1 if to is None else to)

    def inside(q):
        return s0 - 1e-9 <= q <= s1 + 1e-9
    curves, ev, S, _ = solve(d)
    rows = vref.report(to_vref(pvis), curves)
    # The design line's bounds: the pieces' ends (PVIs without a curve, the curves' ends, an asymmetric one's PVI) and
    # the curves' highest or lowest points.
    bounds = {float(S[0]), float(S[-1])}
    for i, p in enumerate(pvis):
        c = curves.get(i)
        if c is None:
            bounds.add(float(S[i]))
        else:
            bounds |= {float(c[0]), float(c[1])}
            if "lengthIn" in p:
                bounds.add(float(S[i]))
    bounds = {q for q in bounds if inside(q)} | {float(s0), float(s1)}
    zs = [ev(q)[0] for q in sorted(bounds)] + [r["extreme"][1] for r in rows
                                                if r["extreme"] is not None and inside(r["extreme"][0])]
    on = d.get("surface") == "t-1" and surface_ok
    points = []
    if on:
        inner = [(r["station"], r.get("z")) for r in ground(d["alignment"]) if s0 < r["station"] < s1]
        points = [(s0, black_at(b, s0))] + inner + [(s1, black_at(b, s1))]
        zs += [z for _, z in points if z is not None]
    lo, hi = min(zs), max(zs)
    base = math.floor(lo) - 1.0 if datum is None else datum
    top = math.ceil(hi) + 1.0
    parts = None
    if span is not None:
        all_bounds = set()
        for i, p in enumerate(pvis):
            c = curves.get(i)
            if c is None:
                all_bounds.add(float(S[i]))
            else:
                all_bounds |= {float(c[0]), float(c[1])}
                if "lengthIn" in p:
                    all_bounds.add(float(S[i]))
        extremes = [tuple(r["extreme"]) for r in rows if r["extreme"] is not None]
        parts = split_parts(ev, all_bounds, extremes, points, s0, s1, span)
        if parts[0] is None:
            return parts, None, lo
        base, top = float(parts[0][2]), float(parts[0][2] + span)
    grid = grid_of(top - base)
    stations = [s for s in ticks(b, every) if s0 - 1e-9 <= s <= s1 + 1e-9]
    stations = [min(max(s, s0), s1) for s in stations]
    for end in (s0, s1):
        if all(abs(s - end) > 1e-6 for s in stations):
            stations.append(end)
    cols = [at(d, s, on) for s in sorted(stations)]
    # The objects: the frame; the grid's inner lines and every height's text; the terrain's runs; the design line;
    # each curve's text; the bands' lines and names; each column's line, km, black, red and difference; the grades.
    def heights_of(base_):
        out_, k = [], math.ceil(base_ / grid)
        while k * grid <= base_ + (top - base) + 1e-9:
            out_.append(k * grid)
            k += 1
        return out_
    heights = heights_of(base)
    inner_lines = [v for v in heights if base + 1e-9 < v < top - 1e-9]
    spans = []
    drawn = False
    for (sa, za), (sb, zb) in zip(points, points[1:]):
        if za is not None and zb is not None and black_at(b, (sa + sb) / 2) is not None:
            if not drawn:
                spans.append([sa, sb])
            spans[-1][1] = sb
            drawn = True
        else:
            drawn = False
    runs = len(spans)
    shown_curves = [r for r in rows if r["start"][0] < s1 - 1e-9 and r["end"][0] > s0 + 1e-9]
    grades = [1 for p, q in zip(pvis, pvis[1:]) if q["station"] > s0 + 1e-9 and p["station"] < s1 - 1e-9]
    if bands == "kgm":
        # Docs/adr/0980, KGM's bands: their lines and names and the names' edge; each column's line, km, red and black;
        # each element in the range its tick and words, and the band's line; the vertical band's line, each curve's
        # words, the grades, each PVI's tick and words; the Dever band's axis, two sides and caption with each break
        # point's tick and words, or one sentence without a schedule.
        els = [e for e in b.els if e.station < s1 - 1e-9 and e.station + e.length > s0 + 1e-9]
        pvi_in = [p for p in pvis if s0 - 1e-9 <= p["station"] <= s1 + 1e-9]
        if dever is None:
            dev = 1
        else:
            rows_ = dever["method"]["rows"]
            breaks = sorted({r["station"] for r in rows_ if s0 <= r["station"] <= s1})
            dev = 4 + 2 * len(breaks)
        n = (1 + len(inner_lines) + len(heights) + runs + 1 + len(shown_curves) + 13
             + sum(3 + ("black" in c) for c in cols) + 2 * len(els) + (1 if els else 0)
             + 1 + len(shown_curves) + len(grades) + 2 * len(pvi_in) + dev)
    else:
        n = (1 + len(inner_lines) + len(heights) + runs + 1 + len(shown_curves) + 10
             + sum(3 + ("black" in c) + ("difference" in c) for c in cols) + len(grades))
    # Docs/adr/0987, 0999: each end of the design line in the view, its leader, its flag and its two words (PROJE
    # BAŞI/SONU, KM :), and the point's KM = and KOT =.
    n += 6 * sum(1 for e in (pvis[0], pvis[-1]) if s0 - 1e-9 <= e["station"] <= s1 + 1e-9)
    # Docs/adr/0993: the last part's heights on the frame's right edge too.
    n += len(heights) if parts is None else len(heights_of(parts[-1][2]))
    if parts is not None:
        # Docs/adr/0990: each part its own grid's lines and heights; at each split a line and the part before's heights
        # again; the terrain's runs and the design line once in each part they cross (counted once above).
        own = [heights_of(p[2]) for p in parts]
        lines_ = [[v for v in hs if p[2] + 1e-9 < v < p[2] + (top - base) - 1e-9] for p, hs in zip(parts, own)]
        pieces = sum(1 for ra, rb in spans for a_, b_, _ in parts if min(rb, b_) - max(ra, a_) > 1e-9)
        n += (sum(len(x) for x in own) + sum(len(x) for x in lines_) - len(heights) - len(inner_lines)
              + sum(1 + len(own[i - 1]) for i in range(1, len(parts))) + pieces - runs + len(parts) - 1)
    out = {"profile": d["id"], "frame": [list(at_), [at_[0] + (s1 - s0), at_[1] + (top - base) * ex]],
           "datum": base, "top": top, "exaggeration": ex, "grid": float(grid), "columns": cols}
    if parts is not None:
        out["splits"] = [{"from": float(a_), "to": float(b_), "datum": float(p_), "top": float(p_ + (top - base))}
                         for a_, b_, p_ in parts]
    return out, n, lo


def draw_cases():
    start = [MAIN, SIDE, PART]
    base_setup = setup(start, layers=DRAW_LAYERS)
    cases = []
    first = len(ENTITIES) + 1

    def ok(name, input_, d, op="execute", warns=(), undo=False, setup_=None, before=start, supers=None, **kw):
        out, n, _ = drawing(d, input_["at"], bands=input_.get("bands"), **kw)
        assert n is not None, name
        out = {**out, "uids": "$any" if op == "execute" else [], "revision": "$current"}
        if op == "validate":
            result, expect = completed(None, warns), {**UNCHANGED, "road": road_of(before, supers=supers)}
        elif op == "plan":
            result, expect = completed(out, warns), {**UNCHANGED, "road": road_of(before, supers=supers)}
        else:
            result = completed(out, warns)
            expect = {**STEPPED, "road": road_of(before, supers=supers), "ids": list(range(1, first + n))}
        steps = [step(op, input_, result, expect)]
        if undo:
            steps.append({"op": "undo", "returns": "Boykesit çiz", "expect": {"ids": list(range(1, first)), "canRedo": True}})
        cases.append(case(name, steps, setup_))

    def no(name, input_, result, setup_=None, before=start, supers=None):
        cases.append(case(name, [step("execute", input_, result, {**UNCHANGED, "road": road_of(before, supers=supers)})],
                          setup_))

    hidden = {"code": "layer_hidden", "message": "“Gizli” katmanı gizli; çizilen nesne görünmeyecek.", "path": "layerId"}
    ok("Proje kotu: her 50 m'de bant, 10 kat abartma", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0]}, MAIN)
    ok("Her 20 m'de bant", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0], "every": 20.0}, MAIN, every=20.0)
    ok("Her 100 m'de, 5 kat abartma", {"profile": "b-1", "layerId": "0", "at": [1000.0, 500.0], "every": 100.0,
                                        "exaggeration": 5.0}, MAIN, every=100.0, ex=5.0)
    ok("Verilen kıyas kotu", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0], "datum": 90.0}, MAIN, datum=90.0)
    ok("Büyük yazı: aynı nesneler", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0], "height": 3.5}, MAIN)
    ok("Boykesit adıyla, büyük küçük harf ayrımsız", {"profile": "proje KOTU", "layerId": "0", "at": [0.0, -200.0]}, MAIN)
    ok("Yüzeysiz kısmi boykesit: siyah kot yok", {"profile": "b-3", "layerId": "0", "at": [0.0, -200.0]}, PART)
    ok("Eskiyen boykesit uyarıyla çizilir", {"profile": "b-2", "layerId": "0", "at": [0.0, -400.0]}, SIDE,
       warns=[stale_warning(SIDE)])
    broken = {**MAIN, "surface": "t-2"}
    ok("Kurulamayan yüzey: siyah kotsuz, uyarıyla", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0]}, broken,
       warns=[gone_warning(broken, "“Kurulamaz” kurulamıyor")],
       setup_=setup([broken, SIDE, PART], layers=DRAW_LAYERS), before=[broken, SIDE, PART], surface_ok=False)
    ok("Grubun içindeki katmana", {"profile": "b-1", "layerId": "yol-boykesit", "at": [0.0, -200.0]}, MAIN)
    ok("Gizli katmana uyarıyla", {"profile": "b-1", "layerId": "gizli", "at": [0.0, -200.0]}, MAIN, warns=[hidden])
    ok("Gizli katmana, eskiyen boykesit: iki uyarı", {"profile": "b-2", "layerId": "gizli", "at": [0.0, -400.0]}, SIDE,
       warns=[hidden, stale_warning(SIDE)])
    ok("Plan yazmaz", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0]}, MAIN, op="plan")
    ok("Doğrulama yazmaz", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0]}, MAIN, op="validate")
    ok("Tek geri alma adımı", {"profile": "b-3", "layerId": "0", "at": [0.0, -200.0]}, PART, undo=True)
    # A view of part of the profile, as a plan–profile sheet draws (docs/adr/0908 §10).
    ok("Km 100–300: iki kurbun parçası, kendi kıyas kotu", {"profile": "b-1", "layerId": "0", "at": [0.0, -300.0],
                                                           "from": 100.0, "to": 300.0}, MAIN, frm=100.0, to=300.0)
    ok("Km 0–150: ilk eğimin bandı, kurp yok", {"profile": "b-1", "layerId": "0", "at": [0.0, -300.0], "from": 0.0,
                                               "to": 120.0}, MAIN, frm=0.0, to=120.0)
    ok("Yalnız başlangıç: km 400'den sona", {"profile": "b-1", "layerId": "0", "at": [500.0, -300.0], "from": 400.0},
       MAIN, frm=400.0)
    ok("Yalnız bitiş, 20 m bantla", {"profile": "b-1", "layerId": "0", "at": [0.0, -300.0], "to": 250.5, "every": 20.0},
       MAIN, every=20.0, to=250.5)
    ok("Kurbun ortasından: tepe noktası aralıkta", {"profile": "b-1", "layerId": "0", "at": [0.0, -300.0],
                                                  "from": 320.0, "to": 380.0, "exaggeration": 5.0},
       MAIN, frm=320.0, to=380.0, ex=5.0)
    # Docs/adr/0980: KGM's bands (KGM 2019 technical specification): without a schedule, with one, on part of it.
    ok("KGM bantları, dever çizelgesiz", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0], "bands": "kgm"}, MAIN)
    with_dever = setup(start, layers=DRAW_LAYERS, supers=[DEVER])
    ok("KGM bantları, dever çizelgesiyle", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0], "bands": "kgm",
                                           "superelevation": "Ana dever"}, MAIN, setup_=with_dever, supers=[DEVER],
       dever=DEVER)
    ok("KGM bantları, km 100–300", {"profile": "b-1", "layerId": "0", "at": [0.0, -300.0], "bands": "kgm",
                                   "superelevation": "d-1", "from": 100.0, "to": 300.0}, MAIN, setup_=with_dever,
       supers=[DEVER], dever=DEVER, frm=100.0, to=300.0)
    ok("KentOS bantları açıkça", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0], "bands": "kentos"}, MAIN)
    # Docs/adr/0990: KGM's kot taşıma, the frame a fixed span of elevation high, split where the lines would leave it.
    ok("Kot taşıma: 12 m'lik çerçevede dört parça", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0],
                                                    "span": 12.0}, MAIN, span=12.0)
    ok("Kot taşıma: 15 m, iki parça, KGM bantlarıyla", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0],
                                                       "span": 15.0, "bands": "kgm"}, MAIN, span=15.0)
    ok("Sığan boykesit: tek parça, 20 m'lik çerçeve", {"profile": "b-1", "layerId": "0", "at": [0.0, -200.0],
                                                      "span": 20.0}, MAIN, span=20.0)
    ok("Yüzeysiz kısmi boykesit: 5 m'de iki parça", {"profile": "b-3", "layerId": "0", "at": [0.0, -200.0],
                                                    "span": 5.0}, PART, span=5.0)
    ok("Km 100–500 görünümü, 8 m: üç parça", {"profile": "b-1", "layerId": "0", "at": [0.0, -300.0], "from": 100.0,
                                   "to": 500.0, "span": 8.0, "exaggeration": 5.0}, MAIN, frm=100.0, to=500.0,
       span=8.0, ex=5.0)

    _, _, lowest = drawing(MAIN, [0.0, 0.0])
    no("Yol projesi değil", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0]}, NOT_ROAD,
       setup(work="map", layers=DRAW_LAYERS), before=None)
    no("Olmayan boykesit", {"profile": "yok", "layerId": "0", "at": [0.0, 0.0]},
       failed("unknown_road_profile", "“yok” kimlikli ya da adlı boykesit projede yok.", "profile"))
    no("Sıfır km aralığı", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "every": 0.0},
       failed("invalid_label", "Km aralığı (every) 0'dan büyük olmalı.", "every"))
    no("Eksi yazı yüksekliği", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "height": -1.0},
       failed("invalid_label", "Yazı yüksekliği (height) 0'dan büyük olmalı.", "height"))
    no("Sıfır abartma", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "exaggeration": 0.0},
       failed("invalid_label", "Düşey abartma (exaggeration) 0'dan büyük olmalı.", "exaggeration"))
    no("Kıyas kotu en alçak kottan yüksek", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "datum": 105.0},
       failed("invalid_label", f"Kıyas kotu (datum) en alçak kottan ({lowest:.2f}) yüksek olamaz.", "datum"))
    no("Sıfır kot aralığı", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "span": 0.0},
       failed("invalid_label", "Kot aralığı (span) 0'dan büyük olmalı.", "span"))
    no("Kot aralığıyla kıyas kotu", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "span": 20.0, "datum": 90.0},
       failed("invalid_label", "Kot aralığıyla (span) kıyas kotu (datum) verilmez: her parçanın kıyas kotunu KentOS seçer.",
              "datum"))
    short, _, _ = drawing(MAIN, [0.0, 0.0], span=6.0)
    km_of = lambda q: acmd.km_text(aref.km_of(ALIGNED[MAIN["alignment"]].regions, mp.mpf(q)), 2)
    no("Kot aralığı arazinin sıçramasına yetmiyor", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "span": 6.0},
       failed("invalid_label", f"Kot aralığı (span) 6 m, {km_of(short[1])} ile {km_of(short[2])} arasındaki kot farkına "
              "yetmiyor; büyütün.", "span"))
    no("Çok sık sütun", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "every": 0.001},
       failed("invalid_label", "Bu aralıkla 100000'den çok sütun çıkar; every'yi büyütün.", "every"))
    no("Olmayan katman", {"profile": "b-1", "layerId": "yok", "at": [0.0, 0.0]},
       failed("layer_not_found", "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"))
    no("Katman grubu", {"profile": "b-1", "layerId": "grup", "at": [0.0, 0.0]},
       failed("not_a_layer", "“Yol” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"))
    no("Kilitli katman", {"profile": "b-1", "layerId": "kilitli", "at": [0.0, 0.0]},
       failed("layer_locked", "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId"))
    no("Aralığın başı boykesitten önce", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "from": -10.0},
       failed("invalid_label", "-10 m boykesitin üstünde değil: boykesit 0 ile 669 m arası.", "from"))
    no("Aralığın sonu boykesitin ötesinde", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "to": 700.0},
       failed("invalid_label", "700 m boykesitin üstünde değil: boykesit 0 ile 669 m arası.", "to"))
    no("Aralık ters", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "from": 300.0, "to": 200.0},
       failed("invalid_label", "Aralığın sonu başından sonra olmalı.", "to"))
    no("Aralık boş", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "from": 300.0, "to": 300.0},
       failed("invalid_label", "Aralığın sonu başından sonra olmalı.", "to"))
    # Docs/adr/0980: the Dever band's schedule.
    side_dever = {**DEVER, "id": "d-2", "name": "Yan dever", "alignment": "g-2", "alignmentRevision": 2}
    two = setup(start, layers=DRAW_LAYERS, supers=[DEVER, side_dever])
    no("Dever çizelgesi KentOS bantlarında çizilmez", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0],
                                                       "superelevation": "d-1"},
       failed("invalid_label", "Dever çizelgesi yalnız KGM bantlarında (bands: kgm) Dever bandına çizilir.",
              "superelevation"), setup_=two, supers=[DEVER, side_dever])
    no("Olmayan dever çizelgesi", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "bands": "kgm",
                                   "superelevation": "yok"},
       failed("unknown_superelevation", "“yok” kimlikli ya da adlı dever çizelgesi projede yok.", "superelevation"),
       setup_=two, supers=[DEVER, side_dever])
    no("Başka aksın dever çizelgesi", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "bands": "kgm",
                                       "superelevation": "Yan dever"},
       failed("invalid_label", "“Yan dever” dever çizelgesi boykesitin aksında değil.", "superelevation"),
       setup_=two, supers=[DEVER, side_dever])
    no("Geçersiz beklenen sürüm", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "expectedRevision": "on"}, BAD_REVISION)
    no("Eski sürüme göre hazırlanmış", {"profile": "b-1", "layerId": "0", "at": [0.0, 0.0], "expectedRevision": "41"}, CONFLICT)
    # Docs/adr/0989: KGM's slope and platform rows over the frame, on the corridor cases' drawing (imported here, not
    # at the top: that module imports this one).
    import road_corridor_band_cases as bands
    corridor_setup, extra = bands.cases()
    for c in extra:
        c.pop("rows", None)
        c.setdefault("setup", corridor_setup)
    cases.extend(extra)
    # Docs/adr/0995: KGM's earthwork rows under the frame, on the mass haul cases' drawing (imported here likewise).
    import road_earthwork_band_cases as earth
    haul_setup, extra = earth.cases()
    for c in extra:
        for k in ("earthwork", "profile", "view"):
            c.pop(k, None)
        c.setdefault("setup", haul_setup)
    cases.extend(extra)
    return file("road.profiles.draw", "Boykesit çiz", base_setup, cases)


def main():
    files = {"road.profiles.create.json": create_cases(), "road.profiles.edit.json": edit_cases(),
             "road.profiles.query.json": query_cases(), "road.profiles.draw.json": draw_cases()}
    check = "--check" in sys.argv[1:]
    bad = False
    for name, data in files.items():
        data = road_grades.fixture(data)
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
