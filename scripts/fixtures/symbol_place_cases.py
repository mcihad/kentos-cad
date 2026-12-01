"""The shared cases of cad.symbols.place (Sembol yerleştir, docs/adr/9377).

    python3 scripts/fixtures/symbol_place_cases.py           # writes the file
    python3 scripts/fixtures/symbol_place_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.symbols.place.json. The checks, their order, codes, paths and messages are written here
by hand from the ADR; the layer's and the revision's are every create command's (cad.north.create's cases). What the
command makes is worked out here without KentOS code:

- as the library's symbol, a point per place with the symbol's id and `symbolPlace` {size, unit, angle (left out
  when 0)}, the given values as its attributes;
- as a drawing, the project's symbols drawn by their layers' rules: a square of size s is the ring (−s/2, −s/2),
  (s/2, −s/2), (s/2, s/2), (−s/2, s/2), its fill a solid hatch and its stroke a closed polyline; an SVG drawing's
  viewBox fitted into the box s high (y turned up, the box's middle the place); a text of the layer's size at its
  offset, aligned at its anchor; every symbol millimetre m metres (paper: size / the symbol's size × the drawing's
  scale / 1000; ground: size / the symbol's size), turned by the angle and moved to the place; a line width the size's
  share on paper;
- as a block, the same objects unturned at the origin, one definition named “Sembol <id> <size> mm”, inserted at each
  place turned (radians).

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import copy
import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in the tree
from affine_reference import assert_no_negative_zero  # noqa: E402  (beside this file)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
X, Y = 487000, 4420000
PLOT = 100
style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}

TREE = "genel.nokta.doga.agac"
SQUARE = "proje.isaret.kare"
PICTURED = "proje.isaret.resimli"
ARROW = "proje.isaret.ok"
SQUARE_SYMBOL = {"type": "marker", "layers": [
    {"type": "shape", "shape": "square", "size": 4, "fill": "#FF0000", "stroke": "#000000", "strokeWidth": 0.4},
    {"type": "text", "text": {"expr": "[No]", "fallback": "?"}, "size": 2, "color": "#000000", "offset": [0, -3],
     "anchor": "top"},
]}
PICTURED_SYMBOL = {"type": "marker", "layers": [
    {"type": "shape", "shape": "square", "size": 2, "fill": "#00FF00"},
    {"type": "raster", "asset": "proje.resim", "size": 2},
]}
ARROW_SYMBOL = {"type": "marker", "layers": [{"type": "svg", "asset": "proje.svg.yari", "size": 10, "fill": "#3E8E41"}]}
HALF = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path fill="currentColor" d="M0 0H100V50H0Z"/></svg>'
ITEMS = [
    {"kind": "symbol", "id": SQUARE, "name": "Kare işaret", "path": ["Proje"], "symbol": SQUARE_SYMBOL},
    {"kind": "symbol", "id": PICTURED, "name": "Resimli işaret", "path": ["Proje"], "symbol": PICTURED_SYMBOL},
    {"kind": "symbol", "id": ARROW, "name": "Yarım kare", "path": ["Proje"], "symbol": ARROW_SYMBOL},
    {"kind": "asset", "id": "proje.svg.yari", "name": "yari", "path": ["Proje"], "format": "svg", "data": HALF,
     "width": 100, "height": 100},
]


def layer(i, name, visible=True, locked=False, kind="layer", children=()):
    return {"id": i, "name": name, "type": kind, "visible": visible, "locked": locked, "expanded": True, "style": style,
            "children": list(children)}


def plain(v):
    if isinstance(v, float) and v == 0:
        return 0
    return int(v) if float(v).is_integer() else v


def P(x, y):
    return {"x": plain(x), "y": plain(y)}


ENTITIES = [{"kind": "line", "id": 3, "layerId": "isaret", "attrs": {}, "a": P(X, Y), "b": P(X + 10, Y)}]
IDS = [e["id"] for e in ENTITIES]
NEXT = 4
SETUP = {
    "format": "kentos.document", "version": 1, "name": "Sembol yerleştir",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg", "plotScale": PLOT,
                 "workspace": "cad", "drawingFont": "barlow"},
    "origin": {"x": X, "y": Y},
    "layers": [layer("isaret", "İşaret"), layer("kilitli", "Kilitli", locked=True), layer("gizli", "Gizli", visible=False),
               layer("grup", "Grup", kind="group", children=[layer("alt", "Alt")])],
    "activeLayer": "isaret", "entities": ENTITIES, "styles": {"items": ITEMS, "categories": []},
}
UNCHANGED = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
AT = (X + 10, Y + 10)


def inp(symbol, at=(AT,), size=3.0, layer_id="isaret", **extra):
    return {"layerId": layer_id, "symbol": symbol, "at": [P(*p) for p in at], "size": plain(size), **extra}


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    return {"status": "failed", "error": {"code": code, "message": message, "path": path}}


def point(eid, at, symbol, size, unit="paper", angle=0.0, layer_id="isaret", attrs=None, color=None):
    place = {"size": plain(size), "unit": unit}
    if angle:
        place["angle"] = plain(angle)
    e = {"kind": "point", "id": eid, "layerId": layer_id}
    if color is not None:
        e["color"] = color
    e.update({"attrs": attrs or {}, "symbol": symbol, "symbolPlace": place, "p": P(*at)})
    return e


def symbol_case(name, input_, points, warnings=(), setup=None):
    ids = [NEXT + i for i in range(len(points))]
    out = {"uids": ["$uid"] * len(points), "ids": ids, "revision": "$current"}
    expect = {"ids": IDS + ids, "entities": {str(i): p for i, p in zip(ids, points)}, "canUndo": True, "dirty": True,
              "revision": "changed"}
    case = {"name": name, "steps": [
        {"op": "execute", "input": input_, "result": completed(out, warnings), "expect": expect},
        {"op": "undo", "returns": "Sembol yerleştir", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}}]}
    if setup is not None:
        case["setup"] = setup
    return case


def refused(name, input_, code, message, path, non_finite=None):
    step = {"op": "execute", "input": input_}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = failed(code, message, path)
    step["expect"] = UNCHANGED
    return {"name": name, "steps": [step]}


# ── The drawing, worked out from the layers' rules ─────────────────────────


def placer(at, metres_per_mm, angle):
    s, c = math.sin(math.radians(angle)), math.cos(math.radians(angle))

    def place(p):
        x, y = p[0] * metres_per_mm, p[1] * metres_per_mm
        return (at[0] + c * x - s * y, at[1] + s * x + c * y)
    return place


def square_objects(at, size_mm, natural, angle=0.0, unit="paper", values=None, layer_id="isaret", color=None):
    """The square symbol's drawing: its fill (a hatch), its stroke (a closed polyline), its text."""
    m = size_mm / natural * PLOT / 1000.0 if unit == "paper" else size_mm / natural
    share = size_mm / natural if unit == "paper" else size_mm / natural * 1000.0 / PLOT
    place = placer(at, m, angle)
    r = 2.0
    ring = [place(p) for p in [(-r, -r), (r, -r), (r, r), (-r, r)]]
    base = {"layerId": layer_id, "attrs": {}}
    own = (lambda c: color or c)
    hatch = {"kind": "hatch", **base, "color": own("#ff0000"), "ring": [P(*p) for p in ring],
             "pattern": {"type": "solid", "angle": 0, "spacing": 1}}
    line = {"kind": "polyline", **base, "color": own("#000000"), "lineWeight": plain(0.4 * share),
            "pts": [P(*p) for p in ring], "closed": True}
    text = {"kind": "text", **base, "color": own("#000000"), "p": P(*place((0.0, -3.0))),
            "text": (values or {}).get("No", "?"), "height": plain(2.0 * m), "rotation": plain(angle), "align": "topCenter"}
    return [hatch, line, text]


