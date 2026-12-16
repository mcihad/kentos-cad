#!/usr/bin/env python3
"""The shared cases of `cad.zoning.legend` (İmar planı lejandı), docs/adr/9255 §21, without KentOS code.

    python3 scripts/fixtures/zoning_legend_cases.py           # writes the file
    python3 scripts/fixtures/zoning_legend_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.legend.json. The plan is zoning_roads_cases.py's boundary and blocks carrying
uses. What the ADR says, by hand:

- The rows are the uses the decision areas carry (a block or area of the plan, or a polygon of the decision layer;
  `Kullanim` trimmed, empty none), each with how many areas and their net area (shoelace, holes taken out).
- Their order: the uses with an area symbol at the plan's level (the boundary's `Seviye`; the symbol from
  catalog/v1/profiles/imar-plani-semboller.json) by their symbol's place in the system library, under the symbol's
  library folder; then the profile's other uses in its order, then the codes it does not know in their text's order,
  both under “Diğer”.
- The layout in H = height mm × plot scale / 1000: “LEJANT” 1.2H top left at `at`; from 2.4H below, a group's name
  on a 3H line (at `at`'s left, H below the line's top), a use on a 9H line: its swatch 8H × 7H from the line's top
  (a polygon in its symbol, or a closed polyline without one) and its name 9H right of `at`, 3.5H below the top.
"""

import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402
import zoning_symbols_cases as zs  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.legend.json"
STEP = "İmar planı lejandı"
ATTR = "İmar lejandı"
P, H = zr.P, zr.H
LIBRARY = [i for i in zs.LIBRARY if i.get("kind") == "symbol"]
PLACE = {i["id"]: n for n, i in enumerate(zs.LIBRARY)}
FOLDER = {i["id"]: i["path"][-1] for i in LIBRARY}
USES = list(zs.USES.items())
TABLE = {lv["level"]: {u["code"]: u["symbol"] for u in lv["uses"]} for lv in zs.TABLE["levels"]}
AT = (500.0, 300.0)
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
NO_AREAS = ("Planda kullanımı yazılı karar alanı yok: lejant plandaki kullanımlardan yapılır. Önce Kullanım'la "
            "adalara kullanım verin.")


def area(ring, holes=()):
    def shoe(r):
        return abs(sum(r[i][0] * r[(i + 1) % len(r)][1] - r[(i + 1) % len(r)][0] * r[i][1]
                       for i in range(len(r)))) / 2
    return shoe(ring) - sum(shoe(h) for h in holes)


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


# The blocks of the shared plan: (ring, use).
BLOCKS = [
    (rect(0, 0, 95, 100), "gelisme-konut"),
    (rect(105, 0, 200, 100), "park"),
    (rect(210, 0, 300, 100), "ticaret"),
    (rect(310, 0, 400, 100), "gelisme-konut"),
    (rect(0, 110, 95, 200), "konut"),
    (rect(105, 110, 200, 200), ""),
]


def setup(blocks=BLOCKS, level="uip", extra=(), layer_tree=None):
    ents = [dict(zr.boundary(1), attrs={"PlanKimlik": "P1", "Seviye": level})]
    for n, (ring, usage) in enumerate(blocks, start=2):
        attrs = {"KararKimlik": f"K{n}"}
        if usage:
            attrs["Kullanim"] = usage
        ents.append(zr.block(n, ring, attrs))
    ents += [dict(e, id=len(ents) + 1 + k) for k, e in enumerate(extra)]
    return zr.setup(ents, layer_tree=layer_tree)


def legend_rows(blocks=BLOCKS, level="uip", holes=None):
    holes = holes or {}
    carried = {}
    for n, (ring, usage) in enumerate(blocks):
        usage = usage.strip()
        if not usage:
            continue
        c = carried.setdefault(usage, [0, 0.0])
        c[0] += 1
        c[1] += area(ring, holes.get(n, ()))
    rows = []
    symbols = TABLE[level]
    with_symbol = sorted((PLACE[symbols[code]], code, label) for code, label in USES
                         if code in symbols and symbols[code] in FOLDER)
    for _, code, label in with_symbol:
        if code in carried:
            rows.append({"code": code, "label": label, "group": FOLDER[symbols[code]], "symbol": symbols[code],
                         "areas": carried[code][0], "area": carried.pop(code)[1]})
    for code, label in USES:
        if code in carried:
            rows.append({"code": code, "label": label, "group": "Diğer", "areas": carried[code][0],
                         "area": carried.pop(code)[1]})
    for code in sorted(carried):
        rows.append({"code": code, "label": code, "group": "Diğer", "areas": carried[code][0],
                     "area": carried[code][1]})
    return rows


