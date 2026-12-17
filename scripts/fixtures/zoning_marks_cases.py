#!/usr/bin/env python3
"""The shared cases of `cad.zoning.marks.write` (Analizi çizime işaretle), docs/adr/9255 §43, without KentOS code.

    python3 scripts/fixtures/zoning_marks_cases.py           # writes the file
    python3 scripts/fixtures/zoning_marks_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.marks.write.json. The plan is Plan analizi's own (zoning_analysis_cases.py):
which dwellings' areas are beyond a walking distance and which have no KAKS is that script's reference, worked out
there by hand from rectangles. What the ADR says the marks are, by hand:

- Every area the analysis leaves outside, in the plan's order of decision areas: a closed line along its outer ring
  half a text height inside it (§48),
  then its lines of text, each walking rule it is beyond in the rules' order (“<label> <distance> m dışında”), then
  “KAKS yok” when it has no KAKS.
- The lines are H = height / 1000 × the drawing's scale high (2.5 mm at 1:1000: 2.5 m), centred, 1.5H apart, their
  middle on the area's centroid (a rectangle's centre).
- Each object carries “Plan analizi” (the line “sınır”, a text “yazı”); the old marks go first, in the same step.
"""

import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_analysis_cases as za  # noqa: E402
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.marks.write.json"
ATTR = "Plan analizi"
STEP = "Plan analizi işareti"
P = zr.P
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
NO_AREAS = "İmar planının karar alanı yok; önce yolları çizin ya da adalara kullanım verin."


def number(v):
    text = f"{v:.3f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


def marks(areas=None, walking=None, road_axes=(za.ROAD,)):
    """The areas the analysis leaves outside and their lines, in the drawing's order; the analysis's warnings."""
    areas = za.AREAS if areas is None else areas
    out, warnings = za.analysis(areas, walking=walking, road_axes=road_axes)
    rows = []
    for eid, box, attrs, part in areas:
        uid = zc.uid(eid)
        lines = [f"{w['label']} {number(w['distance'])} m dışında" for w in out["walking"] if uid in w["unserved"]]
        if uid in out["population"]["withoutFar"]:
            lines.append("KAKS yok")
        if lines:
            rows.append({"uid": uid, "lines": lines, "box": box})
    said = [w for w in warnings if w["code"] == "walking_no_roads"]
    return rows, said


def objects(rows, height=2.5):
    h = height / 1000.0 * 1000.0
    out = []
    for r in rows:
        x0, y0, x1, y1 = r["box"]
        # The line half a text height inside the area (§48), off its edge.
        d = 0.5 * h
        out.append(({"kind": "polyline", "pts": [P(x0 + d, y0 + d), P(x1 - d, y0 + d), P(x1 - d, y1 - d),
                                                  P(x0 + d, y1 - d)], "closed": True}, "sınır"))
        cx, cy = (x0 + x1) / 2.0, (y0 + y1) / 2.0
        n = len(r["lines"])
        for i, line in enumerate(r["lines"]):
            y = cy + (n - 1) / 2.0 * 1.5 * h - i * 1.5 * h
            out.append(({"kind": "text", "p": P(cx, y), "text": line, "height": h, "rotation": 0.0,
                         "align": "middleCenter"}, "yazı"))
    return out


def as_entity(obj, eid, layer_id):
    geometry, what = obj
    e = {"kind": geometry["kind"], "id": eid, "layerId": layer_id, "attrs": {ATTR: what}}
    e.update({k: v for k, v in geometry.items() if k != "kind"})
    return e


def as_new(obj):
    geometry, what = obj
    return {"geometry": geometry, "attrs": {ATTR: what}}


def public(rows):
    return [{"uid": r["uid"], "lines": r["lines"]} for r in rows]


def inp(layer_id="notlar", **extra):
    return {"layerId": layer_id, **extra}


def marked(name, input_, rows, s_, layer_id="notlar", height=2.5, warnings=(), removed=()):
    ids = [e["id"] for e in s_["entities"]]
    objs = objects(rows, height)
    first = max(ids) + 1
    new = list(range(first, first + len(objs)))
    output = {"marks": public(rows), "created": [f"$uidOf:{i}" for i in new]}
    if removed:
        output["removed"] = [zc.uid(i) for i in removed]
    output["revision"] = "$current"
    if not objs and not removed:
        # Nothing to draw nor to take away: nothing is written, no undo step.
        return {"name": name, "setup": s_, "steps": [
            {"op": "execute", "input": input_, "result": zr.completed(output, warnings),
             "expect": zr.unchanged(ids)}]}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": input_, "result": zr.completed(output, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new,
                    "entities": {str(i): as_entity(o, i, layer_id) for i, o in zip(new, objs)},
                    "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}


