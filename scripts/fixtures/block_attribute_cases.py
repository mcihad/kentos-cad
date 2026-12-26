#!/usr/bin/env python3
"""The shared cases of block attributes' options, their sync, block replacement and the block query
(docs/adr/0317 §1–§3).

    python3 scripts/fixtures/block_attribute_cases.py           # writes the files
    python3 scripts/fixtures/block_attribute_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.blocks.edit.attributes.json (sync, fields, place, values, card, the options'
rules),
cad.blocks.replace.json and cad.blocks.query.json, with Python's standard library and no KentOS code. The rules are
written here from the ADR on their own:

- an insert holds only the values it was given; a sync moves renamed values, takes off those of tags no attribute has
  any more (or named), a constant attribute's own value, places of attributes no longer movable, and fills fields;
  inserts on a locked layer are left as they are and counted;
- a field is a template of literal text and `{TAG}` parts, each the insert's value of that tag (only such fields are
  used here);
- an insert's value of a tag is the definition's when the attribute is constant, else its own, else the default;
- text conditions fold Turkish case (I → ı, İ → i, then lower case); `lt`, `gt` compare numbers;
- a replaced insert keeps the values of the new block's attributes that are not constant and the places of its
  movable ones;
- `values` writes an insert's own values and looks by tag; a sync asked for by itself takes the looks off, a changed
  definition those of tags it no longer has or makes constant (docs/adr/9510);
- the inverse of an insert's placement maps a drawing point to its definition (quarter turns are exact).
"""
import copy
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1"


def P(x, y):
    return {"x": x, "y": y}


def style(color="ink"):
    return {"color": color, "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": locked, "expanded": True,
            "style": style(), "children": []}


def fold(text):
    """Turkish case folded: I → ı, İ → i, then each character lowercased."""
    return "".join("ı" if c == "I" else "i" if c == "İ" else c.lower() for c in text)


KAPI = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d7001"
PENCERE = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d7002"
LAMBA = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d7003"
GRUP = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d7004"
MISSING = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d7fff"
NIL = "00000000-0000-0000-0000-000000000000"


def att(tag, p, value=None, prompt=None, **options):
    a = {"tag": tag}
    if prompt is not None:
        a["prompt"] = prompt
    if value is not None:
        a["value"] = value
    a.update({"p": p, "height": 0.2, "rotation": 0})
    a.update(options)
    return a


KAPI_ATTRS = [
    att("NUMARA", P(0.2, 0.5), "K-0", "Kapı numarası", movable=True),
    att("KAT", P(0.2, 0.2), "1"),
    att("ÜRETİCİ", P(0.2, -0.1), "KentOS", invisible=True, constant=True),
    att("ETİKET", P(0.2, -0.4), preset=True, field="No: {NUMARA}"),
]
PENCERE_ATTRS = [att("NUMARA", P(0, 0.3), "P-0"), att("GENİŞLİK", P(0, 0), "1.2")]

BLOCKS = [
    {"id": KAPI, "name": "Kapı", "base": P(0, 0), "entities": [
        {"kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": P(0, 0), "b": P(0, 0.9)},
    ], "attributes": KAPI_ATTRS, "card": {"category": "Mimari/Kapılar", "tags": ["kapı"], "version": 2}},
    {"id": PENCERE, "name": "Pencere", "base": P(0, 0), "entities": [
        {"kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": P(0, 0), "b": P(1.2, 0)},
    ], "attributes": PENCERE_ATTRS},
    {"id": LAMBA, "name": "Lamba", "base": P(0, 0), "entities": [
        {"kind": "circle", "id": 1, "layerId": "", "attrs": {}, "c": P(0, 0), "r": 0.3},
    ]},
    {"id": GRUP, "name": "Kapı grubu", "base": P(0, 0), "entities": [
        {"kind": "insert", "id": 1, "layerId": "", "attrs": {"NUMARA": "G-1"}, "block": KAPI, "p": P(0, 0), "scale": 1, "rotation": 0},
        {"kind": "insert", "id": 2, "layerId": "", "attrs": {"NUMARA": "G-2"}, "block": KAPI, "p": P(2, 0), "scale": 1, "rotation": 0},
    ]},
]


def insert(i, layer_id, block, p, attrs=None, rotation=0, scale=1, places=None):
    e = {"kind": "insert", "id": i, "layerId": layer_id, "attrs": attrs or {}, "block": block, "p": p, "scale": scale, "rotation": rotation}
    if places:
        e["attributePlaces"] = places
    return e


QUARTER = math.pi / 2
ENTITIES = [
    insert(1, "kapilar", KAPI, P(10, 0), {"NUMARA": "K-1", "KAT": "1", "ETİKET": "No: K-1"}, places={"NUMARA": P(0.5, 1.0)}),
    insert(2, "kapilar", KAPI, P(20, 0), {"NUMARA": "K-2", "KAT": "2", "ESKİ": "x"}),
    insert(3, "kilitli", KAPI, P(30, 0), {"NUMARA": "K-3"}),
    insert(4, "yapi", PENCERE, P(40, 0), {"NUMARA": "P-1", "GENİŞLİK": "1.5"}),
    insert(5, "kapilar", PENCERE, P(50, 0), {"NUMARA": "P-2"}, rotation=QUARTER),
    insert(6, "yapi", GRUP, P(60, 0)),
    {"kind": "line", "id": 7, "layerId": "yapi", "attrs": {}, "a": P(0, 10), "b": P(10, 10)},
    insert(8, "kapilar", KAPI, P(70, 0), {"NUMARA": "K-8"}, rotation=QUARTER, scale=2),
]
IDS = [e["id"] for e in ENTITIES]
LAYERS = [layer("yapi", "Yapı"), layer("kapilar", "Kapılar"), layer("kilitli", "Kilitli", locked=True)]
LOCKED = {"kilitli"}
SETTINGS = {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg", "plotScale": 50,
            "workspace": "cad", "drawingFont": "barlow"}
SETUP = {"format": "kentos.document", "version": 1, "name": "Blok öznitelikleri", "settings": SETTINGS, "origin": P(0, 0),
         "layers": LAYERS, "activeLayer": "yapi", "entities": ENTITIES, "styles": {"items": [], "categories": []}, "blocks": BLOCKS}


def E(i):
    return copy.deepcopy(next(e for e in ENTITIES if e["id"] == i))


def B(block_id):
    return copy.deepcopy(next(b for b in BLOCKS if b["id"] == block_id))


def without_ids(blocks):
    out = []
    for b in blocks:
        b = copy.deepcopy(b)
        b.pop("id")
        out.append(b)
    return out


def uid(i):
    return f"$uidOf:{i}"


def failed(code, message, path=None):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


NOTHING = {"ids": IDS, "canUndo": False, "dirty": False, "revision": "same"}
LOCKED_WARNING = lambda n, path="block": {"code": "layer_locked", "message": f"{n} yerleştirme kilitli katmanda olduğu için değerleri eşitlenmedi. Katmanın kilidini Katmanlar panelinden açıp Öznitelikleri eşitle'yi yineleyin.", "path": path}  # noqa: E731
LOCKED_SKIP = {"code": "layer_locked", "message": "1 nesne kilitli katmanda olduğu için atlandı. Değiştirmek için katmanın kilidini Katmanlar panelinden açın.", "path": "uids"}


# ── The rules ────────────────────────────────────────────────────────────


def fill(template, attrs):
    """A field: literal text and `{TAG}` parts, each the insert's value of that tag."""
    out, i = "", 0
    while i < len(template):
        if template[i] == "{":
            j = template.index("}", i)
            out += attrs.get(template[i + 1:j], "")
            i = j + 1
        else:
            out += template[i]
            i += 1
    return out


