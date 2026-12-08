#!/usr/bin/env python3
"""A new line, polyline and area are XY or XYZ (docs/adr/9407 §1, decision 35): `cad.line.create`,
`cad.polyline.create` and `cad.polygon.create` take each point as `{x, y, z?}`. Every point has a finite `z` and the
object is written with them, or none has one and it is written as before. Refused, nothing written:

- a coordinate that is not finite (`not_finite`), point by point, each point's x, y, then z;
- a point whose `z` is null, or a point with a `z` where the first has none or without one where the first has one
  (`invalid_input` at that point's `z`; the first point says which the object is);
- an area's hole not of its outer ring's dimension (`invalid_input` at the hole's `pts`).

The overlap and topology rules work on an area with Zs (decision 50; before it they refused one): a corner a clip makes
lies on a neighbour's edge and takes that edge's Z there, or the area's own edge's where the neighbour has none; a
neighbour's corner the clip keeps takes its own Z, and one without a Z is refused (`invalid_input` at `rules.avoid`:
it is not made up). Topoloji gives a neighbour the area's corners at the neighbour's edge's Z there; the area takes a
neighbour's corner with its own Z, or its own edge's there where the neighbour has none. The areas here have straight
edges along east and north and Zs that rise evenly along them, so each Z is worked out by hand in the case's comment.

A hole is read as its points give it (decision 52): a corner without a `z` in a hole whose others have one, null or
not given, is refused as the outer ring's corner without one is, at its own path (`holes[0].pts[1].z`), not as input
that cannot be read. The points are checked where the commands' contracts put them: after the counts (`too_few_points`,
`too_few_corners`), before the bulges, the line weight, the revision and the layer. An area's outer ring is checked
whole, then each hole. The object written with Zs is one undo step, as one without.

The rules and the expected values are written here from the decision, without KentOS code; this script writes
fixtures/commands/v1/<command>.z.json for the three commands. `--check` compares instead of writing.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

E0, N0 = 487000, 4420000
STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, locked=False, visible=True):
    return {"id": i, "name": name, "type": "layer", "visible": visible, "locked": locked, "expanded": True,
            "style": STYLE, "children": []}


SETUP = {"format": "kentos.document", "version": 1, "name": "Z'li çizim",
         "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                      "plotScale": 1000, "workspace": "cad", "drawingFont": "barlow"},
         "origin": {"x": E0, "y": N0},
         "layers": [layer("yapi", "Yapı"), layer("kilitli", "Kilitli katman", locked=True),
                    layer("gizli", "Gizli katman", visible=False), layer("komsu", "Komşu")],
         "activeLayer": "yapi", "entities": [], "styles": {"items": [], "categories": []}}

NOT_FINITE = "{whose} {axis} değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin."
AXES = {"x": "doğu (Y)", "y": "kuzey (X)", "z": "Z"}
NULL = ("{whose} z'si boş (null). Yeni nesnenin noktası Z'siz olamaz: Z'li nesnede her nokta sonlu bir z taşır. "
        "Z'yi verin ya da bütün noktaların z'sini kaldırın.")
MIXED = ("{whose} z'si {this}, ilk noktanınki {first}: yeni nesnenin ya her noktası z taşır ya hiçbiri. Eksik z'leri "
         "verin ya da hepsini kaldırın.")
HOLE_DIM = ("{h}. deliğin z'si {this}, dış halkanınki {outer}: alanın delikleri dış halkayla aynı boyuttadır. Deliğe de "
            "z verin ya da hepsini kaldırın.")
NO_Z_CORNERS = ("Z'li alan Z'siz bir komşu alanla kırpılınca {n} köşesi komşunun Z'siz köşesine düşüyor; o köşelerin Z'si "
                "yok ve uydurulmaz. Komşu alana Z verin, o katmandan kaçınmayın (Çakışma) ya da alanı Z'siz çizin.")
CLIPPED = "Çakışma önlendi: {n} komşu alanla örtüşen kısım çıkarıldı."
GIVEN = "Topolojik düzenleme: {n} komşu nesneye yeni alanın {k} köşesi eklendi."
TAKEN = "Topolojik düzenleme: yeni alana komşulardan {k} köşe eklendi."
# The checks every drawing command makes after its geometry (cad.line.create.json's cases).
LINE_WEIGHT = ("Çizgi kalınlığı 0 ile 100 mm arasında bir sayı olmalı (0 en ince çizgidir). Bir kalınlık ya da "
               "“Katmana göre” seçin.")
REVISION = ("Beklenen sürüm “{r}” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya "
            "da komutun planından alın.")
LOCKED = "“{name}” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin."
HIDDEN = "“{name}” katmanı gizli; çizilen nesne görünmeyecek."
TOO_FEW_POINTS = "Çoklu çizginin en az 2 noktası olmalı; {n} nokta verildi. Eksik noktaları ekleyin."
TOO_FEW_CORNERS = "Kapalı alanın en az 3 köşesi olmalı; {n} köşe verildi. Eksik köşeleri ekleyin."
TOO_FEW_HOLE = "{h}. deliğin en az 3 köşesi olmalı; {n} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın."
BULGE_COUNT = ("Yay değerleri kenar sayısı kadar olmalı, her kenara bir değer: {n} nokta, {edges} kenar, {b} yay değeri "
               "verildi. Eksik ya da fazla değerleri düzeltin.")
AREA_BULGE_COUNT = ("Yay değerleri köşe sayısı kadar olmalı, kapanış kenarı dahil her kenara bir değer: {n} köşe, {b} "
                    "yay değeri verildi. Eksik ya da fazla değerleri düzeltin.")


def pt(e, n, *z):
    """A point `e` m east and `n` m north of the origin, with its `z` when one is given (None: a null `z`)."""
    out = {"x": E0 + e, "y": N0 + n}
    if z:
        out["z"] = z[0]
    return out


def first_problem(points, whose, at, non_finite):
    """The first refusal of a list of points by the decision, or None: each point's x, y, then z finite, in order; then
    the first point says whether the list has Zs, and the first point that is null or differs is refused."""
    for i, p in enumerate(points):
        for axis in ("x", "y", "z"):
            if f"{at(i)}.{axis}" in non_finite:
                return ("not_finite", NOT_FINITE.format(whose=whose(i), axis=AXES[axis]), f"{at(i)}.{axis}")
    with_z = "z" in points[0]
    for i, p in enumerate(points):
        if "z" in p and p["z"] is None:
            return ("invalid_input", NULL.format(whose=whose(i)), f"{at(i)}.z")
        if ("z" in p) != with_z:
            this, first = ("var", "yok") if "z" in p else ("yok", "var")
            return ("invalid_input", MIXED.format(whose=whose(i), this=this, first=first), f"{at(i)}.z")
    return None


def after_geometry(inp):
    """The line weight's, the revision's and the layer's refusal, or None."""
    weight = inp.get("lineWeight")
    if weight is not None and not 0 <= weight <= 100:
        return ("invalid_line_weight", LINE_WEIGHT, "lineWeight")
    revision = inp.get("expectedRevision")
    if revision is not None and not re.fullmatch(r"0|[1-9][0-9]*", revision):
        return ("invalid_revision", REVISION.format(r=revision), "expectedRevision")
    found = next(x for x in SETUP["layers"] if x["id"] == inp["layerId"])
    if found["locked"]:
        return ("layer_locked", LOCKED.format(name=found["name"]), "layerId")
    return None


