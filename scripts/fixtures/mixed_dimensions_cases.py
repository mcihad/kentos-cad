#!/usr/bin/env python3
"""The shared cases of vertices with Zs and vertices without in one object (docs/adr/9407 §4, plan/geometri.md GM-24),
without KentOS code.

    python3 scripts/fixtures/mixed_dimensions_cases.py           # writes the files
    python3 scripts/fixtures/mixed_dimensions_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.entities.edit.mixed.json, on one drawing whose working elevation (Çalışma kotu) is
12.5. The cases of Birleştir, the areas' Parçaları birleştir and Toplu alan, on the same drawing, go into those
commands' own files, each case with the drawing as its setup: reshape_command_cases.py, areas_edit_cases.py and
objects_derive_cases.py add them (a command's file holds at least 20 cases). The rule, worked here by hand:

- An object a command would write with vertices with Zs and vertices without is not settled silently. Counted are a
  point's Z and its parts', a line's two ends, a path's vertices and its parts' and holes'. Without `mixedDimensions`
  the command asks: status `needs_input`, code `mixed_dimensions` at `mixedDimensions`, the ids of the objects they
  come from (each once; a new region has none), and in the words how many objects and the working elevation. Nothing
  is written. Validation and the plan ask as the write does.
- `work`: each vertex without a Z takes the working elevation; `drop`: the object is written without Zs and
  `elevation_lost` (at `mixedDimensions`) says how many objects. A project that sets none works at 0; the setting
  comes back with the drawing's file.
- Not asked: an object made of one that already mixed them (data written before the rule, §6): the object it comes
  from, or one the edit takes into it. Nor a block's exploded pieces: its definition's objects as they are. A write
  that mixes nothing does not use the choice.
- Birleştir (§3): two ends that meet are one vertex with the Z of whichever has one.
"""
import copy
import json
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1"
X, Y = 487000, 4420000
LEVEL = 12.5
BLOCK = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d9407"


def P(x, y):
    return {"x": X + x, "y": Y + y}


def square(x0, y0, d=10):
    return [P(x0, y0), P(x0 + d, y0), P(x0 + d, y0 + d), P(x0, y0 + d)]


ENTITIES = [
    {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, "a": P(0, 0), "b": P(20, 0), "za": 10, "zb": 20},
    {"kind": "line", "id": 2, "layerId": "yapi", "attrs": {}, "a": P(0, 10), "b": P(20, 10)},
    {"kind": "polyline", "id": 3, "layerId": "yapi", "attrs": {}, "pts": [P(0, 20), P(10, 20), P(10, 30)],
     "zs": [1, 2, 3]},
    # Data written before the rule (docs/adr/9407 §6): a path whose middle vertex has no Z.
    {"kind": "polyline", "id": 4, "layerId": "yapi", "attrs": {}, "pts": [P(30, 20), P(40, 20), P(40, 30)],
     "zs": [1, None, 3]},
    {"kind": "point", "id": 5, "layerId": "yapi", "attrs": {}, "p": P(50, 0), "z": 50},
    {"kind": "point", "id": 6, "layerId": "yapi", "attrs": {}, "p": P(55, 0)},
    {"kind": "polygon", "id": 7, "layerId": "yapi", "attrs": {}, "pts": square(60, 0), "zs": [5, 5, 5, 5]},
    {"kind": "polygon", "id": 8, "layerId": "yapi", "attrs": {}, "pts": square(80, 0)},
    # Birleştir: a line with Zs and one without, meeting end to end.
    {"kind": "line", "id": 9, "layerId": "yapi", "attrs": {}, "a": P(0, 40), "b": P(10, 40), "za": 10, "zb": 20},
    {"kind": "line", "id": 10, "layerId": "yapi", "attrs": {}, "a": P(10, 40), "b": P(10, 50)},
    # Toplu alan: a path at the working elevation and one without close a square, whatever Z a shared corner takes:
    # (110, 0) is only the first's, (100, 10) only the second's.
    {"kind": "polyline", "id": 11, "layerId": "yapi", "attrs": {}, "pts": [P(100, 0), P(110, 0), P(110, 10)],
     "zs": [LEVEL] * 3},
    {"kind": "polyline", "id": 12, "layerId": "yapi", "attrs": {}, "pts": [P(110, 10), P(100, 10), P(100, 0)]},
    # A placed block whose definition's line has a Z at one end only (data written before the rule).
    {"kind": "insert", "id": 13, "layerId": "yapi", "attrs": {}, "block": BLOCK, "p": P(120, 0), "scale": 1,
     "rotation": 0},
]
IDS = [e["id"] for e in ENTITIES]
NEXT = max(IDS) + 1
BY_ID = {e["id"]: e for e in ENTITIES}
STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}
SETUP = {
    "format": "kentos.document",
    "version": 1,
    "name": "Karışık boyut",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                 "plotScale": 1000, "workspace": "gis", "drawingFont": "barlow", "workingElevation": LEVEL},
    "origin": {"x": X, "y": Y},
    "layers": [{"id": "yapi", "name": "Yapı", "type": "layer", "visible": True, "locked": False, "expanded": True,
                "style": STYLE, "children": []}],
    "activeLayer": "yapi",
    "entities": ENTITIES,
    "styles": {"items": [], "categories": []},
    "blocks": [{"id": BLOCK, "name": "Direk", "base": {"x": 0, "y": 0}, "entities": [
        {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, "a": {"x": -1, "y": 0}, "b": {"x": 1, "y": 0},
         "za": 5}]}],
}
NOTHING = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def E(i, **fields):
    """Object i as the setup holds it, some fields changed; a field given None is left out."""
    out = copy.deepcopy(BY_ID[i])
    for k, v in fields.items():
        out.pop(k, None)
        if v is not None:
            out[k] = v
    return out


