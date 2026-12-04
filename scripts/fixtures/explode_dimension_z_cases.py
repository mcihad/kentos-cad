"""Patlat on dimensions with Zs: shared cases of cad.entities.explode (docs/adr/9407 decision 26).

    python3 scripts/fixtures/explode_dimension_z_cases.py           # writes the file
    python3 scripts/fixtures/explode_dimension_z_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.entities.explode.z.json. The rules, computed here without KentOS code:

- A dimension's pieces (docs/adr/0184 §2) are its lines, an angular dimension's arc as one arc, its filled arrowheads as
  solid hatches, then its value as a text. How many of each a kind draws is counted here from its layout's rules
  (docs/adr/0147, 0183 §3, 0322):
  - an aligned dimension: its two extension lines (each when the dimension line is farther from its point than the
    gap, half the value's height) and its dimension line; at each end a tick (one line), an open arrowhead (two lines)
    or a closed one (a hatch);
  - an angular dimension: its arms (each when the arc lies beyond its point by more than the gap), its arc and its
    arrowheads;
  - a radius: its line and one arrowhead; a diameter: its line and two;
  - a slope: its arrow and, when its two Zs differ, its head's two sides;
  - a level mark: its triangle (three lines), its leader when its other point is away from its point, its shoulder.
- Their Zs (decision 26): the plane the dimension's points share is every piece's: a line's two ends, an arc's, a
  hatch's and the text's plane. The points share one when both are at one Z; a level mark's is its point's Z (its other
  point is its own drawing's, the shoulder's end). 0 is a Z.
- Points not at one Z (one without, or two different): the Zs are the dimension's values (a slope's two elevations),
  not a plane. Every piece is in plan and Patlat says how many dimensions it so exploded (`elevation_lost`, path
  `uids`). A dimension without Zs loses none and is not counted.
- A block's dimension stays a dimension (one level opens, decision 19): one with Zs rises by the insert's Z, one
  without cannot take a plane and the edit says it lost it (`elevation_lost`, path `changes`).
- Each object's pieces follow its removal, in the input's order; they take the next slots.

Only the pieces' kinds and Zs (and an own text) are named (`expect.fields`): their places are the layouts', compared
with an independent reference by fixtures/dimension/v1/layout.json and dimension_mark_cases.py.
"""
import copy
import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.entities.explode.z.json"
E, N = 486500, 4412300
Z = 1043.25
U = lambda i: f"$uidOf:{i}"  # noqa: E731
LABEL = "Patlat"
MEASURED = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5502"
GAP = 0.5  # the extension lines' gap from their points, times the value's height (the look's default)
IN_PLAN = ("ölçünün iki noktası aynı kotta değil: parçaları kotsuz yazıldı, ölçünün kotları korunmadı. "
           "Kotlar gerekiyorsa ölçüyü patlatmayın.")


def num(v):
    v = float(v)
    return int(v) if v.is_integer() else v


def pt(x, y, z=None, listed=False):
    """A point at TM coordinates; its `z` a number, null beside a point with one (one list), else none."""
    out = {"x": num(E + x), "y": num(N + y)}
    if z is not None:
        out["z"] = num(z)
    elif listed:
        out["z"] = None
    return out


def dim(i, a, b, **more):
    """A dimension: `a` and `b` as (x, y, z or None)."""
    listed = a[2] is not None or b[2] is not None
    return {"kind": "dimension", "id": i, "layerId": "olcu", "attrs": {}, "a": pt(*a, listed=listed),
            "b": pt(*b, listed=listed), **more}


SLOPE = dict(offset=1, height=1, style="slope")
LEVEL = dict(offset=0, height=0.5, style="elevation")
CLOSED = dict(offset=3, height=1, arrow="closed")
ANGULAR = dict(offset=8, height=1, style="angular", arrow="closed")

