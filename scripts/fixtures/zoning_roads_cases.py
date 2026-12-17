#!/usr/bin/env python3
"""The shared cases of `cad.zoning.roads.create` (Yol) and `cad.zoning.parts.set` (Plandaki yeri), docs/adr/9255, without
KentOS code.

    python3 scripts/fixtures/zoning_roads_cases.py           # writes the two files
    python3 scripts/fixtures/zoning_roads_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.roads.create.json and cad.zoning.parts.set.json. The plan is a 200 × 100 m
boundary at a large coordinate, its roads straight and square to it, so every block is a rectangle; what the ADR says,
by hand:

- A road is a polyline on the plan's road layer (the profile's Yollar), its part `road`, its attributes Genislik (the
  width, a decimal point, no trailing zero), Tur (its kind's code) and DonusYaricapi (a turning circle, when given).
- A road takes the ground of its width about its axis; an end on the boundary, or short of it by less than half the
  width, goes over it.
- A block is the boundary without the roads and without the areas drawn by hand (`area`), divided by the dividing
  lines (`divider`). Its corner between two vehicle roads is cut: each edge set back by the measure for the width of
  the road it faces (the plan's rule: below 20 m 5 m, else 7 m); a corner at a footpath or at the boundary is not cut.
- A block's ring runs counter-clockwise from its lowest vertex (the least x, then the least y); a hole runs the other
  way from its own lowest vertex. Blocks are written in the order of their lowest vertices, after the step's own
  objects, on the plan's block layer (the profile's Karar alanları), part `block`.
- A block that stays where it was keeps its object; of new blocks each old one goes to the one it overlaps most (the
  first in order on a tie) and keeps its object and attributes; a new block overlapping an old one takes its
  attributes but the decision's own id (KararKimlik).
"""

import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402

OUT_ROADS = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.roads.create.json"
OUT_PARTS = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.parts.set.json"
X0, Y0 = zc.X0, zc.Y0
W, H = 200.0, 100.0
RULE = {"shape": "cut", "steps": [{"below": 20.0, "size": 5.0}], "beyond": 7.0}
DESIGN = {"corners": RULE, "blockLayer": "karar", "edgeLayer": "yollar", "personArea": 35.0}
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."


def plain(v):
    if isinstance(v, float) and v == 0:
        return 0
    return int(v) if float(v).is_integer() else v


def P(x, y):
    return {"x": plain(X0 + x), "y": plain(Y0 + y)}


def number_text(v):
    """A width as an attribute writes it: at most three decimals, no trailing zero."""
    text = f"{v:.3f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


def corner_size(width):
    return 5.0 if width < 20.0 else 7.0


# ── The drawing ───────────────────────────────────────────────────────────────────────────────────────────────


def layers():
    out = zc.layers(zc.ROADS)
    out += [zc.node("serbest", "Serbest"), {**zc.node("gizli", "Gizli"), "visible": False},
            {**zc.node("kilitli", "Kilitli"), "locked": True}]
    return out


def boundary(eid, part=True, layer="plan"):
    e = {"kind": "polygon", "id": eid, "layerId": layer, "attrs": {"PlanKimlik": "P1", "Seviye": "uip"},
         "pts": [P(0, 0), P(W, 0), P(W, H), P(0, H)]}
    if part:
        e["planPart"] = "boundary"
    return e


def polyline(eid, pts, layer, attrs=None, part=None):
    e = {"kind": "polyline", "id": eid, "layerId": layer, "attrs": attrs or {}}
    if part:
        e["planPart"] = part
    e["pts"] = [P(x, y) for x, y in pts]
    return e


def road_entity(eid, pts, width, kind="tasit", layer="yollar", turn=None):
    attrs = {"Genislik": number_text(width), "Tur": kind}
    if turn:
        attrs["DonusYaricapi"] = number_text(turn)
    return polyline(eid, pts, layer, attrs, "road")


def setup(entities, design=True, layer_tree=None):
    settings = {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                "plotScale": 1000.0, "workspace": "cad", "cadWork": "map"}
    if design:
        settings["zoningPlan"] = {"design": copy.deepcopy(DESIGN)}
    return {"format": "kentos.document", "version": 2, "name": "İmar planı", "settings": settings,
            "origin": {"x": X0, "y": Y0}, "layers": layer_tree if layer_tree is not None else layers(),
            "activeLayer": "karar", "entities": entities, "uids": [zc.uid(e["id"]) for e in entities],
            "styles": {"items": [], "categories": []}}


# ── Blocks by hand ────────────────────────────────────────────────────────────────────────────────────────────


def lowest_first(pts):
    i = min(range(len(pts)), key=lambda k: (round(pts[k][0] * 1e4), round(pts[k][1] * 1e4)))
    return pts[i:] + pts[:i]