def refused(name, input_, code, message, path, s_, non_finite=None):
    return zr.refused(name, input_, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def old_marks(layer="notlar"):
    return [{"kind": "text", "id": 20, "layerId": layer, "attrs": {ATTR: "yazı"}, "p": P(50, 50),
             "text": "İlkokul 500 m dışında", "height": 2.5, "rotation": 0.0, "align": "middleCenter"},
            {"kind": "polyline", "id": 21, "layerId": layer, "attrs": {ATTR: "sınır"},
             "pts": [P(0, 0), P(10, 0), P(10, 10), P(0, 10)], "closed": True}]


def with_old(s_, layer="notlar"):
    s = copy.deepcopy(s_)
    olds = old_marks(layer)
    s["entities"] += olds
    s["uids"] += [zc.uid(e["id"]) for e in olds]
    return s


def cases():
    base = za.BASE
    rows, _ = marks()
    assert [r["uid"] for r in rows] == [zc.uid(3), zc.uid(6)], rows
    assert len(rows[0]["lines"]) == 7, rows[0]
    out = [
        marked("Bütün plan: iki konut alanı, dışında kaldıkları yürüme mesafeleriyle", inp(), rows, base),
        marked("Kuş uçuşu açıkça istenir: öntanımlı ile aynı", inp(walking="straight"), rows, base),
        marked("Yazı 3,5 mm", inp(height=3.5), rows, base, height=3.5),
        marked("Gizli katmana uyarıyla", inp(layer_id="gizli"), rows, base, layer_id="gizli",
               warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
    ]
    net, _ = marks(walking="network")
    out.append(marked("Yol ağı üstünden: yola cephesi olmayan çocuk bahçesine ulaşılmaz", inp(walking="network"), net,
                      base))
    assert any("Çocuk bahçesi" in line for r in net for line in r["lines"]), net
    bare_rows, said = marks(walking="network", road_axes=())
    out.append(marked("Yolu olmayan planda yol ağı: kuş uçuşu, uyarıyla", inp(walking="network"), bare_rows,
                      za.drawing(road=False), warnings=said))
    no_far = za.with_attrs({}, drop={3: ("KAKS",)})
    nf, _ = marks(no_far)
    assert nf[0]["lines"][-1] == "KAKS yok", nf
    out.append(marked("KAKS'ı olmayan konut alanı: son satırı KAKS yok", inp(), nf, za.drawing(no_far)))
    mescit = za.with_attrs({4: {"Kullanim": "mescit"}})
    ms, _ = marks(mescit)
    assert not any("Mescit" in line for line in ms[0]["lines"]) and any("Mescit" in line for line in ms[1]["lines"])
    out.append(marked("Mescit 150 m yakında: yakın konut alanında o satır yok", inp(), ms, za.drawing(mescit)))
    one = za.with_attrs({6: {"Kullanim": "park"}})
    on, _ = marks(one)
    assert [r["uid"] for r in on] == [zc.uid(3)]
    out.append(marked("Tek konut alanı: tek işaret", inp(), on, za.drawing(one)))
    none = za.with_attrs({3: {"Kullanim": "park"}, 6: {"Kullanim": "park"}})
    nn, _ = marks(none)
    assert nn == []
    out.append(marked("Konut alanı yok: işaret yok, hiçbir şey yazılmaz", inp(), nn, za.drawing(none)))
    old = with_old(base)
    out.append(marked("Eski işaretler önce kalkar: çizimde tek takım", inp(), rows, old, removed=[20, 21]))
    out.append(marked("Dışarıda kalan yok: yalnız eski işaretler kalkar", inp(), nn, with_old(za.drawing(none)),
                      removed=[20, 21]))
    objs = objects(rows)
    n = len(objs)
    ids = [e["id"] for e in base["entities"]]
    nxt = max(ids) + 1
    second = objects(rows, 3.5)
    out.append({"name": "Yeniden işaretlenince eskilerin yerini alır", "setup": base, "steps": [
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(height=3.5), "result": "$any",
         "expect": {"ids": ids + list(range(nxt + n, nxt + 2 * n)),
                    "entities": {str(nxt + n + i): as_entity(o, nxt + n + i, "notlar") for i, o in enumerate(second)}}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids + list(range(nxt, nxt + n))}}]})
    out.append({"name": "Plan: alanlar, çizilecek nesneler, kalkacak eski işaretler; hiçbir şey yazılmaz",
                "setup": old, "steps": [
                    {"op": "plan", "input": inp(),
                     "result": zr.completed({"marks": public(rows), "objects": [as_new(o) for o in objs],
                                             "removed": [zc.uid(20), zc.uid(21)], "revision": "$current"}),
                     "expect": zr.unchanged([e["id"] for e in old["entities"]])}]})
    out.append({"name": "Plan: eski işaret yoksa kalkacak yok", "setup": base, "steps": [
        {"op": "plan", "input": inp(),
         "result": zr.completed({"marks": public(rows), "objects": [as_new(o) for o in objs], "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    empty = zr.setup([za.rect_entity(1, (0, 0, za.W, za.H), "plan", {"PlanKimlik": "P1", "Seviye": "uip"},
                                     "boundary")])
    out += [
        refused("Karar alanı olmayan çizim", inp(), "no_plan_areas", NO_AREAS, None, empty),
        refused("Eski işaretler kilitli katmanda: hiçbir şey kalkmaz, çizilmez", inp(), "layer_locked",
                "Eski analiz işaretleri kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.",
                None, with_old(base, "kilitli")),
        refused("Yükseklik sonlu değil", inp(height=2.5), "not_finite",
                "İşaretlerin yazı yüksekliği sonlu bir sayı değil (NaN ya da sonsuz). Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
                "height", base, {"height": "Infinity"}),
        refused("Yükseklik sıfır", inp(height=0), "invalid_height",
                "İşaretlerin yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 0 verildi.", "height", base),
        refused("Yükseklik 50 mm'den büyük", inp(height=60), "invalid_height",
                "İşaretlerin yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 60 verildi.", "height", base),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", zr.INVALID_REVISION,
                "expectedRevision", base),
        refused("Olmayan katman", inp(layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId", base),
        refused("Grup katman değil", inp(layer_id="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.",
                "layerId", base),
        refused("Kilitli katman", inp(layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId", base),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": base, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.marks.write", "commandVersion": 1,
            "title": "Analizi çizime işaretle",
            "note": "Written by scripts/fixtures/zoning_marks_cases.py from docs/adr/9255 §43; do not edit by hand.",
            "setup": za.BASE, "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning marks cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
