#!/usr/bin/env python3
"""The shared cases of `cad.zoning.roads.edit` (Yol düzenle), docs/adr/9255 §22, without KentOS code.

    python3 scripts/fixtures/zoning_road_edit_cases.py           # writes the file
    python3 scripts/fixtures/zoning_road_edit_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.roads.edit.json. The plan is zoning_roads_cases.py's 200 × 100 m boundary with
vertical roads and their blocks. What the ADR says, by hand:

- The roads take the values given (Genislik, Tur; DonusYaricapi written, or taken away by 0); the blocks follow as for
  a drawn road: each old block keeps its object (id, attributes) on the new block it overlaps most, its shape the
  rectangle the new widths leave (zoning_roads_cases.py's rings).
- changedBlocks counts the new blocks whose outline is not an old one's.
- A parcel is cut when more than 0.01 m² of it lies outside the new blocks where before there was not.
- The width sign bound to a road takes its new attributes.
"""

import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

P = zr.P

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.roads.edit.json"
STEP = "Yol düzenle"
P, H, W = zr.P, zr.H, zr.W
ring, block, road_entity = zr.block_ring, zr.block, zr.road_entity
DECISION = {"KararKimlik": "K1", "Kullanim": "konut"}
CUT2 = {"code": "parcels_cut",
        "message": "Yolun yeni genişliği 2 parsele giriyor; parseller yeniden bölünmedi. Adayı Parsellere böl ile yeniden bölün."}


def layers(locked_roads=False):
    out = zr.layers() + [zc.node("parsel", "Parsel sınırı"), zc.node("isaret", "İşaretler")]
    if locked_roads:
        out = [dict(n, children=[dict(c, locked=True) if c["id"] == "yollar" else c for c in n["children"]])
               if n["type"] == "group" else n for n in out]
    return out


def one_road(width=10.0, kind="tasit", turn=None, extra=(), locked=False):
    """A road down the middle and its two blocks (the left one decided), then `extra`."""
    left, right = zr.sides(width)
    ents = [zr.boundary(1), road_entity(2, [(100, 0), (100, H)], width, kind, turn=turn),
            block(3, left, dict(DECISION)), block(4, right)]
    ents += [dict(e, id=5 + k) for k, e in enumerate(extra)]
    return zr.setup(ents, layer_tree=layers(locked))


def two_roads():
    """Roads at x = 60 and x = 140, 10 m: three blocks."""
    ents = [zr.boundary(1), road_entity(2, [(60, 0), (60, H)], 10.0), road_entity(3, [(140, 0), (140, H)], 10.0),
            block(4, ring(0, 0, 55, H)), block(5, ring(65, 0, 135, H)), block(6, ring(145, 0, W, H))]
    return zr.setup(ents, layer_tree=layers())


def e_in(uids, **values):
    return {"uids": [zc.uid(u) for u in uids], **values}


def edited(name, s_, step_input, roads, blocks, changed, warnings=(), parcels=(), others=None, trimmed=()):
    """The roads (entities with their ids) and the blocks after (entities with their ids) written; `others` more
    entities the step changes (a sign)."""
    ids = [e["id"] for e in s_["entities"]]
    entities = {str(e["id"]): e for e in list(roads) + list(blocks) + list(others or [])}
    out = {"uids": [zc.uid(r["id"]) for r in roads], "blocks": len(blocks), "changedBlocks": changed}
    if parcels:
        out["parcels"] = [zc.uid(p) for p in parcels]
    if trimmed:
        out["trimmed"] = [zc.uid(p) for p in trimmed]
    out["revision"] = "$current"
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings),
         "expect": {"ids": ids, "entities": entities, "canUndo": True, "dirty": True, "revision": "changed"},
         "within": 1e-6},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True,
                                                   "entities": {str(e["id"]): e for e in s_["entities"]}}}]}


