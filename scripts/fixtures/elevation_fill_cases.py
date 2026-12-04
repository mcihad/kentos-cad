"""The shared cases of missing Zs (docs/adr/9407 §6): Kot ver's Yol boyunca doldur (cad.shapes.edit, `elevation`
`{"mode": "fill"}`; decision 13) and the drawing check's `missing_z` finding (cad.drawing.inspect, health; decision
14).

    uv run --no-project --with mpmath python3 scripts/fixtures/elevation_fill_cases.py           # writes the files
    uv run --no-project --with mpmath python3 scripts/fixtures/elevation_fill_cases.py --check   # compares

Writes fixtures/commands/v1/cad.shapes.edit.fill.json and cad.drawing.inspect.missing.json, without KentOS code, on
one drawing. An object with missing Zs (vertices with Zs and vertices without, data written before docs/adr/9407)
has them filled along each of its paths, by the plan length along the path (an arc's along its curve):

- a vertex between two with Zs takes the straight-line value between them; a closed path wraps round its start, and
  a ring with one vertex with a Z takes that Z all round (the vertex is on both sides);
- a vertex past the last one with a Z (before the first) of an open path follows the grade of the nearest edge with
  both Zs and a plan length;
- what no rule reaches is not filled and is said (`elevation_unfilled`): a path without any Z, an open path with one,
  a multi-point's points (they make no path). When nothing could be filled, nothing is written (`nothing_to_fill`).

A spline's points take the same rules along the curve itself (decision 22): from a point to the next is its span's
length in plan along the curve (curve_reference.py, mpmath's quad), not its chord's. A NURBS curve's control points
take them along the path through them, its fit points along the path through theirs when they have a Z (fit points
without any are not missing). A curve no rule reaches is said in a curve's words.

The paths' lengths are whole metres whose shares are halves and quarters, so each value is exact in binary and the
core reaches it whatever the order of its sums; the arc's and the curves' cases are reached within 1e-9 of the
50-digit values.

The drawing check's health group lists each examined object with missing Zs, after its other findings, in the
drawing's order: a warning `missing_z` with the vertices without a Z (a multi-point's points without) in the object's
paths' order. The drawing is made so that no other health finding is there: every straight edge lies on an axis, the
one line's ends meet nothing, the objects lie together (none stray) and there are no blocks.
"""
import json
import sys
from fractions import Fraction
from pathlib import Path

import mpmath
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)
from curve_reference import piece_lengths, spline_pieces  # noqa: E402  # a spline in plan (decision 21)

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
FILE = OUT / "cad.shapes.edit.fill.json"
INSPECT = OUT / "cad.drawing.inspect.missing.json"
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


def spline(i, pts, zs, closed=False):
    return {"kind": "spline", "id": i, "layerId": "yapi", "attrs": {}, "pts": [W(p) for p in pts], "zs": zs,
            "closed": closed}


def nurbs(i, ctrl, knots, zs, fit, fit_zs):
    return {"kind": "nurbs", "id": i, "layerId": "yapi", "attrs": {}, "degree": 2, "ctrl": [W(p) for p in ctrl],
            "knots": knots, "zs": zs, "fit": [W(p) for p in fit], "fitTolerance": 0.01, "fitZs": fit_zs}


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
    # On a hidden layer: the drawing check sees it only with includeHidden.
    path(22, [(0, 200), (2, 200), (4, 200)], [3, None, 5], layer="gizli"),
    area(23, RING_23, [0, None, 4, None], parts=[{"pts": [W(p) for p in PART_23], "zs": [None, 6, None, 10]}]),
    # Round the turn the middle span is 7 % longer than its chord, the others 1 %.
    spline(24, [(0, 210), (3, 210), (3, 211), (0, 211)], [0, None, None, 24]),
    spline(25, [(0, 220), (2, 220), (4, 221), (8, 221)], [1, 3, 5, None]),
    spline(26, [(0, 230), (4, 230), (4, 233), (0, 233)], [None, 2, None, 6], closed=True),
    # The control polygon's sides lie on the axes; the fit points are the curve's at its knots 0, 1, 2 and 3.
    nurbs(27, [(0, 240), (4, 240), (4, 242), (8, 242), (8, 246)], [0, 0, 0, 1, 2, 3, 3, 3], [0, None, 6, None, None],
          [(0, 240), (4, 241), (6, 242), (8, 246)], [0, None, None, 12]),
    spline(28, [(0, 250), (2, 250), (4, 251)], [None, 5, None]),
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


def chord_lengths(pts, closed):
    """Each straight edge's plan length at 50 digits, along an axis or not."""
    n = len(pts)
    return [mpmath.hypot(mpmath.mpf(pts[(i + 1) % n][0] - pts[i][0]), mpmath.mpf(pts[(i + 1) % n][1] - pts[i][1]))
            for i in range(n if closed else n - 1)]