def half_objects(at, size_mm, angle=0.0):
    """The SVG symbol's drawing: the drawing's top half, filled in the symbol's colour."""
    m = size_mm / 10.0 * PLOT / 1000.0
    place = placer(at, m, angle)
    k = 10.0 / 100.0
    ring = [place(((x - 50.0) * k, -(y - 50.0) * k)) for x, y in [(0, 0), (100, 0), (100, 50), (0, 50)]]
    return [{"kind": "hatch", "layerId": "isaret", "attrs": {}, "color": "#3e8e41", "ring": [P(*p) for p in ring],
             "pattern": {"type": "solid", "angle": 0, "spacing": 1}}]


def with_ids(objects, first):
    return {str(first + i): {**o, "id": first + i} for i, o in enumerate(objects)}


def drawn_case(name, input_, objects, warnings=(), left_out=()):
    ids = [NEXT + i for i in range(len(objects))]
    out = {"uids": ["$uid"] * len(objects), "ids": ids}
    if left_out:
        out["leftOut"] = list(left_out)
    out["revision"] = "$current"
    return {"name": name, "steps": [
        {"op": "execute", "input": input_, "result": completed(out, warnings),
         "expect": {"ids": IDS + ids, "entities": with_ids(objects, NEXT), "canUndo": True, "dirty": True,
                    "revision": "changed"}, "within": 1e-9},
        {"op": "undo", "returns": "Sembol yerleştir", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}}]}


