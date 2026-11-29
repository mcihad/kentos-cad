"""The shared cases of cad.arch.escapes (Kaçış yolları, docs/adr/8035 §2).

    python3 scripts/fixtures/escape_marks_cases.py           # writes the file
    python3 scripts/fixtures/escape_marks_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.arch.escapes.json. The checks, their order, codes, paths and messages are written here
by hand from the ADR; the layer's and the revision's are every create command's. The walks are worked out here without
KentOS code, from ADR 8035's rules, on drawings where each is a straight line:

- a room is a storey's space, bounded by its net outline; a door joins it to the outside, its sides 10 cm beyond its
  wall's faces (the door's frame, `place`, gives its axis and its wall's half thickness);
- on a storey at or below ±0.00 a door to the outside is a storey exit; reaching its room side is reaching the exit; an
  upper storey's door to the outside is none, and a room without a door reaches nothing: no walk;
- the room's farthest point is a corner moved in 0.40 m from both walls (32/6), the one farthest from the exit; in a
  rectangle every corner sees the door's side, so the walk is the straight line from that corner to it;
- one exit: the whole walk is the one-way part (tek yön), held against Ek-5/B's office row (an unknown room no dwelling
  is an office's: Ofis): 15 m, 30 m in a sprinklered building;
- the marks (§2): the line, an arrowhead at the exit (two strokes 1.4 H long, 25° off the last leg, H the text's height:
  2.5 mm on paper at the drawing's scale) and over the start, 0.5 H up, the words (“tek yön 18,44 m > 15,00 m”, two
  decimals, half away from zero) masked, at their bottom right when the walk leaves to the west; red #d32f2f over its
  limit, green #2e7d32 within; each mark carries the attribute “Kaçış”, its walk's kind. The old marks, every storey's,
  go first, in the same undo step “Kaçış yolları”.

The arrowhead's ends come from a cosine and a sine: they are compared within 10⁻⁹ m.

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import copy
import json
import math
import sys
from decimal import ROUND_HALF_UP, Decimal
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in the tree
from affine_reference import assert_no_negative_zero  # noqa: E402  (beside this file)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
COMMAND = "cad.arch.escapes"
PLOT = 100
H = 2.5 / 1000.0 * PLOT
ATTR = "Kaçış"
STEP = "Kaçış yolları"
CLEAR = 0.40
SIDE = 0.10
OVER, KEPT = "#d32f2f", "#2e7d32"
OFFICE_ONE_WAY = {False: 15.0, True: 30.0}
WITHIN = 1e-9
style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, visible=True, locked=False, kind="layer", children=()):
    return {"id": i, "name": name, "type": kind, "visible": visible, "locked": locked, "expanded": True, "style": style,
            "children": list(children)}


def P(x, y):
    return {"x": float(x), "y": float(y)}


def uid(i):
    return "0192f5a1-8035-7000-8000-%012x" % i


WALL_W = 0.2
DOOR_W = 1.0


def room(width, depth, level="zemin", name="Ofis", x0=0.0):
    """A room `width` × `depth` m, its net outline from (x0, 0)."""
    return {"kind": "space", "layerId": "mimari", "attrs": {}, "name": name, "arch": {"level": level},
            "parts": [{"outer": {"pts": [P(x0, 0), P(x0 + width, 0), P(x0 + width, depth), P(x0, depth)]}}]}


def south_wall(width, level="zemin", x0=0.0):
    """The room's south wall, its inner face on y = 0."""
    y = -WALL_W / 2
    return {"kind": "wall", "layerId": "duvar", "attrs": {}, "pts": [P(x0 - WALL_W, y), P(x0 + width + WALL_W, y)],
            "width": WALL_W, "justify": "center", "arch": {"level": level}}


def door(host, at, x0=0.0):
    """A door `DOOR_W` wide, its middle `at` m from the room's west face; its frame across the wall."""
    c = x0 + at
    a, b = c - DOOR_W / 2, c + DOOR_W / 2
    return {"kind": "opening", "layerId": "duvar", "attrs": {}, "host": host, "at": at + WALL_W, "width": DOOR_W,
            "form": "door", "head": 2.1, "place": [P(a, 0), P(a, -WALL_W), P(b, 0), P(b, -WALL_W)]}


