#!/usr/bin/env python3
"""The shared cases of `cad.zoning.roads.grid` (Yol ızgarası), docs/adr/9255 §17, without KentOS code.

    python3 scripts/fixtures/zoning_grid_cases.py           # writes the file
    python3 scripts/fixtures/zoning_grid_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.roads.grid.json. The plan is zoning_roads_cases.py's 200 × 100 m boundary; what
the ADR says, by hand:

- The rectangle's first side runs from `corner` to `along` (u, length L), its other side `depth` to the left (v = u
  turned a quarter counter-clockwise; clockwise for a negative depth; extent D = |depth|).
- Roads along u stand at offsets across `start + k (blockDepth + width)`, roads across at offsets along `start + k
  (blockLength + crossWidth)`. Without `edges`: start = block + width / 2, a road while offset + width / 2 ≤ extent.
  With `edges`: start = 0, a road while offset ≤ extent, and one on the far side when the last is not on it.
- A road along runs from corner + v·b to corner + u·L + v·b; a road across from corner + u·a to corner + u·a + v·D.
  The roads along come first, then the roads across, in their offsets' order; each is a road as cad.zoning.roads.create
  writes it (zoning_roads_cases.py).
- The blocks are the boundary less the roads' strips: rectangles between them, a corner cut where both of its sides
  face a vehicle road (5 m for a road below 20 m wide); the step is “Yol ızgarası”.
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

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.roads.grid.json"
W, H = zr.W, zr.H
P = zr.P
MAX_ROADS = 1000
BASE = zr.setup([zr.boundary(1)])
IDS = [1]


def offsets(start, step, extent, width, edges):
    out = []
    k = 0.0
    while True:
        at = start + k * step
        inside = at <= extent + 1e-9 if edges else at + width / 2.0 <= extent + 1e-9
        if not inside or len(out) > MAX_ROADS:
            break
        out.append(at)
        k += 1.0
    if edges and (not out or extent - out[-1] > 1e-9):
        out.append(extent)
    return out


def grid(corner, along, depth, block_length, block_depth, width, cross=None, edges=False):
    """The roads: (pts, width) in the command's order, in the plan's own coordinates."""
    cross = width if cross is None else cross
    dx, dy = along[0] - corner[0], along[1] - corner[1]
    length = (dx * dx + dy * dy) ** 0.5
    ux, uy = dx / length, dy / length
    side = -1.0 if depth < 0 else 1.0
    vx, vy = -uy * side, ux * side
    extent = abs(depth)

    def pt(a, b):
        return (corner[0] + ux * a + vx * b, corner[1] + uy * a + vy * b)

    s_across = 0.0 if edges else block_depth + width / 2.0
    s_along = 0.0 if edges else block_length + cross / 2.0
    roads = [([pt(0.0, b), pt(length, b)], width)
             for b in offsets(s_across, block_depth + width, extent, width, edges)]
    roads += [([pt(a, 0.0), pt(a, extent)], cross)
              for a in offsets(s_along, block_length + cross, length, cross, edges)]
    return roads


def intervals(axes, size):
    """The stretches of [0, size] the roads (axis, width) leave, each with the widths of the roads at its two ends."""
    out, cur, before = [], 0.0, None
    for a, w in sorted(axes):
        lo, hi = a - w / 2.0, a + w / 2.0
        if lo > cur:
            out.append((cur, lo, before, w))
        if hi > cur:
            cur, before = hi, w
    if cur < size:
        out.append((cur, size, before, None))
    return out


def blocks(roads):
    """The blocks the roads leave in the boundary, in the order of their lowest vertices."""
    verticals = [(pts[0][0], w) for pts, w in roads if pts[0][0] == pts[1][0]]
    horizontals = [(pts[0][1], w) for pts, w in roads if pts[0][1] == pts[1][1]]
    out = []
    for x0, x1, left, right in intervals(verticals, W):
        for y0, y1, bottom, top in intervals(horizontals, H):
            cuts = {}
            size = zr.corner_size
            if left and bottom:
                cuts["ll"] = (size(left), size(bottom))
            if bottom and right:
                cuts["lr"] = (size(bottom), size(right))
            if right and top:
                cuts["ur"] = (size(right), size(top))
            if top and left:
                cuts["ul"] = (size(top), size(left))
            out.append(zr.block_ring(x0, y0, x1, y1, cuts))
    return sorted(out, key=lambda r: (round(r[0][0] * 1e4), round(r[0][1] * 1e4)))


def g_in(corner, along, depth, block_length, block_depth, width, **extra):
    out = {"corner": P(*corner), "along": P(*along), "depth": zr.plain(depth), "blockLength": zr.plain(block_length),
           "blockDepth": zr.plain(block_depth), "width": zr.plain(width)}
    out.update(extra)
    return out


def crossing(a, b, c, d):
    """Where segment c–d crosses a–b, as a's fraction along a–b; None when they do not meet."""
    rx, ry = b[0] - a[0], b[1] - a[1]
    sx, sy = d[0] - c[0], d[1] - c[1]
    den = rx * sy - ry * sx
    if den == 0:
        return None
    qx, qy = c[0] - a[0], c[1] - a[1]
    t = (qx * sy - qy * sx) / den
    u = (qx * ry - qy * rx) / den
    return t if 0 <= t <= 1 and 0 <= u <= 1 else None