def sync(entities, old, new, renames=None, remove=(), fill_fields=True, only_fields=False):
    """The drawing's inserts of `new` fitted to it (docs/adr/0317 §2): their changes by id, the report, the locked."""
    renames = renames or {}
    tags = {a["tag"]: a for a in new.get("attributes", [])}
    gone = [a["tag"] for a in old.get("attributes", []) if a["tag"] not in tags and a["tag"] not in renames]
    for t in remove:
        if t not in gone:
            gone.append(t)
    removed, renamed, constant, added = set(), set(), set(), set()
    places = fields = locked = 0
    fitted = []
    for e in entities:
        if e["kind"] != "insert" or e["block"] != new["id"]:
            continue
        if e["layerId"] in LOCKED:
            locked += 1
            continue
        i = copy.deepcopy(e)
        changed = False
        if not only_fields:
            for frm, to in sorted(renames.items()):
                if frm in i["attrs"]:
                    i["attrs"][to] = i["attrs"].pop(frm)
                    changed = True
                    renamed.add(frm)
                if frm in i.get("attributePlaces", {}):
                    i["attributePlaces"][to] = i["attributePlaces"].pop(frm)
                    changed = True
            for t in gone:
                if t in i["attrs"]:
                    del i["attrs"][t]
                    changed = True
                    removed.add(t)
            for a in new.get("attributes", []):
                if a.get("constant"):
                    if a["tag"] in i["attrs"]:
                        del i["attrs"][a["tag"]]
                        changed = True
                        constant.add(a["tag"])
                elif a["tag"] not in i["attrs"]:
                    added.add(a["tag"])
            kept = {k: v for k, v in i.get("attributePlaces", {}).items() if tags.get(k, {}).get("movable")}
            if len(kept) != len(i.get("attributePlaces", {})):
                places += len(i["attributePlaces"]) - len(kept)
                changed = True
                if kept:
                    i["attributePlaces"] = kept
                else:
                    i.pop("attributePlaces")
        fitted.append([i, changed])
    if fill_fields:
        for a in new.get("attributes", []):
            if "field" not in a:
                continue
            for pair in fitted:
                text = fill(a["field"], pair[0]["attrs"])
                if pair[0]["attrs"].get(a["tag"]) != text:
                    pair[0]["attrs"][a["tag"]] = text
                    pair[1] = True
                    fields += 1
    changes = {i["id"]: i for i, changed in fitted if changed}
    report = {
        "inserts": len(changes),
        "added": [a["tag"] for a in new.get("attributes", []) if a["tag"] in added],
        "removed": [t for t in gone if t in removed],
        "renamed": [[f, t] for f, t in sorted(renames.items()) if f in renamed],
        "constant": [a["tag"] for a in new.get("attributes", []) if a["tag"] in constant],
        "places": places,
        "fields": fields,
    }
    return changes, report, locked


def placement(p, sx, sy, rotation):
    """An insert's placement (no mirror here): a quarter turn exact."""
    quarters = {0: (0.0, 1.0), QUARTER: (1.0, 0.0)}
    s, c = quarters[rotation]
    return [sx * c, sx * s, -sy * s, sy * c, p["x"], p["y"]]


def definition_point(insert_e, base, at):
    m = placement(insert_e["p"], insert_e["scale"], insert_e.get("yScale", insert_e["scale"]), insert_e["rotation"])
    det = m[0] * m[3] - m[1] * m[2]
    dx, dy = at["x"] - m[4], at["y"] - m[5]
    return P((m[3] * dx - m[2] * dy) / det + base["x"], (m[0] * dy - m[1] * dx) / det + base["y"])


def value_of(block, e, tag):
    a = next((a for a in block.get("attributes", []) if a["tag"] == tag), None)
    if a is None:
        return ""
    if a.get("constant"):
        return a.get("value", "")
    return e["attrs"].get(tag, a.get("value", ""))


def number(text):
    try:
        x = float(text.strip())
    except ValueError:
        return None
    return x if math.isfinite(x) else None


def meets(value, f):
    want = f.get("value", "")
    op = f["op"]
    if op == "eq":
        return fold(value) == fold(want)
    if op == "ne":
        return fold(value) != fold(want)
    if op == "contains":
        return fold(want) in fold(value)
    if op == "empty":
        return value == ""
    if op == "notEmpty":
        return value != ""
    a, b = number(value), number(want)
    if a is None or b is None:
        return False
    return a < b if op == "lt" else a > b


# ── cad.blocks.edit: sync, fields, place, card, options ─────────────────

edit = []


def edited(changed=(), sync_report=None):
    out = {"changed": list(changed), "removed": [], "deleted": [], "revision": "$current"}
    if sync_report is not None:
        out["sync"] = sync_report
    return out


def done(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def blocks_with(*changes):
    out = []
    for b in BLOCKS:
        b = copy.deepcopy(b)
        for block_id, new in changes:
            if b["id"] == block_id:
                b = copy.deepcopy(new)
        out.append(b)
    return without_ids(out)


def entities_expect(changes):
    return {str(i): e for i, e in changes.items()}


def bumped(block, attributes):
    b = copy.deepcopy(block)
    b["attributes"] = attributes
    if "card" in b:
        b["card"]["version"] += 1
    return b


changes, report, locked = sync(ENTITIES, B(KAPI), B(KAPI), remove=["ESKİ"])
assert locked == 1 and report["removed"] == ["ESKİ"] and report["fields"] == 2
edit.append({"name": "eşitle: removeTags değeri yerleştirmeden kaldırır, alanlar dolar, kilitli katmandaki atlanır; tek adım, geri alınır", "steps": [
    {"op": "execute", "input": {"operation": "sync", "block": KAPI, "removeTags": ["ESKİ"]},
     "result": done(edited(sync_report=report), [LOCKED_WARNING(1)]),
     "expect": {"entities": entities_expect(changes), "blocks": without_ids(BLOCKS), "canUndo": True, "revision": "changed"}},
    {"op": "undo", "returns": "Öznitelikleri eşitle", "expect": {"entities": {"2": E(2), "8": E(8)}}},
]})
changes, report, locked = sync(ENTITIES, B(KAPI), B(KAPI), renames={"ESKİ": "KAT"})
edit.append({"name": "eşitle: renames eski etiketin değerini yenisine taşır", "steps": [
    {"op": "execute", "input": {"operation": "sync", "block": KAPI, "renames": {"ESKİ": "KAT"}},
     "result": done(edited(sync_report=report), [LOCKED_WARNING(1)]), "expect": {"entities": entities_expect(changes)}},
]})
changes, report, locked = sync(ENTITIES, B(PENCERE), B(PENCERE))
assert not changes
edit.append({"name": "eşitle: uyan yerleştirmeler yazılmaz, eksik etiketler söylenir", "steps": [
    {"op": "execute", "input": {"operation": "sync", "block": PENCERE}, "result": done(edited(sync_report=report)),
     "expect": {"ids": IDS, "revision": "same"}},
]})
renamed_attrs = [att("NUMARA", P(0.2, 0.5), "K-0", "Kapı numarası", movable=True), att("KATNO", P(0.2, 0.2), "1"),
                 KAPI_ATTRS[2], KAPI_ATTRS[3]]
new = bumped(B(KAPI), renamed_attrs)
changes, report, locked = sync(ENTITIES, B(KAPI), new, renames={"KAT": "KATNO"})
edit.append({"name": "öznitelikler: etiketi değişen değer renames ile taşınır, kart sürümü artar", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": KAPI, "attributes": renamed_attrs, "renames": {"KAT": "KATNO"}},
     "result": done(edited([KAPI], report), [LOCKED_WARNING(1)]),
     "expect": {"blocks": blocks_with((KAPI, new)), "entities": entities_expect(changes)}},
    {"op": "undo", "returns": "Blok değiştir", "expect": {"blocks": without_ids(BLOCKS), "entities": {"1": E(1), "2": E(2)}}},
]})
dropped_attrs = [KAPI_ATTRS[0], KAPI_ATTRS[2], KAPI_ATTRS[3]]
new = bumped(B(KAPI), dropped_attrs)
changes, report, locked = sync(ENTITIES, B(KAPI), new)
edit.append({"name": "öznitelikler: kaldırılan etiketin değerleri yerleştirmelerden kalkar", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": KAPI, "attributes": dropped_attrs},
     "result": done(edited([KAPI], report), [LOCKED_WARNING(1)]),
     "expect": {"blocks": blocks_with((KAPI, new)), "entities": entities_expect(changes)}},
]})
new = bumped(B(KAPI), dropped_attrs)
edit.append({"name": "öznitelikler: sync false yerleştirmelere dokunmaz", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": KAPI, "attributes": dropped_attrs, "sync": False},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, new)), "entities": {"1": E(1), "2": E(2)}}},
]})
fixed_attrs = [att("NUMARA", P(0.2, 0.5), "K-0", "Kapı numarası")] + KAPI_ATTRS[1:]
new = bumped(B(KAPI), fixed_attrs)
changes, report, locked = sync(ENTITIES, B(KAPI), new)
assert report["places"] == 1
edit.append({"name": "öznitelikler: taşınabilir olmaktan çıkan özniteliğin yeri düşer", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": KAPI, "attributes": fixed_attrs},
     "result": done(edited([KAPI], report), [LOCKED_WARNING(1)]),
     "expect": {"blocks": blocks_with((KAPI, new)), "entities": entities_expect(changes)}},
]})
constant_attrs = [KAPI_ATTRS[0], att("KAT", P(0.2, 0.2), "1", constant=True), KAPI_ATTRS[2], KAPI_ATTRS[3]]
new = bumped(B(KAPI), constant_attrs)
changes, report, locked = sync(ENTITIES, B(KAPI), new)
assert report["constant"] == ["KAT"]
edit.append({"name": "öznitelikler: sabit olan özniteliğin yerleştirmedeki değeri kalkar", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": KAPI, "attributes": constant_attrs},
     "result": done(edited([KAPI], report), [LOCKED_WARNING(1)]),
     "expect": {"blocks": blocks_with((KAPI, new)), "entities": entities_expect(changes)}},
]})
edit.append({"name": "öznitelikler: birlikte olamayan seçenekler", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": PENCERE, "attributes": [att("NO", P(0, 0), constant=True, verify=True)]},
     "result": failed("invalid_attribute_options", "“Pencere” bloğunun özniteliği: sabit öznitelik sorulmaz; doğrula ve ön ayarlı seçilemez.", "attributes[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "attributes", "block": PENCERE, "attributes": [att("NO", P(0, 0), boxWidth=2.0)]},
     "result": failed("invalid_attribute_options", "“Pencere” bloğunun özniteliği: kutu genişliği yalnız çok satırlı öznitelikte olur.", "attributes[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "attributes", "block": PENCERE, "attributes": [att("NO", P(0, 0), constant=True, movable=True)]},
     "result": failed("invalid_attribute_options", "“Pencere” bloğunun özniteliği: sabit özniteliğin yeri yerleştirmede değişmez; taşınabilir seçilemez.", "attributes[0]"), "expect": NOTHING},
]})
edit.append({"name": "öznitelikler: okunamayan alan", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": PENCERE, "attributes": [att("NO", P(0, 0), field="No: {NUMARA")]},
     "result": failed("invalid_field", "$any", "attributes[0].field"), "expect": NOTHING},
]})
edit.append({"name": "öznitelikler: yeniden adlandırmanın hedefi sabit olmayan bir öznitelik olmalı", "steps": [
    {"op": "execute", "input": {"operation": "attributes", "block": KAPI, "attributes": KAPI_ATTRS, "renames": {"KAT": "ÜRETİCİ"}},
     "result": failed("unknown_tag", "“KAT” → “ÜRETİCİ”: yeni etiket bloğun sabit olmayan bir özniteliği olmalı ve bir kez verilmeli.", "renames.KAT"), "expect": NOTHING},
]})
changes, report, locked = sync(ENTITIES, B(KAPI), B(KAPI), only_fields=True)
assert report["fields"] == 2 and report["removed"] == []
edit.append({"name": "alanlar: alanlı öznitelikler yeniden dolar, başka bir şey değişmez", "steps": [
    {"op": "execute", "input": {"operation": "fields", "block": KAPI},
     "result": done(edited(sync_report=report), [LOCKED_WARNING(1)]), "expect": {"entities": entities_expect(changes)}},
    {"op": "undo", "returns": "Alanları güncelle", "expect": {"entities": {"2": E(2)}}},
]})
edit.append({"name": "alanlar: blok verilmezse alanı olan her blok", "steps": [
    {"op": "execute", "input": {"operation": "fields"},
     "result": done(edited(sync_report={**report, "added": [], "removed": [], "renamed": [], "constant": [], "places": 0}), [LOCKED_WARNING(1)]),
     "expect": {"entities": entities_expect(changes)}},
]})