def walk_of(width, depth, at, x0=0.0):
    """The walk from the room's farthest corner to its door's room side: (start, end)."""
    # The door's frame: its axis from the middles of its two jambs, its wall's half thickness.
    a = ((x0 + at - DOOR_W / 2 + x0 + at - DOOR_W / 2) / 2.0, (0.0 + -WALL_W) / 2.0)
    b = ((x0 + at + DOOR_W / 2 + x0 + at + DOOR_W / 2) / 2.0, (0.0 + -WALL_W) / 2.0)
    half = math.hypot(0.0, WALL_W) / 2.0
    c = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0)
    length = math.hypot(b[0] - a[0], b[1] - a[1])
    axis = ((b[0] - a[0]) / length, (b[1] - a[1]) / length)
    n = (-axis[1], axis[0])
    off = half + SIDE
    end = (c[0] + n[0] * off, c[1] + n[1] * off)
    corners = [(x0 + CLEAR, CLEAR), (x0 + width - CLEAR, CLEAR), (x0 + CLEAR, depth - CLEAR),
               (x0 + width - CLEAR, depth - CLEAR)]
    start = max(corners, key=lambda p: math.hypot(p[0] - end[0], p[1] - end[1]))
    return start, end


def two(v):
    return str(Decimal(repr(v)).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)).replace(".", ",")


def walk_out(start, end, sprinklers=False, level="zemin"):
    length = math.hypot(end[0] - start[0], end[1] - start[1])
    limit = OFFICE_ONE_WAY[sprinklers]
    over = length > limit + 1e-6
    text = f"tek yön {two(length)} m {'>' if over else '≤'} {two(limit)} m"
    w = {"level": level, "kind": "tek yön", "text": text, "length": length, "measure": length, "limit": limit}
    if over:
        w["over"] = True
    return w


def marks(start, end, w):
    """The walk's marks, in the order drawn: (geometry, colour, kind)."""
    color = OVER if w.get("over") else KEPT
    out = [({"kind": "polyline", "pts": [P(*start), P(*end)]}, color)]
    dx, dy = end[0] - start[0], end[1] - start[1]
    length = math.hypot(dx, dy)
    ux, uy = dx / length, dy / length
    s = H * 1.4
    c, sn = math.cos(math.radians(25)), math.sin(math.radians(25))

    def side(k):
        n = sn * k
        return (end[0] - s * (ux * c - uy * n), end[1] - s * (uy * c + ux * n))

    out.append(({"kind": "polyline", "pts": [P(*side(1.0)), P(*end), P(*side(-1.0))]}, color))
    align = "bottomRight" if end[0] < start[0] - 1e-9 else "bottomLeft"
    out.append(({"kind": "text", "p": P(start[0], start[1] + H * 0.5), "text": w["text"], "height": H,
                 "rotation": 0.0, "align": align, "mask": True}, color))
    return out


def as_entity(obj, eid, layer_id):
    geometry, color = obj
    e = {"kind": geometry["kind"], "id": eid, "layerId": layer_id, "attrs": {ATTR: "tek yön"}, "color": color}
    e.update({k: v for k, v in geometry.items() if k != "kind"})
    return e


def as_new(obj):
    geometry, color = obj
    return {"geometry": geometry, "color": color, "attrs": {ATTR: "tek yön"}}


LEVELS = [{"id": "zemin", "name": "Zemin kat", "elevation": 0.0, "height": 3.0},
          {"id": "k1", "name": "1. kat", "elevation": 3.0, "height": 3.0}]


def setup(objects, name="Kaçış yolları", sprinklers=False):
    ents = [{"id": i + 1, **o} for i, o in enumerate(objects)]
    arch = {"levels": LEVELS}
    if sprinklers:
        arch["sprinklers"] = True
    return {"format": "kentos.document", "version": 2, "name": name,
            "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                         "plotScale": PLOT, "workspace": "cad", "cadWork": "architecture", "arch": arch},
            "origin": {"x": 0, "y": 0},
            "layers": [layer("duvar", "Duvar"), layer("mimari", "Mimari"), layer("kacis", "Kaçış"),
                       layer("kilitli", "Kilitli", locked=True), layer("gizli", "Gizli", visible=False),
                       layer("grup", "Grup", kind="group", children=[layer("alt", "Alt")])],
            "activeLayer": "kacis", "entities": ents, "uids": [uid(e["id"]) for e in ents],
            "styles": {"items": [], "categories": []}}


def office(width, depth=6.0, at=2.0, level="zemin", x0=0.0, first=1):
    """A room, its south wall and its door to the outside: three objects, the wall number `first + 1`."""
    return [room(width, depth, level, x0=x0), south_wall(width, level, x0), door(uid(first + 1), at, x0)]


