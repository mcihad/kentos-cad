#!/usr/bin/env python3
"""The shared cases of `cad.zoning.roads.areas` (Yol alanları), docs/adr/9255 §47, without KentOS code.

    python3 scripts/fixtures/zoning_road_areas_cases.py           # writes the file
    python3 scripts/fixtures/zoning_road_areas_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.roads.areas.json. The plan is Yol's (zoning_roads_cases.py): a 200 × 100 m
boundary, roads 10 m wide, corners cut 5 m. What the ADR says, worked out here by hand on straight edges:

- A block's sidewalk: every edge facing a road (its middle half the road's width from the axis, to a millimetre) moves
  out by that road's Kaldirim; an edge facing none whose middle lies within a road's half width and sidewalk (a corner
  cut) by the widest such sidewalk; the others stay. Consecutive moved edges meet where their lines cross. The
  sidewalk is that ring less the block: along each run of moved edges, the moved vertices out and the block's back.
- A road's median: its band Refuj wide less every other road's band (its width, its ends run on by half the widest).
- Rings counter-clockwise from their lowest vertex (x, then y); a block's pieces, then the medians, each in the order of
  their lowest vertex.
"""

import copy
import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.roads.areas.json"
ATTR = "Yol alanı"
STEP = "Yol alanları"
P = zr.P
W, H = zr.W, zr.H
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
NO_ROADS = ("Planın yolu yok: yol alanları yolların kaldırımından ve refüjünden çizilir. Önce Yol ile planın yollarını "
            "çizin.")


# ── The reference ─────────────────────────────────────────────────────────────────────────────────────────────


def seg_distance(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)
    t = max(0.0, min(1.0, t))
    return math.hypot(p[0] - (a[0] + dx * t), p[1] - (a[1] + dy * t))


def axis_distance(p, axis):
    return min(seg_distance(p, a, b) for a, b in zip(axis, axis[1:]))


def reach(mid, roads):
    facing = [r for r in roads if abs(axis_distance(mid, r["axis"]) - r["width"] / 2) <= 1e-3]
    if facing:
        return max(r["sidewalk"] for r in facing)
    near = [r["sidewalk"] for r in roads
            if r["sidewalk"] > 0 and axis_distance(mid, r["axis"]) <= r["width"] / 2 + r["sidewalk"] + 1e-3]
    return max(near, default=0.0)


def signed_area(pts):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1])) / 2


def ccw_lowest(pts):
    pts = list(pts)
    if signed_area(pts) < 0:
        pts.reverse()
    i = min(range(len(pts)), key=lambda k: (round(pts[k][0] * 1e4), round(pts[k][1] * 1e4)))
    return pts[i:] + pts[:i]


def meet(a, ta, b, tb):
    """Where the line through a along ta meets the one through b along tb."""
    den = ta[0] * tb[1] - ta[1] * tb[0]
    s = ((b[0] - a[0]) * tb[1] - (b[1] - a[1]) * tb[0]) / den
    return (a[0] + ta[0] * s, a[1] + ta[1] * s)


