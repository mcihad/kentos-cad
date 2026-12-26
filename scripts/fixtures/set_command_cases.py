"""The shared cases of the product command cad.entities.set: the layer, colour,
symbol, attributes and label of objects (Öznitelikler, Sembol ver, Sembolü kaldır).

    python3 scripts/fixtures/set_command_cases.py           # writes the file
    python3 scripts/fixtures/set_command_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.entities.set.json. The checks, their order,
codes, paths and messages are written here by hand from the contract
(crates/shared/contracts/src/cad_properties.rs), and so is what an object
becomes (`after` below: the contract's rule, not an implementation's output).

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import json
import sys

style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, visible=True, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": visible, "locked": locked, "expanded": True, "style": style, "children": []}


def group(i, name, children, visible=True, locked=False):
    return {"id": i, "name": name, "type": "group", "visible": visible, "locked": locked, "expanded": True, "style": style, "children": children}


def P(x, y):
    return {"x": x, "y": y}


ENTITIES = [
    {"kind": "line", "id": 1, "layerId": "yapi", "color": "#E5484D", "attrs": {"Tür": "Duvar"}, "label": "D1", "symbol": "cit", "a": P(487000, 4420000), "b": P(487020, 4420000)},
    {"kind": "polygon", "id": 2, "layerId": "yapi", "attrs": {"Ada": "101", "Parsel": "7"}, "label": "7", "pts": [P(487030, 4420000), P(487050, 4420000), P(487050, 4420020), P(487030, 4420020)]},
    {"kind": "point", "id": 3, "layerId": "yapi", "attrs": {}, "p": P(487060, 4420000)},
    {"kind": "line", "id": 4, "layerId": "yol", "attrs": {}, "a": P(487000, 4420030), "b": P(487020, 4420030)},
    {"kind": "line", "id": 5, "layerId": "kilitli", "attrs": {}, "a": P(487000, 4420035), "b": P(487010, 4420035)},
    {"kind": "line", "id": 6, "layerId": "eski", "attrs": {}, "a": P(487000, 4420040), "b": P(487010, 4420040)},
    {"kind": "line", "id": 7, "layerId": "gizli", "attrs": {}, "a": P(487000, 4420045), "b": P(487010, 4420045)},
    {"kind": "circle", "id": 8, "layerId": "su", "color": "#3E63DD", "attrs": {}, "c": P(487070, 4420010), "r": 3},
]
BY_ID = {e["id"]: e for e in ENTITIES}
IDS = [e["id"] for e in ENTITIES]

SETUP = {
    "format": "kentos.document",
    "version": 1,
    "name": "Ürün komutu",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad", "plotScale": 1000, "workspace": "cad", "drawingFont": "barlow"},
    "origin": {"x": 487000, "y": 4420000},
    "layers": [
        layer("yapi", "Yapı"),
        layer("yol", "Yol"),
        layer("kilitli", "Kilitli katman", locked=True),
        layer("gizli", "Gizli katman", visible=False),
        group("altyapi", "Altyapı", [layer("su", "Su")]),
        group("arsiv", "Arşiv", [layer("eski", "Eski")], locked=True),
        group("sakli", "Saklı grup", [layer("icerde", "İçerideki")], visible=False),
    ],
    "activeLayer": "yapi",
    "entities": ENTITIES,
    "styles": {"items": [], "categories": []},
}

# ── What an object becomes (the contract) ──────────────────────────────

ABSENT = object()


def E(i):
    return json.loads(json.dumps(BY_ID[i]))


def after(i, layerId=ABSENT, color=ABSENT, symbol=ABSENT, attrs=None, label=ABSENT):
    """The object with the properties given: a layer moves it; a colour, a symbol
    or a label replaces its own, None takes it away; an attribute is set by its
    name, None removes it, the others stay. Nothing else of it changes."""
    e = E(i)
    if layerId is not ABSENT:
        e["layerId"] = layerId
    for key, value in (("color", color), ("symbol", symbol), ("label", label)):
        if value is ABSENT:
            continue
        if value is None:
            e.pop(key, None)
        else:
            e[key] = value
    for key, value in (attrs or {}).items():
        if value is None:
            e["attrs"].pop(key, None)
        else:
            e["attrs"][key] = value
    return e


def planned(e):
    """An object as the plan shows it: as it would be written, with its slot."""
    return e


def uid(i):
    return f"$uidOf:{i}"


def uids(*slots):
    return [uid(i) for i in slots]


def done(slots, warnings=()):
    return {"status": "completed", "output": {"changed": uids(*slots), "ids": list(slots), "revision": "$current"}, "warnings": list(warnings)}


def failed(code, message, path=None):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


def hidden(name):
    return {"code": "layer_hidden", "message": f"“{name}” katmanı gizli; taşınan nesneler görünmeyecek.", "path": "layerId"}


def locked_object(name, i):
    return failed("layer_locked", f"“{name}” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.", f"uids[{i}]")


def locked_skipped(n):
    """The warning of the objects left out for their locked layer (docs/adr/0278)."""
    return {"code": "layer_locked", "message": f"{n} nesne kilitli katmanda olduğu için atlandı. Değiştirmek için katmanın kilidini Katmanlar panelinden açın.", "path": "uids"}


def locked_target(name):
    return failed("layer_locked", f"“{name}” katmanı kilitli; nesneler ona taşınamaz. Kilidi Katmanlar panelinden açın ya da başka bir katman seçin.", "layerId")


def layer_not_found(i):
    return failed("layer_not_found", f"“{i}” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId")


NOTHING = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
NO_ENTITIES = "Özellikleri değişecek nesne verilmedi. En az bir nesnenin kalıcı kimliğini verin."
NOTHING_TO_SET = "Değişecek özellik verilmedi. Katman, renk, kalınlık, sembol, öznitelik ya da etiket verin."
INVALID_ATTRIBUTE = "Öznitelik adı boş olamaz; yalnız boşluktan oluşan ad da boştur. Özniteliğe bir ad verin."
UID_MESSAGE = "“{}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın."
MISSING = "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f"
MISSING_MESSAGE = f"“{MISSING}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin."
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
GREEN = "#30A46C"
RED = "#E5484D"


def conflict():
    return {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT, "path": "expectedRevision", "revision": "$current"}}


# Bağı kopar (docs/adr/0175 §4): a text that writes an object's label (9; its object is not in this drawing: Bağı kopar
# does not look at it) and a text of its own (10).
LINKED_TO = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4003"
L_ENTITIES = ENTITIES + [
    {"kind": "text", "id": 9, "layerId": "yapi", "attrs": {}, "p": P(487040, 4420010), "text": "7", "height": 2.6458333333333335, "rotation": 0,
     "align": "middleCenter", "labelOf": LINKED_TO, "labelScale": 1000},
    {"kind": "text", "id": 10, "layerId": "yapi", "attrs": {}, "p": P(487000, 4420010), "text": "Not", "height": 2.5, "rotation": 0},
]
L_SETUP = {**SETUP, "entities": L_ENTITIES}
L_IDS = [e["id"] for e in L_ENTITIES]


def L(i):
    return json.loads(json.dumps(next(e for e in L_ENTITIES if e["id"] == i)))


def unlinked(i):
    """The linked text without its link: its object and scale gone, nothing else of it changed."""
    e = L(i)
    e.pop("labelOf")
    e.pop("labelScale")
    return e


cases = []

# ── Writing ────────────────────────────────────────────────────────────

cases.append({
    "name": "Katman değiştir: nesneler başka katmana taşınır; yuvası, kalıcı kimliği ve öbür alanları kalır; tek adımda geri alınır, yinelenir",
    "steps": [
        {"op": "captureUid", "id": 1, "as": "duvar"},
        {"op": "captureUid", "id": 2, "as": "parsel"},
        {"op": "execute", "input": {"uids": uids(1, 2), "layerId": "yol", "operation": "layer"}, "result": done([1, 2]),
         "expect": {"ids": IDS, "entities": {"1": after(1, layerId="yol"), "2": after(2, layerId="yol")}, "uids": {"1": "duvar", "2": "parsel"}, "canUndo": True, "canRedo": False, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": "Katman değiştir", "note": "Öznitelikler'in Katman ▾ satırının adımı.", "expect": {"entities": {"1": E(1), "2": E(2)}, "canUndo": False, "canRedo": True}},
        {"op": "redo", "returns": "Katman değiştir", "expect": {"entities": {"1": after(1, layerId="yol"), "2": after(2, layerId="yol")}, "uids": {"1": "duvar", "2": "parsel"}}},
    ],
})

cases.append({
    "name": "zaten o katmandaki nesne değişmez ve çıktıda yoktur",
    "steps": [
        {"op": "execute", "input": {"uids": uids(4, 3), "layerId": "yol", "operation": "layer"}, "result": done([3]),
         "expect": {"entities": {"3": after(3, layerId="yol"), "4": E(4)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "grubun içindeki katmana da taşınır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "su", "operation": "layer"}, "result": done([3]),
         "expect": {"entities": {"3": after(3, layerId="su")}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "gizli katmana uyarıyla taşınır; gizli grubun katmanına da, uyarı katmanın adını verir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "gizli", "operation": "layer"}, "result": done([3], [hidden("Gizli katman")]),
         "expect": {"entities": {"3": after(3, layerId="gizli")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(3, 1), "layerId": "icerde", "operation": "layer"}, "result": done([3, 1], [hidden("İçerideki")]),
         "expect": {"entities": {"3": after(3, layerId="icerde"), "1": after(1, layerId="icerde")}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "gizli katmana taşınan olmazsa uyarı da yoktur: gizli katmandaki nesne yerinde kalır, hiçbir şey yazılmaz",
    "steps": [
        {"op": "execute", "input": {"uids": uids(7), "layerId": "gizli", "operation": "layer"}, "result": done([]), "expect": NOTHING},
    ],
})

cases.append({
    "name": "Renk değiştir: renk verilir; null nesneyi katmanının rengine döndürür; her yazma kendi adımıdır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 3), "color": GREEN, "operation": "color"}, "result": done([2, 3]),
         "expect": {"entities": {"2": after(2, color=GREEN), "3": after(3, color=GREEN)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1), "color": None, "operation": "color"}, "result": done([1]),
         "expect": {"entities": {"1": after(1, color=None)}, "revision": "changed"}},
        {"op": "undo", "returns": "Renk değiştir", "expect": {"entities": {"1": E(1)}}},
        {"op": "undo", "returns": "Renk değiştir", "expect": {"entities": {"2": E(2), "3": E(3)}, "canUndo": False}},
    ],
})


def weighted(i, weight):
    """The object with its own line weight (docs/adr/0139), written after its other fields."""
    e = E(i)
    e["lineWeight"] = weight
    return e


WEIGHT = "Çizgi kalınlığı 0 ile 100 mm arasında bir sayı olmalı (0 en ince çizgidir). Bir kalınlık ya da “Katmana göre” seçin."

cases.append({
    "name": "Kalınlık değiştir: nesnenin kendi kalınlığı verilir (ADR 0139); aynısı değişiklik değildir; null nesneyi katmanının kalınlığına döndürür; her yazma kendi adımıdır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 3), "lineWeight": 0.35, "operation": "lineWeight"}, "result": done([2, 3]),
         "expect": {"entities": {"2": weighted(2, 0.35), "3": weighted(3, 0.35)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "lineWeight": 0.35, "operation": "lineWeight"}, "result": done([]), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(3), "lineWeight": None, "operation": "lineWeight"}, "result": done([3]),
         "expect": {"entities": {"3": E(3)}, "revision": "changed"}},
        {"op": "undo", "returns": "Kalınlık değiştir", "note": "Öznitelikler'in Kalınlık ▾ satırının adımı.", "expect": {"entities": {"3": weighted(3, 0.35)}}},
        {"op": "undo", "returns": "Kalınlık değiştir", "expect": {"entities": {"2": E(2), "3": E(3)}, "canUndo": False}},
    ],
})

DEFAULT_WEIGHT = 0.25


def by_default(i):
    """The object with the drawing's default line weight (docs/adr/9507 §5): the weight it draws with and the mark."""
    e = weighted(i, DEFAULT_WEIGHT)
    e["lineWeightDefault"] = True
    return e