def placed(i, tag, at):
    e = E(i)
    if at is None:
        e.get("attributePlaces", {}).pop(tag, None)
        if not e.get("attributePlaces"):
            e.pop("attributePlaces", None)
    else:
        e.setdefault("attributePlaces", {})[tag] = definition_point(e, P(0, 0), at)
    return e


PLACE = lambda n: {"inserts": n, "added": [], "removed": [], "renamed": [], "constant": [], "places": 0, "fields": 0}  # noqa: E731
edit.append({"name": "konum: taşınabilir öznitelik çizimdeki noktaya, tanımın koordinatlarında", "steps": [
    {"op": "execute", "input": {"operation": "place", "uids": [uid(2)], "tag": "NUMARA", "at": P(20.5, 1.25)},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"2": placed(2, "NUMARA", P(20.5, 1.25))}, "canUndo": True}},
    {"op": "undo", "returns": "Öznitelik konumu", "expect": {"entities": {"2": E(2)}}},
]})
assert placed(8, "NUMARA", P(69, 1))["attributePlaces"]["NUMARA"] == P(0.5, 0.5)
edit.append({"name": "konum: dönük ve ölçekli yerleştirmede tanımın noktası", "steps": [
    {"op": "execute", "input": {"operation": "place", "uids": [uid(8)], "tag": "NUMARA", "at": P(69, 1)},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"8": placed(8, "NUMARA", P(69, 1))}}},
]})
edit.append({"name": "konum: at verilmezse tanımın yerine döner", "steps": [
    {"op": "execute", "input": {"operation": "place", "uids": [uid(1)], "tag": "NUMARA"},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"1": placed(1, "NUMARA", None)}}},
    {"op": "execute", "input": {"operation": "place", "uids": [uid(1)], "tag": "NUMARA"},
     "result": done(edited(sync_report=PLACE(0))), "expect": {"revision": "same"}},
]})
edit.append({"name": "konum: retler", "steps": [
    {"op": "execute", "input": {"operation": "place", "tag": "NUMARA", "at": P(0, 0)},
     "result": failed("no_entities", "Konumu değişecek yerleştirme verilmedi. En az bir nesnenin kalıcı kimliğini verin.", "uids"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "place", "uids": [uid(2)], "at": P(0, 0)},
     "result": failed("unknown_tag", "Taşınacak özniteliğin etiketi verilmedi. tag ile bloğun taşınabilir bir özniteliğini verin.", "tag"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "place", "uids": [uid(2)], "tag": "KAT", "at": P(0, 0)},
     "result": failed("attribute_not_movable", "“Kapı” bloğunda “KAT” etiketli taşınabilir bir öznitelik yok. Blok öznitelikleri penceresinde özniteliği taşınabilir yapın.", "tag"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "place", "uids": [uid(7)], "tag": "NUMARA", "at": P(0, 0)},
     "result": failed("not_insert", "Verilen nesne bir blok yerleştirmesi değil. Bir bloğun yerleştirmesini verin.", "uids[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "place", "uids": [uid(3)], "tag": "NUMARA", "at": P(0, 0)},
     "result": failed("layer_locked", "“Kilitli” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.", "uids[0]"), "expect": NOTHING},
]})


# `values` (docs/adr/9510): inserts' own attributes, their values and how they are written; a text that is the
# definition's is not kept, an empty look is the definition's again.
def valued(i, values=None, looks=None, start=None):
    e = copy.deepcopy(start) if start else E(i)
    e["attrs"].update(values or {})
    own = e.get("attributeLooks", {})
    for tag, look in (looks or {}).items():
        look = dict(look)
        a = next(a for a in B(e["block"])["attributes"] if a["tag"] == tag)
        if look.get("text") == {k: a[k] for k in ("height", "rotation", "align", "widthFactor") if k in a}:
            look.pop("text")
        if look:
            own[tag] = look
        else:
            own.pop(tag, None)
    e.pop("attributeLooks", None)
    if own:
        e["attributeLooks"] = own
    return e


RED = {"color": "#ff0000"}
BIG = {"text": {"height": 0.4, "rotation": 30, "align": "middleCenter", "widthFactor": 0.8}}
edit.append({"name": "değerler: iki etiket birden, tek adım", "steps": [
    {"op": "plan", "input": {"operation": "values", "uids": [uid(2)], "values": {"NUMARA": "K-20", "KAT": "3"}},
     "result": done("$any"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "values", "uids": [uid(2)], "values": {"NUMARA": "K-20", "KAT": "3"}},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"2": valued(2, {"NUMARA": "K-20", "KAT": "3"})}, "canUndo": True}},
    {"op": "undo", "returns": "Öznitelik düzenle", "expect": {"entities": {"2": E(2)}}},
]})
edit.append({"name": "değerler: birçok yerleştirmede aynı değer, kilitlideki atlanır", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(1), uid(3), uid(8)], "values": {"KAT": "5"}},
     "result": done(edited(sync_report=PLACE(2)), [LOCKED_SKIP]),
     "expect": {"entities": {"1": valued(1, {"KAT": "5"}), "3": E(3), "8": valued(8, {"KAT": "5"})}}},
]})
edit.append({"name": "değerler: iki bloğun ortak etiketi", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(2), uid(4)], "values": {"NUMARA": "Ortak"}},
     "result": done(edited(sync_report=PLACE(2))),
     "expect": {"entities": {"2": valued(2, {"NUMARA": "Ortak"}), "4": valued(4, {"NUMARA": "Ortak"})}}},
]})
edit.append({"name": "değerler: aynı değer hiçbir şey yazmaz", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(2)], "values": {"NUMARA": "K-2"}},
     "result": done(edited(sync_report=PLACE(0))), "expect": {"revision": "same"}},
]})
once = valued(2, looks={"NUMARA": {**BIG, **RED}, "KAT": {"lineWeight": 0.5}})
edit.append({"name": "görünüm: yazı seçenekleri, renk ve kalınlık; boş görünüm tanımınkine döner", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(2)], "looks": {"NUMARA": {**BIG, **RED}, "KAT": {"lineWeight": 0.5}}},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"2": once}}},
    {"op": "execute", "input": {"operation": "values", "uids": [uid(2)], "looks": {"NUMARA": {}}},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"2": valued(2, looks={"NUMARA": {}}, start=once)}}},
    {"op": "undo", "returns": "Öznitelik düzenle", "expect": {"entities": {"2": once}}},
]})
same = {"text": {"height": 0.2, "rotation": 0}}
edit.append({"name": "görünüm: tanımın yazı seçenekleri yazılmaz, yalnız renk kalır", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(4)], "looks": {"NUMARA": {**same, **RED}}},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"4": valued(4, looks={"NUMARA": RED})}}},
    {"op": "execute", "input": {"operation": "values", "uids": [uid(4)], "looks": {"GENİŞLİK": same}},
     "result": done(edited(sync_report=PLACE(0))), "expect": {"revision": "same"}},
]})
edit.append({"name": "görünüm: değerle birlikte, tek adım", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(5)], "values": {"NUMARA": "P-9"}, "looks": {"NUMARA": BIG}},
     "result": done(edited(sync_report=PLACE(1))), "expect": {"entities": {"5": valued(5, {"NUMARA": "P-9"}, {"NUMARA": BIG})}}},
    {"op": "undo", "returns": "Öznitelik düzenle", "expect": {"entities": {"5": E(5)}}},
]})
edit.append({"name": "görünüm: Eşitle her özniteliği tanımındaki gibi yazar, değerler kalır", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(4), uid(5)], "looks": {"NUMARA": {**BIG, **RED}}},
     "result": done(edited(sync_report=PLACE(2)))},
    {"op": "execute", "input": {"operation": "sync", "block": PENCERE},
     "result": done(edited(sync_report={**PLACE(2), "added": ["GENİŞLİK"], "looks": 2})), "expect": {"entities": {"4": E(4), "5": E(5)}}},
]})
kept_attrs = [att("NUMARA", P(0, 0.3), "P-0", constant=True), att("GENİŞLİK", P(0, 0.1), "1.2")]
looked = valued(4, looks={"NUMARA": RED, "GENİŞLİK": RED})
del looked["attrs"]["NUMARA"], looked["attributeLooks"]["NUMARA"]
bare = E(5)
del bare["attrs"]["NUMARA"]
edit.append({"name": "görünüm: tanım değişince sabit olanın görünümü düşer, öbürününki kalır", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(4)], "looks": {"NUMARA": RED, "GENİŞLİK": RED}},
     "result": done(edited(sync_report=PLACE(1)))},
    {"op": "execute", "input": {"operation": "attributes", "block": PENCERE, "attributes": kept_attrs},
     "result": done(edited([PENCERE], sync_report={**PLACE(2), "added": ["GENİŞLİK"], "constant": ["NUMARA"], "looks": 1})),
     "expect": {"entities": {"4": looked, "5": bare}}},
]})
renamed_attrs = [att("NO", P(0, 0.3), "P-0"), att("GENİŞLİK", P(0, 0), "1.2")]
moved4, moved5 = valued(4, looks={"NUMARA": RED}), E(5)
for e in (moved4, moved5):
    e["attrs"]["NO"] = e["attrs"].pop("NUMARA")