def fill(pts, zs, closed=False, bulges=None):
    """The path's Zs filled by the rules, and how many vertices are left without."""
    return fill_by(zs, edge_lengths(pts, closed, bulges), closed)


def fill_by(zs, lengths, closed):
    """`zs` filled by the rules, lengths[i] the plan length from point i to the next (a closed path's last to its
    first), and how many are left without."""
    n = len(zs)
    # Exact fractions on straight edges along an axis; else 50-digit numbers throughout.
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
    elif e["kind"] == "spline":
        # Along the curve: two points make one span, closed or not.
        lengths = piece_lengths(spline_pieces(e))
        closed = e.get("closed", False) and len(lengths) == len(e["pts"])
        before = sum(1 for z in e["zs"] if z is not None)
        out_, left = fill_by(e["zs"], lengths, closed)
        done = sum(1 for z in out_ if z is not None) - before
        fields = {"kind": "spline", "zs": plain(out_)}
    elif e["kind"] == "nurbs":
        before = sum(1 for z in e["zs"] + e["fitZs"] if z is not None)
        ctrl, rest = fill(xy(e["ctrl"]), e["zs"])
        fit, rest_fit = fill_by(e["fitZs"], chord_lengths(xy(e["fit"]), False), False)
        done = sum(1 for z in ctrl + fit if z is not None) - before
        left = rest + rest_fit
        fields = {"ctrl": xyz_wire.with_zs(e["ctrl"], plain(ctrl)), "fit": xyz_wire.with_zs(e["fit"], plain(fit))}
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
# Sabit writes one Z to every vertex of the object, its real ones too: a path's vertices no rule reaches take theirs
# in Koordinat listesi, vertex by vertex, which every module has; a multi-point's points are parted first.
NONE_FILLED = ("Seçili nesnelerin eksik köşeleri yol boyunca doldurulamıyor: yollarında değer alınacak iki Z'li köşe yok. "
               "Kotlarını Koordinat listesinde yazın ya da nesneye tek kot uygunsa Sabit ile verin; çoklu noktayı önce "
               "Patlat ile ayırın.")


# A curve's points are in no list: Sabit, when one Z suits it.
CURVES_NONE_FILLED = ("Seçili eğrilerin eksik kotları doldurulamıyor: eğrilerinde değer alınacak iki Z'li nokta yok. "
                      "Eğriye tek kot uygunsa Sabit ile verin.")


def unfilled(i, at, n, points=False, curve=False):
    what, why, repair = ("noktası", "noktalar bir yol oluşturmaz",
                         "çoklu noktayı Patlat ile ayırıp Z'siz noktalara kotu Sabit ile verin") if points else (
        "noktası", "eğrisinde değer alınacak iki Z'li nokta yok", "eğriye tek kot uygunsa Sabit ile verin") if curve else (
        "köşesi", "yolunda değer alınacak iki Z'li köşe yok",
        "kotunu Koordinat listesinde yazın ya da nesneye tek kot uygunsa Sabit ile verin")
    return {"code": "elevation_unfilled", "path": f"work.ids[{at}]",
            "message": f"“{U(i)}” nesnesinin {n} {what} doldurulamadı: {why}; {repair}."}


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
        done("Yol boyunca doldur: spline'ın noktaları eğri boyunca, kirişleri boyunca değil", [24], within=1e-9),
        done("Yol boyunca doldur: spline'ın ucu son Z'li aralığının eğri boyunca eğimiyle uzar", [25], within=1e-9),
        done("Yol boyunca doldur: kapalı spline'da boşluk başı aşar", [26], within=1e-9),
        done("Yol boyunca doldur: NURBS'in denetim noktaları denetim çokgeni boyunca, geçiş noktaları içlerinden geçen "
             "yol boyunca", [27], within=1e-9),
        refused("Yol boyunca doldur: tek Z'li eğri doldurulamaz, hiçbir şey yazılmaz", [28], "nothing_to_fill",
                CURVES_NONE_FILLED),
        done("Yol boyunca doldur: yol ve eğri birlikte dolar, tek Z'li eğrinin noktaları söylenir", [1, 24, 28],
             changed=[1, 24], skipped=1, warnings=[unfilled(28, 2, 2, curve=True)], within=1e-9),
        refused("Yol boyunca doldur: kilitli katmandaki nesne yazılmaz", [20], "layer_locked",
                "“Kilitli katman” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.",
                path="work"),
        # A text takes a Z at its plane (docs/adr/9407 decision 20): one Z, never missing.
        refused("Yol boyunca doldur: yazının düzleminde eksik kot olmaz", [21], "nothing_to_fill", NONE_MISSING),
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


# ── The drawing check: missing Zs ─────────────────────────────────────────────────────────────────────────────────