cases.append({
    "name": "Kalınlık Varsayılan (ADR 9507 §5): nesne varsayılan kalınlığı kendi kalınlığı olarak alır, sıfırdan ve açıkça yazılan 0,25'ten ayrıdır; verilen kalınlık işareti kaldırır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 3), "lineWeightDefault": True, "operation": "lineWeight"}, "result": done([2, 3]),
         "expect": {"entities": {"2": by_default(2), "3": by_default(3)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "lineWeightDefault": True, "operation": "lineWeight"}, "result": done([]), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(2), "lineWeight": 0.25, "operation": "lineWeight"}, "result": done([2]),
         "expect": {"entities": {"2": weighted(2, 0.25)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(3), "lineWeight": 0, "operation": "lineWeight"}, "result": done([3]),
         "expect": {"entities": {"3": weighted(3, 0)}, "revision": "changed"}},
        {"op": "undo", "returns": "Kalınlık değiştir", "expect": {"entities": {"3": by_default(3)}}},
        {"op": "undo", "returns": "Kalınlık değiştir", "expect": {"entities": {"2": by_default(2)}}},
        {"op": "undo", "returns": "Kalınlık değiştir", "expect": {"entities": {"2": E(2), "3": E(3)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Renk numarası ve blok rengi (ADR 9507 §6): numara numara olarak saklanır, aynı rengin onaltılığı ayrı bir renktir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2), "color": "aci:3", "operation": "color"}, "result": done([2]),
         "expect": {"entities": {"2": after(2, color="aci:3")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "color": "#00FF00", "operation": "color"}, "result": done([2]),
         "expect": {"entities": {"2": after(2, color="#00FF00")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "color": "byBlock", "operation": "color"}, "result": done([2]),
         "expect": {"entities": {"2": after(2, color="byBlock")}, "revision": "changed"}},
        {"op": "undo", "returns": "Renk değiştir", "expect": {"entities": {"2": after(2, color="#00FF00")}}},
    ],
})

cases.append({
    "name": "kalınlık 0 ile 100 mm arasında bir sayı olmalı; NaN da değildir: invalid_line_weight (yolu lineWeight); hiçbir şey yazılmaz",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "lineWeight": 100.5, "operation": "lineWeight"}, "result": failed("invalid_line_weight", WEIGHT, "lineWeight"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "lineWeight": -0.25, "operation": "lineWeight"}, "result": failed("invalid_line_weight", WEIGHT, "lineWeight"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "lineWeight": 0.35, "operation": "lineWeight"}, "nonFinite": {"lineWeight": "NaN"}, "result": failed("invalid_line_weight", WEIGHT, "lineWeight"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "Sembol ata ve Sembolü kaldır: sembol verilir, null katman stiline döndürür; kimliği kitaplıkta aranmaz",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 3), "symbol": "agac", "operation": "symbol"}, "result": done([2, 3]),
         "expect": {"entities": {"2": after(2, symbol="agac"), "3": after(3, symbol="agac")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1), "symbol": None, "operation": "symbol"}, "result": done([1]),
         "expect": {"entities": {"1": after(1, symbol=None)}, "revision": "changed"}},
        {"op": "undo", "returns": "Sembolü kaldır", "expect": {"entities": {"1": E(1)}}},
        {"op": "undo", "returns": "Sembol ata", "expect": {"entities": {"2": E(2), "3": E(3)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Değiştir (öznitelik): değer değişir, yeni ad eklenir, null adı siler; olmayan adı silmek değişiklik değildir; adı geçmeyenler kalır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "attrs": {"Tür": "Çit", "Yükseklik": "2", "Yok": None}, "operation": "attributes"}, "result": done([1]),
         "expect": {"entities": {"1": after(1, attrs={"Tür": "Çit", "Yükseklik": "2"})}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "note": "Öznitelikler'in öznitelik satırları komuttan önce de böyle yazıyordu.", "expect": {"entities": {"1": E(1)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "öznitelik ve onu gösteren etiket birlikte (Parsel): tek adım, adı “Değiştir”",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2), "attrs": {"Parsel": "8"}, "label": "8", "operation": "attributes"}, "result": done([2]),
         "expect": {"entities": {"2": after(2, attrs={"Parsel": "8"}, label="8")}, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"2": E(2)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "öznitelik silmek: yalnız o adı taşıyan nesne değişir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 3), "attrs": {"Ada": None}, "operation": "attributes"}, "result": done([2]),
         "expect": {"entities": {"2": after(2, attrs={"Ada": None}), "3": E(3)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Etiket değiştir: etiket verilir; null kaldırır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "label": "N1", "operation": "label"}, "result": done([3]),
         "expect": {"entities": {"3": after(3, label="N1")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1), "label": None, "operation": "label"}, "result": done([1]),
         "expect": {"entities": {"1": after(1, label=None)}, "revision": "changed"}},
        {"op": "undo", "returns": "Etiket değiştir"},
        {"op": "undo", "returns": "Etiket değiştir", "expect": {"entities": {"1": E(1), "3": E(3)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "birden çok özellik tek adımda; adım işlemin adıdır, işlem neyin değişeceğini sınırlamaz",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "yol", "color": RED, "symbol": "agac", "attrs": {"Ad": "N1"}, "label": "N1", "operation": "layer"}, "result": done([3]),
         "expect": {"entities": {"3": after(3, layerId="yol", color=RED, symbol="agac", attrs={"Ad": "N1"}, label="N1")}, "revision": "changed"}},
        {"op": "undo", "returns": "Katman değiştir", "expect": {"entities": {"3": E(3)}, "canUndo": False}},
    ],
})

def templated(i):
    """The object as Şablonu uygula leaves it in the case below: its layer, look, attribute and label the template's."""
    e = after(i, layerId="yol", color=RED, symbol="agac", attrs={"Tür": "Yol"}, label="Y")
    e["lineWeight"] = 0.35
    return e


cases.append({
    "name": "Şablonu uygula: katman, renk, kalınlık, sembol, öznitelik ve etiket tek adımda “Şablonu uygula” (ADR 0176 §6)",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 3), "layerId": "yol", "color": RED, "lineWeight": 0.35, "symbol": "agac", "attrs": {"Tür": "Yol"}, "label": "Y", "operation": "template"},
         "result": done([2, 3]),
         "expect": {"entities": {"2": templated(2), "3": templated(3)}, "revision": "changed"}},
        {"op": "undo", "returns": "Şablonu uygula", "expect": {"entities": {"2": E(2), "3": E(3)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "aynı kimlik iki kez verilirse nesne bir kez değişir, çıktıda bir kez geçer",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3, 3), "color": RED, "operation": "color"}, "result": done([3]),
         "expect": {"entities": {"3": after(3, color=RED)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "gizli katmandaki nesnenin özellikleri de değişir; uyarı yok",
    "steps": [
        {"op": "execute", "input": {"uids": uids(7), "color": RED, "operation": "color"}, "result": done([7]),
         "expect": {"entities": {"7": after(7, color=RED)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "hiçbir nesne değişmezse hiçbir şey yazılmaz: aynı katman, renk, sembol, öznitelik ve etiket; olmayanı kaldırmak da değişiklik değildir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "layerId": "yapi", "operation": "layer"}, "result": done([]), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(8), "color": "#3E63DD", "operation": "color"}, "result": done([]), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(2, 3), "color": None, "operation": "color"}, "result": done([]), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "symbol": "cit", "operation": "symbol"}, "result": done([]), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(3), "symbol": None, "operation": "symbol"}, "result": done([]), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "attrs": {"Tür": "Duvar", "Yok": None}, "operation": "attributes"}, "result": done([]), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(2), "label": "7", "operation": "label"}, "result": done([]), "expect": NOTHING},
    ],
})

# ── Refusals, in the contract's order ──────────────────────────────────

cases.append({
    "name": "nesne verilmedi: no_entities; her şeyden önce",
    "steps": [
        {"op": "execute", "input": {"uids": [], "color": RED, "operation": "color"}, "result": failed("no_entities", NO_ENTITIES, "uids"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": [], "operation": "layer", "layerId": "kilitli"}, "result": failed("no_entities", NO_ENTITIES, "uids"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "kimlik küçük harfli, tireli bir UUID yazısıdır; ilk bozuk kimlik söylenir",
    "steps": [
        {"op": "execute", "input": {"uids": [uid(1), "12"], "color": RED, "operation": "color"}, "result": failed("invalid_uid", UID_MESSAGE.format("12"), "uids[1]"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": [MISSING.upper()], "color": RED, "operation": "color"}, "result": failed("invalid_uid", UID_MESSAGE.format(MISSING.upper()), "uids[0]"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "değişecek özellik verilmedi: nothing_to_set (yolu yok); boş öznitelik tablosu da bir şey vermez",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "operation": "color"}, "result": failed("nothing_to_set", NOTHING_TO_SET), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "attrs": {}, "operation": "attributes"}, "result": failed("nothing_to_set", NOTHING_TO_SET), "expect": NOTHING},
    ],
})

cases.append({
    "name": "öznitelik adı boş olamaz: invalid_attribute; yalnız boşluk da boştur (Unicode White_Space)",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "attrs": {"": "x"}, "operation": "attributes"}, "result": failed("invalid_attribute", INVALID_ATTRIBUTE, "attrs"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "attrs": {"Ad": "y", " \t 　": "x"}, "operation": "attributes"}, "result": failed("invalid_attribute", INVALID_ATTRIBUTE, "attrs"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "attrs": {"\u0085": None}, "operation": "attributes"}, "result": failed("invalid_attribute", INVALID_ATTRIBUTE, "attrs"),
         "note": "U+0085 de boşluktur (JavaScript'in trim'i onu almaz; komut Unicode'unkini kullanır).", "expect": NOTHING},
    ],
})

cases.append({
    "name": "girdinin hatası çizimin durumundan önce gelir: öznitelik adı ve verilmeyen özellik, sürümden, nesneden ve katmandan önce denetlenir",
    "steps": [
        {"op": "execute", "input": {"uids": [MISSING], "layerId": "yok", "attrs": {"": "x"}, "operation": "attributes", "expectedRevision": "999"},
         "result": failed("invalid_attribute", INVALID_ATTRIBUTE, "attrs"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": [MISSING], "operation": "label", "expectedRevision": "999"}, "result": failed("nothing_to_set", NOTHING_TO_SET), "expect": NOTHING},
    ],
})

cases.append({
    "name": "beklenen sürüm ondalık bir tamsayı yazısıdır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "color": RED, "operation": "color", "expectedRevision": "07"},
         "result": failed("invalid_revision", "Beklenen sürüm “07” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "çizim beklenen sürümde değilse hiçbir şey yazılmaz: conflict; çakışma nesneden, katmandan ve kilitten önce",
    "steps": [
        {"op": "captureRevision", "as": "r0"},
        {"op": "execute", "input": {"uids": uids(3), "color": RED, "operation": "color"}, "result": done([3])},
        {"op": "execute", "input": {"uids": uids(1), "color": GREEN, "operation": "color", "expectedRevision": "$r0"}, "result": conflict(),
         "expect": {"entities": {"1": E(1)}, "revision": "same"}},
        {"op": "execute", "input": {"uids": [uid(5), MISSING], "layerId": "yok", "operation": "layer", "expectedRevision": "$r0"}, "result": conflict(), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(1), "color": GREEN, "operation": "color", "expectedRevision": "$current"}, "result": done([1]),
         "note": "Şimdiki sürümle hazırlanan girdi yazılır.", "expect": {"entities": {"1": after(1, color=GREEN)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "çizimde olmayan kimlik: entity_not_found; hiçbir şey yazılmaz",
    "steps": [
        {"op": "execute", "input": {"uids": [uid(1), MISSING], "color": GREEN, "operation": "color"}, "result": failed("entity_not_found", MISSING_MESSAGE, "uids[1]"),
         "expect": {**NOTHING, "entities": {"1": E(1)}}},
    ],
})

cases.append({
    "name": "bilinmeyen katman: layer_not_found; ad kimlik değildir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "Yol", "operation": "layer"}, "result": layer_not_found("Yol"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(3), "layerId": "", "operation": "layer"}, "result": layer_not_found(""), "expect": NOTHING},
    ],
})

cases.append({
    "name": "grup katman değildir: not_a_layer",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "altyapi", "operation": "layer"},
         "result": failed("not_a_layer", "“Altyapı” bir katman grubu; nesneler yalnız bir katmana taşınır. Grubun içinden bir katman seçin.", "layerId"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "kilitli katmandaki nesne değişmez: öbürleri yazılır, kilitliler sayıyla uyarılır (ADR 0278); hepsi kilitliyse layer_locked; kilitli grubun katmanı da kilitlidir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1, 5), "color": GREEN, "operation": "color"}, "result": done([1], [locked_skipped(1)]),
         "expect": {"entities": {"1": after(1, color=GREEN), "5": E(5)}, "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(6), "label": "E1", "operation": "label"}, "result": locked_object("Eski", 0),
         "expect": {"entities": {"6": E(6)}, "revision": "same"}},
    ],
})

cases.append({
    "name": "kilitli katmana nesne taşınmaz: layer_locked; kilitli grubun katmanına da",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "kilitli", "operation": "layer"}, "result": locked_target("Kilitli katman"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1, 3), "layerId": "eski", "operation": "layer"}, "result": locked_target("Eski"), "expect": NOTHING},
    ],
})

cases.append({
    "name": "katman sırası: hedefin varlığı nesnenin kilidinden, nesnenin kilidi hedefin kilidinden önce",
    "steps": [
        {"op": "execute", "input": {"uids": uids(5), "layerId": "yok", "operation": "layer"}, "result": layer_not_found("yok"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(6), "layerId": "kilitli", "operation": "layer"}, "result": locked_object("Eski", 0), "expect": NOTHING},
    ],
})

cases.append({
    "name": "doğrulama hiçbir şey yazmaz; plan değişecek nesneleri yuvalarıyla gösterir; yazma planın sürümüyle planı yazar; uyarı üç kipte de",
    "steps": [
        {"op": "validate", "input": {"uids": uids(3, 4), "layerId": "gizli", "operation": "layer"},
         "result": {"status": "completed", "output": None, "warnings": [hidden("Gizli katman")]}, "expect": NOTHING},
        {"op": "plan", "input": {"uids": uids(3, 4), "layerId": "gizli", "operation": "layer"},
         "result": {"status": "completed", "output": {"changed": [planned(after(3, layerId="gizli")), planned(after(4, layerId="gizli"))], "revision": "$current"}, "warnings": [hidden("Gizli katman")]},
         "expect": NOTHING},
        {"op": "captureRevision", "as": "plan"},
        {"op": "execute", "input": {"uids": uids(3, 4), "layerId": "gizli", "operation": "layer", "expectedRevision": "$plan"}, "result": done([3, 4], [hidden("Gizli katman")]),
         "expect": {"entities": {"3": after(3, layerId="gizli"), "4": after(4, layerId="gizli")}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "değişmeyecek nesnenin planı boştur; doğrulama ve plan geçmişe dokunmaz",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "label": "N1", "operation": "label"}, "result": done([3])},
        {"op": "undo", "returns": "Etiket değiştir", "expect": {"canUndo": False, "canRedo": True}},
        {"op": "validate", "input": {"uids": uids(4), "layerId": "yol", "operation": "layer"}, "result": {"status": "completed", "output": None, "warnings": []}},
        {"op": "plan", "input": {"uids": uids(4), "layerId": "yol", "operation": "layer"}, "result": {"status": "completed", "output": {"changed": [], "revision": "$current"}, "warnings": []},
         "expect": {"canUndo": False, "canRedo": True, "revision": "same"}},
        {"op": "redo", "returns": "Etiket değiştir", "expect": {"entities": {"3": after(3, label="N1")}}},
    ],
})

# White space other than the plain space, escaped so a reader sees it.
INVISIBLE = "\u0085                 　﻿"


def compact(v):
    text = json.dumps(v, ensure_ascii=False, separators=(", ", ": "))
    return "".join(f"\\u{ord(c):04x}" if c in INVISIBLE else c for c in text)


def write(command, title, note, cases):
    fixture = {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1, "title": title, "note": note, "setup": SETUP, "cases": cases}
    out = ["{"]
    for key in ["format", "version", "command", "commandVersion", "title", "note"]:
        out.append(f'  "{key}": {compact(fixture[key])},')
    s = fixture["setup"]
    out.append('  "setup": {')
    for key in ["format", "version", "name", "settings", "origin"]:
        out.append(f'    "{key}": {compact(s[key])},')
    out.append('    "layers": [')
    out.append(",\n".join(f"      {compact(item)}" for item in s["layers"]))
    out.append("    ],")
    out.append(f'    "activeLayer": {compact(s["activeLayer"])},')
    out.append('    "entities": [')
    out.append(",\n".join(f"      {compact(e)}" for e in s["entities"]))
    out.append("    ],")
    out.append(f'    "styles": {compact(s["styles"])}')
    out.append("  },")
    out.append('  "cases": [')
    blocks = []
    for c in cases:
        lines = ["    {", f'      "name": {compact(c["name"])},']
        if "note" in c:
            lines.append(f'      "note": {compact(c["note"])},')
        if "setup" in c:
            lines.append(f'      "setup": {compact(c["setup"])},')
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


cases.append({
    "name": "Bağı kopar: bağlı yazının nesnesi ve ölçeği kalkar, yazı yerinde ve olduğu gibi kalır; bağsız yazı ve öbür nesneler değişmez, çıktıda yoktur; adım “Bağı kopar”",
    "note": "ADR 0175 §4. 9 bir nesnenin etiketini yazan yazı (nesnesi bu çizimde yok; Bağı kopar nesneye bakmaz), 10 bağsız yazı.",
    "setup": L_SETUP,
    "steps": [
        {"op": "plan", "input": {"uids": uids(9, 10, 1), "unlink": True, "operation": "unlink"},
         "result": {"status": "completed", "output": {"changed": [planned(unlinked(9))], "revision": "$current"}, "warnings": []},
         "expect": {"ids": L_IDS, "canUndo": False, "revision": "same"}},
        {"op": "execute", "input": {"uids": uids(9, 10, 1), "unlink": True, "operation": "unlink"}, "result": done([9]),
         "expect": {"ids": L_IDS, "entities": {"9": unlinked(9), "10": L(10), "1": L(1)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Bağı kopar", "expect": {"entities": {"9": L(9)}, "canUndo": False, "canRedo": True}},
        {"op": "redo", "returns": "Bağı kopar", "expect": {"entities": {"9": unlinked(9)}}},
        {"op": "execute", "input": {"uids": uids(9, 10), "unlink": True, "operation": "unlink"}, "result": done([]),
         "note": "Bağı zaten kopmuş: hiçbir şey yazılmaz.", "expect": {"entities": {"9": unlinked(9)}, "revision": "same"}},
        {"op": "execute", "input": {"uids": uids(10), "unlink": False, "operation": "unlink"}, "result": failed("nothing_to_set", NOTHING_TO_SET),
         "note": "unlink false bir şey vermez.", "expect": {"revision": "same"}},
    ],
})

H_ENTITIES = ENTITIES + [
    {"kind": "hatch", "id": 9, "layerId": "yapi", "attrs": {}, "ring": [P(487000, 4420000), P(487010, 4420000), P(487010, 4420010)],
     "pattern": {"type": "lines", "angle": 45, "spacing": 1.5}, "assoc": {"outer": LINKED_TO, "seed": P(487008, 4420002)}},
]
H_SETUP = {**SETUP, "entities": H_ENTITIES}
H_IDS = [e["id"] for e in H_ENTITIES]


def H(i, tie=True):
    e = json.loads(json.dumps(next(e for e in H_ENTITIES if e["id"] == i)))
    if not tie:
        e.pop("assoc")
    return e


cases.append({
    "name": "Bağı kopar ilişkili taramada: taramanın ilişkisi kalkar, halkası ve deseni olduğu gibi kalır; adım “Bağı kopar”",
    "note": "ADR 0186 §6: Öznitelikler'in İlişkiyi kopar'ı. 9 bir nesneyi izleyen tarama (nesnesi bu çizimde yok; Bağı kopar nesneye bakmaz).",
    "setup": H_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(9, 1), "unlink": True, "operation": "unlink"}, "result": done([9]),
         "expect": {"ids": H_IDS, "entities": {"9": H(9, False), "1": H(1)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Bağı kopar", "expect": {"entities": {"9": H(9)}, "canUndo": False, "canRedo": True}},
    ],
})

# A constant attribute's value is its block's (docs/adr/0317 §1): an insert is given none of its own, the other tags
# are written as ever.
SABIT = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5e01"
C_ENTITIES = ENTITIES + [
    {"kind": "insert", "id": 9, "layerId": "yapi", "attrs": {"NO": "R-1"}, "block": SABIT, "p": P(487030, 4420000), "scale": 1, "rotation": 0},
]
C_SETUP = {**SETUP, "entities": C_ENTITIES, "blocks": [
    {"id": SABIT, "name": "Rögar", "base": P(0, 0), "entities": [{"kind": "circle", "id": 1, "layerId": "", "attrs": {}, "c": P(0, 0), "r": 0.5}],
     "attributes": [{"tag": "NO", "p": P(0.6, 0), "height": 0.3, "rotation": 0},
                    {"tag": "TÜR", "value": "Atık su", "p": P(0.6, -0.4), "height": 0.3, "rotation": 0, "constant": True}]},
]}
C_IDS = [e["id"] for e in C_ENTITIES]
cases.append({
    "name": "Sabit öznitelik: yerleştirmeye değeri verilmez, kaldırılması ve öbür etiketler yazılır",
    "note": "ADR 0317 §1.",
    "setup": C_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"TÜR": "Yağmur suyu"}, "operation": "attributes"},
         "result": failed("constant_attribute", "“Rögar” bloğunun “TÜR” özniteliği sabit: değeri tanımındakidir, yerleştirmede değiştirilmez.", "attrs.TÜR"),
         "expect": {"ids": C_IDS, "revision": "same"}},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"NO": "R-2"}, "operation": "attributes"}, "result": done([9]),
         "expect": {"entities": {"9": {**C_ENTITIES[-1], "attrs": {"NO": "R-2"}}}, "revision": "changed"}},
    ],
})

# A layer's fields: the values given to a field's key are written in their canonical text; one
# that does not keep its rules is `invalid_attribute`, an empty or removed one of a required field
# `attribute_required` (path attrs.<name>); objects in the input's order, names in theirs. The rules and their words
# are the independent reference's (scripts/fixtures/layer_field_cases.py).
sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parent))
from layer_field_cases import check as field_check  # noqa: E402

PARSEL_FIELDS = [
    {"name": "Ada", "kind": "text", "length": 10, "required": True},
    {"name": "Parsel", "kind": "integer", "min": "1"},
    {"name": "Alan", "alias": "Tapu alanı", "kind": "decimal", "scale": 2},
    {"name": "Kullanım", "kind": "text", "values": [{"code": "K", "label": "Konut"}, {"code": "T", "label": "Ticaret"}]},
    {"name": "Ruhsat", "kind": "boolean"},
]
F_LAYER = {**layer("parsel", "Parsel"), "fields": PARSEL_FIELDS}
F_ENTITIES = ENTITIES + [
    {"kind": "polygon", "id": 9, "layerId": "parsel", "attrs": {"Ada": "101", "Parsel": "7"}, "pts": [P(487080, 4420000), P(487090, 4420000), P(487090, 4420010), P(487080, 4420010)]},
]
F_SETUP = {**SETUP, "layers": SETUP["layers"] + [F_LAYER], "entities": F_ENTITIES}
F_IDS = [e["id"] for e in F_ENTITIES]
FIELD = {f["name"]: f for f in PARSEL_FIELDS}


def F(i):
    return json.loads(json.dumps(next(e for e in F_ENTITIES if e["id"] == i)))


def F_after(i, attrs):
    e = F(i)
    for key, value in attrs.items():
        if value is None:
            e["attrs"].pop(key, None)
        else:
            e["attrs"][key] = value
    return e


def refused(name, text):
    r = field_check(FIELD[name], text)
    assert "error" in r, (name, text)
    return failed("attribute_required" if r["error"] == "required" else "invalid_attribute", r["message"], f"attrs.{name}")


def canonical(name, text):
    r = field_check(FIELD[name], text)
    assert "value" in r, (name, text, r)
    return r["value"]


GIVEN = {"Parsel": "+007", "Alan": "12,5", "Ruhsat": "Evet", "Kullanım": "konut", "Not": " serbest "}
WRITTEN = {k: (canonical(k, v) if k in FIELD else v) for k, v in GIVEN.items()}
assert WRITTEN == {"Parsel": "7", "Alan": "12.5", "Ruhsat": "true", "Kullanım": "K", "Not": " serbest "}, WRITTEN

cases.append({
    "name": "Katmanın alanları: alanın anahtarına yazılan değer tek biçimiyle yazılır, şemada olmayan anahtar olduğu gibi; adım “Değiştir”",
    "note": "ADR 0199 §2. 9, alanları olan Parsel katmanında; 2 alanı olmayan Yapı katmanında: aynı değer ona verildiği gibi yazılır.",
    "setup": F_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(9), "attrs": GIVEN, "operation": "attributes"}, "result": done([9]),
         "expect": {"ids": F_IDS, "entities": {"9": F_after(9, WRITTEN)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Değiştir", "expect": {"entities": {"9": F(9)}, "canUndo": False}},
        {"op": "execute", "input": {"uids": uids(2, 9), "attrs": {"Parsel": "08"}, "operation": "attributes"}, "result": done([2, 9]),
         "expect": {"entities": {"2": F_after(2, {"Parsel": "08"}), "9": F_after(9, {"Parsel": "8"})}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Parsel": "8"}, "operation": "attributes"}, "result": done([]),
         "note": "Tek biçimi zaten yazılı: değişiklik değildir.", "expect": {"revision": "same"}},
    ],
})

cases.append({
    "name": "Katmanın alanları: kurala uymayan değer invalid_attribute, zorunlu alana boş ya da silme attribute_required; ilk uymayan adların sırasıyla; hiçbir şey yazılmaz",
    "note": "ADR 0199 §2. Yol attrs.<ad>; ileti alanın takma adıyla.",
    "setup": F_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Parsel": "7a"}, "operation": "attributes"}, "result": refused("Parsel", "7a"), "expect": {"ids": F_IDS, "revision": "same", "canUndo": False}},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Parsel": "0"}, "operation": "attributes"}, "result": refused("Parsel", "0"), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Parsel": "x", "Alan": "1.234"}, "operation": "attributes"}, "result": refused("Alan", "1.234"),
         "note": "İki uymayan: adların sırasıyla ilki (Alan, Parsel'den önce).", "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Ada": None}, "operation": "attributes"}, "result": refused("Ada", ""),
         "note": "Zorunlu alanı silmek boş yazmaktır.", "expect": {"revision": "same"}},
        {"op": "validate", "input": {"uids": uids(9), "attrs": {"Ada": "   "}, "operation": "attributes"}, "result": refused("Ada", "   ")},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Kullanım": "Sanayi"}, "operation": "attributes"}, "result": refused("Kullanım", "Sanayi"), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(9), "attrs": {"Ada": "12345678901"}, "operation": "attributes"}, "result": refused("Ada", "12345678901"), "expect": {"revision": "same"}},
    ],
})