def warnings_of(inp):
    found = next(x for x in SETUP["layers"] if x["id"] == inp["layerId"])
    if not found["visible"]:
        return [{"code": "layer_hidden", "message": HIDDEN.format(name=found["name"]), "path": "layerId"}]
    return []


def zs_of(points):
    """The `pts.z` a reader of the object finds: each point's Z, null when no point has one."""
    return [p.get("z") for p in points] if "z" in points[0] else None


def case(name, inp, problem, fields, non_finite=None, undo=False):
    """A case of one step that writes the object (id 1) with `fields` or is refused with `problem`; with `undo`, the
    step taken back and done again."""
    if problem:
        step = {"op": "execute", "input": inp,
                "result": {"status": "failed",
                           "error": {"code": problem[0], "message": problem[1], "path": problem[2]}},
                "expect": {"ids": [], "canUndo": False, "dirty": False, "revision": "same"}}
        steps = [step]
    else:
        step = {"op": "execute", "input": inp,
                "result": {"status": "completed", "output": {"uid": "$uid", "id": 1, "revision": "$current"},
                           "warnings": warnings_of(inp)},
                "expect": {"ids": [1], "fields": {"1": fields}, "canUndo": True, "canRedo": False, "dirty": True,
                           "revision": "changed"}}
        steps = [step]
        if undo:
            steps += [
                {"op": "captureUid", "id": 1, "as": "created"},
                {"op": "undo", "returns": "Ekle",
                 "expect": {"ids": [], "canUndo": False, "canRedo": True, "dirty": True, "revision": "changed"}},
                {"op": "redo", "returns": "Ekle",
                 "expect": {"ids": [1], "fields": {"1": fields}, "uids": {"1": "created"}, "canUndo": True,
                            "canRedo": False, "revision": "changed"}},
            ]
    if non_finite:
        steps[0]["nonFinite"] = non_finite
    return {"name": name, "steps": steps}