moved4["attributeLooks"] = {"NO": RED}
edit.append({"name": "görünüm: etiket yeniden adlandırılınca görünüm de taşınır", "steps": [
    {"op": "execute", "input": {"operation": "values", "uids": [uid(4)], "looks": {"NUMARA": RED}},
     "result": done(edited(sync_report=PLACE(1)))},
    {"op": "execute", "input": {"operation": "attributes", "block": PENCERE, "attributes": renamed_attrs, "renames": {"NUMARA": "NO"}},
     "result": done(edited([PENCERE], sync_report={**PLACE(2), "added": ["GENİŞLİK"], "renamed": [["NUMARA", "NO"]]})),
     "expect": {"entities": {"4": moved4, "5": moved5}}},
]})
VALUES = lambda **fields: {"operation": "values", **fields}  # noqa: E731
edit.append({"name": "değerler: retler", "steps": [
    {"op": "execute", "input": VALUES(values={"KAT": "1"}),
     "result": failed("no_entities", "Öznitelikleri değişecek yerleştirme verilmedi. En az bir nesnenin kalıcı kimliğini verin.", "uids"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)]),
     "result": failed("unknown_tag", "Değişecek öznitelik verilmedi. values ile etiketin değerini ya da looks ile görünümünü verin.", "values"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)], values={"YOK": "1"}),
     "result": failed("unknown_tag", "“Kapı” bloğunda “YOK” etiketli, değeri yerleştirmede değişen bir öznitelik yok. Sabit özniteliğin değeri Blok öznitelikleri penceresinde değişir.", "values.YOK"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)], values={"ÜRETİCİ": "Başka"}),
     "result": failed("unknown_tag", "$any", "values.ÜRETİCİ"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)], looks={"ÜRETİCİ": RED}),
     "result": failed("unknown_tag", "$any", "looks.ÜRETİCİ"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2), uid(4)], values={"KAT": "1"}),
     "result": failed("unknown_tag", "$any", "values.KAT"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(7)], values={"KAT": "1"}),
     "result": failed("not_insert", "Verilen nesne bir blok yerleştirmesi değil. Bir bloğun yerleştirmesini verin.", "uids[0]"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(3)], values={"KAT": "1"}),
     "result": failed("layer_locked", "“Kilitli” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.", "uids[0]"), "expect": NOTHING},
]})
edit.append({"name": "görünüm: retler", "steps": [
    {"op": "execute", "input": VALUES(uids=[uid(2)], looks={"KAT": {"text": {"height": 0, "rotation": 0}}}),
     "result": failed("invalid_height", "“KAT”: Özniteliğin yazı yüksekliği sıfırdan büyük olmalı.", "looks.KAT.text.height"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)], looks={"KAT": {"text": {"height": 1, "rotation": 0, "widthFactor": 0}}}),
     "result": failed("invalid_attribute_options", "“KAT”: Özniteliğin genişlik çarpanı 0 ile 100 arasında olmalı.", "looks.KAT.text.widthFactor"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)], looks={"KAT": {"color": "kırmızı"}}),
     "result": failed("invalid_color", "“KAT”: Renk “kırmızı” okunamadı; #RRGGBB, renk numarası için aci:1–aci:255 ya da ana mürekkep için ink verin.", "looks.KAT.color"), "expect": NOTHING},
    {"op": "execute", "input": VALUES(uids=[uid(2)], looks={"KAT": {"lineWeight": 3}}),
     "result": failed("invalid_line_weight", "“KAT”: Çizgi kalınlığı 0 ile 2,11 mm arasında olmalı.", "looks.KAT.lineWeight"), "expect": NOTHING},
]})
carded = B(PENCERE)
carded["card"] = {"category": "Mimari/Pencereler", "tags": ["pencere", "doğrama"], "version": 1}
carded["description"] = "Tek kanatlı pencere"
edit.append({"name": "kart: kategori, etiketler ve açıklama; ilk kartın sürümü 1", "steps": [
    {"op": "execute", "input": {"operation": "card", "block": PENCERE, "category": "Mimari/Pencereler", "tags": ["pencere", "doğrama"], "description": "Tek kanatlı pencere"},
     "result": done(edited([PENCERE])), "expect": {"blocks": blocks_with((PENCERE, carded)), "canUndo": True}},
    {"op": "undo", "returns": "Blok değiştir", "expect": {"blocks": without_ids(BLOCKS)}},
]})
recarded = B(KAPI)
recarded["card"] = {"category": "Mimari/Kapılar", "tags": ["kapı", "giriş"], "version": 2}
edit.append({"name": "kart: kartı değiştirmek sürümü artırmaz; verilmeyen alan kalır", "steps": [
    {"op": "execute", "input": {"operation": "card", "block": KAPI, "tags": ["kapı", "giriş"]},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, recarded))}},
]})
edit.append({"name": "kart: aynı etiket iki kez, boşluklu kategori", "steps": [
    {"op": "execute", "input": {"operation": "card", "block": KAPI, "tags": ["Kapı", "KAPI"]},
     "result": failed("invalid_block_card", "“Kapı” bloğunun kartı: “KAPI” etiketi iki kez var.", "tags"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "card", "block": KAPI, "category": " Mimari"},
     "result": failed("invalid_block_card", "“Kapı” bloğunun kartı: “ Mimari” kategorisi boş ya da başında, sonunda boşluk var.", "category"), "expect": NOTHING},
]})
# The card's building element (docs/adr/8070 §5): its class, its IFC 4.3 type (one of its class's: EK-6 Tablo 6.35's
# furniture list here) and its body; absent keeps it, null takes it away; a type of another class, or a height not above
# 0, is refused with the card's own words.
TABLE = {"class": "furniture", "predefined": "TABLE", "height": 0.75}
elemented = B(KAPI)
elemented["card"] = {"category": "Mimari/Kapılar", "tags": ["kapı"], "version": 2, "element": TABLE}
tagged = copy.deepcopy(elemented)
tagged["card"]["tags"] = ["kapı", "masa"]
edit.append({"name": "kart: yapı elemanı verilir, başka alan değişince kalır, null kaldırır", "steps": [
    {"op": "execute", "input": {"operation": "card", "block": KAPI, "element": TABLE},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, elemented)), "canUndo": True}},
    {"op": "execute", "input": {"operation": "card", "block": KAPI, "tags": ["kapı", "masa"]},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, tagged))}},
    {"op": "execute", "input": {"operation": "card", "block": KAPI, "element": None},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, {**B(KAPI), "card": {
         "category": "Mimari/Kapılar", "tags": ["kapı", "masa"], "version": 2}}))}},
]})
edit.append({"name": "kart: sınıfının tipi olmayan tip, sıfır yükseklik, eksi alt kot", "steps": [
    {"op": "execute", "input": {"operation": "card", "block": KAPI,
                                "element": {"class": "furniture", "predefined": "WASHHANDBASIN", "height": 0.85}},
     "result": failed("invalid_block_card", "“Kapı” bloğunun kartı: yapı elemanı: “WASHHANDBASIN” mobilya tiplerinden "
                      "biri değil (BED, CHAIR, DESK, FILECABINET, SHELF, SOFA, TABLE, TECHNICALCABINET, USERDEFINED).",
                      "element"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "card", "block": KAPI,
                                "element": {"class": "sanitaryTerminal", "predefined": "WASHHANDBASIN", "height": 0}},
     "result": failed("invalid_block_card", "“Kapı” bloğunun kartı: yapı elemanı: gövdenin yüksekliği 0; sıfırdan büyük, "
                      "en çok 20 m olmalı.", "element"), "expect": NOTHING},
    {"op": "execute", "input": {"operation": "card", "block": KAPI,
                                "element": {"class": "furniture", "predefined": "USERDEFINED", "height": 0.7,
                                            "elevation": -0.1}},
     "result": failed("invalid_block_card", "“Kapı” bloğunun kartı: yapı elemanı: gövdenin alt kotu -0.1; 0 ile 20 m "
                      "arasında olmalı.", "element"), "expect": NOTHING},
]})
lift = {"class": "transportElement", "predefined": "ELEVATOR", "height": 2.2}
lifted = B(PENCERE)
lifted["card"] = {"version": 1, "element": lift}
edit.append({"name": "kart: kartı olmayan bloğa yalnız yapı elemanı; ilk kartın sürümü 1", "steps": [
    {"op": "execute", "input": {"operation": "card", "block": PENCERE, "element": lift},
     "result": done(edited([PENCERE])), "expect": {"blocks": blocks_with((PENCERE, lifted)), "canUndo": True}},
    {"op": "undo", "returns": "Blok değiştir", "expect": {"blocks": without_ids(BLOCKS)}},
]})
rebased = B(KAPI)
rebased["base"] = P(0.1, 0)
rebased["card"]["version"] = 3
edit.append({"name": "kart: tanımın çizdiği değişince sürüm artar, adı değişince artmaz", "steps": [
    {"op": "execute", "input": {"operation": "rebase", "block": KAPI, "base": P(0.1, 0)},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, rebased))}},
    {"op": "execute", "input": {"operation": "rename", "block": KAPI, "name": "Kapı 90"},
     "result": done(edited([KAPI])), "expect": {"blocks": blocks_with((KAPI, {**rebased, "name": "Kapı 90"}))}},
]})