def U(i):
    return f"$uidOf:{i}"


def level_text(z):
    """The working elevation as the words write it: Rust's shortest form of the float (12.5, 0, -3)."""
    return str(int(z)) if float(z).is_integer() else repr(float(z))


def setup_at(level):
    """The drawing with another working elevation; None leaves the setting out (0)."""
    out = copy.deepcopy(SETUP)
    out["settings"].pop("workingElevation")
    if level is not None:
        out["settings"]["workingElevation"] = level
    return out


def own(cases, setup=SETUP):
    """Cases that carry the drawing as their own setup: in another generator's file, or at another elevation."""
    return [{"name": c["name"], "setup": setup, **{k: v for k, v in c.items() if k != "name"}} for c in cases]


def asked(count, uids, level=LEVEL):
    """The question: `count` objects would mix, from `uids` (the ids of the objects they come from)."""
    error = {"code": "mixed_dimensions",
             "message": f"{count} nesnede Z'li ve Z'siz köşeler birleşiyor; sonuç sessizce seçilmez. Z'siz köşelere "
                        f"projenin çalışma kotunu ({level_text(level)}) vermek için mixedDimensions: \"work\", "
                        "nesneyi Z'siz yazmak için \"drop\" verin.",
             "path": "mixedDimensions"}
    if uids:
        error["uids"] = list(uids)
    return {"status": "needs_input", "error": error}


def dropped(count):
    return {"code": "elevation_lost", "path": "mixedDimensions",
            "message": f"{count} nesne Z'siz yazıldı: Z'li ve Z'siz köşeleri birleşiyordu (mixedDimensions: drop)."}


def worked(zs, level=LEVEL):
    """`work`: each missing Z the working elevation."""
    return [level if z is None else z for z in zs]


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def edited(changed=(), created=(), removed=()):
    return {"changed": list(changed), "created": list(created), "removed": list(removed), "revision": "$current"}


def ask_case(name, input_, count, uids, ops=("execute",)):
    return {"name": name, "steps": [ask_step(input_, count, uids, op) for op in ops]}


def ask_step(input_, count, uids, op="execute", level=LEVEL):
    return {"op": op, "input": input_, "result": asked(count, uids, level), "expect": NOTHING}


