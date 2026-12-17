#!/usr/bin/env python3
"""The shared cases of `cad.zoning.blocks.define` (Ada), docs/adr/9255 §29, without KentOS code.

    python3 scripts/fixtures/zoning_blocks_cases.py           # writes the file
    python3 scripts/fixtures/zoning_blocks_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.blocks.define.json. The drawing: lines on `serbest` closing two 100 × 100 m
squares side by side (x 0–100 and 100–200), the zoning plan's layers and settings. What the ADR says, by hand:

- The region around the point is the square it is in (outer ring counter-clockwise from its lowest, leftmost vertex;
  a closed group inside, a hole, clockwise), written on the decision layer `karar` with `Ada` its number.
- The number: given (trimmed), else one more than the largest whole number the decision areas have, else 1.
- A point already in a decision area: no block. A drawing without the plan's layers has them opened in the step.
"""

import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.blocks.define.json"
STEP = "Ada tanımla"
P, H = zr.P, zr.H
NOT_ENCLOSED = "Nokta kapalı bir bölgenin içinde değil. Bölgeyi saran çizgiler birleşmeli ya da kesişmeli."
HIDDEN = "“Karar alanları” katmanı gizli; çizilen nesne görünmeyecek."


def line(eid, a, b, layer="serbest"):
    return {"kind": "line", "id": eid, "layerId": layer, "attrs": {}, "a": P(*a), "b": P(*b)}


def square_lines(first, x0, y0, x1, y1, layer="serbest"):
    c = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    return [line(first + i, c[i], c[(i + 1) % 4], layer) for i in range(4)]


def lines():
    """The two squares: the outer rectangle and the middle line."""
    return square_lines(1, 0, 0, 200, H) + [line(5, (100, 0), (100, H))]


def ccw(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def cw(x0, y0, x1, y1):
    return [(x0, y0), (x0, y1), (x1, y1), (x1, y0)]


def block(eid, ring, number, holes=(), layer="karar"):
    e = {"kind": "polygon", "id": eid, "layerId": layer, "attrs": {"Ada": number}, "pts": [P(*p) for p in ring]}
    if holes:
        e["holes"] = [{"pts": [P(*p) for p in h]} for h in holes]
    return e


def setup(extra=(), layer_tree=None, design=True):
    ents = lines() + [dict(e, id=6 + k) for k, e in enumerate(extra)]
    return zr.setup(ents, design=design, layer_tree=layer_tree)


def b_in(x, y, **extra):
    return {"at": P(x, y), **extra}


def defined(name, s_, step_input, entity, number, warnings=(), extra_expect=None):
    ids = [e["id"] for e in s_["entities"]]
    nid = max(ids) + 1
    entity = dict(entity, id=nid)
    expect = {"ids": ids + [nid], "entities": {str(nid): entity}, "canUndo": True, "dirty": True, "revision": "changed"}
    expect.update(extra_expect or {})
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input,
         "result": zr.completed({"uid": f"$uidOf:{nid}", "id": nid, "number": number, "revision": "$current"}, warnings),
         "expect": expect},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}


