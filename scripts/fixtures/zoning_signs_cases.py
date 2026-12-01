#!/usr/bin/env python3
"""The shared cases of `cad.zoning.symbols.place` (İmar sembolü, docs/adr/9378), without KentOS code.

    python3 scripts/fixtures/zoning_signs_cases.py           # writes fixtures/commands/v1/cad.zoning.symbols.place.json
    python3 scripts/fixtures/zoning_signs_cases.py --check   # writes nothing; compares

The drawing is cad.zoning.check's (scripts/fixtures/zoning_check_cases.py `setup`): the profile `imar-plani`'s layers,
square decision areas. What the command writes, by hand from the ADR:

- a point per area on the given layer, its symbol the kind's MPYY sign, `symbolOf` its area's persistent id and its
  attributes the area's;
- `symbolPlace` {size, unit paper, angle} only when a size or a turn is given;
- without places, the area's inner point (a square's centre: the point farthest inside it) moved by the kind's offset
  in sign sizes (Yerleşim (0, 0.6), TAKS/KAKS (0, −0.6), Emsal (0, −1.5), Yençok (0, −2.2)), a sign
  size the given paper size (else the library's 18 mm) × the drawing's scale / 1000;
- without areas, every decision area of the drawing that has no sign of the kind bound to it, the rest counted
  (`skipped`);
- docs/adr/9383: Plan notu (0, −2.65) and Fonksiyon adı (0, 1.45) as the others; Yol genişliği on a road axis of the
  profile's Yollar: at the middle of its length, turned along it so its text reads upright (−90°, 90°], its
  `symbolPlace` written when the turn is not 0 (its size the library's text, 3.5 mm), the axis's attributes.
- docs/adr/9399: TAKS and KAKS are one sign, TAKS/KAKS (`taksKaks`, the split circle with TAKS over KAKS); an input's
  `taks` or `kaks` of before places it.
"""

import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.symbols.place.json"
X0, Y0 = zc.X0, zc.Y0
SIGN = {"settlement": "mpyy.uip.yapi-duzeni.kat-adedi", "taksKaks": "mpyy.uip.yapi-duzeni.taks-kaks",
        "emsal": "mpyy.uip.yapi-duzeni.emsal",
        "height": "mpyy.uip.yapi-duzeni.bina-yuksekligi", "planNote": "genel.nokta.imar.plan-notu",
        "functionName": "genel.nokta.imar.fonksiyon-adi", "roadWidth": "genel.nokta.imar.yol-genisligi"}
OFFSET = {"settlement": (0.0, 0.6), "taksKaks": (0.0, -0.6), "emsal": (0.0, -1.5),
          "height": (0.0, -2.2), "planNote": (0.0, -2.65), "functionName": (0.0, 1.45)}
LABEL = {"settlement": "Yerleşim", "taksKaks": "TAKS/KAKS", "emsal": "Emsal", "height": "Yençok",
         "planNote": "Plan notu", "functionName": "Fonksiyon adı"}
# The road width's text, mm on paper (the general library's sign).
ROAD_TEXT_MM = 3.5
LIBRARY_MM = 18.0
PLOT = 1000.0

A_ATTRS = dict(Plan="P1", Nizam="A", KatAdedi="3", OnCekme="5", YanCekme="3", TAKS="0.30", KAKS="0.90")
B_ATTRS = dict(Plan="P1", Nizam="B", KatAdedi="4", OnCekme="5", YanCekme="0", TAKS="0.40", KAKS="1.60")
OBJECTS = [
    zc.plan("P1", (0, 0, 200, 100)),
    zc.karar("K1", (0, 0, 100, 100), "konut", **A_ATTRS),
    zc.karar("K2", (100, 0, 200, 100), "ticaret", **B_ATTRS),
]
BASE = zc.setup(OBJECTS)
# A layer for the signs, one locked, beside the profile's.
BASE["layers"].append(zc.node("isaret", "İmar sembolleri"))
BASE["layers"].append({**zc.node("kilitli", "Kilitli"), "locked": True})
BASE["layers"].append({**zc.node("gizli", "Gizli"), "visible": False})
IDS = [e["id"] for e in BASE["entities"]]
NEXT = len(IDS) + 1
PLAN_UID, K1, K2 = zc.uid(1), zc.uid(2), zc.uid(3)
AREA_ATTRS = {K1: {"KararKimlik": "K1", "Kullanim": "konut", **A_ATTRS},
              K2: {"KararKimlik": "K2", "Kullanim": "ticaret", **B_ATTRS}}
CENTRE = {K1: (50.0, 50.0), K2: (150.0, 50.0)}
UNCHANGED = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."