def road_sign(sid, rid, pts, w, layer, axes):
    """A road's width sign: in the longest stretch between the road's ends and its crossings with the other axes
    (the first of equal ones from its start), turned along it to read upright (3.5 mm text when turned)."""
    (x0, y0), (x1, y1) = pts
    stops = [0.0, 1.0] + [t for other in axes if other != pts
                          for t in [crossing(pts[0], pts[1], other[0], other[1])] if t is not None]
    stops.sort()
    best = max(range(len(stops) - 1), key=lambda i: (stops[i + 1] - stops[i], -i))
    m = (stops[best] + stops[best + 1]) / 2
    deg = math.degrees(math.atan2(y1 - y0, x1 - x0))
    if deg > 90:
        deg -= 180
    elif deg <= -90:
        deg += 180
    e = {"kind": "point", "id": sid, "layerId": layer, "attrs": {"Genislik": zr.number_text(w), "Tur": "tasit"},
         "symbol": "genel.nokta.imar.yol-genisligi", "symbolOf": f"$uidOf:{rid}",
         "p": P(x0 + (x1 - x0) * m, y0 + (y1 - y0) * m)}
    # Its size is written even level (the turn can follow the road); a turn of 0 is not written.
    e["symbolPlace"] = {"size": 3.5, "unit": "paper"}
    if deg != 0:
        e["symbolPlace"]["angle"] = zr.plain(deg)
    return e


def drawn(name, step_input, roads, warnings=(), layer="yollar", signs=None):
    """A case that writes the grid's `roads` (and their width signs on `signs`) and leaves the blocks the rule gives."""
    next_id = 2
    road_ids = [next_id + i for i in range(len(roads))]
    entities = {}
    for rid, (pts, w) in zip(road_ids, roads):
        entities[str(rid)] = zr.road_entity(rid, pts, w, layer=layer)
    nid = next_id + len(roads)
    sign_ids = []
    if signs:
        for rid, (pts, w) in zip(road_ids, roads):
            entities[str(nid)] = road_sign(nid, rid, pts, w, signs, [r[0] for r in roads])
            sign_ids.append(nid)
            nid += 1
    rings = blocks(roads)
    block_ids = []
    for ring in rings:
        entities[str(nid)] = zr.block(nid, ring)
        block_ids.append(nid)
        nid += 1
    out = {"uids": ["$uid"] * len(roads), "ids": road_ids, "blocks": len(rings), "revision": "$current"}
    if sign_ids:
        out["signs"] = [f"$uidOf:{s}" for s in sign_ids]
    expect = {"ids": sorted(IDS + road_ids + sign_ids + block_ids), "entities": entities, "canUndo": True, "dirty": True,
              "revision": "changed"}
    return {"name": name, "setup": copy.deepcopy(BASE), "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, list(warnings)), "expect": expect,
         "within": 1e-6},
        {"op": "undo", "returns": "Yol ızgarası", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}}]}


def refused(name, step_input, code, message, path, non_finite=None):
    c = zr.refused(name, step_input, code, message, path, IDS, non_finite)
    c["setup"] = BASE
    return c


def narrow(i, width):
    return zr.warning("plan_road_narrow",
                      f"Taşıt yolu {zr.number_text(width)} m: Mekânsal Planlar Yapım Yönetmeliği gelişme alanında en az 10 m ister (m.26/6-c); yine çizildi.",
                      f"roads[{i}].width")