ENTITIES = [
    dim(1, (0, 0, Z), (40, 0, Z + 1.5), **SLOPE),
    dim(2, (0, 10, Z), (40, 10, Z), **SLOPE),
    dim(3, (0, 20, 0), (40, 20, 0), **SLOPE),
    dim(4, (60, 0, Z), (63, 1, None), **LEVEL),
    dim(5, (60, 10, Z), (60, 10, None), **LEVEL),
    dim(6, (60, 20, -2.5), (63, 21, None), **LEVEL),
    dim(7, (80, 0, Z), (90, 0, Z), **CLOSED),
    dim(8, (80, 10, None), (90, 10, None), **CLOSED),
    dim(9, (80, 20, Z), (90, 20, None), **CLOSED),
    dim(10, (80, 30, None), (90, 30, Z), **CLOSED),
    dim(11, (80, 40, Z), (90, 40, Z + 0.5), **CLOSED),
    dim(12, (105, 0, Z), (100, 5, Z), c=pt(100, 0), **ANGULAR),
    dim(13, (105, 20, Z), (100, 25, Z + 0.5), c=pt(100, 20), **ANGULAR),
    dim(14, (120, 0, Z), (125, 0, Z), offset=0, height=1, style="radius", arrow="closed"),
    dim(15, (120, 20, Z), (125, 20, Z), offset=0, height=1, style="diameter", arrow="closed"),
    dim(16, (80, 60, Z), (90, 60, Z), offset=3, height=1, arrow="open"),
    dim(17, (80, 70, Z), (90, 70, Z), offset=3, height=1),
    dim(18, (80, 80, Z), (90, 80, Z), text="A", **CLOSED),
    {"kind": "insert", "id": 19, "layerId": "olcu", "attrs": {}, "block": MEASURED, "p": pt(140, 0), "scale": 1,
     "rotation": 0, "z": Z},
]
BY_ID = {e["id"]: e for e in ENTITIES}
IDS = [e["id"] for e in ENTITIES]
NEXT = 20
# A slope with Zs from the base point and an aligned dimension without.
DEFINITION = {"id": MEASURED, "name": "Ölçülü", "base": {"x": 0, "y": 0}, "entities": [
    {"kind": "dimension", "id": 1, "layerId": "", "attrs": {}, "style": "slope", "offset": 1, "height": 1,
     "a": {"x": 0, "y": 0, "z": 1}, "b": {"x": 40, "y": 0, "z": 2}},
    {"kind": "dimension", "id": 2, "layerId": "", "attrs": {}, "offset": 3, "height": 1,
     "a": {"x": 0, "y": 10}, "b": {"x": 10, "y": 10}},
]}


def setup():
    layer = {"id": "olcu", "name": "Ölçü", "type": "layer", "visible": True, "locked": False, "expanded": True,
             "style": {"color": "fg", "lineType": "continuous", "lineWeight": 0.18}, "children": []}
    return {
        "format": "kentos.document", "version": 1, "name": "Kotlu ölçüler",
        "settings": {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                     "plotScale": 1000, "workspace": "cad"},
        "origin": {"x": 0, "y": 0},
        "layers": [layer],
        "activeLayer": "olcu",
        "entities": copy.deepcopy(ENTITIES),
        "styles": {"items": [], "categories": []},
        "blocks": [copy.deepcopy(DEFINITION)],
    }


# ── The rules ──────────────────────────────────────────────────────────────────────────────────────────────────────

def xy(q):
    return q["x"] - E, q["y"] - N


def marks(d, ends):
    """The end marks' lines and hatches: a tick a line, an open arrowhead two, a closed one a hatch."""
    arrow = d.get("arrow")
    if arrow is None:
        return ends, 0
    if arrow == "open":
        return 2 * ends, 0
    return 0, ends