cases.append({
    "name": "Katmanın alanları: katmanına taşınırken yazılan değer gittiği katmanın alanlarıyla denetlenir",
    "note": "ADR 0199 §2. 3, Yapı'dan Parsel'e: Parsel alanı orada en az 1'dir.",
    "setup": F_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "layerId": "parsel", "attrs": {"Parsel": "0"}, "operation": "attributes"}, "result": refused("Parsel", "0"), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(3), "layerId": "parsel", "attrs": {"Ada": "102", "Parsel": "003"}, "operation": "attributes"}, "result": done([3]),
         "expect": {"entities": {"3": {**F_after(3, {"Ada": "102", "Parsel": "3"}), "layerId": "parsel"}}, "revision": "changed"}},
    ],
})

# ── Ekler (docs/adr/0225 §1, §2) ───────────────────────────────────────
# An embedded photo is a PNG or JPEG of the project's library; the rules' words are the contract's
# (kentos_contracts::attachment), written here from the ADR.
PHOTO = {"kind": "asset", "id": "resim-00c1f77f23c38466", "name": "on-cephe", "path": ["Ekler"], "format": "png",
         "data": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAADCAIAAAA7ljmRAAAAJ0lEQVR42mO4Y2P0YYuG24IojbwTDL9+/ZKTk4OQDEABoDBQEqgEAGfSEfkTTndFAAAAAElFTkSuQmCC",
         "width": 4, "height": 3}
