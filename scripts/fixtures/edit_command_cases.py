"""The shared cases of the product command cad.entities.edit (docs/adr/0047).

    python3 scripts/fixtures/edit_command_cases.py           # writes the file
    python3 scripts/fixtures/edit_command_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.entities.edit.json. The checks, their order,
codes, paths and messages are written here by hand from the ADR, and so is
what each change makes of an object (`updated`, `inherited` below: the
contract's rules, not an implementation's output). The geometry is given in
the input; the command's handler must write it as given.

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import json
import math
import sys

style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, visible=True, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": visible, "locked": locked, "expanded": True, "style": style, "children": []}


def group(i, name, children, visible=True, locked=False):
    return {"id": i, "name": name, "type": "group", "visible": visible, "locked": locked, "expanded": True, "style": style, "children": children}


def P(x, y):
    return {"x": x, "y": y}


HALF_PI = math.pi / 2
HOLE = {"pts": [P(487038, 4420008), P(487042, 4420008), P(487042, 4420012), P(487038, 4420012)]}

ENTITIES = [
    {"kind": "line", "id": 1, "layerId": "yapi", "color": "#E5484D", "attrs": {"Tür": "Duvar"}, "label": "D1", "symbol": "cit", "a": P(487000, 4420000), "b": P(487020, 4420000)},
    {"kind": "polyline", "id": 2, "layerId": "yapi", "attrs": {"Ad": "Yol"}, "label": "Y1", "pts": [P(487000, 4420010), P(487010, 4420010), P(487010, 4420020)]},
    {"kind": "polygon", "id": 3, "layerId": "yapi", "attrs": {"Ada": "101"}, "pts": [P(487030, 4420000), P(487050, 4420000), P(487050, 4420020), P(487030, 4420020)], "holes": [HOLE]},
    {"kind": "arc", "id": 4, "layerId": "yapi", "attrs": {}, "c": P(487060, 4420000), "r": 5, "a0": 0, "a1": HALF_PI},
    {"kind": "line", "id": 5, "layerId": "kilitli", "attrs": {}, "a": P(487000, 4420030), "b": P(487010, 4420030)},
    {"kind": "line", "id": 6, "layerId": "eski", "attrs": {}, "a": P(487000, 4420035), "b": P(487010, 4420035)},
    {"kind": "line", "id": 7, "layerId": "gizli", "attrs": {}, "a": P(487000, 4420040), "b": P(487010, 4420040)},
    {"kind": "circle", "id": 8, "layerId": "yapi", "attrs": {}, "c": P(487070, 4420010), "r": 3},
]
BY_ID = {e["id"]: e for e in ENTITIES}
IDS = [e["id"] for e in ENTITIES]

SETUP = {
    "format": "kentos.document",
    "version": 1,
    "name": "Ürün komutu",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad", "plotScale": 1000, "workspace": "gis", "drawingFont": "barlow"},
    "origin": {"x": 487000, "y": 4420000},
    "layers": [
        layer("yapi", "Yapı"),
        layer("kilitli", "Kilitli katman", locked=True),
        layer("gizli", "Gizli katman", visible=False),
        group("arsiv", "Arşiv", [layer("eski", "Eski")], locked=True),
    ],
    "activeLayer": "yapi",
    "entities": ENTITIES,
    "styles": {"items": [], "categories": []},
}

# ── What a change makes of an object (the contract) ────────────────────

# The geometry fields of each kind: what `update` replaces.
GEOMETRY = {
    "point": ["p", "z", "parts"],
    "line": ["a", "b"],
    "polyline": ["pts", "bulges", "holes", "parts"],
    "polygon": ["pts", "bulges", "holes", "parts"],
    "circle": ["c", "r"],
    "arc": ["c", "r", "a0", "a1"],
    "ellipse": ["c", "major", "ratio", "t0", "t1"],
    "spline": ["pts", "closed"],
    "xline": ["p", "dir"],
    "ray": ["p", "dir"],
    "text": ["p", "text", "height", "rotation", "align", "widthFactor", "mask", "path"],
    "dimension": ["a", "b", "offset", "height", "text", "style", "angle", "c", "mask", "za", "zb",
                  # Its look (docs/adr/0183 §3) and lines (docs/adr/0205 §6).
                  "dimStyle", "arrow", "arrowSize", "extOffset", "extBeyond", "textGap", "textPlace", "decimals", "unit", "prefix", "suffix", "font",
                  "dimLineColor", "dimLineWeight", "dimLineType", "extColor", "extWeight", "extLineType", "textColor"],
    "hatch": ["ring", "holes", "pattern"],
    "insert": ["block", "p", "scale", "rotation", "mirror"],
    "leader": ["pts", "text", "height", "rotation", "arrow", "mask", "arrowSize"],
    "table": ["p", "rotation", "height", "rows", "columns", "cells", "merges", "aligns", "header", "grid", "frame", "textStyle", "font", "bold",
              "italic", "oblique", "source"],
    "image": ["p", "width", "height", "rotation", "mirror", "asset", "file", "clip", "opacity"],
    "raster": ["affine", "width", "height", "bands", "sample", "asset", "file", "srid", "style", "opacity"],
}


def E(i):
    return json.loads(json.dumps(BY_ID[i]))


def reshaped(e, geometry):
    """`update` of the object `e`: another geometry; every other field of its own stays.
    An insert is mirrored or has no `mirror` (docs/adr/0144)."""
    out = {k: v for k, v in e.items() if k != "kind" and k not in GEOMETRY[e["kind"]]}
    out.update(json.loads(json.dumps(geometry)))
    if out.get("kind") in ("insert", "image") and out.get("mirror") is not True:
        out.pop("mirror", None)
    # A text's defaults are no fields (docs/adr/0145): no mask, a width factor of 1.
    if out.get("kind") == "text":
        if out.get("mask") is not True:
            out.pop("mask", None)
        if out.get("widthFactor") == 1:
            out.pop("widthFactor")
    # So is a leader's mask (docs/adr/0146 §1), and a dimension's (docs/adr/0147).
    if out.get("kind") in ("leader", "dimension") and out.get("mask") is not True:
        out.pop("mask", None)
    return out


def updated(i, geometry):
    """`update`: the object with another geometry; every other field of its own stays."""
    return reshaped(E(i), geometry)


def inherited(i, geometry, keep, slot, whole=False):
    """`replace` (in slot i) and `add` (in a new slot): the layer and the colour; the
    attributes and the label with keepData; the symbol and the look only for Kır, Birleştir
    and Yönü çevir (`whole`, docs/adr/0296)."""
    e = E(i)
    out = json.loads(json.dumps(geometry))
    out["id"] = slot
    out["layerId"] = e["layerId"]
    if "color" in e:
        out["color"] = e["color"]
    out["attrs"] = e["attrs"] if keep else {}
    if keep and "label" in e:
        out["label"] = e["label"]
    if whole:
        for k in ("symbol", "lineType", "lineTypeScale", "transparency", "order"):
            if k in e:
                out[k] = e[k]
    return out


def line(ax, ay, bx, by):
    return {"kind": "line", "a": P(ax, ay), "b": P(bx, by)}


def uid(i):
    return f"$uidOf:{i}"


def done(changed=(), created=(), removed=()):
    return {"status": "completed", "output": {"changed": list(changed), "created": list(created), "removed": list(removed), "revision": "$current"}, "warnings": []}


def failed(code, message, path):
    return {"status": "failed", "error": {"code": code, "message": message, "path": path}}


def ids_after(removed=(), added=()):
    return [i for i in IDS if i not in removed] + list(added)


NOTHING = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
UID_MESSAGE = "“{}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın."
MISSING = "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f"
MISSING_MESSAGE = f"“{MISSING}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin."
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."


def locked_message(name):
    return f"“{name}” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın."


# A closed area's ring may have 2 corners when one of its two edges is an arc (a circle made an area, a lens,
# a circular segment); a hatch's ring may not.
RING_TOO_FEW = "Kapalı alanın en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin."
HOLE_TOO_FEW = "{}. deliğin en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın."


def not_finite_message(n):
    return f"{n}. değişikliğin geometrisinde sonlu olmayan bir değer var (NaN ya da sonsuz). Geometriyi sonlu sayılarla verin."


cases = []

# ── Writing ────────────────────────────────────────────────────────────

extended = line(487000, 4420000, 487030, 4420000)
cases.append({
    "name": "update (Uzat): yalnız geometri değişir; yuvası, kalıcı kimliği, katmanı, rengi, öznitelikleri, etiketi ve simgesi kalır; tek adımda geri alınır, yinelenir",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": extended}]}, "result": done(changed=[uid(1)]),
         "expect": {"ids": IDS, "entities": {"1": updated(1, extended)}, "uids": {"1": "cizgi"}, "canUndo": True, "canRedo": False, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": "Uzat", "note": "Uzat aracının adımı.", "expect": {"entities": {"1": E(1)}, "uids": {"1": "cizgi"}, "canUndo": False, "canRedo": True, "revision": "changed"}},
        {"op": "redo", "returns": "Uzat", "expect": {"entities": {"1": updated(1, extended)}, "canUndo": True, "canRedo": False, "revision": "changed"}},
    ],
})

left, right = line(487000, 4420000, 487008, 4420000), line(487012, 4420000, 487020, 4420000)
cases.append({
    "name": "replace ve add (Buda): ilk parça nesnenin kendisidir (yuvası, kalıcı kimliği, katmanı, rengi); keepData yoksa öznitelik ve etiket gelmez; simge hiç gelmez; öbür parça ondan yeni nesnedir",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "replace", "uid": uid(1), "geometry": left}, {"kind": "add", "from": uid(1), "geometry": right}]},
         "result": done(changed=[uid(1)], created=[uid(9)]),
         "expect": {"ids": ids_after(added=[9]), "entities": {"1": inherited(1, left, False, 1), "9": inherited(1, right, False, 9)}, "uids": {"1": "cizgi", "9": "new"}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Buda", "note": "İki parça tek adımda geri alınır; nesne kimliğiyle yerine döner.", "expect": {"ids": IDS, "entities": {"1": E(1)}, "uids": {"1": "cizgi"}, "canUndo": False}},
    ],
})

bent = {"kind": "polyline", "pts": [P(487000, 4420000), P(487010, 4420002), P(487020, 4420000)]}
cases.append({
    "name": "replace keepData ile (Köşe ekle): çizgi yerinde çoklu çizgi olur; öznitelikleri ve etiketi kalır, simgesi gelmez",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "vertexAdd", "changes": [{"kind": "replace", "uid": uid(1), "geometry": bent, "keepData": True}]}, "result": done(changed=[uid(1)]),
         "expect": {"ids": IDS, "entities": {"1": inherited(1, bent, True, 1)}, "uids": {"1": "cizgi"}, "revision": "changed"}},
        {"op": "undo", "returns": "Köşe ekle", "expect": {"entities": {"1": E(1)}, "uids": {"1": "cizgi"}}},
    ],
})

straight = line(487000, 4420010, 487010, 4420020)
cases.append({
    "name": "update türü de değiştirir (Köşe sil): çoklu çizgi yerinde çizgi olur, öbür alanları kalır",
    "steps": [
        {"op": "captureUid", "id": 2, "as": "yol"},
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(2), "geometry": straight}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": updated(2, straight)}, "uids": {"2": "yol"}, "revision": "changed"}},
        {"op": "undo", "returns": "Köşe sil", "expect": {"entities": {"2": E(2)}, "uids": {"2": "yol"}}},
    ],
})

# The grips (ADR 0068): a grip dragged, and the grip menu's edge edits. The whole geometry is given, the area's
# hole with it; every other field of the object stays.
GRIPPED = {"kind": "polygon", "pts": [P(487030, 4420000), P(487052, 4419998), P(487050, 4420020), P(487030, 4420020)], "holes": [HOLE]}
ARCED = {"kind": "polygon", "pts": BY_ID[3]["pts"], "bulges": [-0.5, 0, 0, 0], "holes": [HOLE]}
STRAIGHTENED = {"kind": "polygon", "pts": BY_ID[3]["pts"], "holes": [HOLE]}
cases.append({
    "name": "Tutamaçla düzenle: sürüklenen köşe; nesne yerinde ve kimliğiyle, deliği ve verisiyle kalır; tek adım",
    "steps": [
        {"op": "captureUid", "id": 3, "as": "ada"},
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(3), "geometry": GRIPPED}]}, "result": done(changed=[uid(3)]),
         "expect": {"ids": IDS, "entities": {"3": updated(3, GRIPPED)}, "uids": {"3": "ada"}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Tutamaçla düzenle", "expect": {"entities": {"3": E(3)}, "uids": {"3": "ada"}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Yaya dönüştür ve Düz kenar yap: kenarın yay değeri verilir, sonra kaldırılır; her biri tek adım, adı işlemin",
    "steps": [
        {"op": "execute", "input": {"operation": "arcEdge", "changes": [{"kind": "update", "uid": uid(3), "geometry": ARCED}]}, "result": done(changed=[uid(3)]),
         "expect": {"entities": {"3": updated(3, ARCED)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "straightEdge", "changes": [{"kind": "update", "uid": uid(3), "geometry": STRAIGHTENED}]}, "result": done(changed=[uid(3)]),
         "note": "Yay değeri kalmayan kapalı alan yay değerleri olmadan yazılır.", "expect": {"entities": {"3": updated(3, STRAIGHTENED)}, "revision": "changed"}},
        {"op": "undo", "returns": "Düz kenar yap", "expect": {"entities": {"3": updated(3, ARCED)}}},
        {"op": "undo", "returns": "Yaya dönüştür", "expect": {"entities": {"3": E(3)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "tutamaç kilitli katmandaki nesneyi düzenlemez (katman, tutamaç beklerken kilitlenmişse): hiçbir şey yazılmaz",
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(5), "geometry": line(487000, 4420030, 487012, 4420030)}]},
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "expect": {**NOTHING, "entities": {"5": E(5)}}},
    ],
})

chain = {"kind": "polyline", "pts": [P(487020, 4420000), P(487000, 4420000), P(487000, 4420010), P(487010, 4420010), P(487010, 4420020)]}
cases.append({
    "name": "Birleştir: zincir ilk nesnesinin yerinde, kimliğiyle ve verisiyle (keepData) yazılır; öbürü silinir; tek adım",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "captureUid", "id": 2, "as": "yol"},
        {"op": "execute", "input": {"operation": "join", "changes": [{"kind": "replace", "uid": uid(2), "geometry": chain, "keepData": True}, {"kind": "remove", "uid": uid(1)}]},
         "result": done(changed=["$uid:yol"], removed=["$uid:cizgi"]),
         "expect": {"ids": ids_after(removed=[1]), "entities": {"2": inherited(2, chain, True, 2)}, "uids": {"2": "yol"}, "revision": "changed"}},
        {"op": "undo", "returns": "Birleştir", "note": "Silinen nesne de kimliğiyle yerine döner.", "expect": {"ids": IDS, "entities": {"1": E(1), "2": E(2)}, "uids": {"1": "cizgi", "2": "yol"}}},
    ],
})

piece1, piece2 = line(487000, 4420010, 487010, 4420010), line(487010, 4420010, 487010, 4420020)
cases.append({
    "name": "Patlat: nesne silinir, parçaları ondan yeni nesnelerdir (katmanı ve rengi; öznitelik ve etiket gelmez); remove'dan sonra da add aynı nesneden gelebilir",
    "steps": [
        {"op": "captureUid", "id": 2, "as": "yol"},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "remove", "uid": uid(2)}, {"kind": "add", "from": uid(2), "geometry": piece1}, {"kind": "add", "from": uid(2), "geometry": piece2}]},
         "result": done(created=[uid(9), uid(10)], removed=["$uid:yol"]),
         "expect": {"ids": ids_after(removed=[2], added=[9, 10]), "entities": {"9": inherited(2, piece1, False, 9), "10": inherited(2, piece2, False, 10)}, "uids": {"9": "new", "10": "new"}, "revision": "changed"}},
        {"op": "undo", "returns": "Patlat", "expect": {"ids": IDS, "entities": {"2": E(2)}, "uids": {"2": "yol"}}},
    ],
})

copy = line(487000, 4420001, 487020, 4420001)
cases.append({
    "name": "Ötele: yeni nesne kaynağının katmanını ve rengini alır; kaynak değişmez",
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(1), "geometry": copy}]}, "result": done(created=[uid(9)]),
         "expect": {"ids": ids_after(added=[9]), "entities": {"1": E(1), "9": inherited(1, copy, False, 9)}, "uids": {"9": "new"}, "revision": "changed"}},
        {"op": "undo", "returns": "Ötele", "expect": {"ids": IDS}},
    ],
})

rounded = {"kind": "polygon", "pts": [P(487030, 4420000), P(487048, 4420000), P(487050, 4420002), P(487050, 4420020), P(487030, 4420020)], "bulges": [0, 0.41421356237309503, 0, 0, 0], "holes": [HOLE]}
fillet_arc = {"kind": "arc", "c": P(487010, 4420010), "r": 2, "a0": 0, "a1": HALF_PI}
cases.append({
    "name": "Köşe yuvarla: delikli kapalı alan verilen geometriyle (delikleri dahil) güncellenir; yay başka bir nesneden yeni nesnedir; tek adım",
    "steps": [
        {"op": "execute", "input": {"operation": "fillet", "changes": [{"kind": "update", "uid": uid(3), "geometry": rounded}, {"kind": "add", "from": uid(1), "geometry": fillet_arc}]},
         "result": done(changed=[uid(3)], created=[uid(9)]),
         "expect": {"ids": ids_after(added=[9]), "entities": {"3": updated(3, rounded), "9": inherited(1, fillet_arc, False, 9)}, "revision": "changed"}},
        {"op": "undo", "returns": "Köşe yuvarla", "expect": {"ids": IDS, "entities": {"3": E(3)}}},
    ],
})

cut1, cut2 = line(487000, 4420000, 487018, 4420000), {"kind": "arc", "c": P(487060, 4420000), "r": 5, "a0": 0.25, "a1": HALF_PI}
cases.append({
    "name": "Pah: iki nesne birden güncellenir, girdinin sırasıyla; tek adım",
    "steps": [
        {"op": "execute", "input": {"operation": "chamfer", "changes": [{"kind": "update", "uid": uid(4), "geometry": cut2}, {"kind": "update", "uid": uid(1), "geometry": cut1}]},
         "result": done(changed=[uid(4), uid(1)]),
         "expect": {"ids": IDS, "entities": {"1": updated(1, cut1), "4": updated(4, cut2)}, "revision": "changed"}},
        {"op": "undo", "returns": "Pah", "expect": {"entities": {"1": E(1), "4": E(4)}, "canUndo": False}},
    ],
})

broken = {"kind": "arc", "c": P(487070, 4420010), "r": 3, "a0": 1, "a1": 5}
longer = {"kind": "arc", "c": P(487060, 4420000), "r": 5, "a0": 0, "a1": 2}
stretched = line(487000, 4420000, 487020, 4420004)
cases.append({
    "name": "adımın adı işlemindir: Kır (daire yerinde yay olur), Uzat-kısalt, Esnet",
    "steps": [
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "replace", "uid": uid(8), "geometry": broken}]}, "result": done(changed=[uid(8)]),
         "expect": {"entities": {"8": inherited(8, broken, False, 8)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "lengthen", "changes": [{"kind": "update", "uid": uid(4), "geometry": longer}]}, "result": done(changed=[uid(4)]),
         "expect": {"entities": {"4": updated(4, longer)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "update", "uid": uid(1), "geometry": stretched}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": updated(1, stretched)}, "revision": "changed"}},
        {"op": "undo", "returns": "Esnet"},
        {"op": "undo", "returns": "Uzat-kısalt"},
        {"op": "undo", "returns": "Kır", "expect": {"entities": {"1": E(1), "4": E(4), "8": E(8)}, "canUndo": False}},
    ],
})

HATCH = {"kind": "hatch", "ring": [P(487030, 4420000), P(487050, 4420000), P(487050, 4420020), P(487030, 4420020)],
         "holes": [[P(487038, 4420008), P(487042, 4420008), P(487042, 4420012)]], "pattern": {"type": "lines", "angle": 45, "spacing": 1.5}}
DIMENSION = {"kind": "dimension", "a": P(487000, 4420000), "b": P(487020, 4420000), "offset": 3, "height": 0.5, "text": "20,00", "style": "linear", "angle": 0}
HATCH_STRETCHED = {**HATCH, "ring": [P(487030, 4420000), P(487055, 4420000), P(487055, 4420020), P(487030, 4420020)]}
DIMENSION_STRETCHED = {**DIMENSION, "b": P(487025, 4420000)}
hatch_made, dimension_made = inherited(3, HATCH, False, 9), inherited(1, DIMENSION, False, 10)
cases.append({
    "name": "tarama ve ölçü de yazılır: add ile yapılır, Esnet ile köşeleri update edilir; deseni, stili, yazısı kalır",
    "note": "Esnet taramanın ve ölçünün pencerede kalan köşelerini taşır (ADR 0047, 2. kısım).",
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(3), "geometry": HATCH}, {"kind": "add", "from": uid(1), "geometry": DIMENSION}]},
         "result": done(created=[uid(9), uid(10)]),
         "expect": {"ids": ids_after(added=[9, 10]), "entities": {"9": hatch_made, "10": dimension_made}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "update", "uid": uid(9), "geometry": HATCH_STRETCHED}, {"kind": "update", "uid": uid(10), "geometry": DIMENSION_STRETCHED}]},
         "result": done(changed=[uid(9), uid(10)]),
         "expect": {"entities": {"9": reshaped(hatch_made, HATCH_STRETCHED), "10": reshaped(dimension_made, DIMENSION_STRETCHED)}, "revision": "changed"}},
        {"op": "undo", "returns": "Esnet", "expect": {"entities": {"9": hatch_made, "10": dimension_made}}},
    ],
})

cases.append({
    "name": "taramanın ve deliklerinin en az 3 köşesi olmalı; ölçünün ve taramanın sayıları sonlu olmalı",
    "steps": [
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "add", "from": uid(3), "geometry": {**HATCH, "ring": HATCH["ring"][:2]}}]},
         "result": failed("too_few_corners", "Taramanın en az 3 köşesi olmalı; 2 köşe verildi. Eksik köşeleri ekleyin.", "changes[0].geometry.ring"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "add", "from": uid(3), "geometry": {**HATCH, "holes": [HATCH["holes"][0][:2]]}}]},
         "result": failed("too_few_corners", "1. deliğin en az 3 köşesi olmalı; 2 köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın.", "changes[0].geometry.holes[0]"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "add", "from": uid(1), "geometry": DIMENSION}]}, "nonFinite": {"changes[0].geometry.offset": "NaN"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "add", "from": uid(1), "geometry": DIMENSION}, {"kind": "add", "from": uid(3), "geometry": HATCH}]}, "nonFinite": {"changes[1].geometry.pattern.spacing": "Infinity"},
         "result": failed("not_finite", not_finite_message(2), "changes[1].geometry"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "stretch", "changes": [{"kind": "add", "from": uid(3), "geometry": HATCH}]}, "nonFinite": {"changes[0].geometry.ring[2].y": "-Infinity"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "Buda, bir parça bile kalmazsa: nesne silinir",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "remove", "uid": uid(1)}]}, "result": done(removed=["$uid:cizgi"]),
         "expect": {"ids": ids_after(removed=[1]), "revision": "changed"}},
        {"op": "undo", "returns": "Buda", "expect": {"ids": IDS, "uids": {"1": "cizgi"}}},
    ],
})

cases.append({
    "name": "geometrisi aynı kalan update adım yazmaz; çıktı onu yine sayar",
    "steps": [
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(4), "geometry": {"kind": "arc", "c": P(487060, 4420000), "r": 5, "a0": 0, "a1": HALF_PI}}]},
         "result": done(changed=[uid(4)]), "expect": NOTHING},
    ],
})

hidden = line(487000, 4420040, 487012, 4420040)
cases.append({
    "name": "gizli katmandaki nesne de düzenlenir; uyarı yok",
    "steps": [
        {"op": "execute", "input": {"operation": "lengthen", "changes": [{"kind": "update", "uid": uid(7), "geometry": hidden}]}, "result": done(changed=[uid(7)]),
         "expect": {"entities": {"7": updated(7, hidden)}, "revision": "changed"}},
    ],
})

# ── Refusals, in the contract's order ──────────────────────────────────

cases.append({
    "name": "değişiklik verilmedi: no_changes",
    "steps": [
        {"op": "execute", "input": {"operation": "trim", "changes": []}, "result": failed("no_changes", "Yapılacak değişiklik verilmedi. En az bir değişiklik verin.", "changes"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "kimlik küçük harfli, tireli bir UUID yazısıdır; ilk bozuk kimlik söylenir, add'de from",
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "update", "uid": uid(1), "geometry": extended}, {"kind": "add", "from": MISSING.upper(), "geometry": copy}]},
         "result": failed("invalid_uid", UID_MESSAGE.format(MISSING.upper()), "changes[1].from"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "remove", "uid": "12"}]}, "result": failed("invalid_uid", UID_MESSAGE.format("12"), "changes[0].uid"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "çoklu çizginin en az 2 noktası, kapalı alanın ve deliğinin en az 3 köşesi olmalı",
    "steps": [
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(2), "geometry": {"kind": "polyline", "pts": [P(487000, 4420010)]}}]},
         "result": failed("too_few_points", "Çoklu çizginin en az 2 noktası olmalı; 1 nokta verildi. Eksik noktaları ekleyin.", "changes[0].geometry.pts"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(3), "geometry": {"kind": "polygon", "pts": [P(487030, 4420000), P(487050, 4420000)]}}]},
         "result": failed("too_few_corners", RING_TOO_FEW.format(2), "changes[0].geometry.pts"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "fillet", "changes": [{"kind": "update", "uid": uid(3), "geometry": {"kind": "polygon", "pts": rounded["pts"], "holes": [HOLE, {"pts": [P(487032, 4420015), P(487034, 4420015)]}]}}]},
         "result": failed("too_few_corners", HOLE_TOO_FEW.format(2, 2), "changes[0].geometry.holes[1].pts"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "NaN ya da sonsuz değer yazılmaz; ileti hangi değişikliğin olduğunu söyler",
    "steps": [
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": extended}]}, "nonFinite": {"changes[0].geometry.b.x": "NaN"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "replace", "uid": uid(1), "geometry": left}, {"kind": "add", "from": uid(1), "geometry": bent}]}, "nonFinite": {"changes[1].geometry.pts[1].y": "Infinity"},
         "result": failed("not_finite", not_finite_message(2), "changes[1].geometry"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "lengthen", "changes": [{"kind": "update", "uid": uid(4), "geometry": longer}]}, "nonFinite": {"changes[0].geometry.a1": "-Infinity"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "fillet", "changes": [{"kind": "update", "uid": uid(3), "geometry": rounded}]}, "nonFinite": {"changes[0].geometry.bulges[1]": "NaN"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "note": "Yay değeri de geometrinin sayısıdır.", "expect": NOTHING},
    ],
})

cases.append({
    "name": "dairenin ve yayın yarıçapı sıfırdan büyük olmalı",
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(8), "geometry": {"kind": "circle", "c": P(487070, 4420010), "r": 0}}]},
         "result": failed("invalid_radius", "Yarıçap sıfırdan büyük olmalı. Pozitif bir yarıçap verin.", "changes[0].geometry.r"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "replace", "uid": uid(8), "geometry": {"kind": "arc", "c": P(487070, 4420010), "r": -3, "a0": 1, "a1": 5}}]},
         "result": failed("invalid_radius", "Yarıçap sıfırdan büyük olmalı. Pozitif bir yarıçap verin.", "changes[0].geometry.r"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "girdinin hatası çizimin durumundan önce gelir: geometri, sürümden ve nesneden önce denetlenir",
    "steps": [
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": MISSING, "geometry": extended}, {"kind": "update", "uid": uid(2), "geometry": {"kind": "polyline", "pts": [P(487000, 4420010)]}}], "expectedRevision": "999"},
         "result": failed("too_few_points", "Çoklu çizginin en az 2 noktası olmalı; 1 nokta verildi. Eksik noktaları ekleyin.", "changes[1].geometry.pts"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "beklenen sürüm ondalık bir tamsayı yazısıdır",
    "steps": [
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": extended}], "expectedRevision": "07"},
         "result": failed("invalid_revision", "Beklenen sürüm “07” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "çizim beklenen sürümde değilse hiçbir şey yazılmaz: conflict; çakışma nesneden ve kilitten önce",
    "steps": [
        {"op": "captureRevision", "as": "r0"},
        {"op": "execute", "input": {"operation": "lengthen", "changes": [{"kind": "update", "uid": uid(4), "geometry": longer}]}, "result": done(changed=[uid(4)])},
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": extended}], "expectedRevision": "$r0"},
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT, "path": "expectedRevision", "revision": "$current"}},
         "expect": {"entities": {"1": E(1)}, "revision": "same"}},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "remove", "uid": uid(5)}, {"kind": "remove", "uid": MISSING}], "expectedRevision": "$r0"},
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT, "path": "expectedRevision", "revision": "$current"}},
         "expect": {"revision": "same"}},
    ],
})

cases.append({
    "name": "çizimde olmayan kimlik: entity_not_found; add'in kaynağı da; hiçbir şey yazılmaz",
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "update", "uid": uid(1), "geometry": extended}, {"kind": "add", "from": MISSING, "geometry": copy}]},
         "result": failed("entity_not_found", MISSING_MESSAGE, "changes[1].from"), "expect": {**NOTHING, "entities": {"1": E(1)}}},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "remove", "uid": MISSING}]}, "result": failed("entity_not_found", MISSING_MESSAGE, "changes[0].uid"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "bir nesne tek değişiklikle değişir: repeated_entity; add'ler aynı nesneden gelebilir",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "update", "uid": uid(1), "geometry": left}, {"kind": "remove", "uid": uid(1)}]},
         "result": failed("repeated_entity", "“$uid:cizgi” kimlikli nesne birden çok değişiklikte değişiyor. Bir nesneye tek değişiklik verin.", "changes[1].uid"), "expect": NOTHING},
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "replace", "uid": uid(1), "geometry": left}, {"kind": "add", "from": uid(1), "geometry": right}, {"kind": "add", "from": uid(1), "geometry": copy}]},
         "result": done(changed=[uid(1)], created=[uid(9), uid(10)]),
         "expect": {"ids": ids_after(added=[9, 10]), "entities": {"9": inherited(1, right, False, 9, whole=True), "10": inherited(1, copy, False, 10, whole=True)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "kilitli katmandaki nesne düzenlenmez: düzenleme bütün yazılır ya da hiç",
    "note": "Parçalar birbirine aittir (budanan nesnenin kalanı, birleşen zincir): bir kısmı yazılmaz.",
    "steps": [
        {"op": "execute", "input": {"operation": "join", "changes": [{"kind": "replace", "uid": uid(1), "geometry": chain, "keepData": True}, {"kind": "remove", "uid": uid(5)}]},
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[1].uid"), "expect": {**NOTHING, "entities": {"1": E(1), "5": E(5)}}},
    ],
})

cases.append({
    "name": "kilitli grubun katmanındaki nesneden de nesne yapılmaz",
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(6), "geometry": line(487000, 4420036, 487010, 4420036)}]},
         "result": failed("layer_locked", locked_message("Eski"), "changes[0].from"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "doğrulama hiçbir şey yazmaz; plan yazılacak nesneleri gösterir (yeninin yuvası 0); yazma planın sürümüyle planı yazar",
    "steps": [
        {"op": "validate", "input": {"operation": "trim", "changes": [{"kind": "replace", "uid": uid(1), "geometry": left}, {"kind": "add", "from": uid(1), "geometry": right}]},
         "result": {"status": "completed", "output": None, "warnings": []}, "expect": NOTHING},
        {"op": "plan", "input": {"operation": "trim", "changes": [{"kind": "replace", "uid": uid(1), "geometry": left}, {"kind": "add", "from": uid(1), "geometry": right}]},
         "result": {"status": "completed", "output": {"changed": [inherited(1, left, False, 1)], "created": [inherited(1, right, False, 0)], "removed": [], "revision": "$current"}, "warnings": []}, "expect": NOTHING},
        {"op": "captureRevision", "as": "plan"},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "replace", "uid": uid(1), "geometry": left}, {"kind": "add", "from": uid(1), "geometry": right}], "expectedRevision": "$plan"},
         "result": done(changed=[uid(1)], created=[uid(9)]), "expect": {"entities": {"1": inherited(1, left, False, 1), "9": inherited(1, right, False, 9)}, "revision": "changed"}},
    ],
})

# ── Öznitelikler: a value typed into a geometry row (operation properties) ──

# Their own drawing: a point with its elevation, a text, a dimension with its own
# text, a hatch with a symbol, and a text on the locked layer.
PROPS_RING = [P(487030, 4420060), P(487050, 4420060), P(487050, 4420080), P(487030, 4420080)]
PROPS_ENTITIES = [
    {"kind": "point", "id": 1, "layerId": "yapi", "attrs": {"Ad": "P1"}, "label": "P1", "p": P(487080, 4420000), "z": 12.5},
    {"kind": "text", "id": 2, "layerId": "yapi", "color": "#E5484D", "attrs": {}, "p": P(487080, 4420010), "text": "Park", "height": 2.5, "rotation": 0},
    {"kind": "dimension", "id": 3, "layerId": "yapi", "attrs": {}, "a": P(487000, 4420050), "b": P(487020, 4420050), "offset": 3, "height": 0.5, "text": "20 m", "style": "linear", "angle": 0},
    {"kind": "hatch", "id": 4, "layerId": "yapi", "attrs": {"Tür": "Yeşil"}, "symbol": "cim", "ring": PROPS_RING, "pattern": {"type": "lines", "angle": 45, "spacing": 1.5}},
    {"kind": "text", "id": 5, "layerId": "kilitli", "attrs": {}, "p": P(487080, 4420030), "text": "Kilit", "height": 2.5, "rotation": 0},
]
PROPS_SETUP = {**SETUP, "entities": PROPS_ENTITIES}
PROPS_BY_ID = {e["id"]: e for e in PROPS_ENTITIES}
PROPS_NOTHING = {"ids": [e["id"] for e in PROPS_ENTITIES], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def PE(i):
    return json.loads(json.dumps(PROPS_BY_ID[i]))


def geometry_of(i, **fields):
    """The object's geometry with some of its fields changed; a field given None is left out."""
    e = PE(i)
    g = {k: v for k, v in e.items() if k == "kind" or k in GEOMETRY[e["kind"]]}
    g.update(fields)
    return {k: v for k, v in g.items() if v is not None}


