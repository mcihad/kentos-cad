"""Kır's pieces of a NURBS curve with Zs: shared cases of cad.entities.break (docs/adr/9407 decision 23).

    uv run --no-project --with mpmath python3 scripts/fixtures/break_z_cases.py           # writes the file
    uv run --no-project --with mpmath python3 scripts/fixtures/break_z_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.entities.break.z.json. The rule, computed here without KentOS code, with mpmath at 40
digits:

- Kır cuts a NURBS curve where it is clicked (at the parameter of the point on it nearest the click; the clicks here
  are points of the curve) by inserting that knot until it is the curve's own ends: each piece is the same curve,
  its own control points and knots (docs/adr/0259 §2). Knots are inserted one at a time by Boehm's rule (The NURBS
  Book, eq. 5.15) in homogeneous coordinates (w·x, w·y, w·z, w), so a control point's Z is made as its place is.
- A new control point made from one without a Z has none: each point carries the set of the curve's control points it
  is made from, and has a Z when all of them have one (§6: no Z is made up). A piece none of whose control points has
  a Z is written without a Z list (an object holds none without a Z in it, docs/adr/0142).
- Two clicks take away the part between them: the pieces before the first and after the second. A closed curve
  clicked once opens there: the part from the click to its end and the part from its start to the click, joined where
  it closed (the second part's knots moved on by the domain's length, its weights scaled to meet the first's; the
  point they meet at keeps the first's Z).
- The first piece keeps the object (`changed`), a second is a new object (`created`). Nothing is lost, so Kır says
  nothing (`elevation_lost` was its word while the pieces were in plan).

The curves are at TM coordinates (EPSG:5254, Y east 486 500 m, X north 4 412 300 m) at about 1043 m. The core finds
the clicked parameter by Newton's steps and inserts knots at TM coordinates, whose last bit is 10⁻⁹ m: the cases
compare within 10⁻⁶ (metres, parameters and weights).
"""
import copy
import json
import sys
from pathlib import Path

import mpmath

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from curve_reference import basis  # noqa: E402

mpmath.mp.dps = 40

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.entities.break.z.json"
STYLE = {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}
U = lambda i: f"$uidOf:{i}"  # noqa: E731
E, N = 486_500, 4_412_300
Z = mpmath.mpf("1043.25")
WITHIN = 1e-6


def num(v):
    v = float(v)
    return int(v) if v.is_integer() else v


XY = object()


def p(x, y, z=XY):
    """A point; `z` None writes `z: null` (a point of a Z list without one), left out writes none (an XY list's)."""
    out = {"x": num(x), "y": num(y)}
    if z is not XY:
        out["z"] = None if z is None else num(z)
    return out


def listed(xys, zs):
    """Points as a list holds them: a Z list (some point with a Z) writes each point's `z`, an XY list none."""
    if all(z is None for z in zs):
        return [p(x, y) for x, y in xys]
    return [p(x, y, z) for (x, y), z in zip(xys, zs)]


def node(i, name):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": dict(STYLE), "children": []}


def base(i):
    return {"id": i, "layerId": "cizim", "attrs": {}}


# A rational cubic: rising to a crest, falling past its start's level; one inner knot.
PLAN = [(0, 0), (10, 30), (30, 30), (40, 0), (60, -20)]
ZS = [Z, Z + mpmath.mpf("6.5"), Z - mpmath.mpf("2.25"), Z + 4, Z + mpmath.mpf("1.5")]
WEIGHTS = [1, 2, 0.5, 1, 1.5]
KNOTS = [0, 0, 0, 0, 0.5, 1, 1, 1, 1]


def cubic(i, dy, zs, plan=PLAN, closed=False):
    return {"kind": "nurbs", **base(i), "degree": 3,
            "ctrl": listed([(E + x, N + dy + y) for x, y in plan], zs),
            "knots": KNOTS, "weights": WEIGHTS, **({"closed": True} if closed else {})}