# ── Çizgi ──────────────────────────────────────────────────────────────────────────────────────────────────────────

LINE_WHOSE = ["Başlangıç noktasının", "Bitiş noktasının"]
LINE_AT = ["a", "b"]


def line(name, a, b, non_finite=None, undo=False, **more):
    inp = {"layerId": "yapi", "a": a, "b": b, **more}
    problem = (first_problem([a, b], lambda i: LINE_WHOSE[i], lambda i: LINE_AT[i], non_finite or {})
               or after_geometry(inp))
    return case(name, inp, problem, {"a.z": a.get("z"), "b.z": b.get("z")}, non_finite, undo)


def line_cases():
    return [
        line("iki ucu z'li çizgi Z'leriyle yazılır, tek adımda geri alınır ve yinelenir", pt(10, 10, 12.5),
             pt(30, 22.5, 3.25), undo=True),
        line("z'siz çizgi önceki gibi XY yazılır", pt(10, 10), pt(30, 22.5)),
        line("sıfır ve eksi z de Z'dir", pt(10, 10, 0), pt(30, 22.5, -2.5)),
        line("büyük ve küçük Z'ler olduğu gibi", pt(10, 10, 8848.86), pt(30, 22.5, -430.5)),
        line("iki ucu aynı Z'li çizgi", pt(10, 10, 5), pt(30, 22.5, 5)),
        line("başlangıcı z'li bitişi z'siz çizgi reddedilir", pt(10, 10, 5), pt(30, 22.5)),
        line("başlangıcı z'siz bitişi z'li çizgi reddedilir", pt(10, 10), pt(30, 22.5, 5)),
        line("z'si null uç reddedilir", pt(10, 10, None), pt(30, 22.5, 5)),
        line("bitişin z'si null olan çizgi reddedilir", pt(10, 10, 5), pt(30, 22.5, None)),
        line("iki ucun da z'si null: önce başlangıç", pt(10, 10, None), pt(30, 22.5, None)),
        line("başlangıcın z'si null, bitiş z'siz: önce null", pt(10, 10, None), pt(30, 22.5)),
        line("sonsuz z not_finite", pt(10, 10, 1), pt(30, 22.5, 0), {"b.z": "Infinity"}),
        line("NaN z not_finite", pt(10, 10, 0), pt(30, 22.5, 1), {"a.z": "NaN"}),
        line("bir uçta önce x, sonra z", pt(10, 10, 0), pt(30, 22.5, 1), {"a.z": "NaN", "a.x": "NaN"}),
        line("başlangıcın z'si bitişin x'inden önce", pt(10, 10, 0), pt(30, 22.5, 1), {"b.x": "NaN", "a.z": "NaN"}),
        line("sonlu olmayan z, karışık uçlardan önce söylenir", pt(10, 10, 0), pt(30, 22.5), {"a.z": "-Infinity"}),
        line("uçların Z'si kalınlıktan önce denetlenir", pt(10, 10, 1), pt(30, 22.5), lineWeight=200),
        line("uçların Z'si sürümden önce denetlenir", pt(10, 10, 1), pt(30, 22.5), expectedRevision="012"),
        line("z'li çizginin kalınlığı yine denetlenir", pt(10, 10, 1), pt(30, 22.5, 2), lineWeight=200),
        line("uçların Z'si katmandan önce denetlenir", pt(10, 10), pt(30, 22.5, 1), layerId="kilitli"),
        line("z'li çizgi kilitli katmana yazılmaz", pt(10, 10, 1), pt(30, 22.5, 2), layerId="kilitli"),
        line("z'li çizgi gizli katmana uyarıyla yazılır", pt(10, 10, 1), pt(30, 22.5, 2), layerId="gizli"),
    ]