HIDDEN = {layer["id"] for layer in SETUP["layers"] if not layer["visible"]}
REPAIR = ("Kot ver › Yol boyunca doldur ile doldurun; doldurulamayan köşenin kotunu Koordinat listesinde yazın ya da "
          "nesneye tek kot uygunsa Sabit ile verin.")
CURVE_REPAIR = ("Kot ver › Yol boyunca doldur ile eğri boyunca doldurun; doldurulamayan nokta kalırsa eğriye tek kot "
                "uygunsa Sabit ile verin.")
POINTS_REPAIR = "Noktalar yol oluşturmaz: çoklu noktayı Patlat ile ayırıp Z'siz noktalara kotu Kot ver › Sabit ile verin."


def vertices(e):
    """Object e's vertices with their Zs in its paths' order: a point, then its other points; a line's two ends; a
    path, then its parts; an area's ring, its holes, then each other part's ring and holes."""
    def run(r):
        return list(zip(r["pts"], r.get("zs") or [None] * len(r["pts"])))

    kind = e["kind"]
    if kind == "spline":
        return run(e)
    if kind == "nurbs":
        # Fit points only when they have a Z (decision 20).
        fit = list(zip(e["fit"], e["fitZs"])) if any(z is not None for z in e.get("fitZs") or []) else []
        return list(zip(e["ctrl"], e["zs"])) + fit
    if kind == "point":
        return [(e["p"], e.get("z"))] + [(p["p"], p.get("z")) for p in e.get("parts", [])]
    if kind == "line":
        return [(e["a"], e.get("za")), (e["b"], e.get("zb"))]
    if kind == "polyline":
        return run(e) + [v for p in e.get("parts", []) for v in run(p)]
    if kind == "polygon":
        out = run(e) + [v for h in e.get("holes", []) for v in run(h)]
        for p in e.get("parts", []):
            out += run(p) + [v for h in p.get("holes", []) for v in run(h)]
        return out
    return []


def missing(e):
    """Object e's `missing_z` finding: none when all its vertices have Zs or none has."""
    vs = vertices(e)
    without = [p for p, z in vs if z is None]
    if not without or len(without) == len(vs):
        return None
    n = len(without)
    if e["kind"] == "point":
        words, repair = f"Çoklu noktanın {n} noktasının kotu eksik: Z'li ve Z'siz nokta bir arada.", POINTS_REPAIR
    elif e["kind"] in ("spline", "nurbs"):
        words, repair = f"Eğrinin {n} noktasının kotu eksik: Z'li ve Z'siz nokta bir arada.", CURVE_REPAIR
    else:
        words, repair = f"Nesnenin {n} köşesinin kotu eksik: Z'li ve Z'siz köşe bir arada.", REPAIR
    return {"group": "health", "severity": "warning", "code": "missing_z", "uids": [U(e["id"])], "points": without,
            "message": words, "repair": repair}


def quiet():
    """The drawing holds no other health finding: one line, every straight edge on an axis, the objects together."""
    assert [e["id"] for e in ENTITIES if e["kind"] == "line"] == [13]
    # A curve has no straight edge and no centre the check reads.
    for e in ENTITIES:
        rings = [e] + e.get("holes", []) + e.get("parts", []) if e["kind"] in ("polyline", "polygon") else []
        for r in rings:
            pts = [(p["x"], p["y"]) for p in r["pts"]]
            closed = e["kind"] == "polygon" or (r is e and e.get("closed", False))
            bulges = r.get("bulges") or []
            for i in range(len(pts) if closed else len(pts) - 1):
                (ax, ay), (bx, by) = pts[i], pts[(i + 1) % len(pts)]
                assert (i < len(bulges) and bulges[i]) or ax == bx or ay == by, (e["id"], i)
    assert "blocks" not in SETUP


def looked_at(scope=None, hidden=False):
    """The objects the check examines: the drawing's or the scope's, a hidden layer's only when asked."""
    return [e for e in ENTITIES if (scope is None or e["id"] in scope) and (hidden or e["layerId"] not in HIDDEN)]


def inspect(scope=None, hidden=False, limit=None, checks=("health",)):
    i = {"checks": list(checks)}
    if scope is not None:
        i["uids"] = [U(s) for s in scope]
    if hidden:
        i["includeHidden"] = True
    if limit is not None:
        i["limit"] = limit
    return i


TRUNCATED = {"code": "inspection_truncated",
             "message": "Denetim sınırına ulaşıldı; sonuç kısmi. Kapsamı daraltıp yeniden denetleyin.", "path": "uids"}


def answer(findings, examined, truncated=False):
    return {"status": "completed", "output": {"findings": findings, "hatches": [], "unsupported": [],
                                               "examined": examined, "comparisons": "$any", "truncated": truncated,
                                               "revision": "$current"}, "warnings": [TRUNCATED] if truncated else []}