LONG = office(20.0)
SETUP = setup(LONG)
IDS = [e["id"] for e in SETUP["entities"]]
UNCHANGED = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
# Old marks: a walk's line and its words, on the marks' layer or on the locked one.
OLD = [{"kind": "polyline", "layerId": "kacis", "attrs": {ATTR: "tek yön"}, "pts": [P(30, 5), P(31, 0)]},
       {"kind": "text", "layerId": "kacis", "attrs": {ATTR: "tek yön"}, "p": P(30, 5.2), "text": "tek yön 5,10 m ≤ 15,00 m",
        "height": 0.25, "rotation": 0.0, "align": "bottomLeft"}]


def inp(layer_id="kacis", **extra):
    return {"layerId": layer_id, **extra}


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    e = {"code": code, "message": message}
    if path is not None:
        e["path"] = path
    return {"status": "failed", "error": e}


def refused(name, input_, code, message, path, setup_=None):
    s = setup_ or SETUP
    step = {"op": "execute", "input": input_, "result": failed(code, message, path),
            "expect": {"ids": [e["id"] for e in s["entities"]], "canUndo": False, "dirty": False, "revision": "same"}}
    case = {"name": name, "steps": [step]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def drawn(name, input_, walks, setup_=None, layer_id="kacis", warnings=(), removed=()):
    """`walks` [(start, end, out)]: their marks after the drawing's objects, the old marks (ids) taken away."""
    s = setup_ or SETUP
    ids = [e["id"] for e in s["entities"]]
    objs = [m for start, end, w in walks for m in marks(start, end, w)]
    first = len(ids) + 1
    new = list(range(first, first + len(objs)))
    output = {"walks": [w for _, _, w in walks]}
    if new:
        output["created"] = ["$uidOf:%d" % i for i in new]
    if removed:
        output["removed"] = [uid(i) for i in removed]
    output["revision"] = "$current"
    expect = {"ids": [i for i in ids if i not in removed] + new,
              "entities": {str(i): as_entity(o, i, layer_id) for i, o in zip(new, objs)}}
    if new or removed:
        expect.update({"canUndo": True, "dirty": True, "revision": "changed"})
        steps = [{"op": "execute", "input": input_, "within": WITHIN, "result": completed(output, warnings),
                  "expect": expect},
                 {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]
    else:
        expect.update({"canUndo": False, "dirty": False, "revision": "same"})
        steps = [{"op": "execute", "input": input_, "result": completed(output, warnings), "expect": expect}]
    case = {"name": name, "steps": steps}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def cases():
    s20, e20 = walk_of(20.0, 6.0, 2.0)
    w20 = walk_out(s20, e20)
    assert w20["over"] and w20["text"] == "tek yön 18,44 m > 15,00 m", w20
    s10, e10 = walk_of(10.0, 6.0, 2.0)
    w10 = walk_out(s10, e10)
    assert "over" not in w10 and w10["text"] == "tek yön 9,38 m ≤ 15,00 m", w10
    short = setup(office(10.0), "Kısa büro")
    sprinkled = setup(LONG, "Yağmurlamalı", sprinklers=True)
    ws = walk_out(s20, e20, sprinklers=True)
    assert ws["text"] == "tek yön 18,44 m ≤ 30,00 m", ws
    # A second office east of the first, its own door: two walks, in the drawing's order.
    s2, e2 = walk_of(10.0, 6.0, 2.0, x0=30.0)
    w2 = walk_out(s2, e2)
    both = setup(LONG + office(10.0, x0=30.0, first=4), "İki büro")
    old = setup(LONG + OLD, "Eski işaretli")
    locked_old = setup(LONG + [{**o, "layerId": "kilitli"} for o in OLD], "Eski işaret kilitli katmanda")
    upper = setup(office(20.0, level="k1"), "Üst katta dış kapı")
    doorless = setup(LONG[:2], "Kapısız mahal")
    out = [
        drawn("Zemin katın yolu: 20 m'lik büro, tek yön sınırını aşar, kırmızı; adım “Kaçış yolları”",
              inp(level="zemin"), [(s20, e20, w20)]),
        drawn("Kat verilmezse bütün katların yolları", inp(), [(s20, e20, w20)]),
        drawn("10 m'lik büro sınırın içinde, yeşil", inp(level="zemin"), [(s10, e10, w10)], setup_=short),
        drawn("Yağmurlamalı binada tek yön 30 m", inp(level="zemin"), [(s20, e20, ws)], setup_=sprinkled),
        drawn("İki büro, iki yol, çizimin sırasıyla", inp(level="zemin"), [(s20, e20, w20), (s2, e2, w2)], setup_=both),
        drawn("Gizli katmana uyarıyla", inp("gizli", level="zemin"), [(s20, e20, w20)], layer_id="gizli",
              warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
        drawn("Grubun içindeki katmana", inp("alt", level="zemin"), [(s20, e20, w20)], layer_id="alt"),
        drawn("Eski işaretler önce kaldırılır", inp(level="zemin"), [(s20, e20, w20)], setup_=old,
              removed=[len(LONG) + 1, len(LONG) + 2]),
        drawn("Yolu olmayan katta bir şey çizilmez", inp(level="k1"), []),
        drawn("Üst katın dışarı açılan kapısı çıkış değildir: yol yok", inp(), [], setup_=upper),
        drawn("Kapısız mahalin yolu yoktur", inp(), [], setup_=doorless),
        drawn("Yolu olmayan katta da eski işaretler kaldırılır", inp(level="k1"), [], setup_=old,
              removed=[len(LONG) + 1, len(LONG) + 2]),
    ]
    first = marks(s20, e20, w20)
    n = len(first)
    out.append({"name": "Yeniden çizilince eskisinin yerini alır", "steps": [
        {"op": "execute", "input": inp(level="zemin"), "result": "$any"},
        {"op": "execute", "input": inp(level="zemin"), "within": WITHIN, "result": "$any",
         "expect": {"ids": IDS + list(range(len(IDS) + n + 1, len(IDS) + 2 * n + 1)),
                    "entities": {str(len(IDS) + n + 1 + i): as_entity(o, len(IDS) + n + 1 + i, "kacis")
                                 for i, o in enumerate(first)}}},
        {"op": "undo", "returns": STEP, "expect": {"ids": IDS + list(range(len(IDS) + 1, len(IDS) + n + 1))}},
    ]})
    out.append({"name": "Plan: yollar, çizilecek işaretler, kaldırılacak eski işaretler; hiçbir şey yazılmaz",
                "setup": old, "steps": [
                    {"op": "plan", "input": inp(level="zemin"), "within": WITHIN,
                     "result": completed({"walks": [w20], "objects": [as_new(o) for o in first],
                                          "removed": [uid(len(LONG) + 1), uid(len(LONG) + 2)],
                                          "revision": "$current"}),
                     "expect": {"ids": [e["id"] for e in old["entities"]], "canUndo": False, "dirty": False,
                                "revision": "same"}}]})
    out.append({"name": "Plan: eski işaret yoksa kaldırılacak yok", "steps": [
        {"op": "plan", "input": inp(level="zemin"), "within": WITHIN,
         "result": completed({"walks": [w20], "objects": [as_new(o) for o in first], "revision": "$current"}),
         "expect": UNCHANGED}]})
    out += [
        refused("Olmayan kat", inp(level="k9"), "level_not_found",
                "Projede “k9” kimlikli kat yok; projenin katlarından birini verin.", "level"),
        refused("Eski işaret kilitli katmanda: hiçbir şey kaldırılmaz, çizilmez", inp(level="zemin"), "layer_locked",
                "Eski kaçış yolları kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden "
                "açın.", None, setup_=locked_old),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", INVALID_REVISION,
                "expectedRevision"),
        refused("Olmayan katman", inp("yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
        refused("Grup katman değil", inp("grup"), "not_a_layer",
                "“Grup” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", inp("kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId"),
        {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
            {"op": "captureRevision", "as": "old"},
            {"op": "execute", "input": inp(level="zemin"), "result": "$any"},
            {"op": "execute", "input": inp(level="zemin", expectedRevision="$old"),
             "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                        "path": "expectedRevision", "revision": "$current"}}}]},
    ]
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": COMMAND, "commandVersion": 1, "title": STEP,
            "note": "Written by scripts/fixtures/escape_marks_cases.py from docs/adr/8035 §2; do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def main() -> int:
    doc = build()
    assert_no_negative_zero(doc, COMMAND)
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    path = OUT / f"{COMMAND}.json"
    if "--check" in sys.argv[1:]:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)",
                  file=sys.stderr)
            return 1
        print(f"{COMMAND} durumları güncel: {len(doc['cases'])} durum.")
        return 0
    path.write_text(text, encoding="utf-8")
    print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
