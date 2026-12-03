"""The shared cases of Kot ver's Yol boyunca doldur (cad.shapes.edit, `elevation` `{"mode": "fill"}`; docs/adr/9407
§6, decision 13).

    uv run --no-project --with mpmath python3 scripts/fixtures/elevation_fill_cases.py           # writes the file
    uv run --no-project --with mpmath python3 scripts/fixtures/elevation_fill_cases.py --check   # compares

Writes fixtures/commands/v1/cad.shapes.edit.fill.json, without KentOS code. An object with missing Zs (vertices with
Zs and vertices without, data written before docs/adr/9407) has them filled along each of its paths, by the plan
length along the path (an arc's along its curve):

- a vertex between two with Zs takes the straight-line value between them; a closed path wraps round its start, and
  a ring with one vertex with a Z takes that Z all round (the vertex is on both sides);
- a vertex past the last one with a Z (before the first) of an open path follows the grade of the nearest edge with
  both Zs and a plan length;
- what no rule reaches is not filled and is said (`elevation_unfilled`): a path without any Z, an open path with one,
  a multi-point's points (they make no path). When nothing could be filled, nothing is written (`nothing_to_fill`).

The lengths are whole metres whose shares are halves and quarters, so each value is exact in binary and the core
reaches it whatever the order of its sums; the arc's case is reached within 1e-9 of the 50-digit value.
"""
import json
import sys
from fractions import Fraction
from pathlib import Path

import mpmath

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
FILE = OUT / "cad.shapes.edit.fill.json"
POLYGON = json.loads((OUT / "cad.polygon.create.json").read_text(encoding="utf-8"))
X, Y = 487000, 4420000
mpmath.mp.dps = 50


def W(p):
    return {"x": X + p[0], "y": Y + p[1]}


def square(x, y, side):
    return [(x, y), (x + side, y), (x + side, y + side), (x, y + side)]


def path(i, pts, zs=None, layer="yapi", closed=False, bulges=None, parts=None):
    e = {"kind": "polyline", "id": i, "layerId": layer, "attrs": {}, "pts": [W(p) for p in pts]}
    if bulges:
        e["bulges"] = bulges
    if zs is not None:
        e["zs"] = zs
    if closed:
        e["closed"] = True
    if parts:
        e["parts"] = parts
    return e


def ring(pts, zs=None):
    r = {"pts": [W(p) for p in pts]}
    if zs is not None:
        r["zs"] = zs
    return r


def area(i, pts, zs=None, holes=None, parts=None):
    e = {"kind": "polygon", "id": i, "layerId": "yapi", "attrs": {}, "pts": [W(p) for p in pts]}
    if zs is not None:
        e["zs"] = zs
    if holes:
        e["holes"] = holes
    if parts:
        e["parts"] = parts
    return e


OUTER_10, HOLE_10 = square(0, 90, 8), square(2, 92, 2)
OUTER_11, HOLE_11 = square(10, 90, 8), square(12, 92, 2)
RING_23, PART_23 = square(20, 0, 2), square(24, 0, 2)
ENTITIES = [
    path(1, [(0, 0), (2, 0), (4, 0)], [10, None, 20]),
    path(2, [(0, 10), (3, 10), (4, 10)], [8, None, 16]),
    path(3, [(0, 20), (1, 20), (2, 20), (4, 20), (8, 20)], [0, None, None, None, 16]),
    path(4, [(0, 30), (2, 30), (4, 30), (6, 30), (8, 30)], [10, None, 14, None, 6]),
    path(5, [(0, 40), (4, 40), (6, 40), (8, 40)], [10, 20, None, None]),
    path(6, [(0, 50), (2, 50), (4, 50), (8, 50)], [None, None, 12, 4]),
    path(7, [(0, 60), (1, 60), (3, 60), (5, 60), (6, 60)], [None, 4, None, 8, None]),
    path(8, [(0, 70), (2, 70), (2, 76), (0, 76)], [None, 10, None, 18], closed=True),
    area(9, square(0, 80, 2), [None, 7, None, None]),
    area(10, OUTER_10, [0, None, 16, None], holes=[ring(HOLE_10, [3, None, 5, None])]),
    area(11, OUTER_11, [1, None, 3, None], holes=[ring(HOLE_11)]),
    path(12, [(0, 100), (2, 100), (4, 100)], [None, 5, None]),
    {"kind": "line", "id": 13, "layerId": "yapi", "attrs": {}, "a": W((0, 110)), "b": W((4, 110)), "za": 10},
    {"kind": "point", "id": 14, "layerId": "yapi", "attrs": {}, "p": W((0, 120)), "z": 3,
     "parts": [{"p": W((2, 120))}]},
    path(15, [(0, 130), (2, 130)], [1, 2]),
    path(16, [(0, 140), (2, 140)]),
    path(17, [(0, 150), (4, 150), (8, 150)], [0, None, 10], bulges=[1, 0]),
    path(18, [(0, 160), (2, 160), (4, 160)], [0, None, 4], parts=[{"pts": [W((0, 162)), W((4, 162))]}]),
    path(19, [(0, 170), (4, 170), (4, 170), (6, 170)], [0, 8, 9, None]),
    path(20, [(0, 180), (2, 180), (4, 180)], [1, None, 3], layer="kilitli"),
    {"kind": "text", "id": 21, "layerId": "yapi", "attrs": {}, "p": W((0, 190)), "text": "Kot", "height": 1.25,
     "rotation": 0},
    area(23, RING_23, [0, None, 4, None], parts=[{"pts": [W(p) for p in PART_23], "zs": [None, 6, None, 10]}]),
]
SETUP = {**{k: v for k, v in POLYGON["setup"].items() if k != "entities"}, "entities": ENTITIES}
IDS = [e["id"] for e in ENTITIES]
BY_ID = {e["id"]: e for e in ENTITIES}
UNCHANGED = {"ids": IDS, "dirty": False, "revision": "same"}
FILL = {"mode": "fill"}