A_SETUP = {**SETUP, "styles": {"items": [PHOTO], "categories": []}}
TAPU = {"name": "Tapu", "file": "belgeler/101-7.pdf", "note": "2019 tapusu\nAsıl nüsha kurumda"}
CEPHE = {"name": "Ön cephe", "asset": PHOTO["id"]}
SAYFA = {"name": "Kurum sayfası", "url": "https://kurum.example/parsel/101-7"}


def attached(i, attachments):
    e = E(i)
    if attachments:
        e["attachments"] = attachments
    return e


def attachment_words(a):
    """`Attachment::problem`'s words for the refusals below."""
    name = a["name"]
    if not name.strip():
        return "ekin adı boş"
    sources = [k for k in ("asset", "file", "url") if k in a]
    if len(sources) != 1:
        return f"“{name}” ekinin kaynağı tek olmalı: gömülü varlık (asset), bağlı dosya (file) ya da adres (url)"
    if "url" in a and not (a["url"].lower().startswith(("http://", "https://")) and " " not in a["url"]):
        return f"“{name}” ekinin adresi http:// ya da https:// ile başlamalı ve boşluk içermemeli"
    if "note" in a and "\t" in a["note"]:
        return f"“{name}” ekinin notunda denetim karakteri var (yalnız satır sonu olur)"
    return None