def with_choice(input_, how):
    return {**input_, "mixedDimensions": how}


# ── cad.entities.edit ───────────────────────────────────────────────────────────────────────────────────────────


def update(i, geometry, operation="elevation"):
    return {"operation": operation, "changes": [{"kind": "update", "uid": U(i), "geometry": geometry}]}


def line_of(e, zs=None):
    g = {"kind": "line", "a": e["a"], "b": e["b"]}
    if zs is not None:
        g["zs"] = zs
    return g


def line_fields(zs):
    """A line's `za` and `zb` from its two Zs: a missing one is not written."""
    return {"za": zs[0], "zb": zs[1]}


def edit_cases():
    out = []
    one_end = update(2, line_of(BY_ID[2], [5, None]))
    out.append(ask_case("Kot ver: Z'siz çizginin tek ucuna kot verilecekse sorulur; doğrulama, plan ve yazma aynı "
                        "soruyu sorar, hiçbir şey yazılmaz", one_end, 1, [U(2)], ops=("validate", "plan", "execute")))
    out.append({"name": "Kot ver (work): öbür uç projenin çalışma kotunu alır; tek adımda geri alınır", "steps": [
        {"op": "execute", "input": with_choice(one_end, "work"), "result": completed(edited(changed=[U(2)])),
         "expect": {"ids": IDS, "entities": {"2": E(2, **line_fields(worked([5, None])))}, "canUndo": True,
                    "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kot ver", "expect": {"entities": {"2": E(2)}, "canUndo": False}}]})
    # drop leaves the line as it was: an update that changes nothing is no edit, no step (docs/adr/0020).
    out.append({"name": "Kot ver (drop): Z'siz çizgi Z'siz kalır, verilen kot yazılmaz ve söylenir; değişmeyen nesne "
                        "adım değildir",
                "steps": [
        {"op": "execute", "input": with_choice(one_end, "drop"),
         "result": completed(edited(changed=[U(2)]), [dropped(1)]),
         "expect": {"ids": IDS, "entities": {"2": E(2)}, "canUndo": False, "dirty": False, "revision": "same"}}]})
    out.append(ask_case("Kot ver: Z'li çizginin bir ucunun kotunu silmek de sorulur",
                        update(1, line_of(BY_ID[1], [None, 20])), 1, [U(1)]))
    out.append({"name": "Karışmayan yazımda seçim kullanılmaz: iki ucuna kot verilen çizgi yazıldığı gibi, uyarısız",
                "steps": [
        {"op": "execute", "input": with_choice(update(2, line_of(BY_ID[2], [5, 6])), "drop"),
         "result": completed(edited(changed=[U(2)])),
         "expect": {"entities": {"2": E(2, za=5, zb=6)}, "revision": "changed"}}]})
    # Tutamaç: an edge's middle let go off the edge makes a vertex without a Z (docs/adr/9407 decision 8).
    gripped = [P(0, 20), P(5, 25), P(10, 20), P(10, 30)]
    grip = update(3, {"kind": "polyline", "pts": gripped, "zs": [1, None, 2, 3]}, operation="grip")
    out.append(ask_case("Tutamaç: Z'li çoklu çizgiye kenarın dışında Z'siz köşe eklenecekse sorulur", grip, 1, [U(3)]))
    out.append({"name": "Tutamaç (work): yeni köşe çalışma kotunu alır, öbürleri kendi kotunu korur", "steps": [
        {"op": "execute", "input": with_choice(grip, "work"), "result": completed(edited(changed=[U(3)])),
         "expect": {"entities": {"3": E(3, pts=gripped, zs=worked([1, None, 2, 3]))}, "revision": "changed"}}]})
    both = {"operation": "elevation", "changes": [
        {"kind": "update", "uid": U(2), "geometry": line_of(BY_ID[2], [5, None])},
        {"kind": "update", "uid": U(3), "geometry": {"kind": "polyline", "pts": BY_ID[3]["pts"], "zs": [1, None, 3]}}]}
    out.append(ask_case("İki nesne karışacaksa ikisi birden sorulur; kimlikleri değişiklik sırasıyla", both, 2,
                        [U(2), U(3)]))
    # Kır: both pieces of line 1 lose a Z; the question names their source once.
    first, second = {"kind": "line", "a": P(0, 0), "b": P(8, 0)}, {"kind": "line", "a": P(12, 0), "b": P(20, 0)}
    cut = {"operation": "break", "changes": [
        {"kind": "replace", "uid": U(1), "geometry": {**first, "zs": [10, None]}},
        {"kind": "add", "from": U(1), "geometry": {**second, "zs": [None, 20]}}]}
    out.append(ask_case("Kır: iki parçası da karışacaksa iki nesne sorulur, kaynağın kimliği bir kez", cut, 2, [U(1)]))
    out.append({"name": "Kır (drop): iki parça Z'siz yazılır; uyarı iki nesne der", "steps": [
        {"op": "execute", "input": with_choice(cut, "drop"),
         "result": completed(edited(changed=[U(1)], created=[U(NEXT)]), [dropped(2)]),
         "expect": {"ids": IDS + [NEXT], "entities": {
             "1": {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, **{k: first[k] for k in ("a", "b")}},
             str(NEXT): {"kind": "line", "id": NEXT, "layerId": "yapi", "attrs": {},
                         **{k: second[k] for k in ("a", "b")}}}, "revision": "changed"}}]})
    # Data written before the rule is not asked about again (§6), choice or none.
    old = update(4, {"kind": "polyline", "pts": BY_ID[4]["pts"], "zs": [2, None, 4]})
    out.append({"name": "Eski veri: Z'leri zaten karışık nesne yeniden sorulmaz, yazıldığı gibi yazılır", "steps": [
        {"op": "execute", "input": old, "result": completed(edited(changed=[U(4)])),
         "expect": {"entities": {"4": E(4, zs=[2, None, 4])}, "revision": "changed"}}]})
    out.append({"name": "Eski veri: seçim verilse de karışık nesneye dokunulmaz, soru yoktu", "steps": [
        {"op": "execute", "input": with_choice(old, "work"), "result": completed(edited(changed=[U(4)])),
         "expect": {"entities": {"4": E(4, zs=[2, None, 4])}, "revision": "changed"}}]})
    # Parçaları birleştir: the first object takes the others in its place.
    points = {"operation": "partsJoin", "changes": [
        {"kind": "update", "uid": U(5), "geometry": {"kind": "point", "p": BY_ID[5]["p"], "z": 50,
                                                      "parts": [{"p": BY_ID[6]["p"]}]}},
        {"kind": "remove", "uid": U(6)}]}
    out.append(ask_case("Parçaları birleştir: Z'li noktayla Z'siz nokta birleşecekse sorulur", points, 1, [U(5)]))
    out.append({"name": "Parçaları birleştir (work): Z'siz nokta çalışma kotunu alır; öbürü silinir", "steps": [
        {"op": "captureUid", "id": 6, "as": "n6"},
        {"op": "execute", "input": with_choice(points, "work"),
         "result": completed(edited(changed=[U(5)], removed=["$uid:n6"])),
         "expect": {"ids": [i for i in IDS if i != 6],
                    "entities": {"5": E(5, parts=[{"p": BY_ID[6]["p"], "z": LEVEL}])}, "revision": "changed"}}]})
    taken = {"operation": "partsJoin", "changes": [
        {"kind": "update", "uid": U(3), "geometry": {"kind": "polyline", "pts": BY_ID[3]["pts"], "zs": [1, 2, 3],
                                                      "parts": [{"pts": BY_ID[4]["pts"], "zs": [1, None, 3]}]}},
        {"kind": "remove", "uid": U(4)}]}
    out.append({"name": "Parçaları birleştir: katılan nesnenin Z'leri zaten karışıksa sorulmaz", "steps": [
        {"op": "captureUid", "id": 4, "as": "p4"},
        {"op": "execute", "input": taken, "result": completed(edited(changed=[U(3)], removed=["$uid:p4"])),
         "expect": {"ids": [i for i in IDS if i != 4],
                    "entities": {"3": E(3, parts=[{"pts": BY_ID[4]["pts"], "zs": [1, None, 3]}])},
                    "revision": "changed"}}]})
    # Patlat: the definition's line, at the insert's place (scale 1, no turn), as it is.
    piece = {"kind": "line", "a": P(119, 0), "b": P(121, 0)}
    explode = {"operation": "explode", "changes": [
        {"kind": "add", "from": U(13), "geometry": {**piece, "zs": [5, None]}},
        {"kind": "remove", "uid": U(13)}]}
    out.append({"name": "Patlat: bloğun tek ucu kotlu çizgisi olduğu gibi açılır, sorulmaz", "steps": [
        {"op": "captureUid", "id": 13, "as": "direk"},
        {"op": "execute", "input": explode, "result": completed(edited(created=[U(NEXT)], removed=["$uid:direk"])),
         "expect": {"ids": [i for i in IDS if i != 13] + [NEXT], "entities": {
             str(NEXT): {"kind": "line", "id": NEXT, "layerId": "yapi", "attrs": {}, **piece, "za": 5}},
             "revision": "changed"}}]})
    out += more_edit_cases(one_end, cut, first, second, points)
    return out


def more_edit_cases(one_end, cut, first, second, points):
    """The answers on other objects, the hole, the working elevation's own cases."""
    out = []
    # drop takes a Z the object had too: line 1 loses both ends' Zs, and one undo gives them back.
    off = update(1, line_of(BY_ID[1], [None, 20]))
    out.append({"name": "Kot ver (drop): Z'li çizginin kalan kotu da gider; geri al ikisini getirir, yinele götürür",
                "steps": [
        {"op": "execute", "input": with_choice(off, "drop"), "result": completed(edited(changed=[U(1)]), [dropped(1)]),
         "expect": {"entities": {"1": E(1, za=None, zb=None)}, "canUndo": True, "revision": "changed"}},
        {"op": "undo", "returns": "Kot ver", "expect": {"entities": {"1": E(1)}, "canUndo": False, "canRedo": True}},
        {"op": "redo", "returns": "Kot ver", "expect": {"entities": {"1": E(1, za=None, zb=None)}, "canRedo": False}}]})
    out.append({"name": "Kır (work): iki parçanın Z'siz uçları çalışma kotunu alır, öbür uçlar kendi kotunu korur",
                "steps": [
        {"op": "execute", "input": with_choice(cut, "work"),
         "result": completed(edited(changed=[U(1)], created=[U(NEXT)])),
         "expect": {"ids": IDS + [NEXT], "entities": {
             "1": {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, **{k: first[k] for k in ("a", "b")},
                   **line_fields(worked([10, None]))},
             str(NEXT): {"kind": "line", "id": NEXT, "layerId": "yapi", "attrs": {},
                         **{k: second[k] for k in ("a", "b")}, **line_fields(worked([None, 20]))}},
             "revision": "changed"}}]})
    out.append({"name": "Parçaları birleştir (drop): Z'li nokta da kotunu bırakır; nokta ve parçası Z'siz", "steps": [
        {"op": "captureUid", "id": 6, "as": "n6"},
        {"op": "execute", "input": with_choice(points, "drop"),
         "result": completed(edited(changed=[U(5)], removed=["$uid:n6"]), [dropped(1)]),
         "expect": {"ids": [i for i in IDS if i != 6],
                    "entities": {"5": E(5, z=None, parts=[{"p": BY_ID[6]["p"]}])}, "revision": "changed"}}]})
    # Delik ekle: the area's outer ring keeps its Zs; the hole drawn in plan has none.
    hole = square(63, 3, 4)
    holed = {"operation": "holeAdd", "changes": [{"kind": "update", "uid": U(7), "geometry": {
        "kind": "polygon", "pts": BY_ID[7]["pts"], "zs": BY_ID[7]["zs"], "holes": [{"pts": hole}]}}]}
    out.append(ask_case("Delik ekle: Z'li alana Z'siz delik eklenecekse sorulur", holed, 1, [U(7)]))
    out.append({"name": "Delik ekle (work): deliğin köşeleri çalışma kotunu alır, alanın köşeleri kendi kotunda",
                "steps": [
        {"op": "execute", "input": with_choice(holed, "work"), "result": completed(edited(changed=[U(7)])),
         "expect": {"entities": {"7": E(7, holes=[{"pts": hole, "zs": worked([None] * 4)}])},
                    "revision": "changed"}}]})
    # The working elevation: none set is 0; any finite one, below zero too; it comes back with the file.
    for level, name in ((None, "Çalışma kotu verilmemiş projede 0'dır: soru 0'ı söyler, work 0 verir"),
                        (-3.5, "Çalışma kotu sıfırın altında da olur: soru ve work aynı kotu kullanır")):
        z = 0 if level is None else level
        out += own([{"name": name, "steps": [
            ask_step(one_end, 1, [U(2)], level=z),
            {"op": "execute", "input": with_choice(one_end, "work"), "result": completed(edited(changed=[U(2)])),
             "expect": {"entities": {"2": E(2, **line_fields(worked([5, None], z)))}, "revision": "changed"}}]}],
                   setup_at(level))
    out.append({"name": "Çalışma kotu dosyayla gelir: yazılıp yeniden açılan çizimde soru ve work aynı kotu kullanır",
                "steps": [
        {"op": "reopen"},
        {"op": "execute", "input": one_end, "result": asked(1, [U(2)]), "expect": {"ids": IDS, "revision": "same"}},
        {"op": "execute", "input": with_choice(one_end, "work"), "result": completed(edited(changed=[U(2)])),
         "expect": {"entities": {"2": E(2, **line_fields(worked([5, None])))}, "revision": "changed"}}]})
    return out


# ── cad.entities.join ──────────────────────────────────────────────────────────────────────────────────────────

def join_cases():
    joined_pts = [BY_ID[9]["a"], BY_ID[9]["b"], BY_ID[10]["b"]]
    # The meeting vertex takes line 9's end's Z (line 10's start has none); line 10's end has none.
    zs = [BY_ID[9]["za"], BY_ID[9]["zb"], None]
    inp = {"uids": [U(9), U(10)]}

    def joined(how, warnings=()):
        polyline = {"kind": "polyline", "id": 9, "layerId": "yapi", "attrs": {}, "pts": joined_pts}
        if how == "work":
            polyline["zs"] = worked(zs)
        return {"name": f"Birleştir ({how}): " + ("Z'siz uç çalışma kotunu alır, buluşma köşesi Z'li ucun kotunda"
                                                   if how == "work" else "çoklu çizgi Z'siz yazılır ve söylenir"),
                "steps": [
                    {"op": "captureUid", "id": 10, "as": "u10"},
                    {"op": "execute", "input": with_choice(inp, how),
                     "result": completed(edited(changed=[U(9)], removed=["$uid:u10"]), warnings),
                     "expect": {"ids": [i for i in IDS if i != 10], "entities": {"9": polyline},
                                "revision": "changed", "canUndo": True}}]}

    return own([ask_case("Birleştir: Z'li çizgiyle Z'siz çizgi uç uca birleşecekse sorulur, hiçbir şey yazılmaz",
                         inp, 1, [U(9)]),
                joined("work"), joined("drop", [dropped(1)])])


# ── cad.areas.edit ─────────────────────────────────────────────────────────────────────────────────────────────

def areas_cases():
    inp = {"work": {"kind": "partsJoin", "ids": [U(7), U(8)]}}
    output = {"revision": "$current", "changed": [U(7)], "created": [], "removed": ["$uid:a8"], "result": [U(7)],
              "objects": 2, "pieces": 2, "size": 200, "more": 0, "sizes": []}

    def joined(how, warnings=()):
        if how == "work":
            area = E(7, parts=[{"pts": BY_ID[8]["pts"], "zs": worked([None] * 4)}])
        else:
            area = E(7, zs=None, parts=[{"pts": BY_ID[8]["pts"]}])
        return {"name": "Parçaları birleştir (" + how + "): " + (
            "Z'siz alanın köşeleri çalışma kotunu alır" if how == "work" else "alan Z'siz yazılır ve söylenir"),
                "steps": [
                    {"op": "captureUid", "id": 8, "as": "a8"},
                    {"op": "execute", "input": with_choice(inp, how), "result": completed(output, warnings),
                     "expect": {"ids": [i for i in IDS if i != 8], "entities": {"7": area}, "revision": "changed",
                                "canUndo": True}}]}

    return own([ask_case("Parçaları birleştir: Z'li alanla Z'siz alan tek alan olacaksa sorulur", inp, 1, [U(7)]),
                joined("work"), joined("drop", [dropped(1)])])


# ── cad.objects.derive ─────────────────────────────────────────────────────────────────────────────────────────

def derive_cases():
    inp = {"layerId": "yapi", "work": {"kind": "polygonize", "lines": [U(11), U(12)], "attribute": "Ad"}}
    # The region has no label: written blank, counted as skipped.
    output = {"ids": [NEXT], "uids": [U(NEXT)], "skipped": 1, "many": 0, "existing": 0, "revision": "$current"}

    def derived(how, warnings=()):
        zs = worked([LEVEL, LEVEL, None, None]) if how == "work" else None
        return {"name": "Toplu alan (" + how + "): " + (
            "bölgenin bütün köşeleri kotlu: Z'sizler çalışma kotunda" if how == "work"
            else "bölge Z'siz yazılır ve söylenir"),
                "steps": [{"op": "execute", "input": with_choice(inp, how), "result": completed(output, warnings),
                           "expect": {"ids": IDS + [NEXT], "fields": {str(NEXT): {"kind": "polygon", "zs": zs}},
                                      "revision": "changed", "canUndo": True}}]}

    return own([ask_case("Toplu alan: Z'li ve Z'siz çizgilerin kapattığı bölge sorulur; yeni bölgenin kaynağı yok",
                         inp, 1, ()),
                derived("work"), derived("drop", [dropped(1)])])


FILES = [
    ("cad.entities.edit.mixed.json", "cad.entities.edit", "Nesneleri düzenle: Z'li ve Z'siz köşe bir nesnede",
     edit_cases),
]
NOTE = ("ADR 9407 §4: Z'li ve Z'siz köşeyi bir nesnede birleştirecek yazım sessizce karar vermez. mixedDimensions "
        "yoksa sorulur (needs_input, mixed_dimensions, yolu mixedDimensions, kaynak nesnelerin kimlikleri bir kez); "
        "work Z'siz köşelere projenin çalışma kotunu verir, drop nesneyi Z'siz yazar ve elevation_lost ile kaç nesne "
        "olduğunu söyler. Zaten karışık nesneden yapılan ve bloğun patlatılan nesneleri sorulmaz. Kurulumun çalışma "
        "kotu 12.5. scripts/fixtures/mixed_dimensions_cases.py yazar, KentOS kodu olmadan.")


def main():
    check = "--check" in sys.argv[1:]
    stale = []
    total = 0
    for name, command, title, make in FILES:
        cases = make()
        total += len(cases)
        doc = {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1,
               "title": title, "note": NOTE, "setup": SETUP, "cases": cases}
        text = json.dumps(xyz_wire.wire(doc), ensure_ascii=False, indent=1) + "\n"
        path = OUT / name
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(name)
        else:
            path.write_text(text, encoding="utf-8")
    if stale:
        sys.exit("eski: " + ", ".join(stale) + "; python3 scripts/fixtures/mixed_dimensions_cases.py ile yazın")
    print(f"{total} durum " + ("aynı" if check else "yazıldı") + f" ({len(FILES)} dosya)")


if __name__ == "__main__":
    main()