def block_def(size_mm, natural):
    objects = square_objects((0.0, 0.0), size_mm, natural)
    return {"name": f"Sembol {SQUARE} {plain(size_mm)} mm", "base": P(0, 0),
            "entities": [{**o, "id": i + 1} for i, o in enumerate(objects)],
            "description": f"Sembol yerleştir: “{SQUARE}”"}


def insert(eid, at, angle, block="$any"):
    return {"kind": "insert", "id": eid, "layerId": "isaret", "attrs": {}, "block": block, "p": P(*at), "scale": 1,
            "rotation": plain(math.radians(angle))}


def not_finite_point(whose, axis):
    name = "doğu (Y)" if axis == "x" else "kuzey (X)"
    return f"{whose} {name} değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin."


def cases():
    two = (AT, (X + 30, Y + 10))
    out = [
        symbol_case("Ağaç, kâğıtta 3 mm, 30° dönük; adım “Sembol yerleştir”", inp(TREE, angle=30),
                    [point(NEXT, AT, TREE, 3, angle=30)]),
        symbol_case("Aynı sembolün iki yeri", inp(TREE, at=two, size=6),
                    [point(NEXT, two[0], TREE, 6), point(NEXT + 1, two[1], TREE, 6)]),
        symbol_case("Gerçek boyda 2,5 m", inp(TREE, size=2.5, unit="world"), [point(NEXT, AT, TREE, 2.5, unit="world")]),
        symbol_case("Saat yönünde 90°", inp(TREE, angle=-90), [point(NEXT, AT, TREE, 3, angle=-90)]),
        symbol_case("Değerler noktanın öznitelikleri olur", inp(SQUARE, attrs={"No": "12"}),
                    [point(NEXT, AT, SQUARE, 3, attrs={"No": "12"})]),
        symbol_case("Renk verilmiş", inp(TREE, color="#E5484D"), [point(NEXT, AT, TREE, 3, color="#E5484D")]),
        symbol_case("Projenin kitaplığındaki sembol", inp(ARROW, size=8), [point(NEXT, AT, ARROW, 8)]),
        symbol_case("Kitaplıkta olmayan kimlik uyarıyla yazılır", inp("yok.sembol"), [point(NEXT, AT, "yok.sembol", 3)],
                    warnings=[{"code": "symbol_not_found",
                               "message": "“yok.sembol” sembolü projenin ve KentOS'un kitaplığında bulunamadı; kimliğiyle yazıldı.",
                               "path": "symbol"}]),
        symbol_case("Gizli katmana uyarıyla", inp(TREE, layer_id="gizli"), [point(NEXT, AT, TREE, 3, layer_id="gizli")],
                    warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
        symbol_case("Grubun içindeki katmana", inp(TREE, layer_id="alt"), [point(NEXT, AT, TREE, 3, layer_id="alt")]),
        drawn_case("Çizim olarak: kare dolgu, çerçeve ve yazı; 1:100'de kâğıtta 8 mm", inp(SQUARE, size=8, **{"as": "drawing"}),
                   square_objects(AT, 8.0, 4.0)),
        drawn_case("Çizim olarak 90° dönük, değişken yazı verilen değerle", inp(SQUARE, size=8, angle=90, attrs={"No": "7"},
                                                                                **{"as": "drawing"}),
                   square_objects(AT, 8.0, 4.0, angle=90, values={"No": "7"})),
        drawn_case("Çizim olarak gerçek boyda 2 m", inp(SQUARE, size=2, unit="world", **{"as": "drawing"}),
                   square_objects(AT, 2.0, 4.0, unit="world")),
        drawn_case("Çizim olarak renk her nesnenin olur", inp(SQUARE, size=8, color="#0000FF", **{"as": "drawing"}),
                   square_objects(AT, 8.0, 4.0, color="#0000FF")),
        drawn_case("Çizim olarak SVG çizimi kutuya oturur, sembolün rengiyle", inp(ARROW, size=10, **{"as": "drawing"}),
                   half_objects(AT, 10.0)),
        drawn_case("Resim katmanının çizimi yok: uyarı ve leftOut", inp(PICTURED, size=4, **{"as": "drawing"}),
                   [{"kind": "hatch", "layerId": "isaret", "attrs": {}, "color": "#00ff00",
                     "ring": [P(*p) for p in [(AT[0] - 0.2, AT[1] - 0.2), (AT[0] + 0.2, AT[1] - 0.2),
                                              (AT[0] + 0.2, AT[1] + 0.2), (AT[0] - 0.2, AT[1] + 0.2)]],
                     "pattern": {"type": "solid", "angle": 0, "spacing": 1}}],
                   warnings=[{"code": "symbol_part_left_out",
                              "message": "Sembolün çizim nesnesi olmayan parçaları çizilmedi: resim katmanı.", "path": "symbol"}],
                   left_out=["resim katmanı"]),
    ]
    # As a block: the definition added, two inserts turned.
    defn = block_def(8.0, 4.0)
    ids = [NEXT, NEXT + 1]
    out.append({"name": "Blok olarak: tanım aynı adımda eklenir, her yere döndürülerek yerleştirilir", "steps": [
        {"op": "execute", "input": inp(SQUARE, at=two, size=8, angle=45, **{"as": "block"}),
         "result": completed({"uids": ["$uid", "$uid"], "ids": ids, "block": "$any", "added": True, "revision": "$current"}),
         "expect": {"ids": IDS + ids, "blocks": [defn], "entities": {str(NEXT): insert(NEXT, two[0], 45),
                                                                     str(NEXT + 1): insert(NEXT + 1, two[1], 45)}},
         "within": 1e-9},
        {"op": "undo", "returns": "Sembol yerleştir", "expect": {"ids": IDS, "blocks": []}}]})
    out.append({"name": "İkinci yerleştirme aynı boyda çizimin bloğunu kullanır", "steps": [
        {"op": "execute", "input": inp(SQUARE, size=8, **{"as": "block"}), "result": "$any"},
        {"op": "execute", "input": inp(SQUARE, at=((X + 50, Y),), size=8, **{"as": "block"}),
         "result": completed({"uids": ["$uid"], "ids": [NEXT + 1], "block": "$any", "revision": "$current"}),
         "expect": {"ids": IDS + [NEXT, NEXT + 1], "blocks": [defn]}, "within": 1e-9}]})
    out.append({"name": "Plan: yazılacak noktalar (yuvası 0); hiçbir şey yazılmaz", "steps": [
        {"op": "plan", "input": inp(TREE, angle=30),
         "result": completed({"entities": [point(0, AT, TREE, 3, angle=30)], "revision": "$current"}), "expect": UNCHANGED}]})
    size_message = "Sembolün boyu 0'dan büyük ve en çok {most} {unit} olmalı; {given} verildi."
    out += [
        refused("Yer yok", inp(TREE, at=()), "invalid_input",
                "Sembolün konacağı 1 ile 10000 arası yer verin; 0 verildi.", "at"),
        refused("Yeri sonlu değil", inp(TREE), "not_finite", not_finite_point("Sembolün yerinin", "x"), "at[0].x",
                {"at[0].x": "NaN"}),
        refused("Boy sonlu değil", inp(TREE), "not_finite",
                "Sembolün boyu sonlu bir sayı değil (NaN ya da sonsuz). Boyu sonlu bir sayıyla verin.", "size", {"size": "NaN"}),
        refused("Dönüş sonlu değil", inp(TREE, angle=1), "not_finite",
                "Sembolün dönüşü sonlu bir sayı değil (NaN ya da sonsuz). Dönüşü derece olarak sonlu bir sayıyla verin.", "angle",
                {"angle": "Infinity"}),
        refused("Boy sıfır", inp(TREE, size=0), "invalid_symbol_size",
                size_message.format(most=1000, unit="mm (kâğıtta)", given=0), "size"),
        refused("Kâğıtta 1000 mm'den büyük", inp(TREE, size=1500), "invalid_symbol_size",
                size_message.format(most=1000, unit="mm (kâğıtta)", given=1500), "size"),
        refused("Gerçek boyda 100 000 m'den büyük", inp(TREE, size=200000, unit="world"), "invalid_symbol_size",
                size_message.format(most=100000, unit="m", given=200000), "size"),
        refused("Çizgi sembolü konmaz", inp("temel.cizgi.surekli"), "not_a_point_symbol",
                "Yalnız nokta sembolü (işaret) yerleştirilir; çizgi ve alan sembolleri bir nesneye verilir.", "symbol"),
        refused("Çizim olarak kitaplıkta olmayan sembol", inp("yok.sembol", **{"as": "drawing"}), "unknown_symbol",
                "“yok.sembol” sembolü projenin kitaplığında da KentOS'un kitaplığında da yok; kitaplıktan bir sembol seçin.",
                "symbol"),
        refused("Blok olarak kitaplıkta olmayan sembol", inp("yok.sembol", **{"as": "block"}), "unknown_symbol",
                "“yok.sembol” sembolü projenin kitaplığında da KentOS'un kitaplığında da yok; kitaplıktan bir sembol seçin.",
                "symbol"),
        refused("Beklenen sürüm sayı değil", inp(TREE, expectedRevision="on iki"), "invalid_revision", INVALID_REVISION,
                "expectedRevision"),
        refused("Olmayan katman", inp(TREE, layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
        refused("Grup katman değil", inp(TREE, layer_id="grup"), "not_a_layer",
                "“Grup” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", inp(TREE, layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId"),
        {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
            {"op": "captureRevision", "as": "old"},
            {"op": "execute", "input": inp(TREE), "result": "$any"},
            {"op": "execute", "input": inp(TREE, at=((X + 30, Y),), expectedRevision="$old"),
             "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT, "path": "expectedRevision",
                                                        "revision": "$current"}}}]},
    ]
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.symbols.place", "commandVersion": 1,
            "title": "Sembol yerleştir",
            "note": "Written by scripts/fixtures/symbol_place_cases.py from docs/adr/9377; do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def main() -> int:
    doc = build()
    assert_no_negative_zero(doc, "cad.symbols.place")
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    path = OUT / "cad.symbols.place.json"
    if "--check" in sys.argv[1:]:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print(f"cad.symbols.place durumları güncel: {len(doc['cases'])} durum.")
        return 0
    path.write_text(text, encoding="utf-8")
    print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