def bad_attachments(words):
    return failed("invalid_attachments", f"Ekler: {words}. Her eke bir ad ve tek bir kaynak (gömülü fotoğraf, dosya yolu ya da http/https adresi) verin.", "attachments")


cases.append({
    "name": "Ekler: nesnelere fotoğraf, belge ve adres yazılır, sırasıyla; adım “Ekler”, geri alınır ve yinelenir; aynı ekler bir şey yazmaz; boş liste ekleri kaldırır",
    "note": "ADR 0225 §1, §2. Gömülü fotoğraf projenin kitaplığının PNG'sidir; ekler bütün liste olarak yazılır.",
    "setup": A_SETUP,
    "steps": [
        {"op": "plan", "input": {"uids": uids(2), "attachments": [TAPU, CEPHE, SAYFA], "operation": "attachments"},
         "result": {"status": "completed", "output": {"changed": [planned(attached(2, [TAPU, CEPHE, SAYFA]))], "revision": "$current"}, "warnings": []},
         "expect": {"ids": IDS, "canUndo": False, "revision": "same"}},
        {"op": "execute", "input": {"uids": uids(2, 3), "attachments": [TAPU, CEPHE, SAYFA], "operation": "attachments"}, "result": done([2, 3]),
         "expect": {"ids": IDS, "entities": {"2": attached(2, [TAPU, CEPHE, SAYFA]), "3": attached(3, [TAPU, CEPHE, SAYFA]), "1": E(1)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Ekler", "expect": {"entities": {"2": E(2), "3": E(3)}, "canUndo": False, "canRedo": True}},
        {"op": "redo", "returns": "Ekler", "expect": {"entities": {"2": attached(2, [TAPU, CEPHE, SAYFA])}}},
        {"op": "execute", "input": {"uids": uids(2), "attachments": [TAPU, CEPHE, SAYFA], "operation": "attachments"}, "result": done([]),
         "note": "Ekleri zaten bu: hiçbir şey yazılmaz.", "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(2), "attachments": [SAYFA, TAPU], "operation": "attachments"}, "result": done([2]),
         "note": "Sıra ve liste değişir: fotoğraf kalkar.", "expect": {"entities": {"2": attached(2, [SAYFA, TAPU])}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2, 3), "attachments": [], "operation": "attachments"}, "result": done([2, 3]),
         "note": "Boş liste: ekler kalkar.", "expect": {"entities": {"2": E(2), "3": E(3)}, "revision": "changed"}},
    ],
})

for why, bad in (
    ("iki kaynak", [{"name": "Tapu", "file": "a.pdf", "url": "https://a.org/a.pdf"}]),
    ("kaynaksız ek", [TAPU, {"name": "Boş"}]),
    ("boş ad", [{"name": "  ", "file": "a.pdf"}]),
    ("ftp adresi", [{"name": "Tapu", "url": "ftp://a.org/a.pdf"}]),
    ("boşluklu adres", [{"name": "Tapu", "url": "https://a.org/a b.pdf"}]),
    ("sekmeli not", [{"name": "Tapu", "file": "a.pdf", "note": "a\tb"}]),
):
    words = next(w for w in map(attachment_words, bad) if w)
    cases.append({
        "name": f"Ekler: {why} reddedilir (invalid_attachments), beklenen sürümden önce; hiçbir şey yazılmaz",
        "setup": A_SETUP,
        "steps": [{"op": "execute", "input": {"uids": uids(2), "attachments": bad, "expectedRevision": "on iki", "operation": "attachments"},
                   "result": bad_attachments(words), "expect": {"revision": "same", "entities": {"2": E(2)}}}],
    })

cases.append({
    "name": "Ekler: 65 ek reddedilir (en çok 64)",
    "setup": A_SETUP,
    "steps": [{"op": "execute", "input": {"uids": uids(2), "attachments": [{"name": f"Foto {k}", "file": f"foto/{k}.jpg"} for k in range(65)], "operation": "attachments"},
               "result": bad_attachments("nesnenin 65 eki var; en çok 64"), "expect": {"revision": "same"}}],
})

cases.append({
    "name": "Ekler: kitaplıkta olmayan gömülü fotoğraf unknown_asset; çizimde olmayan nesneden sonra, kilitten önce",
    "setup": A_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": [uid(2), MISSING], "attachments": [TAPU, {"name": "Kayıp", "asset": "resim-0000000000000000"}], "operation": "attachments"},
         "result": failed("entity_not_found", MISSING_MESSAGE, "uids[1]"), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(5), "attachments": [TAPU, {"name": "Kayıp", "asset": "resim-0000000000000000"}], "operation": "attachments"},
         "result": failed("unknown_asset", "“resim-0000000000000000” kimlikli fotoğraf projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir. Projenin kitaplığındaki bir PNG ya da JPEG görüntünün kimliğini verin.", "attachments[1].asset"),
         "expect": {"revision": "same"}},
    ],
})