def block_ring(x0, y0, x1, y1, cuts=None):
    """A rectangle's ring counter-clockwise, its corners cut: `cuts` names a corner (ll, lr, ur, ul) and the measures
    on the edge before it and the edge after it, going round."""
    cuts = cuts or {}
    pts = []
    # From the lower left, east, north, west, south.
    corners = [("ll", (x0, y0)), ("lr", (x1, y0)), ("ur", (x1, y1)), ("ul", (x0, y1))]
    for name, (x, y) in corners:
        if name not in cuts:
            pts.append((x, y))
            continue
        a, b = cuts[name]
        if name == "ll":
            pts += [(x, y + a), (x + b, y)]
        elif name == "lr":
            pts += [(x - a, y), (x, y + b)]
        elif name == "ur":
            pts += [(x, y - a), (x - b, y)]
        else:
            pts += [(x + a, y), (x, y - b)]
    return lowest_first(pts)


def hole_ring(x0, y0, x1, y1):
    """A rectangular hole, clockwise from its lowest vertex."""
    return lowest_first([(x0, y0), (x0, y1), (x1, y1), (x1, y0)])


def block(eid, ring, attrs=None, holes=None, layer="karar"):
    e = {"kind": "polygon", "id": eid, "layerId": layer, "attrs": attrs or {}, "planPart": "block",
         "pts": [P(x, y) for x, y in ring]}
    if holes:
        e["holes"] = [{"pts": [P(x, y) for x, y in h]} for h in holes]
    return e


def crossing(v=10.0, h=10.0, x=100.0, y=50.0):
    """The four blocks two crossing vehicle roads leave: a vertical one `v` wide at x, a horizontal one `h` wide at y."""
    hv, hh = v / 2, h / 2
    cv, ch = corner_size(v), corner_size(h)
    return [
        block_ring(0, 0, x - hv, y - hh, {"ur": (cv, ch)}),
        block_ring(0, y + hh, x - hv, H, {"lr": (ch, cv)}),
        block_ring(x + hv, 0, W, y - hh, {"ul": (ch, cv)}),
        block_ring(x + hv, y + hh, W, H, {"ll": (cv, ch)}),
    ]


def sides(width, x=100.0):
    """The two blocks one vertical road leaves."""
    return [block_ring(0, 0, x - width / 2, H), block_ring(x + width / 2, 0, W, H)]


# ── Results ───────────────────────────────────────────────────────────────────────────────────────────────────


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


def unchanged(ids):
    return {"ids": ids, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}