def quadratic(i, dy, zs):
    """A quadratic without weights over four control points, one inner knot."""
    plan = [(0, 0), (10, 20), (25, -5), (40, 10)]
    return {"kind": "nurbs", **base(i), "degree": 2,
            "ctrl": listed([(E + x, N + dy + y) for x, y in plan], zs),
            "knots": [0, 0, 0, 0.5, 1, 1, 1]}


ENTITIES = [
    cubic(1, 0, ZS),
    # Its last control point without a Z: past the inner knot the curve has none.
    cubic(2, 100, ZS[:4] + [None]),
    # In plan.
    cubic(3, 200, [None] * 5),
    # Closed: its last control point at its first, with its Z.
    cubic(4, 300, ZS[:4] + [ZS[0]], plan=PLAN[:4] + [PLAN[0]], closed=True),
    # Its first control point without a Z: before the inner knot the curve has none.
    cubic(5, 400, [None] + ZS[1:]),
    # Its middle control point without a Z: it weighs on the whole curve but its ends.
    cubic(6, 500, ZS[:2] + [None] + ZS[3:]),
    # Every control point at one Z.
    cubic(7, 600, [Z] * 5),
    # A quadratic without weights, its Z rising.
    quadratic(8, 700, [Z, Z + 2, Z + mpmath.mpf("3.5"), Z + 1]),
]
IDS = [e["id"] for e in ENTITIES]
NEXT = 9
BY_ID = {e["id"]: e for e in ENTITIES}


def setup():
    return {
        "format": "kentos.document", "version": 1, "name": "Kır: kot",
        "settings": {"srid": 5254, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                     "plotScale": 500, "workspace": "cad"},
        "origin": p(E, N),
        "layers": [node("cizim", "Çizim")],
        "activeLayer": "cizim",
        "entities": copy.deepcopy(ENTITIES),
        "styles": {"items": [], "categories": []},
    }


def curve(e):
    """The curve in homogeneous coordinates: each control point (w·x, w·y, w·z, w), the set of the control points it
    is made from, and the curve's Zs (none for a control point without one)."""
    pts = []
    for i, (q, w) in enumerate(zip(e["ctrl"], e.get("weights", [1] * len(e["ctrl"])))):
        w = mpmath.mpf(w)
        z = q.get("z")
        pts.append({"hw": [w * mpmath.mpf(q["x"]), w * mpmath.mpf(q["y"]), w * mpmath.mpf(z or 0), w],
                    "from": frozenset([i])})
    return {"p": e["degree"], "U": [mpmath.mpf(k) for k in e["knots"]], "P": pts,
            "zs": [q.get("z") for q in e["ctrl"]], "rational": "weights" in e}


def at(c, u):
    """The curve's place at u inside its domain: Σ Nᵢ·wᵢ·Pᵢ / Σ Nᵢ·wᵢ (Cox–de Boor)."""
    n = [basis(c["U"], i, c["p"], u) for i in range(len(c["P"]))]
    den = sum(b * q["hw"][3] for b, q in zip(n, c["P"]))
    return [sum(b * q["hw"][k] for b, q in zip(n, c["P"])) / den for k in (0, 1)]


def insert_once(c, u):
    """Boehm's rule: u inserted once into the span holding it; the new points between the span's, each a share α of
    one and 1 − α of the one before (in homogeneous coordinates), made from both."""
    pp, knots, pts = c["p"], c["U"], c["P"]
    k = max(i for i in range(pp, len(pts)) if knots[i] <= u)
    out = []
    for i in range(len(pts) + 1):
        if i <= k - pp:
            out.append(pts[i])
        elif i > k:
            out.append(pts[i - 1])
        else:
            a = (u - knots[i]) / (knots[i + pp] - knots[i])
            hw = [a * x + (1 - a) * y for x, y in zip(pts[i]["hw"], pts[i - 1]["hw"])]
            made = (pts[i]["from"] if a != 0 else frozenset()) | (pts[i - 1]["from"] if a != 1 else frozenset())
            out.append({"hw": hw, "from": made})
    return {**c, "U": knots[:k + 1] + [u] + knots[k + 1:], "P": out}