def sidewalk(ring, roads):
    """The sidewalk pieces round a block's straight ring (counter-clockwise)."""
    ring = ccw_lowest(ring)
    n = len(ring)
    edges = [(ring[i], ring[(i + 1) % n]) for i in range(n)]
    reaches = [reach(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), roads) for a, b in edges]
    if not any(reaches):
        return []

    def moved_line(i):
        a, b = edges[i]
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy)
        nx, ny = dy / length, -dx / length  # right of travel: out of a counter-clockwise ring
        return (a[0] + nx * reaches[i], a[1] + ny * reaches[i]), (dx / length, dy / length)

    moved = []
    for i in range(n):
        a, ta = moved_line((i - 1) % n)
        b, tb = moved_line(i)
        moved.append(meet(a, ta, b, tb))
    if all(reaches):
        return [(ccw_lowest(moved), [list(reversed(ccw_lowest(ring)))])]
    pieces = []
    start = next(i for i in range(n) if reaches[i] and not reaches[(i - 1) % n])
    i = start
    while True:
        if reaches[i] and not reaches[(i - 1) % n]:
            chain = []
            k = i
            while reaches[k]:
                chain.append(k)
                k = (k + 1) % n
            first, last = chain[0], (chain[-1] + 1) % n
            outer = [moved[(first + j) % n] for j in range(len(chain) + 1)]
            back = [ring[(first + j) % n] for j in range(len(chain), -1, -1)]
            pieces.append((ccw_lowest(outer + back), []))
        i = (i + 1) % n
        if i == start:
            break
    return sorted(pieces, key=lambda pc: (round(pc[0][0][0] * 1e4), round(pc[0][0][1] * 1e4)))


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def as_entity(piece, eid, layer, what):
    outer, holes = piece
    e = {"kind": "polygon", "id": eid, "layerId": layer, "attrs": {ATTR: what}, "pts": [P(x, y) for x, y in outer]}
    if holes:
        e["holes"] = [{"pts": [P(x, y) for x, y in h]} for h in holes]
    return e


def as_new(piece, what):
    outer, holes = piece
    g = {"kind": "polygon", "pts": [P(x, y) for x, y in outer]}
    if holes:
        g["holes"] = [{"pts": [P(x, y) for x, y in h]} for h in holes]
    return {"geometry": g, "attrs": {ATTR: what}}


# ── The drawings ──────────────────────────────────────────────────────────────────────────────────────────────


def road(eid, pts, width=10.0, **attrs):
    e = zr.road_entity(eid, pts, width)
    e["attrs"] = {**e["attrs"], **{k: zr.number_text(v) for k, v in attrs.items()}}
    return e


def one_road(**attrs):
    left, right = zr.sides(10.0)
    ents = [zr.boundary(1), road(2, [(100, 0), (100, H)], **attrs), zr.block(3, left), zr.block(4, right)]
    return zr.setup(ents), [left, right]


def crossing(v_attrs, h_attrs):
    q = zr.crossing()
    ents = [zr.boundary(1), road(2, [(100, 0), (100, H)], **v_attrs), road(3, [(0, 50), (W, 50)], **h_attrs)]
    ents += [zr.block(4 + k, ring) for k, ring in enumerate(q)]
    return zr.setup(ents), q


def two_roads(a_attrs, b_attrs):
    blocks = [rect(0, 0, 55, H), rect(65, 0, 135, H), rect(145, 0, W, H)]
    ents = [zr.boundary(1), road(2, [(60, 0), (60, H)], **a_attrs), road(3, [(140, 0), (140, H)], **b_attrs)]
    ents += [zr.block(4 + k, r) for k, r in enumerate(blocks)]
    return zr.setup(ents), blocks


def spec(s_):
    """The roads of a drawing as the reference reads them."""
    out = []
    for e in s_["entities"]:
        if e.get("planPart") == "road":
            pts = [(p["x"] - zr.X0, p["y"] - zr.Y0) for p in e["pts"]]
            a = e["attrs"]
            out.append({"axis": pts, "width": float(a["Genislik"]), "sidewalk": float(a.get("Kaldirim", 0)),
                        "median": float(a.get("Refuj", 0))})
    return out