cases.append({
    "name": "Ekler: kilitli katmandaki nesneye ek yazılmaz",
    "setup": A_SETUP,
    "steps": [{"op": "execute", "input": {"uids": uids(5), "attachments": [SAYFA], "operation": "attachments"}, "result": locked_object("Kilitli katman", 0),
               "expect": {"revision": "same", "entities": {"5": E(5)}}}],
})


# ── Çizgi tipi, ölçeği ve saydamlık (docs/adr/0260 §2, §3) ─────────────


def looked(i, **look):
    """The object with its own look fields: a value sets one, None takes it away (its source's again)."""
    e = E(i)
    for key, value in look.items():
        if value is None:
            e.pop(key, None)
        else:
            e[key] = value
    return e


SCALE = "Çizgi tipi ölçeği 0'dan büyük, en çok 1000 olmalı. Bir ölçek yazın ya da 1'e döndürmek için null verin."
TRANSPARENCY = "Saydamlık 0 ile 0,9 arasında olmalı (%0–90). Bir saydamlık yazın ya da kaynağına döndürmek için null verin."

cases.append({
    "name": "Çizgi tipi değiştir: nesnenin kendi çizgi tipi verilir (ADR 0260 §2); aynısı değişiklik değildir; null kaynağına döndürür; her yazma kendi adımıdır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1, 2), "lineType": "dashed", "operation": "lineType"}, "result": done([1, 2]),
         "expect": {"entities": {"1": looked(1, lineType="dashed"), "2": looked(2, lineType="dashed")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "lineType": "dashed", "operation": "lineType"}, "result": done([]), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(1), "lineType": None, "operation": "lineType"}, "result": done([1]),
         "expect": {"entities": {"1": E(1)}, "revision": "changed"}},
        {"op": "undo", "returns": "Çizgi tipi değiştir", "note": "Öznitelikler'in Çizgi tipi ▾ satırının adımı.", "expect": {"entities": {"1": looked(1, lineType="dashed")}}},
        {"op": "undo", "returns": "Çizgi tipi değiştir", "expect": {"entities": {"1": E(1), "2": E(2)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "sürekli çizgi tipi de bir değerdir: katmanınkinden ayrıdır; dört tipin her biri",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "lineType": "continuous", "operation": "lineType"}, "result": done([1]),
         "expect": {"entities": {"1": looked(1, lineType="continuous")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2, 3, 4), "lineType": "dotted", "operation": "lineType"}, "result": done([2, 3, 4]),
         "expect": {"entities": {"2": looked(2, lineType="dotted"), "3": looked(3, lineType="dotted"), "4": looked(4, lineType="dotted")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(8), "lineType": "dashdot", "operation": "lineType"}, "result": done([8]),
         "expect": {"entities": {"8": looked(8, lineType="dashdot")}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "Çizgi tipi ölçeği: desenin nesneye özgü çarpanı; 1 yazılmaz (yokluğu 1'dir), null da 1'e döndürür; adım “Çizgi tipi ölçeği”",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1, 2), "lineTypeScale": 2.5, "operation": "lineTypeScale"}, "result": done([1, 2]),
         "expect": {"entities": {"1": looked(1, lineTypeScale=2.5), "2": looked(2, lineTypeScale=2.5)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1), "lineTypeScale": 1, "operation": "lineTypeScale"}, "result": done([1]),
         "note": "1 nesnenin yokluğudur: alan kalkar.", "expect": {"entities": {"1": E(1)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "lineTypeScale": None, "operation": "lineTypeScale"}, "result": done([2]),
         "expect": {"entities": {"2": E(2)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(3), "lineTypeScale": 1, "operation": "lineTypeScale"}, "result": done([]), "expect": {"revision": "same"}},
        {"op": "undo", "returns": "Çizgi tipi ölçeği", "expect": {"entities": {"2": looked(2, lineTypeScale=2.5)}}},
    ],
})

cases.append({
    "name": "çizgi tipi ölçeği 0'dan büyük, en çok 1000; 0, eksi, 1000'in üstü ve NaN reddedilir: invalid_line_type_scale (yolu lineTypeScale)",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "lineTypeScale": 0, "operation": "lineTypeScale"}, "result": failed("invalid_line_type_scale", SCALE, "lineTypeScale"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "lineTypeScale": -2, "operation": "lineTypeScale"}, "result": failed("invalid_line_type_scale", SCALE, "lineTypeScale"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "lineTypeScale": 1000.5, "operation": "lineTypeScale"}, "result": failed("invalid_line_type_scale", SCALE, "lineTypeScale"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "lineTypeScale": 2, "operation": "lineTypeScale"}, "nonFinite": {"lineTypeScale": "NaN"}, "result": failed("invalid_line_type_scale", SCALE, "lineTypeScale"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "lineTypeScale": 1000, "operation": "lineTypeScale"}, "result": done([1]),
         "note": "1000 sınırın içindedir.", "expect": {"entities": {"1": looked(1, lineTypeScale=1000)}, "revision": "changed"}},
    ],
})

# A project line type with a pattern (docs/adr/0313 §1): its nearest built-in written as the line type unless one is given.
P_SETUP = {**SETUP, "settings": {**SETUP["settings"], "lineTypes": [
    {"name": "NK", "elements": [{"length": 5.0}, {"length": -1.0}, {"length": 0.0}, {"length": -1.0}], "unit": "paper"}]}}

cases.append({
    "name": "Desen: nesneye projenin çizgi tipi; çizgi tipi desenin en yakın yerleşik tipi, verilmişse o; yerleşik tip tek başına deseni kaldırır; null kaldırır (ADR 0313 §1)",
    "setup": P_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "linePattern": "NK", "operation": "lineType"}, "result": done([1]),
         "expect": {"entities": {"1": looked(1, lineType="dashdot", linePattern="NK")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1), "lineType": "dashed", "operation": "lineType"}, "result": done([1]),
         "expect": {"entities": {"1": looked(1, lineType="dashed")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "linePattern": "nk", "lineType": "dotted", "operation": "lineType"}, "result": done([2]),
         "expect": {"entities": {"2": looked(2, lineType="dotted", linePattern="nk")}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "linePattern": None, "operation": "lineType"}, "result": done([2]),
         "expect": {"entities": {"2": looked(2, lineType="dotted")}, "revision": "changed"}},
        {"op": "undo", "returns": "Çizgi tipi değiştir", "expect": {"entities": {"2": looked(2, lineType="dotted", linePattern="nk")}}},
    ],
})

cases.append({
    "name": "desen projede yok: line_type_not_found (yolu linePattern)",
    "setup": P_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "linePattern": "YOK", "operation": "lineType"},
         "result": failed("line_type_not_found", "“YOK” adlı çizgi tipi projede yok. Çizgi tipleri penceresinden yükleyin ya da var olan bir adı verin.", "linePattern"),
         "expect": NOTHING},
    ],
})

cases.append({
    "name": "Saydamlık değiştir: 0 ile 0,9 arası (ADR 0260 §3); 0 da bir değerdir (bloktaki nesne yerleştirmeninkini almaz); null kaynağına döndürür",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 8), "transparency": 0.5, "operation": "transparency"}, "result": done([2, 8]),
         "expect": {"entities": {"2": looked(2, transparency=0.5), "8": looked(8, transparency=0.5)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(3), "transparency": 0, "operation": "transparency"}, "result": done([3]),
         "expect": {"entities": {"3": looked(3, transparency=0)}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "transparency": None, "operation": "transparency"}, "result": done([2]),
         "expect": {"entities": {"2": E(2)}, "revision": "changed"}},
        {"op": "undo", "returns": "Saydamlık değiştir", "note": "Öznitelikler'in Saydamlık ▾ satırının adımı.", "expect": {"entities": {"2": looked(2, transparency=0.5)}}},
    ],
})