# ── Çoklu çizgi ────────────────────────────────────────────────────────────────────────────────────────────────────

def polyline(name, points, closed=False, non_finite=None, undo=False, **more):
    inp = {"layerId": "yapi", "pts": points, **({"closed": True} if closed else {}), **more}
    nf = non_finite or {}
    n = len(points)
    problem = None
    if n < 2:
        problem = ("too_few_points", TOO_FEW_POINTS.format(n=n), "pts")
    problem = problem or first_problem(points, lambda i: f"{i + 1}. noktanın", lambda i: f"pts[{i}]", nf)
    edges = n if closed else n - 1
    bulges = more.get("bulges")
    if not problem and bulges is not None and len(bulges) != edges:
        problem = ("bulge_count", BULGE_COUNT.format(n=n, edges=edges, b=len(bulges)), "bulges")
    for i in range(len(bulges or [])):
        if not problem and f"bulges[{i}]" in nf:
            problem = ("not_finite", f"{i + 1}. kenarın yay değeri sonlu bir sayı değil (NaN ya da sonsuz). Düz kenar "
                       "için 0, yay için tan(açı/4) verin.", f"bulges[{i}]")
    problem = problem or after_geometry(inp)
    return case(name, inp, problem, {"pts.z": zs_of(points) if points else None}, non_finite, undo)


def polyline_cases():
    return [
        polyline("her noktası z'li çoklu çizgi Z'leriyle yazılır, tek adımda geri alınır ve yinelenir",
                 [pt(0, 0, 1.5), pt(20, 0, 3.25), pt(20, 12.5, 7)], undo=True),
        polyline("z'siz çoklu çizgi önceki gibi XY yazılır", [pt(0, 0), pt(20, 0), pt(20, 12.5)]),
        polyline("iki noktalı z'li çoklu çizgi", [pt(0, 0, 1), pt(20, 0, 2)]),
        polyline("kapalı çoklu çizgi de Z'leriyle", [pt(0, 0, 2), pt(20, 0, 2), pt(20, 12.5, 4)], closed=True),
        polyline("yaylı kenarlı z'li çoklu çizgi", [pt(0, 0, 2), pt(20, 0, 2), pt(20, 12.5, 4)], bulges=[0, 0.5]),
        polyline("ikinci noktası z'siz liste reddedilir", [pt(0, 0, 1.5), pt(20, 0), pt(20, 12.5, 7)]),
        polyline("ilki z'siz üçüncüsü z'li liste reddedilir", [pt(0, 0), pt(20, 0), pt(20, 12.5, 7)]),
        polyline("kapalı çoklu çizginin karışık listesi reddedilir", [pt(0, 0, 1), pt(20, 0, 1), pt(20, 12.5)],
                 closed=True),
        polyline("z'si null nokta reddedilir", [pt(0, 0, 1.5), pt(20, 0, None), pt(20, 12.5, 7)]),
        polyline("ilk noktanın z'si null", [pt(0, 0, None), pt(20, 0, 1), pt(20, 12.5, 7)]),
        polyline("son noktanın z'si null", [pt(0, 0, 1), pt(20, 0, 1), pt(20, 12.5, None)]),
        polyline("sonsuz z not_finite", [pt(0, 0, 1.5), pt(20, 0, 3), pt(20, 12.5, 0)],
                 non_finite={"pts[2].z": "-Infinity"}),
        polyline("önceki noktanın z'si sonraki noktanın x'inden önce", [pt(0, 0, 1.5), pt(20, 0, 3), pt(20, 12.5, 0)],
                 non_finite={"pts[2].x": "NaN", "pts[1].z": "NaN"}),
        polyline("tek nokta: önce nokta sayısı, sonra Z", [pt(0, 0, None)]),
        polyline("Z'ler yay sayısından önce denetlenir", [pt(0, 0, 1), pt(20, 0), pt(20, 12.5, 7)], bulges=[0]),
        polyline("noktanın sonsuz z'si yayınkinden önce", [pt(0, 0, 1), pt(20, 0, 2), pt(20, 12.5, 7)],
                 bulges=[0, 0.5], non_finite={"bulges[0]": "NaN", "pts[2].z": "NaN"}),
        polyline("z'li çoklu çizginin yay sayısı yine denetlenir", [pt(0, 0, 1), pt(20, 0, 2), pt(20, 12.5, 7)],
                 bulges=[0]),
        polyline("Z'ler kalınlıktan önce denetlenir", [pt(0, 0, 1), pt(20, 0), pt(20, 12.5, 7)], lineWeight=-1),
        polyline("Z'ler katmandan önce denetlenir", [pt(0, 0), pt(20, 0, 3), pt(20, 12.5)], layerId="kilitli"),
        polyline("z'li çoklu çizgi kilitli katmana yazılmaz", [pt(0, 0, 1), pt(20, 0, 2), pt(20, 12.5, 7)],
                 layerId="kilitli"),
        polyline("z'li çoklu çizgi gizli katmana uyarıyla yazılır", [pt(0, 0, 1), pt(20, 0, 2), pt(20, 12.5, 7)],
                 layerId="gizli"),
    ]