def medians(roads):
    """Straight axis-parallel roads only: each median band less the others' bands (run on by half the widest)."""
    widest = max(r["width"] for r in roads)
    out = []
    for i, r in enumerate(roads):
        if not r["median"]:
            continue
        (ax, ay), (bx, by) = r["axis"][0], r["axis"][-1]
        vertical = ax == bx
        half = r["median"] / 2
        lo, hi = (min(ay, by), max(ay, by)) if vertical else (min(ax, bx), max(ax, bx))
        cuts = []
        for k, q in enumerate(roads):
            if k == i:
                continue
            (qx, qy), (px, py) = q["axis"][0], q["axis"][-1]
            if vertical and qy == py:  # a crossing horizontal road
                cuts.append((qy - q["width"] / 2, qy + q["width"] / 2))
            elif not vertical and qx == px:
                cuts.append((qx - q["width"] / 2, qx + q["width"] / 2))
        spans, at = [], lo
        for c0, c1 in sorted(cuts):
            if c0 > at:
                spans.append((at, min(c0, hi)))
            at = max(at, c1)
        if at < hi:
            spans.append((at, hi))
        mine = []
        for s0, s1 in spans:
            ring = rect(ax - half, s0, ax + half, s1) if vertical else rect(s0, ay - half, s1, ay + half)
            mine.append((ccw_lowest(ring), []))
        # The plan's order of roads; a road's pieces by their lowest vertex.
        out += sorted(mine, key=lambda pc: (round(pc[0][0][0] * 1e4), round(pc[0][0][1] * 1e4)))
    return out


def areas_of(s_, blocks):
    roads = spec(s_)
    out = []
    for ring in blocks:
        out += [(pc, "kaldırım") for pc in sidewalk(ring, roads)]
    out += [(pc, "refüj") for pc in medians(roads)]
    return out


# ── The cases ─────────────────────────────────────────────────────────────────────────────────────────────────


def inp(layer_id="notlar", **extra):
    return {"layerId": layer_id, **extra}


def drawn(name, s_, blocks, layer_id="notlar", warnings=(), removed=(), input_=None):
    input_ = input_ or inp(layer_id)
    ids = [e["id"] for e in s_["entities"]]
    objs = areas_of(s_, blocks)
    first = max(ids) + 1
    new = list(range(first, first + len(objs)))
    out = {"sidewalks": sum(1 for _, w in objs if w == "kaldırım"), "medians": sum(1 for _, w in objs if w == "refüj"),
           "created": [f"$uidOf:{i}" for i in new]}
    if removed:
        out["removed"] = [zc.uid(i) for i in removed]
    out["revision"] = "$current"
    if not objs and not removed:
        return {"name": name, "setup": s_, "steps": [
            {"op": "execute", "input": input_, "result": zr.completed(out, warnings), "expect": zr.unchanged(ids)}]}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": input_, "result": zr.completed(out, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new,
                    "entities": {str(i): as_entity(o, i, layer_id, w) for i, (o, w) in zip(new, objs)},
                    "canUndo": True, "dirty": True, "revision": "changed"}, "within": 1e-6},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}


def with_old(s_, layer="notlar"):
    s = copy.deepcopy(s_)
    olds = [{"kind": "polygon", "id": 30, "layerId": layer, "attrs": {ATTR: "kaldırım"},
             "pts": [P(x, y) for x, y in rect(95, 0, 98, H)]},
            {"kind": "polygon", "id": 31, "layerId": layer, "attrs": {ATTR: "refüj"},
             "pts": [P(x, y) for x, y in rect(99, 0, 101, H)]}]
    s["entities"] += olds
    s["uids"] += [zc.uid(e["id"]) for e in olds]
    return s


