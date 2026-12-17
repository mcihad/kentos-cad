#!/usr/bin/env python3
"""The shared cases of `cad.zoning.setbacks.draw` (Yapı yaklaşma sınırı), docs/adr/9255 §19, without KentOS code.

    python3 scripts/fixtures/zoning_setbacks_cases.py           # writes the file
    python3 scripts/fixtures/zoning_setbacks_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.setbacks.draw.json. The plan is zoning_roads_cases.py's boundary, a road 10 m
wide at x = 100 (and, in the corner case, one at y = 50), a block left of it and rectangular parcels on `parsel`. What
the ADR says, by hand:

- A parcel's ring runs counter-clockwise; an edge whose middle is half a road's width from its axis is a front; an
  edge whose outward normal is against the first front's (dot < −0.5) a rear; the others sides. No front: the longest
  edge (the first of equals) is the front, said.
- Distances: OnCekme, YanCekme, ArkaCekme of the block the parcel's centroid lies in, else front 5, side 3 + 0.5 a
  storey above 4 (KatAdedi, else 4), rear as the side; Nizam B: sides 0.
- The line is the parcel cut by each edge's inward offset; it runs counter-clockwise from its lowest vertex, a closed
  polyline on `yapi-yaklasma` with the parcel's Ada and Parsel. TAKS × the parcel's area against the building area:
  TAKS governs when smaller (PAİY 20/3).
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
import zoning_layout_cases as zl  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.setbacks.draw.json"
P, H = zr.P, zr.H
BLOCK = [(0.0, 0.0), (95.0, 0.0), (95.0, 100.0), (0.0, 100.0)]
ATTRS = {"KararKimlik": "K1", "Kullanim": "gelisme-konut", "Nizam": "A", "KatAdedi": "3", "Ada": "101"}
FRONT_ROW = (47.5, 0, 95, 50)
BACK_ROW = (0, 0, 47.5, 50)


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def parcel(eid, box, number, layer="parsel"):
    return {"kind": "polygon", "id": eid, "layerId": layer, "attrs": {"Ada": "101", "Parsel": number},
            "pts": [P(x, y) for x, y in rect(*box)]}


def layers(locked=False, setbacks=False):
    out = zr.layers() + [zc.node("parsel", "Parsel sınırı")]
    if locked or setbacks:
        out.append({**zc.node("yapi-yaklasma", "Yapı yaklaşma sınırı"), "locked": locked})
    return out


def setup(parcels, attrs=None, roads=((100, 0, 100, H),), extra=(), locked=False):
    ents = [zr.boundary(1)]
    eid = 2
    for x0, y0, x1, y1 in roads:
        ents.append(zr.road_entity(eid, [(x0, y0), (x1, y1)], 10.0))
        eid += 1
    ents.append(zr.block(eid, BLOCK, dict(ATTRS if attrs is None else attrs)))
    ents += parcels + list(extra)
    return zr.setup(ents, layer_tree=layers(locked, bool(extra)))


def seg_dist(p, a, b):
    return zl.seg_dist(p, a, b)


def on_box(m, box):
    """Whether the point lies on the rectangle's boundary."""
    x0, y0, x1, y1 = box
    return any(seg_dist(m, a, b) < 1e-6 for a, b in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)),
                                                      ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))])


def setback(box, attrs, roads, partners=()):
    """`partners`: the boxes of the parcels this one is attached to (docs/adr/9255 §35): a side whose middle lies on
    one of them is 0."""
    ring = rect(*box)
    n = len(ring)
    edge = lambda i: (ring[i], ring[(i + 1) % n])  # noqa: E731
    length = lambda i: math.dist(*edge(i))  # noqa: E731

    def faces(i):
        a, b = edge(i)
        m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        return any(abs(seg_dist(m, (x0, y0), (x1, y1)) - 5.0) < 0.05 for x0, y0, x1, y1 in roads)

    fronts = [i for i in range(n) if faces(i)]
    frontless = not fronts
    if frontless:
        best = 0
        for i in range(1, n):
            if length(i) > length(best):
                best = i
        fronts = [best]

    def outward(i):
        a, b = edge(i)
        L = length(i)
        return ((b[1] - a[1]) / L, -(b[0] - a[0]) / L)

    num = lambda k: float(attrs[k]) if k in attrs else None  # noqa: E731
    above = max((num("KatAdedi") or 4.0) - 4.0, 0.0)
    front = num("OnCekme") if num("OnCekme") is not None else 5.0
    side = 0.0 if attrs.get("Nizam") == "B" else (num("YanCekme") if num("YanCekme") is not None else 3 + 0.5 * above)
    rear = num("ArkaCekme") if num("ArkaCekme") is not None else 3 + 0.5 * above
    first = outward(fronts[0])
    cut = list(ring)
    for i in range(n):
        o = outward(i)
        a_, b_ = edge(i)
        mid = ((a_[0] + b_[0]) / 2, (a_[1] + b_[1]) / 2)
        if i in fronts:
            d = front
        elif o[0] * first[0] + o[1] * first[1] < -0.5:
            d = rear
        elif any(on_box(mid, pb) for pb in partners):
            d = 0.0
        else:
            d = side
        if d <= 0 or len(cut) < 3:
            continue
        a, _ = edge(i)
        nn = (-o[0], -o[1])
        cut = zl.clip(cut, lambda p, a=a, nn=nn, d=d: (p[0] - a[0]) * nn[0] + (p[1] - a[1]) * nn[1] - d, 1)
    area = abs(zl.shoelace(cut)) if len(cut) >= 3 else 0.0
    return (zl.tidy(cut) if area > 1e-6 else None), area, frontless


