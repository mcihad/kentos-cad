#!/usr/bin/env python3
"""The shared cases of `cad.zoning.blocks.number` (Adaları numarala), docs/adr/9255 §32, without KentOS code.

    python3 scripts/fixtures/zoning_block_numbers_cases.py           # writes the file
    python3 scripts/fixtures/zoning_block_numbers_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.blocks.number.json. The blocks are rectangles on the decision layer. The rule
(AADHY m.21: from the north-west of the area, clockwise, continuing from the neighbourhood's last number), by hand:

- The centre: the blocks' centroids weighted by their areas.
- The start: the block whose centroid has the largest north minus east (the first of equals in the drawing's order).
- The others by how far clockwise their centroid's direction from the centre is from the start's, the nearer of equal
  directions first, then the drawing's order. Numbers after + 1, after + 2 …
"""

import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.blocks.number.json"
STEP = "Adaları numarala"
P = zr.P


def box_block(eid, box, attrs=None, layer="karar"):
    x0, y0, x1, y1 = box
    return zr.block(eid, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], attrs or {}, layer=layer)


def grid(cols, rows, size=90, step=100):
    return [(c * step, r * step, c * step + size, r * step + size) for r in range(rows) for c in range(cols)]


def setup(boxes, extra=(), attrs=None, layer_tree=None):
    ents = [box_block(i + 1, b, (attrs or {}).get(i + 1)) for i, b in enumerate(boxes)]
    ents += [dict(e, id=len(ents) + 1 + k) for k, e in enumerate(extra)]
    return zr.setup(ents, layer_tree=layer_tree)


def order(boxes, ids):
    """The ids in their numbering order, by the rule."""
    items = []
    for i in ids:
        x0, y0, x1, y1 = boxes[i - 1]
        items.append((i, ((x0 + x1) / 2, (y0 + y1) / 2), (x1 - x0) * (y1 - y0)))
    total = sum(a for _, _, a in items)
    cx = sum(c[0] * a for _, c, a in items) / total
    cy = sum(c[1] * a for _, c, a in items) / total
    start = items[0]
    for it in items:
        if it[1][1] - it[1][0] > start[1][1] - start[1][0]:
            start = it
    ang = lambda c: math.atan2(c[1] - cy, c[0] - cx)  # noqa: E731
    turn = lambda c: (ang(start[1]) - ang(c)) % (2 * math.pi)  # noqa: E731
    dist = lambda c: math.hypot(c[0] - cx, c[1] - cy)  # noqa: E731
    rest = sorted((it for it in items if it is not start), key=lambda it: (turn(it[1]), dist(it[1]), it[0]))
    return [start[0]] + [it[0] for it in rest]


def numbered(name, s_, boxes, step_input, ids=None, after=0, attrs=None):
    ids = ids or list(range(1, len(boxes) + 1))
    seq = order(boxes, ids)
    rows = [{"uid": zc.uid(i), "number": str(after + 1 + k)} for k, i in enumerate(seq)]
    entities = {}
    for k, i in enumerate(seq):
        a = dict((attrs or {}).get(i, {}))
        a["Ada"] = str(after + 1 + k)
        entities[str(i)] = box_block(i, boxes[i - 1], a)
    all_ids = [e["id"] for e in s_["entities"]]
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input,
         "result": zr.completed({"blocks": rows, "revision": "$current"}),
         "expect": {"ids": all_ids, "entities": entities, "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": all_ids, "canUndo": False, "canRedo": True,
                                                   "entities": {str(e["id"]): e for e in s_["entities"]}}}]}