def refused(name, step_input, code, message, path, ids, non_finite=None, setup_=None):
    step = {"op": "execute", "input": step_input}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = failed(code, message, path)
    step["expect"] = unchanged(ids)
    case = {"name": name, "steps": [step]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def not_finite_text(what, fix):
    return f"{what} sonlu bir sayı değil (NaN ya da sonsuz). {fix}"


def warning(code, message, path):
    return {"code": code, "message": message, "path": path}


# ── cad.zoning.roads.create ───────────────────────────────────────────────────────────────────────────────────

ROADS_BASE = setup([boundary(1)])
ROAD_IDS = [1]


def r_in(*roads, **extra):
    out = {"roads": list(roads)}
    out.update(extra)
    return out


def road(a, b, width, **extra):
    return {"pts": [P(*a), P(*b)], "width": plain(width), **extra}


def drawn(name, step_input, roads, blocks, warnings=(), setup_=None, base_ids=None, kept=None, signs=()):
    """A case that writes `roads` (their entities), their width `signs` (entities, after the roads) and leaves
    `blocks` (their rings, each an entity or a ring)."""
    base_ids = base_ids or ROAD_IDS
    kept = kept or {}
    next_id = max(base_ids) + 1
    road_ids = [next_id + i for i in range(len(roads))]
    entities = {str(e["id"]): e for e in roads}
    for s in signs:
        entities[str(s["id"])] = s
    block_ids = []
    nid = next_id + len(roads) + len(signs)
    for b in blocks:
        if isinstance(b, dict):
            block_ids.append(b["id"])
            entities[str(b["id"])] = b
            # A new block given whole takes its place in the order: the next one comes after it.
            nid = max(nid, b["id"] + 1)
        else:
            entities[str(nid)] = block(nid, b)
            block_ids.append(nid)
            nid += 1
    ids = sorted(set(base_ids) - set(kept.get("gone", [])) | set(road_ids) | {s["id"] for s in signs} | set(block_ids))
    out = {"uids": ["$uid"] * len(roads), "ids": road_ids, "blocks": len(blocks), "revision": "$current"}
    if signs:
        out["signs"] = [f"$uidOf:{s['id']}" for s in signs]
    expect = {"ids": ids, "entities": entities, "canUndo": True, "dirty": True, "revision": "changed"}
    case = {"name": name, "steps": [
        {"op": "execute", "input": step_input, "result": completed(out, warnings), "expect": expect, "within": 1e-6},
        {"op": "undo", "returns": "Yol", "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def roads_cases():
    out = []
    out.append(drawn("Sınırı kesen bir yol iki ada bırakır; yol Yollar'da, adalar Karar alanları'nda; adım “Yol”",
                     r_in(road((100, 0), (100, H), 10.0)),
                     [road_entity(2, [(100, 0), (100, H)], 10.0)], sides(10.0)))
    out.append(drawn("Genişlik yazısı aynı adımda: yolun ortasında, yol boyunca okunur",
                     r_in(road((100, 0), (100, H), 10.0), signLayerId="serbest"),
                     [road_entity(2, [(100, 0), (100, H)], 10.0)], sides(10.0),
                     signs=[{"kind": "point", "id": 3, "layerId": "serbest", "attrs": {"Genislik": "10", "Tur": "tasit"},
                             "symbol": "genel.nokta.imar.yol-genisligi", "symbolOf": "$uidOf:2", "p": P(100, 50),
                             "symbolPlace": {"size": 3.5, "unit": "paper", "angle": 90}}]))
    # One sign a road (docs/adr/9255 §36): a road running straight on from a signed road of its width and kind, where
    # no third road meets, takes none.
    def sign(sid, rid, at, angle, width="10", kind="tasit"):
        place = {"size": 3.5, "unit": "paper"}
        if angle:
            place["angle"] = angle
        return {"kind": "point", "id": sid, "layerId": "serbest", "attrs": {"Genislik": width, "Tur": kind},
                "symbol": "genel.nokta.imar.yol-genisligi", "symbolOf": f"$uidOf:{rid}", "p": P(*at),
                "symbolPlace": place}
    out.append(drawn("Aynı yolun iki parçası tek yazı alır: ikinci parça birincinin devamı",
                     r_in(road((100, 0), (100, 50), 10.0), road((100, 50), (100, H), 10.0), signLayerId="serbest"),
                     [road_entity(2, [(100, 0), (100, 50)], 10.0), road_entity(3, [(100, 50), (100, H)], 10.0)],
                     sides(10.0), signs=[sign(4, 2, (100, 25), 90)]))
    out.append(drawn("Türü başka parça kendi yazısını alır",
                     r_in(road((100, 0), (100, 50), 10.0), road((100, 50), (100, H), 10.0, kind="servis"),
                          signLayerId="serbest"),
                     [road_entity(2, [(100, 0), (100, 50)], 10.0),
                      road_entity(3, [(100, 50), (100, H)], 10.0, "servis")],
                     sides(10.0), signs=[sign(4, 2, (100, 25), 90), sign(5, 3, (100, 75), 90, kind="servis")]))
    out.append(drawn("Üçüncü yolun kestiği yerde parçalar ayrı yoldur: her biri yazısını alır",
                     r_in(road((0, 50), (W, 50), 10.0), road((100, 0), (100, 50), 10.0),
                          road((100, 50), (100, H), 10.0), signLayerId="serbest"),
                     [road_entity(2, [(0, 50), (W, 50)], 10.0), road_entity(3, [(100, 0), (100, 50)], 10.0),
                      road_entity(4, [(100, 50), (100, H)], 10.0)],
                     crossing(), signs=[sign(5, 2, (50, 50), 0), sign(6, 3, (100, 25), 90),
                                        sign(7, 4, (100, 75), 90)]))
    out.append(drawn("Kesişen iki taşıt yolu tek komutta: dört ada, kavşakta köşeler 5 m kırık",
                     r_in(road((100, 0), (100, H), 10.0), road((0, 50), (W, 50), 10.0)),
                     [road_entity(2, [(100, 0), (100, H)], 10.0), road_entity(3, [(0, 50), (W, 50)], 10.0)],
                     crossing()))
    out.append(drawn("20 m'lik yola bakan kenar 7 m, 10 m'liğe bakan 5 m geri çekilir",
                     r_in(road((100, 0), (100, H), 20.0), road((0, 50), (W, 50), 10.0)),
                     [road_entity(2, [(100, 0), (100, H)], 20.0), road_entity(3, [(0, 50), (W, 50)], 10.0)],
                     crossing(20.0, 10.0)))
    out.append(drawn("Taşıt yoluyla yaya yolunun köşesi kırılmaz",
                     r_in(road((100, 0), (100, H), 10.0), road((0, 50), (W, 50), 4.0, kind="yaya")),
                     [road_entity(2, [(100, 0), (100, H)], 10.0), road_entity(3, [(0, 50), (W, 50)], 4.0, "yaya")],
                     [block_ring(0, 0, 95, 48), block_ring(0, 52, 95, H), block_ring(105, 0, W, 48),
                      block_ring(105, 52, W, H)]))
    out.append(drawn("T kavşak: yolun ucu öbürünün eksenine varır; karşı yandaki ada bölünmez",
                     r_in(road((100, 0), (100, H), 10.0), road((0, 50), (100, 50), 10.0)),
                     [road_entity(2, [(100, 0), (100, H)], 10.0), road_entity(3, [(0, 50), (100, 50)], 10.0)],
                     [crossing()[0], crossing()[1], block_ring(105, 0, W, H)]))
    out.append(drawn("Sınıra yarı genişliğinden az kalan uç sınırı aşar",
                     r_in(road((100, 3), (100, 97), 10.0)),
                     [road_entity(2, [(100, 3), (100, 97)], 10.0)], sides(10.0)))
    # A dead end (MPYY m.26/6-ç, docs/adr/9255 §38): a vehicle road whose end meets no road and not the boundary, with
    # no turning circle, is said.
    dead_end = warning("plan_road_dead_end",
                       "Taşıt yolu 10 m'nin ucu bir yola ya da plan sınırına varmıyor ve dönüş dairesi yok: Mekânsal Planlar Yapım Yönetmeliği m.26/6-ç dönüş kurbu olmadan çıkmaz yol açılmasına izin vermez. Dönüş dairesini verin ya da yolu bir yola bağlayın; yine çizildi.",
                       "roads[0]")
    out.append(drawn("Çıkmaz yol: düz ucunun çevresinden geçen tek ada; dönüş kurbu yok uyarısı",
                     r_in(road((100, 0), (100, 60), 10.0)),
                     [road_entity(2, [(100, 0), (100, 60)], 10.0)],
                     [[(0, 0), (95, 0), (95, 60), (105, 60), (105, 0), (W, 0), (W, H), (0, H)]],
                     warnings=[dead_end]))
    out.append(drawn("Çıkmaz yaya yolu: dönüş kurbu istenmez",
                     r_in(road((100, 0), (100, 60), 4.0, kind="yaya")),
                     [road_entity(2, [(100, 0), (100, 60)], 4.0, "yaya")],
                     [[(0, 0), (98, 0), (98, 60), (102, 60), (102, 0), (W, 0), (W, H), (0, H)]]))
    # A dividing line already drawn: the road's left block is divided where it crosses.
    divided = setup([boundary(1), polyline(2, [(40, 0), (40, H)], "karar", part="divider")])
    out.append(drawn("Bölme çizgisi yolun bıraktığı adayı böler",
                     r_in(road((100, 0), (100, H), 10.0)),
                     [road_entity(3, [(100, 0), (100, H)], 10.0)],
                     [block_ring(0, 0, 40, H), block_ring(40, 0, 95, H), block_ring(105, 0, W, H)],
                     setup_=divided, base_ids=[1, 2]))
    # An area drawn by hand inside: the block goes round it, a hole.
    area = {"kind": "polygon", "id": 2, "layerId": "karar", "attrs": {"Kullanim": "park"}, "planPart": "area",
            "pts": [P(20, 20), P(60, 20), P(60, 60), P(20, 60)]}
    out.append(drawn("Elle alan adanın içinde: ada onun çevresinden geçer (delik)",
                     r_in(road((100, 0), (100, H), 10.0)), [road_entity(3, [(100, 0), (100, H)], 10.0)],
                     [block(4, block_ring(0, 0, 95, H), holes=[hole_ring(20, 20, 60, 60)]), block_ring(105, 0, W, H)],
                     setup_=setup([boundary(1), area]), base_ids=[1, 2]))
    # The decision of a block divided goes to both halves; the old objects keep their places in order.
    left, right = sides(10.0)
    decided = setup([boundary(1), road_entity(2, [(100, 0), (100, H)], 10.0),
                     block(3, left, {"KararKimlik": "K1", "Kullanim": "konut"}), block(4, right)])
    q = crossing()
    out.append(drawn("İkiye bölünen adanın kararı iki yarıya da geçer; karar kimliği eski nesnede kalır",
                     r_in(road((0, 50), (W, 50), 10.0)), [road_entity(5, [(0, 50), (W, 50)], 10.0)],
                     [block(3, q[0], {"KararKimlik": "K1", "Kullanim": "konut"}), block(4, q[2]),
                      block(6, q[1], {"Kullanim": "konut"}), block(7, q[3])],
                     setup_=decided, base_ids=[1, 2, 3, 4]))
    # A numbered block divided: the old object keeps its number, the new half takes the plan's next (§37).
    numbered = setup([boundary(1), road_entity(2, [(100, 0), (100, H)], 10.0),
                      block(3, left, {"KararKimlik": "K1", "Kullanim": "konut", "Ada": "101"}),
                      block(4, right, {"Ada": "205"})])
    out.append(drawn("Bölünen adanın numarası eski nesnede kalır, yeni yarı planın sıradaki numarasını alır",
                     r_in(road((0, 50), (W, 50), 10.0)), [road_entity(5, [(0, 50), (W, 50)], 10.0)],
                     [block(3, q[0], {"KararKimlik": "K1", "Kullanim": "konut", "Ada": "101"}),
                      block(4, q[2], {"Ada": "205"}),
                      block(6, q[1], {"Kullanim": "konut", "Ada": "206"}), block(7, q[3], {"Ada": "207"})],
                     setup_=numbered, base_ids=[1, 2, 3, 4]))
    # TKGM 2025/4 m.13/1 (§40): the divided block's number stays with the piece holding most of its parcels, here the
    # upper one (three parcels against one); the lower takes the plan's next number and its parcel takes it too.
    def parcel(pid, x0, y0, x1, y1, number, ada="101"):
        return {"kind": "polygon", "id": pid, "layerId": "0", "attrs": {"Ada": ada, "Parsel": number},
                "pts": [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]}
    parcels = [parcel(5, 0, 60, 30, H, "1"), parcel(6, 30, 60, 60, H, "2"), parcel(7, 60, 60, 90, H, "3"),
               parcel(8, 0, 0, 30, 40, "4")]
    parcelled = setup([boundary(1), road_entity(2, [(100, 0), (100, H)], 10.0),
                       block(3, left, {"KararKimlik": "K1", "Kullanim": "konut", "Ada": "101"}),
                       block(4, right, {"Ada": "205"})] + parcels)
    case = drawn("Bölünen adanın numarası parseli çok olan parçada kalır; öbür parça ve parseli sıradaki numarayı alır",
                 r_in(road((0, 50), (W, 50), 10.0)), [road_entity(9, [(0, 50), (W, 50)], 10.0)],
                 [block(3, q[1], {"KararKimlik": "K1", "Kullanim": "konut", "Ada": "101"}),
                  block(4, q[2], {"Ada": "205"}),
                  block(10, q[0], {"Kullanim": "konut", "Ada": "206"}), block(11, q[3], {"Ada": "207"})],
                 setup_=parcelled, base_ids=[1, 2, 3, 4, 5, 6, 7, 8])
    case["steps"][0]["expect"]["entities"]["8"] = parcel(8, 0, 0, 30, 40, "4", ada="206")
    case["steps"][0]["expect"]["entities"]["5"] = parcel(5, 0, 60, 30, H, "1")
    out.append(case)
    out.append(drawn("Verilen katmana: Serbest", r_in(road((100, 0), (100, H), 10.0), layerId="serbest"),
                     [road_entity(2, [(100, 0), (100, H)], 10.0, layer="serbest")], sides(10.0)))
    out.append(drawn("Gizli katmana uyarıyla", r_in(road((100, 0), (100, H), 10.0), layerId="gizli"),
                     [road_entity(2, [(100, 0), (100, H)], 10.0, layer="gizli")], sides(10.0),
                     warnings=[warning("layer_hidden", "“Gizli” katmanı gizli; çizilen nesne görünmeyecek.", "layerId")]))
    out.append(drawn("Gelişme alanında 10 m'den dar taşıt yolu: yine çizilir, uyarıyla",
                     r_in(road((100, 0), (100, H), 8.0)), [road_entity(2, [(100, 0), (100, H)], 8.0)], sides(8.0),
                     warnings=[warning("plan_road_narrow",
                                       "Taşıt yolu 8 m: Mekânsal Planlar Yapım Yönetmeliği gelişme alanında en az 10 m ister (m.26/6-c); yine çizildi.",
                                       "roads[0].width")]))
    out.append(drawn("Servis yolu 12,5 m, dönüş dairesi yazılır; 0 dönüş dairesi yok sayılır",
                     r_in(road((100, 0), (100, H), 12.5, kind="servis", turn=9.0), road((0, 50), (W, 50), 10.0, turn=0)),
                     [road_entity(2, [(100, 0), (100, H)], 12.5, "servis", turn=9.0),
                      road_entity(3, [(0, 50), (W, 50)], 10.0)],
                     crossing(12.5, 10.0)))
    # The plan: the roads and the blocks they would leave, nothing written.
    plan_blocks = [{**block(0, b)} for b in sides(10.0)]
    out.append({"name": "Plan: yazılacak yol (yuvası 0) ve bırakacağı adalar; hiçbir şey yazılmaz", "steps": [
        {"op": "plan", "input": r_in(road((100, 0), (100, H), 10.0)),
         "result": completed({"entities": [road_entity(0, [(100, 0), (100, H)], 10.0)], "blocks": plan_blocks,
                              "revision": "$current"}), "expect": unchanged(ROAD_IDS), "within": 1e-6}]})
    # A drawing without the profile's layers and the plan's settings: the first road opens them in its step.
    bare = setup([boundary(1, layer="0")], design=False, layer_tree=[zc.node("0", "0")])
    out.append({"name": "İlk yol, çizimde yoksa profilin katmanlarını ve planın ayarını aynı adımda açar", "setup": bare,
                "steps": [
                    {"op": "execute", "input": r_in(road((100, 0), (100, H), 10.0)),
                     "result": completed({"uids": ["$uid"], "ids": [2], "blocks": 2, "revision": "$current"}),
                     "expect": {"ids": [1, 2, 3, 4], "canUndo": True,
                                "settings": {"zoningPlan": {"design": {**DESIGN, "blockLayer": "$any",
                                                                       "edgeLayer": "$any"}}}}},
                    {"op": "undo", "returns": "Yol", "expect": {"ids": [1], "settings": {"zoningPlan": None}}}]})
    ids = ROAD_IDS
    one = road((100, 0), (100, H), 10.0)
    out += [
        refused("Yol yok", r_in(), "invalid_input", "Çizilecek yol verilmedi; en az bir yol verin.", "roads", ids),
        refused("Eksende tek nokta", r_in({"pts": [P(100, 0)], "width": 10}), "invalid_input",
                "1. yolun ekseninde en az iki nokta olmalı; 1 verildi.", "roads[0].pts", ids),
        refused("Büküm sayısı nokta sayısına eşit değil", r_in({**one, "bulges": [0]}), "invalid_input",
                "1. yolun her noktasına bir büküm verin: 2 nokta, 1 büküm.", "roads[0].bulges", ids),
        refused("Genişlik 0", r_in({**one, "width": 0}), "plan_road_width",
                "Yolun genişliği 0 m; 0'dan büyük, en çok 200 m olmalı.", "roads[0].width", ids),
        refused("Genişlik 250 m", r_in({**one, "width": 250}), "plan_road_width",
                "Yolun genişliği 250 m; 0'dan büyük, en çok 200 m olmalı.", "roads[0].width", ids),
        refused("Eksi dönüş dairesi", r_in({**one, "turn": -1}), "plan_road_width",
                "Dönüş dairesinin yarıçapı -1 m; 0'dan büyük, en çok 200 m olmalı.", "roads[0].turn", ids),
        refused("Eksen noktası sonlu değil", r_in(one), "not_finite",
                "Yol ekseninin noktasının doğu (Y) değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin.",
                "roads[0].pts[0].x", ids, {"roads[0].pts[0].x": "NaN"}),
        refused("Genişlik sonlu değil", r_in(one), "not_finite",
                not_finite_text("Yolun genişliği", "Metre olarak sonlu bir sayı verin."), "roads[0].width", ids,
                {"roads[0].width": "Infinity"}),
        refused("Beklenen sürüm sayı değil", r_in(one, expectedRevision="on iki"), "invalid_revision",
                INVALID_REVISION, "expectedRevision", ids),
        refused("Olmayan katman", r_in(one, layerId="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId", ids),
        refused("Grup katman değil", r_in(one, layerId="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.",
                "layerId", ids),
        refused("Kilitli katman", r_in(one, layerId="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId", ids),
    ]
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": r_in(one), "result": "$any"},
        {"op": "execute", "input": r_in(road((0, 50), (W, 50), 10.0), expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


# ── cad.zoning.parts.set ──────────────────────────────────────────────────────────────────────────────────────


def text(eid):
    return {"kind": "text", "id": eid, "layerId": "0", "attrs": {}, "p": P(10, 10), "text": "Ada", "height": 2.5,
            "rotation": 0}


PARTS_OBJECTS = [
    boundary(1, part=False),
    polyline(2, [(100, 0), (100, H)], "yollar", {"Genislik": "10", "Tur": "tasit"}),
    polyline(3, [(40, 0), (40, H)], "0"),
    {"kind": "polygon", "id": 4, "layerId": "karar", "attrs": {"Kullanim": "park"},
     "pts": [P(20, 20), P(60, 20), P(60, 60), P(20, 60)]},
    text(5),
    polyline(6, [(150, 0), (150, H)], "kilitli"),
    polyline(7, [(0, 0), (50, 50)], "0"),
]
PARTS_BASE = setup(copy.deepcopy(PARTS_OBJECTS))
PARTS_IDS = [e["id"] for e in PARTS_OBJECTS]


def with_parts(parts):
    """The objects with parts given, by id."""
    objs = copy.deepcopy(PARTS_OBJECTS)
    for o in objs:
        part = parts.get(o["id"])
        if part:
            o["planPart"] = part
    return objs


def p_in(uids, part=None, **extra):
    out = {"uids": [zc.uid(u) for u in uids]}
    if part is not None:
        out["part"] = part
    out.update(extra)
    return out


def set_case(name, step_input, objs, changed, blocks, removed=(), warnings=(), base=None):
    """A case that gives parts: `changed` the objects as they become, `blocks` the blocks after (rings or entities),
    `removed` the ids the step takes away."""
    base = base if base is not None else objs
    base_ids = [o["id"] for o in base]
    next_id = max(base_ids) + 1
    entities = {str(e["id"]): e for e in changed}
    block_ids = []
    nid = next_id
    for b in blocks:
        if isinstance(b, dict):
            block_ids.append(b["id"])
            entities[str(b["id"])] = b
            # A new block given whole takes its place in the order: the next one comes after it.
            nid = max(nid, b["id"] + 1)
        else:
            entities[str(nid)] = block(nid, b)
            block_ids.append(nid)
            nid += 1
    ids = sorted((set(base_ids) - set(removed)) | set(block_ids))
    out = {"uids": [zc.uid(e["id"]) for e in changed], "blocks": len(blocks), "revision": "$current"}
    expect = {"ids": ids, "entities": entities, "canUndo": True, "dirty": True, "revision": "changed"}
    return {"name": name, "setup": setup(copy.deepcopy(base)), "steps": [
        {"op": "execute", "input": step_input, "result": completed(out, warnings), "expect": expect, "within": 1e-6},
        {"op": "undo", "returns": "Plandaki yeri", "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}


def with_part(obj, part, **attrs):
    o = copy.deepcopy(obj)
    if part is None:
        o.pop("planPart", None)
    else:
        o["planPart"] = part
    o["attrs"] = {**o["attrs"], **attrs}
    # The JSON's key order: the base's, then the part, then the geometry.
    order = ["kind", "id", "layerId", "attrs", "planPart"]
    return {k: o[k] for k in order if k in o} | {k: v for k, v in o.items() if k not in order}


def parts_cases():
    out = []
    objs = PARTS_OBJECTS
    by = {o["id"]: o for o in objs}
    out.append(set_case("Kapalı alan plan sınırı olur; yolu olmayan planda ada yok", p_in([1], "boundary"), objs,
                        [with_part(by[1], "boundary")], []))
    bounded = with_parts({1: "boundary"})
    out.append(set_case("Genişliği olan çizgi yol olur: sınırda iki ada", p_in([2], "road"), bounded,
                        [with_part(by[2], "road")], sides(10.0)))
    out.append(set_case("Verilen genişlikle yol: 12 m", p_in([2], "road", width=12), bounded,
                        [with_part(by[2], "road", Genislik="12")], sides(12.0)))
    with_road = with_parts({1: "boundary", 2: "road"})
    out.append(set_case("Bölme çizgisi yolun bıraktığı adayı böler", p_in([3], "divider"), with_road,
                        [with_part(by[3], "divider")],
                        [block_ring(0, 0, 40, H), block_ring(40, 0, 95, H), block_ring(105, 0, W, H)]))
    out.append(set_case("Elle alan: ada onun çevresinden geçer", p_in([4], "area"), with_road,
                        [with_part(by[4], "area")],
                        [block(8, block_ring(0, 0, 95, H), holes=[hole_ring(20, 20, 60, 60)]), block_ring(105, 0, W, H)]))
    # The road's part taken away: its blocks go.
    left, right = sides(10.0)
    blocked = with_road + [block(8, left), block(9, right)]
    out.append(set_case("Yer yok: yol planın parçası olmaktan çıkar, adaları gider", p_in([2]), blocked,
                        [with_part(by[2], None)], [], removed=[8, 9]))
    out.append(set_case("Dar yol: yine yol olur, uyarıyla", p_in([3], "road", width=5), bounded,
                        [with_part(by[3], "road", Genislik="5", Tur="tasit")],
                        [block_ring(0, 0, 37.5, H), block_ring(42.5, 0, W, H)],
                        warnings=[warning("plan_road_narrow",
                                          "Taşıt yolu 5 m: Mekânsal Planlar Yapım Yönetmeliği gelişme alanında en az 10 m ister (m.26/6-c); yine çizildi.",
                                          "uids[0]")]))
    out.append(set_case("Kilitli katmandaki atlanır, uyarıyla; öbürü yol olur", p_in([6, 3], "road", width=10),
                        bounded, [with_part(by[3], "road", Genislik="10", Tur="tasit")],
                        [block_ring(0, 0, 35, H), block_ring(45, 0, W, H)],
                        warnings=[warning("layer_locked",
                                          "1 nesne kilitli katmanda olduğu için atlandı. Değiştirmek için katmanın kilidini Katmanlar panelinden açın.",
                                          "uids")]))
    out.append({"name": "Plan: değişecek nesneler ve sonraki ada sayısı; hiçbir şey yazılmaz", "setup": setup(bounded),
                "steps": [{"op": "plan", "input": p_in([2], "road"),
                           "result": completed({"uids": [zc.uid(2)], "blocks": 2, "revision": "$current"}),
                           "expect": unchanged(PARTS_IDS)}]})
    # A line from the boundary's corner ending inside the plan (docs/adr/9255 §38): its end meets no road and not the
    # boundary; without a turning circle it is a dead end, with one it is not. The road covers the corner: one block.
    for name, extra, said in [
        ("Çizgiden çıkmaz yol: dönüş kurbu yok uyarısı", {}, [warning(
            "plan_road_dead_end",
            "Taşıt yolu 10 m'nin ucu bir yola ya da plan sınırına varmıyor ve dönüş dairesi yok: Mekânsal Planlar Yapım Yönetmeliği m.26/6-ç dönüş kurbu olmadan çıkmaz yol açılmasına izin vermez. Dönüş dairesini verin ya da yolu bir yola bağlayın; yine çizildi.",
            "uids[0]")]),
        ("Çizgiden çıkmaz yol dönüş dairesiyle: uyarı yok", {"turn": 9}, []),
    ]:
        out.append({"name": name, "setup": setup(bounded),
                    "steps": [{"op": "plan", "input": p_in([7], "road", width=10, **extra),
                               "result": completed({"uids": [zc.uid(7)], "blocks": 1, "revision": "$current"}, said),
                               "expect": unchanged(PARTS_IDS)}]})
    ids = PARTS_IDS
    refuse = [
        refused("Nesne yok", p_in([], "boundary"), "no_entities",
                "Plandaki yeri verilecek nesne yok. En az bir nesnenin kalıcı kimliğini verin.", "uids", ids),
        refused("Kimlik UUID değil", {"uids": ["K1"], "part": "boundary"}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                "uids[0]", ids),
        refused("Olmayan nesne", p_in([99], "boundary"), "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.",
                "uids[0]", ids),
        refused("Ada elle verilmez", p_in([1], "block"), "plan_part_derived",
                "“block” programın yollardan çıkardığı bir parçadır; bir nesneye verilemez. Adalar yolları çizince kendiliğinden doğar.",
                "part", ids),
        refused("Yolun kenarı elle verilmez", p_in([1], "edge"), "plan_part_derived",
                "“edge” programın yollardan çıkardığı bir parçadır; bir nesneye verilemez. Adalar yolları çizince kendiliğinden doğar.",
                "part", ids),
        refused("Genişlik sonlu değil", p_in([2], "road", width=10), "not_finite",
                not_finite_text("Yolun genişliği", "Metre olarak sonlu bir sayı verin."), "width", ids,
                {"width": "NaN"}),
        refused("Genişlik 0", p_in([2], "road", width=0), "plan_road_width",
                "Yolun genişliği 0 m; 0'dan büyük, en çok 200 m olmalı.", "width", ids),
        refused("Dönüş dairesi sonlu değil", p_in([2], "road", turn=9), "not_finite",
                not_finite_text("Dönüş dairesinin yarıçapı", "Metre olarak sonlu bir sayı verin."), "turn", ids,
                {"turn": "Infinity"}),
        refused("Dönüş dairesi 300 m", p_in([2], "road", turn=300), "plan_road_width",
                "Dönüş dairesinin yarıçapı 300 m; 0 ile 200 m arasında olmalı.", "turn", ids),
        refused("Beklenen sürüm sayı değil", p_in([1], "boundary", expectedRevision="on iki"), "invalid_revision",
                INVALID_REVISION, "expectedRevision", ids),
        refused("Hepsi kilitli katmanda", p_in([6], "road", width=10), "layer_locked",
                "“Kilitli” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.",
                "uids[0]", ids),
        refused("Yazı plan sınırı olamaz", p_in([5], "boundary"), "not_a_plan_part",
                "İmar planında “boundary” yalnız şu türlerde olur: polygon, polyline, circle; bu nesne bir text.",
                "uids[0]", ids),
        refused("Alan yol olamaz", p_in([4], "road", width=10), "not_a_plan_part",
                "İmar planında “road” yalnız şu türlerde olur: line, polyline, arc, circle; bu nesne bir polygon.",
                "uids[0]", ids),
        refused("Açık çizgi plan sınırı olamaz", p_in([7], "boundary"), "not_a_plan_part",
                "Plan sınırı kapalı olmalı: açık çizgi alan çevirmez. Çizgiyi kapatın ya da kapalı bir nesne seçin.",
                "uids[0]", ids),
        refused("Genişliksiz çizgi yol olamaz", p_in([3], "road"), "plan_road_width",
                "Nesnenin yol genişliği (Genislik) yok; yolu genişliğiyle verin.", "width", ids),
    ]
    for case in refuse:
        case["setup"] = PARTS_BASE
    out += refuse
    conflict = {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": PARTS_BASE, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": p_in([1], "boundary"), "result": "$any"},
        {"op": "execute", "input": p_in([2], "road", expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]}
    out.append(conflict)
    return out


def files():
    return {
        OUT_ROADS: {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.roads.create",
                    "commandVersion": 1, "title": "Yol",
                    "note": "Written by scripts/fixtures/zoning_roads_cases.py from docs/adr/9255; do not edit by hand.",
                    "setup": ROADS_BASE, "cases": roads_cases()},
        OUT_PARTS: {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.parts.set",
                    "commandVersion": 1, "title": "Plandaki yeri",
                    "note": "Written by scripts/fixtures/zoning_roads_cases.py from docs/adr/9255; do not edit by hand.",
                    "setup": PARTS_BASE, "cases": parts_cases()},
    }


def main():
    check = "--check" in sys.argv[1:]
    bad = False
    for path, doc in files().items():
        text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"{path.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
                bad = True
        else:
            path.write_bytes(text.encode("utf-8"))
            print(f"{len(doc['cases'])} cases written: {path.relative_to(ROOT)}")
    if check and not bad:
        print("zoning roads cases match")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