def properties(i, geometry):
    return {"operation": "properties", "changes": [{"kind": "update", "uid": uid(i), "geometry": geometry}]}


EMPTY_TEXT = "Yazının metni boş olamaz; yalnız boşluktan oluşan metin de boştur. Yazıya bir metin verin."

moved_point = geometry_of(1, p=P(487081.25, 4420000))
cases.append({
    "name": "properties (Öznitelikler): noktanın Y'si yazılır; kotu, öznitelikleri ve etiketi kalır; adım “Değiştir”",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "nokta"},
        {"op": "execute", "input": properties(1, moved_point), "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(PE(1), moved_point)}, "uids": {"1": "nokta"}, "canUndo": True, "canRedo": False, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "note": "Belgenin kendi adı: Öznitelikler komuttan önce de böyle yazıyordu.", "expect": {"entities": {"1": PE(1)}, "uids": {"1": "nokta"}, "canUndo": False}},
    ],
})

retyped = geometry_of(2, text="Park alanı", height=3, rotation=90)
cases.append({
    "name": "properties: yazının metni, yüksekliği ve açısı; rengi kalır",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(2, retyped), "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), retyped)}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"2": PE(2)}}},
    ],
})

# A text that writes an object's label (docs/adr/0175 §4; its object is not in this drawing, the rule here is the
# text's own): an update keeps its link; the document then breaks it when the text's place, text, height, turn or
# alignment changed, and keeps it when only its mask or width did.
LINKED_TO = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4003"
LINKED = {"kind": "text", "id": 6, "layerId": "yapi", "attrs": {}, "p": P(487090, 4420010), "text": "7", "height": 2.6458333333333335,
          "rotation": 0, "align": "middleCenter", "labelOf": LINKED_TO, "labelScale": 1000}
L_SETUP = {**SETUP, "entities": PROPS_ENTITIES + [LINKED]}


def unlinked(e):
    """A text without its link: its object and scale gone, nothing else of it changed."""
    out = json.loads(json.dumps(e))
    out.pop("labelOf", None)
    out.pop("labelScale", None)
    return out


linked_geometry = {k: v for k, v in LINKED.items() if k == "kind" or k in GEOMETRY["text"]}
masked = {**linked_geometry, "mask": True, "widthFactor": 0.8}
shifted = {**masked, "p": P(487091, 4420012)}
cases.append({
    "name": "properties: bağlı yazı bağını taşır; zemini ve genişliği değişince bağı kalır, yeri değişince belge bağı koparır (ADR 0175 §4)",
    "setup": L_SETUP,
    "steps": [
        {"op": "execute", "input": properties(6, masked), "result": done(changed=[uid(6)]),
         "expect": {"entities": {"6": reshaped(LINKED, masked)}, "revision": "changed"}},
        {"op": "execute", "input": properties(6, shifted), "result": done(changed=[uid(6)]),
         "note": "Yazı kendi başına taşındı: artık nesneyi izlemez.", "expect": {"entities": {"6": unlinked(reshaped(LINKED, shifted))}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"6": reshaped(LINKED, masked)}}},
    ],
})

farther = geometry_of(3, offset=5, height=0.75)
measured = geometry_of(3, offset=5, height=0.75, text=None)
cases.append({
    "name": "properties: ölçünün ötelenmesi ve yazı yüksekliği; kendi yazısı verilmezse kalkar (ölçülen değer gösterilir); her yazma kendi adımıdır",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(3, farther), "result": done(changed=[uid(3)]),
         "expect": {"entities": {"3": reshaped(PE(3), farther)}, "revision": "changed"}},
        {"op": "execute", "input": properties(3, measured), "result": done(changed=[uid(3)]),
         "expect": {"entities": {"3": reshaped(PE(3), measured)}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"3": reshaped(PE(3), farther)}, "canUndo": True}},
    ],
})

crossed = geometry_of(4, pattern={"type": "cross", "angle": 30, "spacing": 2})
cases.append({
    "name": "properties: taramanın deseni, açısı ve aralığı; simgesi ve öznitelikleri kalır",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(4, crossed), "result": done(changed=[uid(4)]),
         "expect": {"entities": {"4": reshaped(PE(4), crossed)}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"4": PE(4)}}},
    ],
})

cases.append({
    "name": "yazının metni boş olamaz: empty_text; yalnız boşluk da boştur (Unicode White_Space: sekme, satır sonu, U+0085, bölünmez boşluk…); sayılardan önce denetlenir",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(2, geometry_of(2, text="")), "result": failed("empty_text", EMPTY_TEXT, "changes[0].geometry.text"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": properties(2, geometry_of(2, text=" \t\n\u0085\u00a0\u3000")), "result": failed("empty_text", EMPTY_TEXT, "changes[0].geometry.text"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": properties(2, geometry_of(2, text="")), "nonFinite": {"changes[0].geometry.height": "NaN"},
         "result": failed("empty_text", EMPTY_TEXT, "changes[0].geometry.text"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(1), "geometry": {"kind": "text", "p": P(487090, 4420000), "text": "", "height": 2.5, "rotation": 0}}]},
         "result": failed("empty_text", EMPTY_TEXT, "changes[0].geometry.text"), "note": "Her işlemde: yeni nesne de boş metinle yazılmaz.", "expect": PROPS_NOTHING},
    ],
})

cases.append({
    "name": "properties: kilitli katmandaki yazı değişmez: layer_locked",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(5, geometry_of(5, text="Açık")), "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "expect": PROPS_NOTHING},
    ],
})

cases.append({
    "name": "properties planı değişen nesneyi yuvasıyla ve yazılacağı gibi gösterir; kalıcı kimliği planda yoktur",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "plan", "input": properties(2, retyped),
         "result": {"status": "completed", "output": {"changed": [reshaped(PE(2), retyped)], "created": [], "removed": [], "revision": "$current"}, "warnings": []}, "expect": PROPS_NOTHING},
    ],
})

# ── Yazı ekleri (docs/adr/0145): alignment, width factor and mask go with a text's geometry ──

sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parent))
from text_cases import readable  # noqa: E402  (the rule, written once, independently)


def width_factor_message(w):
    return f"Yazının genişlik çarpanı 0'dan büyük, en çok 100 olmalı; {w} verildi. Çarpanı bu aralıkta verin ya da alanı kaldırın (1)."


dressed = geometry_of(2, rotation=200, align="middleCenter", widthFactor=0.8, mask=True)
plain = geometry_of(2, rotation=200, widthFactor=1, mask=False)
cases.append({
    "name": "properties: yazının hizası, genişlik çarpanı ve zemini yazılır; verilmeyen kalkar, 1 çarpan ve zeminsizlik alan değildir (ADR 0145)",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(2, dressed), "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), dressed)}, "revision": "changed"}},
        {"op": "execute", "input": properties(2, plain), "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), plain)}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"2": reshaped(PE(2), dressed)}, "canUndo": True}},
    ],
})

# Turned by the rule (fixtures/text/v1/readable.json), its width as the tool measures it: here 4.4 m.
_turn = readable((dressed["p"]["x"], dressed["p"]["y"]), dressed["height"], dressed["rotation"], dressed["align"], 4.4)
turned = {**dressed, "p": _turn["p"], "rotation": _turn["rotation"]}
cases.append({
    "name": "Okunur yap: ters okunan yazının yarım dönmüş geometrisi yazılır; hizası, çarpanı, zemini ve rengi kalır; adım “Okunur yap” (ADR 0145)",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(2, dressed), "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), dressed)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "readable", "changes": [{"kind": "update", "uid": uid(2), "geometry": turned}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), turned)}, "revision": "changed"}},
        {"op": "undo", "returns": "Okunur yap", "expect": {"entities": {"2": reshaped(PE(2), dressed)}}},
    ],
})