def objects(rows, at=AT, height=2.5):
    h = height / 1000.0 * 1000.0
    p = lambda x, y: P(at[0] + x, at[1] + y)  # noqa: E731

    def text(pt, words, size, align):
        return {"kind": "text", "p": pt, "text": words, "height": size, "rotation": 0.0, "align": align}

    out = [(text(p(0.0, 0.0), "LEJANT", 1.2 * h, "topLeft"), None, "başlık")]
    top, group = -2.4 * h, None
    for r in rows:
        if r["group"] != group:
            out.append((text(p(0.0, top - h), r["group"], h, "middleLeft"), None, r["group"]))
            group = r["group"]
            top -= 3.0 * h
        ring = [p(0.0, top - 7.0 * h), p(8.0 * h, top - 7.0 * h), p(8.0 * h, top), p(0.0, top)]
        if "symbol" in r:
            out.append(({"kind": "polygon", "pts": ring}, r["symbol"], r["code"]))
        else:
            out.append(({"kind": "polyline", "pts": ring, "closed": True}, None, r["code"]))
        out.append((text(p(9.0 * h, top - 3.5 * h), r["label"], h, "middleLeft"), None, r["code"]))
        top -= 9.0 * h
    return out


def as_entity(obj, eid, layer_id):
    geometry, symbol, what = obj
    e = {"kind": geometry["kind"], "id": eid, "layerId": layer_id, "attrs": {ATTR: what}}
    if symbol is not None:
        e["symbol"] = symbol
    e.update({k: v for k, v in geometry.items() if k != "kind"})
    return e


def as_new(obj):
    geometry, symbol, what = obj
    o = {"geometry": geometry, "attrs": {ATTR: what}}
    if symbol is not None:
        o["symbol"] = symbol
    return o


def public(rows):
    """The rows as the output writes them: the areas are a rectangle's, exact in f64."""
    return [dict(r) for r in rows]


def inp(at=AT, layer_id="notlar", **extra):
    return {"at": P(*at), "layerId": layer_id, **extra}


def placed(name, input_, rows, s_, layer_id="notlar", height=2.5, warnings=(), removed=()):
    ids = [e["id"] for e in s_["entities"]]
    objs = objects(rows, (input_["at"]["x"] - zr.X0, input_["at"]["y"] - zr.Y0), height)
    first = max(ids) + 1
    new = list(range(first, first + len(objs)))
    output = {"rows": public(rows), "created": [f"$uidOf:{i}" for i in new]}
    if removed:
        output["removed"] = [zc.uid(i) for i in removed]
    output["revision"] = "$current"
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": input_, "result": zr.completed(output, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new,
                    "entities": {str(i): as_entity(o, i, layer_id) for i, o in zip(new, objs)},
                    "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}