def kinds(d):
    """The dimension's pieces' kinds in Patlat's order: its lines, its arc, its hatches, its value."""
    (ax, ay), (bx, by) = xy(d["a"]), xy(d["b"])
    gap = GAP * d["height"]
    style = d.get("style", "aligned")
    arcs = 0
    if style == "aligned":
        length = math.hypot(bx - ax, by - ay)
        nx, ny = -(by - ay) / length, (bx - ax) / length
        off = d["offset"]
        # d1 = a + n·off; d2 = b + n·(off + n·(a − b)): each extension line from its point to them.
        d1 = (ax + nx * off, ay + ny * off)
        k = off + nx * (ax - bx) + ny * (ay - by)
        d2 = (bx + nx * k, by + ny * k)
        ext = sum(1 for (px, py), (qx, qy) in [((ax, ay), d1), ((bx, by), d2)] if math.hypot(qx - px, qy - py) > gap)
        tick_lines, hatches = marks(d, 2)
        lines = ext + 1 + tick_lines
    elif style == "angular":
        cx, cy = xy(d["c"])
        r = abs(d["offset"])
        arms = sum(1 for px, py in [(ax, ay), (bx, by)] if r > math.hypot(px - cx, py - cy) + gap)
        tick_lines, hatches = marks(d, 2)
        lines, arcs = arms + tick_lines, 1
    elif style in ("radius", "diameter"):
        tick_lines, hatches = marks(d, 1 if style == "radius" else 2)
        lines = 1 + tick_lines
    elif style == "slope":
        lines, hatches = 1 + (2 if d["a"]["z"] != d["b"]["z"] else 0), 0
    elif style == "elevation":
        away = math.hypot(bx - ax, by - ay) >= 1e-9
        lines, hatches = 3 + (1 if away else 0) + 1, 0
    else:
        raise AssertionError(style)
    return ["line"] * lines + ["arc"] * arcs + ["hatch"] * hatches + ["text"]


def plane(d):
    """The plane the dimension's points share (decision 26): a level mark's point's Z, or both points' one Z."""
    za, zb = d["a"].get("z"), d["b"].get("z")
    if d.get("style") == "elevation":
        return za
    return za if za is not None and za == zb else None


def lost(d):
    """Whether Patlat says the dimension's Zs are lost: it has some and its points share no plane."""
    has = d["a"].get("z") is not None or d["b"].get("z") is not None
    return has and plane(d) is None


def fields(d):
    """Each piece's kind and Zs, and the value's own text when the dimension has one."""
    z = plane(d)
    out = []
    for kind in kinds(d):
        piece = {"kind": kind}
        if kind == "line":
            piece.update({"a.z": z, "b.z": z})
        else:
            piece["z"] = z
        if kind == "text" and "text" in d:
            piece["text"] = d["text"]
        out.append(piece)
    return out


def block_fields(insert):
    """A block's dimensions as they come out of its insert (decision 19): a Z raised by the insert's, none kept none."""
    out = []
    for d in DEFINITION["entities"]:
        za, zb = d["a"].get("z"), d["b"].get("z")
        up = lambda v: None if v is None else num(v + insert["z"])  # noqa: E731
        out.append({"kind": "dimension", "a.z": up(za), "b.z": up(zb)})
    return out


def exploded(ids):
    """The named fields of the objects' pieces by slot, and the slots."""
    out, slots, slot = {}, [], NEXT
    for i in ids:
        e = BY_ID[i]
        for piece in (block_fields(e) if e["kind"] == "insert" else fields(e)):
            out[str(slot)] = piece
            slots.append(slot)
            slot += 1
    return out, slots


def warned(ids):
    n = sum(1 for i in ids if BY_ID[i]["kind"] == "dimension" and lost(BY_ID[i]))
    out = [{"code": "elevation_lost", "message": f"{n} {IN_PLAN}", "path": "uids"}] if n else []
    # A block's dimension without Zs cannot take its insert's plane: the edit says so.
    blocks = sum(1 for i in ids if BY_ID[i]["kind"] == "insert" for d in DEFINITION["entities"]
                 if "z" not in d["a"] and "z" not in d["b"])
    if blocks:
        out.append({"code": "elevation_lost", "message": f"{blocks} nesnenin kotu bu işlemde korunmadı.",
                    "path": "changes"})
    return out


# ── Cases ──────────────────────────────────────────────────────────────────────────────────────────────────────────

def capture(ids):
    return [{"op": "captureUid", "id": i, "as": f"o{i}"} for i in ids]


def written(name, ids, undo=False):
    named, slots = exploded(ids)
    kept = [i for i in IDS if i not in ids]
    steps = capture(ids) + [{
        "op": "execute", "input": {"uids": [U(i) for i in ids]},
        "result": {"status": "completed", "warnings": warned(ids),
                   "output": {"changed": [], "created": [U(s) for s in slots],
                              "removed": [f"$uid:o{i}" for i in ids], "revision": "$current"}},
        "expect": {"ids": sorted(kept + slots), "fields": named, "revision": "changed", "canUndo": True}}]
    if undo:
        steps.append({"op": "undo", "returns": LABEL,
                      "expect": {"ids": IDS, "entities": {str(i): BY_ID[i] for i in ids}}})
    return {"name": name, "steps": steps}