# Eğri boyunca yazı (docs/adr/0196 §4): the tool's geometry, written as given.
curved = {**dressed, "align": "bottomCenter", "rotation": 15, "path": {"pts": [P(30, 0)], "bulges": [0.3]}}
straightened = {**dressed, "p": P(487061.5, 4420003.25), "rotation": 24.5}
straightened.pop("align")
PATH_EMPTY = "Eğri boyunca yazının eğrisinde köşe yok. En az bir köşe verin ya da eğriyi kaldırın (düz yazı)."
PATH_LINE = "Eğri boyunca yazı tek satırdır: satır sonu, kutu genişliği ve satır aralığı olmaz. Yazıyı tek satır yapın ya da eğriyi kaldırın."
cases.append({
    "name": "Eğriye oturt, Doğrultuya döndür ve Düzleştir: yazının eğrisi, dönüşü ve noktası yazılır, adımlar adlarıyla; eğrinin kuralları invalid_path (ADR 0196 §1, §4)",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "textPath", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**curved, "path": {"pts": []}}}]},
         "result": failed("invalid_path", PATH_EMPTY, "changes[0].geometry.path"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": {"operation": "textPath", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**curved, "text": "Ada\n101"}}]},
         "result": failed("invalid_path", PATH_LINE, "changes[0].geometry.path"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": {"operation": "textPath", "changes": [{"kind": "update", "uid": uid(2), "geometry": curved}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), curved)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "textStraighten", "changes": [{"kind": "update", "uid": uid(2), "geometry": straightened}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), straightened)}, "revision": "changed"}},
        {"op": "undo", "returns": "Düzleştir", "expect": {"entities": {"2": reshaped(PE(2), curved)}}},
        {"op": "undo", "returns": "Eğriye oturt", "expect": {"entities": {"2": PE(2)}}},
        {"op": "execute", "input": {"operation": "textTurn", "changes": [{"kind": "update", "uid": uid(2), "geometry": geometry_of(2, rotation=33.75)}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), geometry_of(2, rotation=33.75))}, "revision": "changed"}},
        {"op": "undo", "returns": "Doğrultuya döndür", "expect": {"entities": {"2": PE(2)}}},
    ],
})

# Plan yolu çizimi (docs/adr/0198 §3, §4): the tools' geometry, written as given.
junction = {"kind": "polygon", "pts": [P(487030, 4420000), P(487050, 4420000), P(487050, 4420015), P(487045, 4420020), P(487030, 4420020)],
            "bulges": [0, 0, -0.41421356237309503, 0, 0]}
median = {"kind": "polygon", "pts": [P(487000, 4420000), P(487020, 4420000), P(487020, 4420004), P(487000, 4420004)], "bulges": [0, 1, 0, 1]}
cases.append({
    "name": "Kavşak temizle ve Refüj kapat: birleşik ve yuvarlanmış alan ilk alanın yerinde, öbürü silinir; refüj ilk çizginin yerinde verisiyle; adımlar adlarıyla (ADR 0198 §3, §4)",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "captureUid", "id": 2, "as": "yol"},
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "roadJunctions", "changes": [{"kind": "update", "uid": uid(3), "geometry": junction}, {"kind": "remove", "uid": uid(8)}]},
         "result": done(changed=[uid(3)], removed=["$uid:daire"]),
         "expect": {"ids": ids_after(removed=[8]), "entities": {"3": reshaped(E(3), junction)}, "revision": "changed"}},
        {"op": "undo", "returns": "Kavşak temizle", "expect": {"ids": IDS, "entities": {"3": E(3), "8": E(8)}, "uids": {"8": "daire"}}},
        {"op": "execute", "input": {"operation": "medianClose", "changes": [{"kind": "replace", "uid": uid(2), "geometry": median, "keepData": True}, {"kind": "remove", "uid": uid(1)}]},
         "result": done(changed=["$uid:yol"], removed=["$uid:cizgi"]),
         "expect": {"ids": ids_after(removed=[1]), "entities": {"2": inherited(2, median, True, 2)}, "uids": {"2": "yol"}, "revision": "changed"}},
        {"op": "undo", "returns": "Refüj kapat", "expect": {"ids": IDS, "entities": {"1": E(1), "2": E(2)}, "uids": {"1": "cizgi", "2": "yol"}}},
    ],
})

# Topoloji düzelt (docs/adr/0202 §4): the fix's shapes written in place, what it deletes deleted.
fixed = {"kind": "polygon", "pts": [P(487030, 4420000), P(487040, 4420000), P(487040, 4420020), P(487030, 4420020)]}
cases.append({
    "name": "Topoloji düzelt: düzeltmenin şekli nesnenin yerinde yazılır, sildiği silinir; adım “Topoloji düzelt” (ADR 0202 §4)",
    "steps": [
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "topologyFix", "changes": [{"kind": "update", "uid": uid(3), "geometry": fixed}, {"kind": "remove", "uid": uid(8)}]},
         "result": done(changed=[uid(3)], removed=["$uid:daire"]),
         "expect": {"ids": ids_after(removed=[8]), "entities": {"3": reshaped(E(3), fixed)}, "revision": "changed"}},
        {"op": "undo", "returns": "Topoloji düzelt", "expect": {"ids": IDS, "entities": {"3": E(3), "8": E(8)}, "uids": {"8": "daire"}}},
    ],
})

# Yatay ağ and Kot ağı dengelemesi (docs/adr/0203 §8): a point to its adjusted place, then its adjusted height; its
# attributes and label stay; the steps are named after the windows.
adjusted = geometry_of(1, p=P(487080.0123, 4419999.9876))
levelled = geometry_of(1, p=P(487080.0123, 4419999.9876), z=12.5143)
cases.append({
    "name": "Yatay ağ ve Kot ağı dengelemesi: noktanın dengelenmiş yeri, sonra kotu; öznitelikleri ve etiketi kalır; adımlar pencerelerin adıyla (ADR 0203 §8)",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "nokta"},
        {"op": "execute", "input": {"operation": "networkAdjust", "changes": [{"kind": "update", "uid": uid(1), "geometry": adjusted}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(PE(1), adjusted)}, "uids": {"1": "nokta"}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "levelAdjust", "changes": [{"kind": "update", "uid": uid(1), "geometry": levelled}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(PE(1), levelled)}, "uids": {"1": "nokta"}, "revision": "changed"}},
        {"op": "undo", "returns": "Kot ağı dengelemesi", "expect": {"entities": {"1": reshaped(PE(1), adjusted)}}},
        {"op": "undo", "returns": "Yatay ağ dengelemesi", "expect": {"entities": {"1": PE(1)}, "canUndo": False}},
    ],
})

# Yazı yüksekliklerini uydur (docs/adr/0205 §3): the heights the shared rule gives (fixtures/text/v1/scale.json), written as
# given in one step; a leader's arrowhead's size is its note's height's multiple, so it stays.
A_TEXT = {"kind": "text", "id": 1, "layerId": "yapi", "attrs": {}, "p": P(487000, 4420200), "text": "Ada 101", "height": 2.5, "rotation": 0}
A_LEADER = {"kind": "leader", "id": 2, "layerId": "yapi", "attrs": {}, "pts": [P(487010, 4420200), P(487014, 4420203)], "text": "Bina",
            "height": 2.5, "rotation": 0, "arrow": "closed", "arrowSize": 1.5}
A_DIM = {"kind": "dimension", "id": 3, "layerId": "yapi", "attrs": {}, "a": P(487000, 4420210), "b": P(487020, 4420210), "offset": 3,
         "height": 2.5, "dimLineColor": "#C0392B", "extWeight": 0.18}
A_TABLE = {"kind": "table", "id": 4, "layerId": "yapi", "attrs": {}, "p": P(487030, 4420220), "rotation": 0, "height": 2.5, "rows": [6, 5.5],
           "columns": [20, 12.5], "cells": [["Nokta", "Y"], ["1", "487000.00"]], "header": True, "frame": 0.7}
A_SETUP = {**SETUP, "entities": [A_TEXT, A_LEADER, A_DIM, A_TABLE]}
A_NOTHING = {"ids": [1, 2, 3, 4], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def a_geometry(e, **fields):
    out = {k: v for k, v in json.loads(json.dumps(e)).items() if k not in ("id", "layerId", "attrs")}
    out.update(fields)
    return out


a_text = a_geometry(A_TEXT, height=1.25)
a_leader = a_geometry(A_LEADER, height=1.25)
a_dim = a_geometry(A_DIM, height=1.25)
a_table = a_geometry(A_TABLE, height=1.25, rows=[3, 2.75], columns=[10, 6.25], frame=0.35)
cases.append({
    "name": "Yazı yüksekliklerini uydur: yazının, kılavuzun, ölçünün ve tablonun yeni yükseklikleri tek adımda; kılavuzun ok boyu notun katı olarak kalır, ölçünün çizgileri ve tablonun satırları yazıldığı gibi (ADR 0205 §3)",
    "setup": A_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "annotationScale", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": a_text},
            {"kind": "update", "uid": uid(2), "geometry": a_leader},
            {"kind": "update", "uid": uid(3), "geometry": a_dim},
            {"kind": "update", "uid": uid(4), "geometry": a_table}]},
         "result": done(changed=[uid(1), uid(2), uid(3), uid(4)]),
         "expect": {"ids": [1, 2, 3, 4], "entities": {"1": reshaped(A_TEXT, a_text), "2": reshaped(A_LEADER, a_leader),
                                                       "3": reshaped(A_DIM, a_dim), "4": reshaped(A_TABLE, a_table)}, "revision": "changed"}},
        {"op": "undo", "returns": "Yazı yüksekliklerini uydur", "expect": {"ids": [1, 2, 3, 4], "entities": {"1": A_TEXT, "2": A_LEADER, "3": A_DIM, "4": A_TABLE}, "canUndo": False}},
    ],
})

cases.append({
    "name": "kılavuzun ok boyu notun yüksekliğinin 0,1 ile 10 katı: invalid_arrow_size (ADR 0205 §7)",
    "setup": A_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(2), "geometry": a_geometry(A_LEADER, arrowSize=20)}]},
         "result": failed("invalid_arrow_size", "Kılavuzun ok boyu notun yüksekliğinin 0.1 ile 10 katı olmalı; 20 verildi. Bu aralıkta verin ya da alanı kaldırın (notun yüksekliği kadar).",
                          "changes[0].geometry.arrowSize"), "expect": A_NOTHING},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(2), "geometry": a_geometry(A_LEADER, arrowSize=0.05)}]},
         "result": failed("invalid_arrow_size", "Kılavuzun ok boyu notun yüksekliğinin 0.1 ile 10 katı olmalı; 0.05 verildi. Bu aralıkta verin ya da alanı kaldırın (notun yüksekliği kadar).",
                          "changes[0].geometry.arrowSize"), "expect": A_NOTHING},
    ],
})

renamed = {**dressed, "text": "Parsel 7"}
cases.append({
    "name": "Bul ve değiştir: yazının yeni metni yazılır; hizası, çarpanı ve zemini kalır; adım “Bul ve değiştir” (ADR 0145 §6)",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(2, dressed), "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), dressed)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "replaceText", "changes": [{"kind": "update", "uid": uid(2), "geometry": renamed}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(PE(2), renamed)}, "revision": "changed"}},
        {"op": "undo", "returns": "Bul ve değiştir", "expect": {"entities": {"2": reshaped(PE(2), dressed)}}},
    ],
})

cases.append({
    "name": "yazının genişlik çarpanı 0'dan büyük, en çok 100: invalid_width_factor; sonlu olmayan önce not_finite (ADR 0145)",
    "setup": PROPS_SETUP,
    "steps": [
        {"op": "execute", "input": properties(2, geometry_of(2, widthFactor=0)),
         "result": failed("invalid_width_factor", width_factor_message(0), "changes[0].geometry.widthFactor"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": properties(2, geometry_of(2, widthFactor=150)),
         "result": failed("invalid_width_factor", width_factor_message(150), "changes[0].geometry.widthFactor"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": properties(2, geometry_of(2, widthFactor=-1)),
         "result": failed("invalid_width_factor", width_factor_message(-1), "changes[0].geometry.widthFactor"), "expect": PROPS_NOTHING},
        {"op": "execute", "input": properties(2, geometry_of(2, widthFactor=0.8)), "nonFinite": {"changes[0].geometry.widthFactor": "NaN"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": PROPS_NOTHING},
    ],
})

# ── Alan işlemleri (docs/adr/0065): the steps are the tools' names ──────

# The circle (8) as an area, as the region core writes it: two corners, two half-circle arcs.
CIRCLE_AREA = {"kind": "polygon", "pts": [P(487073, 4420010), P(487067, 4420010)], "bulges": [1, 1]}
UNION = {"kind": "polygon", "pts": [P(487030, 4420000), P(487050, 4420000), P(487067, 4420007), P(487073, 4420013), P(487050, 4420020), P(487030, 4420020)], "holes": [HOLE]}
LENS = {"kind": "polygon", "pts": [P(487067, 4420008), P(487067, 4420012)], "bulges": [0.5, 0.5]}
LEFT_PIECE = {"kind": "polygon", "pts": [P(487030, 4420000), P(487040, 4420000), P(487040, 4420020), P(487030, 4420020)]}
RIGHT_PIECE = {"kind": "polygon", "pts": [P(487040, 4420000), P(487050, 4420000), P(487050, 4420020), P(487040, 4420020)]}
HALF_DISC = {"kind": "polygon", "pts": [P(487070, 4420013), P(487070, 4420007)], "bulges": [1, 0]}
OTHER_HALF = {"kind": "polygon", "pts": [P(487070, 4420007), P(487070, 4420013)], "bulges": [1, 0]}
FACE = {"kind": "polygon", "pts": [P(487000, 4420000), P(487020, 4420000), P(487010, 4420008)]}
OUTER_RING = {"kind": "polyline", "pts": [P(487030, 4420000), P(487050, 4420000), P(487050, 4420020), P(487030, 4420020), P(487030, 4420000)]}
HOLE_RING = {"kind": "polyline", "pts": HOLE["pts"] + [HOLE["pts"][0]]}

cases.append({
    "name": "Alan birleştir: kaynaklar silinir, birleşim ilkinden eklenir (katmanı, rengi, verisi); tek adım “Alan birleştir”",
    "steps": [
        {"op": "captureUid", "id": 3, "as": "alan"},
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "areaUnion", "changes": [{"kind": "remove", "uid": uid(3)}, {"kind": "remove", "uid": uid(8)}, {"kind": "add", "from": uid(3), "geometry": UNION, "keepData": True}]},
         "result": done(created=[uid(9)], removed=["$uid:alan", "$uid:daire"]),
         "expect": {"ids": ids_after(removed=[3, 8], added=[9]), "entities": {"9": inherited(3, UNION, True, 9)}, "uids": {"9": "new"}, "revision": "changed"}},
        {"op": "undo", "returns": "Alan birleştir", "expect": {"ids": IDS, "entities": {"3": E(3), "8": E(8)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Alan kesiştir: ortak parça yeni, boş bir alandır, kaynaklar kalır; silinirlerse parça ilkinin verisini alır; iki köşeli mercek yazılır",
    "steps": [
        {"op": "captureUid", "id": 3, "as": "alan"},
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "areaIntersect", "changes": [{"kind": "add", "from": uid(3), "geometry": LENS, "keepData": False}]},
         "result": done(created=[uid(9)]), "expect": {"ids": ids_after(added=[9]), "entities": {"3": E(3), "8": E(8), "9": inherited(3, LENS, False, 9)}, "revision": "changed"}},
        {"op": "undo", "returns": "Alan kesiştir", "expect": {"ids": IDS, "canUndo": False}},
        {"op": "execute", "input": {"operation": "areaIntersect", "changes": [{"kind": "remove", "uid": uid(3)}, {"kind": "remove", "uid": uid(8)}, {"kind": "add", "from": uid(3), "geometry": LENS, "keepData": True}]},
         "result": done(created=[uid(10)], removed=["$uid:alan", "$uid:daire"]), "note": "Geri alınan yeni nesnenin yuvası yeniden verilmez: yeni parça 10'dadır.",
         "expect": {"ids": ids_after(removed=[3, 8], added=[10]), "entities": {"10": inherited(3, LENS, True, 10)}, "revision": "changed"}},
        {"op": "undo", "returns": "Alan kesiştir", "expect": {"ids": IDS, "entities": {"3": E(3), "8": E(8)}}},
    ],
})

cases.append({
    "name": "Alan çıkar: kesilen alan silinir, kalan parçaları ondan eklenir (verisiyle); çıkarılan da silinebilir; tek adım “Alan çıkar”",
    "steps": [
        {"op": "captureUid", "id": 3, "as": "alan"},
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "areaSubtract", "changes": [{"kind": "remove", "uid": uid(3)}, {"kind": "add", "from": uid(3), "geometry": LEFT_PIECE, "keepData": True},
                                                                             {"kind": "add", "from": uid(3), "geometry": RIGHT_PIECE, "keepData": True}, {"kind": "remove", "uid": uid(8)}]},
         "result": done(created=[uid(9), uid(10)], removed=["$uid:alan", "$uid:daire"]),
         "expect": {"ids": ids_after(removed=[3, 8], added=[9, 10]), "entities": {"9": inherited(3, LEFT_PIECE, True, 9), "10": inherited(3, RIGHT_PIECE, True, 10)}, "revision": "changed"}},
        {"op": "undo", "returns": "Alan çıkar", "expect": {"ids": IDS, "entities": {"3": E(3), "8": E(8)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Alan böl: ilk parça alanın kendisidir (yuvası, kalıcı kimliği, verisi), öbürleri ondan yeni; daire iki yarım daireye bölünür (iki köşe, biri yay)",
    "steps": [
        {"op": "captureUid", "id": 3, "as": "alan"},
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "areaSplit", "changes": [{"kind": "replace", "uid": uid(3), "geometry": LEFT_PIECE, "keepData": True}, {"kind": "add", "from": uid(3), "geometry": RIGHT_PIECE, "keepData": True},
                                                                          {"kind": "replace", "uid": uid(8), "geometry": HALF_DISC, "keepData": True}, {"kind": "add", "from": uid(8), "geometry": OTHER_HALF, "keepData": True}]},
         "result": done(changed=[uid(3), uid(8)], created=[uid(9), uid(10)]),
         "expect": {"ids": ids_after(added=[9, 10]), "entities": {"3": inherited(3, LEFT_PIECE, True, 3), "9": inherited(3, RIGHT_PIECE, True, 9), "8": inherited(8, HALF_DISC, True, 8), "10": inherited(8, OTHER_HALF, True, 10)},
                    "uids": {"3": "alan", "8": "daire"}, "revision": "changed"}},
        {"op": "undo", "returns": "Alan böl", "expect": {"ids": IDS, "entities": {"3": E(3), "8": E(8)}, "uids": {"3": "alan", "8": "daire"}}},
    ],
})

cases.append({
    "name": "Alana çevir: kapalı nesne yerinde alan olur (daire iki köşeli, yaylı halka; verisi kalır); çizgilerin kapadığı bölge ilk çizgiden yeni, boş alandır",
    "steps": [
        {"op": "captureUid", "id": 8, "as": "daire"},
        {"op": "execute", "input": {"operation": "toArea", "changes": [{"kind": "replace", "uid": uid(8), "geometry": CIRCLE_AREA, "keepData": True}, {"kind": "add", "from": uid(1), "geometry": FACE, "keepData": False}]},
         "result": done(changed=[uid(8)], created=[uid(9)]),
         "expect": {"ids": ids_after(added=[9]), "entities": {"8": inherited(8, CIRCLE_AREA, True, 8), "9": inherited(1, FACE, False, 9), "1": E(1)}, "uids": {"8": "daire"}, "revision": "changed"}},
        {"op": "undo", "returns": "Alana çevir", "expect": {"ids": IDS, "entities": {"8": E(8)}}},
    ],
})

cases.append({
    "name": "Çizgiye çevir: dış halka alanın kendisidir, kapalı çoklu çizgi olur (verisi kalır, simgesi gelmez); delik ondan yeni, boş çoklu çizgidir",
    "steps": [
        {"op": "captureUid", "id": 3, "as": "alan"},
        {"op": "execute", "input": {"operation": "toPolyline", "changes": [{"kind": "replace", "uid": uid(3), "geometry": OUTER_RING, "keepData": True}, {"kind": "add", "from": uid(3), "geometry": HOLE_RING, "keepData": False}]},
         "result": done(changed=[uid(3)], created=[uid(9)]),
         "expect": {"ids": ids_after(added=[9]), "entities": {"3": inherited(3, OUTER_RING, True, 3), "9": inherited(3, HOLE_RING, False, 9)}, "uids": {"3": "alan"}, "revision": "changed"}},
        {"op": "undo", "returns": "Çizgiye çevir", "expect": {"ids": IDS, "entities": {"3": E(3)}}},
    ],
})

cases.append({
    "name": "kapalı alanın halkası 2 köşeli olabilir, iki kenarından biri yaysa; iki kenarı da düzse (yay değeri yok ya da 0) reddedilir; delik de öyle",
    "steps": [
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(3), "geometry": {"kind": "polygon", "pts": CIRCLE_AREA["pts"], "bulges": [0, 0]}}]},
         "result": failed("too_few_corners", RING_TOO_FEW.format(2), "changes[0].geometry.pts"), "note": "Yay değerleri 0: iki kenar da düz.", "expect": NOTHING},
        {"op": "execute", "input": {"operation": "fillet", "changes": [{"kind": "update", "uid": uid(3), "geometry": {"kind": "polygon", "pts": rounded["pts"], "holes": [{"pts": [P(487038, 4420010), P(487042, 4420010)]}]}}]},
         "result": failed("too_few_corners", HOLE_TOO_FEW.format(1, 2), "changes[0].geometry.holes[0].pts"), "note": "Yay değeri verilmemiş delik düzdür.", "expect": NOTHING},
        {"op": "execute", "input": {"operation": "fillet", "changes": [{"kind": "update", "uid": uid(3), "geometry": {"kind": "polygon", "pts": rounded["pts"], "holes": [{"pts": [P(487038, 4420010), P(487042, 4420010)], "bulges": [0, 1]}]}}]},
         "result": done(changed=[uid(3)]), "note": "Yarım daire delik: iki köşe, bir kenarı yay.",
         "expect": {"entities": {"3": updated(3, {"kind": "polygon", "pts": rounded["pts"], "holes": [{"pts": [P(487038, 4420010), P(487042, 4420010)], "bulges": [0, 1]}]})}, "revision": "changed"}},
    ],
})