def U(i):
    return f"$uidOf:{i}"


# ── The reference: the rules above, on exact numbers ──────────────────────────────────────────────────────────────

def arc_length(a, b, bulge):
    """An arc edge's plan length from its chord and its bulge (tan of a quarter of its sweep), at 50 digits."""
    chord = mpmath.sqrt(mpmath.mpf(b[0] - a[0]) ** 2 + mpmath.mpf(b[1] - a[1]) ** 2)
    sweep = 4 * mpmath.atan(mpmath.mpf(bulge))
    return chord / (2 * mpmath.sin(abs(sweep) / 2)) * abs(sweep)


def edge_lengths(pts, closed, bulges):
    """Each edge's plan length: exact on a straight edge along an axis, an arc's at 50 digits."""
    n = len(pts)
    count = n if closed else n - 1
    out = []
    for i in range(count):
        a, b = pts[i], pts[(i + 1) % n]
        bulge = (bulges or [0] * n)[i] if bulges and i < len(bulges) else 0
        if bulge:
            out.append(arc_length(a, b, bulge))
        else:
            dx, dy = b[0] - a[0], b[1] - a[1]
            assert dx == 0 or dy == 0, "a straight edge along an axis keeps the reference exact"
            out.append(Fraction(abs(dx) + abs(dy)))
    return out


def along(lengths, i, k, n):
    """The plan length from vertex i forward to vertex k along the path (round the start of a closed one)."""
    total, j = 0, i
    while j != k:
        total += lengths[j]
        j = (j + 1) % n
    return total


def fill(pts, zs, closed=False, bulges=None):
    """The path's Zs filled by the rules, and how many vertices are left without."""
    n = len(pts)
    lengths = edge_lengths(pts, closed, bulges)
    # Exact fractions on straight edges; with an arc, 50-digit numbers throughout.
    arcs = any(not isinstance(v, Fraction) for v in lengths)
    num = mpmath.mpf if arcs else Fraction
    lengths = [num(v) if arcs else v for v in lengths]
    zs = [None if z is None else num(z) for z in zs]
    known = [i for i, z in enumerate(zs) if z is not None]
    if not known:
        return zs, n
    out = list(zs)
    pairs = list(zip(known, known[1:]))
    if closed:
        pairs.append((known[-1], known[0]))
    for a, b in pairs:
        # A closed path's one vertex with a Z is on both sides of the rest: the span is the whole ring.
        span = sum(lengths) if a == b else along(lengths, a, b, n)
        k = (a + 1) % n
        while k != b:
            if span:
                out[k] = zs[a] + (zs[b] - zs[a]) * along(lengths, a, k, n) / span
            k = (k + 1) % n
    if not closed:
        first, last = known[0], known[-1]

        def grade(j):
            """Edge j's grade, when both its ends have Zs and it has a plan length."""
            if lengths[j] and out[j] is not None and out[j + 1] is not None:
                return (out[j + 1] - out[j]) / lengths[j]
            return None

        # The nearest such edge to each end, inside the run of vertices with Zs.
        back = next((g for g in map(grade, range(last - 1, first - 1, -1)) if g is not None), None)
        ahead = next((g for g in map(grade, range(first, last)) if g is not None), None)
        if back is not None:
            for k in range(last + 1, n):
                out[k] = out[last] + back * along(lengths, last, k, n)
        if ahead is not None:
            for k in range(first):
                out[k] = out[first] - ahead * along(lengths, k, first, n)
    left = sum(1 for z in out if z is None)
    return out, left