# ── Kapalı alan ────────────────────────────────────────────────────────────────────────────────────────────────────

OUTER_Z = [pt(0, 0, 10), pt(40, 0, 10), pt(40, 30, 12), pt(0, 30, 12)]
OUTER = [pt(0, 0), pt(40, 0), pt(40, 30), pt(0, 30)]
HOLE_Z = [pt(10, 10, 11), pt(20, 10, 11), pt(20, 20, 11)]
HOLE = [pt(10, 10), pt(20, 10), pt(20, 20)]


def ring_problem(points, bulges, whose, at, nf, too_few):
    """A ring's refusal by the contract's order: its corners' count, its corners, its bulges' count."""
    n = len(points)
    if n < 3:
        return too_few(n)
    problem = first_problem(points, whose, lambda i: f"{at}[{i}]", nf)
    if not problem and bulges is not None and len(bulges) != n:
        problem = ("bulge_count", AREA_BULGE_COUNT.format(n=n, b=len(bulges)), at.replace("pts", "bulges"))
    return problem


def polygon(name, points, holes=None, rules=None, non_finite=None, undo=False, **more):
    inp = {"layerId": "yapi", "pts": points, **more}
    if holes is not None:
        inp["holes"] = [{"pts": h} for h in holes]
    if rules is not None:
        inp["rules"] = rules
    nf = non_finite or {}
    problem = ring_problem(points, more.get("bulges"), lambda i: f"{i + 1}. köşenin", "pts", nf,
                           lambda n: ("too_few_corners", TOO_FEW_CORNERS.format(n=n), "pts"))
    for h, hole in enumerate(holes or []):
        # A hole's null `z` is a missing one (decision 52).
        hole = [{k: v for k, v in q.items() if not (k == "z" and v is None)} for q in hole]
        problem = problem or ring_problem(
            hole, None, lambda i, h=h: f"{h + 1}. deliğin {i + 1}. köşesinin", f"holes[{h}].pts", nf,
            lambda n, h=h: ("too_few_corners", TOO_FEW_HOLE.format(h=h + 1, n=n), f"holes[{h}].pts"))
    with_z = "z" in points[0]
    for h, hole in enumerate(holes or []):
        if not problem and ("z" in hole[0]) != with_z:
            this, outer = ("yok", "var") if with_z else ("var", "yok")
            problem = ("invalid_input", HOLE_DIM.format(h=h + 1, this=this, outer=outer), f"holes[{h}].pts")
    problem = problem or after_geometry(inp)
    fields = {"pts.z": zs_of(points)}
    if holes is not None:
        fields["holes"] = [{"pts": h} for h in holes]
    return case(name, inp, problem, fields, non_finite, undo)


