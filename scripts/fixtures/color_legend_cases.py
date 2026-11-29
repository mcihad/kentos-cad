"""The shared cases of cad.legends.colors (Renk planı lejandı, docs/adr/8176 §3.3).

    python3 scripts/fixtures/color_legend_cases.py           # writes the file
    python3 scripts/fixtures/color_legend_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.legends.colors.json. The checks, their order, codes, paths and messages are written
here by hand from the ADR; the layer's and the revision's are every create command's. What the command draws is worked
out here without KentOS code:

- the rows (docs/adr/8176 §2): under Kullanım each room's group as the ADR reads its name or its written use (the
  names these cases use are read by hand below: `GROUP`), in the groups' order, then the uses no group reads as
  written (folded, sorted; the first writing's words), then Diğer; under Bağımsız bölüm the program's units in their
  order (an annex its unit's), Ortak alanlar, Dış alanlar, then Bölüme atanmamış, unfilled. A row's rooms and their
  area (each room a rectangle: its width times its depth);
- the objects (§3.3), in the text's height h on paper times the drawing's scale over 1000 (H): the title 1.2H high,
  its top left at `at`; row i's swatch filled in its colour (a solid hatch, none for an unfilled row), then its
  closed outline 4H wide and 2H high, its top 2.4H + 3H·i below, then its words H high, their left middle 5H right of
  `at` and H below the swatch's top; then the total's words a row below the last. Every object carries the attribute
  “Renk planı”: the title “başlık”, a row's objects its words, the total “toplam”. An area is written with two
  decimals and a comma (“36,40 m²”);
- the old legend (every object carrying “Renk planı”) is taken away first, in the same undo step “Renk planı lejandı”.

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in the tree
from affine_reference import assert_no_negative_zero  # noqa: E402  (beside this file)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
COMMAND = "cad.legends.colors"
PLOT = 100
ATTR = "Renk planı"
STEP = "Renk planı lejandı"
style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}

# The groups a room's name or use reads as (docs/adr/8176 §2), in the legend's order, and their colours.
GROUPS = [("Oturma", "#FDB462"), ("Yatma", "#BEBADA"), ("Mutfak", "#FB8072"), ("Islak hacim", "#80B1D3"),
          ("Dolaşım", "#FFFFB3"), ("Teknik hacim", "#BC80BD"), ("Açık alan", "#B3DE69"), ("Şaft ve boşluk", "#D9D9D9")]
OTHER = ("Diğer", "#FCCDE5")
# The colours of the values a scheme takes as written, in turn (§2).
PALETTE = ["#8DD3C7", "#FFED6F", "#BEBADA", "#FB8072", "#80B1D3", "#FDB462", "#CCEBC5", "#FCCDE5", "#BC80BD", "#E5C494"]
COMMON = ("Ortak alanlar", "#D9D9D9")
OUTDOOR = ("Dış alanlar", "#B3DE69")
NO_UNIT = "Bölüme atanmamış"
# The names these cases' rooms have, read by hand as the ADR reads them: a living room, a bedroom, the kitchen, the
# wet rooms, the passages, a technical room, an outdoor room; a void is a shaft whatever its name.
GROUP = {"Salon": "Oturma", "Yatak odası": "Yatma", "Mutfak": "Mutfak", "Banyo": "Islak hacim", "WC": "Islak hacim",
         "Giriş holü": "Dolaşım", "Kazan dairesi": "Teknik hacim", "Balkon": "Açık alan"}


def layer(i, name, visible=True, locked=False, kind="layer", children=()):
    return {"id": i, "name": name, "type": kind, "visible": visible, "locked": locked, "expanded": True, "style": style,
            "children": list(children)}


def plain(v):
    return int(v) if float(v).is_integer() else v


def P(x, y):
    return {"x": plain(x), "y": plain(y)}


def uid(i):
    return "0192f5a1-8176-7000-8000-%012x" % i


def room(x, w, d, level, name=None, usage=None, unit=None, void=False):
    """A room `w` × `d` m with its lower left at (x, 0)."""
    # Its boundary as the file holds it: decimals (a room's parts are kept as written).
    q = lambda x, y: {"x": float(x), "y": float(y)}  # noqa: E731
    r = {"kind": "space", "layerId": "mimari", "attrs": {},
         "parts": [{"outer": {"pts": [q(x, 0), q(x + w, 0), q(x + w, d), q(x, d)]}}], "arch": {"level": level}}
    for k, v in (("name", name), ("usage", usage), ("unit", unit)):
        if v is not None:
            r[k] = v
    if void:
        r["void"] = True
    r["_area"] = w * d
    return r


# Zemin kat: one of each group, two rooms used as an archive (written twice, folded alike), an office, a room of no
# group; 1. kat: a living room and a bedroom; Çatı katı: no room.
ROOMS = [
    room(0, 6, 4, "zemin", "Salon"),
    room(6, 4, 3.5, "zemin", "Yatak odası"),
    room(10, 3, 3, "zemin", "Mutfak"),
    room(13, 2, 2.5, "zemin", "Banyo"),
    room(15, 1.5, 2, "zemin", "WC"),
    room(16.5, 1.5, 6, "zemin", "Giriş holü"),
    room(18, 2, 2, "zemin", "Kazan dairesi"),
    room(20, 4, 1.5, "zemin", "Balkon"),
    room(24, 2, 2, "zemin", "Asansör", void=True),
    room(26, 3, 4, "zemin", "Oda 7", usage="Arşiv"),
    room(29, 3, 2, "zemin", "Oda 8", usage="arşiv "),
    room(32, 4, 4, "zemin", "Oda 9", usage="Ofis"),
    room(36, 2, 1.5, "zemin", "Kiler"),
    room(0, 6, 4, "k1", "Salon"),
    room(6, 4, 4, "k1", "Yatak odası"),
]
LEVELS = [{"id": "zemin", "name": "Zemin kat", "elevation": 0.0, "height": 3.0},
          {"id": "k1", "name": "1. kat", "elevation": 3.0, "height": 3.0},
          {"id": "cati", "name": "Çatı katı", "elevation": 6.0, "height": 3.0}]
# A unit's kind is written only when it is not a plain unit (the contract's default).
UNITS = [{"id": "d1", "number": "D1", "name": "Daire 1"},
         {"id": "d2", "number": "D2"},
         {"id": "ortak", "number": "Ortak", "kind": "common"},
         {"id": "bahce", "number": "Bahçe", "kind": "outdoor"},
         {"id": "d1e", "number": "D1-E", "kind": "annex", "annexOf": "d1"}]
# Bağımsız bölüm: two units (D1 with its annex), the common and outdoor areas, a room in none.
UNIT_ROOMS = [
    room(0, 6, 4, "zemin", "Salon", unit="d1"),
    room(6, 4, 3, "zemin", "Salon", unit="d2"),
    room(10, 2, 5, "zemin", "Merdiven", unit="ortak"),
    room(12, 5, 4, "zemin", "Bahçe", unit="bahce"),
    room(17, 2, 2, "zemin", "Depo", unit="d1e"),
    room(19, 2, 3, "zemin", "Hol"),
]


def setup(rooms, scheme="usage", name="Renk planı", extra=()):
    ents = []
    for e in list(rooms) + list(extra):
        e = {k: v for k, v in e.items() if not k.startswith("_")}
        ents.append({"id": len(ents) + 1, **e})
    arch = {"levels": LEVELS, "program": {"units": UNITS}}
    if scheme is not None:
        arch["colorPlan"] = {"scheme": scheme}
    return {"format": "kentos.document", "version": 2, "name": name,
            "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                         "plotScale": PLOT, "workspace": "cad", "cadWork": "architecture", "arch": arch},
            "origin": {"x": 0, "y": 0},
            "layers": [layer("mimari", "Mimari"), layer("lejant", "Lejant"), layer("kilitli", "Kilitli", locked=True),
                       layer("gizli", "Gizli", visible=False),
                       layer("grup", "Grup", kind="group", children=[layer("alt", "Alt")])],
            "activeLayer": "mimari", "entities": ents, "uids": [uid(e["id"]) for e in ents],
            "styles": {"items": [], "categories": []}}


def fold(s):
    """A use's words as one: trimmed, Turkish lower case."""
    return s.strip().replace("I", "ı").replace("İ", "i").lower()