def plain(zs):
    """Exact values as the file writes them: a whole number as one, else its double."""
    def one(z):
        if z is None:
            return None
        if isinstance(z, Fraction):
            return int(z) if z.denominator == 1 else float(z)
        return float(z)
    return [one(z) for z in zs]


def filled(i):
    """Object i's paths filled: its fields as the drawing holds them, the vertices filled and the ones left."""
    e = BY_ID[i]
    xy = lambda ps: [(p["x"] - X, p["y"] - Y) for p in ps]  # noqa: E731
    fields, done, left = {}, 0, 0

    def one(pts, zs, closed, bulges=None):
        nonlocal done, left
        before = sum(1 for z in zs if z is not None)
        out, rest = fill(xy(pts), zs, closed, bulges)
        done += sum(1 for z in out if z is not None) - before
        left += rest
        return plain(out)

    if e["kind"] == "polyline":
        fields["zs"] = one(e["pts"], e.get("zs") or [None] * len(e["pts"]), e.get("closed", False), e.get("bulges"))
        if "parts" in e:
            parts = []
            for p in e["parts"]:
                zs = one(p["pts"], p.get("zs") or [None] * len(p["pts"]), False)
                parts.append({**p, "zs": zs} if any(z is not None for z in zs) else p)
            fields["parts"] = parts
    elif e["kind"] == "polygon":
        fields["zs"] = one(e["pts"], e["zs"], True)
        if "holes" in e:
            holes = []
            for h in e["holes"]:
                zs = one(h["pts"], h.get("zs") or [None] * len(h["pts"]), True)
                holes.append({**h, "zs": zs} if any(z is not None for z in zs) else h)
            fields["holes"] = holes
        if "parts" in e:
            fields["parts"] = [{**p, "zs": one(p["pts"], p["zs"], True)} for p in e["parts"]]
    return fields, done, left


# ── The command's words ───────────────────────────────────────────────────────────────────────────────────────────

NONE_MISSING = "Seçili nesnelerde eksik kot yok: hiçbirinde Z'li ve Z'siz köşe bir arada değil."
NONE_FILLED = ("Seçili nesnelerin eksik köşeleri yol boyunca doldurulamıyor: yollarında değer alınacak Z'li köşe yok. "
               "Kotu Sabit ile verin.")


def unfilled(i, at, n, points=False):
    what, why = ("noktası", "noktalar bir yol oluşturmaz") if points else (
        "köşesi", "yolunda değer alınacak Z'li köşe yok")
    return {"code": "elevation_unfilled", "path": f"work.ids[{at}]",
            "message": f"“{U(i)}” nesnesinin {n} {what} doldurulamadı: {why}; kotunu Sabit ile verin."}


def work(ids):
    return {"work": {"kind": "elevation", "ids": [U(i) for i in ids], "elevation": FILL}}


def out(changed, count, skipped=0):
    return {"changed": [U(i) for i in changed], "before": 0, "after": 0, "objects": len(changed),
            "skipped": skipped, "count": count, "distance": 0, "revision": "$current"}


def done(name, ids, changed=None, skipped=0, warnings=(), within=None, more=()):
    changed = list(ids) if changed is None else changed
    fields, count = {}, 0
    for i in changed:
        f, n, _ = filled(i)
        fields[str(i)] = f
        count += n
    step = {"op": "execute", "input": work(ids),
            "result": {"status": "completed", "output": out(changed, count, skipped), "warnings": list(warnings)},
            "expect": {"ids": IDS, "canUndo": True, "dirty": True, "fields": fields}}
    if within is not None:
        step["within"] = within
    back = {"op": "undo", "returns": "Kot ver", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}}
    return {"name": name, "steps": [step, back, *more]}


def refused(name, ids, code, message, path="work.ids"):
    return {"name": name, "steps": [
        {"op": "execute", "input": work(ids),
         "result": {"status": "failed", "error": {"code": code, "message": message, "path": path}},
         "expect": UNCHANGED}]}