def polygon_cases():
    return [
        polygon("her köşesi z'li alan Z'leriyle yazılır, tek adımda geri alınır ve yinelenir", OUTER_Z, undo=True),
        polygon("z'siz alan önceki gibi XY yazılır", OUTER),
        polygon("z'li alanın z'li deliği Z'leriyle yazılır", OUTER_Z, holes=[HOLE_Z]),
        polygon("z'siz alanın z'siz deliği", OUTER, holes=[HOLE]),
        polygon("yaylı kenarlı z'li alan", OUTER_Z, bulges=[0, 0.25, 0, 0]),
        polygon("z'li alanın z'siz deliği reddedilir", OUTER_Z, holes=[HOLE]),
        polygon("z'siz alanın z'li deliği reddedilir", OUTER, holes=[HOLE_Z]),
        polygon("ikinci deliği z'siz alan reddedilir", OUTER_Z, holes=[HOLE_Z, HOLE]),
        polygon("deliğin ikinci köşesinin z'si yok: köşesinde reddedilir", OUTER_Z,
                holes=[[HOLE_Z[0], {k: v for k, v in HOLE_Z[1].items() if k != "z"}, *HOLE_Z[2:]]]),
        polygon("deliğin üçüncü köşesinin z'si boş: köşesinde reddedilir", OUTER_Z,
                holes=[[*HOLE_Z[:2], {**HOLE_Z[2], "z": None}, *HOLE_Z[3:]]]),
        polygon("üçüncü köşesi z'siz alan reddedilir", [pt(0, 0, 10), pt(40, 0, 10), pt(40, 30), pt(0, 30, 12)]),
        polygon("köşenin z'si null", [pt(0, 0, 10), pt(40, 0, None), pt(40, 30, 12), pt(0, 30, 12)]),
        polygon("deliğin köşesinin z'si null", OUTER_Z, holes=[[pt(10, 10, 11), pt(20, 10, 11), pt(20, 20, None)]]),
        polygon("deliğin sonsuz z'si not_finite", OUTER_Z, holes=[HOLE_Z],
                non_finite={"holes[0].pts[1].z": "Infinity"}),
        polygon("köşenin NaN z'si not_finite", OUTER_Z, non_finite={"pts[3].z": "NaN"}),
        polygon("dış halkanın sonsuz z'si deliğin boyutundan önce", OUTER_Z, holes=[HOLE],
                non_finite={"pts[0].z": "Infinity"}),
        polygon("iki köşe: önce köşe sayısı, sonra Z", [pt(0, 0, 10), pt(40, 0)]),
        polygon("deliğin iki köşesi: önce sayısı", OUTER_Z, holes=[[pt(10, 10, 11), pt(20, 10, 11)]]),
        polygon("Z'ler yay sayısından önce denetlenir", [pt(0, 0, 10), pt(40, 0), pt(40, 30, 12), pt(0, 30, 12)],
                bulges=[0]),
        polygon("z'li alanda çakışma kuralı komşusuz alanı Z'leriyle yazar", OUTER_Z, rules={"avoid": ["komsu"]}),
        polygon("z'li alanda topoloji komşusuz alanı Z'leriyle yazar", OUTER_Z, rules={"topology": True}),
        polygon("z'siz alanın kuralı önceki gibi uygulanır", OUTER, rules={"avoid": ["komsu"]}),
        polygon("z'li alanda boş kural hiçbir şeyi değiştirmez", OUTER_Z, rules={}),
        polygon("z'li alanda topolojisiz köşe paylaşımı da boş kuraldır", OUTER_Z, rules={"points": True}),
        polygon("kurallı z'li alan da kilitli katmana yazılmaz", OUTER_Z, rules={"topology": True}, layerId="kilitli"),
        polygon("z'li alan kilitli katmana yazılmaz", OUTER_Z, layerId="kilitli"),
        polygon("z'li alan gizli katmana uyarıyla yazılır", OUTER_Z, layerId="gizli"),
    ]


# ── Kapalı alan, Çakışma ve Topoloji Z'li alanda (decision 50) ───────────────────────────────────────────────────