def usage_rows(rooms, level):
    uses = {}
    for r in rooms:
        u = (r.get("usage") or "").strip()
        if u and not r.get("void") and u not in GROUP and fold(u) not in uses:
            uses[fold(u)] = u
    order = {k: i for i, k in enumerate(sorted(uses))}
    rows = {}
    for r in rooms:
        if level is not None and r["arch"]["level"] != level:
            continue
        u = (r.get("usage") or "").strip()
        named = u or r.get("name")
        if r.get("void"):
            g = len(GROUPS) - 1
            key, label, color = (0, g), GROUPS[g][0], GROUPS[g][1]
        elif named in GROUP:
            g = [n for n, _ in GROUPS].index(GROUP[named])
            key, label, color = (0, g), GROUPS[g][0], GROUPS[g][1]
        elif u:
            i = order[fold(u)]
            key, label, color = (1, i), uses[fold(u)], PALETTE[i % len(PALETTE)]
        else:
            key, label, color = (2, 0), OTHER[0], OTHER[1]
        row = rows.setdefault((key, label), {"label": label, "color": color, "rooms": 0, "area": 0.0})
        row["rooms"] += 1
        row["area"] += r["_area"]
    return [rows[k] for k in sorted(rows)]


def unit_rows(rooms, level):
    by_id = {u["id"]: u for u in UNITS}
    plain_units = [u["id"] for u in UNITS if u.get("kind", "unit") == "unit"]
    rows = {}
    for r in rooms:
        if level is not None and r["arch"]["level"] != level:
            continue
        u = by_id.get(r.get("unit"))
        if u is not None and u.get("kind") == "annex":
            u = by_id.get(u.get("annexOf"), u)
        if u is None:
            key, label, color = (3, 0), NO_UNIT, None
        elif u.get("kind") == "common":
            key, (label, color) = (1, 0), COMMON
        elif u.get("kind") == "outdoor":
            key, (label, color) = (2, 0), OUTDOOR
        else:
            i = plain_units.index(u["id"])
            label = f"{u['number']} — {u['name']}" if u.get("name") else u["number"]
            key, color = (0, i), PALETTE[i % len(PALETTE)]
        row = rows.setdefault((key, label), {"label": label, "color": color, "rooms": 0, "area": 0.0})
        row["rooms"] += 1
        row["area"] += r["_area"]
    return [rows[k] for k in sorted(rows)]