def checked(scope=None, hidden=False, limit=None):
    objects = looked_at(scope, hidden)
    found = [f for f in map(missing, objects) if f]
    if limit is not None and len(found) > limit:
        return answer(found[:limit], len(objects), truncated=True)
    return answer(found, len(objects))


QUIET = {"revision": "same", "canUndo": False}


def inspect_cases():
    quiet()
    out_ = []

    def case(name, scope=None, hidden=False, limit=None, op="execute"):
        out_.append({"name": name, "steps": [{"op": op, "input": inspect(scope, hidden, limit),
                                               "result": checked(scope, hidden, limit), "expect": QUIET}]})

    def after_fill(name, i, warnings=()):
        fields, n, _ = filled(i)
        found = missing({**BY_ID[i], **fields})
        out_.append({"name": name, "steps": [
            {"op": "execute", "command": "cad.shapes.edit", "input": work([i]),
             "result": {"status": "completed", "output": out([i], n), "warnings": list(warnings)},
             "expect": {"dirty": True}},
            {"op": "execute", "input": inspect([i]), "result": answer([found] if found else [], 1),
             "expect": {"revision": "same"}}]})

    case("Eksik kot: bütün çizimde, nesne sırasıyla; gizli katmandaki yok")
    case("Eksik kot: gizli katmanlar dahil", hidden=True)
    case("Eksik kot: plan aynı cevabı yazmadan verir", op="plan")
    case("Eksik kot: ilk iki bulgu, sonuç kısmi", limit=2)
    out_.append({"name": "Eksik kot: sağlık istenmezse bulgu yok", "steps": [
        {"op": "execute", "input": inspect(checks=("hatches",)), "result": answer([], len(looked_at())),
         "expect": QUIET}]})
    case("Eksik kot: açık yolun ara köşesi", [1])
    case("Eksik kot: bir boşlukta birkaç köşe", [3])
    case("Eksik kot: açık yolun iki ucu", [6])
    case("Eksik kot: kapalı yol", [8])
    case("Eksik kot: tek Z'li halka", [9])
    case("Eksik kot: delikli alan, halka ve delik sırasıyla", [10])
    case("Eksik kot: Z'siz delik", [11])
    case("Eksik kot: tek Z'li açık yol da eksik kotludur", [12])
    case("Eksik kot: tek ucu Z'li çizgi", [13])
    case("Eksik kot: çoklu noktanın Z'siz noktası", [14])
    case("Eksik kot: tam Z'li, düzlemdeki nesne ve yazı eksik kotlu değil", [15, 16, 21])
    case("Eksik kot: yaylı yol", [17])
    case("Eksik kot: çok parçalı yolun Z'siz parçası", [18])
    case("Eksik kot: kilitli katmandaki nesne de bildirilir", [20])
    case("Eksik kot: çok parçalı alan", [23])
    case("Eksik kot: gizli katmandaki nesne istenmeden denetlenmez", [22])
    case("Eksik kot: gizli katmandaki nesne includeHidden ile bulunur", [22], hidden=True)
    case("Eksik kot: spline'ın noktaları", [24])
    case("Eksik kot: NURBS'in denetim noktaları, Z'li geçiş noktaları da", [27])
    after_fill("Eksik kot: eğri boyunca doldurulan spline'ın bulgusu kalkar", 24)
    after_fill("Eksik kot: yol boyunca doldurulan nesnenin bulgusu kalkar", 10)
    after_fill("Eksik kot: kısmen doldurulan nesnede doldurulamayan köşeler kalır", 11,
               warnings=[unfilled(11, 0, 4)])
    return out_


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.shapes.edit", "commandVersion": 1,
            "title": "Kot ver: yol boyunca doldur",
            "note": "Written by scripts/fixtures/elevation_fill_cases.py from the rules of docs/adr/9407 §6 (decision "
                    "13); do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def build_inspect():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.drawing.inspect", "commandVersion": 1,
            "title": "Çizim denetimi: eksik kot",
            "note": "Written by scripts/fixtures/elevation_fill_cases.py from the rules of docs/adr/9407 §6 (decision "
                    "14); do not edit by hand.",
            "setup": SETUP, "cases": inspect_cases()}


def main():
    check = "--check" in sys.argv
    for path, doc in ((FILE, build()), (INSPECT, build_inspect())):
        text = json.dumps(xyz_wire.wire(doc), ensure_ascii=False, indent=2) + "\n"
        name = path.name.removesuffix(".json")
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"{name} durumları güncel değil; betiği --check'siz çalıştırın.")
                sys.exit(1)
            print(f"{name} durumları güncel: {len(doc['cases'])} durum.")
            continue
        path.write_text(text, encoding="utf-8")
        print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")


if __name__ == "__main__":
    main()