def refused(name, step_input, code, message, path, s_, non_finite=None):
    return zr.refused(name, step_input, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def narrow(kind, width, least, at=0):
    return zr.warning("plan_road_narrow",
                      f"{kind} {zr.number_text(width)} m: Mekânsal Planlar Yapım Yönetmeliği gelişme alanında en az "
                      f"{zr.number_text(least)} m ister (m.26/6-c); yine çizildi.", f"uids[{at}]")


def cases():
    s1 = one_road()
    out = []
    l15, r15 = zr.sides(15.0)
    out.append(edited("Genişlik 10 m'den 15 m'ye: iki ada daralır, nesneleri ve kararı kalır", s1, e_in([2], width=15),
                      [road_entity(2, [(100, 0), (100, H)], 15.0)],
                      [block(3, l15, dict(DECISION)), block(4, r15)], 2))
    l8, r8 = zr.sides(8.0)
    out.append(edited("Daraltılınca adalar genişler; 10 m'den dar taşıt yolu uyarıyla", s1, e_in([2], width=8),
                      [road_entity(2, [(100, 0), (100, H)], 8.0)], [block(3, l8, dict(DECISION)), block(4, r8)], 2,
                      warnings=[narrow("Taşıt yolu", 8, 10)]))
    out.append(edited("Yalnız tür: yaya yolu; adalar değişmez", s1, e_in([2], kind="yaya"),
                      [road_entity(2, [(100, 0), (100, H)], 10.0, "yaya")],
                      [block(3, zr.sides(10.0)[0], dict(DECISION)), block(4, zr.sides(10.0)[1])], 0))
    out.append(edited("Yaya yolu 2 m: yaya yolunun en azı 3 m, uyarıyla", s1, e_in([2], width=2, kind="yaya"),
                      [road_entity(2, [(100, 0), (100, H)], 2.0, "yaya")],
                      [block(3, zr.sides(2.0)[0], dict(DECISION)), block(4, zr.sides(2.0)[1])], 2,
                      warnings=[narrow("Yaya yolu", 2, 3)]))
    out.append(edited("Dönüş dairesi yazılır; uçları sınırda yolun adaları değişmez", s1, e_in([2], turn=9),
                      [road_entity(2, [(100, 0), (100, H)], 10.0, turn=9.0)],
                      [block(3, zr.sides(10.0)[0], dict(DECISION)), block(4, zr.sides(10.0)[1])], 0))
    s_turn = one_road(turn=9.0)
    out.append(edited("Dönüş dairesi 0: kalkar", s_turn, e_in([2], turn=0),
                      [road_entity(2, [(100, 0), (100, H)], 10.0)],
                      [block(3, zr.sides(10.0)[0], dict(DECISION)), block(4, zr.sides(10.0)[1])], 0))
    # The road's cross-section (docs/adr/9255 §46): sidewalk, median and bicycle lane are its attributes; the blocks
    # stay (the width between the block edges is the same).
    sides10 = [block(3, zr.sides(10.0)[0], dict(DECISION)), block(4, zr.sides(10.0)[1])]

    def sectioned(width=10.0, **attrs):
        e = road_entity(2, [(100, 0), (100, H)], width)
        e["attrs"] = {**e["attrs"], **attrs}
        return e
    out.append(edited("Kaldırım 3 m: yolun özniteliği, adalar değişmez", s1, e_in([2], sidewalk=3),
                      [sectioned(Kaldirim="3")], sides10, 0))
    out.append(edited("Kaldırım 2 m: yönetmeliğin en darı 2,25 m, uyarıyla", s1, e_in([2], sidewalk=2),
                      [sectioned(Kaldirim="2")], sides10, 0,
                      warnings=[zr.warning("sidewalk_narrow",
                                           "Kaldırım 2 m: Yaya Yolları ve Kaldırımların Tasarım Kuralları Hakkında "
                                           "Yönetmelik'in Ek-2 Tablo-1'indeki en dar ölçü 2,25 m'dir (konut alanında "
                                           "sokak); yine yazıldı.", "sidewalk")]))
    out.append(edited("Refüj 2 m ve bisiklet şeridi 1,5 m", s1, e_in([2], median=2, cycle=1.5),
                      [sectioned(Refuj="2", BisikletSeridi="1.5")], sides10, 0))
    out.append(edited("Bisiklet şeridi 1 m: en azı 1,30 m, uyarıyla", s1, e_in([2], cycle=1),
                      [sectioned(BisikletSeridi="1")], sides10, 0,
                      warnings=[zr.warning("cycle_narrow",
                                           "Bisiklet şeridi 1 m: Bisiklet Yolları Yönetmeliği tek yönlü şeride en az "
                                           "1,30 m ister (m.4/8, Ek-1), emniyet mesafesi ayrıca; yine yazıldı.",
                                           "cycle")]))
    s_walk = copy.deepcopy(s1)
    s_walk["entities"][1]["attrs"]["Kaldirim"] = "3"
    out.append(edited("Kaldırım 0: kalkar", s_walk, e_in([2], sidewalk=0), [sectioned()], sides10, 0))
    # The road areas drawn follow the road (docs/adr/9255 §50): its sidewalks move with the blocks' edges in the same
    # step, the same objects.
    def area(eid, x0, x1):
        return {"kind": "polygon", "id": eid, "layerId": "yollar", "attrs": {"Yol alanı": "kaldırım"},
                "pts": [P(x0, 0), P(x1, 0), P(x1, H), P(x0, H)]}
    s_areas = copy.deepcopy(s1)
    s_areas["entities"][1]["attrs"]["Kaldirim"] = "3"
    s_areas["entities"] += [area(5, 95, 98), area(6, 102, 105)]
    s_areas["uids"] += [zc.uid(5), zc.uid(6)]
    l12a, r12a = zr.sides(12.0)
    out.append(edited("Çizilmiş yol alanları yolu izler: kaldırımlar yeni kenarlara kayar", s_areas, e_in([2], width=12),
                      [sectioned(12.0, Kaldirim="3")], [block(3, l12a, dict(DECISION)), block(4, r12a)], 2,
                      others=[area(5, 94, 97), area(6, 103, 106)]))
    l12, r12 = zr.sides(12.0)
    out.append(edited("Genişlik 12 m ve kaldırım 3 m birlikte: adalar daralır", s1, e_in([2], width=12, sidewalk=3),
                      [sectioned(12.0, Kaldirim="3")], [block(3, l12, dict(DECISION)), block(4, r12)], 2))
    s2 = two_roads()
    out.append(edited("Bir yolun genişliği: yalnız iki yanındaki adalar değişir", s2, e_in([2], width=14),
                      [road_entity(2, [(60, 0), (60, H)], 14.0)],
                      [block(4, ring(0, 0, 53, H)), block(5, ring(67, 0, 135, H)), block(6, ring(145, 0, W, H))], 2))
    out.append(edited("İki yol tek adımda", s2, e_in([2, 3], width=12),
                      [road_entity(2, [(60, 0), (60, H)], 12.0), road_entity(3, [(140, 0), (140, H)], 12.0)],
                      [block(4, ring(0, 0, 54, H)), block(5, ring(66, 0, 134, H)), block(6, ring(146, 0, W, H))], 3))
    # A parcel that already ran 3 m into the road at x = 60 is not cut by widening the road at x = 140.
    over = {"kind": "polygon", "id": 7, "layerId": "parsel", "attrs": {"Ada": "1", "Parsel": "1"},
            "pts": [P(x, y) for x, y in zr.lowest_first([(50, 0), (58, 0), (58, 20), (50, 20)])]}
    s_over = zr.setup(s2["entities"] + [over], layer_tree=layers())
    out.append(edited("Önceden yola taşan parsel öbür yolun genişliğiyle kesilmiş sayılmaz", s_over, e_in([3], width=12),
                      [road_entity(3, [(140, 0), (140, H)], 12.0)],
                      [block(4, ring(0, 0, 55, H)), block(5, ring(65, 0, 134, H)), block(6, ring(146, 0, W, H))], 2))
    # The same width: nothing changes, nothing is written (no undo step).
    out.append({"name": "Aynı genişlik: hiçbir şey değişmez, adım yazılmaz", "setup": s2, "steps": [
        {"op": "execute", "input": e_in([3], width=10),
         "result": zr.completed({"uids": [zc.uid(3)], "blocks": 3, "changedBlocks": 0, "revision": "$current"}),
         "expect": zr.unchanged([e["id"] for e in s2["entities"]])}]})
    # Parcels in the left block: the two on the road's side are cut by 16 m, the far one is not.
    parcels = [{"kind": "polygon", "id": 0, "layerId": "parsel", "attrs": {"Ada": "1", "Parsel": str(n)},
                "pts": [P(x, y) for x, y in zr.lowest_first(pts)]}
               for n, pts in enumerate([[(0, 0), (40, 0), (40, H), (0, H)], [(40, 0), (95, 0), (95, 50), (40, 50)],
                                        [(40, 50), (95, 50), (95, H), (40, H)]], start=1)]
    s_p = one_road(extra=parcels)
    l16, r16 = zr.sides(16.0)
    out.append(edited("16 m: yola komşu iki parsele girer, uzaktaki girmez; parseller yeniden bölünmez", s_p,
                      e_in([2], width=16), [road_entity(2, [(100, 0), (100, H)], 16.0)],
                      [block(3, l16, dict(DECISION)), block(4, r16)], 2,
                      warnings=[CUT2],
                      parcels=[6, 7]))
    # Trimmed: the two parcels on the road's side end at the new block edge, x = 92; the far one stays.
    def trimmed_parcel(eid, n, box):
        x0, y0, x1, y1 = box
        return {"kind": "polygon", "id": eid, "layerId": "parsel", "attrs": {"Ada": "1", "Parsel": str(n)},
                "pts": [P(x, y) for x, y in zr.lowest_first([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])]}
    cut2_trimmed = {"code": "parcels_cut",
                    "message": "Yolun yeni genişliği 2 parsele giriyor; 2 parsel yeni yol kenarına kırpıldı, yeniden bölünmedi."}
    out.append(edited("Parseller kırpılır: yola giren iki parsel yeni yol kenarında biter", s_p,
                      e_in([2], width=16, trimParcels=True), [road_entity(2, [(100, 0), (100, H)], 16.0)],
                      [block(3, l16, dict(DECISION)), block(4, r16)], 2, warnings=[cut2_trimmed], parcels=[6, 7],
                      others=[trimmed_parcel(6, 2, (40, 0, 92, 50)), trimmed_parcel(7, 3, (40, 50, 92, H))],
                      trimmed=[6, 7]))
    out.append(edited("Kırpma istenir ama parsele girilmez: hiçbir parsel değişmez", s_p,
                      e_in([2], width=8, trimParcels=True), [road_entity(2, [(100, 0), (100, H)], 8.0)],
                      [block(3, l8, dict(DECISION)), block(4, r8)], 2, warnings=[narrow("Taşıt yolu", 8, 10)]))
    locked_parcels = one_road(extra=parcels)
    locked_parcels["layers"] = [dict(n, locked=True) if n["id"] == "parsel" else n for n in locked_parcels["layers"]]
    out.append(refused("Kırpılacak parseller kilitli katmanda: hiçbir yol değişmez", e_in([2], width=16, trimParcels=True),
                       "layer_locked",
                       "Kırpılacak parseller kilitli “Parsel sınırı” katmanında; hiçbir yol değişmedi. Kilidi Katmanlar panelinden açın ya da parselleri kırpmadan deneyin.",
                       "trimParcels", locked_parcels))
    out.append(edited("Daraltmak parsele girmez", s_p, e_in([2], width=8),
                      [road_entity(2, [(100, 0), (100, H)], 8.0)], [block(3, l8, dict(DECISION)), block(4, r8)], 2,
                      warnings=[narrow("Taşıt yolu", 8, 10)]))
    # A width sign bound to the road takes the new width.
    sign = {"kind": "point", "id": 0, "layerId": "isaret", "attrs": {"Genislik": "10", "Tur": "tasit"},
            "symbol": "genel.nokta.imar.yol-genisligi", "symbolOf": zc.uid(2), "p": P(100, 50),
            "symbolPlace": {"size": 3.5, "unit": "paper", "angle": 90}}
    s_s = one_road(extra=[sign])
    out.append(edited("Yola bağlı genişlik işareti yeni genişliği yazar", s_s, e_in([2], width=15),
                      [road_entity(2, [(100, 0), (100, H)], 15.0)], [block(3, l15, dict(DECISION)), block(4, r15)], 2,
                      others=[dict(sign, id=5, attrs={"Genislik": "15", "Tur": "tasit"})]))
    plan_blocks = [block(0, b) for b in (l15, r15)]
    out.append({"name": "Plan: yolun yeni hâli, adalar, değişen ada sayısı; hiçbir şey yazılmaz", "setup": s1, "steps": [
        {"op": "plan", "input": e_in([2], width=15),
         "result": zr.completed({"entities": [road_entity(2, [(100, 0), (100, H)], 15.0)], "blocks": plan_blocks,
                                 "changedBlocks": 2, "revision": "$current"}),
         "expect": zr.unchanged([1, 2, 3, 4]), "within": 1e-6}]})
    out.append({"name": "Plan: kesilecek parseller", "setup": s_p, "steps": [
        {"op": "plan", "input": e_in([2], width=16),
         "result": zr.completed({"entities": [road_entity(2, [(100, 0), (100, H)], 16.0)],
                                 "blocks": [block(0, b) for b in (l16, r16)], "changedBlocks": 2,
                                 "parcels": [zc.uid(6), zc.uid(7)], "revision": "$current"},
                                [CUT2]),
         "expect": zr.unchanged([e["id"] for e in s_p["entities"]]), "within": 1e-6}]})
    locked = one_road(locked=True)
    out += [
        refused("Yol yok", e_in([], width=12), "no_entities",
                "Düzenlenecek yol yok. En az bir nesnenin kalıcı kimliğini verin.", "uids", s1),
        refused("Değer yok", e_in([2]), "invalid_input",
                "Yolun yeni değeri verilmedi; genişlik, tür, dönüş dairesi, kaldırım, refüj ya da bisiklet şeridinden en az birini verin.",
                None, s1),
        refused("Kaldırımlar ve refüj yolu dolduruyor: 2 × 4 + 2 = 10 m", e_in([2], sidewalk=4, median=2),
                "plan_road_width",
                "Kaldırımlar (8 m), refüj (2 m) ve bisiklet şeritleri (0 m) 10 m'lik yolun tamamını kaplıyor; taşıt "
                "yoluna yer kalmıyor. Yolu genişletin ya da bunları daraltın.", "uids[0]", s1),
        refused("Kaldırım sonlu değil", e_in([2], sidewalk=3), "not_finite",
                zr.not_finite_text("Kaldırımın genişliği", "Metre olarak sonlu bir sayı verin."), "sidewalk", s1,
                {"sidewalk": "NaN"}),
        refused("Refüj eksi", e_in([2], median=-1), "plan_road_width",
                "Refüjün genişliği -1 m; 0'dan büyük, en çok 200 m olmalı.", "median", s1),
        refused("Bisiklet şeridi 250 m", e_in([2], cycle=250), "plan_road_width",
                "Bisiklet şeridinin genişliği 250 m; 0'dan büyük, en çok 200 m olmalı.", "cycle", s1),
        refused("Kimlik UUID değil", {"uids": ["K1"], "width": 12}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                "uids[0]", s1),
        refused("Olmayan nesne", e_in([99], width=12), "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.", "uids[0]", s1),
        refused("Ada yol değil", e_in([3], width=12), "not_a_plan_road",
                "Nesne imar planının yolu değil; genişliği ve türü yalnız planın yollarında değişir. Yolu Yol ya da "
                "Plandaki yeri › Yol ile planın yolu yapın.", "uids[0]", s1),
        refused("Genişlik sonlu değil", e_in([2], width=12), "not_finite",
                zr.not_finite_text("Yolun genişliği", "Metre olarak sonlu bir sayı verin."), "width", s1,
                {"width": "NaN"}),
        refused("Genişlik 0", e_in([2], width=0), "plan_road_width",
                "Yolun genişliği 0 m; 0'dan büyük, en çok 200 m olmalı.", "width", s1),
        refused("Genişlik 250 m", e_in([2], width=250), "plan_road_width",
                "Yolun genişliği 250 m; 0'dan büyük, en çok 200 m olmalı.", "width", s1),
        refused("Dönüş dairesi eksi", e_in([2], turn=-5), "plan_road_width",
                "Dönüş dairesinin yarıçapı -5 m; 0'dan büyük, en çok 200 m olmalı.", "turn", s1),
        refused("Beklenen sürüm sayı değil", e_in([2], width=12, expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision", s1),
        refused("Yol kilitli katmanda: hiçbir yol değişmez", e_in([2], width=12), "layer_locked",
                "Yol kilitli “Yollar” katmanında; hiçbir yol değişmedi. Kilidi Katmanlar panelinden açın.", None, locked),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s1, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": e_in([2], width=12), "result": "$any"},
        {"op": "execute", "input": e_in([2], width=14, expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.roads.edit",
            "commandVersion": 1, "title": "Yol düzenle",
            "note": "Written by scripts/fixtures/zoning_road_edit_cases.py from docs/adr/9255 §22; do not edit by hand.",
            "setup": one_road(), "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning road edit cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