def plain(v):
    if isinstance(v, float) and v == 0:
        return 0
    return int(v) if float(v).is_integer() else v


def P(x, y):
    return {"x": plain(x), "y": plain(y)}


def inp(kind, areas=None, at=None, layer_id="isaret", **extra):
    out = {"layerId": layer_id, "kind": kind}
    if areas is not None:
        out["areas"] = list(areas)
    if at is not None:
        out["at"] = [P(X0 + x, Y0 + y) for x, y in at]
    out.update(extra)
    return out


def sign(eid, kind, area, at, size=None, angle=None, layer_id="isaret"):
    e = {"kind": "point", "id": eid, "layerId": layer_id, "attrs": AREA_ATTRS[area], "symbol": SIGN[kind],
         "symbolOf": area, "p": P(X0 + at[0], Y0 + at[1])}
    if size is not None or (angle is not None and angle != 0):
        place = {"size": plain(size if size is not None else LIBRARY_MM), "unit": "paper"}
        if angle:
            place["angle"] = plain(angle)
        e["symbolPlace"] = place
    return e


def default_at(kind, area, size=None):
    ground = (size if size is not None else LIBRARY_MM) * PLOT / 1000.0
    cx, cy = CENTRE[area]
    dx, dy = OFFSET[kind]
    return (cx + dx * ground, cy + dy * ground)


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


def written(name, input_, signs, skipped=0, warnings=(), setup=None):
    ids = [NEXT + i for i in range(len(signs))]
    out = {"uids": ["$uid"] * len(signs), "ids": ids, "areas": [s["symbolOf"] for s in signs]}
    if skipped:
        out["skipped"] = skipped
    out["revision"] = "$current"
    expect = {"ids": IDS + ids, "entities": {str(i): {**s, "id": i} for i, s in zip(ids, signs)}, "canUndo": True,
              "dirty": True, "revision": "changed"}
    case = {"name": name, "steps": [
        {"op": "execute", "input": input_, "result": completed(out, warnings), "expect": expect, "within": 1e-9},
        {"op": "undo", "returns": "İmar sembolü", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}}]}
    if setup is not None:
        case["setup"] = setup
    return case


def refused(name, input_, code, message, path, non_finite=None, setup=None):
    step = {"op": "execute", "input": input_}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = failed(code, message, path)
    step["expect"] = UNCHANGED
    case = {"name": name, "steps": [step]}
    if setup is not None:
        case["setup"] = setup
    return case


def not_finite_point(whose, axis):
    name = "doğu (Y)" if axis == "x" else "kuzey (X)"
    return f"{whose} {name} değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin."


