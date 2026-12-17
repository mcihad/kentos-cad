#!/usr/bin/env python3
"""The shared cases of `cad.zoning.notes.write` (Plan notları), docs/adr/9255 §27, without KentOS code.

    python3 scripts/fixtures/zoning_notes_cases.py           # writes the file
    python3 scripts/fixtures/zoning_notes_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.notes.write.json. The plan is zoning_roads_cases.py's 200 × 100 m boundary at
1:1000. What the ADR says, by hand (H = 2.5 m):

- The place: `at`, else the old title's, else the boundary's top right corner (200, 100) + 2H east: (205, 100).
- The layer: `layerId`, else the old title's, else the profile's notes layer (`notlar`), else the active one.
- The title “PLAN NOTLARI” 1.2H high at the place, top left; the text H high 2.4H below, top left, in a box `width`
  paper mm wide (150 m at 1:1000), its lines “n. note”; the notes trimmed, kept in its attributes `Not 1`, `Not 2` …
- The objects carry “Plan notları” (başlık, metin); written again, the old block goes first; no notes, no block.
"""

import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.notes.write.json"
STEP = "Plan notları"
ATTR = "Plan notları"
P = zr.P
NOTES = ["Bu plan 1/1000 ölçekli uygulama imar planıdır.", "Plan onama sınırı içinde PAİY hükümleri geçerlidir.",
         "Ticaret alanlarında bodrum katlar otopark olarak kullanılır."]
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."


def setup(boundary=True, extra=()):
    ents = [zr.boundary(1)] if boundary else []
    ents += [dict(e, id=len(ents) + 1 + k) for k, e in enumerate(extra)]
    return zr.setup(ents)


def old_block(layer="serbest"):
    return [{"kind": "text", "id": 0, "layerId": layer, "attrs": {ATTR: "başlık"}, "p": P(300, 50), "text": "PLAN NOTLARI",
             "height": 3.0, "rotation": 0.0, "align": "topLeft"},
            {"kind": "text", "id": 0, "layerId": layer, "attrs": {ATTR: "metin", "Not 1": "Eski not"}, "p": P(300, 44),
             "text": "1. Eski not", "height": 2.5, "rotation": 0.0, "align": "topLeft", "boxWidth": 150.0}]


def block(notes, at=None, height=2.5, width=150.0):
    """The title and the text, as (geometry, attrs); no place: the boundary's corner (200, 100) and 2H east."""
    h = height
    at = at or (zr.W + 2 * h, zr.H)
    notes = [n.strip() for n in notes]
    title = {"kind": "text", "p": P(*at), "text": "PLAN NOTLARI", "height": 1.2 * h, "rotation": 0.0, "align": "topLeft"}
    attrs = {ATTR: "metin"}
    for i, n in enumerate(notes, start=1):
        attrs[f"Not {i}"] = n
    body = {"kind": "text", "p": P(at[0], at[1] - 2.4 * h), "text": "\n".join(f"{i}. {n}" for i, n in enumerate(notes, 1)),
            "height": h, "rotation": 0.0, "align": "topLeft", "boxWidth": width}
    return [(title, {ATTR: "başlık"}), (body, attrs)]


def as_entity(obj, eid, layer):
    geometry, attrs = obj
    e = {"kind": geometry["kind"], "id": eid, "layerId": layer, "attrs": attrs}
    e.update({k: v for k, v in geometry.items() if k != "kind"})
    return e


def as_new(obj):
    geometry, attrs = obj
    return {"geometry": geometry, "attrs": attrs}


def n_in(notes, **extra):
    return {"notes": list(notes), **extra}


def written(name, s_, step_input, objs, layer="notlar", warnings=(), removed=()):
    ids = [e["id"] for e in s_["entities"]]
    first = max(ids, default=0) + 1
    new = list(range(first, first + len(objs)))
    out = {"notes": len(step_input["notes"])}
    if new:
        out["created"] = [f"$uidOf:{i}" for i in new]
    if removed:
        out["removed"] = [zc.uid(i) for i in removed]
    out["revision"] = "$current"
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new,
                    "entities": {str(i): as_entity(o, i, layer) for i, o in zip(new, objs)},
                    "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}