def public(rows):
    out = []
    for r in rows:
        o = {"label": r["label"]}
        if r["color"] is not None:
            o["color"] = r["color"]
        o["rooms"], o["area"] = r["rooms"], float(r["area"])
        out.append(o)
    return out


def words(label, rooms, area):
    return f"{label} — {rooms} mahal, {area:.2f}".replace(".", ",") + " m²"


def drawn(rows, at, scheme_label, level_name, height=2.5):
    """The legend's objects, in the order they are drawn: (geometry, colour, what)."""
    h = height / 1000.0 * PLOT
    ax, ay = at

    def p(x, y):
        return P(ax + x, ay + y)

    def text(pt, words_, size, align):
        return {"kind": "text", "p": pt, "text": words_, "height": size, "rotation": 0.0, "align": align}

    title = f"Mahal renk planı: {scheme_label}" + (f" ({level_name})" if level_name else "")
    out = [(text(p(0.0, 0.0), title, 1.2 * h, "topLeft"), None, "başlık")]
    total_rooms, total_area = 0, 0.0
    for i, r in enumerate(rows):
        top = -(2.4 * h + 3.0 * h * i)
        ring = [p(0.0, top - 2.0 * h), p(4.0 * h, top - 2.0 * h), p(4.0 * h, top), p(0.0, top)]
        if r["color"] is not None:
            out.append(({"kind": "hatch", "ring": ring, "pattern": {"type": "solid", "angle": 0.0, "spacing": 1.0}},
                        r["color"], r["label"]))
        out.append(({"kind": "polyline", "pts": ring, "closed": True}, None, r["label"]))
        out.append((text(p(5.0 * h, top - h), words(r["label"], r["rooms"], r["area"]), h, "middleLeft"), None,
                    r["label"]))
        total_rooms += r["rooms"]
        total_area += r["area"]
    total_top = -(2.4 * h + 3.0 * len(rows) * h)
    out.append((text(p(5.0 * h, total_top - h), words("Toplam", total_rooms, total_area), h, "middleLeft"), None,
                "toplam"))
    return out


def as_entity(obj, eid, layer_id):
    geometry, color, what = obj
    e = {"kind": geometry["kind"], "id": eid, "layerId": layer_id, "attrs": {ATTR: what}}
    if color is not None:
        e["color"] = color
    e.update({k: v for k, v in geometry.items() if k != "kind"})
    return e


def as_new(obj):
    geometry, color, what = obj
    o = {"geometry": geometry}
    if color is not None:
        o["color"] = color
    o["attrs"] = {ATTR: what}
    return o