# White space other than the plain space, escaped so a reader sees it (the empty text cases).
INVISIBLE = "\u0085\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000\ufeff"


def compact(v):
    text = json.dumps(xyz_wire.wire(v), ensure_ascii=False, separators=(", ", ": "))
    return "".join(f"\\u{ord(c):04x}" if c in INVISIBLE else c for c in text)


def setup_lines(s, indent):
    """A drawing as the file writes it: its fields, then a layer or an object per line."""
    pad = " " * indent
    out = []
    for key in ["format", "version", "name", "settings", "origin"]:
        out.append(f'{pad}  "{key}": {compact(s[key])},')
    out.append(f'{pad}  "layers": [')
    out.append(",\n".join(f"{pad}    {compact(item)}" for item in s["layers"]))
    out.append(f"{pad}  ],")
    out.append(f'{pad}  "activeLayer": {compact(s["activeLayer"])},')
    out.append(f'{pad}  "entities": [')
    out.append(",\n".join(f"{pad}    {compact(e)}" for e in s["entities"]))
    out.append(f"{pad}  ],")
    if "blocks" not in s:
        out.append(f'{pad}  "styles": {compact(s["styles"])}')
        return out
    out.append(f'{pad}  "styles": {compact(s["styles"])},')
    out.append(f'{pad}  "blocks": [')
    out.append(",\n".join(f"{pad}    {compact(b)}" for b in s["blocks"]))
    out.append(f"{pad}  ]")
    return out


def write(command, title, note, cases):
    fixture = {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1, "title": title, "note": note, "setup": SETUP, "cases": cases}
    out = ["{"]
    for key in ["format", "version", "command", "commandVersion", "title", "note"]:
        out.append(f'  "{key}": {compact(fixture[key])},')
    out.append('  "setup": {')
    out.extend(setup_lines(fixture["setup"], 2))
    out.append("  },")
    out.append('  "cases": [')
    blocks = []
    for c in cases:
        lines = ["    {", f'      "name": {compact(c["name"])},']
        if "note" in c:
            lines.append(f'      "note": {compact(c["note"])},')
        if "setup" in c:
            lines.append('      "setup": {')
            lines.extend(setup_lines(c["setup"], 6))
            lines.append("      },")
        lines.append('      "steps": [')
        lines.append(",\n".join(f"        {compact(st)}" for st in c["steps"]))
        lines.append("      ]")
        lines.append("    }")
        blocks.append("\n".join(lines))
    out.append(",\n".join(blocks))
    out.append("  ]")
    out.append("}")
    text = "\n".join(out) + "\n"
    path = f"fixtures/commands/v1/{command}.json"
    if "--check" in sys.argv[1:]:
        with open(path, encoding="utf-8") as f:
            if f.read() != text:
                sys.exit(f"{path} is not what this script writes: run it without --check and read the difference.")
        return
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


# The drawing and editing tools of ADR 0140: Parçala cuts an object into pieces (the first keeps its place and
# its id, every piece keeps its data), Yönü çevir and Sadeleştir give an object another geometry, Çizimi temizle
# deletes repeats and empty objects and cleans repeated vertices; each is one step with its own name.
PIECE_A = line(487000, 4420000, 487010, 4420000)
PIECE_B = line(487010, 4420000, 487020, 4420000)
REVERSED = {"kind": "polyline", "pts": [P(487010, 4420020), P(487010, 4420010), P(487000, 4420010)]}
THINNED = {"kind": "polyline", "pts": [P(487000, 4420010), P(487010, 4420020)]}
cases.append({
    "name": "Parçala: ilk parça yerinde ve kimliğiyle, öbürü yeni; ikisi de verisini keepData ile taşır; tek adım",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "split", "changes": [{"kind": "replace", "uid": uid(1), "geometry": PIECE_A, "keepData": True},
                                                                      {"kind": "add", "from": uid(1), "geometry": PIECE_B, "keepData": True}]},
         "result": done(changed=[uid(1)], created=[uid(9)]),
         "expect": {"ids": ids_after(added=[9]), "entities": {"1": inherited(1, PIECE_A, True, 1), "9": inherited(1, PIECE_B, True, 9)}, "uids": {"1": "cizgi"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçala", "expect": {"ids": IDS, "entities": {"1": E(1)}, "uids": {"1": "cizgi"}, "canUndo": False}},
    ],
})

# Attachments go with the data (docs/adr/0225 §1): an update keeps them, a replacement or a new piece takes them
# with keepData only, as it takes the attributes and the label; the labels' pins never (they are the object's place's).
ATTACHED = {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {"Ad": "Direk hattı"}, "label": "H1", "a": P(487000, 4420000), "b": P(487020, 4420000),
            "attachments": [{"name": "Direk", "file": "foto/direk-12.jpg"}, {"name": "Kurum sayfası", "url": "https://kurum.example/hat/1"}],
            "labelPins": [{"hidden": True}]}
A_SETUP = {**SETUP, "entities": [ATTACHED]}


def a_inherited(geometry, keep, slot):
    out = json.loads(json.dumps(geometry))
    out["id"] = slot
    out["layerId"] = ATTACHED["layerId"]
    out["attrs"] = ATTACHED["attrs"] if keep else {}
    if keep:
        out["label"] = ATTACHED["label"]
        out["attachments"] = ATTACHED["attachments"]
    return out


cases.append({
    "name": "Ekler verisiyle gider: update ekleri ve etiket iğnelerini korur; replace ve add keepData ile ekleri taşır, keepData'sız almaz; etiket iğneleri parçalara geçmez",
    "setup": A_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": line(487000, 4420000, 487030, 4420000)}]}, "result": done(changed=[uid(1)]),
         "expect": {"ids": [1], "entities": {"1": {**json.loads(json.dumps(ATTACHED)), "b": P(487030, 4420000)}}, "revision": "changed"}},
        {"op": "undo", "returns": "Uzat", "expect": {"entities": {"1": ATTACHED}}},
        {"op": "execute", "input": {"operation": "split", "changes": [{"kind": "replace", "uid": uid(1), "geometry": PIECE_A, "keepData": True},
                                                                      {"kind": "add", "from": uid(1), "geometry": PIECE_B, "keepData": True}]},
         "result": done(changed=[uid(1)], created=[uid(2)]),
         "expect": {"ids": [1, 2], "entities": {"1": a_inherited(PIECE_A, True, 1), "2": a_inherited(PIECE_B, True, 2)}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçala", "expect": {"ids": [1], "entities": {"1": ATTACHED}}},
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "replace", "uid": uid(1), "geometry": PIECE_A}, {"kind": "add", "from": uid(1), "geometry": PIECE_B}]},
         "result": done(changed=[uid(1)], created=[uid(3)]),
         "note": "Geri alınan parçanın yuvası yeniden verilmez: yeni parça 3'te.",
         "expect": {"ids": [1, 3], "entities": {"1": a_inherited(PIECE_A, False, 1), "3": a_inherited(PIECE_B, False, 3)}, "revision": "changed"}},
    ],
})


cases.append({
    "name": "Yönü çevir ve Sadeleştir: nesnenin yeni geometrisi, öbür alanları kalır; her biri tek adım, adı işlemin",
    "steps": [
        {"op": "execute", "input": {"operation": "reverse", "changes": [{"kind": "update", "uid": uid(2), "geometry": REVERSED}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": updated(2, REVERSED)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "simplify", "changes": [{"kind": "update", "uid": uid(2), "geometry": THINNED}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": updated(2, THINNED)}, "revision": "changed"}},
        {"op": "undo", "returns": "Sadeleştir", "expect": {"entities": {"2": updated(2, REVERSED)}}},
        {"op": "undo", "returns": "Yönü çevir", "expect": {"entities": {"2": E(2)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Çizimi temizle: yinelenen ve boş nesneler silinir, tekrarlanan köşeleri atılan nesne yerinde değişir; tek adım",
    "steps": [
        {"op": "captureUid", "id": 7, "as": "gizli"},
        {"op": "execute", "input": {"operation": "cleanup", "changes": [{"kind": "remove", "uid": uid(7)}, {"kind": "update", "uid": uid(2), "geometry": THINNED}]},
         "result": done(changed=[uid(2)], removed=["$uid:gizli"]),
         "expect": {"ids": ids_after(removed=[7]), "entities": {"2": updated(2, THINNED)}, "revision": "changed"}},
        {"op": "undo", "returns": "Çizimi temizle", "expect": {"ids": IDS, "entities": {"2": E(2), "7": E(7)}, "canUndo": False}},
    ],
})

# ── Elevations (docs/adr/0142, 9407 §3) ───────────────────────────────
# Each operation gives the Zs of the vertices it keeps and makes, and its geometry carries them (`zs`, a line's two
# ends): the command writes them as they are. A geometry without them is in plan. When the edit moves an object's own
# vertices (a grip, Esnet, Öznitelikler) or Ötele's copy has one for each of its source's, each vertex keeps the Z of
# the one in its place; any other edit writes the object without Zs and says so (`elevation_lost`): no Z is pasted on
# after the fact. An object written with vertices with Zs and vertices without asks the caller unless what it is made
# of mixed them already (docs/adr/9407 §4): those cases are mixed_dimensions_cases.py's. Worked here by hand.

Z_ENTITIES = [
    {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, "a": P(487000, 4420050), "b": P(487020, 4420050), "za": 10, "zb": 20},
    {"kind": "polyline", "id": 2, "layerId": "yapi", "attrs": {}, "pts": [P(487000, 4420060), P(487010, 4420060), P(487010, 4420070)], "zs": [1, 2, None]},
]
Z_SETUP = {**SETUP, "entities": Z_ENTITIES}
Z_IDS = [e["id"] for e in Z_ENTITIES]
Z_BY_ID = {e["id"]: e for e in Z_ENTITIES}


def ZE(i):
    return json.loads(json.dumps(Z_BY_ID[i]))


def z_line(ax, ay, bx, by, slot, za=None, zb=None):
    """A line an edit writes from object 1 (replace or add): its layer, no attributes; its elevations."""
    out = {**line(ax, ay, bx, by), "id": slot, "layerId": "yapi", "attrs": {}}
    if za is not None:
        out["za"] = za
    if zb is not None:
        out["zb"] = zb
    return out


def z_updated(i, geometry, **fields):
    """`update` of object i with elevations of its own: the geometry replaced, the elevations as given."""
    out = {k: v for k, v in ZE(i).items() if k not in ("kind", "za", "zb", "zs") and k not in GEOMETRY[ZE(i)["kind"]]}
    out.update(json.loads(json.dumps(geometry)))
    out.update(fields)
    return out


Z_PATH = [P(487000, 4420060), P(487010, 4420060), P(487010, 4420070)]

cases.append({
    "name": "Kot, Kır: iki parçanın yeni uçları işlemin verdiği kotla yazılır (10–20 m kenarın 8. metresi 14, 12. metresi 16); tek adımda geri alınır",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "replace", "uid": uid(1), "geometry": {**line(487000, 4420050, 487008, 4420050), "zs": [10, 14]}}, {"kind": "add", "from": uid(1), "geometry": {**line(487012, 4420050, 487020, 4420050), "zs": [16, 20]}}]},
         "result": done(changed=[uid(1)], created=[uid(3)]),
         "expect": {"ids": Z_IDS + [3], "entities": {"1": z_line(487000, 4420050, 487008, 4420050, 1, 10, 14), "3": z_line(487012, 4420050, 487020, 4420050, 3, 16, 20)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kır", "expect": {"ids": Z_IDS, "entities": {"1": ZE(1)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Kot, Uzat: uzayan uç kenarın eğimini sürdürür (metrede 0,5; 30. metre 25), işlemin verdiği gibi yazılır",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**line(487000, 4420050, 487030, 4420050), "zs": [10, 25]}}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": z_updated(1, line(487000, 4420050, 487030, 4420050), za=10, zb=25)}, "revision": "changed"}},
    ],
})

added = {"kind": "polyline", "pts": [P(487000, 4420060), P(487005, 4420060), P(487010, 4420060), P(487010, 4420070)]}
cases.append({
    "name": "Kot, Köşe ekle: yeni köşe kenarının iki ucu arasında (1 ile 2 arası 1,5); kotsuz köşe kotsuz kalır (null, 0 değil)",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "vertexAdd", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**added, "zs": [1, 1.5, 2, None]}}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": z_updated(2, added, zs=[1, 1.5, 2, None])}, "revision": "changed"}},
    ],
})

moved = {"kind": "polyline", "pts": [P(487000, 4420060), P(487012, 4420058), P(487010, 4420070)]}
cases.append({
    "name": "Kot, tutamaç: kotu yazılmayan düzlem tutamacında her köşe kendi kotunu korur",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(2), "geometry": moved}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": z_updated(2, moved, zs=[1, 2, None])}, "revision": "changed"}},
    ],
})

turned = {"kind": "polyline", "pts": list(reversed(Z_PATH))}
cases.append({
    "name": "Kot, Yönü çevir: kotlar köşeleriyle döner",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "reverse", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**turned, "zs": [None, 2, 1]}}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": z_updated(2, turned, zs=[None, 2, 1])}, "revision": "changed"}},
    ],
})

copy = {"kind": "polyline", "pts": [P(487000, 4420061), P(487009, 4420061), P(487009, 4420070)]}
cases.append({
    "name": "Kot, Ötele: kotu yazılmayan kopyanın her köşesi kaynakta aynı sıradaki köşenin kotunu alır",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(2), "geometry": copy}]}, "result": done(created=[uid(3)]),
         "expect": {"ids": Z_IDS + [3], "entities": {"3": {**copy, "id": 3, "layerId": "yapi", "attrs": {}, "zs": [1, 2, None]}}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Kot, Patlat: çizgiler kenarlarının uç kotlarını alır; kotsuz uç yazılmaz",
    "setup": Z_SETUP,
    "steps": [
        {"op": "captureUid", "id": 2, "as": "yol"},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "remove", "uid": uid(2)}, {"kind": "add", "from": uid(2), "geometry": {**line(487000, 4420060, 487010, 4420060), "zs": [1, 2]}}, {"kind": "add", "from": uid(2), "geometry": {**line(487010, 4420060, 487010, 4420070), "zs": [2, None]}}]},
         "result": done(created=[uid(3), uid(4)], removed=["$uid:yol"]),
         "expect": {"ids": [1, 3, 4], "entities": {"3": z_line(487000, 4420060, 487010, 4420060, 3, 1, 2), "4": z_line(487010, 4420060, 487010, 4420070, 4, 2)}, "revision": "changed"}},
    ],
})

bowed = {"kind": "arc", "c": P(487010, 4420050), "r": 10, "a0": math.pi, "a1": 2 * math.pi}
cases.append({
    "name": "Kot, taşınamayan: yaya dönen çizginin kotu korunamaz; yazılır ve uyarılır",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "arcEdge", "changes": [{"kind": "update", "uid": uid(1), "geometry": bowed}]},
         "result": {**done(changed=[uid(1)]), "warnings": [{"code": "elevation_lost", "message": "1 nesnenin kotu bu işlemde korunmadı.", "path": "changes"}]},
         "expect": {"entities": {"1": z_updated(1, bowed)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Kot, Kır: kotu yazılmayan parçalar düzlemde yazılır ve uyarılır; sonradan kot verilmez",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "replace", "uid": uid(1), "geometry": line(487000, 4420050, 487008, 4420050)}, {"kind": "add", "from": uid(1), "geometry": line(487012, 4420050, 487020, 4420050)}]},
         "result": {**done(changed=[uid(1)], created=[uid(3)]), "warnings": [{"code": "elevation_lost", "message": "2 nesnenin kotu bu işlemde korunmadı.", "path": "changes"}]},
         "expect": {"ids": Z_IDS + [3], "entities": {"1": z_line(487000, 4420050, 487008, 4420050, 1), "3": z_line(487012, 4420050, 487020, 4420050, 3)}, "revision": "changed"}},
    ],
})

grown = {"kind": "polyline", "pts": [P(487000, 4420060), P(487010, 4420060), P(487012, 4420065), P(487010, 4420070)]}
cases.append({
    "name": "Kot, tutamaç: köşe sayısı değişen ve kotu yazılmayan yol düzlemde yazılır ve uyarılır",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(2), "geometry": grown}]},
         "result": {**done(changed=[uid(2)]), "warnings": [{"code": "elevation_lost", "message": "1 nesnenin kotu bu işlemde korunmadı.", "path": "changes"}]},
         "expect": {"entities": {"2": z_updated(2, grown)}, "revision": "changed"}},
    ],
})

# Kot ver and Öznitelikler write the elevations with the geometry (`zs`, a line's two ends): written as they
# are, all null none; not one for each vertex refused.
PATH2 = {"kind": "polyline", "pts": Z_PATH}

cases.append({
    "name": "Kot ver, sabit: her köşeye yazılan kot; tek adım, adı Kot ver",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**PATH2, "zs": [100, 100, 100]}}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": z_updated(2, PATH2, zs=[100, 100, 100])}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kot ver", "expect": {"entities": {"2": ZE(2)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Kot ver, artır: yazıldığı gibi; kotsuz köşe kotsuz kalır",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**PATH2, "zs": [11, 12, None]}}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": z_updated(2, PATH2, zs=[11, 12, None])}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Kot ver, sıfırla: hepsi null olan kotlar kot yok demektir; çizginin za ve zb'si gider",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**line(487000, 4420050, 487020, 4420050), "zs": [None, None]}}, {"kind": "update", "uid": uid(2), "geometry": {**PATH2, "zs": [None, None, None]}}]},
         "result": done(changed=[uid(1), uid(2)]),
         "expect": {"entities": {"1": z_updated(1, line(487000, 4420050, 487020, 4420050)), "2": z_updated(2, PATH2)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Kot ver, çizgi: iki ucun kotu zs ile yazılır, nesnede za ve zb olur",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**line(487000, 4420050, 487020, 4420050), "zs": [5, 6]}}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": z_updated(1, line(487000, 4420050, 487020, 4420050), za=5, zb=6)}, "revision": "changed"}},
    ],
})

# Topolojik temizlik (docs/adr/0148): the cleanup computes every geometry with its elevations; the command writes
# them as given, in place, one step named after the tool.
TOPO_LINE = {**line(487000, 4420050, 487020.03, 4420050), "zs": [10, 20.03]}
TOPO_PATH = {"kind": "polyline", "pts": [P(487000, 4420060), P(487010, 4420060), P(487010, 4420070.02)], "zs": [1, 2, None]}
cases.append({
    "name": "Topolojik temizlik: nesneler yerinde değişir, kotları yazıldığı gibi; tek adım, adı işlemin",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "topology", "changes": [{"kind": "update", "uid": uid(1), "geometry": TOPO_LINE}, {"kind": "update", "uid": uid(2), "geometry": TOPO_PATH}]},
         "result": done(changed=[uid(1), uid(2)]),
         "expect": {"entities": {"1": z_updated(1, line(487000, 4420050, 487020.03, 4420050), za=10, zb=20.03), "2": z_updated(2, {"kind": "polyline", "pts": TOPO_PATH["pts"]}, zs=[1, 2, None])}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Topolojik temizlik", "expect": {"entities": {"1": ZE(1), "2": ZE(2)}, "canUndo": False}},
    ],
})