cases.append({
    "name": "saydamlık 0 ile 0,9 arasında olmalı: eksi, 0,9'un üstü ve NaN reddedilir: invalid_transparency (yolu transparency)",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "transparency": -0.1, "operation": "transparency"}, "result": failed("invalid_transparency", TRANSPARENCY, "transparency"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "transparency": 0.95, "operation": "transparency"}, "result": failed("invalid_transparency", TRANSPARENCY, "transparency"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "transparency": 0.5, "operation": "transparency"}, "nonFinite": {"transparency": "NaN"}, "result": failed("invalid_transparency", TRANSPARENCY, "transparency"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "transparency": 0.9, "operation": "transparency"}, "result": done([1]),
         "note": "0,9 sınırın içindedir.", "expect": {"entities": {"1": looked(1, transparency=0.9)}, "revision": "changed"}},
    ],
})

cases.append({
    "name": "görünüşün parçaları birlikte de verilir: tek adım, adı işlemin adı; kilitli katmandaki nesne değişmez",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "lineType": "dashed", "lineTypeScale": 4, "transparency": 0.25, "color": GREEN, "operation": "lineType"}, "result": done([1]),
         "expect": {"entities": {"1": looked(1, lineType="dashed", lineTypeScale=4, transparency=0.25, color=GREEN)}, "revision": "changed"}},
        {"op": "undo", "returns": "Çizgi tipi değiştir", "expect": {"entities": {"1": E(1)}, "canUndo": False}},
        {"op": "execute", "input": {"uids": uids(5), "transparency": 0.25, "operation": "transparency"}, "result": locked_object("Kilitli katman", 0),
         "note": "Geri alınan adım yinelenebilir kalır.", "expect": {"entities": {"1": E(1), "5": E(5)}, "canRedo": True, "revision": "same"}},
    ],
})

cases.append({
    "name": "ölçek ve saydamlığın denetimi kalınlıktan sonra, sürümden önce gelir",
    "steps": [
        {"op": "execute", "input": {"uids": [MISSING], "lineWeight": 200, "lineTypeScale": 0, "operation": "lineWeight", "expectedRevision": "999"},
         "result": failed("invalid_line_weight", WEIGHT, "lineWeight"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": [MISSING], "lineTypeScale": 0, "transparency": 2, "operation": "lineTypeScale", "expectedRevision": "999"},
         "result": failed("invalid_line_type_scale", SCALE, "lineTypeScale"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": [MISSING], "transparency": 2, "operation": "transparency", "expectedRevision": "999"},
         "result": failed("invalid_transparency", TRANSPARENCY, "transparency"), "expect": NOTHING},
    ],
})

# ── Maske (docs/adr/0310 §1) ───────────────────────────────────────────


def NOT_AN_AREA(n, kind):
    return f"Maske yalnız alanda olur; {n}. nesne ({kind}) alan değil. Yalnız kapalı alanları seçin ya da çizgiyi önce Alana çevir ile alan yapın."


cases.append({
    "name": "Maske: alan maske olur (çerçeveli), çerçevesi kapanır, null sıradan alana döndürür; aynısı değişiklik değildir; adım “Maske”",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2), "wipeout": {"frame": True}, "operation": "wipeout"}, "result": done([2]),
         "expect": {"entities": {"2": looked(2, wipeout={"frame": True})}, "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "wipeout": {"frame": True}, "operation": "wipeout"}, "result": done([]),
         "note": "Zaten öyle: adım yazılmaz.", "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(2), "wipeout": {"frame": False}, "operation": "wipeout"}, "result": done([2]),
         "expect": {"entities": {"2": looked(2, wipeout={"frame": False})}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(2), "wipeout": None, "operation": "wipeout"}, "result": done([2]),
         "expect": {"entities": {"2": E(2)}, "revision": "changed"}},
        {"op": "undo", "returns": "Maske", "note": "Öznitelikler'in Maske satırının adımı.", "expect": {"entities": {"2": looked(2, wipeout={"frame": False})}}},
    ],
})

cases.append({
    "name": "maske yalnız alanda olur: alan olmayan nesne invalid_wipeout (yolu sırasıyla), hiçbir şey yazılmaz; null alan olmayanda değişiklik değildir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(2, 1), "wipeout": {"frame": True}, "operation": "wipeout"},
         "result": failed("invalid_wipeout", NOT_AN_AREA(2, "line"), "uids[1]"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(8), "wipeout": {"frame": False}, "operation": "wipeout"},
         "result": failed("invalid_wipeout", NOT_AN_AREA(1, "circle"), "uids[0]"), "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(1), "wipeout": None, "operation": "wipeout"}, "result": done([]), "expect": NOTHING},
    ],
})

cases.append({
    "name": "maskenin denetimi nesnelerin bulunmasından sonra gelir: çizimde olmayan kimlik önce entity_not_found",
    "steps": [
        {"op": "execute", "input": {"uids": [uid(1), MISSING], "wipeout": {"frame": True}, "operation": "wipeout"},
         "result": failed("entity_not_found", MISSING_MESSAGE, "uids[1]"), "expect": NOTHING},
    ],
})

# Bir noktanın adı yazı olarak (docs/adr/9314, 9316): nameText ile yeni adını alan noktanın adını yazan yazısı yoksa
# aynı adımda yazılır, noktaya ölçeksiz bağlı; yeri ve boyu projenin ölçü yazısı kuralındandır (yeri $any).
def name_text(i, name, slot):
    point = BY_ID[i]
    return {"kind": "text", "id": slot, "layerId": point["layerId"], "attrs": {}, "p": "$any", "text": name, "height": 2,
            "rotation": 0, "labelOf": uid(i)}


cases.append({
    "name": "nameText: adsız noktaya ad verilince adı noktaya bağlı bir yazı olarak da yazılır, tek adımda (Ad değiştir)",
    "steps": [
        {"op": "plan", "input": {"uids": uids(3), "label": "N1", "operation": "label", "nameText": True},
         "result": {"status": "completed", "output": {"changed": [planned(after(3, label="N1"))], "texts": [name_text(3, "N1", 0)],
                                                       "revision": "$current"}, "warnings": []},
         "expect": NOTHING},
        {"op": "execute", "input": {"uids": uids(3), "label": "N1", "operation": "label", "nameText": True},
         "result": {"status": "completed", "output": {"changed": uids(3), "ids": [3], "revision": "$current", "texts": [uid(9)],
                                                       "textIds": [9]}, "warnings": []},
         "expect": {"ids": IDS + [9], "entities": {"3": after(3, label="N1"), "9": name_text(3, "N1", 9)}, "revision": "changed"}},
        {"op": "undo", "returns": "Ad değiştir", "expect": {"ids": IDS, "entities": {"3": E(3)}, "canUndo": False}},
    ],
})

cases.append({
    "name": "nameText: adını yazan yazısı olan nokta ikinci yazı almaz; yazısı yeni adı alır",
    "steps": [
        {"op": "execute", "input": {"uids": uids(3), "label": "N1", "operation": "label", "nameText": True},
         "result": {"status": "completed", "output": {"changed": uids(3), "ids": [3], "revision": "$current", "texts": [uid(9)],
                                                       "textIds": [9]}, "warnings": []}},
        {"op": "execute", "input": {"uids": uids(3), "label": "N2", "operation": "label", "nameText": True}, "result": done([3]),
         "expect": {"ids": IDS + [9], "entities": {"3": after(3, label="N2"), "9": name_text(3, "N2", 9)}}},
    ],
})

cases.append({
    "name": "nameText yalnız yeni adı olan noktaya yazı yazar: nokta olmayan, adı kaldırılan ve adı değişmeyen nesne yazı almaz",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "label": "D9", "operation": "label", "nameText": True}, "result": done([1]),
         "expect": {"ids": IDS, "entities": {"1": after(1, label="D9")}}},
        {"op": "execute", "input": {"uids": uids(3), "label": None, "operation": "label", "nameText": True}, "result": done([]),
         "expect": {"ids": IDS}},
        {"op": "execute", "input": {"uids": uids(3), "color": GREEN, "operation": "color", "nameText": True}, "result": done([3]),
         "expect": {"ids": IDS}},
    ],
})

# ── Katmana göre yap (docs/adr/9507 §13) ───────────────────────────────

BY_LAYER = "Katmana göre yap"
OWN_LOOK = {"color": "aci:1", "lineType": "dashed", "lineTypeScale": 2, "lineWeight": 0.5, "transparency": 0.4}
S_INNER, S_OUTER, S_OTHER = (f"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e{n}" for n in ("50", "51", "52"))
ALL_PARTS = ["color", "lineType", "lineWeight", "transparency"]


def piece(i, layer_id="su", **more):
    return {"kind": "line", "id": i, "layerId": layer_id, "attrs": {}, "a": P(0, 0), "b": P(1, 0), **more}