def drawn(name, s_, step_input, chosen, attrs=None, roads=((100, 0, 100, H),), removed=()):
    attrs = dict(ATTRS if attrs is None else attrs)
    base_ids = [e["id"] for e in s_["entities"]]
    start = max(base_ids) + 1
    entities, rows, uids, empty, frontless = {}, [], [], [], []
    nid = start
    def box_of(e):
        xs = [p["x"] - zr.X0 for p in e["pts"]]
        ys = [p["y"] - zr.Y0 for p in e["pts"]]
        return (min(xs), min(ys), max(xs), max(ys))

    every = [e for e in s_["entities"] if e.get("layerId") == "parsel"]
    order = attrs.get("Nizam", "")
    for e in chosen:
        box = box_of(e)
        number = e["attrs"]["Parsel"]
        n = int(number) if number.isdigit() else None
        twin = (n + 1 if n % 2 == 1 else n - 1) if n is not None else None
        partners = [box_of(o) for o in every if o["id"] != e["id"] and (
            order == "BL" or (order == "I" and twin is not None and o["attrs"]["Parsel"] == str(twin)))]
        ring, area, no_front = setback(box, attrs, roads, partners)
        if no_front:
            frontless.append(number)
        parcel_area = (box[2] - box[0]) * (box[3] - box[1])
        row = {"parcel": zc.uid(e["id"]), "number": number, "buildable": area}
        taks = float(attrs["TAKS"]) if "TAKS" in attrs else None
        if taks is not None:
            row["taksArea"] = taks * parcel_area
        row["taksGoverns"] = taks is not None and taks * parcel_area < area
        rows.append(row)
        if ring is None:
            empty.append(number)
            continue
        entities[str(nid)] = {"kind": "polyline", "id": nid, "layerId": "yapi-yaklasma",
                              "attrs": {"Ada": "101", "Parsel": number}, "closed": True,
                              "pts": [P(x, y) for x, y in ring]}
        uids.append(f"$uidOf:{nid}")
        nid += 1
    warnings = []
    if empty:
        warnings.append(zr.warning("setback_empty",
                                   f"{len(empty)} parsel çekmelerine yetmiyor, yapı yaklaşma sınırı çizilmedi: {', '.join(empty)}.",
                                   "uids"))
    if frontless:
        warnings.append(zr.warning("no_road_front",
                                   f"{len(frontless)} parsel hiçbir yola bakmıyor; en uzun kenarı ön sayıldı: {', '.join(frontless)}. Cephesiz parsel olmaz (PAİY m.6).",
                                   "uids"))
    out = {"uids": uids, "parcels": rows, "removed": len(removed), "revision": "$current"}
    ids = sorted((set(base_ids) - set(removed)) | set(range(start, nid)))
    expect = {"ids": ids, "entities": entities, "canUndo": True, "dirty": True, "revision": "changed"}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings), "expect": expect,
         "within": 1e-6},
        {"op": "undo", "returns": "Yapı yaklaşma sınırı",
         "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}


def s_in(*ids, **extra):
    out = {"uids": [zc.uid(i) for i in ids]}
    out.update(extra)
    return out


A = parcel(4, FRONT_ROW, "1")
B = parcel(5, BACK_ROW, "2")
BASE = setup([A, B])
IDS = [1, 2, 3, 4, 5]


def refused(name, step_input, code, message, path, setup_=None, ids=None):
    c = zr.refused(name, step_input, code, message, path, ids or IDS)
    c["setup"] = setup_ if setup_ is not None else BASE
    return c


def cases():
    out = [
        drawn("Yola bakan parsel: ön 5, yan ve arka 3 m; adım “Yapı yaklaşma sınırı”", BASE, s_in(4), [A]),
        drawn("Yola bakmayan parsel: en uzun kenarı ön, uyarıyla", BASE, s_in(5), [B]),
        drawn("Ada verilince bütün parselleri", BASE, s_in(3), [A, B]),
        drawn("TAKS 0,30: küçük olan TAKS", setup([A, B], {**ATTRS, "TAKS": "0.3"}), s_in(4), [A],
              {**ATTRS, "TAKS": "0.3"}),
        drawn("Bitişik nizam: yan çekme yok", setup([A, B], {**ATTRS, "Nizam": "B"}), s_in(4), [A],
              {**ATTRS, "Nizam": "B"}),
        drawn("Adanın çekmeleri: ön 10, yan 4, arka 6",
              setup([A, B], {**ATTRS, "OnCekme": "10", "YanCekme": "4", "ArkaCekme": "6"}), s_in(4), [A],
              {**ATTRS, "OnCekme": "10", "YanCekme": "4", "ArkaCekme": "6"}),
        drawn("8 kat: yan ve arka 5 m", setup([A, B], {**ATTRS, "KatAdedi": "8"}), s_in(4), [A],
              {**ATTRS, "KatAdedi": "8"}),
    ]
    out.append(drawn("Ada ve parseli birlikte verilir: her parsel bir kez", BASE, s_in(4, 3), [A, B]))
    out.append(drawn("İkiz nizam: arka arkaya iki parselin ortak kenarı arkadır, çekilir", setup([A, B], {**ATTRS, "Nizam": "I"}), s_in(4), [A],
                     {**ATTRS, "Nizam": "I"}))
    # Three parcels side by side along the road, 25 m each (docs/adr/9255 §35).
    row = [parcel(4, (47.5, 0, 95, 25), "1"), parcel(5, (47.5, 25, 95, 50), "2"), parcel(6, (47.5, 50, 95, 75), "3")]
    out.append(drawn("İkiz nizam: 1 ile 2 eş, ortak yanları bitişik; 3'ün yanları çekilir",
                     setup(row, {**ATTRS, "Nizam": "I"}), s_in(3), row, {**ATTRS, "Nizam": "I"}))
    out.append(drawn("Blok nizam: komşu parsellerin ortak yanları bitişik, blok başlarının dış yanı çekilir",
                     setup(row, {**ATTRS, "Nizam": "BL"}), s_in(3), row, {**ATTRS, "Nizam": "BL"}))
    out.append(drawn("Ayrık nizam: bütün yanlar çekilir", setup(row), s_in(3), row))
    loose = parcel(4, (105, 0, 150, 40), "7")
    out.append(drawn("Adanın içinde olmayan parsel: yönetmeliğin çekmeleri", setup([loose]), s_in(4), [loose], {}))
    corner = parcel(5, (60, 0, 95, 45), "1")
    roads2 = ((100, 0, 100, H), (0, 50, 200, 50))
    out.append(drawn("Köşe parsel: iki ön", setup([corner], roads=roads2), s_in(5), [corner], roads=roads2))
    tiny = parcel(4, (89, 0, 95, 6), "1")
    out.append(drawn("Küçük parsel çekmelere yetmez: çizilmez, uyarıyla", setup([tiny]), s_in(4), [tiny]))
    old = {"kind": "polyline", "id": 6, "layerId": "yapi-yaklasma", "attrs": {"Parsel": "1"}, "closed": True,
           "pts": [P(60, 10), P(80, 10), P(80, 30), P(60, 30)]}
    out.append(drawn("Önceki sınır aynı adımda kalkar", setup([A, B], extra=[old]), s_in(4), [A], removed=[6]))
    out += [
        refused("Parsel yok", {"uids": []}, "no_entities",
                "Yapı yaklaşma sınırı çizilecek parsel yok. En az bir nesnenin kalıcı kimliğini verin.", "uids"),
        refused("Kimlik UUID değil", {"uids": ["K1"]}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                "uids[0]"),
        refused("Olmayan nesne", s_in(99), "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.",
                "uids[0]"),
        refused("Yol parsel değil", s_in(4, 2), "not_a_parcel",
                "Nesne parsel katmanında bir alan ya da imar planının adası değil; yapı yaklaşma sınırı parsele çizilir.",
                "uids[1]"),
        refused("Beklenen sürüm sayı değil", s_in(4, expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision"),
        refused("Katman kilitli", s_in(4), "layer_locked",
                "“Yapı yaklaşma sınırı” katmanı kilitli; Yapı yaklaşma sınırı bu katmana yazar. Kilidi Katmanlar panelinden açın.",
                None, setup_=setup([A, B], locked=True)),
    ]
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": BASE, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": s_in(4), "result": "$any"},
        {"op": "execute", "input": s_in(5, expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.setbacks.draw",
            "commandVersion": 1, "title": "Yapı yaklaşma sınırı",
            "note": "Written by scripts/fixtures/zoning_setbacks_cases.py from docs/adr/9255 §19; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning setbacks cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