def refused(name, step_input, code, message, path, s_, non_finite=None):
    return zr.refused(name, step_input, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def cases():
    s_ = setup()
    ids = [e["id"] for e in s_["entities"]]
    out = [
        written("Üç not, sınırın sağ üst köşesinin doğusunda, Plan notları katmanında", s_, n_in(NOTES), block(NOTES)),
        written("Tek not", s_, n_in(NOTES[:1]), block(NOTES[:1])),
        written("Verilen yere", s_, n_in(NOTES, at=P(-60, 120)), block(NOTES, (-60.0, 120.0))),
        written("Yazı 3,5 mm, kutu 100 mm", s_, n_in(NOTES, height=3.5, width=100), block(NOTES, height=3.5, width=100.0)),
        written("Verilen katmana", s_, n_in(NOTES, layerId="serbest"), block(NOTES), layer="serbest"),
        written("Gizli katmana uyarıyla", s_, n_in(NOTES, layerId="gizli"), block(NOTES), layer="gizli",
                warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
        written("Notların başındaki ve sonundaki boşluk atılır", s_, n_in(["  Kırpılan not.  "]), block(["Kırpılan not."])),
    ]
    old = setup(extra=old_block())
    out.append(written("Eski notlar kalkar; yenisi eskisinin yerinde ve katmanında", old, n_in(NOTES),
                       block(NOTES, (300.0, 50.0)), layer="serbest", removed=[2, 3]))
    out.append(written("Verilen yer eskisininkinin önüne geçer", old, n_in(NOTES, at=P(0, -20)),
                       block(NOTES, (0.0, -20.0)), layer="serbest", removed=[2, 3]))
    out.append({"name": "Not verilmezse eski notlar kalkar, yenisi çizilmez", "setup": old, "steps": [
        {"op": "execute", "input": n_in([]),
         "result": zr.completed({"notes": 0, "removed": [zc.uid(2), zc.uid(3)], "revision": "$current"}),
         "expect": {"ids": [1], "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": [1, 2, 3], "canUndo": False}}]})
    out.append({"name": "Not yok, eski de yok: hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "execute", "input": n_in([]), "result": zr.completed({"notes": 0, "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    bare = setup(boundary=False)
    out.append(written("Sınırsız çizimde verilen yere", bare, n_in(NOTES[:2], at=P(10, 10)), block(NOTES[:2], (10.0, 10.0))))
    objs = block(NOTES)
    out.append({"name": "Plan: çizilecek nesneler, kalkacak eski notlar; hiçbir şey yazılmaz", "setup": old, "steps": [
        {"op": "plan", "input": n_in(NOTES),
         "result": zr.completed({"objects": [as_new(o) for o in block(NOTES, (300.0, 50.0))],
                                 "removed": [zc.uid(2), zc.uid(3)], "revision": "$current"}),
         "expect": zr.unchanged([1, 2, 3])}]})
    out.append({"name": "Plan: eski not yoksa kalkacak yok", "setup": s_, "steps": [
        {"op": "plan", "input": n_in(NOTES),
         "result": zr.completed({"objects": [as_new(o) for o in objs], "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    second = block(NOTES[1:])
    out.append({"name": "Yeniden yazılınca öncekinin yerini alır, aynı yerde", "setup": s_, "steps": [
        {"op": "execute", "input": n_in(NOTES), "result": "$any"},
        {"op": "execute", "input": n_in(NOTES[1:]), "result": "$any",
         "expect": {"ids": ids + [4, 5], "entities": {str(4 + i): as_entity(o, 4 + i, "notlar") for i, o in enumerate(second)}}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids + [2, 3]}}]})
    locked_old = setup(extra=old_block("kilitli"))
    out += [
        refused("Altmış birinci not", n_in(["Not."] * 61), "invalid_input", "Plan notları en çok 60 nottur; 61 verildi.",
                "notes", s_),
        refused("Boş not", n_in([NOTES[0], "   "]), "invalid_input", "2. not boş; boş notu listeden çıkarın.", "notes[1]", s_),
        refused("Bin karakterden uzun not", n_in(["a" * 1001]), "invalid_input",
                "1. not 1000 karakterden uzun; iki nota bölün.", "notes[0]", s_),
        refused("Sınır da eski not da yok, yer verilmedi", n_in(NOTES), "invalid_input",
                "Plan notlarının yeri yok: planın sınırı da eski notlar da yok. Yerini (at) verin.", "at", bare),
        refused("Yeri sonlu değil", n_in(NOTES, at=P(0, 0)), "not_finite",
                "Plan notlarının yerinin doğu (Y) değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin.",
                "at.x", s_, {"at.x": "NaN"}),
        refused("Yükseklik sonlu değil", n_in(NOTES, height=2.5), "not_finite",
                zr.not_finite_text("Plan notlarının yazı yüksekliği", "Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin."),
                "height", s_, {"height": "Infinity"}),
        refused("Genişlik sonlu değil", n_in(NOTES, width=150), "not_finite",
                zr.not_finite_text("Plan notlarının genişliği", "Genişliği kâğıt milimetresi olarak sonlu bir sayıyla verin."),
                "width", s_, {"width": "NaN"}),
        refused("Yükseklik sıfır", n_in(NOTES, height=0), "invalid_height",
                "Plan notlarının yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 0 verildi.", "height", s_),
        refused("Yükseklik 60 mm", n_in(NOTES, height=60), "invalid_height",
                "Plan notlarının yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı; 60 verildi.", "height", s_),
        refused("Genişlik 10 mm", n_in(NOTES, width=10), "invalid_input",
                "Plan notlarının genişliği 20 ile 1000 mm arasında olmalı; 10 verildi.", "width", s_),
        refused("Genişlik 2000 mm", n_in(NOTES, width=2000), "invalid_input",
                "Plan notlarının genişliği 20 ile 1000 mm arasında olmalı; 2000 verildi.", "width", s_),
        refused("Beklenen sürüm sayı değil", n_in(NOTES, expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision", s_),
        refused("Olmayan katman", n_in(NOTES, layerId="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId", s_),
        refused("Grup katman değil", n_in(NOTES, layerId="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.",
                "layerId", s_),
        refused("Kilitli katman", n_in(NOTES, layerId="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId", s_),
        refused("Eski notlar kilitli katmanda: hiçbir şey kalkmaz, çizilmez", n_in(NOTES, layerId="notlar"), "layer_locked",
                "Eski plan notları kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.",
                None, locked_old),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": n_in(NOTES), "result": "$any"},
        {"op": "execute", "input": n_in(NOTES[:1], expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.notes.write",
            "commandVersion": 1, "title": "Plan notları",
            "note": "Written by scripts/fixtures/zoning_notes_cases.py from docs/adr/9255 §27; do not edit by hand.",
            "setup": setup(), "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning notes cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