def cases():
    out = []
    cases_ = [
        ("Kenardan birer ada içeride iki yol: kavşak, dört ada; adım “Yol ızgarası”",
         ((0, 0), (W, 0), H, 95, 45, 10), {}),
        ("Derinlik eksi: ızgara ilk kenarın sağında", ((0, H), (W, H), -H, 95, 45, 10), {}),
        ("Çeyrek döndürülmüş ızgara: ilk kenar kuzeye", ((W, 0), (W, H), W, 45, 95, 10), {}),
        ("Ada boyu üç kez sığar: sekiz ada, kavşaklarda köşeler kırık", ((0, 0), (W, 0), H, 45, 45, 10), {}),
        ("Dik yolların genişliği ayrı: 15 m", ((0, 0), (W, 0), H, 95, 45, 10), {"cross": 15}),
        ("Kenarlarda da yol: her köşe kırık", ((0, 0), (W, 0), H, 90, 40, 10), {"edges": True}),
        ("Kenarlarda yol, son sıra kısa kalır", ((0, 0), (W, 0), H, 90, 25, 10), {"edges": True}),
    ]
    for name, (corner, along, depth, bl, bd, w), opt in cases_:
        extra = {}
        if "cross" in opt:
            extra["crossWidth"] = opt["cross"]
        if opt.get("edges"):
            extra["edges"] = True
        roads = grid(corner, along, depth, bl, bd, w, opt.get("cross"), opt.get("edges", False))
        out.append(drawn(name, g_in(corner, along, depth, bl, bd, w, **extra), roads))
    roads = grid((0, 0), (W, 0), H, 95, 45, 10)
    out.append(drawn("Genişlik yazılarıyla: her yola bir işaret, yol boyunca", g_in((0, 0), (W, 0), H, 95, 45, 10,
                                                                               signLayerId="serbest"),
                     roads, signs="serbest"))
    roads = grid((0, 0), (W, 0), H, 96, 46, 8)
    out.append(drawn("8 m'lik yollar çizilir, her biri uyarıyla", g_in((0, 0), (W, 0), H, 96, 46, 8), roads,
                     [narrow(i, 8) for i in range(len(roads))]))
    roads = grid((0, 0), (W, 0), H, 95, 45, 10)
    out.append(drawn("Gizli katmana çizilir, uyarıyla", g_in((0, 0), (W, 0), H, 95, 45, 10, layerId="gizli"), roads,
                     [zr.warning("layer_hidden", "“Gizli” katmanı gizli; çizilen nesne görünmeyecek.", "layerId")],
                     layer="gizli"))
    many = grid((0, 0), (20000, 0), H, 1, 45, 10)
    out += [
        refused("Derinlik sonlu değil", g_in((0, 0), (W, 0), H, 95, 45, 10), "not_finite",
                zr.not_finite_text("Izgaranın derinliği", "Metre olarak sonlu bir sayı verin."), "depth",
                {"depth": "NaN"}),
        refused("İlk kenar 1 m'den kısa", g_in((0, 0), (0.5, 0), H, 95, 45, 10), "invalid_input",
                "Izgaranın ilk kenarı 1 m'den kısa; köşeden uzakta ikinci bir nokta verin.", "along"),
        refused("Derinlik 1 m'den az", g_in((0, 0), (W, 0), 0.5, 95, 45, 10), "invalid_input",
                "Izgaranın derinliği 1 m'den az; ilk kenardan uzakta bir derinlik verin.", "depth"),
        refused("Ada boyu 0", g_in((0, 0), (W, 0), H, 0, 45, 10), "invalid_input",
                "Ada boyu 0'dan büyük, en çok 2000 m olmalı; verilen 0.", "blockLength"),
        refused("Ada derinliği 2500 m", g_in((0, 0), (W, 0), H, 95, 2500, 10), "invalid_input",
                "Ada derinliği 0'dan büyük, en çok 2000 m olmalı; verilen 2500.", "blockDepth"),
        refused("Genişlik 0", g_in((0, 0), (W, 0), H, 95, 45, 0), "plan_road_width",
                "Yolun genişliği 0 m; 0'dan büyük, en çok 200 m olmalı.", "width"),
        refused("Dik yolun genişliği 300 m", g_in((0, 0), (W, 0), H, 95, 45, 10, crossWidth=300), "plan_road_width",
                "Yolun genişliği 300 m; 0'dan büyük, en çok 200 m olmalı.", "crossWidth"),
        refused("Izgaraya yol sığmıyor", g_in((0, 0), (W, 0), H, 300, 200, 10), "invalid_input",
                "Izgaraya bir yol bile sığmıyor: dikdörtgen bir adadan küçük. Daha büyük bir dikdörtgen ya da daha küçük ada verin.",
                "depth"),
        refused("Bin yoldan çok", g_in((0, 0), (20000, 0), H, 1, 45, 10), "invalid_input",
                f"Izgara {len(many)} yol çıkarıyor; bir komutta en çok 1000. Daha büyük ada ya da daha küçük dikdörtgen verin.",
                "blockLength"),
        refused("Beklenen sürüm sayı değil", g_in((0, 0), (W, 0), H, 95, 45, 10, expectedRevision="on iki"),
                "invalid_revision", zr.INVALID_REVISION, "expectedRevision"),
        refused("Katman grubu", g_in((0, 0), (W, 0), H, 95, 45, 10, layerId="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", g_in((0, 0), (W, 0), H, 95, 45, 10, layerId="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId"),
        refused("Olmayan katman", g_in((0, 0), (W, 0), H, 95, 45, 10, layerId="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
    ]
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": BASE, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": g_in((0, 0), (W, 0), H, 95, 45, 10), "result": "$any"},
        {"op": "execute", "input": g_in((0, 0), (W, 0), H, 45, 45, 10, expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.roads.grid", "commandVersion": 1,
            "title": "Yol ızgarası",
            "note": "Written by scripts/fixtures/zoning_grid_cases.py from docs/adr/9255 §17; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning grid cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