# ── cad.blocks.replace ───────────────────────────────────────────────────

replace = []


def replaced(frm, to, ids):
    """The inserts `ids` of `frm` placing `to`: the values and places kept, those dropped, the fields filled."""
    old, new = B(frm), B(to)
    kept = {a["tag"] for a in new.get("attributes", []) if not a.get("constant")}
    movable = {a["tag"] for a in new.get("attributes", []) if a.get("movable")}
    dropped, places, fields, out = set(), 0, 0, {}
    for i in ids:
        e = E(i)
        e["block"] = to
        for a in old.get("attributes", []):
            if a["tag"] not in kept and a["tag"] in e["attrs"]:
                del e["attrs"][a["tag"]]
                dropped.add(a["tag"])
        ps = {k: v for k, v in e.get("attributePlaces", {}).items() if k in movable}
        places += len(e.get("attributePlaces", {})) - len(ps)
        if ps:
            e["attributePlaces"] = ps
        else:
            e.pop("attributePlaces", None)
        for a in new.get("attributes", []):
            if "field" in a:
                e["attrs"][a["tag"]] = fill(a["field"], e["attrs"])
                fields += 1
        out[i] = e
    report = {"replaced": [uid(i) for i in ids], "dropped": [a["tag"] for a in old.get("attributes", []) if a["tag"] in dropped],
              "places": places, "fields": fields, "purged": False, "revision": "$current"}
    return out, report