def split(c, u):
    """The curve cut at u: u inserted until it is there `degree` times, the part before it and the part after."""
    pp = c["p"]
    while sum(1 for k in c["U"] if k == u) < pp:
        c = insert_once(c, u)
    first = c["U"].index(u)
    left = {**c, "U": c["U"][:first + pp] + [u]}
    left["P"] = c["P"][:len(left["U"]) - pp - 1]
    right = {**c, "U": [u] + c["U"][first:]}
    right["P"] = c["P"][len(c["P"]) - (len(right["U"]) - pp - 1):]
    return left, right


def sub(c, a, b):
    lo, hi = c["U"][c["p"]], c["U"][len(c["P"])]
    if a > lo:
        c = split(c, a)[1]
    if b < hi:
        c = split(c, b)[0]
    return c


def join(a, b):
    """Two clamped curves where the first ends where the second starts, as one: the second's knots moved on to the
    first's end, its weights scaled to meet the first's; the point they meet at is the first's."""
    pp = a["p"]
    shift = a["U"][-1] - b["U"][0]
    scale = a["P"][-1]["hw"][3] / b["P"][0]["hw"][3]
    return {**a, "U": a["U"][:-1] + [k + shift for k in b["U"][pp + 1:]],
            "P": a["P"] + [{"hw": [v * scale for v in q["hw"]], "from": q["from"]} for q in b["P"][1:]]}


def written(c):
    """A piece as the object holds it: its control points (a Z where every point it is made from has one; a list none
    of whose points has one is no Z list, docs/adr/0142), knots and weights."""
    xys, zs = [], []
    for q in c["P"]:
        x, y, wz, w = q["hw"]
        xys.append((x / w, y / w))
        zs.append(wz / w if all(c["zs"][j] is not None for j in q["from"]) else None)
    ctrl = listed(xys, zs)
    weights = [num(q["hw"][3]) for q in c["P"]] if c["rational"] else None
    return {"ctrl": ctrl, "knots": [num(k) for k in c["U"]], "weights": weights}


def click(i, u):
    """The point of curve `i` at u, as a click gives it."""
    x, y = at(curve(BY_ID[i]), mpmath.mpf(u))
    return p(x, y)


def case(name, uid, first, pieces, second=None, undo=False):
    inp = {"uid": U(uid), "first": click(uid, first)}
    if second is not None:
        inp["second"] = click(uid, second)
    made = list(range(NEXT, NEXT + len(pieces) - 1))
    fields = {str(n): written(c) for n, c in zip([uid] + made, pieces)}
    steps = [{"op": "execute", "input": inp, "within": WITHIN,
              "result": {"status": "completed", "warnings": [],
                         "output": {"changed": [U(uid)], "created": [U(n) for n in made], "removed": [],
                                    "revision": "$current"}},
              "expect": {"ids": IDS + made, "fields": fields, "revision": "changed", "canUndo": True}}]
    if undo:
        steps.append({"op": "undo", "returns": "Kır",
                      "expect": {"ids": IDS, "entities": {str(uid): BY_ID[uid]}, "canUndo": False}})
    return {"name": name, "steps": steps}


def around(c, a, b):
    """The curve from a to b, past its end round to its start when b < a (a closed curve)."""
    if a < b:
        return sub(c, a, b)
    return join(sub(c, a, c["U"][len(c["P"])]), sub(c, c["U"][c["p"]], b))