ZEMIN = usage_rows(ROOMS, "zemin")
SETUP = setup(ROOMS)
IDS = [e["id"] for e in SETUP["entities"]]
NEXT = len(IDS) + 1
AT = (40, 8)
UNCHANGED = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
# An old legend: its title and a row's outline, on the legends' layer, or on the locked one.
OLD = [{"kind": "text", "layerId": "lejant", "attrs": {ATTR: "başlık"}, "p": P(60, 8), "text": "Mahal renk planı: Kullanım",
        "height": 0.3, "rotation": 0.0, "align": "topLeft"},
       {"kind": "polyline", "layerId": "lejant", "attrs": {ATTR: "Oturma"},
        "pts": [P(60, 7), P(61, 7), P(61, 7.5), P(60, 7.5)], "closed": True}]


def inp(at=AT, layer_id="lejant", **extra):
    return {"at": P(*at), "layerId": layer_id, **extra}


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    e = {"code": code, "message": message}
    if path is not None:
        e["path"] = path
    return {"status": "failed", "error": e}


def refused(name, input_, code, message, path, non_finite=None, setup_=None):
    step = {"op": "execute", "input": input_}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = failed(code, message, path)
    if setup_ is None:
        step["expect"] = UNCHANGED
    else:
        step["expect"] = {"ids": [e["id"] for e in setup_["entities"]], "canUndo": False, "dirty": False,
                          "revision": "same"}
    case = {"name": name, "steps": [step]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def placed(name, input_, rows, level_name, scheme="Kullanım", height=2.5, layer_id="lejant", warnings=(),
           setup_=None, removed=()):
    """Drawn on `setup_` (the shared one): the new objects after its own, the old legend's (`removed`, their ids)
    taken away; undo brings the drawing back."""
    s = setup_ or SETUP
    ids = [e["id"] for e in s["entities"]]
    objs = drawn(rows, (input_["at"]["x"], input_["at"]["y"]), scheme, level_name, height)
    first = len(ids) + 1
    new = list(range(first, first + len(objs)))
    output = {"rows": public(rows), "created": ["$uidOf:%d" % i for i in new]}
    if removed:
        output["removed"] = [uid(i) for i in removed]
    output["revision"] = "$current"
    case = {"name": name, "steps": [
        {"op": "execute", "input": input_, "result": completed(output, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new,
                    "entities": {str(i): as_entity(o, i, layer_id) for i, o in zip(new, objs)},
                    "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def cases():
    every = usage_rows(ROOMS, None)
    upper = usage_rows(ROOMS, "k1")
    # Zemin kat: each group once, Arşiv (two rooms, written twice), Ofis, then Diğer (Kiler reads as no group).
    assert [r["label"] for r in ZEMIN] == ["Oturma", "Yatma", "Mutfak", "Islak hacim", "Dolaşım", "Teknik hacim",
                                           "Açık alan", "Şaft ve boşluk", "Arşiv", "Ofis", "Diğer"]
    assert [r["rooms"] for r in ZEMIN] == [1, 1, 1, 2, 1, 1, 1, 1, 2, 1, 1]
    units = unit_rows(UNIT_ROOMS, None)
    assert [r["label"] for r in units] == ["D1 — Daire 1", "D2", "Ortak alanlar", "Dış alanlar", NO_UNIT]
    unit_setup = setup(UNIT_ROOMS, "unit", "Bağımsız bölümler")
    old = setup(ROOMS, extra=OLD, name="Eski lejantlı")
    old_ids = [len(ROOMS) + 1, len(ROOMS) + 2]
    locked_old = setup(ROOMS, extra=[{**o, "layerId": "kilitli"} for o in OLD], name="Eski lejant kilitli katmanda")
    out = [
        placed("Zemin katın lejandı: on bir satır, toplam; adım “Renk planı lejandı”", inp(level="zemin"), ZEMIN,
               "Zemin kat"),
        placed("Kat verilmezse bütün mahaller; başlıkta kat yok", inp(), every, None),
        placed("1. katın lejandı", inp(level="k1"), upper, "1. kat"),
        placed("Yazı 3,5 mm", inp(level="zemin", height=3.5), ZEMIN, "Zemin kat", height=3.5),
        placed("Gizli katmana uyarıyla", inp(layer_id="gizli", level="k1"), upper, "1. kat", layer_id="gizli",
               warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
        placed("Grubun içindeki katmana", inp(layer_id="alt", level="k1"), upper, "1. kat", layer_id="alt"),
        placed("Bağımsız bölüm: bölümler sırasıyla, ek bölüm bölümünün; bölümsüz mahal dolgusuz", inp(), units, None,
               scheme="Bağımsız bölüm", setup_=unit_setup),
        placed("Eski lejant önce kaldırılır: çizimde tek lejant", inp(level="k1"), upper, "1. kat", setup_=old,
               removed=old_ids),
    ]
    # Drawn twice: the second takes the first away.
    first = drawn(upper, AT, "Kullanım", "1. kat")
    n = len(first)
    again = (10, -20)
    second = drawn(upper, again, "Kullanım", "1. kat")
    out.append({"name": "Yeniden çizilince eskisinin yerini alır", "steps": [
        {"op": "execute", "input": inp(level="k1"), "result": "$any"},
        {"op": "execute", "input": inp(again, level="k1"), "result": "$any",
         "expect": {"ids": IDS + list(range(NEXT + n, NEXT + 2 * n)),
                    "entities": {str(NEXT + n + i): as_entity(o, NEXT + n + i, "lejant") for i, o in enumerate(second)}}},
        {"op": "undo", "returns": STEP, "expect": {"ids": IDS + list(range(NEXT, NEXT + n))}},
    ]})
    out.append({"name": "Plan: satırlar, çizilecek nesneler, kaldırılacak eski lejant; hiçbir şey yazılmaz",
                "setup": old, "steps": [
                    {"op": "plan", "input": inp(level="k1"),
                     "result": completed({"rows": public(upper), "objects": [as_new(o) for o in first],
                                          "removed": [uid(i) for i in old_ids], "revision": "$current"}),
                     "expect": {"ids": [e["id"] for e in old["entities"]], "canUndo": False, "dirty": False,
                                "revision": "same"}}]})
    out.append({"name": "Plan: eski lejant yoksa kaldırılacak yok", "steps": [
        {"op": "plan", "input": inp(level="zemin"),
         "result": completed({"rows": public(ZEMIN), "objects": [as_new(o) for o in drawn(ZEMIN, AT, "Kullanım", "Zemin kat")],
                              "revision": "$current"}),
         "expect": UNCHANGED}]})
    out += [
        refused("Renk planı kapalı", inp(level="zemin"), "no_color_plan",
                "Renk planı kapalı: önce Mahal ▸ Renk planı'ndan bir şema seçin.", None,
                setup_=setup(ROOMS, None, "Renk planı yok")),
        refused("Olmayan kat", inp(level="k9"), "level_not_found",
                "Projede “k9” kimlikli kat yok; projenin katlarından birini verin.", "level"),
        refused("Katta mahal yok", inp(level="cati"), "no_spaces",
                "Bu katta mahal yok: renk planının lejandı mahallerden yapılır.", None),
        refused("Eski lejant kilitli katmanda: hiçbir şey kaldırılmaz, çizilmez", inp(level="zemin"), "layer_locked",
                "Eski lejant kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.",
                None, setup_=locked_old),
        refused("Yeri sonlu değil", inp(), "not_finite",
                "Lejandın yerinin doğu (Y) değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin.",
                "at.x", {"at.x": "NaN"}),
        refused("Yükseklik sonlu değil", inp(height=2.5), "not_finite",
                "Lejandın yazı yüksekliği sonlu bir sayı değil (NaN ya da sonsuz). Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
                "height", {"height": "Infinity"}),
        refused("Yükseklik sıfır", inp(height=0), "invalid_height",
                "Lejandın yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 0 verildi.", "height"),
        refused("Yükseklik 50 mm'den büyük", inp(height=60), "invalid_height",
                "Lejandın yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 60 verildi.", "height"),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", INVALID_REVISION,
                "expectedRevision"),
        refused("Olmayan katman", inp(layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
        refused("Grup katman değil", inp(layer_id="grup"), "not_a_layer",
                "“Grup” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", inp(layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId"),
        {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
            {"op": "captureRevision", "as": "old"},
            {"op": "execute", "input": inp(level="k1"), "result": "$any"},
            {"op": "execute", "input": inp(level="k1", expectedRevision="$old"),
             "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                        "path": "expectedRevision", "revision": "$current"}}}]},
    ]
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": COMMAND, "commandVersion": 1,
            "title": STEP,
            "note": "Written by scripts/fixtures/color_legend_cases.py from docs/adr/8176 §2 and §3.3; do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def main() -> int:
    doc = build()
    assert_no_negative_zero(doc, COMMAND)
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    path = OUT / f"{COMMAND}.json"
    if "--check" in sys.argv[1:]:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print(f"{COMMAND} durumları güncel: {len(doc['cases'])} durum.")
        return 0
    path.write_text(text, encoding="utf-8")
    print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