def refused(name, input_, code, message, path, s_, non_finite=None):
    return zr.refused(name, input_, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def old_legend(layer="notlar"):
    return [{"kind": "text", "id": 0, "layerId": layer, "attrs": {ATTR: "başlık"}, "p": P(600, 300),
             "text": "LEJANT", "height": 3.0, "rotation": 0.0, "align": "topLeft"},
            {"kind": "polyline", "id": 0, "layerId": layer, "attrs": {ATTR: "park"},
             "pts": [P(600, 290), P(610, 290), P(610, 295), P(600, 295)], "closed": True}]


def cases():
    s_ = setup()
    rows = legend_rows()
    assert [r["code"] for r in rows][-1] == "konut" and len(rows) == 4, rows
    assert rows[0]["areas"] == 2
    out = [
        placed("Plandaki dört kullanım: grup başlıklarıyla, lejandın sırasıyla; kullanımsız ada yok", inp(), rows, s_),
        placed("Yazı 3,5 mm", inp(height=3.5), rows, s_, height=3.5),
        placed("Başka yerde", inp((-80, 250)), rows, s_),
        placed("Gizli katmana uyarıyla", inp(layer_id="gizli"), rows, s_, layer_id="gizli",
               warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
    ]
    one = [(rect(0, 0, 95, 100), "gelisme-konut")]
    out.append(placed("Tek kullanım: başlık, grubu ve satırı", inp(), legend_rows(one), setup(one)))
    same_group = [(rect(0, 0, 95, 100), "gelisme-konut"), (rect(105, 0, 200, 100), "yerlesik-konut")]
    sg = legend_rows(same_group)
    assert len({r["group"] for r in sg}) == 1
    out.append(placed("Aynı gruptan iki kullanım tek başlık altında", inp(), sg, setup(same_group)))
    unknown = [(rect(0, 0, 95, 100), "zeytinlik-ozel"), (rect(105, 0, 200, 100), "park"),
               (rect(210, 0, 300, 100), " yol "), (rect(310, 0, 400, 100), "a-bilinmeyen")]
    ur = legend_rows(unknown)
    assert [r["code"] for r in ur] == ["park", "yol", "a-bilinmeyen", "zeytinlik-ozel"], ur
    out.append(placed("Sembolsüz kullanım ve bilinmeyen kod Diğer altında; yalnız çevresi", inp(), ur, setup(unknown)))
    nip = [(rect(0, 0, 95, 100), "spor"), (rect(105, 0, 200, 100), "sanayi"),
           (rect(210, 0, 300, 100), "ticaret-konut"), (rect(310, 0, 400, 100), "park")]
    nr = legend_rows(nip, "nip")
    assert sum(r.get("symbol", "").startswith("mpyy.nip.") for r in nr) == 3, nr
    out.append(placed("Nazım planda nazım planın sembolleri", inp(), nr, setup(nip, "nip")))
    # A polygon of the decision layer without a plan part is a decision area too.
    loose = {"kind": "polygon", "id": 0, "layerId": "karar", "attrs": {"Kullanim": "park"},
             "pts": [P(x, y) for x, y in rect(410, 0, 500, 100)]}
    lr = legend_rows(BLOCKS + [(rect(410, 0, 500, 100), "park")])
    out.append(placed("Karar katmanının çokgeni de sayılır", inp(), lr, setup(extra=[loose])))
    # A note on the decision layer that is not a polygon does not count.
    note = {"kind": "text", "id": 0, "layerId": "karar", "attrs": {"Kullanim": "sanayi"}, "p": P(50, 50),
            "text": "S", "height": 2.0, "rotation": 0.0, "align": "topLeft"}
    out.append(placed("Karar katmanındaki yazı karar alanı değildir", inp(), rows, setup(extra=[note])))
    holed = [(rect(0, 0, 95, 100), "park")]
    s_h = setup(holed)
    s_h["entities"][1]["holes"] = [{"pts": [P(x, y) for x, y in rect(10, 10, 30, 30)]}]
    out.append(placed("Delikli adanın alanı deliği düşülmüş", inp(), legend_rows(holed, holes={0: [rect(10, 10, 30, 30)]}),
                      s_h))
    old = setup(extra=old_legend())
    old_ids = [len(BLOCKS) + 2, len(BLOCKS) + 3]
    out.append(placed("Eski lejant önce kalkar: çizimde tek lejant", inp(), rows, old, removed=old_ids))
    objs = objects(rows)
    n = len(objs)
    ids = [e["id"] for e in s_["entities"]]
    nxt = max(ids) + 1
    again = (520.0, 100.0)
    second = objects(rows, again)
    out.append({"name": "Yeniden çizilince eskisinin yerini alır", "setup": s_, "steps": [
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(again), "result": "$any",
         "expect": {"ids": ids + list(range(nxt + n, nxt + 2 * n)),
                    "entities": {str(nxt + n + i): as_entity(o, nxt + n + i, "notlar") for i, o in enumerate(second)}}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids + list(range(nxt, nxt + n))}}]})
    out.append({"name": "Plan: satırlar, çizilecek nesneler, kalkacak eski lejant; hiçbir şey yazılmaz", "setup": old,
                "steps": [{"op": "plan", "input": inp(),
                           "result": zr.completed({"rows": public(rows), "objects": [as_new(o) for o in objs],
                                                   "removed": [zc.uid(i) for i in old_ids], "revision": "$current"}),
                           "expect": zr.unchanged([e["id"] for e in old["entities"]])}]})
    out.append({"name": "Plan: eski lejant yoksa kalkacak yok", "setup": s_, "steps": [
        {"op": "plan", "input": inp(),
         "result": zr.completed({"rows": public(rows), "objects": [as_new(o) for o in objs], "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    bare = setup([(rect(0, 0, 95, 100), ""), (rect(105, 0, 200, 100), "  ")])
    locked_old = setup(extra=old_legend("kilitli"))
    out += [
        refused("Kullanımı yazılı karar alanı yok", inp(), "no_plan_areas", NO_AREAS, None, bare),
        refused("Karar alanı hiç yok", inp(), "no_plan_areas", NO_AREAS, None, setup([])),
        refused("Eski lejant kilitli katmanda: hiçbir şey kalkmaz, çizilmez", inp(), "layer_locked",
                "Eski lejant kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.",
                None, locked_old),
        refused("Yeri sonlu değil", inp(), "not_finite",
                "Lejandın yerinin doğu (Y) değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin.",
                "at.x", s_, {"at.x": "NaN"}),
        refused("Yükseklik sonlu değil", inp(height=2.5), "not_finite",
                "Lejandın yazı yüksekliği sonlu bir sayı değil (NaN ya da sonsuz). Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
                "height", s_, {"height": "Infinity"}),
        refused("Yükseklik sıfır", inp(height=0), "invalid_height",
                "Lejandın yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 0 verildi.", "height", s_),
        refused("Yükseklik 50 mm'den büyük", inp(height=60), "invalid_height",
                "Lejandın yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 60 verildi.", "height", s_),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", zr.INVALID_REVISION,
                "expectedRevision", s_),
        refused("Olmayan katman", inp(layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId", s_),
        refused("Grup katman değil", inp(layer_id="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.",
                "layerId", s_),
        refused("Kilitli katman", inp(layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", "layerId", s_),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.legend",
            "commandVersion": 1, "title": "İmar planı lejandı",
            "note": "Written by scripts/fixtures/zoning_legend_cases.py from docs/adr/9255 §21; do not edit by hand.",
            "setup": setup(), "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning legend cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