def cases():
    return [
        written("Eğim ölçüsünün iki noktası ayrı kotta: oku, başının iki kenarı ve değeri kotsuz; elevation_lost; "
                "geri alınınca ölçü kotlarıyla döner", [1], undo=True),
        written("Düz eğim ölçüsü (iki noktası 1043,25'te): oku ve değeri o düzlemde, başı yok; uyarı yok", [2]),
        written("Sıfır kotta düz eğim: parçaları 0 kotunda; 0 bir kottur, kotsuzluk değil", [3]),
        written("Kot işareti: üçgeni, kılavuzu, omzu ve değeri işaretin kotunda (1043,25); öbür noktası kotsuz; "
                "geri alınır", [4], undo=True),
        written("Noktasındaki kot işareti: kılavuzu yok, parçaları işaretin kotunda", [5]),
        written("Eksi kotta kot işareti (−2,5): parçaları o düzlemde", [6]),
        written("Hizalı ölçünün iki noktası aynı kotta: uzatma çizgileri, ölçü çizgisi, dolu okları (tarama) ve değeri "
                "o düzlemde", [7]),
        written("Kotsuz hizalı ölçü: parçaları kotsuz, uyarı yok", [8]),
        written("Yalnız ilk noktası kotlu hizalı ölçü: parçaları kotsuz, elevation_lost", [9]),
        written("Yalnız ikinci noktası kotlu hizalı ölçü: parçaları kotsuz, elevation_lost", [10]),
        written("İki noktası ayrı kotta hizalı ölçü: parçaları kotsuz, elevation_lost", [11]),
        written("Açı ölçüsünün iki noktası aynı kotta: kolları, yayı, okları ve değeri o düzlemde; merkezin kotu yok",
                [12]),
        written("Açı ölçüsünün kolları ayrı kotta: yayı da kotsuz, elevation_lost", [13]),
        written("Yarıçap ölçüsü aynı kotta: çizgisi, oku ve değeri o düzlemde", [14]),
        written("Çap ölçüsü aynı kotta: çizgisi, iki oku ve değeri o düzlemde", [15]),
        written("Açık oklu hizalı ölçü aynı kotta: okların kenarları da o düzlemde", [16]),
        written("Eğik çizgili hizalı ölçü (öntanımlı uç) aynı kotta: eğik çizgiler o düzlemde", [17]),
        written("Kendi yazısı olan ölçü aynı kotta: yazısı “A” o düzlemde", [18]),
        written("Ayrı kotlu ve düz kotlu iki ölçü birlikte: uyarı yalnız birini sayar; parçalar verildikleri sırayla",
                [1, 7]),
        written("Ayrı kotlu iki ölçü: uyarı ikisini sayar", [1, 11]),
        written("Kotsuz ölçü ile bir noktası kotlu ölçü: uyarı yalnız kotlu olanı sayar", [8, 9]),
        written("Z'li bloğun ölçüleri ölçü kalır: Z'li olan yerleştirmenin kotuyla yükselir, Z'siz olan kotsuz kalır ve "
                "söylenir", [19], undo=True),
        {"name": "Önizleme aynı uyarıyı verir; hiçbir şey yazılmaz", "steps": [
            {"op": "plan", "input": {"uids": [U(1)]},
             "result": {"status": "completed", "warnings": warned([1]), "output": "$any"},
             "expect": {"ids": IDS, "revision": "same"}}]},
    ]


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.entities.explode", "commandVersion": 1,
            "title": "Patlat: kotlu ölçülerin parçaları ölçünün düzleminde ya da kotsuz",
            "note": "ADR 9407 karar 26. Bağımsız başvuru: scripts/fixtures/explode_dimension_z_cases.py.",
            "setup": setup(), "cases": cases()}


def main():
    check = "--check" in sys.argv[1:]
    data = build()
    text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
    if check:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği --check'siz çalıştırın", file=sys.stderr)
            return 1
        print(f"{OUT.relative_to(ROOT)} tutarlı: {len(data['cases'])} durum")
        return 0
    OUT.write_text(text)
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(data['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