# Kenar eşle (docs/adr/0159): the window computes every geometry with its elevations (the core's `ops::edgematch`);
# Parça ekle makes a line a polyline in its place, its id and data kept. One step named after the window.
EDGE_LINE = {"kind": "polyline", "pts": [P(487000, 4420050), P(487020, 4420050), P(487020.04, 4420050.01)], "bulges": [0, 0], "zs": [10, 20, 20]}
EDGE_PATH = {"kind": "polyline", "pts": [P(487000, 4420060), P(487010, 4420060), P(487010.02, 4420070.03)], "zs": [1, 2, None]}
cases.append({
    "name": "Kenar eşle: Parça ekle çizgiyi yerinde çoklu çizgi yapar (kimliği ve verisi kalır), öbür nesnenin ucu taşınır; kotlar yazıldığı gibi; tek adım, adı Kenar eşle",
    "setup": Z_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "cizgi"},
        {"op": "execute", "input": {"operation": "edgematch", "changes": [{"kind": "update", "uid": uid(1), "geometry": EDGE_LINE}, {"kind": "update", "uid": uid(2), "geometry": EDGE_PATH}]},
         "result": done(changed=[uid(1), uid(2)]),
         "expect": {"entities": {"1": z_updated(1, {k: v for k, v in EDGE_LINE.items() if k != "zs"}, zs=[10, 20, 20]), "2": z_updated(2, {"kind": "polyline", "pts": EDGE_PATH["pts"]}, zs=[1, 2, None])},
                    "uids": {"1": "cizgi"}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kenar eşle", "expect": {"entities": {"1": ZE(1), "2": ZE(2)}, "canUndo": False}},
    ],
})

# Paralel kaydır (docs/adr/0191): the tool computes the geometry (the core's `ops::edge_shift`); the object is updated in
# place and each vertex keeps its own elevation, the two moved ones too (by place, as a grip's): the corner moved along
# the first edge's line keeps 2, where its place on that line's grade would give 2.3.
SHIFTED = {"kind": "polyline", "pts": [P(487000, 4420060), P(487013, 4420060), P(487013, 4420070)]}
cases.append({
    "name": "Paralel kaydır: kenar yerinde kayar, her köşe kendi kotunu korur (taşınan köşeler de); tek adım, adı Paralel kaydır (ADR 0191)",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "edgeShift", "changes": [{"kind": "update", "uid": uid(2), "geometry": SHIFTED}]},
         "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": z_updated(2, SHIFTED, zs=[1, 2, None])}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Paralel kaydır", "expect": {"entities": {"2": ZE(2)}, "canUndo": False}},
    ],
})

# Resmi kırp (docs/adr/0192 §5): the tool computes the clip in the picture's own fractions (the core's `ops::image`); the
# picture is updated in place, its id and data kept; without a clip the whole picture shows again.
PICTURE_ID = "resim-0011223344556677"
PICTURE = {"kind": "asset", "id": PICTURE_ID, "name": "logo", "path": ["Resimler"], "format": "png", "data": "data:image/png;base64,iVBORw0KGgo=", "width": 4, "height": 3}
IMAGE = {"kind": "image", "p": P(487000, 4420010), "width": 8, "height": 6, "rotation": 0, "asset": PICTURE_ID}
I_ENTITIES = [{**IMAGE, "id": 1, "layerId": "yapi", "attrs": {"Not": "logo"}}, {**IMAGE, "id": 2, "layerId": "kilitli", "attrs": {}}]
I_SETUP = {**SETUP, "entities": I_ENTITIES, "styles": {"items": [PICTURE], "categories": []}}
I_NOTHING = {"ids": [1, 2], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
CLIP = [P(0, 0), P(0.5, 0), P(0.5, 1), P(0, 1)]


def picture(geometry):
    out = {**{k: v for k, v in I_ENTITIES[0].items() if k not in GEOMETRY["image"]}, **json.loads(json.dumps(geometry))}
    if out.get("mirror") is not True:
        out.pop("mirror", None)
    return out


cases.append({
    "name": "Resmi kırp: resmin kırpma sınırı yazılır, kimliği ve verisi kalır, kırpmasız resim bütündür; tek adım, adı Resmi kırp (ADR 0192 §5)",
    "setup": I_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "resim"},
        {"op": "execute", "input": {"operation": "imageClip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**IMAGE, "clip": CLIP}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": picture({**IMAGE, "clip": CLIP})}, "uids": {"1": "resim"}, "canUndo": True, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "imageClip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**IMAGE, "mirror": False}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": picture(IMAGE)}, "revision": "changed"}},
        {"op": "undo", "returns": "Resmi kırp", "expect": {"entities": {"1": picture({**IMAGE, "clip": CLIP})}}},
        {"op": "undo", "returns": "Resmi kırp", "expect": {"entities": {"1": I_ENTITIES[0]}, "canUndo": False}},
    ],
})
cases.append({
    "name": "Resmi kırp, ret: kırpma sınırı resmin içinde, en az üç köşe; görüntüsü projenin kitaplığında; kilitli katmandaki resim; hiçbir şey yazılmaz (ADR 0192 §6)",
    "setup": I_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "imageClip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**IMAGE, "clip": [P(0, 0), P(2, 0), P(1, 1)]}}]},
         "result": failed("invalid_image", "Resmin kırpma sınırı en az 3, en çok 10000 köşe olmalı, köşeleri resmin kesirleriyle 0 ile 1 arasında.", "changes[0].geometry"),
         "expect": I_NOTHING},
        {"op": "execute", "input": {"operation": "imageClip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**IMAGE, "opacity": 1.5}}]},
         "result": failed("invalid_image", "Resmin donukluğu 0.1 ile 1 arasında olmalı; 1.5 verildi.", "changes[0].geometry"), "expect": I_NOTHING},
        {"op": "execute", "input": {"operation": "imageClip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**IMAGE, "asset": "resim-ffffffffffffffff"}}]},
         "result": failed("unknown_asset", "“resim-ffffffffffffffff” kimlikli görüntü projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir. Projenin kitaplığındaki bir PNG ya da JPEG görüntünün kimliğini verin.",
                          "changes[0].geometry.asset"),
         "expect": I_NOTHING},
        {"op": "execute", "input": {"operation": "imageClip", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**IMAGE, "clip": CLIP}}]},
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "expect": I_NOTHING},
    ],
})

# Raster stili and Raster oturt (docs/adr/0204 §9): the raster updated in place, its id and its own fields kept; a look's
# defaults are no fields; Raster oturt's affine, or the raster put in place of its resampled file (another file, size and
# samples); the rules of its fields, its embedded file in the library, a locked layer.
RASTER_ID = "raster-0011223344556677"
RASTER_ITEM = {"kind": "asset", "id": RASTER_ID, "name": "dem", "path": ["Rasterler"], "format": "tiff", "data": "data:image/tiff;base64,SUkqAA==",
               "width": 50, "height": 40}
RASTER = {"kind": "raster", "affine": [487000, 0.5, 0, 4420800, 0, -0.5], "width": 2000, "height": 1500, "bands": 3, "sample": "u8",
          "file": "tarama/pafta-12.tif", "srid": 0, "style": {"render": "rgb", "bands": [1, 2, 3]}}
R_ENTITIES = [{**RASTER, "id": 1, "layerId": "yapi", "attrs": {"Pafta": "12"}}, {**RASTER, "id": 2, "layerId": "kilitli", "attrs": {}}]
R_SETUP = {**SETUP, "entities": R_ENTITIES, "styles": {"items": [RASTER_ITEM], "categories": []}}
R_NOTHING = {"ids": [1, 2], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
SHADED = {**RASTER, "bands": 1, "sample": "f32", "style": {"render": "rampShade", "bands": [1], "stretch": "percent", "ramp": "Viridis",
                                                             "invert": True, "azimuth": 270, "altitude": 30, "zFactor": 3, "nodata": -9999,
                                                             "resampling": "nearest"}, "opacity": 0.6}
PLACED = {**RASTER, "affine": [487100.25, 0.4998, 0.0123, 4420750.5, 0.0123, -0.4998]}
RESAMPLED = {**RASTER, "affine": [487095, 0.5, 0, 4420760, 0, -0.5], "width": 2100, "height": 1620, "bands": 4, "file": "tarama/pafta-12-oturtulmus.tif",
             "style": {"render": "rgb", "bands": [1, 2, 3, 4]}}


def raster(geometry):
    out = {**{k: v for k, v in R_ENTITIES[0].items() if k not in GEOMETRY["raster"]}, **json.loads(json.dumps(geometry))}
    st = out["style"]
    for k, default in (("stretch", "none"), ("invert", False), ("resampling", "bilinear")):
        if st.get(k) == default:
            st.pop(k)
    return out


cases.append({
    "name": "Raster stili ve Raster oturt: raster yerinde yazılır, kimliği ve öznitelikleri kalır; görünüşün varsayılanları alan değildir; oturtulan raster yeniden örneklenmiş dosyasını gösterir; adları Raster stili, Raster oturt (ADR 0204 §9)",
    "setup": R_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "pafta"},
        {"op": "execute", "input": {"operation": "rasterStyle", "changes": [{"kind": "update", "uid": uid(1), "geometry": SHADED}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": raster(SHADED)}, "uids": {"1": "pafta"}, "canUndo": True, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "rasterStyle", "changes": [{"kind": "update", "uid": uid(1),
                                                                            "geometry": {**RASTER, "style": {"render": "gray", "bands": [3], "stretch": "none",
                                                                                                             "invert": False, "resampling": "bilinear"}}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": raster({**RASTER, "style": {"render": "gray", "bands": [3]}})}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "rasterGeoref", "changes": [{"kind": "update", "uid": uid(1), "geometry": PLACED}]},
         "result": done(changed=[uid(1)]), "expect": {"entities": {"1": raster(PLACED)}, "uids": {"1": "pafta"}}},
        {"op": "execute", "input": {"operation": "rasterGeoref", "changes": [{"kind": "update", "uid": uid(1), "geometry": RESAMPLED}]},
         "result": done(changed=[uid(1)]), "expect": {"entities": {"1": raster(RESAMPLED)}}},
        {"op": "undo", "returns": "Raster oturt", "expect": {"entities": {"1": raster(PLACED)}}},
        {"op": "undo", "returns": "Raster oturt", "expect": {"entities": {"1": raster({**RASTER, "style": {"render": "gray", "bands": [3]}})}}},
        {"op": "undo", "returns": "Raster stili", "expect": {"entities": {"1": raster(SHADED)}}},
        {"op": "undo", "returns": "Raster stili", "expect": {"entities": {"1": R_ENTITIES[0]}, "canUndo": False}},
    ],
})
cases.append({
    "name": "Raster stili ve oturt, ret: rasterin kuralları (dönüşüm, görünüşün bantları, donukluk), gömülü dosya kitaplıkta, kilitli katmandaki raster; hiçbir şey yazılmaz (ADR 0204 §9)",
    "setup": R_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "rasterGeoref", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**RASTER, "affine": [487000, 0, 0, 4420800, 0, 0]}}]},
         "result": failed("invalid_raster", "Rasterin dönüşümü tersinmiyor: pikselin iki kenarı aynı doğrultuda ya da sıfır.", "changes[0].geometry"), "expect": R_NOTHING},
        {"op": "execute", "input": {"operation": "rasterStyle", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**RASTER, "style": {"render": "ramp", "bands": [4]}}}]},
         "result": failed("invalid_raster", "Rasterin 3 bandı var; 4. bant gösterilemez.", "changes[0].geometry"), "expect": R_NOTHING},
        {"op": "execute", "input": {"operation": "rasterStyle", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**RASTER, "opacity": 0}}]},
         "result": failed("invalid_raster", "Rasterin donukluğu 0.1 ile 1 arasında olmalı; 0 verildi.", "changes[0].geometry"), "expect": R_NOTHING},
        {"op": "execute", "input": {"operation": "rasterGeoref", "changes": [{"kind": "update", "uid": uid(1),
                                                                             "geometry": {**{k: v for k, v in RASTER.items() if k != "file"}, "asset": "raster-ffffffffffffffff"}}]},
         "result": failed("unknown_asset", "“raster-ffffffffffffffff” kimlikli raster projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir. Projenin kitaplığındaki bir GeoTIFF, PNG, JPEG ya da NetCDF'in kimliğini verin.",
                          "changes[0].geometry.asset"), "expect": R_NOTHING},
        {"op": "execute", "input": {"operation": "rasterGeoref", "changes": [{"kind": "update", "uid": uid(1), "geometry": PLACED}]},
         "nonFinite": {"changes[0].geometry.affine[2]": "NaN"}, "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": R_NOTHING},
        {"op": "execute", "input": {"operation": "rasterStyle", "changes": [{"kind": "update", "uid": uid(2), "geometry": SHADED}]},
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "expect": R_NOTHING},
    ],
})

ELEVATIONS_MESSAGE = "Kotların sayısı köşelerin sayısıyla aynı olmalı; {} köşeye {} kot verildi. Her köşeye bir kot verin; kotsuz köşeye null."
cases.append({
    "name": "Kot ver, ret: kotlar köşe sayısı kadar değilse ya da sonlu değilse hiçbir şey yazılmaz",
    "setup": Z_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**PATH2, "zs": [1, 2]}}]},
         "result": failed("invalid_elevations", ELEVATIONS_MESSAGE.format(3, 2), "changes[0].geometry.zs"), "expect": {"ids": Z_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**line(487000, 4420050, 487020, 4420050), "zs": [1, 2, 3]}}]},
         "result": failed("invalid_elevations", ELEVATIONS_MESSAGE.format(2, 3), "changes[0].geometry.zs"), "expect": {"ids": Z_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**PATH2, "zs": [1, 2, 3]}}]}, "nonFinite": {"changes[0].geometry.zs[1]": "Infinity"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": {"ids": Z_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
    ],
})

# ── Multi-part areas (docs/adr/0143) ───────────────────────────────────
# The geometry is the whole area: its parts come with it, and none means one part. A part's ring closes as the
# area's does; its elevations, written, are one per vertex; not written, each vertex takes one by the rules
# above, part by part in the order ring, holes, then each other part's ring and holes.

P_FIRST = [P(487000, 4420080), P(487010, 4420080), P(487010, 4420090), P(487000, 4420090)]
P_SECOND = [P(487020, 4420080), P(487030, 4420080), P(487030, 4420090), P(487020, 4420090)]
P_HOLE = {"pts": [P(487024, 4420084), P(487026, 4420084), P(487026, 4420086), P(487024, 4420086)]}
P_ENTITIES = [
    {"kind": "polygon", "id": 1, "layerId": "yapi", "attrs": {"Ada": "102"}, "pts": P_FIRST, "zs": [1, 2, 3, 4],
     "parts": [{"pts": P_SECOND, "holes": [P_HOLE], "zs": [5, 6, 7, 8]}]},
]
P_SETUP = {**SETUP, "entities": P_ENTITIES}
P_IDS = [1]


def PA():
    return json.loads(json.dumps(P_ENTITIES[0]))


def p_updated(geometry, **fields):
    """`update` of the multi-part area: the geometry replaced (its parts with it), the elevations as given."""
    out = {k: v for k, v in PA().items() if k not in ("kind", "zs") and k not in GEOMETRY["polygon"]}
    out.update(json.loads(json.dumps(geometry)))
    out.update(fields)
    return out


P_MOVED = [P(487019, 4420079)] + P_SECOND[1:]
cases.append({
    "name": "Çok parçalı alan, tutamaç: ikinci parçanın köşesi taşınır; ilk parça, deliği ve bütün kotlar kalır (taşınan köşe kendi kotunu korur); tek adım",
    "setup": P_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "ada"},
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_MOVED, "holes": [P_HOLE]}]}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"ids": P_IDS, "entities": {"1": p_updated({"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_MOVED, "holes": [P_HOLE], "zs": [5, 6, 7, 8]}]}, zs=[1, 2, 3, 4])},
                    "uids": {"1": "ada"}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Tutamaçla düzenle", "expect": {"entities": {"1": PA()}, "uids": {"1": "ada"}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Çok parçalı alan: parçasız geometri alanı tek parçalı yapar (geometri bütün alandır)",
    "setup": P_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": p_updated({"kind": "polygon", "pts": P_FIRST}, zs=[1, 2, 3, 4])}, "revision": "changed"}},
    ],
})

PART_TOO_FEW = "{}. parçanın en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin ya da parçayı çıkarın."
PART_HOLE_TOO_FEW = "{}. parçanın {}. deliğinin en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın."
cases.append({
    "name": "Çok parçalı alan: parçanın halkası ve deliği alanınki gibi kapanmalı; kapanmayan reddedilir, hiçbir şey yazılmaz",
    "setup": P_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND[:2]}]}}]},
         "result": failed("too_few_corners", PART_TOO_FEW.format(2, 2), "changes[0].geometry.parts[0].pts"), "expect": {"ids": P_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND, "holes": [{"pts": P_HOLE["pts"][:2]}]}]}}]},
         "result": failed("too_few_corners", PART_HOLE_TOO_FEW.format(2, 1, 2), "changes[0].geometry.parts[0].holes[0].pts"), "expect": {"ids": P_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND, "bulges": [0, 0, 0, 0]}]}}]}, "nonFinite": {"changes[0].geometry.parts[0].bulges[2]": "NaN"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": {"ids": P_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
    ],
})

cases.append({
    "name": "Kot ver, çok parçalı alan: her parçanın köşelerine yazılan kotlar yazıldığı gibi; parça kotu köşe sayısı kadar değilse reddedilir",
    "setup": P_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "zs": [9, 9, 9, 9], "parts": [{"pts": P_SECOND, "holes": [{**P_HOLE, "zs": [9, 9, 9, None]}], "zs": [9, 9, 9, 9]}]}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": p_updated({"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND, "holes": [{**P_HOLE, "zs": [9, 9, 9, None]}], "zs": [9, 9, 9, 9]}]}, zs=[9, 9, 9, 9])}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kot ver", "expect": {"entities": {"1": PA()}, "canUndo": False}},
        {"op": "execute", "input": {"operation": "elevation", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND, "zs": [1, 2]}]}}]},
         "result": failed("invalid_elevations", ELEVATIONS_MESSAGE.format(4, 2), "changes[0].geometry.parts[0].zs"), "expect": {"ids": P_IDS, "canRedo": True, "revision": "same"}},
    ],
})

P_HOLE_Z = {**P_HOLE, "zs": [9, 9, 9, None]}
cases.append({
    "name": "Kot, Öznitelikler: yalnız parçanın deliğine kot yazılan alan yazıldığı gibi yazılır; geometri bütün nesnedir, kotu yazılmayan halkalar düzlemdedir",
    "setup": P_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND, "holes": [P_HOLE_Z]}]}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": p_updated({"kind": "polygon", "pts": P_FIRST, "parts": [{"pts": P_SECOND, "holes": [P_HOLE_Z]}]})}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"1": PA()}, "canUndo": False}},
    ],
})

# Parçalara ayır and Parçaları birleştir (docs/adr/0143): the tools give the parts as they are, elevations with them; the
# steps are named after the operations.
P_OWN = {"kind": "polygon", "pts": P_FIRST, "zs": [1, 2, 3, 4]}
P_OTHER = {"kind": "polygon", "pts": P_SECOND, "holes": [P_HOLE], "zs": [5, 6, 7, 8]}


def p_new(geometry, slot):
    """`add` from the multi-part area with keepData: its layer, attributes and geometry; a new slot."""
    out = json.loads(json.dumps(geometry))
    out["id"] = slot
    out["layerId"] = PA()["layerId"]
    out["attrs"] = PA()["attrs"]
    return out


cases.append({
    "name": "Parçalara ayır: ilk parça alanın yerinde ve kimliğiyle kalır, öbürü öznitelikleriyle yeni alan olur; kotlar parçalarıyla; tek adım",
    "setup": P_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "ada"},
        {"op": "execute", "input": {"operation": "partsSplit", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": P_OWN},
            {"kind": "add", "from": uid(1), "geometry": P_OTHER, "keepData": True}]},
         "result": done(changed=[uid(1)], created=[uid(2)]),
         "expect": {"ids": [1, 2], "entities": {"1": p_updated(P_OWN), "2": p_new(P_OTHER, 2)}, "uids": {"1": "ada", "2": "new"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçalara ayır", "expect": {"ids": P_IDS, "entities": {"1": PA()}, "uids": {"1": "ada"}, "canUndo": False}},
    ],
})