out, report = replaced(KAPI, PENCERE, [1, 2, 8])
assert report["dropped"] == ["KAT", "ETİKET"] and report["places"] == 1
replace.append({"name": "bütün yerleştirmeler: uyan değerler kalır, düşenler söylenir, kilitli katmandaki atlanır; geri alınır", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE}, "result": done(report, [LOCKED_SKIP]),
     "expect": {"entities": entities_expect(out), "canUndo": True, "revision": "changed"}},
    {"op": "undo", "returns": "Bloğu başkasıyla değiştir", "expect": {"entities": {"1": E(1), "2": E(2), "8": E(8)}}},
]})
out, report = replaced(KAPI, PENCERE, [2])
replace.append({"name": "verilen yerleştirmeler", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(2)]}, "result": done(report), "expect": {"entities": entities_expect(out)}},
]})
out, report = replaced(PENCERE, KAPI, [4, 5])
assert report["fields"] == 2
replace.append({"name": "yeni bloğun alanları dolar", "steps": [
    {"op": "execute", "input": {"from": PENCERE, "to": KAPI}, "result": done(report), "expect": {"entities": entities_expect(out)}},
]})
out, report = replaced(PENCERE, LAMBA, [4, 5])
purged_blocks = [b for b in BLOCKS if b["id"] != PENCERE]
replace.append({"name": "purge: artık yerleşmeyen eski blok silinir, aynı adımda", "steps": [
    {"op": "execute", "input": {"from": PENCERE, "to": LAMBA, "purge": True}, "result": done({**report, "purged": True}),
     "expect": {"entities": entities_expect(out), "blocks": without_ids(purged_blocks)}},
    {"op": "undo", "returns": "Bloğu başkasıyla değiştir", "expect": {"blocks": without_ids(BLOCKS)}},
]})
out, report = replaced(KAPI, LAMBA, [1, 2, 8])
replace.append({"name": "purge: başka bir blok içinde yerleşen eski blok kalır", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": LAMBA, "purge": True}, "result": done(report, [LOCKED_SKIP]),
     "expect": {"blocks": without_ids(BLOCKS)}},
]})
out, report = replaced(KAPI, PENCERE, [1, 2, 8])
replace.append({"name": "plan yazmaz", "steps": [
    {"op": "plan", "input": {"from": KAPI, "to": PENCERE}, "result": done({**report, "revision": "$current"}, [LOCKED_SKIP]), "expect": NOTHING},
]})
replace.append({"name": "bloklar verilmemiş", "steps": [
    {"op": "execute", "input": {"to": PENCERE}, "result": failed("no_block", "Değişecek blok ya da yerine geçecek blok verilmedi. from ve to ile iki bloğun kimliğini verin.", "from"), "expect": NOTHING},
    {"op": "execute", "input": {"from": KAPI}, "result": failed("no_block", "Değişecek blok ya da yerine geçecek blok verilmedi. from ve to ile iki bloğun kimliğini verin.", "to"), "expect": NOTHING},
]})
replace.append({"name": "aynı blok", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": KAPI}, "result": failed("same_block", "Yerleştirmeler aynı bloğa geçirilemez; to ile başka bir blok verin.", "to"), "expect": NOTHING},
]})
for path, inp in (("from", {"from": MISSING, "to": KAPI}), ("to", {"from": KAPI, "to": MISSING})):
    replace.append({"name": f"çizimde olmayan blok ({path})", "steps": [
        {"op": "execute", "input": inp, "result": failed("unknown_block", f"“{MISSING}” kimlikli blok çizimde tanımlı değil. Çizimde tanımlı bir bloğun kimliğini verin.", path), "expect": NOTHING},
    ]})
replace.append({"name": "verilen nesne bloğun yerleştirmesi değil", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(7)]},
     "result": failed("not_insert", "Verilen nesne “Kapı” bloğunun bir yerleştirmesi değil. Bu bloğun yerleştirmelerini verin.", "uids[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(4)]},
     "result": failed("not_insert", "Verilen nesne “Kapı” bloğunun bir yerleştirmesi değil. Bu bloğun yerleştirmelerini verin.", "uids[0]"), "expect": NOTHING},
]})
replace.append({"name": "kimlik olmayan metin", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": ["kapı"]},
     "result": failed("invalid_uid", "$any", "uids[0]"), "expect": NOTHING},
]})
BROKEN = copy.deepcopy(SETUP)
BROKEN["blocks"][2]["attributes"] = [att("ETİKET", P(0, 0), field="No: {NUMARA")]
replace.append({"name": "yeni bloğun alanı derlenmiyorsa hiçbir şey yazılmaz (yalnız bir dosya getirebilir)", "setup": BROKEN, "steps": [
    {"op": "execute", "input": {"from": PENCERE, "to": LAMBA}, "result": failed("invalid_field", "$any", "to"), "expect": NOTHING},
]})
replace.append({"name": "boş liste, olmayan nesne", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": []},
     "result": failed("no_entities", "Değişecek yerleştirme verilmedi. En az bir nesnenin kalıcı kimliğini verin.", "uids"), "expect": NOTHING},
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [NIL]},
     "result": failed("entity_not_found", f"“{NIL}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.", "uids[0]"), "expect": NOTHING},
]})
replace.append({"name": "yalnız kilitli katmandaki yerleştirme", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(3)]},
     "result": failed("layer_locked", "“Kilitli” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.", "uids[0]"), "expect": NOTHING},
]})
replace.append({"name": "beklenen sürüm", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "expectedRevision": "7"},
     "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": "$any", "path": "expectedRevision", "revision": "$current"}}, "expect": NOTHING},
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "expectedRevision": "yedi"},
     "result": failed("invalid_revision", "$any", "expectedRevision"), "expect": NOTHING},
]})
out, report = replaced(KAPI, PENCERE, [1, 2, 8])
replace.append({"name": "doğru sürümle yazılır, ikinci kez değiştirecek yerleştirme kalmaz", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "expectedRevision": "$current"}, "result": done(report, [LOCKED_SKIP])},
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(3)]},
     "result": failed("layer_locked", "“Kilitli” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.", "uids[0]")},
]})
out, report = replaced(PENCERE, KAPI, [4])
replace.append({"name": "değeri düşen yok: kapının etiketleri pencerenin değerini alır", "steps": [
    {"op": "execute", "input": {"from": PENCERE, "to": KAPI, "uids": [uid(4)]}, "result": done(report), "expect": {"entities": entities_expect(out)}},
]})
out, report = replaced(KAPI, LAMBA, [2])
assert report["dropped"] == ["NUMARA", "KAT"]
replace.append({"name": "özniteliksiz bloğa geçen yerleştirmenin değerleri düşer, başka verisi kalır", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": LAMBA, "uids": [uid(2)]}, "result": done(report), "expect": {"entities": entities_expect(out)}},
]})
out, report = replaced(KAPI, PENCERE, [1])
replace.append({"name": "taşınmış öznitelik yeni blokta taşınabilir değilse yeri düşer", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(1)]}, "result": done(report), "expect": {"entities": entities_expect(out)}},
]})
out, report = replaced(GRUP, LAMBA, [6])
replace.append({"name": "özniteliksiz iki blok: yalnız blok değişir", "steps": [
    {"op": "execute", "input": {"from": GRUP, "to": LAMBA}, "result": done(report), "expect": {"entities": entities_expect(out)}},
]})
replace.append({"name": "aynı kimlik iki kez verilirse bir kez sayılır", "steps": [
    {"op": "execute", "input": {"from": KAPI, "to": PENCERE, "uids": [uid(2), uid(2)]}, "result": done(replaced(KAPI, PENCERE, [2])[1])},
]})


replace.append({"name": "yayın yükseltme kaynağı bozuksa plan ve uygulama hiçbir şey yazmaz", "steps": [
    {"op": op, "input": {"from": KAPI, "to": PENCERE, "library": "{"},
     "result": failed("invalid_library", "Yayın kaynağı geçerli bir kentos.blocks JSON dosyası olmalı.", "library"), "expect": NOTHING}
    for op in ("validate", "plan", "execute")
]})