def placed(i, block, x, **more):
    return {"kind": "insert", "id": i, "layerId": "yapi", "attrs": {}, "block": block, "p": P(487080 + x, 4420000), "scale": 1, "rotation": 0, **more}


S_BLOCKS = [
    {"id": S_INNER, "name": "İç", "base": P(0, 0), "entities": [piece(1, color="byBlock")]},
    {"id": S_OUTER, "name": "Dış", "base": P(0, 0), "entities": [
        piece(1, **OWN_LOOK), {**placed(2, S_INNER, 0), "p": P(1, 1)}, piece(3, byLayer=ALL_PARTS)]},
    {"id": S_OTHER, "name": "Öbür", "base": P(0, 0), "entities": [piece(1, color="aci:3")]},
]
S_ENTITIES = [{**E(1), **OWN_LOOK}, E(2), placed(9, S_OUTER, 0, color="aci:5"), placed(10, S_OTHER, 10)]
S_IDS = [e["id"] for e in S_ENTITIES]
S_BY_ID = {e["id"]: e for e in S_ENTITIES}
S_SETUP = {**SETUP, "entities": S_ENTITIES, "blocks": S_BLOCKS}


def plain(e, parts=None):
    """The object without a look of its own; a block's object says its parts follow its layer."""
    out = {k: v for k, v in e.items() if k not in ("color", "lineType", "linePattern", "lineWeight", "lineWeightDefault", "transparency", "byLayer")}
    return {**out, "byLayer": parts} if parts else out


def definitions(changed):
    """The definitions as the document holds them, those named in `changed` with every object following its layer."""
    return [{k: ([plain(e, ALL_PARTS) for e in v] if k == "entities" and b["name"] in changed else v) for k, v in b.items() if k != "id"} for b in S_BLOCKS]


def by_layer_done(slots, blocks=()):
    out = done(slots)
    if blocks:
        out["output"]["blocks"] = list(blocks)
    return out


cases.append({
    "name": "Katmana göre yap: nesnenin kendi rengi, çizgi tipi, kalınlığı ve saydamlığı kalkar; çizgi tipi ölçeği, sembolü ve etiketi kalır",
    "setup": S_SETUP,
    "steps": [
        {"op": "plan", "input": {"uids": uids(1, 2), "byLayer": True, "operation": "byLayer"},
         "result": {"status": "completed", "output": {"changed": [plain(S_BY_ID[1])], "revision": "$current"}, "warnings": []},
         "expect": {"canUndo": False, "revision": "same"}},
        {"op": "execute", "input": {"uids": uids(1, 2), "byLayer": True, "operation": "byLayer"}, "result": by_layer_done([1]),
         "expect": {"entities": {"1": plain(S_BY_ID[1]), "2": E(2)}, "blocks": definitions(()), "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1, 2), "byLayer": True, "operation": "byLayer"}, "result": done([]),
         "note": "Görünüşü zaten katmanına göre: hiçbir şey yazılmaz.", "expect": {"revision": "same"}},
        {"op": "undo", "returns": BY_LAYER, "expect": {"entities": {"1": S_BY_ID[1]}, "canUndo": False}},
    ],
})

cases.append({
    "name": "Katmana göre yap: blocks verilmezse yalnız yerleştirmenin rengi kalkar, tanımı kalır",
    "setup": S_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(9), "byLayer": True, "operation": "byLayer"}, "result": by_layer_done([9]),
         "expect": {"entities": {"9": plain(S_BY_ID[9])}, "blocks": definitions(()), "revision": "changed"}},
    ],
})

cases.append({
    "name": "Katmana göre yap: blocks ile bloğun ve içindeki bloğun nesneleri de katmanına göre olur, seçilmeyen blok kalır; tek adım",
    "setup": S_SETUP,
    "steps": [
        {"op": "plan", "input": {"uids": uids(1, 9), "byLayer": True, "blocks": True, "operation": "byLayer"},
         "result": {"status": "completed", "output": {"changed": [plain(S_BY_ID[1]), plain(S_BY_ID[9])], "blocks": ["İç", "Dış"], "revision": "$current"}, "warnings": []},
         "expect": {"blocks": definitions(()), "canUndo": False, "revision": "same"}},
        {"op": "execute", "input": {"uids": uids(1, 9), "byLayer": True, "blocks": True, "operation": "byLayer"},
         "result": by_layer_done([1, 9], ["İç", "Dış"]),
         "expect": {"ids": S_IDS, "entities": {"1": plain(S_BY_ID[1]), "9": plain(S_BY_ID[9]), "10": S_BY_ID[10]},
                    "blocks": definitions(("İç", "Dış")), "canUndo": True, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(9), "byLayer": True, "blocks": True, "operation": "byLayer"}, "result": done([]), "expect": {"revision": "same"}},
        {"op": "undo", "returns": BY_LAYER, "expect": {"entities": {"1": S_BY_ID[1], "9": S_BY_ID[9]}, "blocks": definitions(()), "canUndo": False, "canRedo": True}},
        {"op": "redo", "returns": BY_LAYER, "expect": {"entities": {"9": plain(S_BY_ID[9])}, "blocks": definitions(("İç", "Dış"))}},
    ],
})

cases.append({
    "name": "Katmana göre yap: yanında verilen özellik kaldırılandan sonra yazılır; byLayer false bir şey vermez; blocks tek başına bir şey vermez",
    "setup": S_SETUP,
    "steps": [
        {"op": "execute", "input": {"uids": uids(1), "byLayer": True, "lineWeight": 0.7, "operation": "byLayer"}, "result": by_layer_done([1]),
         "expect": {"entities": {"1": {**plain(S_BY_ID[1]), "lineWeight": 0.7}}, "revision": "changed"}},
        {"op": "execute", "input": {"uids": uids(1), "byLayer": False, "operation": "byLayer"}, "result": failed("nothing_to_set", NOTHING_TO_SET), "expect": {"revision": "same"}},
        {"op": "execute", "input": {"uids": uids(1), "blocks": True, "operation": "byLayer"}, "result": failed("nothing_to_set", NOTHING_TO_SET), "expect": {"revision": "same"}},
    ],
})

cases.append({
    "name": "Katmana göre yap: kilitli katmandaki nesne atlanır, uyarı verilir",
    "steps": [
        {"op": "execute", "input": {"uids": uids(1, 5), "byLayer": True, "operation": "byLayer"},
         "result": done([1], [locked_skipped(1)]), "expect": {"entities": {"1": plain(E(1)), "5": E(5)}}},
    ],
})

write(
    "cad.entities.set",
    "Nesnelerin özelliklerini değiştir: doğrulama, plan, yazma, geri alma",
    "Denetim sırası: en az bir kimlik; her kimliğin yazımı; bir özellik verilmesi (katman, renk, sembol, öznitelik ya da etiket); öznitelik adlarının boş olmaması (yalnız boşluk da boştur, Unicode White_Space); beklenen sürümün yazımı, sonra çizimin sürümü; her kimliğin çizimde olması; verilen katmanın var ve grup değil olması; nesnelerin katmanının, sonra verilen katmanın kilitli olmaması (biri kilitliyse hiçbir şey yazılmaz). Verilmeyen özellik değişmez; renk, sembol ve etiket null ile kaldırılır; öznitelik adıyla yazılır, null ile silinir, adı geçmeyenler kalır. Zaten istendiği gibi olan nesne değişmez ve çıktıda yoktur; hiçbiri değişmezse adım yazılmaz. Gizli katmana taşınan olursa layer_hidden uyarısı. Adım işlemin adıdır: Katman değiştir, Renk değiştir, Sembol ata (sembol null ise Sembolü kaldır), Değiştir (öznitelik), Etiket değiştir (nameText ile Ad değiştir), Bağı kopar (unlink: bağlı yazının labelOf ve labelScale'i kalkar, ADR 0175 §4; unlink false bir şey vermez), Ekler (attachments: nesnenin ekleri bütün liste olarak, boş liste kaldırır; ADR 0225 §1; kurala uymayan invalid_attachments öznitelik ve kalınlık denetiminden sonra, kitaplıkta olmayan gömülü fotoğraf unknown_asset nesnelerin bulunmasından sonra). Katmanın alanları (ADR 0199 §2): verilen öznitelikler nesnenin katmanının (taşınıyorsa gittiği katmanın) alanlarıyla denetlenir ve tek biçimleriyle yazılır; kurala uymayan invalid_attribute, zorunlu alana boş ya da silme attribute_required (yol attrs.<ad>), nesneler girdinin sırasıyla, adlar kendi sıralarıyla; kilit denetiminden sonra. nameText (ADR 9314, 9316): yeni adını alan noktanın adını yazan yazısı yoksa aynı adımda noktaya ölçeksiz bağlı bir yazı yazılır (çıktıda texts ve textIds, planda texts); yazısı olan noktanın yazısı yeni adı alır; nokta olmayan, adı kaldırılan ya da adı değişmeyen nesne yazı almaz. Kurulumdaki en büyük kimlik 8; Bağı kopar'ın ve katman alanlarının kendi kurulumu vardır. $uidOf:N, N yuvasındaki nesnenin kalıcı kimliğidir.",
    cases,
)
print(f"{len(cases)} cases" + (" match" if "--check" in sys.argv[1:] else " written"))