def cases():
    out = []
    at = (30.0, 40.0)
    out.append(written("Yerleşim sembolü tıklanan yere, alanın değerleriyle ona bağlı; adım “İmar sembolü”",
                       inp("settlement", [K1], [at]), [sign(NEXT, "settlement", K1, at)]))
    for kind in ["settlement", "taksKaks", "emsal", "height", "planNote", "functionName"]:
        out.append(written(f"{LABEL[kind]}: yer verilmezse alanın iç noktası ve türün kaydırması",
                           inp(kind, [K2]), [sign(NEXT, kind, K2, default_at(kind, K2))]))
    out.append(written("Kâğıtta 10 mm, 30° dönük: kendi boyu ve dönüşü", inp("taksKaks", [K1], size=10.0, angle=30.0),
                       [sign(NEXT, "taksKaks", K1, default_at("taksKaks", K1, 10.0), size=10.0, angle=30.0)]))
    out.append(written("Yalnız dönüş: boyu kitaplığın 18 mm'si", inp("taksKaks", [K1], [at], angle=-45.0),
                       [sign(NEXT, "taksKaks", K1, at, angle=-45.0)]))
    # docs/adr/9399: an input's kind of before, one sign now.
    for old in ["taks", "kaks"]:
        out.append(written(f"Eski “{old}” türü TAKS/KAKS sembolünü koyar", inp(old, [K1], [at]),
                           [sign(NEXT, "taksKaks", K1, at)]))
    out.append(written("İki alana iki yer", inp("settlement", [K1, K2], [(20, 20), (120, 20)]),
                       [sign(NEXT, "settlement", K1, (20, 20)), sign(NEXT + 1, "settlement", K2, (120, 20))]))
    out.append(written("Toplu: her karar alanına", inp("settlement"),
                       [sign(NEXT, "settlement", K1, default_at("settlement", K1)),
                        sign(NEXT + 1, "settlement", K2, default_at("settlement", K2))]))
    out.append(written("Yer alanın dışında: yine konur, uyarıyla", inp("emsal", [K1], [(150.0, 50.0)]),
                       [sign(NEXT, "emsal", K1, (150.0, 50.0))],
                       warnings=[{"code": "symbol_outside_area",
                                  "message": "1. sembolün yeri bağlı olduğu karar alanının dışında; yine kondu, İmar planı denetimi söyler.",
                                  "path": "at[0]"}]))
    out.append(written("Gizli katmana uyarıyla", inp("settlement", [K1], [at], layer_id="gizli"),
                       [sign(NEXT, "settlement", K1, at, layer_id="gizli")],
                       warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]))
    # Toplu again: the area with a sign of the kind is left out and counted.
    out.append({"name": "Toplu ikinci kez: işaretli alan atlanır ve sayılır", "steps": [
        {"op": "execute", "input": inp("taksKaks", [K1], [at]), "result": "$any"},
        {"op": "execute", "input": inp("taksKaks"),
         "result": completed({"uids": ["$uid"], "ids": [NEXT + 1], "areas": [K2], "skipped": 1, "revision": "$current"}),
         "expect": {"ids": IDS + [NEXT, NEXT + 1],
                    "entities": {str(NEXT + 1): {**sign(NEXT + 1, "taksKaks", K2, default_at("taksKaks", K2)),
                                                 "id": NEXT + 1}}},
         "within": 1e-9},
        {"op": "execute", "input": inp("taksKaks"),
         "result": failed("invalid_input",
                          "TAKS/KAKS sembolü konacak karar alanı yok: her karar alanında zaten var ya da çizimde karar alanı yok.",
                          "areas"),
         "expect": {"ids": IDS + [NEXT, NEXT + 1]}}]})
    out.append({"name": "Plan: yazılacak semboller (yuvası 0) ve alanları; hiçbir şey yazılmaz", "steps": [
        {"op": "plan", "input": inp("settlement", [K1], [at]),
         "result": completed({"entities": [{**sign(0, "settlement", K1, at)}], "areas": [K1], "revision": "$current"}),
         "expect": UNCHANGED}]})
    out += [
        refused("Aynı alan iki kez", inp("settlement", [K1, K1]), "invalid_input", f"“{K1}” alanı iki kez verildi.",
                "areas[1]"),
        refused("Kimlik UUID değil", inp("settlement", ["K1"]), "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir.", "areas[0]"),
        refused("Olmayan nesne", inp("settlement", [zc.uid(99)]), "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok.", "areas[0]"),
        refused("Plan sınırı karar alanı değil", inp("settlement", [PLAN_UID]), "not_a_decision",
                "Nesne imar planının karar katmanında bir alan değil; sembol karar alanlarına verilir.", "areas[0]"),
        refused("Yer sayısı alan sayısına eşit değil", inp("settlement", [K1, K2], [at]), "invalid_input",
                "Her alana bir yer verin: 2 alan, 1 yer.", "at"),
        refused("Yer sonlu değil", inp("settlement", [K1], [at]), "not_finite", not_finite_point("Sembolün yerinin", "x"),
                "at[0].x", {"at[0].x": "NaN"}),
        refused("Boy sonlu değil", inp("settlement", [K1], size=10.0), "not_finite",
                "Sembolün boyu sonlu bir sayı değil (NaN ya da sonsuz). Boyu kâğıt milimetresi olarak sonlu bir sayıyla verin.",
                "size", {"size": "NaN"}),
        refused("Boy sıfır", inp("settlement", [K1], size=0), "invalid_symbol_size",
                "Sembolün boyu 0'dan büyük ve en çok 1000 mm (kâğıtta) olmalı; 0 verildi.", "size"),
        refused("Dönüş sonlu değil", inp("settlement", [K1], angle=1.0), "not_finite",
                "Sembolün dönüşü sonlu bir sayı değil (NaN ya da sonsuz). Dönüşü derece olarak sonlu bir sayıyla verin.",
                "angle", {"angle": "Infinity"}),
        refused("Beklenen sürüm sayı değil", inp("settlement", [K1], expectedRevision="on iki"), "invalid_revision",
                INVALID_REVISION, "expectedRevision"),
        refused("Olmayan katman", inp("settlement", [K1], layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
        refused("Grup katman değil", inp("settlement", [K1], layer_id="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", inp("settlement", [K1], layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId"),
    ]
    without = copy.deepcopy(zc.setup([zc.plan("P1", (0, 0, 200, 100))], classes=("plan-siniri",)))
    without["layers"].append(zc.node("isaret", "İmar sembolleri"))
    no_layer = refused("Karar alanları katmanı yok", inp("settlement"), "layer_not_found",
                       "“İmar planı › Karar alanları” katmanı yok; imar-plani profilini uygulayın (cad.profiles.apply).",
                       None, setup=without)
    no_layer["steps"][0]["expect"] = {**UNCHANGED, "ids": [1]}
    out.append(no_layer)
    out += road_cases()
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": inp("settlement", [K1], [at]), "result": "$any"},
        {"op": "execute", "input": inp("taksKaks", [K1], [at], expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT, "path": "expectedRevision",
                                                    "revision": "$current"}}}]})
    return out


def road_cases():
    """docs/adr/9383: a road width on the profile's road axes."""
    import math
    roads = OBJECTS + [zc.road("Y1", [(0, -10), (200, -10)], "15"), zc.road("Y2", [(210, 0), (210, 100)], "10"),
                       zc.road("Y3", [(200, -30), (100, -30), (0, -30)], "12")]
    setup = zc.setup(roads, classes=zc.ROADS)
    setup["layers"].append(zc.node("isaret", "İmar sembolleri"))
    ids = [e["id"] for e in setup["entities"]]
    y1, y2, y3 = zc.uid(4), zc.uid(5), zc.uid(6)
    attrs = {y: {"YolKimlik": k, "Tur": "tasit", "Genislik": w} for y, k, w in ((y1, "Y1", "15"), (y2, "Y2", "10"),
                                                                              (y3, "Y3", "12"))}
    middle = {y1: ((100.0, -10.0), 0.0), y2: ((210.0, 50.0), 90.0), y3: ((100.0, -30.0), 0.0)}

    def road_sign(eid, road, at=None, angle=None):
        (x, y), turn = middle[road]
        if at is not None:
            x, y = at
        turn = turn if angle is None else angle
        e = {"kind": "point", "id": eid, "layerId": "isaret", "attrs": attrs[road], "symbol": SIGN["roadWidth"],
             "symbolOf": road, "p": P(X0 + x, Y0 + y)}
        if turn != 0:
            e["symbolPlace"] = {"size": plain(ROAD_TEXT_MM), "unit": "paper", "angle": plain(turn)}
        return e

    def road_written(name, input_, signs):
        first = len(ids) + 1
        made = list(range(first, first + len(signs)))
        out = {"uids": ["$uid"] * len(signs), "ids": made, "areas": [s["symbolOf"] for s in signs],
               "revision": "$current"}
        return {"name": name, "setup": setup, "steps": [
            {"op": "execute", "input": input_, "result": completed(out),
             "expect": {"ids": ids + made, "entities": {str(i): {**s, "id": i} for i, s in zip(made, signs)},
                        "revision": "changed"}, "within": 1e-9},
            {"op": "undo", "returns": "İmar sembolü", "expect": {"ids": ids}}]}

    first = len(ids) + 1
    out = [
        road_written("Yol genişliği yolun ortasına, yönünde; yolun değerleriyle ona bağlı", inp("roadWidth", [y1]),
                     [road_sign(first, y1)]),
        road_written("Kuzeye giden yolda 90° döner: yazısı okunur", inp("roadWidth", [y2]), [road_sign(first, y2)]),
        road_written("Batıya çizilmiş yolda yazı ters dönmez: 0°", inp("roadWidth", [y3]), [road_sign(first, y3)]),
        road_written("Yer ve dönüş verilince onlar", inp("roadWidth", [y1], [(40, -12)], angle=15.0),
                     [road_sign(first, y1, (40.0, -12.0), 15.0)]),
        road_written("Toplu: her yol aksına", inp("roadWidth"),
                     [road_sign(first, y1), road_sign(first + 1, y2), road_sign(first + 2, y3)]),
        refused("Karar alanı yol aksı değil", inp("roadWidth", [K1]), "not_a_decision",
                "Nesne imar planının Yollar katmanında bir yol aksı (çizgi ya da çoklu çizgi) değil; yol genişliği yol "
                "akslarına konur.", "areas[0]", setup=setup),
        refused("Yol aksı karar alanı değil", inp("functionName", [y1]), "not_a_decision",
                "Nesne imar planının karar katmanında bir alan değil; sembol karar alanlarına verilir.", "areas[0]",
                setup=setup),
    ]
    for case in out[-2:]:
        case["steps"][0]["expect"] = {**UNCHANGED, "ids": ids}
    no_roads = refused("Yollar katmanı yok", inp("roadWidth"), "layer_not_found",
                       "“İmar planı › Yollar” katmanı yok; imar-plani profilini uygulayın (cad.profiles.apply).", None)
    out.append(no_roads)
    del math
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.symbols.place", "commandVersion": 1,
            "title": "İmar sembolü",
            "note": "Written by scripts/fixtures/zoning_signs_cases.py from docs/adr/9378; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main() -> int:
    doc = build()
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print(f"cad.zoning.symbols.place durumları güncel: {len(doc['cases'])} durum.")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