# CAD-ADV-06: independent parameter replacement cases. No KentOS evaluator is imported;
# the exact expected maps below are hand-computed from the input contracts.
def replacement_parameter_cases():
    linear = {"kind": "linear", "name": "W", "from": P(0, 0), "to": P(1, 0),
              "rule": {"min": .5, "max": 2, "step": .25}}
    visible = {"kind": "visibility", "name": "V", "states": [{"name": "Open"}, {"name": "Closed"}]}
    flip = {"kind": "flip", "name": "F", "a": P(0, 0), "b": P(0, 1)}
    point = {"kind": "point", "name": "P", "at": P(1, 0)}
    derived = {"kind": "linear", "name": "T", "from": P(0, 0), "to": P(2, 0), "rule": {"expression": "@W * 2"}}

    def changed(p, **fields):
        return {**copy.deepcopy(p), **fields}

    def add(name, old, new, kept, expected=None, error=None, units=("m", "m"),
            second=None, selected=None, locked=False):
        setup = copy.deepcopy(SETUP)
        setup["blocks"] = []
        for bid, label, ps, unit in [(KAPI, "Eski", old, units[0]), (PENCERE, "Yeni", new, units[1])]:
            block = {"id": bid, "name": label, "base": P(0, 0), "units": unit,
                     "entities": [{"kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": P(0, 0), "b": P(1, 0)}]}
            if ps is not None:
                block["dynamic"] = {"parameters": ps}
            setup["blocks"].append(block)
        setup["entities"] = []
        for i, values in enumerate([kept] + ([] if second is None else [second]), 1):
            e = {"kind": "insert", "id": i, "layerId": "kilitli" if locked and i == 2 else "kapilar",
                 "attrs": {"ROOM": f"R-{i}"}, "block": KAPI, "p": P(i * 3, 4), "scale": 2,
                 "rotation": .25, "mirror": True}
            if values:
                e["parameters"] = values
            setup["entities"].append(e)
        inp = {"from": KAPI, "to": PENCERE}
        if selected is not None:
            inp["uids"] = [uid(i) for i in selected]
        nothing = {"ids": list(range(1, len(setup["entities"]) + 1)), "canUndo": False, "dirty": False, "revision": "same"}
        if error:
            steps = [{"op": op, "input": inp, "result": failed("invalid_parameter_value", "$any", error), "expect": nothing}
                     for op in ("validate", "plan", "execute")]
        else:
            ids = selected if selected is not None else [i for i in range(1, len(setup["entities"]) + 1) if not (locked and i == 2)]
            report = {"replaced": [uid(i) for i in ids], "dropped": [], "places": 0, "fields": 0, "purged": False, "revision": "$current"}
            warnings = [LOCKED_SKIP] if locked else []
            after = copy.deepcopy(setup["entities"])
            for i in ids:
                after[i - 1]["block"] = PENCERE
                if expected:
                    after[i - 1]["parameters"] = expected
                else:
                    after[i - 1].pop("parameters", None)
            steps = [
                {"op": "validate", "input": inp, "result": done(None, warnings), "expect": nothing},
                {"op": "plan", "input": inp, "result": done(report, warnings), "expect": nothing},
                {"op": "execute", "input": inp, "result": done(report, warnings),
                 "expect": {"entities": {str(e["id"]): e for e in after}, "blocks": without_ids(setup["blocks"])}},
                {"op": "undo", "returns": "Bloğu başkasıyla değiştir", "expect": {"entities": {str(e["id"]): e for e in setup["entities"]}}},
            ]
        replace.append({"name": f"parametre koruması: {name}", "setup": setup, "steps": steps})

    add("aynı doğrusal girdiyi koru", [linear], [linear], {"W": 1.25}, {"W": 1.25})
    add("yeni varsayılanla aynı değer depolanmaz", [linear], [changed(linear, to=P(1.25, 0))], {"W": 1.25}, {})
    add("hedef formülü yeniden hesapla", [linear, derived], [linear, changed(derived, rule={"expression": "@W * 3"})],
        {"W": 1.25, "T": 2.5}, {"W": 1.25, "T": 3.75})
    constant = changed(derived, rule={"expression": "3"})
    add("yalnız hesaplanan sonuç düz blokta kullanıcı girdisi sayılmaz", [constant], None, {"T": 3}, {})
    add("düz örnekte hedef formülü hesapla", None, [constant], {}, {"T": 3})
    add("varsayılan örnek düz hedefe geçer", [linear], None, {}, {})
    add("görünüş girdisi korunur", [visible], [visible], {"V": "Closed"}, {"V": "Closed"})
    add("çevirme girdisi korunur", [flip], [flip], {"F": True}, {"F": True})
    add("yerel nokta korunur", [point], [point], {"P": P(1.5, .5)}, {"P": P(1.5, .5)})
    add("iki bağımsız girdi korunur", [linear, visible], [linear, visible], {"W": 1.25, "V": "Closed"}, {"W": 1.25, "V": "Closed"})
    add("yalnız seçilmiş örnek geçer", [linear], [linear], {"W": 1.25}, {"W": 1.25}, second={"W": 1.5}, selected=[1])
    add("hedefte ek varsayılan değer yazılmaz", [linear], [linear, flip], {"W": 1.25}, {"W": 1.25})
    add("kilitli uyumsuz örnek açık olanı engellemez", [linear], [changed(linear, rule={"max": 1.25})], {"W": 1.25}, {"W": 1.25}, second={"W": 1.5}, locked=True)
    add("ikincisi uyumsuzsa ilki de yazılmaz", [linear], [changed(linear, rule={"max": 1.25})], {"W": 1.25}, second={"W": 1.5}, error="uids[1].parameters.W")
    add("düz hedefte override kaybolmaz", [linear], None, {"W": 1.25}, error="uids[0].parameters.W")
    add("hedefte ad yok", [linear], [changed(linear, name="Width")], {"W": 1.25}, error="uids[0].parameters.W")
    add("ad büyük küçük harfe duyarlı", [linear], [changed(linear, name="w")], {"W": 1.25}, error="uids[0].parameters.W")
    add("uzunluk açıya çevrilmez", [linear], [{"kind": "angle", "name": "W", "center": P(0, 0), "base": 0}], {"W": 1.25}, error="uids[0].parameters.W")
    add("nokta kutupsala sessizce çevrilmez", [point], [{"kind": "polar", "name": "P", "from": P(0, 0), "to": P(1, 0)}], {"P": P(1.5, .5)}, error="uids[0].parameters.P")
    add("üst sınır", [linear], [changed(linear, rule={"max": 1})], {"W": 1.25}, error="uids[0].parameters.W")
    add("alt sınır", [linear], [changed(linear, to=P(1.5, 0), rule={"min": 1.5})], {"W": 1.25}, error="uids[0].parameters.W")
    add("adım", [linear], [changed(linear, rule={"step": .5})], {"W": 1.25}, error="uids[0].parameters.W")
    add("izinli liste", [linear], [changed(linear, rule={"list": [1, 1.5]})], {"W": 1.25}, error="uids[0].parameters.W")
    add("görünürlük durumu yok", [visible], [changed(visible, states=[{"name": "Open"}])], {"V": "Closed"}, error="uids[0].parameters.V")
    add("örnek değeri hedefte hesaplanan oldu", [linear], [changed(linear, rule={"expression": "1"})], {"W": 1.25}, error="uids[0].parameters.W")
    add("birimsizden fiziksele örtülü sayı dönüşümü yok", [linear], [linear], {"W": 1.25}, units=("unitless", "m"), error="uids[0].parameters.W")
    add("fizikselden birimsize örtülü sayı dönüşümü yok", [linear], [linear], {"W": 1.25}, units=("m", "unitless"), error="uids[0].parameters.W")
    add("iki fiziksel birim de kanonik metre", [linear], [linear], {"W": 1.25}, {"W": 1.25}, units=("mm", "m"))


replacement_parameter_cases()

# ── cad.blocks.query ─────────────────────────────────────────────────────

query = []
BY_NAME = {b["id"]: b for b in BLOCKS}


def counts(block_ids=None, layers=None):
    asked = [b for b in BLOCKS if block_ids is None or b["id"] in block_ids]

    def within(block_id, depth=1):
        out = {}
        for e in BY_NAME[block_id]["entities"]:
            if e["kind"] == "insert":
                out[e["block"]] = out.get(e["block"], 0) + 1
                for k, n in within(e["block"], depth + 1).items():
                    out[k] = out.get(k, 0) + n
        return out

    own, nested = {}, {}
    for e in ENTITIES:
        if e["kind"] != "insert" or (layers is not None and e["layerId"] not in layers):
            continue
        n, by = own.get(e["block"], (0, {}))
        by = dict(by)
        by[e["layerId"]] = by.get(e["layerId"], 0) + 1
        own[e["block"]] = (n + 1, by)
        for k, m in within(e["block"]).items():
            nested[k] = nested.get(k, 0) + m
    return [{"block": b["id"], "name": b["name"], "count": own.get(b["id"], (0, {}))[0],
             "layers": dict(sorted(own.get(b["id"], (0, {}))[1].items())), "nested": nested.get(b["id"], 0)} for b in asked]