J_FIRST = {k: v for k, v in PA().items() if k != "parts"}
J_SECOND = {**J_FIRST, "id": 2, "pts": P_SECOND, "holes": [P_HOLE], "zs": [5, 6, 7, 8]}
cases.append({
    "name": "Parçaları birleştir: iki alan ilkinin yerinde tek, çok parçalı alan olur; öbürü silinir; tek adım",
    "setup": {**SETUP, "entities": [J_FIRST, J_SECOND]},
    "steps": [
        {"op": "captureUid", "id": 1, "as": "ada"},
        {"op": "captureUid", "id": 2, "as": "diger"},
        {"op": "execute", "input": {"operation": "partsJoin", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": {**P_OWN, "parts": [{k: v for k, v in P_OTHER.items() if k != "kind"}]}},
            {"kind": "remove", "uid": uid(2)}]},
         "result": done(changed=[uid(1)], removed=["$uid:diger"]),
         "expect": {"ids": P_IDS, "entities": {"1": PA()}, "uids": {"1": "ada"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçaları birleştir", "expect": {"ids": [1, 2], "entities": {"1": J_FIRST, "2": J_SECOND}, "uids": {"1": "ada", "2": "diger"}, "canUndo": False}},
    ],
})


# Çok parçalı çizgi ve çok noktalı nesne (docs/adr/0174): Parçaları birleştir makes a line and a polyline one
# multi-part polyline in the first one's place (a line becomes a polyline: `replace`; its ends' elevations are its
# part's), points one multi-point object; Parçalara ayır gives each part back, a part of two points a polyline still.
# The geometry is the whole object; a polyline's part has two points or more and no holes, its elevations one a vertex.
L_LINE = {"kind": "line", "id": 1, "layerId": "yapi", "color": "#E5484D", "attrs": {"Ad": "Şerit"}, "label": "Ş1",
          "a": P(487000, 4420100), "b": P(487010, 4420100), "za": 100, "zb": 101.5}
L_PATH = {"kind": "polyline", "id": 2, "layerId": "yapi", "attrs": {"Ad": "Şerit 2"},
          "pts": [P(487020, 4420100), P(487030, 4420100), P(487030, 4420110)], "zs": [102, None, 104]}
L_JOINED = {"kind": "polyline", "pts": [P(487000, 4420100), P(487010, 4420100)], "zs": [100, 101.5],
            "parts": [{"pts": L_PATH["pts"], "zs": [102, None, 104]}]}


def l_replaced(geometry):
    """`replace` of the line with keepData: its layer, colour, attributes and label; the geometry given."""
    out = json.loads(json.dumps(geometry))
    out["id"] = 1
    out["layerId"] = L_LINE["layerId"]
    out["color"] = L_LINE["color"]
    out["attrs"] = L_LINE["attrs"]
    out["label"] = L_LINE["label"]
    return out


cases.append({
    "name": "Parçaları birleştir: bir çizgi ve bir çoklu çizgi çizginin yerinde tek, çok parçalı çoklu çizgi olur; çizginin uç kotları ilk parçanın kotları; öbürü silinir; tek adım",
    "setup": {**SETUP, "entities": [L_LINE, L_PATH]},
    "steps": [
        {"op": "captureUid", "id": 1, "as": "serit"},
        {"op": "captureUid", "id": 2, "as": "diger"},
        {"op": "execute", "input": {"operation": "partsJoin", "changes": [
            {"kind": "replace", "uid": uid(1), "geometry": L_JOINED, "keepData": True},
            {"kind": "remove", "uid": uid(2)}]},
         "result": done(changed=[uid(1)], removed=["$uid:diger"]),
         "expect": {"ids": [1], "entities": {"1": l_replaced(L_JOINED)}, "uids": {"1": "serit"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçaları birleştir", "expect": {"ids": [1, 2], "entities": {"1": L_LINE, "2": L_PATH}, "uids": {"1": "serit", "2": "diger"}, "canUndo": False}},
    ],
})

N_ONE = {"kind": "point", "id": 1, "layerId": "yapi", "attrs": {"Kod": "K"}, "label": "N1", "p": P(487000, 4420120), "z": 50}
N_TWO = {"kind": "point", "id": 2, "layerId": "yapi", "attrs": {"Kod": "K"}, "label": "N2", "p": P(487005, 4420120), "z": 51}
N_JOINED = {"kind": "point", "p": N_ONE["p"], "z": 50, "parts": [{"p": N_TWO["p"], "z": 51}]}
cases.append({
    "name": "Parçaları birleştir: iki nokta ilkinin yerinde tek, çok noktalı nesne olur; her nokta kendi kotuyla; öbürü silinir; tek adım",
    "setup": {**SETUP, "entities": [N_ONE, N_TWO]},
    "steps": [
        {"op": "captureUid", "id": 1, "as": "nokta"},
        {"op": "captureUid", "id": 2, "as": "diger"},
        {"op": "execute", "input": {"operation": "partsJoin", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": N_JOINED},
            {"kind": "remove", "uid": uid(2)}]},
         "result": done(changed=[uid(1)], removed=["$uid:diger"]),
         "expect": {"ids": [1], "entities": {"1": reshaped(N_ONE, N_JOINED)}, "uids": {"1": "nokta"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçaları birleştir", "expect": {"ids": [1, 2], "entities": {"1": N_ONE, "2": N_TWO}, "uids": {"1": "nokta", "2": "diger"}, "canUndo": False}},
    ],
})

S_PATH = {"kind": "polyline", "id": 1, "layerId": "yapi", "attrs": {"Ad": "Yol"}, "label": "Y1",
          "pts": [P(487000, 4420140), P(487010, 4420140), P(487010, 4420150)], "zs": [1, 2, 3],
          "parts": [{"pts": [P(487020, 4420140), P(487030, 4420140)], "zs": [4, 5]}]}
S_OWN = {"kind": "polyline", "pts": S_PATH["pts"], "zs": [1, 2, 3]}
S_OTHER = {"kind": "polyline", "pts": [P(487020, 4420140), P(487030, 4420140)], "zs": [4, 5]}
S_POINTS = {"kind": "point", "id": 1, "layerId": "yapi", "attrs": {"Kod": "K"}, "label": "N1", "p": P(487000, 4420160), "z": 7,
            "parts": [{"p": P(487005, 4420160), "z": 8}, {"p": P(487010, 4420160)}]}


def kept(e, geometry, slot):
    """`add` from `e` with keepData: its layer, attributes and label, the geometry given; a new slot."""
    out = json.loads(json.dumps(geometry))
    out["id"] = slot
    out["layerId"] = e["layerId"]
    out["attrs"] = e["attrs"]
    out["label"] = e["label"]
    return out


cases.append({
    "name": "Parçalara ayır: çok parçalı çoklu çizginin ilk parçası yerinde ve kimliğiyle kalır, iki noktalı öbür parçası öznitelikleriyle yeni çoklu çizgi olur; kotlar parçalarıyla; tek adım",
    "setup": {**SETUP, "entities": [S_PATH]},
    "steps": [
        {"op": "captureUid", "id": 1, "as": "yol"},
        {"op": "execute", "input": {"operation": "partsSplit", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": S_OWN},
            {"kind": "add", "from": uid(1), "geometry": S_OTHER, "keepData": True}]},
         "result": done(changed=[uid(1)], created=[uid(2)]),
         "expect": {"ids": [1, 2], "entities": {"1": reshaped(S_PATH, S_OWN), "2": kept(S_PATH, S_OTHER, 2)}, "uids": {"1": "yol", "2": "new"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçalara ayır", "expect": {"ids": [1], "entities": {"1": S_PATH}, "uids": {"1": "yol"}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Parçalara ayır ve Kot ver: çok noktalı nesnenin ilk noktası yerinde kalır, öbürleri öznitelikleriyle yeni nokta olur; Kot ver her noktaya yazar",
    "setup": {**SETUP, "entities": [S_POINTS]},
    "steps": [
        {"op": "captureUid", "id": 1, "as": "nokta"},
        {"op": "execute", "input": {"operation": "elevation", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": {"kind": "point", "p": S_POINTS["p"], "z": 10, "parts": [{"p": P(487005, 4420160), "z": 10}, {"p": P(487010, 4420160), "z": 10}]}}]},
         "result": done(changed=[uid(1)]),
         "expect": {"ids": [1], "entities": {"1": {**S_POINTS, "z": 10, "parts": [{"p": P(487005, 4420160), "z": 10}, {"p": P(487010, 4420160), "z": 10}]}}, "revision": "changed"}},
        {"op": "undo", "returns": "Kot ver", "expect": {"ids": [1], "entities": {"1": S_POINTS}, "canUndo": False}},
        {"op": "execute", "input": {"operation": "partsSplit", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": {"kind": "point", "p": S_POINTS["p"], "z": 7}},
            {"kind": "add", "from": uid(1), "geometry": {"kind": "point", "p": P(487005, 4420160), "z": 8}, "keepData": True},
            {"kind": "add", "from": uid(1), "geometry": {"kind": "point", "p": P(487010, 4420160)}, "keepData": True}]},
         "result": done(changed=[uid(1)], created=[uid(2), uid(3)]),
         "expect": {"ids": [1, 2, 3], "entities": {
             "1": reshaped(S_POINTS, {"kind": "point", "p": S_POINTS["p"], "z": 7}),
             "2": kept(S_POINTS, {"kind": "point", "p": P(487005, 4420160), "z": 8}, 2),
             "3": kept(S_POINTS, {"kind": "point", "p": P(487010, 4420160)}, 3)}, "uids": {"1": "nokta"}, "revision": "changed"}},
        {"op": "undo", "returns": "Parçalara ayır", "expect": {"ids": [1], "entities": {"1": S_POINTS}, "uids": {"1": "nokta"}}},
    ],
})

S_NOTHING = {"ids": [1], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
cases.append({
    "name": "Çok parçalı çoklu çizginin parçası en az iki noktalı, deliksiz ve köşe başına bir kotludur; hiçbir şey yazılmaz",
    "setup": {**SETUP, "entities": [S_PATH]},
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": {**S_OWN, "parts": [{"pts": [P(487020, 4420140)]}]}}]},
         "result": failed("too_few_points", "2. parçanın en az 2 noktası olmalı; 1 nokta verildi. Eksik noktaları ekleyin ya da parçayı çıkarın.", "changes[0].geometry.parts[0].pts"),
         "expect": S_NOTHING},
        {"op": "execute", "input": {"operation": "grip", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": {**S_OWN, "parts": [{"pts": S_OTHER["pts"], "holes": [{"pts": [P(487021, 4420141), P(487022, 4420141), P(487022, 4420142)]}]}]}}]},
         "result": failed("part_holes", "Çoklu çizginin 2. parçasının deliği olamaz; delik yalnız kapalı alanda olur. Deliği çıkarın.", "changes[0].geometry.parts[0].holes"),
         "expect": S_NOTHING},
        {"op": "execute", "input": {"operation": "elevation", "changes": [
            {"kind": "update", "uid": uid(1), "geometry": {**S_OWN, "parts": [{"pts": S_OTHER["pts"], "zs": [4]}]}}]},
         "result": failed("invalid_elevations", ELEVATIONS_MESSAGE.format(2, 1), "changes[0].geometry.parts[0].zs"),
         "expect": S_NOTHING},
    ],
})

# ── Blocks (docs/adr/0144) ────────────────────────────────────────────
# An insert in a drawing of its own: Öznitelikler writes its placement (`update`), Patlat opens it into its
# definition's objects, each an `add` with its own layer, colour, line weight, attributes and label when it has
# them; what it does not give comes from the insert.
ROGAR_ID = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001"
MISSING_BLOCK = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4fff"
ROGAR_BLOCK = {"id": ROGAR_ID, "name": "Rögar", "base": P(0, 0), "entities": [
    {"kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": P(0, 0), "r": 1},
    {"kind": "line", "id": 2, "layerId": "yapi", "color": "#3E63DD", "attrs": {"Tür": "Kapak"}, "label": "K", "lineWeight": 0.35, "a": P(-1, 0), "b": P(1, 0)},
]}
INSERT = {"kind": "insert", "id": 9, "layerId": "yapi", "color": "#E5484D", "attrs": {"NO": "R-1"}, "block": ROGAR_ID, "p": P(487080, 4420000), "scale": 2, "rotation": 0}
B_SETUP = {**SETUP, "entities": ENTITIES + [INSERT], "blocks": [ROGAR_BLOCK]}
B_IDS = IDS + [9]
B_NOTHING = {"ids": B_IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def placement(p, scale, rotation, mirror=None, block=ROGAR_ID):
    g = {"kind": "insert", "block": block, "p": p, "scale": scale, "rotation": rotation}
    if mirror is not None:
        g["mirror"] = mirror
    return g


def B_E9():
    return json.loads(json.dumps(INSERT))


cases.append({
    "name": "Öznitelikler: yerleştirmenin yeri, ölçeği, dönüşü ve aynalanması (update); öbür alanları kalır; false aynalama yazılmaz",
    "setup": B_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(9), "geometry": placement(P(487085, 4420005), 3, HALF_PI, True)}]},
         "result": done(changed=[uid(9)]), "expect": {"entities": {"9": reshaped(B_E9(), placement(P(487085, 4420005), 3, HALF_PI, True))}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(9), "geometry": placement(P(487085, 4420005), 3, HALF_PI, False)}]},
         "result": done(changed=[uid(9)]), "expect": {"entities": {"9": reshaped(B_E9(), placement(P(487085, 4420005), 3, HALF_PI))}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir"},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"9": B_E9()}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Patlat: yerleştirme bloğunun nesnelerine açılır; parça kendi katmanı, rengi, kalınlığı, öznitelikleri ve etiketiyle, vermediği yerleştirmeninkidir; tek adım",
    "setup": B_SETUP,
    "steps": [
        {"op": "captureUid", "id": 9, "as": "rogar"},
        {"op": "execute", "input": {"operation": "explode", "changes": [
            {"kind": "add", "from": "$uid:rogar", "geometry": {"kind": "circle", "c": P(487080, 4420000), "r": 2}},
            {"kind": "add", "from": "$uid:rogar", "geometry": line(487078, 4420000, 487082, 4420000), "layerId": "yapi", "color": "#3E63DD", "lineWeight": 0.35, "attrs": {"Tür": "Kapak"}, "label": "K"},
            {"kind": "remove", "uid": "$uid:rogar"}]},
         "result": done(created=[uid(10), uid(11)], removed=["$uid:rogar"]),
         "expect": {"ids": IDS + [10, 11], "entities": {
             "10": {"kind": "circle", "id": 10, "layerId": "yapi", "color": "#E5484D", "attrs": {}, "c": P(487080, 4420000), "r": 2},
             "11": {"kind": "line", "id": 11, "layerId": "yapi", "color": "#3E63DD", "attrs": {"Tür": "Kapak"}, "label": "K", "lineWeight": 0.35, "a": P(487078, 4420000), "b": P(487082, 4420000)}},
             "uids": {"10": "new", "11": "new"}, "revision": "changed"}},
        {"op": "undo", "returns": "Patlat", "expect": {"ids": B_IDS, "entities": {"9": B_E9()}, "uids": {"9": "rogar"}, "canUndo": False}},
    ],
})

cases.append({
    "name": "add'in kendi katmanı: çizimde olmalı, grup olmamalı, kilitli olmamalı (kilitli grubun katmanı da); gizli katmana yazılır",
    "setup": B_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "layerId": "yok"}]},
         "result": failed("layer_not_found", "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "changes[0].layerId"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "layerId": "arsiv"}]},
         "result": failed("not_a_layer", "“Arşiv” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "changes[0].layerId"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "layerId": "kilitli"}]},
         "result": failed("layer_locked", "“Kilitli katman” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "changes[0].layerId"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "layerId": "eski"}]},
         "result": failed("layer_locked", "“Eski” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "changes[0].layerId"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "layerId": "gizli"}]},
         "result": done(created=[uid(10)]), "expect": {"entities": {"10": {"kind": "line", "id": 10, "layerId": "gizli", "color": "#E5484D", "attrs": {}, "a": P(487078, 4420000), "b": P(487082, 4420000)}}, "revision": "changed"}},
    ],
})

WEIGHT = "Çizgi kalınlığı 0 ile 100 mm arasında bir sayı olmalı (0 en ince çizgidir). Bir kalınlık ya da “Katmana göre” seçin."

cases.append({
    "name": "add'in kendi kalınlığı 0 ile 100 mm arasındadır; değişikliğin geometrisinden sonra, sonrakinden önce denetlenir",
    "setup": B_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "explode", "changes": [
            {"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "lineWeight": 101},
            {"kind": "add", "from": uid(9), "geometry": {"kind": "polyline", "pts": [P(487078, 4420000)]}}]},
         "result": failed("invalid_line_weight", WEIGHT, "changes[0].lineWeight"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "lineWeight": 1}]},
         "nonFinite": {"changes[0].lineWeight": "NaN"}, "result": failed("invalid_line_weight", WEIGHT, "changes[0].lineWeight"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "add", "from": uid(9), "geometry": line(487078, 4420000, 487082, 4420000), "lineWeight": 0}]},
         "result": done(created=[uid(10)]), "expect": {"entities": {"10": {"kind": "line", "id": 10, "layerId": "yapi", "color": "#E5484D", "attrs": {}, "lineWeight": 0, "a": P(487078, 4420000), "b": P(487082, 4420000)}}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "yerleştirmenin bloğu çizimin olmalı: unknown_block; kilitli katman denetiminden sonra",
    "setup": B_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(9), "geometry": placement(P(487080, 4420000), 2, 0, block=MISSING_BLOCK)}]},
         "result": failed("unknown_block", f"“{MISSING_BLOCK}” kimlikli blok çizimde tanımlı değil: silinmiş ya da başka bir çizimin olabilir. Çizimde tanımlı bir bloğun kimliğini verin.", "changes[0].geometry.block"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "properties", "changes": [
            {"kind": "update", "uid": uid(9), "geometry": placement(P(487080, 4420000), 2, 0, block=MISSING_BLOCK)},
            {"kind": "update", "uid": uid(5), "geometry": line(487000, 4420031, 487010, 4420031)}]},
         "result": failed("layer_locked", "“Kilitli katman” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.", "changes[1].uid"), "expect": B_NOTHING},
    ],
})

cases.append({
    "name": "yerleştirmenin ölçeği sıfırdan büyük olmalı: invalid_scale; sonlu değilse not_finite",
    "setup": B_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(9), "geometry": placement(P(487080, 4420000), 0, 0)}]},
         "result": failed("invalid_scale", "Blok ölçeği sıfırdan büyük olmalı. Pozitif bir ölçek verin.", "changes[0].geometry.scale"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(9), "geometry": placement(P(487080, 4420000), -2, 0)}]},
         "result": failed("invalid_scale", "Blok ölçeği sıfırdan büyük olmalı. Pozitif bir ölçek verin.", "changes[0].geometry.scale"), "expect": B_NOTHING},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(9), "geometry": placement(P(487080, 4420000), 2, 0)}]},
         "nonFinite": {"changes[0].geometry.scale": "NaN"}, "result": failed("not_finite", "1. değişikliğin geometrisinde sonlu olmayan bir değer var (NaN ya da sonsuz). Geometriyi sonlu sayılarla verin.", "changes[0].geometry"), "expect": B_NOTHING},
    ],
})

# ── Kılavuz (docs/adr/0146 §6): its geometry rows, grips and vertices, Patlat ──

from leader_cases import layout as leader_layout  # noqa: E402  (the layout's rule, written once, independently)
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