def cases():
    m = mpmath.mpf
    c = {i: curve(BY_ID[i]) for i in IDS}

    def one(i, u, name, undo=False):
        """Kır at one point: the parts before and after it."""
        return case(name, i, u, split(c[i], m(u)), undo=undo)

    def two(i, u1, u2, name):
        """Kır between two points of an open curve: the parts before the first along it and after the second."""
        a, b = sorted([m(u1), m(u2)])
        return case(name, i, u1, [sub(c[i], 0, a), sub(c[i], b, 1)], second=u2)

    def opened(i, u1, u2, name):
        """Kır on a closed curve: opened at one point, or the part from the first point on to the second taken
        away."""
        frm, to = (m(u1), m(u1)) if u2 is None else (m(u2), m(u1))
        return case(name, i, u1, [around(c[i], frm, to)], second=u2)

    return [
        one(1, "0.3", "Kotlu eğri bir noktadan iki parçaya: parçalar aynı uzay eğrisi, denetim noktaları Z'li; geri "
            "alınır", undo=True),
        one(1, "0.5", "Kotlu eğri iç düğümünden kırılır: düğüm üç kereye çıkar"),
        one(1, "0.71", "Kotlu eğri iç düğümden sonra kırılır"),
        one(1, "0.05", "Kotlu eğri başına yakın kırılır: kısa ilk parça"),
        one(1, "0.95", "Kotlu eğri sonuna yakın kırılır: kısa son parça"),
        two(1, "0.2", "0.7", "Kotlu eğrinin iki nokta arası gider: baştan ilk noktaya ve ikinciden sona iki parça"),
        two(1, "0.7", "0.2", "Noktalar ters sırayla verilse de aynı iki parça"),
        two(1, "0.1", "0.4", "İki nokta iç düğümden önce: ikinci parça düğümü taşır"),
        two(1, "0.45", "0.55", "İki nokta iç düğümün iki yanında: düğüm gider"),
        one(2, "0.3", "Son denetim noktası Z'siz eğri iç düğümden önce kırılır: ilk parçanın bütün Z'leri var, "
            "ikincide yalnız Z'siz nokta Z'siz"),
        one(2, "0.7", "Son denetim noktası Z'siz eğri iç düğümden sonra kırılır: iki parçada da Z'siz noktanın payı "
            "olanlar Z'siz"),
        two(2, "0.2", "0.7", "Son denetim noktası Z'siz eğrinin iki nokta arası gider"),
        one(5, "0.3", "İlk denetim noktası Z'siz eğri iç düğümden önce kırılır: Z'siz noktanın payı olanlar Z'siz"),
        one(5, "0.7", "İlk denetim noktası Z'siz eğri iç düğümden sonra kırılır: ikinci parçanın bütün Z'leri var"),
        one(6, "0.3", "Orta denetim noktası Z'siz eğri kırılır: yalnız uçlar Z'li"),
        one(6, "0.7", "Orta denetim noktası Z'siz eğri iç düğümden sonra kırılır"),
        one(3, "0.3", "Plandaki eğrinin parçaları planda"),
        two(3, "0.2", "0.7", "Plandaki eğrinin iki nokta arası gider: parçalar planda"),
        one(7, "0.3", "Tek kotlu eğrinin parçaları o kotta"),
        one(8, "0.25", "Ağırlıksız ikinci derece kotlu eğri kırılır: parçalar ağırlıksız"),
        one(8, "0.6", "Ağırlıksız ikinci derece kotlu eğri iç düğümden sonra kırılır"),
        opened(4, "0.3", None, "Kapalı kotlu eğri bir noktadan açılır: noktadan sona ve baştan noktaya iki yarı "
               "birleşir, birleşme noktası ilk yarının sonundaki Z'de"),
        opened(4, "0.8", None, "Kapalı kotlu eğri iç düğümden sonra açılır"),
        opened(4, "0.3", "0.8", "Kapalı kotlu eğrinin ilk noktadan ikinciye kısmı gider: kalan ikinciden başı aşıp "
               "birinciye"),
        opened(4, "0.8", "0.3", "Kapalı kotlu eğride noktalar ters sırada: kalan ikinciden birinciye, baştan geçmeden"),
    ]


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.entities.break", "commandVersion": 1,
            "title": "Kır: NURBS eğrisinin parçaları Z'lerini taşır",
            "note": "ADR 9407 karar 23. Bağımsız başvuru: scripts/fixtures/break_z_cases.py (mpmath ile, Boehm'in "
                    "düğüm eklemesi).",
            "setup": setup(), "cases": cases()}


def main():
    check = "--check" in sys.argv[1:]
    data = build()
    text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
    if check:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT} eski: betiği --check'siz çalıştırın", file=sys.stderr)
            return 1
        print(f"{OUT} tutarlı: {len(data['cases'])} durum")
        return 0
    OUT.write_text(text)
    print(f"yazıldı: {OUT} ({len(data['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