def square(e0, n0, e1, n1, z=None):
    """The corners of the box from (e0, n0) to (e1, n1), counter-clockwise from its south-west corner; `z(e, n)` gives
    each its Z."""
    corners = [(e0, n0), (e1, n0), (e1, n1), (e0, n1)]
    return [pt(e, n, z(e, n)) if z else pt(e, n) for e, n in corners]


def neighbour(i, pts, layer="komsu"):
    return {"kind": "polygon", "id": i, "layerId": layer, "attrs": {}, "pts": pts}


def corners(points):
    """A shape's corners as the runner sorts them: east, then north; with the Z after them where they have one."""
    out = [[p["x"], p["y"]] + ([p["z"]] if "z" in p else []) for p in points]
    return sorted(out, key=lambda c: (c[0], c[1]))


def ruled(name, neighbours, points, rules, problem=None, warnings=(), shapes=None, holes=None):
    """A case on a drawing of its own (`neighbours` in it) writing the area with `rules`: refused with `problem`, or
    written as the object after the neighbours with `shapes` (each object's corners with their Zs, its net area, its
    parts and holes)."""
    setup = {**SETUP, "entities": neighbours}
    inp = {"layerId": "yapi", "pts": points, "rules": rules}
    if holes is not None:
        inp["holes"] = [{"pts": h} for h in holes]
    new = len(neighbours) + 1
    ids = [n["id"] for n in neighbours]
    if problem:
        step = {"op": "execute", "input": inp,
                "result": {"status": "failed",
                           "error": {"code": problem[0], "message": problem[1], "path": problem[2]}},
                "expect": {"ids": ids, "canUndo": False, "dirty": False, "revision": "same"}}
    else:
        step = {"op": "execute", "input": inp,
                "result": {"status": "completed", "output": {"uid": "$uid", "id": new, "revision": "$current"},
                           "warnings": list(warnings)},
                "expect": {"ids": ids + [new], "shapes": shapes, "canUndo": True, "dirty": True,
                           "revision": "changed"}}
    return {"name": name, "setup": setup, "steps": [step]}


def shape(points, area, holes=()):
    return {"corners": corners(list(points) + [p for h in holes for p in h]), "area": area, "parts": 1,
            "holes": len(holes)}