# Their own drawing: a leader with a note, a broken one with an open arrow and a mask, and one on the locked layer.
LEADER_ENTITIES = [
    {"kind": "leader", "id": 1, "layerId": "yapi", "color": "#E5484D", "attrs": {"Tür": "Not"}, "pts": [P(487060, 4420110), P(487066, 4420115)],
     "text": "Mevcut bina", "height": 2.5, "rotation": 0},
    {"kind": "leader", "id": 2, "layerId": "yapi", "attrs": {}, "pts": [P(487090, 4420110), P(487086, 4420114), P(487080, 4420116)],
     "text": "Ø150 PVC", "height": 2, "rotation": 0, "arrow": "open", "mask": True},
    {"kind": "leader", "id": 3, "layerId": "kilitli", "attrs": {}, "pts": [P(487100, 4420110), P(487106, 4420118)], "height": 1.5, "rotation": 30, "arrow": "dot"},
]
LEADER_SETUP = {**SETUP, "entities": LEADER_ENTITIES}
LEADER_BY_ID = {e["id"]: e for e in LEADER_ENTITIES}
LEADER_NOTHING = {"ids": [e["id"] for e in LEADER_ENTITIES], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def LE(i):
    return json.loads(json.dumps(LEADER_BY_ID[i]))


def leader_geometry(i, **fields):
    """The leader's geometry with some of its fields changed; a field given None is left out."""
    e = LE(i)
    g = {k: v for k, v in e.items() if k == "kind" or k in GEOMETRY["leader"]}
    g.update(fields)
    return {k: v for k, v in g.items() if v is not None}


def leader_message(kind, given=None):
    return {
        "few": f"Kılavuzun en az 2 köşesi olmalı; {given} köşe verildi. Okun ucunu ve en az bir köşe daha verin.",
        "empty": "Kılavuzun notu boş olamaz; yalnız boşluktan oluşan not da boştur. Notu yazın ya da notsuz kılavuz için alanı kaldırın.",
        "height": f"Kılavuzun yüksekliği sıfırdan büyük olmalı; {given} verildi. Notun yüksekliğini metre olarak, pozitif verin.",
    }[kind]


renoted = leader_geometry(1, text="Yeni bina", height=3, rotation=15, arrow="dot", mask=True)
bare = leader_geometry(1, text=None, height=3, rotation=15, arrow=None, mask=False)
cases.append({
    "name": "properties (Öznitelikler): kılavuzun notu, yüksekliği, dönüşü, oku ve zemini yazılır; verilmeyen not kalkar (notsuz kılavuz), dolu ok ve zeminsizlik alan değildir; rengi ve öznitelikleri kalır (ADR 0146)",
    "setup": LEADER_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "kilavuz"},
        {"op": "execute", "input": properties(1, renoted), "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(LE(1), renoted)}, "uids": {"1": "kilavuz"}, "revision": "changed"}},
        {"op": "execute", "input": properties(1, bare), "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(LE(1), bare)}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"1": reshaped(LE(1), renoted)}, "uids": {"1": "kilavuz"}, "canUndo": True}},
    ],
})

moved_end = leader_geometry(1, pts=[P(487060, 4420110), P(487070, 4420118)])
inserted = leader_geometry(1, pts=[P(487060, 4420110), P(487063, 4420114), P(487070, 4420118)])
straightened = leader_geometry(2, pts=[P(487090, 4420110), P(487080, 4420116)])
cases.append({
    "name": "Tutamaçla düzenle, Köşe ekle ve Köşe sil kılavuzun köşelerini yazar; notu, oku ve zemini kalır; her yazma kendi adımıdır (ADR 0146)",
    "setup": LEADER_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": moved_end}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(LE(1), moved_end)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "vertexAdd", "changes": [{"kind": "update", "uid": uid(1), "geometry": inserted}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(LE(1), inserted)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(2), "geometry": straightened}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(LE(2), straightened)}, "revision": "changed"}},
        {"op": "undo", "returns": "Köşe sil"},
        {"op": "undo", "returns": "Köşe ekle"},
        {"op": "undo", "returns": "Tutamaçla düzenle", "expect": {"entities": {"1": LE(1), "2": LE(2)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "kılavuz iki köşenin altına inmez, notu boş olmaz, yüksekliği sıfırdan büyüktür; köşe ve not sayılardan önce, yükseklik sonlu sayılardan sonra denetlenir (ADR 0146)",
    "setup": LEADER_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(1), "geometry": leader_geometry(1, pts=[P(487060, 4420110)])}]},
         "result": failed("too_few_points", leader_message("few", 1), "changes[0].geometry.pts"), "expect": LEADER_NOTHING},
        {"op": "execute", "input": properties(1, leader_geometry(1, text=" ")), "result": failed("empty_text", leader_message("empty"), "changes[0].geometry.text"), "expect": LEADER_NOTHING},
        {"op": "execute", "input": properties(1, leader_geometry(1, height=0)), "result": failed("invalid_height", leader_message("height", 0), "changes[0].geometry.height"), "expect": LEADER_NOTHING},
        {"op": "execute", "input": properties(2, leader_geometry(2, height=-1)), "result": failed("invalid_height", leader_message("height", -1), "changes[0].geometry.height"), "expect": LEADER_NOTHING},
        {"op": "execute", "input": properties(1, leader_geometry(1, height=0)), "nonFinite": {"changes[0].geometry.rotation": "NaN"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "expect": LEADER_NOTHING},
        {"op": "execute", "input": properties(3, leader_geometry(3, rotation=45)),
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "note": "Kilitli katmandaki kılavuz değişmez.", "expect": LEADER_NOTHING},
    ],
})


def leader_pieces(i):
    """Patlat's pieces (docs/adr/0146 §4, 0205 §7), from the layout's rule: its line from where it starts (the
    head's back) on to the landing's end a polyline, each line of its arrowhead a polyline (a closed one back to its
    first point), each filled area a solid hatch, its note a text."""
    e = LE(i)
    pts = [(q["x"], q["y"]) for q in e["pts"]]
    got = leader_layout(pts, e["height"], e["rotation"], e.get("arrow"), e.get("arrowSize"), "text" in e)
    xy = lambda q: P(q[0], q[1])  # noqa: E731
    line = [xy(got["start"])] + [xy(q) for q in pts[got["first"]:]] + ([xy(got["landing"][1])] if "landing" in got else [])
    pieces = [{"kind": "polyline", "pts": line}]
    head = got["head"]
    for drawn in head["lines"]:
        ps = drawn["pts"] + (drawn["pts"][:1] if drawn["closed"] else [])
        pieces.append({"kind": "polyline", "pts": [xy(q) for q in ps]})
    for ring in head["fills"]:
        pieces.append({"kind": "hatch", "ring": [xy(q) for q in ring], "pattern": {"type": "solid", "angle": 0, "spacing": e["height"]}})
    if "notePoint" in got:
        text = {"kind": "text", "p": xy(got["notePoint"]), "text": e["text"], "height": e["height"], "rotation": e["rotation"], "align": got["noteAlign"]}
        if e.get("mask"):
            text["mask"] = True
        pieces.append(text)
    return pieces


def leader_piece(i, geometry, slot):
    """An `add` from leader i: its layer and colour, no attributes."""
    e = LE(i)
    out = json.loads(json.dumps(geometry))
    out["id"] = slot
    out["layerId"] = e["layerId"]
    if "color" in e:
        out["color"] = e["color"]
    out["attrs"] = {}
    return out


filled_pieces = leader_pieces(1)
open_pieces = leader_pieces(2)
cases.append({
    "name": "Patlat: kılavuz çoklu çizgi (köşeler ve kolun ucu), dolu ok için dolu tarama, açık ok için çoklu çizgi ve notu için hizalı yazı olur; parçalar katmanını ve rengini alır, tek adımdır (ADR 0146 §4)",
    "setup": LEADER_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "dolu"},
        {"op": "captureUid", "id": 2, "as": "acik"},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "remove", "uid": uid(1)}] + [{"kind": "add", "from": uid(1), "geometry": g} for g in filled_pieces]
                                    + [{"kind": "remove", "uid": uid(2)}] + [{"kind": "add", "from": uid(2), "geometry": g} for g in open_pieces]},
         "result": done(created=[uid(4 + k) for k in range(len(filled_pieces) + len(open_pieces))], removed=["$uid:dolu", "$uid:acik"]),
         "expect": {"ids": [3] + [4 + k for k in range(len(filled_pieces) + len(open_pieces))],
                    "entities": {**{str(4 + k): leader_piece(1, g, 4 + k) for k, g in enumerate(filled_pieces)},
                                 **{str(4 + len(filled_pieces) + k): leader_piece(2, g, 4 + len(filled_pieces) + k) for k, g in enumerate(open_pieces)}},
                    "revision": "changed"}},
        {"op": "undo", "returns": "Patlat", "expect": {"ids": [1, 2, 3], "entities": {"1": LE(1), "2": LE(2)}, "uids": {"1": "dolu", "2": "acik"}, "canUndo": False}},
    ],
})

# ── Yeni ölçü türleri (docs/adr/0147 §6): Öznitelikler'in ekseni, kotları ve zemini, tutamaç, kurallar ──

# Their own drawing: an ordinate's Y, a slope between two elevations, an aligned dimension, and a jogged radius on the locked layer.
DIMENSION_ENTITIES = [
    {"kind": "dimension", "id": 1, "layerId": "yapi", "attrs": {"Tür": "Köşe"}, "a": P(487000, 4420130), "b": P(487006, 4420150), "offset": 0, "height": 2.5,
     "style": "ordinate", "angle": 0},
    {"kind": "dimension", "id": 2, "layerId": "yapi", "color": "#E5484D", "attrs": {}, "a": P(487040, 4420160), "b": P(487080, 4420160), "offset": 1.5,
     "height": 2, "style": "slope", "za": 105.25, "zb": 104.75},
    {"kind": "dimension", "id": 3, "layerId": "yapi", "attrs": {}, "a": P(487000, 4420210), "b": P(487020, 4420210), "offset": 3, "height": 0.5},
    {"kind": "dimension", "id": 4, "layerId": "kilitli", "attrs": {}, "a": P(487100, 4419830), "b": P(487100, 4420130), "c": P(487104, 4420110), "offset": 5,
     "height": 2, "style": "jogged"},
]
DIMENSION_SETUP = {**SETUP, "entities": DIMENSION_ENTITIES}
DIMENSION_BY_ID = {e["id"]: e for e in DIMENSION_ENTITIES}
DIMENSION_NOTHING = {"ids": [e["id"] for e in DIMENSION_ENTITIES], "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def DE(i):
    return json.loads(json.dumps(DIMENSION_BY_ID[i]))


def dimension_geometry(i, **fields):
    """The dimension's geometry with some of its fields changed; a field given None is left out."""
    e = DE(i)
    g = {k: v for k, v in e.items() if k == "kind" or k in GEOMETRY["dimension"]}
    g.update(fields)
    return {k: v for k, v in g.items() if v is not None}


AXIS_X = dimension_geometry(1, angle=90, b=P(486980, 4420136))
LOWER = dimension_geometry(2, za=106, zb=103.5)
MASKED = dimension_geometry(3, mask=True)
UNMASKED = dimension_geometry(3, mask=False)
cases.append({
    "name": "properties (Öznitelikler): koordinat ölçüsünün ekseni (Y'den X'e, çizginin ucuyla), eğimin kotları ve ölçünün zemini yazılır; zeminsizlik alan değildir; rengi ve öznitelikleri kalır; her biri “Değiştir” (ADR 0147)",
    "setup": DIMENSION_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "koordinat"},
        {"op": "execute", "input": properties(1, AXIS_X), "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(DE(1), AXIS_X)}, "uids": {"1": "koordinat"}, "revision": "changed"}},
        {"op": "execute", "input": properties(2, LOWER), "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": reshaped(DE(2), LOWER)}, "revision": "changed"}},
        {"op": "execute", "input": properties(3, MASKED), "result": done(changed=[uid(3)]),
         "expect": {"entities": {"3": reshaped(DE(3), MASKED)}, "revision": "changed"}},
        {"op": "execute", "input": properties(3, UNMASKED), "result": done(changed=[uid(3)]),
         "expect": {"entities": {"3": DE(3)}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"3": reshaped(DE(3), MASKED)}}},
        {"op": "undo", "returns": "Değiştir"},
        {"op": "undo", "returns": "Değiştir"},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"1": DE(1), "2": DE(2), "3": DE(3)}, "uids": {"1": "koordinat"}, "canUndo": False}},
    ],
})

GRIPPED_END = dimension_geometry(1, b=P(487012, 4420156))
cases.append({
    "name": "Tutamaçla düzenle koordinat ölçüsünün çizgisinin ucunu yazar, noktası kalır (ADR 0147 §4)",
    "setup": DIMENSION_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": GRIPPED_END}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": reshaped(DE(1), GRIPPED_END)}, "revision": "changed"}},
        {"op": "undo", "returns": "Tutamaçla düzenle", "expect": {"entities": {"1": DE(1)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "düzenlemede de ölçünün kuralları (ADR 0147 §6): koordinatın ekseni 0 ya da 90, çizgisi yarım yazı yüksekliğinden uzun; kot yalnız eğimde; eğimin iki kotu; kilitli katmandaki ölçü değişmez",
    "setup": DIMENSION_SETUP,
    "steps": [
        {"op": "execute", "input": properties(1, dimension_geometry(1, angle=45)),
         "result": failed("invalid_dimension", "Koordinat ölçüsünün ekseni 0 (Y) ya da 90 (X) olmalı; 45 verildi. Y için 0, X için 90 verin.", "changes[0].geometry.angle"),
         "expect": DIMENSION_NOTHING},
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": dimension_geometry(1, b=P(487012, 4420131))}]},
         "result": failed("invalid_dimension", "Koordinat ölçüsünün çizgisi noktadan eksene dik yönde yazı yüksekliğinin yarısından uzun olmalı. Çizginin ucunu (b) noktadan daha uzağa verin.",
                          "changes[0].geometry.b"), "expect": DIMENSION_NOTHING},
        {"op": "execute", "input": properties(3, dimension_geometry(3, za=10, zb=9)),
         "result": failed("invalid_dimension", "Kot yalnız eğim ölçüsünde olur. Kotları (za, zb) kaldırın ya da ölçünün biçimini eğim yapın.", "changes[0].geometry.za"),
         "expect": DIMENSION_NOTHING},
        {"op": "execute", "input": properties(2, dimension_geometry(2, za=None)),
         "result": failed("invalid_dimension", "Eğim ölçüsünün iki ucunun da kotu verilmeli. Eksik kotu (za ya da zb) metre olarak verin.", "changes[0].geometry.za"),
         "expect": DIMENSION_NOTHING},
        {"op": "execute", "input": properties(2, LOWER), "nonFinite": {"changes[0].geometry.zb": "-Infinity"},
         "result": failed("not_finite", not_finite_message(1), "changes[0].geometry"), "note": "Kotlar da sonlu sayıdır.", "expect": DIMENSION_NOTHING},
        {"op": "execute", "input": properties(4, dimension_geometry(4, offset=8)),
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "note": "Kilitli katmandaki ölçü değişmez.", "expect": DIMENSION_NOTHING},
    ],
})

# ── Tablo (docs/adr/0184 §6) ───────────────────────────────────────────

T_TABLE = {"kind": "table", "id": 9, "layerId": "yapi", "attrs": {"Not": "çizelge"}, "label": "T1", "p": P(487000, 4420060), "rotation": 0, "height": 1.25,
           "rows": [2.5, 2.5, 2.5], "columns": [8, 10], "cells": [["Ad", "Alan (m²)"], ["7", "600.00"], ["8", "400.00"]], "aligns": ["left", "right"],
           "header": True, "source": {"kind": "areas", "objects": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5001", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5002"]}}
T_LOCKED = {**T_TABLE, "id": 10, "layerId": "kilitli", "attrs": {}, "label": None, "source": None}
T_LOCKED = {k: v for k, v in T_LOCKED.items() if v is not None}
T_SETUP = {**SETUP, "entities": ENTITIES + [T_TABLE, T_LOCKED]}
T_IDS = IDS + [9, 10]
T_NOTHING = {"ids": T_IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
NOT_A_TABLE = "Tablonun düzenlemesi yalnız tabloları değiştirir: her değişiklik bir tablonun yeni hâli olmalı (update, tablo geometrisi)."


def table_geometry(e, **fields):
    """A table's geometry with some fields changed; a field given None is left out."""
    g = {k: v for k, v in e.items() if k == "kind" or k in GEOMETRY["table"]}
    g.update(fields)
    return {k: v for k, v in g.items() if v is not None}


edited = table_geometry(T_TABLE, cells=[["Parseller", ""], ["Parsel 7", "600.00"], ["8", "400.00"]], columns=[11.5, 10],
                        merges=[{"row": 0, "col": 0, "rows": 1, "cols": 2}], aligns=["center", "right"], grid="rows", frame=0.25)
refreshed = table_geometry(T_TABLE, rows=[2.5, 2.5], cells=[["Ad", "Alan (m²)"], ["7", "612.50"]])
detached = table_geometry(T_TABLE, source=None)
cases.append({
    "name": "table (Tabloyu düzenle) ve tableUpdate (Tabloyu güncelle): tablo yeni hâliyle tek adımda yazılır, adı “Tablo” ve “Tabloyu güncelle”; öznitelikleri, etiketi ve kimliği kalır (ADR 0184 §6)",
    "setup": T_SETUP,
    "steps": [
        {"op": "captureUid", "id": 9, "as": "tablo"},
        {"op": "execute", "input": {"operation": "table", "changes": [{"kind": "update", "uid": uid(9), "geometry": edited}]}, "result": done(changed=[uid(9)]),
         "expect": {"entities": {"9": reshaped(T_TABLE, edited)}, "uids": {"9": "tablo"}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Tablo", "expect": {"entities": {"9": T_TABLE}, "canUndo": False}},
        {"op": "execute", "input": {"operation": "tableUpdate", "changes": [{"kind": "update", "uid": uid(9), "geometry": refreshed}]}, "result": done(changed=[uid(9)]),
         "expect": {"entities": {"9": reshaped(T_TABLE, refreshed)}, "uids": {"9": "tablo"}, "revision": "changed"}},
        {"op": "undo", "returns": "Tabloyu güncelle", "expect": {"entities": {"9": T_TABLE}}},
        {"op": "execute", "input": {"operation": "table", "changes": [{"kind": "update", "uid": uid(9), "geometry": detached}]}, "result": done(changed=[uid(9)]),
         "note": "Kaynağı kopar: kaynağı olmayan geometri tablonun kaynağını kaldırır.",
         "expect": {"entities": {"9": reshaped(T_TABLE, detached)}, "uids": {"9": "tablo"}, "revision": "changed"}},
        {"op": "undo", "returns": "Tablo", "expect": {"entities": {"9": T_TABLE}}},
    ],
})
cases.append({
    "name": "tablonun düzenlemesi yalnız tabloyu tablo yapar: not_a_table, sırayla; tablonun kuralları önce (invalid_table), kilitli katman sonra (ADR 0184 §6)",
    "setup": T_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "table", "changes": [{"kind": "update", "uid": uid(1), "geometry": table_geometry(T_TABLE)}]},
         "result": failed("not_a_table", NOT_A_TABLE, "changes[0]"), "expect": T_NOTHING},
        {"op": "execute", "input": {"operation": "tableUpdate", "changes": [{"kind": "update", "uid": uid(9), "geometry": table_geometry(T_TABLE)}, {"kind": "remove", "uid": uid(1)}]},
         "result": failed("not_a_table", NOT_A_TABLE, "changes[1]"), "note": "Silme de tablonun düzenlemesi değildir.", "expect": T_NOTHING},
        {"op": "execute", "input": {"operation": "table", "changes": [{"kind": "update", "uid": uid(9), "geometry": line(487000, 4420060, 487010, 4420060)}]},
         "result": failed("not_a_table", NOT_A_TABLE, "changes[0]"), "expect": T_NOTHING},
        {"op": "execute", "input": {"operation": "table", "changes": [{"kind": "update", "uid": uid(9), "geometry": table_geometry(T_TABLE, aligns=["left"])}]},
         "result": failed("invalid_table", "Tablonun 2 sütunu var ama 1 hiza verildi; her sütunun hizası verilmeli.", "changes[0].geometry.aligns"), "expect": T_NOTHING},
        {"op": "execute", "input": {"operation": "table", "changes": [{"kind": "update", "uid": uid(10), "geometry": table_geometry(T_LOCKED, grid="none")}]},
         "result": failed("layer_locked", locked_message("Kilitli katman"), "changes[0].uid"), "expect": T_NOTHING},
    ],
})

# Measures (M, ADR 0224 §2): a route's measures are carried by the elevations' rules (on a source vertex its
# own, a moved vertex its own, on an edge linear along it, an extended end the edge's rate on); an area has
# none: a route turned into an area loses them and is warned of (measure_lost). Written measures (the vertex
# table) are written as they are; not one for each vertex, or on an area's part, is refused (invalid_measures).
M_ENTITIES = [
    {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, "a": P(487000, 4420050), "b": P(487020, 4420050), "ma": 100, "mb": 120},
    {"kind": "polyline", "id": 2, "layerId": "yapi", "attrs": {}, "pts": [P(487000, 4420060), P(487010, 4420060), P(487010, 4420070)], "ms": [1000, 1010, 1020]},
]
M_SETUP = {**SETUP, "entities": M_ENTITIES}
M_IDS = [e["id"] for e in M_ENTITIES]
M_BY_ID = {e["id"]: e for e in M_ENTITIES}
MEASURES_MESSAGE = "Ölçülerin sayısı köşelerin sayısıyla aynı olmalı; {} köşeye {} ölçü verildi. Her köşeye bir ölçü verin; ölçüsüz köşeye null."


def ME(i):
    return json.loads(json.dumps(M_BY_ID[i]))


def m_line(ax, ay, bx, by, slot, ma=None, mb=None):
    """A line an edit writes from object 1 (replace or add): its layer, no attributes; its measures."""
    out = {**line(ax, ay, bx, by), "id": slot, "layerId": "yapi", "attrs": {}}
    if ma is not None:
        out["ma"] = ma
    if mb is not None:
        out["mb"] = mb
    return out


def m_updated(i, geometry, **fields):
    """`update` of object i: the geometry replaced, the measures as given."""
    out = {k: v for k, v in ME(i).items() if k not in ("kind", "ma", "mb", "ms") and k not in GEOMETRY[ME(i)["kind"]]}
    out.update(json.loads(json.dumps(geometry)))
    out.update(fields)
    return out


M_PATH = [P(487000, 4420060), P(487010, 4420060), P(487010, 4420070)]

cases.append({
    "name": "Ölçü, Kır: iki parçanın yeni uçları ölçüyü kenar boyunca doğrusal alır (100–120 kenarın 8. metresi 108, 12. metresi 112); tek adımda geri alınır",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "replace", "uid": uid(1), "geometry": line(487000, 4420050, 487008, 4420050)}, {"kind": "add", "from": uid(1), "geometry": line(487012, 4420050, 487020, 4420050)}]},
         "result": done(changed=[uid(1)], created=[uid(3)]),
         "expect": {"ids": M_IDS + [3], "entities": {"1": m_line(487000, 4420050, 487008, 4420050, 1, 100, 108), "3": m_line(487012, 4420050, 487020, 4420050, 3, 112, 120)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kır", "expect": {"ids": M_IDS, "entities": {"1": ME(1)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Ölçü, Uzat: uzayan uç kenarın ölçü artışını sürdürür (metrede 1; 30. metre 130)",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "extend", "changes": [{"kind": "update", "uid": uid(1), "geometry": line(487000, 4420050, 487030, 4420050)}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": m_updated(1, line(487000, 4420050, 487030, 4420050), ma=100, mb=130)}, "revision": "changed"}},
    ],
})