def refused(name, input_, code, message, path, s_, non_finite=None):
    return zr.refused(name, input_, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def cases():
    s1, b1 = one_road(Kaldirim=3)
    assert areas_of(s1, b1)[0][0][0] == ccw_lowest(rect(95, 0, 98, H)), areas_of(s1, b1)
    out = [drawn("Tek yol, kaldırım 3 m: iki adanın yola bakan kenarında", s1, b1)]
    s0, b0 = one_road()
    out.append(drawn("Kaldırımı ve refüjü olmayan yol: alan yok, hiçbir şey yazılmaz", s0, b0))
    sm, bm = one_road(Refuj=2)
    out.append(drawn("Refüj 2 m: yolun ortasında, sınırdan sınıra", sm, bm))
    sb, bb = one_road(Kaldirim=3, Refuj=2)
    out.append(drawn("Kaldırım ve refüj birlikte: önce kaldırımlar, sonra refüj", sb, bb))
    out.append(drawn("Gizli katmana uyarıyla", s1, b1, layer_id="gizli",
                     warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]))
    sx, bx = crossing({"Kaldirim": 3}, {"Kaldirim": 3})
    assert len(areas_of(sx, bx)) == 4
    out.append(drawn("Kesişen iki yol, köşeler kırık: her adanın kaldırımı köşesiyle", sx, bx))
    sv, bv = crossing({"Kaldirim": 3}, {})
    out.append(drawn("Yalnız bir yolun kaldırımı: öbür yola bakan kenar kalır, köşe kırığı kaldırımlı yolunkiyle", sv, bv))
    sr, br = crossing({"Refuj": 2}, {})
    assert len(medians(spec(sr))) == 2
    out.append(drawn("Kesişen yolda refüj kavşakta açılır: iki parça", sr, br))
    sw, bw = crossing({"Kaldirim": 2.5, "Refuj": 2}, {"Kaldirim": 3, "Refuj": 1.5})
    out.append(drawn("İki yolun kaldırımı ve refüjü farklı", sw, bw))
    s2, b2 = two_roads({"Kaldirim": 2}, {"Kaldirim": 4})
    assert len(sidewalk(b2[1], spec(s2))) == 2
    out.append(drawn("İki yol arasındaki ada: iki yanında ayrı kaldırım parçaları", s2, b2))
    old = with_old(s1)
    out.append(drawn("Eski yol alanları önce kalkar", old, b1, removed=[30, 31]))
    out.append(drawn("Alan yoksa yalnız eskiler kalkar", with_old(s0), b0, removed=[30, 31]))
    objs = areas_of(s1, b1)
    ids = [e["id"] for e in s1["entities"]]
    nxt = max(ids) + 1
    n = len(objs)
    out.append({"name": "Yeniden çizilince eskilerin yerini alır", "setup": s1, "steps": [
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(), "result": "$any",
         "expect": {"ids": ids + list(range(nxt + n, nxt + 2 * n)),
                    "entities": {str(nxt + n + i): as_entity(o, nxt + n + i, "notlar", w)
                                 for i, (o, w) in enumerate(objs)}}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids + list(range(nxt, nxt + n))}}]})
    out.append({"name": "Plan: sayılar, çizilecek alanlar, kalkacak eskiler; hiçbir şey yazılmaz", "setup": old, "steps": [
        {"op": "plan", "input": inp(),
         "result": zr.completed({"sidewalks": 2, "medians": 0, "objects": [as_new(o, w) for o, w in objs],
                                 "removed": [zc.uid(30), zc.uid(31)], "revision": "$current"}),
         "expect": zr.unchanged([e["id"] for e in old["entities"]])}]})
    out.append({"name": "Plan: eski yoksa kalkacak yok", "setup": s1, "steps": [
        {"op": "plan", "input": inp(),
         "result": zr.completed({"sidewalks": 2, "medians": 0, "objects": [as_new(o, w) for o, w in objs],
                                 "revision": "$current"}),
         "expect": zr.unchanged(ids)}]})
    empty = zr.setup([zr.boundary(1)])
    out += [
        refused("Yolu olmayan plan", inp(), "no_zoning_plan", NO_ROADS, None, empty),
        refused("Eski yol alanları kilitli katmanda: hiçbir şey kalkmaz, çizilmez", inp(), "layer_locked",
                "Eski yol alanları kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.",
                None, with_old(s1, "kilitli")),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", zr.INVALID_REVISION,
                "expectedRevision", s1),
        refused("Olmayan katman", inp(layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId", s1),
        refused("Grup katman değil", inp(layer_id="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.",
                "layerId", s1),
        refused("Kilitli katman", inp(layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId", s1),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s1, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.roads.areas", "commandVersion": 1,
            "title": "Yol alanları",
            "note": "Written by scripts/fixtures/zoning_road_areas_cases.py from docs/adr/9255 §47; do not edit by hand.",
            "setup": one_road(Kaldirim=3)[0], "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning road areas cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