def rules_z_cases():
    rising = lambda e, n: 20 + n          # the neighbour's Z: 20 at its south edge, a metre a metre northward
    by_east = lambda e, n: e              # the area's Z: its east coordinate
    level = lambda e, n: 5
    # The new area (0, 2)–(15, 6), its Zs its east coordinate; the neighbour (10, 0)–(20, 10) takes its east third.
    area = square(0, 2, 15, 6, by_east)
    left = lambda z2, z6: [pt(0, 2, 0), pt(10, 2, z2), pt(10, 6, z6), pt(0, 6, 0)]
    clipped = {"code": "area_clipped", "message": CLIPPED.format(n=1), "path": "rules.avoid"}
    return [
        # The cut's corners lie on the neighbour's west edge (10, 0)–(10, 10): its Z there, 20 + 2 and 20 + 6.
        ruled("Z'li alan Z'li komşudan kaçınır: kesimin köşeleri komşunun kenarının Z'sini alır",
              [neighbour(1, square(10, 0, 20, 10, rising))], area, {"avoid": ["komsu"]},
              warnings=[clipped], shapes={"2": shape(left(22, 26), 40)}),
        # An XY neighbour gives no Z: the corners lie on the area's own edges too, their Z there its east coordinate.
        ruled("Z'li alan Z'siz komşudan kaçınır: kesimin köşeleri alanın kendi kenarının Z'sini alır",
              [neighbour(1, square(10, 0, 20, 10))], area, {"avoid": ["komsu"]},
              warnings=[clipped], shapes={"2": shape(left(10, 10), 40)}),
        # A Z'li neighbour inside the area leaves a hole: its corners keep their Zs (7).
        ruled("Z'li alanın içindeki Z'li komşu delik olur, köşeleri kendi Z'lerini tutar",
              [neighbour(1, square(5, 3, 8, 5, lambda e, n: 7))], area, {"avoid": ["komsu"]},
              warnings=[clipped],
              shapes={"2": shape(area, 54, holes=[square(5, 3, 8, 5, lambda e, n: 7)])}),
        # An XY neighbour inside: the hole's four corners would have no Z.
        ruled("Z'li alanın içindeki Z'siz komşunun köşeleri Z'siz kalacağı için reddedilir",
              [neighbour(1, square(5, 3, 8, 5))], area, {"avoid": ["komsu"]},
              problem=("invalid_input", NO_Z_CORNERS.format(n=4), "rules.avoid")),
        # Topoloji: the area (0, 2)–(10, 6) at 5 m; its east corners lie on the neighbour's west edge, which takes them
        # at its Z there (22, 26); the area keeps its own.
        ruled("Topoloji: Z'li komşu yeni alanın köşelerini kendi kenarının Z'siyle alır",
              [neighbour(1, square(10, 0, 20, 10, rising))], square(0, 2, 10, 6, level), {"topology": True},
              warnings=[{"code": "corners_joined", "message": GIVEN.format(n=1, k=2), "path": "rules.topology"}],
              shapes={"1": shape(square(10, 0, 20, 10, rising) + [pt(10, 2, 22), pt(10, 6, 26)], 100),
                      "2": shape(square(0, 2, 10, 6, level), 40)}),
        # The area (0, -5)–(10, 15) at 5 m takes the neighbour's corners (10, 0) and (10, 10) with their Zs, 20 and 30.
        ruled("Topoloji: Z'li alan Z'li komşunun köşelerini onların Z'siyle alır",
              [neighbour(1, square(10, 0, 20, 10, rising))], square(0, -5, 10, 15, level), {"topology": True},
              warnings=[{"code": "corners_joined", "message": TAKEN.format(k=2), "path": "rules.topology"}],
              shapes={"2": shape(square(0, -5, 10, 15, level) + [pt(10, 0, 20), pt(10, 10, 30)], 200)}),
        # An XY neighbour's corners: the area's edge (10, -5)–(10, 15), its Z its north coordinate, gives 0 and 10.
        ruled("Topoloji: Z'li alan Z'siz komşunun köşelerini kendi kenarının Z'siyle alır",
              [neighbour(1, square(10, 0, 20, 10))], square(0, -5, 10, 15, lambda e, n: n), {"topology": True},
              warnings=[{"code": "corners_joined", "message": TAKEN.format(k=2), "path": "rules.topology"}],
              shapes={"2": shape(square(0, -5, 10, 15, lambda e, n: n) + [pt(10, 0, 0), pt(10, 10, 10)], 200)}),
    ]


def command_file(command, title, cases):
    return {
        "format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1,
        "title": title,
        "note": "ADR 9407 §1 ve karar 35: yeni nesne XY ya da XYZ'dir; her noktası sonlu bir z taşır ya da hiçbiri. "
                "Kural ve beklenenler scripts/fixtures/create_z_cases.py'de KentOS kodu olmadan yazılmıştır.",
        "setup": SETUP, "cases": cases,
    }


def outputs():
    d = ROOT / "fixtures/commands/v1"
    return {
        d / "cad.line.create.z.json": command_file("cad.line.create", "Çizgi oluştur: uçların Z'leri", line_cases()),
        d / "cad.polyline.create.z.json": command_file(
            "cad.polyline.create", "Çoklu çizgi oluştur: noktaların Z'leri", polyline_cases()),
        d / "cad.polygon.create.z.json": command_file(
            "cad.polygon.create", "Kapalı alan oluştur: köşelerin ve deliklerin Z'leri",
            polygon_cases() + rules_z_cases()),
    }


def main():
    check = "--check" in sys.argv[1:]
    bad = 0
    for path, data in outputs().items():
        text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
        if check:
            if not path.exists() or path.read_text("utf-8") != text:
                print(f"{path.relative_to(ROOT)}: güncel değil", file=sys.stderr)
                bad = 1
            else:
                print(f"{path.relative_to(ROOT)}: {len(data['cases'])} durum, güncel.")
        else:
            path.write_text(text, encoding="utf-8")
            print(f"{path.relative_to(ROOT)}: {len(data['cases'])} durum, yazıldı.")
    return bad


if __name__ == "__main__":
    sys.exit(main())