m_added = {"kind": "polyline", "pts": [P(487000, 4420060), P(487005, 4420060), P(487010, 4420060), P(487010, 4420070)]}
cases.append({
    "name": "Ölçü, Köşe ekle: yeni köşe kenarının iki ucu arasında (1000 ile 1010 arası 1005)",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "vertexAdd", "changes": [{"kind": "update", "uid": uid(2), "geometry": m_added}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": m_updated(2, m_added, ms=[1000, 1005, 1010, 1020])}, "revision": "changed"}},
    ],
})

m_moved = {"kind": "polyline", "pts": [P(487000, 4420060), P(487012, 4420058), P(487010, 4420070)]}
cases.append({
    "name": "Ölçü, tutamaç: taşınan köşe kendi ölçüsünü korur",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(2), "geometry": m_moved}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": m_updated(2, m_moved, ms=[1000, 1010, 1020])}, "revision": "changed"}},
    ],
})

m_turned = {"kind": "polyline", "pts": list(reversed(M_PATH))}
cases.append({
    "name": "Ölçü, Yönü çevir: ölçüler köşeleriyle döner, rota azalan olur",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "reverse", "changes": [{"kind": "update", "uid": uid(2), "geometry": m_turned}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": m_updated(2, m_turned, ms=[1020, 1010, 1000])}, "revision": "changed"}},
    ],
})

m_area = {"kind": "polygon", "pts": M_PATH}
cases.append({
    "name": "Ölçü, Alana çevir: alanın ölçüsü olmaz; yazılır ve uyarılır (measure_lost)",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "toArea", "changes": [{"kind": "replace", "uid": uid(2), "geometry": m_area, "keepData": True}]},
         "result": {**done(changed=[uid(2)]), "warnings": [{"code": "measure_lost", "message": "1 nesnenin ölçüleri (M) bu işlemde korunmadı.", "path": "changes"}]},
         "expect": {"entities": {"2": {**m_area, "id": 2, "layerId": "yapi", "attrs": {}}}, "revision": "changed"}},
    ],
})

M_PATH2 = {"kind": "polyline", "pts": M_PATH}
cases.append({
    "name": "Ölçü, yazılan (köşe tablosu): yazıldığı gibi, ölçüsüz köşe null; çizginin iki ucu ma ve mb olur",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**M_PATH2, "ms": [0, None, 25.5]}}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": m_updated(2, M_PATH2, ms=[0, None, 25.5])}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"2": ME(2)}}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**line(487000, 4420050, 487020, 4420050), "ms": [None, 7]}}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": m_updated(1, line(487000, 4420050, 487020, 4420050), mb=7)}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**M_PATH2, "ms": [None, None, None]}}]}, "result": done(changed=[uid(2)]),
         "note": "Hepsi null olan ölçüler ölçü yok demektir: alan yazılmaz.",
         "expect": {"entities": {"2": m_updated(2, M_PATH2)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Ölçü, reddedilen: köşe sayısı kadar olmayan ölçüler ve alanın parçasının ölçüleri (invalid_measures)",
    "setup": M_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(2), "geometry": {**M_PATH2, "ms": [1, 2]}}]},
         "result": failed("invalid_measures", MEASURES_MESSAGE.format(3, 2), "changes[0].geometry.ms"), "expect": {"ids": M_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**line(487000, 4420050, 487020, 4420050), "ms": [1, 2, 3]}}]},
         "result": failed("invalid_measures", MEASURES_MESSAGE.format(2, 3), "changes[0].geometry.ms"), "expect": {"ids": M_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "toArea", "changes": [{"kind": "replace", "uid": uid(2), "geometry": {**m_area, "parts": [{"pts": [P(487020, 4420060), P(487030, 4420060), P(487030, 4420070)], "ms": [1, 2, 3]}]}}]},
         "result": failed("invalid_measures", "Kapalı alanın ölçüsü (M) olamaz; ölçü yalnız çizginin ve çoklu çizginin köşelerinde olur. Parçanın ölçülerini kaldırın.", "changes[0].geometry.parts[0].ms"),
         "expect": {"ids": M_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
    ],
})

# ── Widths and closed lines (docs/adr/0258) ────────────────────────────
# The geometry comes without widths; each edge of what the edit writes takes them from the polylines it names, by
# the ADR's rules, worked here for straight edges: an edge along a source edge (its ends and middle on it) that
# edge's widths at its ends, linearly; for a moving edit (grip, Esnet, Öznitelikler) and Ötele's copy the edge in
# its place; an end on a source vertex the width leaving it (arriving, for the end); an end on a source edge the
# width there; Ötele the closest point's. Widths written with the geometry are written as they are; all 0 is none.

W_ENTITIES = [
    # 10 m from 0 to 2 m wide, then 10 m 2 m wide.
    {"kind": "polyline", "id": 1, "layerId": "yapi", "attrs": {}, "pts": [P(487000, 4420080), P(487010, 4420080), P(487010, 4420090)], "widths": [[0, 2], [2, 2], [0, 0]]},
    # A closed square, 0.5 m wide all round.
    {"kind": "polyline", "id": 2, "layerId": "yapi", "attrs": {}, "pts": [P(487020, 4420080), P(487024, 4420080), P(487024, 4420084), P(487020, 4420084)], "closed": True, "widths": [[0.5, 0.5]] * 4},
]
W_SETUP = {**SETUP, "entities": W_ENTITIES}
W_IDS = [e["id"] for e in W_ENTITIES]
W_BY_ID = {e["id"]: e for e in W_ENTITIES}
ON = 1e-6


def WE(i):
    return json.loads(json.dumps(W_BY_ID[i]))


def w_edges(e):
    pts, n = e["pts"], len(e["pts"])
    count = n if e.get("closed") else n - 1
    return [(pts[i], pts[(i + 1) % n], e["widths"][i]) for i in range(count)]


def on_seg(p, a, b):
    """The parameter of p's closest point on segment ab and its distance."""
    dx, dy = b["x"] - a["x"], b["y"] - a["y"]
    t = ((p["x"] - a["x"]) * dx + (p["y"] - a["y"]) * dy) / (dx * dx + dy * dy)
    t = min(1.0, max(0.0, t))
    q = (a["x"] + dx * t, a["y"] + dy * t)
    return t, math.hypot(p["x"] - q[0], p["y"] - q[1])


def lerp(w, t):
    return w[0] + (w[1] - w[0]) * t


def carried(pts, closed, sources, same=None, offset=False):
    """The ADR's rules for straight edges; None when every edge has 0."""
    n = len(pts)
    edges = [ed for s in sources for ed in w_edges(s)]
    same = same if same is not None and len(same["pts"]) == n else None
    out = [[0, 0] for _ in range(n)]
    for i in range(n if closed else n - 1):
        a, b = pts[i], pts[(i + 1) % n]
        mid = {"x": (a["x"] + b["x"]) / 2, "y": (a["y"] + b["y"]) / 2}
        along = None
        for s0, s1, w in edges:
            (ta, da), (tb, db), (_, dm) = on_seg(a, s0, s1), on_seg(b, s0, s1), on_seg(mid, s0, s1)
            if da <= ON and db <= ON and dm <= ON:
                along = [lerp(w, ta), lerp(w, tb)]
                break
        if along is not None:
            out[i] = along
            continue
        if same is not None:
            out[i] = list(same["widths"][i])
            continue

        def end(p, start):
            for s in sources:
                m = len(s["pts"])
                count = m if s.get("closed") else m - 1
                for k, q in enumerate(s["pts"]):
                    if math.hypot(p["x"] - q["x"], p["y"] - q["y"]) <= ON:
                        leaving = s["widths"][k][0] if k < count else None
                        arriving = s["widths"][k - 1][1] if k > 0 else (s["widths"][m - 1][1] if s.get("closed") else None)
                        w = (leaving if leaving is not None else arriving) if start else (arriving if arriving is not None else leaving)
                        if w is not None:
                            return w
            for s0, s1, w in edges:
                t, d = on_seg(p, s0, s1)
                if d <= ON:
                    return lerp(w, t)
            if offset:
                t, d, w = min(((*on_seg(p, s0, s1), w) for s0, s1, w in edges), key=lambda x: x[1])
                return lerp(w, t)
            return 0

        out[i] = [end(a, True), end(b, False)]
    return out if any(x != 0 or y != 0 for x, y in out) else None


def w_updated(i, geometry, widths):
    out = {k: v for k, v in WE(i).items() if k not in ("kind", "widths", "closed") and k not in GEOMETRY[WE(i)["kind"]]}
    out.update(json.loads(json.dumps(geometry)))
    if widths is not None:
        out["widths"] = widths
    return out


def plain(x):
    """Whole numbers as the drawing writes them back (JSON's 1.0 is 1)."""
    if isinstance(x, float) and x == int(x):
        return int(x)
    if isinstance(x, list):
        return [plain(v) for v in x]
    return x


W_PATH = W_ENTITIES[0]["pts"]
cut = {"kind": "polyline", "pts": [P(487000, 4420080), P(487005, 4420080), P(487010, 4420080), P(487010, 4420090)]}
cases.append({
    "name": "Genişlik, Köşe ekle: yeni köşe kenarı ikiye böler; iki yarı kenarın genişliğini yerinde alır (0–2 m kenarın ortası 1 m)",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "vertexAdd", "changes": [{"kind": "update", "uid": uid(1), "geometry": cut}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": w_updated(1, cut, plain(carried(cut["pts"], False, [WE(1)])))}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Köşe ekle", "expect": {"entities": {"1": WE(1)}, "canUndo": False}},
    ],
})

joined = {"kind": "polyline", "pts": [P(487000, 4420080), P(487010, 4420090)]}
cases.append({
    "name": "Genişlik, Köşe sil: birleşen kenar ilk kenarın başlangıcını, ikincinin bitişini alır",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "vertexRemove", "changes": [{"kind": "update", "uid": uid(1), "geometry": joined}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": w_updated(1, joined, plain(carried(joined["pts"], False, [WE(1)])))}, "revision": "changed"}},
    ],
})

turned = {"kind": "polyline", "pts": list(reversed(W_PATH))}
cases.append({
    "name": "Genişlik, Yönü çevir: kenarlar döner, başlangıç ve bitiş yer değiştirir",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "reverse", "changes": [{"kind": "update", "uid": uid(1), "geometry": turned}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": w_updated(1, turned, plain(carried(turned["pts"], False, [WE(1)])))}, "revision": "changed"}},
    ],
})

moved = {"kind": "polyline", "pts": [P(487000, 4420080), P(487012, 4420078), P(487010, 4420090)]}
cases.append({
    "name": "Genişlik, tutamaç: taşınan köşenin kenarları sıradaki genişliklerini korur",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(1), "geometry": moved}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": w_updated(1, moved, plain(carried(moved["pts"], False, [WE(1)], same=WE(1))))}, "revision": "changed"}},
    ],
})

piece_a = {"kind": "polyline", "pts": [P(487000, 4420080), P(487004, 4420080)]}
piece_b = {"kind": "polyline", "pts": [P(487006, 4420080), P(487010, 4420080), P(487010, 4420090)]}
cases.append({
    "name": "Genişlik, Kır: iki parça kenarların genişliğini kesildiği yerde alır (0–2 m kenarın 4. metresi 0,8; 6. metresi 1,2)",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "break", "changes": [{"kind": "update", "uid": uid(1), "geometry": piece_a}, {"kind": "add", "from": uid(1), "geometry": piece_b}]},
         "result": done(changed=[uid(1)], created=[uid(3)]),
         "expect": {"ids": W_IDS + [3], "entities": {
             "1": w_updated(1, piece_a, plain(carried(piece_a["pts"], False, [WE(1)]))),
             "3": {**piece_b, "id": 3, "layerId": "yapi", "attrs": {}, "widths": plain(carried(piece_b["pts"], False, [WE(1)]))},
         }, "revision": "changed"}},
    ],
})

copy_ = {"kind": "polyline", "pts": [P(487000, 4420081), P(487009, 4420081), P(487009, 4420090)]}
cases.append({
    "name": "Genişlik, Ötele: kopyanın her kenarı kaynaktaki karşılığının genişliğini alır",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "offset", "changes": [{"kind": "add", "from": uid(1), "geometry": copy_}]}, "result": done(created=[uid(3)]),
         "expect": {"ids": W_IDS + [3], "entities": {"3": {**copy_, "id": 3, "layerId": "yapi", "attrs": {}, "widths": plain(carried(copy_["pts"], False, [WE(1)], same=WE(1), offset=True))}}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Genişlik, Patlat: çizgilerin genişliği olmaz; korunamadığı söylenir (widths_lost)",
    "setup": W_SETUP,
    "steps": [
        {"op": "captureUid", "id": 1, "as": "genis"},
        {"op": "execute", "input": {"operation": "explode", "changes": [{"kind": "remove", "uid": uid(1)}, {"kind": "add", "from": uid(1), "geometry": line(487000, 4420080, 487010, 4420080)}, {"kind": "add", "from": uid(1), "geometry": line(487010, 4420080, 487010, 4420090)}]},
         "result": {**done(created=[uid(3), uid(4)], removed=["$uid:genis"]), "warnings": [{"code": "widths_lost", "message": "1 çoklu çizginin genişliği bu işlemde korunmadı.", "path": "changes"}]},
         "expect": {"ids": [2, 3, 4], "entities": {"3": {**line(487000, 4420080, 487010, 4420080), "id": 3, "layerId": "yapi", "attrs": {}}}, "revision": "changed"}},
    ],
})

opened = {"kind": "polyline", "pts": [P(487022, 4420080), P(487024, 4420080), P(487024, 4420084), P(487020, 4420084), P(487020, 4420080), P(487021, 4420080)]}
cases.append({
    "name": "Kapalı, Buda: budanan kapalı çizgi açılır (geometri açık yazar); kenarları genişliklerini yerinde alır",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "trim", "changes": [{"kind": "update", "uid": uid(2), "geometry": opened}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": w_updated(2, opened, plain(carried(opened["pts"], False, [WE(2)])))}, "revision": "changed"}},
    ],
})

square_moved = {"kind": "polyline", "pts": [P(487020, 4420080), P(487025, 4420080), P(487024, 4420084), P(487020, 4420084)], "closed": True}
cases.append({
    "name": "Kapalı, tutamaç: kapalı çizgi kapalı yazılır; kapanan kenar da genişliğini korur",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "grip", "changes": [{"kind": "update", "uid": uid(2), "geometry": square_moved}]}, "result": done(changed=[uid(2)]),
         "expect": {"entities": {"2": w_updated(2, square_moved, plain(carried(square_moved["pts"], True, [WE(2)], same=WE(2))))}, "revision": "changed"}},
    ],
})

W_PATH1 = {"kind": "polyline", "pts": W_PATH}
cases.append({
    "name": "Genişlik, Öznitelikler: yazılan genişlik olduğu gibi; hepsi sıfır genişlik yok demektir",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**W_PATH1, "widths": [[0.3, 0.3], [0.3, 0.3], [0, 0]]}}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": w_updated(1, W_PATH1, [[0.3, 0.3], [0.3, 0.3], [0, 0]])}, "revision": "changed"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**W_PATH1, "widths": [[0, 0], [0, 0], [0, 0]]}}]}, "result": done(changed=[uid(1)]),
         "expect": {"entities": {"1": w_updated(1, W_PATH1, None)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Kapalı ve genişlik, reddedilen: kapalı ya da genişlikli çizgi tek parçalı; genişlik köşe başına bir çift (invalid_polyline)",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(2), "geometry": {"kind": "polyline", "pts": W_ENTITIES[1]["pts"], "closed": True, "parts": [{"pts": [P(487030, 4420080), P(487031, 4420080)]}]}}]},
         "result": failed("invalid_polyline", "Kapalı ya da genişlikli çoklu çizgi tek parçalıdır. Önce Parçalara ayır ile parçalarına ayırın.", "changes[0].geometry.closed"),
         "expect": {"ids": W_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**W_PATH1, "widths": [[1, 1], [0, 0]]}}]},
         "result": failed("invalid_polyline", "Genişlik sayısı (2) köşe sayısından (3) farklı. Her köşeden çıkan kenara bir başlangıç ve bir bitiş genişliği verin.", "changes[0].geometry.widths"),
         "expect": {"ids": W_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**W_PATH1, "widths": [[1, 1], [1, 1], [1, 1]]}}]},
         "result": failed("invalid_polyline", "Açık çoklu çizginin son köşesinden kenar çıkmaz: son genişlik [0, 0] olmalı.", "changes[0].geometry.widths"),
         "expect": {"ids": W_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {**W_PATH1, "widths": [[1, -1], [0, 0], [0, 0]]}}]},
         "result": failed("invalid_polyline", "1. kenarın genişliği geçersiz: genişlik sonlu ve sıfır ya da daha büyük olmalı.", "changes[0].geometry.widths"),
         "expect": {"ids": W_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
    ],
})

cases.append({
    "name": "NURBS eğrisi, reddedilen: eğri tanımlamayan sayılar (invalid_nurbs), çizimin durumundan önce",
    "setup": W_SETUP,
    "steps": [
        {"op": "execute", "input": {"operation": "properties", "changes": [{"kind": "update", "uid": uid(1), "geometry": {"kind": "nurbs", "degree": 1, "ctrl": W_PATH, "knots": [0, 0, 1, 2, 2], "weights": [1, -1, 1]}}]},
         "result": failed("invalid_nurbs", "Ağırlıklar sonlu ve sıfırdan büyük olmalı.", "changes[0].geometry"),
         "expect": {"ids": W_IDS, "canUndo": False, "dirty": False, "revision": "same"}},
    ],
})

# ADR 0842: explicit ellipse-axis intent is only a grip operation, before any write.
cases.append({
    "name": "Elips eksen isteği başka işlem adıyla çalışmaz; doğrulama, plan ve yazma aynı reddi verir",
    "steps": [
        {"op": op, "input": {"operation": "properties", "changes": [
            {"kind": "ellipseAxis", "uid": uid(1), "index": 0, "at": {"x": 487004, "y": 4420000}}
        ]}, "result": failed("edit_not_applicable", "Elips eksen tutamacı yalnız grip düzenlemesinde kullanılır.", "changes[0]"),
         "expect": {"ids": list(range(1, 9)), "canUndo": False, "dirty": False, "revision": "same"}}
        for op in ["validate", "plan", "execute"]
    ],
})

write(
    "cad.entities.edit",
    "Nesneleri düzenle: doğrulama, plan, yazma, geri alma",
    "ADR 0047. Denetim sırası: en az bir değişiklik; her değişikliğin kimliğinin yazımı (add'de from); her geometrinin nokta sayısı, yazının boş olmayan metni, sonlu sayıları, ölçünün kuralları (ADR 0147: kot yalnız eğimde, koordinatın ekseni 0 ya da 90, sonra çekirdeğin çizebildiği ölçü; invalid_dimension) ve yarıçapı; beklenen sürümün yazımı, sonra çizimin sürümü; her kimliğin çizimde olması; bir nesnenin tek değişiklikle değişmesi; hiçbir nesnenin kilitli katmanda olmaması (düzenleme bütün yazılır ya da hiç). update yalnız geometriyi değiştirir; replace nesneyi yerinde ve kimliğiyle başka bir nesne yapar, katmanı ve rengi kalır, öznitelikleri ve etiketi keepData ile kalır, simgesi gelmez; add bir nesneden yeni nesne yapar, onun katmanını ve rengini alır. Adım işlemin adıdır: Ötele, Buda, Uzat, Köşe yuvarla, Pah, Kır, Birleştir, Patlat, Uzat-kısalt, Köşe ekle, Köşe sil, Esnet; Öznitelikler'in (properties) adımı Değiştir; alan araçlarınınki Alan birleştir, Alan kesiştir, Alan çıkar, Alan böl, Alana çevir, Çizgiye çevir, Parçaları birleştir, Parçalara ayır; ADR 0140'ın araçlarınınki Parçala, Yönü çevir, Sadeleştir, Çizimi temizle (Tüm köşeleri yuvarla ve Tüm köşelere pah Köşe yuvarla ve Pah'tır). Kapalı alanın halkası (dış halka ya da delik) en az 3 köşelidir; iki kenarından biri yaysa (yay değeri 0 değil; verilmeyen 0 sayılır) 2 köşeli olabilir. Taramanın halkası en az 3 köşelidir. add'e verilen katman, renk, kalınlık, öznitelik ve etiket yeni nesnenin kendisinindir; katmanı çizimde olmalı, grup ve kilitli olmamalı; kalınlığı 0 ile 100 mm arasındadır; yerleştirmenin bloğu çizimin olmalı (unknown_block), ölçeği sıfırdan büyük (invalid_scale), aynalama yalnız true yazılır (ADR 0144). Kurulumdaki en büyük kimlik 8; yeni nesneler 9'dan başlar; properties ve blok durumlarının kendi kurulumu vardır. $uidOf:N, N yuvasındaki nesnenin kalıcı kimliğidir.",
    cases,
)
print(f"{len(cases)} cases" + (" match" if "--check" in sys.argv[1:] else " written"))