def cases():
    f8 = filled(1)[0]
    return [
        done("Yol boyunca doldur: açık yolun ara köşesi iki yanındaki Z'li köşeden", [1],
             more=[{"op": "redo", "returns": "Kot ver", "expect": {"fields": {"1": f8}, "canRedo": False}}]),
        done("Yol boyunca doldur: ara köşe yol uzunluğuyla, köşe sayısıyla değil", [2]),
        done("Yol boyunca doldur: bir boşlukta birkaç köşe", [3]),
        done("Yol boyunca doldur: iki ayrı boşluk, her biri kendi iki yanından", [4]),
        done("Yol boyunca doldur: sondaki eksik köşeler son kenarın eğimiyle uzar", [5]),
        done("Yol boyunca doldur: baştaki eksik köşeler ilk kenarın eğimiyle uzar", [6]),
        done("Yol boyunca doldur: iki uç ve ara aynı yolda", [7]),
        done("Yol boyunca doldur: kapalı yolda boşluk başı aşar", [8]),
        done("Yol boyunca doldur: kapalı halkada tek Z'li köşe, halka onun kotunu alır", [9]),
        done("Yol boyunca doldur: delikli alanın dış halkası ve deliği kendi yollarında", [10]),
        done("Yol boyunca doldur: Z'siz delik doldurulamaz ve söylenir, dış halka dolar", [11],
             warnings=[unfilled(11, 0, 4)]),
        refused("Yol boyunca doldur: tek Z'li açık yol doldurulamaz, hiçbir şey yazılmaz", [12], "nothing_to_fill",
                NONE_FILLED),
        refused("Yol boyunca doldur: tek ucu Z'li çizgi doldurulamaz", [13], "nothing_to_fill", NONE_FILLED),
        refused("Yol boyunca doldur: çoklu noktanın Z'siz noktası doldurulamaz", [14], "nothing_to_fill",
                NONE_FILLED),
        refused("Yol boyunca doldur: tam Z'li ve düzlemdeki nesnenin eksik kotu yok", [15, 16], "nothing_to_fill",
                NONE_MISSING),
        done("Yol boyunca doldur: karışık seçim, dolan yazılır, dolmayan söylenir, öbürleri atlanır",
             [1, 12, 14, 15, 16, 21], changed=[1], skipped=5,
             warnings=[unfilled(12, 1, 2), unfilled(14, 2, 1, points=True)]),
        done("Yol boyunca doldur: yaylı kenarda uzunluk yay boyuncadır", [17], within=1e-9),
        done("Yol boyunca doldur: çok parçalı yolun Z'siz parçası söylenir", [18], warnings=[unfilled(18, 0, 2)]),
        done("Yol boyunca doldur: sıfır boylu kenarın eğimi olmaz, uç bir önceki kenarla uzar", [19]),
        done("Yol boyunca doldur: çok parçalı alanın her halkası kendi yolunda", [23]),
        refused("Yol boyunca doldur: kilitli katmandaki nesne yazılmaz", [20], "layer_locked",
                "“Kilitli katman” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.",
                path="work"),
        refused("Yol boyunca doldur: kot alan nesne yok", [21], "not_a_path",
                "Seçimde kot alan nesne yok; çizgi, çoklu çizgi, alan ya da nokta seçin."),
        {"name": "Yol boyunca doldur: plan yazmaz", "steps": [
            {"op": "plan", "input": work([4]),
             "result": {"status": "completed", "output": "$any", "warnings": []}, "expect": UNCHANGED}]},
        {"name": "Yol boyunca doldur: doldurulan kotlar dosyayla gelir", "steps": [
            {"op": "execute", "input": work([10]),
             "result": {"status": "completed", "output": out([10], filled(10)[1]), "warnings": []},
             "expect": {"fields": {"10": filled(10)[0]}, "dirty": True}},
            {"op": "reopen"},
            {"op": "execute", "input": work([10]),
             "result": {"status": "failed", "error": {"code": "nothing_to_fill", "message": NONE_MISSING,
                                                      "path": "work.ids"}},
             "expect": {"fields": {"10": filled(10)[0]}}}]},
    ]


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.shapes.edit", "commandVersion": 1,
            "title": "Kot ver: yol boyunca doldur",
            "note": "Written by scripts/fixtures/elevation_fill_cases.py from the rules of docs/adr/9407 §6 (decision "
                    "13); do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def main():
    text = json.dumps(build(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        if not FILE.exists() or FILE.read_text(encoding="utf-8") != text:
            print("cad.shapes.edit.fill durumları güncel değil; betiği --check'siz çalıştırın.")
            sys.exit(1)
        print(f"cad.shapes.edit.fill durumları güncel: {len(build()['cases'])} durum.")
        return
    FILE.write_text(text, encoding="utf-8")
    print(f"yazıldı: {FILE.relative_to(ROOT)} ({len(build()['cases'])} durum)")


if __name__ == "__main__":
    main()