def refused(name, step_input, code, message, path, s_, non_finite=None):
    return zr.refused(name, step_input, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def cases():
    s_ = setup()
    left, right = ccw(0, 0, 100, H), ccw(100, 0, 200, H)
    out = [
        defined("Soldaki karenin içine: Ada 1, Karar alanları katmanında", s_, b_in(30, 40), block(0, left, "1"), "1"),
        defined("Sağdaki kareye verilen numarayla", s_, b_in(150, 50, number="105"), block(0, right, "105"), "105"),
        defined("Numaranın başındaki ve sonundaki boşluk atılır", s_, b_in(150, 50, number=" 12 "), block(0, right, "12"),
                "12"),
    ]
    seven = setup([block(0, ccw(300, 0, 400, H), "7")])
    out.append(defined("Sıradaki numara: en büyük ada numarasının bir fazlası", seven, b_in(30, 40), block(0, left, "8"), "8"))
    lettered = setup([block(0, ccw(300, 0, 400, H), "A")])
    out.append(defined("Sayı olmayan numara sayılmaz: 1", lettered, b_in(30, 40), block(0, left, "1"), "1"))
    island = setup(square_lines(0, 20, 20, 40, 40))
    out.append(defined("İçteki kapalı çizgiler delik olur", island, b_in(70, 70),
                       block(0, left, "1", holes=[cw(20, 20, 40, 40)]), "1"))
    hidden_tree = [dict(n, children=[dict(c, visible=False) if c["id"] == "karar" else c for c in n["children"]])
                   if n["type"] == "group" else n for n in zr.layers()]
    out.append(defined("Gizli Karar alanları katmanına uyarıyla", setup(layer_tree=hidden_tree), b_in(30, 40),
                       block(0, left, "1"), "1",
                       warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]))
    bare = setup(design=False, layer_tree=[zc.node("0", "0"), zc.node("serbest", "Serbest")])
    out.append(defined("Planın katmanları yoksa aynı adımda açılır", bare, b_in(30, 40),
                       dict(block(0, left, "1"), layerId="$any"), "1",
                       extra_expect={"settings": {"zoningPlan": {"design": "$any"}}}))
    ids = [e["id"] for e in s_["entities"]]
    out.append({"name": "Plan: yazılacak ada ve numarası; hiçbir şey yazılmaz", "setup": seven, "steps": [
        {"op": "plan", "input": b_in(30, 40),
         "result": zr.completed({"entity": block(0, left, "8"), "number": "8", "revision": "$current"}),
         "expect": zr.unchanged([e["id"] for e in seven["entities"]])}]})
    out.append({"name": "İkinci ada sıradaki numarayı alır", "setup": s_, "steps": [
        {"op": "execute", "input": b_in(30, 40), "result": "$any"},
        {"op": "execute", "input": b_in(150, 50),
         "result": zr.completed({"uid": "$uidOf:7", "id": 7, "number": "2", "revision": "$current"}),
         "expect": {"ids": ids + [6, 7], "entities": {"7": block(7, right, "2")}}}]})
    locked_tree = [dict(n, children=[dict(c, locked=True) if c["id"] == "karar" else c for c in n["children"]])
                   if n["type"] == "group" else n for n in zr.layers()]
    out += [
        refused("Zaten ada olan yer", b_in(350, 50), "already_a_block",
                "Tıklanan yer zaten bir ada (Ada 7); yeni ada tanımlanmadı. Kullanımını Kullanım, koşullarını Yapılaşma verir.",
                "at", seven),
        refused("Numarasız adanın içi", b_in(350, 50), "already_a_block",
                "Tıklanan yer zaten bir ada; yeni ada tanımlanmadı. Kullanımını Kullanım, koşullarını Yapılaşma verir.",
                "at", setup([dict(block(0, ccw(300, 0, 400, H), "x"), attrs={})])),
        refused("Boş numara", b_in(30, 40, number="  "), "invalid_input",
                "Ada numarası 1–20 karakterdir; boş bırakılırsa sıradaki numara verilir.", "number", s_),
        refused("Yirmi karakterden uzun numara", b_in(30, 40, number="1" * 21), "invalid_input",
                "Ada numarası 1–20 karakterdir; boş bırakılırsa sıradaki numara verilir.", "number", s_),
        refused("Nokta sonlu değil", b_in(30, 40), "not_finite",
                "Adanın noktasının doğu (Y) değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin.",
                "at.x", s_, {"at.x": "NaN"}),
        refused("Hiçbir bölgenin içinde değil", b_in(300, 50), "not_enclosed", NOT_ENCLOSED, "at", s_),
        refused("Sınır listesi boş", b_in(30, 40, boundaries={"kind": "objects", "uids": []}), "no_entities",
                "Sınır nesnesi yok. Sınırları verin ya da bütün görünen nesneler için “all”u kullanın.", "boundaries.uids", s_),
        refused("Sınırın kimliği geçersiz", b_in(30, 40, boundaries={"kind": "objects", "uids": ["K1"]}), "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi).",
                "boundaries.uids[0]", s_),
        refused("Sınır çizimde yok", b_in(30, 40, boundaries={"kind": "objects", "uids": [zc.uid(99)]}), "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.",
                "boundaries.uids[0]", s_),
        refused("Sınır katmanı yok", b_in(30, 40, boundaryLayer="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "boundaryLayer", s_),
        refused("Beklenen sürüm sayı değil", b_in(30, 40, expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision", s_),
        refused("Karar alanları katmanı kilitli", b_in(30, 40), "layer_locked",
                "“Karar alanları” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId", setup(layer_tree=locked_tree)),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": b_in(30, 40), "result": "$any"},
        {"op": "execute", "input": b_in(150, 50, expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.blocks.define",
            "commandVersion": 1, "title": "Ada tanımla",
            "note": "Written by scripts/fixtures/zoning_blocks_cases.py from docs/adr/9255 §29; do not edit by hand.",
            "setup": setup(), "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning blocks cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