def refused(name, step_input, code, message, path, s_, non_finite=None):
    return zr.refused(name, step_input, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def cases():
    g32 = grid(3, 2)
    s32 = setup(g32)
    assert order(g32, [1, 2, 3, 4, 5, 6]) == [4, 5, 6, 3, 2, 1], order(g32, [1, 2, 3, 4, 5, 6])
    out = [
        numbered("Üç sütun iki sıra: kuzeybatıdan saat yönünde, 1'den", s32, g32, {}),
        numbered("Mahallenin son ada numarası 120: 121'den", s32, g32, {"after": 120}, after=120),
        numbered("Büyük numara: 999999'dan sonra", s32, g32, {"after": 999999}, after=999999),
        numbered("Yalnız seçilen üç ada; merkez onlarınki", s32, g32, {"uids": [zc.uid(i) for i in (1, 5, 6)]},
                 ids=[1, 5, 6]),
        numbered("Seçilen tek ada", s32, g32, {"uids": [zc.uid(2)], "after": 7}, ids=[2], after=7),
    ]
    g42 = grid(4, 2)
    out.append(numbered("Dört sütun iki sıra", setup(g42), g42, {}))
    g33 = grid(3, 3)
    out.append(numbered("Üç sütun üç sıra: ortadaki ada en sonda değil, yönüne göre", setup(g33), g33, {}))
    # Two blocks in the same direction from the centre: the nearer first.
    ray = [(0, 0, 10, 10), (100, 100, 110, 110), (200, 200, 210, 210), (-200, 200, -190, 210), (300, -100, 310, -90)]
    out.append(numbered("Aynı yönde iki ada: merkeze yakın olan önce", setup(ray), ray, {}))
    # Unequal sizes: the large block draws the centre to it.
    sizes = [(0, 0, 200, 100), (210, 0, 230, 20), (210, 30, 230, 50), (0, 110, 20, 130)]
    out.append(numbered("Büyük ada merkezi kendine çeker", setup(sizes), sizes, {}))
    old = {i: {"Ada": str(50 + i), "Kullanim": "park"} for i in range(1, 7)}
    out.append(numbered("Eski numaralar yenisiyle değişir, öbür öznitelikler kalır", setup(g32, attrs=old), g32, {},
                        attrs=old))
    ids = [e["id"] for e in s32["entities"]]
    seq = order(g32, ids)
    out.append({"name": "Plan: sıra ve numaralar; hiçbir şey yazılmaz", "setup": s32, "steps": [
        {"op": "plan", "input": {"after": 10},
         "result": zr.completed({"blocks": [{"uid": zc.uid(i), "number": str(11 + k)} for k, i in enumerate(seq)],
                                 "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    same = {i: {"Ada": str(k + 1)} for k, i in enumerate(seq)}
    out.append({"name": "Numaralar zaten öyleyse hiçbir şey yazılmaz", "setup": setup(g32, attrs=same), "steps": [
        {"op": "execute", "input": {},
         "result": zr.completed({"blocks": [{"uid": zc.uid(i), "number": str(k + 1)} for k, i in enumerate(seq)],
                                 "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    line = {"kind": "line", "id": 0, "layerId": "serbest", "attrs": {}, "a": P(0, -50), "b": P(100, -50)}
    with_line = setup(g32, extra=[line])
    locked_tree = [dict(n, children=[dict(c, locked=True) if c["id"] == "karar" else c for c in n["children"]])
                   if n["type"] == "group" else n for n in zr.layers()]
    out += [
        refused("Seçim boş", {"uids": []}, "no_entities", "Numaralanacak ada yok. En az bir nesnenin kalıcı kimliğini verin.",
                "uids", s32),
        refused("Kimlik UUID değil", {"uids": ["K1"]}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                "uids[0]", s32),
        refused("Olmayan nesne", {"uids": [zc.uid(99)]}, "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.",
                "uids[0]", s32),
        refused("Çizgi ada değil", {"uids": [zc.uid(1), zc.uid(7)]}, "not_a_decision",
                "Nesne imar planının adası değil; numara adaya verilir. Adayı Ada ile tanımlayın.", "uids[1]", with_line),
        refused("Adası olmayan çizim", {}, "no_plan_areas",
                "Numaralanacak ada yok: önce Ada ile adaları tanımlayın ya da yolları çizin.", None, setup([], extra=[line])),
        refused("Beklenen sürüm sayı değil", {"expectedRevision": "on iki"}, "invalid_revision", zr.INVALID_REVISION,
                "expectedRevision", s32),
        refused("Adalar kilitli katmanda: hiçbiri numaralanmaz", {}, "layer_locked",
                "Bir ada kilitli “Karar alanları” katmanında; hiçbir ada numaralanmadı. Kilidi Katmanlar panelinden açın.",
                None, setup(g32, layer_tree=locked_tree)),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s32, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": {}, "result": "$any"},
        {"op": "execute", "input": {"after": 5, "expectedRevision": "$old"},
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.blocks.number",
            "commandVersion": 1, "title": "Adaları numarala",
            "note": "Written by scripts/fixtures/zoning_block_numbers_cases.py from docs/adr/9255 §32; do not edit by hand.",
            "setup": setup(grid(3, 2)), "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning block numbers cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