def instances(block_ids=None, layers=None, where=()):
    out = []
    for e in ENTITIES:
        if e["kind"] != "insert" or (block_ids is not None and e["block"] not in block_ids):
            continue
        if layers is not None and e["layerId"] not in layers:
            continue
        b = BY_NAME[e["block"]]
        if all(meets(value_of(b, e, f["tag"]), f) for f in where):
            out.append(e)
    return out


LAYER_NAMES = {layer_["id"]: layer_["name"] for layer_ in LAYERS}


def schedule(block_ids=None, layers=None, where=(), columns=None):
    found = instances(block_ids, layers, where)
    asked = [b for b in BLOCKS if block_ids is None or b["id"] in block_ids]
    if columns is None:
        columns = []
        for b in asked:
            for a in b.get("attributes", []):
                if a["tag"] not in columns:
                    columns.append(a["tag"])
    rows = [[BY_NAME[e["block"]]["name"], LAYER_NAMES[e["layerId"]], e["p"]["x"], e["p"]["y"], e["rotation"] * 180.0 / math.pi]
            + [value_of(BY_NAME[e["block"]], e, t) for t in columns] for e in found]
    return {"uids": [uid(e["id"]) for e in found], "columns": ["Blok", "Katman", "X", "Y", "Dönüş"] + columns, "rows": rows}


def answer(**output):
    return done({k: v for k, v in output.items() if v})


def ask(name, inp, result):
    query.append({"name": name, "steps": [{"op": "execute", "input": inp, "result": result, "expect": NOTHING}]})


c = counts()
assert next(x for x in c if x["block"] == KAPI)["nested"] == 2
ask("say: her blok, katmana göre ve başka blokların içinden", {"report": "count"}, answer(counts=c))
ask("say: yalnız bir katmandakiler", {"report": "count", "layers": ["kapilar"]}, answer(counts=counts(layers=["kapilar"])))
ask("say: yerleştirmesi olmayan blok sıfırla", {"report": "count", "blocks": [LAMBA]}, answer(counts=counts([LAMBA])))
ask("say: istenen bloklar çizimin sırasıyla", {"report": "count", "blocks": [GRUP, KAPI]}, answer(counts=counts([KAPI, GRUP])))
for name, where in [
    ("bul: içeren, Türkçe büyük küçük harfe bakmadan", [{"tag": "NUMARA", "op": "contains", "value": "k-"}]),
    ("bul: eşit", [{"tag": "NUMARA", "op": "eq", "value": "k-1"}]),
    ("bul: eşit değil", [{"tag": "NUMARA", "op": "ne", "value": "K-1"}]),
    ("bul: boş değer (verilmemiş, varsayılanı da yok)", [{"tag": "ETİKET", "op": "empty"}]),
    ("bul: boş olmayan", [{"tag": "ETİKET", "op": "notEmpty"}]),
    ("bul: sabit özniteliğin değeri tanımındakidir", [{"tag": "ÜRETİCİ", "op": "eq", "value": "KENTOS"}]),
    ("bul: büyüktür, varsayılan değerle", [{"tag": "GENİŞLİK", "op": "gt", "value": "1.3"}]),
    ("bul: küçüktür", [{"tag": "GENİŞLİK", "op": "lt", "value": "1.3"}]),
    ("bul: bloğunda olmayan etiket boş okunur", [{"tag": "KAT", "op": "empty"}]),
    ("bul: koşulların hepsi", [{"tag": "NUMARA", "op": "contains", "value": "K"}, {"tag": "KAT", "op": "eq", "value": "2"}]),
]:
    ask(name, {"report": "instances", "where": where}, answer(uids=[uid(e["id"]) for e in instances(where=where)]))
ask("bul: blok ve katmanla daraltılır", {"report": "instances", "blocks": [KAPI], "layers": ["kapilar"]},
    answer(uids=[uid(e["id"]) for e in instances([KAPI], ["kapilar"])]))
ask("çizelge: bütün yerleştirmeler, blokların bütün etiketleri", {"report": "schedule"}, answer(**schedule()))
ask("bul: koşulsuz bütün yerleştirmeler, kilitli katmandakiler de", {"report": "instances"}, answer(uids=[uid(e["id"]) for e in instances()]))
ask("çizelge: istenen sütunlar ve bloklar", {"report": "schedule", "blocks": [PENCERE], "columns": ["GENİŞLİK"]},
    answer(**schedule([PENCERE], columns=["GENİŞLİK"])))
ask("çizelge: koşulla", {"report": "schedule", "where": [{"tag": "NUMARA", "op": "contains", "value": "p-"}]},
    answer(**schedule(where=[{"tag": "NUMARA", "op": "contains", "value": "p-"}])))
query.append({"name": "retler: blok, katman, koşul, sütun", "steps": [
    {"op": "execute", "input": {"report": "count", "blocks": [MISSING]},
     "result": failed("unknown_block", f"“{MISSING}” kimlikli blok çizimde tanımlı değil. Çizimde tanımlı bir bloğun kimliğini verin.", "blocks[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"report": "count", "layers": ["yok"]},
     "result": failed("layer_not_found", "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layers[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"report": "instances", "where": [{"tag": "NUMARA", "op": "eq"}]},
     "result": failed("invalid_condition", "1. koşul okunamadı: bu karşılaştırma bir değer ister.", "where[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"report": "instances", "where": [{"tag": "KAT", "op": "eq", "value": "1"}, {"tag": "KAT", "op": "lt", "value": "bir"}]},
     "result": failed("invalid_condition", "2. koşul okunamadı: küçüktür ve büyüktür bir sayı ister.", "where[1]"), "expect": NOTHING},
    {"op": "execute", "input": {"report": "instances", "where": [{"tag": " ", "op": "empty"}]},
     "result": failed("invalid_condition", "1. koşul okunamadı: koşulun etiketi boş.", "where[0]"), "expect": NOTHING},
    {"op": "execute", "input": {"report": "schedule", "blocks": [PENCERE], "columns": ["KAT"]},
     "result": failed("unknown_tag", "“KAT” etiketli öznitelik istenen bloklarda yok.", "columns[0]"), "expect": NOTHING},
]})


# ── Writing ──────────────────────────────────────────────────────────────


def compact(v):
    return json.dumps(v, ensure_ascii=False, separators=(", ", ": "))


def text_of(command, title, note, cases):
    out = ["{", '  "format": "kentos.command-cases",', '  "version": 1,', f'  "command": "{command}",', '  "commandVersion": 1,',
           f'  "title": {compact(title)},', f'  "note": {compact(note)},', f'  "setup": {compact(SETUP)},', '  "cases": [']
    blocks = []
    for case in cases:
        lines = ["    {", f'      "name": {compact(case["name"])},']
        if "setup" in case:
            lines.append(f'      "setup": {compact(case["setup"])},')
        lines.append('      "steps": [')
        lines.append(",\n".join(f"        {compact(step)}" for step in case["steps"]))
        lines += ["      ]", "    }"]
        blocks.append("\n".join(lines))
    out.append(",\n".join(blocks))
    out += ["  ]", "}"]
    return "\n".join(out) + "\n"


NOTE = "Written by scripts/fixtures/block_attribute_cases.py from docs/adr/0317; do not edit by hand."
FILES = {
    "cad.blocks.edit.attributes.json": text_of("cad.blocks.edit", "Blok düzenle: öznitelikleri eşitle, alanlar, konum, kart, seçeneklerin kuralları", NOTE, edit),
    "cad.blocks.replace.json": text_of("cad.blocks.replace", "Bloğu başkasıyla değiştir", NOTE, replace),
    "cad.blocks.query.json": text_of("cad.blocks.query", "Blokları say, bul ve çizelgele", NOTE, query),
}


def main():
    for name, cases in (("edit", edit), ("replace", replace), ("query", query)):
        assert len(cases) >= 20, (name, len(cases))
    if "--check" in sys.argv[1:]:
        for name, text in FILES.items():
            if (OUT / name).read_text(encoding="utf-8") != text:
                sys.exit(f"fixtures/commands/v1/{name} güncel değil")
        print(f"{len(edit)} + {len(replace)} + {len(query)} durum tutarlı")
        return
    for name, text in FILES.items():
        (OUT / name).write_text(text, encoding="utf-8")
    print(f"{len(edit)} + {len(replace)} + {len(query)} durum yazıldı")


main()
