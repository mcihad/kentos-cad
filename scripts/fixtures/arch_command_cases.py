#!/usr/bin/env python3
"""The grid, column, stair and ramp commands' shared cases (docs/adr/0343 §3, §4), from the ADR's rules, without KentOS
code.

Writes fixtures/commands/v1/cad.{grids,columns,stairs,ramps}.create.json and cad.arch.edit.json; `--check` compares and
writes nothing. The grids are straight and along the axes, so their crossings are exact; a stair's risers and a ramp's
run are the drawing reference's (`arch_cases.py`). The rules, as the ADR gives them:

- `cad.grids.create`: no grid (`no_objects`); each grid in order: its points' and bulges' numbers, its fields
  (`invalid_grid`: two points, apart, two finite bulges, a label, a bubble from 0 to 100 mm), its level; then the series:
  its ends, its spacings (finite, above 0), its first grid's length, its level, each grid `spacings` further to its side;
  a label not given is the one after the grid before it in the call, else after the drawing's last grid (by slot),
  else A (letters skip I and O, Z → AA; numbers one more; trailing digits one more); then the line weight, the
  revision, the layer;
- `cad.columns.create`: no column; each in order: its centre's and sizes' numbers, a place (a centre or grids), its
  fields (`invalid_column`), its grids (each an id, there, a grid: `invalid_uid`, `entity_not_found`, `not_a_grid`;
  crossing: `grids_parallel`; the crossing nearest its centre), its level; then the crossings: every pair of the grids
  given in their order, where both run; a column with grids has its place from their labels (a lettered one first);
  untagged columns take `tagStart` and on;
- `cad.stairs.create`, `cad.ramps.create`: their numbers, fields (`invalid_stair`, `invalid_ramp`), level; how they
  fit are warnings after the layer's: the drawing reference's checks and, a level with a height, `stair_rise_level`;
  a stair drawn from its height (docs/adr/0704 §1): riserHeight with height, maxRiser without it, a height or
  maxRiser not above 0 or above 100, more than 400 risers refused (`invalid_stair`); its risers given or
  ⌈height / maxRiser − 10⁻⁹⌉ (maxRiser 0.175 unless given), each height / risers; a cut height with a cut refused,
  else its cut ⌊cutHeight / riser + 10⁻⁹⌋ within 1 and the risers; fitted, its last point along its last segment to
  its last riser of a line long enough for all (the drawing reference's `fit_end`, exact), refused when that riser is
  not past the last turn; given risers over a given maxRiser `stair_riser_high`; railings left, right or both kept
  (docs/adr/0705 §2); a ramp fitted (ADR 0705 §1): without a slope or with no rise refused, else its last point along
  its last segment so that its sloped length (overlapping landings once) is its rise over its slope (the drawing
  reference's `ramp_fit`, exact), refused when that length is used up before its last landing ends;
- `cad.arch.edit`: the ids, these kinds only, the operation's fields (each for its kinds: `field_not_for_kind`), their
  numbers, each object's fields again; Numarala one kind of grids or columns; Akslara bağla and Bağı kopar columns only;
  the revision; a locked layer refusing all;
- a stair's rise bound to its level's height (docs/adr/0724 §1): `heightFromLevel` true draws it as that height given
  would (not with `height`; its level given, the project's, with a height); kept as `heightFromLevel` with its riser
  height the level's height over its risers, again whenever that height or its risers change; a riser height of its
  own, or false, frees it (its risers staying); a bound stair keeps its level; a curved stair's centre post `post`
  (§3): on a curved stair only, its diameter above 0, its radius under the stair's inner radius;
- the document keeps a column with grids at their crossing after every step, its place from their labels; a grid gone
  breaks it (`gridGone`) where it stands;
- a curved grid system (docs/adr/0725 §1): radial grids from its centre, the first at its angle, the next its turns
  round (each not 0, one way, together under a whole turn), from its first arc less the extension (never past the
  centre) to its last arc and it; arcs round the centre, its radius and its rings out, each reaching the extension
  along itself past the outermost radial grids but never more than a quarter of the turn left; labels 1… and A…; a
  column at every crossing arc by arc, its width along its radial grid; its crossings found as the follower finds
  them (an arc a whole circle, the crossing nearest the column), so its numbers are floats, compared within 10⁻⁹;
- a gapped grid's `ends` (§5): above 0, at most 1000 mm; a column's anchor (§2) and an L column's legs (§3): the
  legs an L's only, each above 0 and thinner than its side; a shape other than L drops them; a mirror flips a
  rectangle's anchor across its depth, an L comes round a quarter turn less with its width and depth and its legs
  swapped and its anchor's halves swapped.
"""

import argparse
import copy
import json
import math
import sys
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import arch_cases as ac  # noqa: E402  (the stair's risers, the ramp's run)
import roof_cases as roof_core  # noqa: E402  (a roof's faces, exact: docs/adr/8044 §2)
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
GRIDS, COLUMNS, STAIRS, RAMPS, EDIT = "cad.grids.create", "cad.columns.create", "cad.stairs.create", "cad.ramps.create", "cad.arch.edit"
BEAMS = "cad.beams.create"
ROOFS = "cad.roofs.create"
RAILINGS = "cad.railings.create"
MASSES = "cad.masses.create"


def refusal(code, message, path, status="failed"):
    return {"status": status, "error": {"code": code, "message": message, "path": path}}


def P(x, y):
    return {"x": float(x), "y": float(y)}


def num(x):
    """A number as Rust's `{}` writes an f64."""
    x = float(x)
    if x.is_integer() and abs(x) < 1e16:
        return str(int(x))
    return repr(x)


def fixed(v, d):
    t = f"{abs(v):.{d}f}"
    return ("-" + t) if v < 0 and float(t) != 0 else t


def layer(id, name, kind="layer", visible=True, locked=False, children=None):
    return {"id": id, "name": name, "type": kind, "visible": visible, "locked": locked, "expanded": True,
            "style": {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}, "children": children or []}


def uid_of(i):
    return f"$uidOf:{i}"


MISSING = "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f"
LEVELS = [{"id": "zemin", "name": "Zemin kat", "elevation": 0.0, "height": 3.06},
          {"id": "kat-1", "name": "1. kat", "elevation": 3.06}]
LAYERS = {"aks": "Aks", "kolon": "Kolon", "merdiven": "Merdiven", "cizim": "Çizim", "kilitli": "Kilitli katman",
          "gizli": "Gizli katman", "sinir": "Sınır"}

# The drawing: kind, layer and own fields of each object.
SEED = {
    1: ("grid", "aks", {"pts": [P(0, -2), P(0, 12)], "name": "A"}),
    2: ("grid", "aks", {"pts": [P(6, -2), P(6, 12)], "name": "B"}),
    3: ("grid", "aks", {"pts": [P(-2, 0), P(14, 0)], "name": "1"}),
    4: ("grid", "aks", {"pts": [P(-2, 5), P(14, 5)], "name": "2"}),
    5: ("grid", "kilitli", {"pts": [P(30, 0), P(30, 5)], "name": "K"}),
    6: ("line", "cizim", {"a": P(0, 20), "b": P(5, 20)}),
    7: ("grid", "aks", {"pts": [P(12, -2), P(12, 12)], "name": "C"}),
    8: ("stair", "merdiven", {"pts": [P(20, 0), P(23.75, 0)], "width": 1.2, "risers": 16, "riserHeight": 0.175, "tread": 0.25}),
    9: ("ramp", "merdiven", {"pts": [P(20, 5), P(30, 5)], "width": 1.5, "rise": 0.5, "slope": 5.0}),
}
IDS = sorted(SEED)
NEW = max(IDS) + 1
SETUP = {
    "format": "kentos.document", "version": 1, "name": "Taşıyıcılar",
    "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg", "plotScale": 50,
                 "workspace": "cad", "arch": {"levels": LEVELS}},
    "origin": {"x": 0, "y": 0},
    "layers": [layer("aks", "Aks"), layer("kolon", "Kolon"), layer("merdiven", "Merdiven"), layer("cizim", "Çizim"),
               layer("kilitli", "Kilitli katman", locked=True), layer("gizli", "Gizli katman", visible=False),
               layer("pafta", "Pafta", kind="group", children=[layer("sinir", "Sınır")])],
    "activeLayer": "aks",
    "styles": {"items": [], "categories": []},
    "entities": [{"kind": k, "id": i, "layerId": ly, "attrs": {}, **f} for i, (k, ly, f) in sorted(SEED.items())],
}

# ── Labels ─────────────────────────────────────────────────────────────────────────────────────────────────────────

LETTERS = "ABCDEFGHJKLMNPQRSTUVWXYZ"


def next_label(t):
    t = t.strip()
    if t and t.isascii() and t.isdigit():
        return str(int(t) + 1)
    if t and all("A" <= ch <= "Z" for ch in t):
        digits = [LETTERS.index(ch) if ch in LETTERS else max(sum(1 for l in LETTERS if l < ch) - 1, 0) for ch in t]
        i = len(digits)
        while True:
            if i == 0:
                digits.insert(0, 0)
                break
            i -= 1
            if digits[i] + 1 < len(LETTERS):
                digits[i] += 1
                break
            digits[i] = 0
        return "".join(LETTERS[d] for d in digits)
    k = len(t)
    while k > 0 and t[k - 1].isdigit():
        k -= 1
    if k < len(t):
        tail = t[k:]
        return t[:k] + str(int(tail) + 1).zfill(len(tail))
    return t


def place_of(a, b):
    lettered = lambda s: s[:1].isalpha()
    return f"{b}-{a}" if not lettered(a) and lettered(b) else f"{a}-{b}"

# ── The drawing as the steps leave it ──────────────────────────────────────────────────────────────────────────


class Drawing:
    def __init__(self):
        self.objs = {i: (k, ly, copy.deepcopy(f)) for i, (k, ly, f) in SEED.items()}
        self.next = NEW

    def ids(self):
        return sorted(self.objs)

    def grids(self):
        return [(i, f) for i, (k, _, f) in sorted(self.objs.items()) if k == "grid"]

    def grid_by_uid(self, u):
        if not u.startswith("$uidOf:"):
            return None
        i = int(u[len("$uidOf:"):])
        o = self.objs.get(i)
        return o[2] if o and o[0] == "grid" else None

    def follow(self):
        """The document's follower (ADR 0343 §3): every column with grids at their crossing; returns those changed."""
        changed = []
        for i, (k, ly, f) in sorted(self.objs.items()):
            if k != "column" or not (f.get("grids") or f.get("place") or f.get("broken")):
                continue
            g = copy.deepcopy(f)
            settle(self, g)
            if g != f:
                self.objs[i] = (k, ly, g)
                changed.append(i)
        return changed


def cross(a, b):
    """Where two straight grids cross, their lines unbounded (exact fractions); None: parallel."""
    (p, q), (r, s) = [[(F(v["x"]), F(v["y"])) for v in g["pts"]] for g in (a, b)]
    d1 = (q[0] - p[0], q[1] - p[1])
    d2 = (s[0] - r[0], s[1] - r[1])
    den = d1[0] * d2[1] - d1[1] * d2[0]
    if den == 0:
        return None
    t = ((r[0] - p[0]) * d2[1] - (r[1] - p[1]) * d2[0]) / den
    return (p[0] + d1[0] * t, p[1] + d1[1] * t)


def arc_of(g):
    """A bent grid's circle as KentOS draws a bulge (docs/adr/0343 §1): its centre and radius; None when straight."""
    b = (g.get("bulges") or [0.0])[0]
    if b == 0:
        return None
    (ax, ay), (bx, by) = [(v["x"], v["y"]) for v in g["pts"]]
    dx, dy = bx - ax, by - ay
    k = (1.0 - b * b) / (4.0 * b)
    c = ((ax + bx) / 2.0 - dy * k, (ay + by) / 2.0 + dx * k)
    return c, math.hypot(dx, dy) * (1.0 + b * b) / (4.0 * abs(b))


def cross_near(a, b, near):
    """Where two grids cross as the follower takes them (lines unbounded, arcs whole circles), nearest `near`; None:
    they do not (ADR 0343 §3, 0725 §1)."""
    ca, cb = arc_of(a), arc_of(b)
    if ca is None and cb is None:
        p = cross(a, b)
        return None if p is None else (float(p[0]), float(p[1]))
    found = []
    if ca is not None and cb is not None:
        (c1, r1), (c2, r2) = ca, cb
        d = math.hypot(c2[0] - c1[0], c2[1] - c1[1])
        if d == 0 or d > r1 + r2 or d < abs(r1 - r2):
            return None
        m = (d * d + r1 * r1 - r2 * r2) / (2 * d)
        h = math.sqrt(max(r1 * r1 - m * m, 0.0))
        ux, uy = (c2[0] - c1[0]) / d, (c2[1] - c1[1]) / d
        base = (c1[0] + ux * m, c1[1] + uy * m)
        found = [(base[0] - uy * h, base[1] + ux * h), (base[0] + uy * h, base[1] - ux * h)]
    else:
        line, (c, r) = (b, ca) if cb is None else (a, cb)
        (px, py), (qx, qy) = [(v["x"], v["y"]) for v in line["pts"]]
        dx, dy = qx - px, qy - py
        fx, fy = px - c[0], py - c[1]
        A, B, C = dx * dx + dy * dy, 2 * (fx * dx + fy * dy), fx * fx + fy * fy - r * r
        disc = B * B - 4 * A * C
        if disc < 0:
            return None
        root = math.sqrt(disc)
        found = [(px + dx * t, py + dy * t) for t in ((-B - root) / (2 * A), (-B + root) / (2 * A))]
    return min(found, key=lambda p: math.hypot(p[0] - near["x"], p[1] - near["y"]))


def within(g, pt):
    (p, q) = [(F(v["x"]), F(v["y"])) for v in g["pts"]]
    return min(p[0], q[0]) <= pt[0] <= max(p[0], q[0]) and min(p[1], q[1]) <= pt[1] <= max(p[1], q[1])


def settle(d, c):
    """A column on its grids as the document keeps it."""
    gs = c.get("grids")
    if not gs or len(gs) != 2:
        c.pop("place", None)
        c.pop("broken", None)
        return
    a, b = d.grid_by_uid(gs[0]), d.grid_by_uid(gs[1])
    p = cross_near(a, b, c["at"]) if a and b else None
    if p is None:
        c["broken"] = "gridGone"
        return
    c["at"] = P(p[0], p[1])
    c["place"] = place_of(a["name"], b["name"])
    c.pop("broken", None)


def entity(d, i, extra=None):
    k, ly, f = d.objs[i]
    return {"kind": k, "id": i, "layerId": ly, "attrs": {}, **(extra or {}), **f}


def made_entity(kind, layer_id, f, extra=None):
    return {"kind": kind, "id": 0, "layerId": layer_id, "attrs": {}, **(extra or {}), **f}

# ── Shared checks ──────────────────────────────────────────────────────────────────────────────────────────────


def layer_check(layer_id, path="layerId"):
    if layer_id == "pafta":
        return refusal("not_a_layer", "“Pafta” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", path), None
    if layer_id not in LAYERS:
        return refusal("layer_not_found", f"“{layer_id}” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", path), None
    if layer_id == "kilitli":
        return refusal("layer_locked", "“Kilitli katman” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", path), None
    if layer_id == "gizli":
        return None, [{"code": "layer_hidden", "message": "“Gizli katman” katmanı gizli; çizilen nesne görünmeyecek.", "path": path}]
    return None, []


def revision(inp, conflict):
    rev = inp.get("expectedRevision")
    if rev is None:
        return None
    if not rev.startswith("$") and not (rev.isdigit() and (rev == "0" or not rev.startswith("0"))):
        return refusal("invalid_revision", f"Beklenen sürüm “{rev}” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın.", "expectedRevision")
    if conflict:
        out = refusal("revision_conflict", "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın.", "expectedRevision", "conflict")
        out["error"]["revision"] = "$current"
        return out
    return None


def not_finite(name, path):
    return refusal("not_finite", f"{name} sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin.", path)


def point_not_finite(p, whose, path):
    for axis, name in (("x", "doğu (Y)"), ("y", "kuzey (X)")):
        if not math.isfinite(p[axis]):
            return refusal("not_finite", f"{whose} {name} değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin.", f"{path}.{axis}")
    return None


def points_not_finite(pts, path):
    for k, p in enumerate(pts):
        r = point_not_finite(p, f"{k + 1}. noktanın", f"{path}.pts[{k}]")
        if r:
            return r
    return None


def with_non_finite(inp, non_finite):
    inp = copy.deepcopy(inp)
    for path, word in non_finite.items():
        value = {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf}[word]
        parts = path.replace("]", "").replace("[", ".").split(".")
        node = inp
        for key in parts[:-1]:
            node = node[int(key)] if key.isdigit() else node[key]
        last = parts[-1]
        node[int(last) if last.isdigit() else last] = value
    return inp


def finite_each(values, path):
    for v, field, name in values:
        if v is not None and not math.isfinite(v):
            return not_finite(name, f"{path}.{field}")
    return None


def level_check(arch, path):
    level = (arch or {}).get("level")
    if level is None or any(lv["id"] == level for lv in LEVELS):
        return None
    return refusal("level_not_found", f"Projede “{level}” kimlikli kat yok. Katı Proje ayarları › Mimari'de ekleyin ya da var olan bir katı seçin.", path)


def positive(v, field, whose, top, code, path):
    if not (math.isfinite(v) and 0 < v <= top):
        return refusal(code, f"{whose} {num(v)}; sıfırdan büyük, en çok {num(top)} olmalı.", f"{path}.{field}")
    return None


def blank(v, field, code, path):
    if v is not None and v.strip() == "":
        return refusal(code, "Boş metin yazılmaz; alanı kaldırın ya da bir değer yazın.", f"{path}.{field}")
    return None


def is_uid(u):
    return u.startswith("$uidOf:") or (len(u) == 36 and all(ch in "0123456789abcdef-" for ch in u))

# ── Each kind's problems, as the contract says them ────────────────────────────────────────────────────────────


def grid_problem(g, path):
    code = "invalid_grid"
    n = len(g["pts"])
    if n != 2:
        return refusal(code, f"Aks iki noktadır (başı ve sonu); {n} verildi.", f"{path}.pts")
    if g["pts"][0] == g["pts"][1]:
        return refusal(code, "Aksın başı ve sonu aynı; aksın bir boyu olmalı.", f"{path}.pts")
    b = g.get("bulges")
    if b is not None and len(b) != 2:
        return refusal(code, "Aksın iki noktası ve iki sonlu bükümü olur.", f"{path}.bulges")
    if g["name"].strip() == "":
        return refusal(code, "Aksın etiketi boş olamaz.", f"{path}.name")
    if g.get("bubbleSize") is not None:
        r = positive(g["bubbleSize"], "bubbleSize", "Balonun çapı", 100, code, path)
        if r:
            return r
    if g.get("ends") is not None:
        return positive(g["ends"], "ends", "Kesik aksın uç parçası", 1000, code, path)
    return None


# IFC 4.3's member types (IFC4X3_ADD2's IfcMemberTypeEnum, EK-6 Tablo 6.40's list), USERDEFINED last (docs/adr/8070 §8).
MEMBER_TYPES = ["ARCH_SEGMENT", "BRACE", "CHORD", "COLLAR", "MEMBER", "MULLION", "PLATE", "POST", "PURLIN", "RAFTER",
                "STAY_CABLE", "STIFFENING_RIB", "STRINGER", "STRUCTURALCABLE", "STRUT", "STUD", "SUSPENDER",
                "SUSPENSION_CABLE", "TIEBAR", "USERDEFINED"]


# IFC 4.3's covering types (IfcCoveringTypeEnum, EK-6 Tablo 6.20's list), USERDEFINED last (ADR 8070 §10).
COVERING_TYPES = ["CEILING", "CLADDING", "COPING", "FLOORING", "INSULATION", "MEMBRANE", "MOLDING", "ROOFING",
                  "SKIRTINGBOARD", "SLEEVING", "TOPPING", "WRAPPING", "USERDEFINED"]


def covering_problem(c, path):
    """A profile's covering (ADR 8173): Covering::problem's rule and words, in its order."""
    t = c["predefined"]
    if t not in COVERING_TYPES:
        return refusal("invalid_beam", f"“{t}” kaplamanın tiplerinden biri değil ({', '.join(COVERING_TYPES)}).",
                       f"{path}.covering.predefined")
    name = c.get("name")
    if name is not None and (not name.strip() or name.strip() != name or len(name) > 120
                             or any(ord(ch) < 32 or 127 <= ord(ch) < 160 for ch in name)):
        return refusal("invalid_beam", "Kaplamanın adı boş, kenarı boşluklu ya da denetim karakterli olamaz; en çok 120 karakter.",
                       f"{path}.covering.name")
    if t == "USERDEFINED" and name is None:
        return refusal("invalid_beam", "Kullanıcı tanımlı kaplamanın ne olduğu adında yazılır (USERDEFINED'ın nesne tipi); bir ad "
                                       "verin ya da listeden bir tip seçin.", f"{path}.covering.name")
    return None


def member_problem(m, code, path):
    """A post's or a rail's type and name (docs/adr/8070 §8): Member::problem's rule and words, in its order."""
    if m is None:
        return None
    t = m["predefined"]
    if t not in MEMBER_TYPES:
        return refusal(code, f"“{t}” elemanın tiplerinden biri değil ({', '.join(MEMBER_TYPES)}).", f"{path}.member.predefined")
    name = m.get("name")
    if name is not None and (not name.strip() or name.strip() != name or any(ord(ch) < 32 or 127 <= ord(ch) < 160 for ch in name)
                             or len(name) > 120):
        return refusal(code, "Elemanın adı boş, kenarı boşluklu ya da denetim karakterli olamaz; en çok 120 karakter.",
                       f"{path}.member.name")
    if t == "USERDEFINED" and name is None:
        return refusal(code, "Kullanıcı tanımlı elemanın ne olduğu adında yazılır (USERDEFINED'ın nesne tipi); bir ad verin ya da "
                             "listeden bir tip seçin.", f"{path}.member.name")
    return None


def column_problem(c, path):
    code = "invalid_column"
    r = positive(c["width"], "width", "Kolonun eni", 100, code, path)
    if r:
        return r
    if c.get("depth") is not None:
        r = positive(c["depth"], "depth", "Kolonun boyu", 100, code, path)
        if r:
            return r
    legs = c.get("legs")
    if legs is None:
        if c.get("shape") == "lShape":
            return refusal(code, "L kolonun iki kolunun kalınlığı (legs) verilmeli.", f"{path}.legs")
    elif c.get("shape") != "lShape":
        return refusal(code, "Kol kalınlıkları yalnız L kolonda olur; biçimi L yapın ya da kolları kaldırın.", f"{path}.legs")
    else:
        for k, (t, side, whose) in enumerate([(legs[0], c.get("depth", c["width"]), "boyundan"), (legs[1], c["width"], "eninden")]):
            if not (math.isfinite(t) and t > 0):
                return refusal(code, f"L kolonun kolu {num(t)}; sıfırdan büyük olmalı.", f"{path}.legs[{k}]")
            if t >= side:
                return refusal(code, f"L kolonun kolu {num(t)}; kolonun {whose} ({num(side)}) ince olmalı.", f"{path}.legs[{k}]")
    g = c.get("grids")
    if g is not None and (len(g) != 2 or g[0] == g[1]):
        return refusal(code, "Kolon iki ayrı aksın kesişimine bağlanır.", f"{path}.grids")
    # Its own height and a post's type (docs/adr/8070 §8).
    if c.get("height") is not None:
        r = positive(c["height"], "height", "Kolonun yüksekliği", 100, code, path)
        if r:
            return r
    r = member_problem(c.get("member"), code, path)
    if r:
        return r
    return (blank(c.get("type"), "type", code, path) or blank(c.get("tag"), "tag", code, path)
            or blank(c.get("material"), "material", code, path))


def flight_problem(pts, what, code, path):
    n = len(pts)
    if not 2 <= n <= 4:
        return refusal(code, f"{what} yolu 2, 3 ya da 4 noktadır (düz, L, U); {n} verildi.", f"{path}.pts")
    for i in range(n - 1):
        if pts[i] == pts[i + 1]:
            return refusal(code, f"{what} yolunun {i + 1}. ve {i + 2}. noktası aynı.", f"{path}.pts[{i + 1}]")
    return None


def arc_problem(s, path):
    """docs/adr/0709: a curved stair's arc: two points, two finite bulges (its arc's, not 0, then 0), its walking line's
    radius more than half its width."""
    b = s.get("bulges")
    if b is None:
        return None
    code, at = "invalid_stair", f"{path}.bulges"
    if len(s["pts"]) != 2:
        return refusal(code, "Döner merdivenin yürüme çizgisi iki noktadır (başı ve sonu) ve bir yaydır.", at)
    if len(b) != 2 or not all(math.isfinite(x) for x in b) or b[1] != 0.0 or b[0] == 0.0:
        return refusal(code, "Döner merdivenin iki bükümü olur: ilki yayınki (sıfır değil, sonlu), ikincisi 0.", at)
    (ax, ay), (bx, by) = [(q["x"], q["y"]) for q in s["pts"]]
    chord = math.sqrt((bx - ax) * (bx - ax) + (by - ay) * (by - ay))
    r = chord * (1.0 + b[0] * b[0]) / (4.0 * abs(b[0]))
    if math.isfinite(s["width"]) and r - s["width"] / 2.0 <= 1e-9:
        return refusal(code, f"Yürüme çizgisinin yarıçapı {r:.3f} m; merdivenin genişliğinin yarısından ({s['width'] / 2.0:.3f} m) büyük olmalı.", at)
    return None


def post_problem(s, path):
    """docs/adr/0724 §3: a centre post on a curved stair only, its diameter above 0 and its radius less than the stair's
    inner radius (the walking line's radius less half its width)."""
    d = s.get("post")
    if d is None:
        return None
    at = f"{path}.post"
    code = "invalid_stair"
    b = (s.get("bulges") or [0.0])[0]
    if len(s["pts"]) != 2 or b == 0.0 or not math.isfinite(b):
        return refusal(code, "Merkez direği yalnız döner merdivende olur.", at)
    if not (math.isfinite(d) and d > 0.0):
        return refusal(code, f"Merkez direğinin çapı {num(d)}; sıfırdan büyük, sonlu olmalı.", at)
    (ax, ay), (bx, by) = [(q["x"], q["y"]) for q in s["pts"]]
    r = math.sqrt((bx - ax) * (bx - ax) + (by - ay) * (by - ay)) * (1.0 + b * b) / (4.0 * abs(b))
    inner = r - s["width"] / 2.0
    if d / 2.0 >= inner - 1e-9:
        return refusal(code, f"Merkez direğinin yarıçapı {d / 2.0:.3f} m; merdivenin iç yarıçapından ({inner:.3f} m) küçük olmalı.", at)
    return None


def stair_problem(s, path):
    code = "invalid_stair"
    r = flight_problem(s["pts"], "Merdivenin", code, path) or arc_problem(s, path)
    if r:
        return r
    for field, whose in (("width", "Merdivenin genişliği"), ("riserHeight", "Rıht yüksekliği"), ("tread", "Basamak derinliği")):
        r = positive(s[field], field, whose, 100, code, path)
        if r:
            return r
    if not 1 <= s["risers"] <= 400:
        return refusal(code, f"Rıht sayısı {s['risers']}; 1 ile 400 arasında olmalı.", f"{path}.risers")
    if s.get("landing") is not None:
        r = positive(s["landing"], "landing", "Sahanlığın boyu", 100, code, path)
        if r:
            return r
    c = s.get("cut")
    if c is not None and not 1 <= c <= s["risers"]:
        return refusal(code, f"Kesme çizgisi {c}. rıhtta; 1 ile {s['risers']} arasında olmalı.", f"{path}.cut")
    r = post_problem(s, path)
    if r:
        return r
    w = s.get("winders")
    if w is not None:
        # A balanced stair (docs/adr/8045 §1): its fields, as the contract says them.
        b = (s.get("bulges") or [0.0])[0]
        why = ("Balansman basamağı dönüşün iki yanında en az 1 olur; balansman istemiyorsanız alanı boş bırakın." if w == 0
               else "Döner merdivende balansman olmaz: basamakları zaten yay boyunca dengeli." if b != 0.0
               else "Balansman merdivenin dönüşünde olur; düz merdivenin dönüşü yok." if len(s["pts"]) < 3
               else "Dönüşte ya sahanlık (landing) ya balansman (winders) olur; ikisini birden vermeyin." if s.get("landing") is not None
               else None)
        if why:
            return refusal(code, why, f"{path}.winders")
    if s.get("heightFromLevel") and (s.get("arch") or {}).get("level") is None:
        return refusal(code, "Merdivenin yüksekliği kata bağlı ama merdivenin katı yok. Merdivene kat verin ya da bağı kaldırın.",
                       f"{path}.heightFromLevel")
    if w is not None:
        # How its turns hold them: the zones in their flights and apart (the drawing reference's rule).
        why = ac.winder_problem(fpts(s["pts"]), F(s["width"]), F(s["tread"]), w)
        if why:
            return refusal(code, why, f"{path}.winders")
    return None


def level_of(id, levels=None):
    return next((lv for lv in levels or LEVELS if lv["id"] == id), None)


def stair_bound(f, levels=None):
    """A stair's rise its level's height (docs/adr/0724 §1): its riser height that height over its risers, as a double
    divided; none to do when it is not bound or its level has no height."""
    if not f.get("heightFromLevel") or not f.get("risers"):
        return
    lv = level_of((f.get("arch") or {}).get("level"), levels)
    h = lv.get("height") if lv else None
    if h is not None and math.isfinite(h) and h > 0:
        f["riserHeight"] = float(h) / float(f["risers"])


def ramp_problem(r, path):
    code = "invalid_ramp"
    p = flight_problem(r["pts"], "Rampanın", code, path)
    if p:
        return p
    p = positive(r["width"], "width", "Rampanın genişliği", 100, code, path)
    if p:
        return p
    if not (math.isfinite(r["rise"]) and abs(r["rise"]) <= 1000):
        return refusal(code, f"Rampanın yüksekliği {num(r['rise'])}; sonlu ve en çok 1000 m olmalı.", f"{path}.rise")
    if r.get("slope") is not None:
        p = positive(r["slope"], "slope", "Rampanın eğimi (%)", 1000, code, path)
        if p:
            return p
    if r.get("baseOffset") is not None:
        # docs/adr/0723 §2: a ramp bound to its level: the offset finite, at most 1000 m, the ramp's level given.
        o = r["baseOffset"]
        if not (math.isfinite(o) and abs(o) <= 1000):
            return refusal(code, f"Rampanın kata göre başlangıç kotu {num(o)}; sonlu ve en çok 1000 m olmalı.", f"{path}.baseOffset")
        if (r.get("arch") or {}).get("level") is None:
            return refusal(code, "Rampanın başlangıç kotu kata göre verildi ama rampanın katı yok. Rampaya kat verin ya da "
                                 "başlangıç kotunu kendisi olarak yazın.", f"{path}.baseOffset")
    if r.get("landing") is not None:
        p = positive(r["landing"], "landing", "Sahanlığın boyu", 100, code, path)
        if p:
            return p
    return None


BOTH_BASES = "Başlangıç kotu ya kendisi (base) ya da kata göre (baseOffset) verilir; ikisi birden verilmez."


def level_bound(f, levels=None):
    """A ramp bound to its level with its base read from it (docs/adr/0723 §2): the level's elevation plus its offset,
    added as doubles in that order."""
    if f.get("baseOffset") is None:
        return
    level = (f.get("arch") or {}).get("level")
    for lv in levels or LEVELS:
        if lv["id"] == level:
            f["base"] = float(lv["elevation"]) + float(f["baseOffset"])


def fpts(pts):
    return [(F(p["x"]), F(p["y"])) for p in pts]


def stair_warnings(s, path):
    """The drawing reference's checks, then the level's height (ADR 0343 §2)."""
    out = []
    w = lambda code, words: out.append({"code": code, "message": words, "path": path})
    if s.get("bulges"):
        # A curved stair (docs/adr/0709): its risers a tread apart along its arc, no landings.
        (a, b) = [(q["x"], q["y"]) for q in s["pts"]]
        _, rad, _, sweep = ac.arc_of(a, b, s["bulges"][0])
        total = rad * abs(sweep)
        st = [k * F(s["tread"]) for k in range(s["risers"]) if float(k * F(s["tread"])) <= total + 1e-9]
        missing = s["risers"] - len(st)
        if missing:
            w("stair_short", f"Yürüme çizgisi ({fixed(total, 2)} m) {s['risers']} rıhta yetmiyor: {missing} rıht sığmıyor. Yolu uzatın, basamağı kısaltın ya da rıht sayısını azaltın.")
        elif st and total - float(st[-1]) > 1e-6:
            w("stair_long", f"Son rıhttan sonra yürüme çizgisinde {fixed(total - float(st[-1]), 2)} m kalıyor; merdiven yoldan kısa.")
        st = None
    else:
        st = True
    pts = fpts(s["pts"])
    width = F(s["width"])
    land = F(s["landing"]) if s.get("landing") is not None else width
    if s.get("winders") is not None:
        # A balanced stair's turns hold no landing (docs/adr/8045 §1).
        land = F(0)
    if st:
        st, missing, at = ac.risers(pts, width, s["risers"], F(s["tread"]), land)
        if missing:
            w("stair_short", f"Yürüme çizgisi ({fixed(float(at[-1]), 2)} m) {s['risers']} rıhta yetmiyor: {missing} rıht sığmıyor. Yolu uzatın, basamağı kısaltın ya da rıht sayısını azaltın.")
        elif st and float(at[-1] - st[-1]) > 1e-6:
            w("stair_long", f"Son rıhttan sonra yürüme çizgisinde {fixed(float(at[-1] - st[-1]), 2)} m kalıyor; merdiven yoldan kısa.")
    rule = 2 * s["riserHeight"] + s["tread"]
    if rule < 0.60 - 1e-9 or rule > 0.65 + 1e-9:
        w("stair_step_rule", f"2 × rıht + basamak = {fixed(rule, 3)} m; Blondel'in oranı 0.60–0.65 m. Bu bir bilgidir, yönetmelik denetimi değildir.")
    level = (s.get("arch") or {}).get("level")
    h = next((lv.get("height") for lv in LEVELS if lv["id"] == level), None)
    if h is not None:
        rise = s["risers"] * s["riserHeight"]
        if abs(rise - h) > 1e-3:
            w("stair_rise_level", f"{s['risers']} rıht × {fixed(s['riserHeight'], 3)} m = {fixed(rise, 3)} m; katın yüksekliği {fixed(h, 3)} m. Rıht sayısını ya da yüksekliğini düzeltin.")
    return out


def ramp_warnings(r, path):
    pts = fpts(r["pts"])
    width = F(r["width"])
    land = F(r["landing"]) if r.get("landing") is not None else width
    at = ac.walk(pts)
    run = at[-1] - sum(b - a for a, b in ac.ramp_landings(pts, at, land))
    if run <= F(1, 10**9):
        return [{"code": "ramp_no_run", "message": "Sahanlıklardan sonra rampanın eğimli kolu kalmıyor; yolu uzatın ya da sahanlığı kısaltın.", "path": path}]
    actual = r["rise"] / float(run) * 100
    if r.get("slope") is not None and abs(r["slope"] - actual) > 0.1:
        return [{"code": "ramp_slope_mismatch", "message": f"Rampanın eğimi %{fixed(r['slope'], 2)} verildi; yükseklik ve eğimli uzunlukla %{fixed(actual, 2)}.", "path": path}]
    return []

# ── The creates ─────────────────────────────────────────────────────────────────────────────────────────────────


def finish(inp, conflict, made, warnings):
    lw = inp.get("lineWeight")
    if lw is not None and not 0 <= lw <= 100:
        return refusal("invalid_line_weight", "Çizgi kalınlığı 0 ile 100 mm arasında bir sayı olmalı (0 en ince çizgidir). Bir kalınlık ya da “Katmana göre” seçin.", "lineWeight"), None
    r = revision(inp, conflict)
    if r:
        return r, None
    r, lw_warn = layer_check(inp["layerId"])
    if r:
        return r, None
    return {"warnings": lw_warn + warnings}, made


def last_label(d):
    gs = d.grids()
    return gs[-1][1]["name"] if gs else None


def after(prev):
    return next_label(prev) if prev is not None else "A"


def grids_create(d, inp, conflict=False):
    series = inp.get("series")
    if not inp.get("grids") and series is None and inp.get("system") is None and inp.get("radial") is None:
        return refusal("no_objects", "Yazılacak aks verilmedi. Akslar (grids), bir seri (series), bir aks ağı (system) ya da "
                                     "eğrisel aks ağı (radial) verin.", "grids"), None
    prev = last_label(d)
    made = []
    for i, n in enumerate(inp.get("grids", [])):
        at = f"grids[{i}]"
        r = points_not_finite(n["pts"], at)
        for k, b in enumerate(n.get("bulges") or []):
            r = r or (not_finite("Büküm", f"{at}.bulges[{k}]") if not math.isfinite(b) else None)
        r = r or finite_each([(n.get("bubbleSize"), "bubbleSize", "Balon çapı"), (n.get("ends"), "ends", "Kesik aksın ucu")], at)
        if r:
            return r, None
        g = {"pts": n["pts"]}
        if n.get("bulges") is not None:
            g["bulges"] = n["bulges"]
        g["name"] = n["label"] if n.get("label") is not None else after(prev)
        if n.get("bubbles", "both") != "both":
            g["bubbles"] = n["bubbles"]
        if n.get("bubbleSize") is not None:
            g["bubbleSize"] = n["bubbleSize"]
        if n.get("ends") is not None:
            g["ends"] = n["ends"]
        if n.get("arch"):
            g["arch"] = n["arch"]
        r = grid_problem(g, at) or level_check(g.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        prev = g["name"]
        made.append(g)
    if series is not None:
        r = point_not_finite(series["from"], "Serinin başının", "series.from") or point_not_finite(series["to"], "Serinin sonunun", "series.to")
        if r:
            return r, None
        for k, s in enumerate(series["spacings"]):
            if not math.isfinite(s):
                return not_finite("Aralık", f"series.spacings[{k}]"), None
            if s <= 0:
                return refusal("invalid_grid", f"Akslar arası {num(s)}; sıfırdan büyük olmalı.", f"series.spacings[{k}]"), None
        r = finite_each([(series.get("bubbleSize"), "bubbleSize", "Balon çapı"), (series.get("ends"), "ends", "Kesik aksın ucu")], "series")
        if r:
            return r, None
        a, b = series["from"], series["to"]
        dx, dy = b["x"] - a["x"], b["y"] - a["y"]
        ln = math.hypot(dx, dy)
        if ln == 0:
            return refusal("invalid_grid", "Serinin ilk aksının başı ve sonu aynı; aksın bir boyu olmalı.", "series.to"), None
        nx, ny = (-dy / ln, dx / ln) if series.get("side", "left") == "left" else (dy / ln, -dx / ln)
        r = level_check(series.get("arch"), "series.arch.level")
        if r:
            return r, None
        offset = 0.0
        label = series["start"] if series.get("start") is not None else after(prev)
        for k in range(len(series["spacings"]) + 1):
            if k:
                offset += series["spacings"][k - 1]
                label = next_label(label)
            g = {"pts": [P(p["x"] + nx * offset, p["y"] + ny * offset) for p in (a, b)], "name": label}
            if series.get("bubbles", "both") != "both":
                g["bubbles"] = series["bubbles"]
            if series.get("bubbleSize") is not None:
                g["bubbleSize"] = series["bubbleSize"]
            if series.get("ends") is not None:
                g["ends"] = series["ends"]
            if series.get("arch"):
                g["arch"] = series["arch"]
            r = grid_problem(g, "series")
            if r:
                return r, None
            made.append(g)
    if inp.get("system") is not None:
        r = system_made(inp["system"], made)
        if r:
            return r, None
    if inp.get("radial") is not None:
        r = radial_made(inp["radial"], made)
        if r:
            return r, None
    return finish(inp, conflict, made, [])


def system_made(s, made):
    """A grid system (ADR 0707): its grids across x, then across y, then a column at every crossing row by row; a
    column names its grids as `@k`, the index of the grid among the objects made."""
    r = point_not_finite(s["origin"], "Aks ağının başlangıcının", "system.origin")
    r = r or finite_each([(s.get("angle"), "angle", "Açı"), (s.get("extension"), "extension", "Uzatma"),
                          (s.get("bubbleSize"), "bubbleSize", "Balon çapı"), (s.get("ends"), "ends", "Kesik aksın ucu")], "system")
    if r:
        return r
    for axis in ("x", "y"):
        for k, gap in enumerate(s.get(axis, [])):
            if not math.isfinite(gap):
                return not_finite("Aralık", f"system.{axis}[{k}]")
            if gap <= 0:
                return refusal("invalid_grid", f"Akslar arası {num(gap)}; sıfırdan büyük olmalı.", f"system.{axis}[{k}]")
    cols = s.get("columns")
    if cols is not None:
        r = finite_each(column_numbers(cols), "system.columns")
        if r:
            return r
    e = s.get("extension", 1.5)
    if e < 0:
        return refusal("invalid_grid", f"Uzatma {num(e)}; sıfır ya da daha büyük olmalı.", "system.extension")
    if e == 0 and (not s.get("x") or not s.get("y")):
        return refusal("invalid_grid", "Bir yönde tek aks varken uzatma sıfır olursa öbür yönün aksları nokta olur; uzatma verin.", "system.extension")
    for key in ("xStart", "yStart"):
        if s.get(key) is not None and s[key].strip() == "":
            return refusal("invalid_grid", "Aksın ilk adı boş; 1, A gibi bir ad verin.", f"system.{key}")
    r = level_check(s.get("arch"), "system.arch.level")
    if r:
        return r

    def along(gaps):
        at, out = 0.0, [0.0]
        for g in gaps:
            at += g
            out.append(at)
        return out

    xs, ys = along(s.get("x", [])), along(s.get("y", []))
    angle = s.get("angle", 0.0)
    c, sn = (1.0, 0.0) if angle == 0 else (math.cos(angle), math.sin(angle))
    o = s["origin"]

    def world(x, y):
        return P(o["x"] + (x * c - y * sn), o["y"] + (x * sn + y * c))

    def family(positions, start, first, across_x):
        label, out = start if start is not None else first, []
        for i, v in enumerate(positions):
            if i:
                label = next_label(label)
            g = {"pts": [world(v, -e), world(v, ys[-1] + e)] if across_x else [world(-e, v), world(xs[-1] + e, v)],
                 "name": label}
            if s.get("bubbles", "both") != "both":
                g["bubbles"] = s["bubbles"]
            if s.get("bubbleSize") is not None:
                g["bubbleSize"] = s["bubbleSize"]
            if s.get("ends") is not None:
                g["ends"] = s["ends"]
            if s.get("arch"):
                g["arch"] = s["arch"]
            out.append(g)
        return out

    across_x = family(xs, s.get("xStart"), "1", True)
    across_y = family(ys, s.get("yStart"), "A", False)
    first = len(made)
    for g in across_x + across_y:
        r = grid_problem(g, "system")
        if r:
            return r
        made.append(g)
    if cols is None:
        return None
    tag = cols.get("tagStart")
    for j, gy in enumerate(across_y):
        for i, gx in enumerate(across_x):
            pt = cross(gx, gy)
            n = {**cols, "rotation": cols.get("rotation", angle)}
            col = column_fields(n, tag, P(pt[0], pt[1]))
            if tag is not None:
                tag = next_label(tag)
            col["grids"] = [f"@{first + i}", f"@{first + len(across_x) + j}"]
            col["place"] = place_of(gx["name"], gy["name"])
            if s.get("arch"):
                col["arch"] = s["arch"]
            r = column_problem(col, "system.columns")
            if r:
                return r
            made.append(("column", col))
    return None


def column_numbers(n):
    """A column's numbers in the order their finiteness is checked: width, depth, legs, rotation."""
    legs = n.get("legs") or [None, None]
    return [(n["width"], "width", "En"), (n.get("depth"), "depth", "Boy"), (legs[0], "legs[0]", "L kolonun kolu"),
            (legs[1], "legs[1]", "L kolonun kolu"), (n.get("rotation"), "rotation", "Dönüş"),
            (n.get("height"), "height", "Yükseklik")]


def radial_made(s, made):
    """A curved grid system (ADR 0725 §1): its radial grids, then its arcs, then a column at every crossing arc by arc;
    a column names its grids as `@k`."""
    r = point_not_finite(s["center"], "Eğrisel aks ağının merkezinin", "radial.center")
    r = r or finite_each([(s.get("angle"), "angle", "Açı"), (s["radius"], "radius", "Yarıçap"),
                          (s.get("extension"), "extension", "Uzatma"), (s.get("bubbleSize"), "bubbleSize", "Balon çapı"),
                          (s.get("ends"), "ends", "Kesik aksın ucu")], "radial")
    if r:
        return r
    turns, rings = s.get("turns", []), s.get("rings", [])
    for k, t in enumerate(turns):
        if not math.isfinite(t):
            return not_finite("Aralık", f"radial.turns[{k}]")
        if t == 0 or (k > 0 and (t > 0) != (turns[0] > 0)):
            return refusal("invalid_grid", "Radyal akslar arası açılar sıfır olmaz ve hepsi aynı yöne döner.", f"radial.turns[{k}]")
    for k, g in enumerate(rings):
        if not math.isfinite(g):
            return not_finite("Aralık", f"radial.rings[{k}]")
        if g <= 0:
            return refusal("invalid_grid", f"Yaylar arası {num(g)}; sıfırdan büyük olmalı.", f"radial.rings[{k}]")
    cols = s.get("columns")
    if cols is not None:
        r = finite_each(column_numbers(cols), "radial.columns")
        if r:
            return r
    if s["radius"] <= 0:
        return refusal("invalid_grid", f"İlk yayın yarıçapı {num(s['radius'])}; sıfırdan büyük olmalı.", "radial.radius")
    turned = sum(abs(t) for t in turns)
    if turned >= 2 * math.pi:
        return refusal("invalid_grid", "Radyal akslar arası açılar toplamı tam turdan (360°) küçük olmalı.", "radial.turns")
    e = s.get("extension", 1.5)
    if e < 0:
        return refusal("invalid_grid", f"Uzatma {num(e)}; sıfır ya da daha büyük olmalı.", "radial.extension")
    if e == 0 and (not turns or not rings):
        return refusal("invalid_grid", "Tek radyal aks ya da tek yay varken uzatma sıfır olursa öbür akslar nokta olur; uzatma verin.",
                       "radial.extension")
    for key in ("radialStart", "arcStart"):
        if s.get(key) is not None and s[key].strip() == "":
            return refusal("invalid_grid", "Aksın ilk adı boş; 1, A gibi bir ad verin.", f"radial.{key}")
    r = level_check(s.get("arch"), "radial.arch.level")
    if r:
        return r
    sign = -1.0 if turns and turns[0] < 0 else 1.0
    first = s.get("angle", 0.0)
    angles = [first]
    for t in turns:
        angles.append(angles[-1] + t)
    radii = [s["radius"]]
    for g in rings:
        radii.append(radii[-1] + g)
    c = s["center"]

    def at(radius, a):
        return P(c["x"] + radius * math.cos(a), c["y"] + radius * math.sin(a))

    inner, outer = max(s["radius"] - e, 0.0), radii[-1] + e
    room = (2 * math.pi - turned) / 4

    def grid(pts, label, bulges=None):
        g = {"pts": pts}
        if bulges is not None:
            g["bulges"] = bulges
        g["name"] = label
        if s.get("bubbles", "both") != "both":
            g["bubbles"] = s["bubbles"]
        for k in ("bubbleSize", "ends"):
            if s.get(k) is not None:
                g[k] = s[k]
        if s.get("arch"):
            g["arch"] = s["arch"]
        return g

    radial, label = [], s.get("radialStart") or "1"
    for i, a in enumerate(angles):
        if i:
            label = next_label(label)
        radial.append(grid([at(inner, a), at(outer, a)], label))
    arcs, label = [], s.get("arcStart") or "A"
    for k, radius in enumerate(radii):
        if k:
            label = next_label(label)
        reach = min(e / radius, room)
        a0, a1 = first - sign * reach, angles[-1] + sign * reach
        arcs.append(grid([at(radius, a0), at(radius, a1)], label, [math.tan((a1 - a0) / 4), 0.0]))
    base = len(made)
    for g in radial + arcs:
        r = grid_problem(g, "radial")
        if r:
            return r
        made.append(g)
    if cols is None:
        return None
    tag = cols.get("tagStart")
    for k, ga in enumerate(arcs):
        for i, gr in enumerate(radial):
            n = {**cols, "rotation": angles[i] + cols.get("rotation", 0.0)}
            col = column_fields(n, tag, at(radii[k], angles[i]))
            if tag is not None:
                tag = next_label(tag)
            col["grids"] = [f"@{base + i}", f"@{base + len(radial) + k}"]
            col["place"] = place_of(gr["name"], ga["name"])
            if s.get("arch"):
                col["arch"] = s["arch"]
            r = column_problem(col, "radial.columns")
            if r:
                return r
            col["at"] = P(*cross_near(gr, ga, col["at"]))
            made.append(("column", col))
    return None


def grid_named(d, u, path):
    if not is_uid(u):
        return refusal("invalid_uid", f"“{u}” geçerli bir nesne kimliği değil; küçük harfli, tireli bir UUID verin.", path), None
    if u == MISSING or not u.startswith("$uidOf:") or int(u[7:]) not in d.objs:
        return refusal("entity_not_found", f"“{u}” kimlikli nesne çizimde yok. Var olan bir aksın kimliğini verin.", path), None
    g = d.grid_by_uid(u)
    if g is None:
        return refusal("not_a_grid", "Nesne aks değil; kolon yalnız iki aksın kesişimine bağlanır.", path), None
    return None, g


def settled_on(d, c, path):
    gs = c.get("grids")
    if gs is None:
        return None
    if len(gs) != 2 or gs[0] == gs[1]:
        return refusal("invalid_column", "Kolon iki ayrı aksın kesişimine bağlanır; iki aks kimliği verin.", f"{path}.grids")
    r, a = grid_named(d, gs[0], f"{path}.grids[0]")
    if r:
        return r
    r, _ = grid_named(d, gs[1], f"{path}.grids[1]")
    if r:
        return r
    settle(d, c)
    if c.get("broken"):
        return refusal("grids_parallel", "İki aks kesişmiyor (paralel ya da yayları ayrık); kolon onların kesişimine konamaz.", f"{path}.grids")
    return None


def column_fields(n, tag, at):
    c = {"at": at}
    if n.get("shape", "rect") != "rect":
        c["shape"] = n["shape"]
    c["width"] = n["width"]
    if n.get("depth") is not None:
        c["depth"] = n["depth"]
    if n.get("legs") is not None:
        c["legs"] = n["legs"]
    if n.get("rotation"):
        c["rotation"] = n["rotation"]
    if n.get("anchor", "center") != "center":
        c["anchor"] = n["anchor"]
    if n.get("type") is not None:
        c["type"] = n["type"]
    if tag is not None:
        c["tag"] = tag
    if n.get("fill"):
        c["fill"] = True
    # Its material (docs/adr/8041 §2); absent: Betonarme.
    if n.get("material") is not None:
        c["material"] = n["material"]
    if n.get("grids") is not None:
        c["grids"] = n["grids"]
    # Its own height and a post's type and name (docs/adr/8070 §8).
    for k in ("height", "member"):
        if n.get(k) is not None:
            c[k] = n[k]
    if n.get("arch"):
        c["arch"] = n["arch"]
    return c


def columns_create(d, inp, conflict=False):
    if not inp.get("columns") and inp.get("crossings") is None:
        return refusal("no_objects", "Yazılacak kolon verilmedi. Kolonlar (columns) ya da aks kesişimleri (crossings) verin.", "columns"), None
    tag = [inp.get("tagStart")]

    def next_tag(own):
        if own is not None:
            return own
        if tag[0] is None:
            return None
        t = tag[0]
        tag[0] = next_label(t)
        return t
    made = []
    for i, n in enumerate(inp.get("columns", [])):
        at = f"columns[{i}]"
        r = (point_not_finite(n["at"], "Kolonun merkezinin", f"{at}.at") if n.get("at") else None) or \
            finite_each(column_numbers(n), at)
        if r:
            return r, None
        if n.get("at") is None and n.get("grids") is None:
            return refusal("invalid_column", "Kolonun yeri verilmedi: merkezini (at) ya da iki aksını (grids) verin.", at), None
        c = column_fields(n, next_tag(n.get("tag")), n.get("at") or P(0, 0))
        r = column_problem(c, at)
        if r:
            return r, None
        if n.get("at") is None and c.get("grids"):
            g = d.grid_by_uid(c["grids"][0])
            if g:
                c["at"] = g["pts"][0]
        r = settled_on(d, c, at) or level_check(c.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        made.append(c)
    x = inp.get("crossings")
    if x is not None:
        r = finite_each(column_numbers(x), "crossings")
        if r:
            return r, None
        if len(x["grids"]) < 2:
            return refusal("invalid_column", "Aks kesişimleri için en az iki aks verin.", "crossings.grids"), None
        grids = []
        for k, u in enumerate(x["grids"]):
            r, g = grid_named(d, u, f"crossings.grids[{k}]")
            if r:
                return r, None
            grids.append((u, g))
        r = level_check(x.get("arch"), "crossings.arch.level")
        if r:
            return r, None
        for i, (ua, ga) in enumerate(grids):
            for ub, gb in grids[i + 1:]:
                p = cross(ga, gb)
                if p is None or not (within(ga, p) and within(gb, p)):
                    continue
                c = column_fields({**x, "grids": [ua, ub]}, next_tag(None), P(p[0], p[1]))
                c["place"] = place_of(ga["name"], gb["name"])
                r = column_problem(c, "crossings")
                if r:
                    return r, None
                made.append(c)
    return finish(inp, conflict, made, [])


def stair_fields(n, risers=None, riser=None):
    s = {"pts": n["pts"], "width": n["width"], "risers": n.get("risers", 0) if risers is None else risers,
         "riserHeight": n.get("riserHeight", 0.0) if riser is None else riser, "tread": n["tread"]}
    if n.get("bulges") is not None:
        s["bulges"] = n["bulges"]
    for k in ("landing", "cut", "arch"):
        if n.get(k) is not None:
            s[k] = n[k]
    if n.get("numbering"):
        s["numbering"] = True
    if n.get("railings") is not None:
        s["railings"] = n["railings"]
    # docs/adr/0724 §1, §3: bound to its level's height (only when true), its centre post.
    if n.get("heightFromLevel") is True:
        s["heightFromLevel"] = True
    if n.get("post") is not None:
        s["post"] = n["post"]
    # docs/adr/8045 §1: balanced turns.
    if n.get("winders") is not None:
        s["winders"] = n["winders"]
    return s


def level_height(n, at):
    """The height of a stair's level for `heightFromLevel` (docs/adr/0724 §1): not with `height`, its level given and the
    project's (`level_not_found`), the level with a height."""
    code = "invalid_stair"
    field = f"{at}.heightFromLevel"
    if n.get("height") is not None:
        return refusal(code, "Yükseklik ya kendisi (height) ya katından (heightFromLevel) verilir; ikisi birden verilmez.", field)
    level = (n.get("arch") or {}).get("level")
    if level is None:
        return refusal(code, "Merdivenin yüksekliği kata bağlı ama merdivenin katı yok. Merdivene kat verin ya da yüksekliğini yazın.", field)
    r = level_check(n.get("arch"), f"{at}.arch.level")
    if r:
        return r
    lv = level_of(level)
    h = lv.get("height")
    if h is None or not (math.isfinite(h) and h > 0):
        return refusal(code, f"“{lv['name']}” katının yüksekliği yok; merdiven onu izleyemez. Proje ayarları › Mimari'de katın "
                             "yüksekliğini verin ya da merdivenin yüksekliğini yazın.", field)
    return float(h)


DEFAULT_MAX_RISER = 0.175


def designed(n, at, height=None):
    """docs/adr/0704 §1: the risers and their height, as given or from the height (`height`, or the level's for
    `heightFromLevel`, docs/adr/0724 §1); then the highest riser a given count exceeds. A refusal instead when the fields
    do not hold."""
    code = "invalid_stair"
    h = n.get("height") if height is None else height
    if h is None:
        if n.get("maxRiser") is not None:
            return refusal(code, "En fazla rıht yalnız yükseklikle kullanılır; merdivenin yüksekliğini verin.", f"{at}.maxRiser")
        return (n.get("risers", 0), n.get("riserHeight", 0.0), None)
    if n.get("riserHeight", 0.0) != 0.0:
        return refusal(code, "Yükseklik verildi; rıht yüksekliği ondan hesaplanır. Rıht yüksekliğini vermeyin ya da yüksekliği kaldırın.", f"{at}.riserHeight")
    r = positive(h, "height", "Merdivenin yüksekliği", 100, code, at)
    if r:
        return r
    top = n.get("maxRiser", DEFAULT_MAX_RISER)
    r = positive(top, "maxRiser", "En fazla rıht", 100, code, at)
    if r:
        return r
    count = n["risers"] if n.get("risers", 0) > 0 else math.ceil(h / top - 1e-9)
    if n.get("risers", 0) == 0 and count > 400:
        return refusal(code, f"{fixed(h, 3)} m yükseklik en fazla {fixed(top, 3)} m rıhtla {count} rıht ister; en çok 400 olur. Rıhtı yükseltin ya da yüksekliği bölün.", f"{at}.height")
    riser = h / count
    high = top if n.get("risers", 0) > 0 and n.get("maxRiser") is not None and riser > top + 1e-9 else None
    return (count, riser, high)


def js_hypot(a, b):
    """`Math.hypot(a, b)` as the core computes it (crates/shared/geometry-core/src/jsmath.rs): scaled, compensated."""
    xs = [abs(a), abs(b)]
    m = max(xs)
    if m == 0.0:
        return 0.0
    total, comp = 0.0, 0.0
    for x in xs:
        q = x / m
        summand = q * q - comp
        pre = total + summand
        comp = (pre - total) - summand
        total = pre
    return math.sqrt(total) * m


def float_fit_end(pts, width, count, tread, land):
    """The fitted end in the core's floating-point steps (geom::arch::stair_fit_end), so that the stored points are the
    document's bit for bit; `fit_end` in the drawing reference gives the exact point it must lie within 10⁻⁹ of."""
    eps = 1e-9
    n = len(pts)
    (px, py), (lx, ly) = pts[-2], pts[-1]
    dx, dy = lx - px, ly - py
    length = js_hypot(dx, dy)
    ux, uy = dx / length, dy / length
    reach = (float(count) + 1.0) * tread + float(n) * land
    far = pts[:-1] + [(px + ux * reach, py + uy * reach)]
    at = [0.0]
    for (ax, ay), (bx, by) in zip(far, far[1:]):
        at.append(at[-1] + js_hypot(bx - ax, by - ay))
    start, total = at[n - 2], at[-1]
    lands = []
    for k in range(1, n - 1):
        a, b = max(at[k] - land / 2.0, 0.0), min(at[k] + land / 2.0, total)
        if lands and a - lands[-1][1] < tread - eps:
            lands[-1] = (lands[-1][0], max(lands[-1][1], b))
        else:
            lands.append((a, b))
    stations, missing, s = [], 0, 0.0
    for _ in range(count):
        for a, b in lands:
            if a + eps < s < b - eps:
                s = b
                break
        if s > total + eps:
            missing += 1
        else:
            stations.append(s)
        s += tread
    if missing or not stations or stations[-1] - start <= eps:
        return None
    t = stations[-1] - start
    return (px + ux * t, py + uy * t)


def core_arc(a, b, bulge):
    """geom::bulge::bulge_arc's floating-point steps: centre, radius, start angle, sweep."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    chord = js_hypot(dx, dy)
    k = (1.0 - bulge * bulge) / (4.0 * bulge)
    c = ((a[0] + b[0]) / 2.0 - dy * k, (a[1] + b[1]) / 2.0 + dx * k)
    r = (chord * (1.0 + bulge * bulge)) / (4.0 * abs(bulge))
    return c, r, math.atan2(a[1] - c[1], a[0] - c[0]), 4.0 * math.atan(bulge)


def fitted_arc(s, at):
    """docs/adr/0709: a curved stair's end round its centre from its start by (risers − 1) × tread, in the core's steps
    (geom::arch::stair_fit_arc); the independent `curved_end` must agree within 10⁻⁹."""
    a, b = [(p["x"], p["y"]) for p in s["pts"]]
    c, r, a0, sweep = core_arc(a, b, s["bulges"][0])
    turn = -1.0 if sweep < 0 else 1.0
    sw = turn * ((s["risers"] - 1.0) * s["tread"]) / r
    exact = ac.curved_end(a, ac.arc_of(a, b, s["bulges"][0])[0], s["risers"], s["tread"], turn)
    if not (abs(sw) > 1e-9 and abs(sw) < 2 * math.pi - 1e-9):
        assert exact is None
        return refusal("invalid_stair", "Döner merdiven rıhtlara göre bitirilemiyor: rıhtlar yürüme çizgisinde tam bir turdan uzun. Yarıçapı büyütün, basamağı kısaltın ya da yüksekliği bölün.", f"{at}.fit")
    t = a0 + sw
    end, bulge = (c[0] + r * math.cos(t), c[1] + r * math.sin(t)), math.tan(sw / 4.0)
    assert exact and abs(end[0] - exact[0][0]) <= 1e-9 and abs(end[1] - exact[0][1]) <= 1e-9 and abs(bulge - exact[1]) <= 1e-9
    pts = [s["pts"][0], {"x": end[0], "y": end[1]}]
    return (pts, [bulge, 0.0]), (pts, [bulge, 0.0])


def fitted(s, at):
    if s.get("bulges"):
        return fitted_arc(s, at)
    pts = [(p["x"], p["y"]) for p in s["pts"]]
    land = 0.0 if s.get("winders") is not None else s.get("landing", s["width"])
    got = float_fit_end(pts, s["width"], s["risers"], s["tread"], land)
    exact = ac.fit_end(fpts(s["pts"]), F(s["width"]), s["risers"], F(s["tread"]), F(land))
    assert (got is None) == (exact is None), (got, exact)
    if got is None:
        return refusal("invalid_stair", "Son kol rıhtlara göre bitirilemiyor: rıhtlar son kola varmadan bitiyor. Son dönüşü başa yaklaştırın, rıht ekleyin ya da son kolu tıklanan yerde bitirin.", f"{at}.fit")
    assert abs(got[0] - float(exact[0])) <= 1e-9 and abs(got[1] - float(exact[1])) <= 1e-9, (got, exact)
    # The stored points (the core's floats) and the exact ones the warnings are reckoned on.
    return s["pts"][:-1] + [{"x": got[0], "y": got[1]}], s["pts"][:-1] + [{"x": exact[0], "y": exact[1]}]


def stairs_create(d, inp, conflict=False):
    if not inp["stairs"]:
        return refusal("no_objects", "Yazılacak merdiven verilmedi. En az bir merdivenin yürüme çizgisini ve ölçülerini verin.", "stairs"), None
    made, warnings = [], []
    for i, n in enumerate(inp["stairs"]):
        at = f"stairs[{i}]"
        r = points_not_finite(n["pts"], at) or next((not_finite("Büküm", f"{at}.bulges[{k}]") for k, b in enumerate(n.get("bulges") or []) if not math.isfinite(b)), None) or finite_each(
            [(n["width"], "width", "Genişlik"), (n.get("riserHeight", 0.0), "riserHeight", "Rıht yüksekliği"),
             (n["tread"], "tread", "Basamak derinliği"), (n.get("landing"), "landing", "Sahanlık"),
             (n.get("height"), "height", "Yükseklik"), (n.get("maxRiser"), "maxRiser", "En fazla rıht"),
             (n.get("cutHeight"), "cutHeight", "Kesme yüksekliği"), (n.get("post"), "post", "Merkez direği")], at)
        if r:
            return r, None
        height = None
        if n.get("heightFromLevel") is True:
            height = level_height(n, at)
            if isinstance(height, dict):
                return height, None
        design = designed(n, at, height)
        if "status" in design:
            return design, None
        risers, riser, high = design
        if n.get("cutHeight") is not None and n.get("cut") is not None:
            return refusal("invalid_stair", "Kesme çizgisi ya rıhtla (cut) ya yükseklikle (cutHeight) verilir; ikisini birden vermeyin.", f"{at}.cutHeight"), None
        s = stair_fields(n, risers, riser)
        r = stair_problem(s, at)
        if r:
            return r, None
        if n.get("cutHeight") is not None:
            r = positive(n["cutHeight"], "cutHeight", "Kesme yüksekliği", 100, "invalid_stair", at)
            if r:
                return r, None
            s["cut"] = int(min(max(math.floor(n["cutHeight"] / s["riserHeight"] + 1e-9), 1), s["risers"]))
        exact = s
        if n.get("fit") is True:
            pts = fitted(s, at)
            if isinstance(pts, dict):
                return pts, None
            if s.get("bulges"):
                (s["pts"], s["bulges"]), _ = pts
                exact = s
            else:
                s["pts"] = pts[0]
                exact = {**s, "pts": pts[1]}
            r = stair_problem(s, at)
            if r:
                return r, None
        r = level_check(s.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        warnings += stair_warnings(exact, at)
        if high is not None:
            warnings.append({"code": "stair_riser_high", "message": f"{s['risers']} rıhtla rıht {fixed(s['riserHeight'], 3)} m; en fazla {fixed(high, 3)} m verildi. Rıht sayısını artırın ya da boş bırakın (yükseklikten hesaplanır).", "path": at})
        made.append(s)
    return finish(inp, conflict, made, warnings)


def ramp_fields(n):
    r = {"pts": n["pts"], "width": n["width"], "rise": n["rise"]}
    for k in ("slope", "base", "baseOffset", "landing", "railings", "arch"):
        if n.get(k) is not None:
            r[k] = n[k]
    return r


def float_ramp_fit(pts, rise, slope, land):
    """The fitted ramp end in the core's floating-point steps (geom::arch::ramp_fit_end), so that the stored points
    are the document's bit for bit; `ramp_fit` in the drawing reference gives the exact point it lies within 1e-9 of."""
    eps = 1e-9
    n = len(pts)
    run = abs(rise) / (slope / 100.0)
    (px, py), (lx, ly) = pts[-2], pts[-1]
    length = js_hypot(lx - px, ly - py)
    ux, uy = (lx - px) / length, (ly - py) / length
    start = 0.0
    for (ax, ay), (bx, by) in zip(pts[:-2], pts[1:-1]):
        start += js_hypot(bx - ax, by - ay)
    reach = run + float(n) * land + start
    far = pts[:-1] + [(px + ux * reach, py + uy * reach)]
    at = [0.0]
    for (ax, ay), (bx, by) in zip(far, far[1:]):
        at.append(at[-1] + js_hypot(bx - ax, by - ay))
    total_far = at[-1]
    lands = []
    for k in range(1, n - 1):
        a, b = max(at[k] - land / 2.0, 0.0), min(at[k] + land / 2.0, total_far)
        if lands and a < lands[-1][1] + eps:
            lands[-1] = (lands[-1][0], max(lands[-1][1], b))
        else:
            lands.append((a, b))
    landed = 0.0
    for a, b in lands:
        landed += b - a
    total = run + landed
    past = lands[-1][1] if lands else 0.0
    if total - start <= eps or total < past - eps:
        return None
    t = total - start
    return (px + ux * t, py + uy * t)


def ramp_fitted(r, at):
    code, path = "invalid_ramp", f"{at}.fit"
    if r.get("slope") is None:
        return refusal(code, "Eğim verilmedi; son kol eğime göre bitirilemez. Eğimi verin ya da son kolu tıklanan yerde bitirin.", path)
    if r["rise"] == 0.0:
        return refusal(code, "Kot farkı sıfır; eğimli uzunluk yok, son kol eğime göre bitirilemez. Kot farkını verin ya da son kolu tıklanan yerde bitirin.", path)
    pts = [(p["x"], p["y"]) for p in r["pts"]]
    land = r.get("landing", r["width"])
    got = float_ramp_fit(pts, r["rise"], r["slope"], land)
    exact = ac.ramp_fit(fpts(r["pts"]), F(r["rise"]), F(r["slope"]), F(land))
    assert (got is None) == (exact is None), (got, exact)
    if got is None:
        return refusal(code, "Son kol eğime göre bitirilemiyor: eğimli uzunluk son kolun sahanlığı bitmeden doluyor. Son dönüşü başa yaklaştırın ya da son kolu tıklanan yerde bitirin.", path)
    assert abs(got[0] - float(exact[0])) <= 1e-9 and abs(got[1] - float(exact[1])) <= 1e-9, (got, exact)
    return r["pts"][:-1] + [{"x": got[0], "y": got[1]}], r["pts"][:-1] + [{"x": exact[0], "y": exact[1]}]


def float_ramp_landings(pts, rise, slope, land, max_run, fit):
    """docs/adr/0723 §1, written from the ADR: a straight corner `max_run` and half a landing past the start of each
    sloped run that is longer than `max_run` (landings at every inner corner, those that touch made one); with `fit`
    the last point is moved again first, as `float_ramp_fit` does."""
    import math
    eps = 1e-9
    pts = [tuple(p) for p in pts]
    for _ in range(1000):
        if fit:
            end = float_ramp_fit(pts, rise, slope, land)
            if end is not None:
                pts[-1] = end
        at = [0.0]
        for a, b in zip(pts, pts[1:]):
            at.append(at[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
        length = at[-1]
        lands = []
        for c in at[1:-1]:
            a, b = max(c - land / 2.0, 0.0), min(c + land / 2.0, length)
            if lands and a < lands[-1][1] + eps:
                lands[-1][1] = max(lands[-1][1], b)
            else:
                lands.append([a, b])
        start, cut = 0.0, None
        for a, b in lands + [[length, length]]:
            if a - start > max_run + eps and start + max_run + land / 2.0 < a - eps:
                cut = start + max_run + land / 2.0
                break
            start = b
        if cut is None:
            return pts
        k = next((i for i, c in enumerate(at) if c > cut), len(pts) - 1)
        t = (cut - at[k - 1]) / (at[k] - at[k - 1])
        a, b = pts[k - 1], pts[k]
        pts.insert(max(k, 1), (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    return pts


def ramps_create(d, inp, conflict=False):
    if not inp["ramps"]:
        return refusal("no_objects", "Yazılacak rampa verilmedi. En az bir rampanın orta çizgisini ve ölçülerini verin.", "ramps"), None
    made, warnings = [], []
    for i, n in enumerate(inp["ramps"]):
        at = f"ramps[{i}]"
        r = points_not_finite(n["pts"], at) or finite_each(
            [(n["width"], "width", "Genişlik"), (n["rise"], "rise", "Yükseklik"), (n.get("slope"), "slope", "Eğim"),
             (n.get("base"), "base", "Başlangıç kotu"), (n.get("baseOffset"), "baseOffset", "Kata göre başlangıç kotu"),
             (n.get("landing"), "landing", "Sahanlık")], at)
        if r:
            return r, None
        if n.get("base") is not None and n.get("baseOffset") is not None:
            return refusal("invalid_ramp", BOTH_BASES, f"{at}.baseOffset"), None
        f = ramp_fields(n)
        r = ramp_problem(f, at)
        if r:
            return r, None
        exact = f
        if n.get("fit") is True:
            pts = ramp_fitted(f, at)
            if isinstance(pts, dict):
                return pts, None
            f["pts"] = pts[0]
            exact = {**f, "pts": pts[1]}
            r = ramp_problem(f, at)
            if r:
                return r, None
        if n.get("maxRun") is not None:
            m = n["maxRun"]
            if not (m > 0.0 and m <= 100.0):
                return refusal("invalid_ramp", f"En uzun kol 0'dan büyük ve en çok 100 m olmalı; {str(int(m)) if float(m).is_integer() else repr(float(m))} verildi.", f"{at}.maxRun"), None
            got = float_ramp_landings([(p["x"], p["y"]) for p in f["pts"]], f["rise"], f.get("slope"), f.get("landing", f["width"]), m, n.get("fit") is True)
            f["pts"] = [{"x": x, "y": y} for x, y in got]
            exact = {**exact, "pts": f["pts"]}
            r = ramp_problem(f, at)
            if r:
                return r, None
        r = level_check(f.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        level_bound(f)
        warnings += ramp_warnings(exact, at)
        made.append(f)
    return finish(inp, conflict, made, warnings)


def beam_fields(n):
    """A beam as the document keeps it (docs/adr/8041 §1): its axis and sizes; its justification, offset, number,
    material and level only when not their defaults."""
    f = {"pts": n["pts"], "width": n["width"], "height": n["height"]}
    if n.get("justify", "center") != "center":
        f["justify"] = n["justify"]
    if n.get("offset") is not None and n["offset"] != 0.0:
        f["offset"] = n["offset"]
    # Its role and its base over its storey's floor (docs/adr/8041 §3).
    if n.get("role", "beam") != "beam":
        f["role"] = n["role"]
    if n.get("baseOffset") is not None:
        f["baseOffset"] = n["baseOffset"]
    # A rail's type and name (docs/adr/8070 §8).
    for k in ("tag", "material", "member"):
        if n.get(k) is not None:
            f[k] = n[k]
    # A sloped member's rise (ADR 8130); 0 is level, not kept.
    if n.get("rise") is not None and n["rise"] != 0.0:
        f["rise"] = n["rise"]
    # A profile's covering (ADR 8173).
    if n.get("covering") is not None:
        f["covering"] = n["covering"]
    if n.get("arch"):
        f["arch"] = n["arch"]
    return f


def beam_problem(f, path):
    """BeamFields::problem's rule and words, in its order."""
    pts = f["pts"]
    if not 2 <= len(pts) <= 1000:
        return refusal("invalid_beam", f"Kirişin ekseni en az iki, en çok 1000 noktadır; {len(pts)} verildi.", f"{path}.pts")
    if any(a == b for a, b in zip(pts, pts[1:])):
        return refusal("invalid_beam", "Kirişin ekseninde art arda iki aynı nokta var; birini kaldırın.", f"{path}.pts")
    w, h, o = f["width"], f["height"], f.get("offset", 0.0)
    if not (math.isfinite(w) and 0 < w <= 3.0):
        return refusal("invalid_beam", f"Kirişin genişliği {num(w)}; sıfırdan büyük, en çok 3 m olmalı.", f"{path}.width")
    if not (math.isfinite(h) and 0 < h <= 5.0):
        return refusal("invalid_beam", f"Kirişin yüksekliği {num(h)}; sıfırdan büyük, en çok 5 m olmalı.", f"{path}.height")
    # A footing sits at its base under its storey's floor (docs/adr/8172): it hangs from no slab.
    footing = f.get("role") in ("padFooting", "stripFooting")
    if footing and f.get("baseOffset") is None:
        return refusal("invalid_beam", "Temelin kattan yüksekliği verilmeli: temel, katın tabanının altında kendi tabanına "
                                       "oturur.", f"{path}.baseOffset")
    b = f.get("baseOffset")
    if b is not None:
        if not (math.isfinite(b) and abs(b) <= 10.0):
            return refusal("invalid_beam", f"Kirişin kattan yüksekliği {num(b)}; en çok ±10 m olmalı.", f"{path}.baseOffset")
        if o != 0.0:
            return refusal("invalid_beam", "Kattan yüksekliği olan kirişin kot farkı olmaz: biri ya da öbürü verilir.", f"{path}.offset")
    if not (math.isfinite(o) and abs(o) <= 10.0):
        return refusal("invalid_beam", f"Kirişin kot farkı {num(o)}; en çok ±10 m olmalı.", f"{path}.offset")
    # A rail is a beam's, not a lintel's or a bond beam's (docs/adr/8070 §8).
    if f.get("member") is not None:
        r = member_problem(f["member"], "invalid_beam", path)
        if r:
            return r
        if footing:
            return refusal("invalid_beam", "Temel eleman (kayıt) olamaz; türü Kiriş olmalı.", f"{path}.member")
        if f.get("role", "beam") != "beam":
            return refusal("invalid_beam", "Lento ve hatıl eleman (kayıt) olamaz; türü Kiriş olmalı.", f"{path}.member")
    # A profile (ADR 8173): a beam's band covering a wall, at its base; no member, lintel, bond beam or footing.
    c = f.get("covering")
    if c is not None:
        r = covering_problem(c, path)
        if r:
            return r
        if f.get("member") is not None:
            return refusal("invalid_beam", "Profil eleman (kayıt) olamaz: biri ya da öbürü verilir.", f"{path}.covering")
        if f.get("role", "beam") != "beam":
            return refusal("invalid_beam", "Lento, hatıl ve temel profil olamaz; profilin türü Kiriş olmalı.", f"{path}.covering")
        if f.get("baseOffset") is None:
            return refusal("invalid_beam", "Profilin kattan yüksekliği verilmeli: profil katın döşemesinden o kadar yukarıda "
                                           "durur.", f"{path}.baseOffset")
    # A sloped member (ADR 8130): a member's alone, on a straight axis; never 0, at most ±10 m.
    r = f.get("rise")
    if r is not None:
        if not (math.isfinite(r) and r != 0.0 and abs(r) <= 10.0):
            return refusal("invalid_beam", f"Elemanın yükselmesi {num(r)}; sıfırdan farklı, en çok ±10 m olmalı (düz eleman "
                                           "yükselmesizdir).", f"{path}.rise")
        if f.get("member") is None:
            return refusal("invalid_beam", "Yalnız eleman eğimli olur (kayıt, mertek, payanda); çerçevenin kirişi, lento ve hatıl "
                                           "düzdür. Önce türünü Kayıt yapın.", f"{path}.rise")
        if len(pts) != 2:
            return refusal("invalid_beam", f"Eğimli eleman düz bir eksendir: iki noktası olur; {len(pts)} noktası var.", f"{path}.rise")
    for k in ("tag", "material"):
        v = f.get(k)
        if v is not None and (not v.strip() or v.strip() != v or any(ord(ch) < 32 or 127 <= ord(ch) < 160 for ch in v) or len(v) > 120):
            return refusal("invalid_beam", "Boş, kenarı boşluklu ya da denetim karakterli metin yazılmaz; en çok 120 karakter.", f"{path}.{k}")
    return None


def beams_create(d, inp, conflict=False):
    if not inp["beams"]:
        return refusal("no_objects", "Yazılacak kiriş verilmedi. En az bir kirişin eksenini ve ölçülerini verin.", "beams"), None
    made = []
    for i, n in enumerate(inp["beams"]):
        at = f"beams[{i}]"
        r = points_not_finite(n["pts"], at) or finite_each(
            [(n["width"], "width", "Genişlik"), (n["height"], "height", "Yükseklik"), (n.get("offset"), "offset", "Kot farkı"),
             (n.get("baseOffset"), "baseOffset", "Kattan yükseklik"), (n.get("rise"), "rise", "Yükselme")], at)
        if r:
            return r, None
        f = beam_fields(n)
        r = beam_problem(f, at) or level_check(f.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        made.append(f)
    return finish(inp, conflict, made, [])


def roof_fields(n):
    """A roof as the document keeps it (docs/adr/8044 §1): its eaves and slopes; its offset, thickness, overhang,
    covering and level only when given (the offset not when 0)."""
    f = {"pts": n["pts"], "slopes": n["slopes"]}
    if n.get("offset") is not None and n["offset"] != 0.0:
        f["offset"] = n["offset"]
    for k in ("thickness", "overhang", "material", "gutter", "snowGuard"):
        if n.get(k) is not None:
            f[k] = n[k]
    if n.get("parts"):
        f["parts"] = n["parts"]
    if n.get("arch"):
        f["arch"] = n["arch"]
    # Its layers top down (ADR 8071 §8), only when it has some.
    if n.get("layers"):
        f["layers"] = n["layers"]
    return f


# A roof's layer kinds top down (ADR 8071 §8), with their names in the interface.
ROOF_LAYERS = {"covering": "Kaplama", "battens": "Lata", "waterproofing": "Su yalıtımı", "boarding": "Kaplama tahtası",
               "insulation": "Isı yalıtımı", "rafters": "Mertek"}


def roof_layers_problem(f, path):
    """A roof's layers' rule and words (ADR 8071 §8): its thickness theirs, not given; each a thickness above 0 and at
    most 1 m, the kinds once each top down in their order, a material neither blank nor edged with spaces; together at
    most 2 m."""
    layers = f.get("layers") or []
    if not layers:
        return None
    if f.get("thickness") is not None:
        return refusal("invalid_roof", "Katmanlı çatının kalınlığı katmanlarının toplamıdır; kalınlığı ayrıca vermeyin.",
                       f"{path}.thickness")
    order = list(ROOF_LAYERS)
    for i, lay in enumerate(layers):
        t = lay["thickness"]
        if not (math.isfinite(t) and 0 < t <= 1.0):
            return refusal("invalid_roof", f"{ROOF_LAYERS[lay['kind']]} katmanının kalınlığı sıfırdan büyük, en çok 1 m "
                                           f"olmalı; {num(t)} verildi.", f"{path}.layers[{i}].thickness")
        if i and order.index(layers[i - 1]["kind"]) >= order.index(lay["kind"]):
            return refusal("invalid_roof", "Çatının katmanları yukarıdan aşağı kaplama, lata, su yalıtımı, kaplama tahtası, "
                                           "ısı yalıtımı, mertek sırasıyla ve her biri bir kez verilir.",
                           f"{path}.layers[{i}].kind")
        m = lay.get("material")
        if m is not None and (not m.strip() or m.strip() != m or len(m) > 120):
            return refusal("invalid_roof", "Katmanın malzemesi boş ya da kenarı boşluklu olamaz; en çok 120 karakter.",
                           f"{path}.layers[{i}].material")
    total = sum(lay["thickness"] for lay in layers)
    if total > 2.0:
        return refusal("invalid_roof", f"Çatının katmanları toplam en çok 2 m olur; {num(total)} verildi.", f"{path}.layers")
    return None


PART_WHOSE = {"chimney": "Duman bacasının", "vent": "Hava bacasının", "window": "Çatı penceresinin",
              "downpipe": "İniş borusunun"}


def roof_parts_not_finite(parts, at):
    """A part's place, then its width, depth, turn and rise, as the command checks them (docs/adr/8044 §6)."""
    for k, part in enumerate(parts or []):
        path = f"{at}.parts[{k}]"
        whose = PART_WHOSE[part["kind"]]
        r = point_not_finite(part["at"], whose, f"{path}.at")
        if r:
            return r
        for field, what in (("width", "eni"), ("depth", "derinliği"), ("rotation", "dönüşü"), ("rise", "yüksekliği")):
            v = part.get(field)
            if v is not None and not math.isfinite(v):
                return not_finite(f"{whose} {what}", f"{path}.{field}")
    return None


def roof_parts_problem(parts, path):
    """RoofFields::problem's rule for its parts, in its order (docs/adr/8044 §6)."""
    if len(parts) > 100:
        return refusal("invalid_roof", f"Bir çatıda en çok 100 baca ya da pencere olur; {len(parts)} verildi.", f"{path}.parts")
    for i, part in enumerate(parts):
        whose = PART_WHOSE[part["kind"]]
        for field, words in (("width", "eni"), ("depth", "derinliği")):
            v = part[field]
            if not (math.isfinite(v) and 0 < v <= 10.0):
                return refusal("invalid_roof", f"{whose} {words} {num(v)}; sıfırdan büyük, en çok 10 m olmalı.",
                               f"{path}.parts[{i}].{field}")
        r = part.get("rise")
        if r is not None and part["kind"] == "window":
            return refusal("invalid_roof", "Çatı penceresi çatının düzlemindedir; yüksekliği verilmez.", f"{path}.parts[{i}].rise")
        if r is not None and part["kind"] == "downpipe":
            return refusal("invalid_roof", "İniş borusu oluktan zemine iner; yüksekliği verilmez.", f"{path}.parts[{i}].rise")
        if r is not None and not (math.isfinite(r) and abs(r) <= 10.0):
            return refusal("invalid_roof", f"{whose} yüksekliği {num(r)}; en çok ±10 m olmalı.", f"{path}.parts[{i}].rise")
    return None


def even_odd(ring, p):
    odd = False
    n = len(ring)
    for i in range(n):
        a, b = ring[i], ring[(i + 1) % n]
        if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
            odd = not odd
    return odd


def convex_holds(ring, p, eps=1e-9):
    n = len(ring)
    return all((float(ring[(i + 1) % n][0]) - float(ring[i][0])) * (p[1] - float(ring[i][1]))
               - (float(ring[(i + 1) % n][1]) - float(ring[i][1])) * (p[0] - float(ring[i][0])) >= -eps for i in range(n))


def seg_dist(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    l2 = dx * dx + dy * dy
    t = min(1.0, max(0.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2)) if l2 > 0 else 0.0
    return math.hypot(a[0] + dx * t - p[0], a[1] + dy * t - p[1])


def roof_parts_placed(f, path):
    """A chimney's or a vent's middle inside the eaves; a window's middle on a face and its outline wholly in it, its
    width along the face's eaves and its depth down the fall line over √(1 + slope²) in plan (docs/adr/8044 §6)."""
    pts = [(F(p["x"]), F(p["y"])) for p in f["pts"]]
    faces = None
    for k, part in enumerate(f.get("parts", [])):
        at = (float(part["at"]["x"]), float(part["at"]["y"]))
        whose = PART_WHOSE[part["kind"]]
        where = f"{path}.parts[{k}].at"
        if part["kind"] == "downpipe":
            # Hung off the gutter (docs/adr/8044 §8): outside the eaves, within the gutter's width and its own half of a
            # sloping eaves edge.
            g = f.get("gutter")
            if g is None:
                return refusal("invalid_roof", "İniş borusu oluğa bağlanır; çatının oluğu yok. Önce çatıya oluk verin.", where)
            fp = [(float(x), float(y)) for x, y in pts]
            n = len(fp)
            near = min((seg_dist(at, fp[i], fp[(i + 1) % n]) for i in range(n) if f["slopes"][i] is not None),
                       default=math.inf)
            if (near > 1e-9 and even_odd(fp, at)) or near > g + part["width"] / 2.0 + 1e-9:
                return refusal("invalid_roof", "İniş borusunun ortası oluğun altında değil; boruyu eğimli bir saçağın dışına, "
                                               "oluğun altına koyun.", where)
            continue
        if part["kind"] != "window":
            if not even_odd([(float(x), float(y)) for x, y in pts], at):
                return refusal("invalid_roof", f"{whose} ortası saçak çizgisinin dışında; bacayı çatının üstüne koyun.", where)
            continue
        if faces is None:
            faces = roof_core.faces(pts, f["slopes"]) or []
            ring, edges = roof_core.ccw(pts, f["slopes"])
        face = next((x for x in faces if convex_holds(x["ring"], at)), None)
        if face is None:
            return refusal("invalid_roof", "Çatı penceresinin ortası hiçbir çatı yüzünün üstünde değil (düz çatıda pencere "
                                           "konmaz).", where)
        kk = next(j for j, e in enumerate(edges) if e[0] == face["edge"])
        a, b = ring[kk], ring[(kk + 1) % len(ring)]
        l = math.hypot(float(b[0] - a[0]), float(b[1] - a[1]))
        along = (float(b[0] - a[0]) / l, float(b[1] - a[1]) / l)
        up = (-along[1], along[0])
        s = float(face["slope"]) / 100.0
        hw, hd = part["width"] / 2.0, part["depth"] / math.hypot(1.0, s) / 2.0
        corners = [(at[0] + along[0] * sa * hw + up[0] * sd * hd, at[1] + along[1] * sa * hw + up[1] * sd * hd)
                   for sa, sd in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        if not all(convex_holds(face["ring"], q) for q in corners):
            return refusal("invalid_roof", "Çatı penceresi tek bir yüzün içinde kalmalı: kırmaya, mahyaya, dereye ya da "
                                           "saçağa taşıyor.", where)
    return None


def roof_problem(f, path):
    """RoofFields::problem's rule and words, in its order; then the command's: an area, no crossing, two edges in one
    line sloping alike."""
    pts, slopes = f["pts"], f["slopes"]
    n = len(pts)
    if not 3 <= n <= 1000:
        return refusal("invalid_roof", f"Çatının saçak çizgisi en az üç, en çok 1000 noktadır; {n} verildi.", f"{path}.pts")
    if any(pts[i] == pts[(i + 1) % n] for i in range(n)):
        return refusal("invalid_roof", "Çatının saçak çizgisinde art arda iki aynı nokta var; birini kaldırın.", f"{path}.pts")
    if len(slopes) != n:
        return refusal("invalid_roof", f"Çatının her kenarının bir eğimi (ya da kalkanı) olur: {n} kenar, {len(slopes)} eğim verildi.",
                       f"{path}.slopes")
    for x in slopes:
        if x is not None and not (math.isfinite(x) and 0 < x <= 500.0):
            return refusal("invalid_roof", f"Çatının eğimi %{num(x)}; sıfırdan büyük, en çok %500 olmalı (kalkan: eğimsiz).",
                           f"{path}.slopes")
    o = f.get("offset", 0.0)
    if not (math.isfinite(o) and abs(o) <= 10.0):
        return refusal("invalid_roof", f"Çatının kot farkı {num(o)}; en çok ±10 m olmalı.", f"{path}.offset")
    t = f.get("thickness")
    if t is not None and not (math.isfinite(t) and 0 < t <= 2.0):
        return refusal("invalid_roof", f"Çatının kalınlığı {num(t)}; sıfırdan büyük, en çok 2 m olmalı.", f"{path}.thickness")
    h = f.get("overhang")
    if h is not None and not (math.isfinite(h) and 0 <= h <= 5.0):
        return refusal("invalid_roof", f"Çatının saçağı {num(h)}; sıfırla 5 m arasında olmalı.", f"{path}.overhang")
    g = f.get("gutter")
    if g is not None and not (math.isfinite(g) and 0 < g <= 0.5):
        return refusal("invalid_roof", f"Çatının oluğu {num(g)}; sıfırdan büyük, en çok 0.5 m olmalı.", f"{path}.gutter")
    d = f.get("snowGuard")
    if d is not None and not (math.isfinite(d) and 0 <= d <= 2.0):
        return refusal("invalid_roof", f"Kar siperliğinin saçaktan uzaklığı {num(d)}; sıfırla 2 m arasında olmalı.",
                       f"{path}.snowGuard")
    r = roof_parts_problem(f.get("parts", []), path)
    if r:
        return r
    v = f.get("material")
    if v is not None and (not v.strip() or v.strip() != v or any(ord(ch) < 32 or 127 <= ord(ch) < 160 for ch in v) or len(v) > 120):
        return refusal("invalid_roof", "Boş, kenarı boşluklu ya da denetim karakterli metin yazılmaz; en çok 120 karakter.",
                       f"{path}.material")
    r = roof_layers_problem(f, path)
    if r:
        return r
    # The command's own (docs/adr/8044 §2, 8071 §10): an area; no crossing (an eaves line turning in, an L or a T, is
    # drawn by its straight skeleton); two edges running on in one line slope alike, else the roof would step.
    xs = [(F(p["x"]), F(p["y"])) for p in pts]
    a2 = sum(xs[i][0] * xs[(i + 1) % n][1] - xs[(i + 1) % n][0] * xs[i][1] for i in range(n))
    if a2 == 0:
        return refusal("invalid_roof", "Saçak çizgisinin alanı yok: noktalar bir doğru üzerinde.", f"{path}.pts")
    if eaves_cross(xs):
        return refusal("invalid_roof", "Saçak çizgisi kendini kesiyor; kesişmeyen bir çizgi çizin.", f"{path}.pts")
    slopes = f["slopes"]
    for i in range(n):
        a, b, c = xs[i - 1], xs[i], xs[(i + 1) % n]
        straight = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) == 0
                    and (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) > 0)
        if straight and slopes[i - 1] != slopes[i]:
            return refusal("invalid_roof", "Saçak çizgisinde aynı doğru üzerindeki iki kenarın eğimi farklı (ya da biri "
                                           "kalkan); çatı orada basamak yapardı. İki kenarın eğimini eşitleyin ya da "
                                           "aradaki noktayı kaldırın.", f"{path}.pts")
    return roof_parts_placed(f, path)


def eaves_cross(xs):
    """Whether two edges of the closed line cross or touch beyond the corner they share, exactly (fractions);
    neighbours only by folding back over each other."""
    n = len(xs)

    def side(a, b, c):
        o = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        return (o > 0) - (o < 0)

    def on(a, b, c):
        return min(a[0], b[0]) <= c[0] <= max(a[0], b[0]) and min(a[1], b[1]) <= c[1] <= max(a[1], b[1])

    for i in range(n):
        for j in range(i + 1, n):
            a, b = xs[i], xs[(i + 1) % n]
            c, d = xs[j], xs[(j + 1) % n]
            if j == i + 1 or (i == 0 and j == n - 1):
                shared, fa, fb = (b, a, d) if j == i + 1 else (a, b, c)
                back = (fa[0] - shared[0]) * (fb[0] - shared[0]) + (fa[1] - shared[1]) * (fb[1] - shared[1])
                if side(fa, shared, fb) == 0 and back > 0:
                    return True
                continue
            d1, d2, d3, d4 = side(c, d, a), side(c, d, b), side(a, b, c), side(a, b, d)
            if ((d1 * d2 < 0 and d3 * d4 < 0) or (d1 == 0 and on(c, d, a)) or (d2 == 0 and on(c, d, b))
                    or (d3 == 0 and on(a, b, c)) or (d4 == 0 and on(a, b, d))):
                return True
    return False


def roofs_create(d, inp, conflict=False):
    if not inp["roofs"]:
        return refusal("no_objects", "Yazılacak çatı verilmedi. En az bir çatının saçak çizgisini ve kenarlarının eğimini verin.",
                       "roofs"), None
    made = []
    for i, n in enumerate(inp["roofs"]):
        at = f"roofs[{i}]"
        r = points_not_finite(n["pts"], at) or finite_each(
            [(n.get("offset"), "offset", "Kot farkı"), (n.get("thickness"), "thickness", "Kalınlık"),
             (n.get("overhang"), "overhang", "Saçak"), (n.get("gutter"), "gutter", "Oluk"),
             (n.get("snowGuard"), "snowGuard", "Kar siperliği")], at)
        if not r:
            for k, x in enumerate(n["slopes"]):
                if x is not None and not math.isfinite(x):
                    r = not_finite("Eğim", f"{at}.slopes[{k}]")
                    break
        r = r or roof_parts_not_finite(n.get("parts"), at)
        if r:
            return r, None
        f = roof_fields(n)
        r = roof_problem(f, at) or level_check(f.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        made.append(f)
    return finish(inp, conflict, made, [])


def railing_fields(n):
    """A railing as the document keeps it (docs/adr/8045 §3): its line, its height (1.10 m unless given, PAİY 38/1) and
    top rail's width (0.05 m unless given); whether it closes, its infill, gap, offset and level only when not their
    defaults (a gap given is kept even at PAİY 38/4's 0.10 m)."""
    f = {"pts": n["pts"]}
    if n.get("closed"):
        f["closed"] = True
    f["height"] = n["height"] if n.get("height") is not None else 1.1
    f["width"] = n["width"] if n.get("width") is not None else 0.05
    if n.get("infill", "balusters") != "balusters":
        f["infill"] = n["infill"]
    if n.get("gap") is not None:
        f["gap"] = n["gap"]
    if n.get("offset") is not None and n["offset"] != 0.0:
        f["offset"] = n["offset"]
    if n.get("arch"):
        f["arch"] = n["arch"]
    return f


def railing_problem(f, path):
    """RailingFields::problem's rule and words, in its order."""
    pts, closed = f["pts"], f.get("closed", False)
    least = 3 if closed else 2
    if not least <= len(pts) <= 1000:
        return refusal("invalid_railing", f"Korkuluğun çizgisi {'kapalıyken' if closed else 'açıkken'} en az {least}, en çok 1000 noktadır; {len(pts)} verildi.", f"{path}.pts")
    if any(a == b for a, b in zip(pts, pts[1:])) or (closed and pts[0] == pts[-1]):
        return refusal("invalid_railing", "Korkuluğun çizgisinde art arda iki aynı nokta var; birini kaldırın (kapalı korkuluğun ilk noktası sonda yinelenmez).", f"{path}.pts")
    h, w, o = f["height"], f["width"], f.get("offset", 0.0)
    if not (math.isfinite(h) and 0 < h <= 3.0):
        return refusal("invalid_railing", f"Korkuluğun yüksekliği {num(h)}; sıfırdan büyük, en çok 3 m olmalı.", f"{path}.height")
    if not (math.isfinite(w) and 0 < w <= 0.5):
        return refusal("invalid_railing", f"Korkuluğun küpeşte eni {num(w)}; sıfırdan büyük, en çok 0.5 m olmalı.", f"{path}.width")
    g = f.get("gap")
    if g is not None and not (math.isfinite(g) and 0 < g <= 1.0):
        return refusal("invalid_railing", f"Korkuluğun çubuk aralığı {num(g)}; sıfırdan büyük, en çok 1 m olmalı.", f"{path}.gap")
    if not (math.isfinite(o) and abs(o) <= 10.0):
        return refusal("invalid_railing", f"Korkuluğun kot farkı {num(o)}; en çok ±10 m olmalı.", f"{path}.offset")
    return None


def railings_create(d, inp, conflict=False):
    if not inp["railings"]:
        return refusal("no_objects", "Yazılacak korkuluk verilmedi. En az bir korkuluğun çizgisini verin.", "railings"), None
    made = []
    for i, n in enumerate(inp["railings"]):
        at = f"railings[{i}]"
        r = points_not_finite(n["pts"], at) or finite_each(
            [(n.get("height"), "height", "Yükseklik"), (n.get("width"), "width", "Küpeşte eni"), (n.get("gap"), "gap", "Çubuk aralığı"),
             (n.get("offset"), "offset", "Kot farkı")], at)
        if r:
            return r, None
        f = railing_fields(n)
        r = railing_problem(f, at) or level_check(f.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        made.append(f)
    return finish(inp, conflict, made, [])


def mass_fields(n):
    """A mass as the document keeps it (docs/adr/8178): its parts and height; its bottom only when not 0, its level
    and name when given."""
    f = {"parts": n["parts"], "height": n["height"]}
    if n.get("offset") is not None and n["offset"] != 0.0:
        f["offset"] = n["offset"]
    if n.get("arch"):
        f["arch"] = n["arch"]
    if n.get("name") is not None:
        f["name"] = n["name"]
    return f


def mass_problem(f, path):
    """MassFields::problem's rule and words, in its order (a ring's: a space's, `ring_problem_of`)."""
    if not f["parts"]:
        return refusal("invalid_mass", "Kütlenin oturumu yok: en az bir halka verin.", f"{path}.parts")
    for i, part in enumerate(f["parts"]):
        rings = [(part["outer"], f"{path}.parts[{i}].outer")]
        rings += [(h, f"{path}.parts[{i}].holes[{k}]") for k, h in enumerate(part.get("holes", []))]
        for ring, at in rings:
            n = len(ring["pts"])
            curved = any(b != 0.0 for b in (ring.get("bulges") or []))
            if n < 3 and not (n == 2 and curved):
                return refusal("invalid_mass", f"Kütlenin halkası en az üç köşedir; {n} verildi.", at)
    h, o, name = f["height"], f.get("offset", 0.0), f.get("name")
    if not (math.isfinite(h) and 0 < h <= 300.0):
        return refusal("invalid_mass", f"Kütlenin yüksekliği sıfırdan büyük, en çok 300 m olmalı; {num(h)} verildi.", f"{path}.height")
    if not (math.isfinite(o) and abs(o) <= 100.0):
        return refusal("invalid_mass", f"Kütlenin kata göre tabanı sonlu, en çok ±100 m olmalı; {num(o)} verildi.", f"{path}.offset")
    if name is not None and (not name.strip() or name.strip() != name or any(ord(ch) < 32 or 127 <= ord(ch) < 160 for ch in name) or len(name) > 80):
        return refusal("invalid_mass", "Kütlenin adı boş, kenarı boşluklu ya da denetim karakterli olamaz; en çok 80 karakter.", f"{path}.name")
    return None


def masses_create(d, inp, conflict=False):
    if not inp["masses"]:
        return refusal("no_objects", "Yazılacak kütle verilmedi. En az bir kütlenin oturumunu ve yüksekliğini verin.", "masses"), None
    made = []
    for i, n in enumerate(inp["masses"]):
        at = f"masses[{i}]"
        r = None
        for k, part in enumerate(n["parts"]):
            r = r or points_not_finite(part["outer"]["pts"], f"{at}.parts[{k}].outer")
            for h, hole in enumerate(part.get("holes", [])):
                r = r or points_not_finite(hole["pts"], f"{at}.parts[{k}].holes[{h}]")
        r = r or finite_each([(n.get("height"), "height", "Yükseklik"), (n.get("offset"), "offset", "Kot farkı")], at)
        if r:
            return r, None
        f = mass_fields(n)
        r = mass_problem(f, at) or level_check(f.get("arch"), f"{at}.arch.level")
        if r:
            return r, None
        made.append(f)
    return finish(inp, conflict, made, [])


CREATES = {GRIDS: ("grid", "grids", grids_create, "Aks"), COLUMNS: ("column", "columns", columns_create, "Kolon"),
           STAIRS: ("stair", "stairs", stairs_create, "Merdiven"), RAMPS: ("ramp", "ramps", ramps_create, "Rampa"),
           BEAMS: ("beam", "beams", beams_create, "Kiriş"), ROOFS: ("roof", "roofs", roofs_create, "Çatı"),
           RAILINGS: ("railing", "railings", railings_create, "Korkuluk"), MASSES: ("mass", "masses", masses_create, "Kütle")}


def extra_of(inp):
    return {k: inp[k] for k in ("color", "lineWeight") if k in inp}


def create_step(d, command, op, inp, non_finite=None, conflict=False, with_command=False):
    kind, plural, fn, _ = CREATES[command]
    result, made = fn(d, with_non_finite(inp, non_finite or {}), conflict)
    s = {"op": op}
    if with_command:
        s["command"] = command
    s["input"] = inp
    if non_finite:
        s["nonFinite"] = non_finite
    if made is None:
        s["result"] = result
        s["expect"] = {"ids": d.ids(), "revision": "same"}
        return s
    if op == "validate":
        s["result"] = {"status": "completed", "output": None, "warnings": result["warnings"]}
        s["expect"] = {"ids": d.ids(), "revision": "same"}
        return s
    # A grid system's column is (kind, fields), its grids `@k`: the k-th object made (ADR 0707).
    made = [m if isinstance(m, tuple) else (kind, m) for m in made]

    def named(f, ids):
        f = copy.deepcopy(f)
        if any(isinstance(g, str) and g.startswith("@") for g in f.get("grids") or []):
            f["grids"] = ["$any" if ids is None else uid_of(ids[int(g[1:])]) for g in f["grids"]]
        return f

    ents = [made_entity(k, inp["layerId"], named(f, None), extra_of(inp)) for k, f in made]
    if op == "plan":
        s["result"] = {"status": "completed", "output": {plural: ents, "revision": "$current"}, "warnings": result["warnings"]}
        s["within"] = 1e-9
        s["expect"] = {"ids": d.ids(), "revision": "same"}
        return s
    ids = list(range(d.next, d.next + len(made)))
    d.next += len(made)
    for i, (k, f) in zip(ids, made):
        d.objs[i] = (k, inp["layerId"], named(f, ids))
    s["result"] = {"status": "completed", "output": {"uids": ["$any"] * len(made), "ids": ids, "revision": "$current"},
                   "warnings": result["warnings"]}
    s["within"] = 1e-9
    s["expect"] = {"ids": d.ids(), "entities": {str(i): entity(d, i, extra_of(inp)) for i in ids},
                   "canUndo": True, "dirty": True, "revision": "changed"}
    return s


class Cases:
    def __init__(self):
        self.cases = []

    def add(self, name, steps):
        assert len(name) > 10, name
        assert name not in [c["name"] for c in self.cases], name
        self.cases.append({"name": name, "steps": steps})


def refusals(c, command, rows):
    for name, inp, kw in rows:
        c.add(name, [create_step(Drawing(), command, "execute", inp, **kw)])


def common_refusals(c, command, inp):
    refusals(c, command, [
        ("olmayan katman reddedilir", {**inp, "layerId": "yok"}, {}),
        ("katman grubu reddedilir", {**inp, "layerId": "pafta"}, {}),
        ("kilitli katman reddedilir", {**inp, "layerId": "kilitli"}, {}),
        ("geçersiz çizgi kalınlığı reddedilir", {**inp, "lineWeight": 120.0}, {}),
        ("geçersiz beklenen sürüm reddedilir", {**inp, "expectedRevision": "07"}, {}),
    ])
    d = Drawing()
    made = create_step(d, command, "execute", inp)
    stale = create_step(d, command, "execute", {**inp, "expectedRevision": "$prepared"}, conflict=True)
    c.add("sürüm değişince yazılmaz (çakışma)", [{"op": "captureRevision", "as": "prepared"}, made, stale])


def life(c, command, inp, name):
    """Doğrula, plan, yaz, geri al and the hidden layer for one input."""
    d = Drawing()
    c.add(f"{name}: doğrula yazmaz", [create_step(d, command, "validate", inp)])
    c.add(f"{name}: plan yazmadan gösterir", [create_step(Drawing(), command, "plan", inp)])
    d = Drawing()
    step = create_step(d, command, "execute", inp)
    c.add(f"{name}: yazılır ve geri alınır", [step, {"op": "undo", "returns": CREATES[command][3],
                                                    "expect": {"ids": IDS, "canUndo": False, "canRedo": True, "revision": "changed"}}])
    c.add(f"{name}: gizli katmana uyarıyla yazılır", [create_step(Drawing(), command, "execute", {**inp, "layerId": "gizli"})])

# ── Cases ──────────────────────────────────────────────────────────────────────────────────────────────────────


def grid_cases():
    c = Cases()
    one = {"layerId": "aks", "grids": [{"pts": [P(-2, 9), P(14, 9)], "label": "3"}]}
    life(c, GRIDS, one, "Etiketli tek aks")
    for name, inp in [
        ("etiketsiz aks çizimin son aksından sonrakini alır (C → D)", {"layerId": "aks", "grids": [{"pts": [P(18, -2), P(18, 12)]}]}),
        ("etiketsiz akslar birbirini izler (D, E)", {"layerId": "aks", "grids": [{"pts": [P(18, -2), P(18, 12)]}, {"pts": [P(24, -2), P(24, 12)]}]}),
        ("sayılı aksın ardındaki etiketsiz aks bir sonraki sayı", {"layerId": "aks", "grids": [{"pts": [P(-2, 9), P(14, 9)], "label": "9"}, {"pts": [P(-2, 14), P(14, 14)]}]}),
        ("seri: sağa 6, 6, 4.5 arayla A'dan", {"layerId": "aks", "series": {"from": P(0, -2), "to": P(0, 12), "spacings": [6.0, 6.0, 4.5], "side": "right", "start": "A"}}),
        ("seri: sola, etiketsiz, çizimin son aksından sonra", {"layerId": "aks", "series": {"from": P(-2, 8), "to": P(14, 8), "spacings": [3.0, 3.0]}}),
        ("seri I harfini atlar (H, J)", {"layerId": "aks", "series": {"from": P(40, 0), "to": P(40, 10), "spacings": [5.0], "start": "H"}}),
        ("seri Z'den AA'ya geçer", {"layerId": "aks", "series": {"from": P(40, 0), "to": P(40, 10), "spacings": [5.0], "start": "Z"}}),
        ("başında balonlu, 10 mm balonlu aks", {"layerId": "aks", "grids": [{"pts": [P(0, 30), P(10, 30)], "label": "X1", "bubbles": "start", "bubbleSize": 10.0}]}),
        ("yaylı aks (büküm 0.5)", {"layerId": "aks", "grids": [{"pts": [P(-5, 40), P(5, 40)], "bulges": [0.5, 0.0], "label": "R"}]}),
        ("katı ve tadilat durumuyla aks, rengi ve kalınlığıyla", {"layerId": "aks", "color": "#c03030", "lineWeight": 0.18, "grids": [{"pts": [P(0, 50), P(10, 50)], "label": "Z1", "arch": {"level": "zemin", "phase": "new"}}]}),
        ("aksla seri birlikte: seri aksın ardından sürer", {"layerId": "aks", "grids": [{"pts": [P(50, 0), P(50, 10)], "label": "M"}], "series": {"from": P(52, 0), "to": P(52, 10), "spacings": [2.0]}}),
    ]:
        c.add(name, [create_step(Drawing(), GRIDS, "execute", inp)])
    refusals(c, GRIDS, [
        ("aks ve seri verilmezse reddedilir", {"layerId": "aks"}, {}),
        ("sonsuz koordinat reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0), P(5, 0)], "label": "A"}]}, {"non_finite": {"grids[0].pts[1].x": "Infinity"}}),
        ("tek noktalı aks reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0)], "label": "A"}]}, {}),
        ("başı ve sonu aynı aks reddedilir", {"layerId": "aks", "grids": [{"pts": [P(1, 1), P(1, 1)], "label": "A"}]}, {}),
        ("boş etiket reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0), P(5, 0)], "label": "  "}]}, {}),
        ("sıfır balon çapı reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0), P(5, 0)], "label": "A", "bubbleSize": 0.0}]}, {}),
        ("tek bükümlü aks reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0), P(5, 0)], "label": "A", "bulges": [0.2]}]}, {}),
        ("sıfır aralıklı seri reddedilir", {"layerId": "aks", "series": {"from": P(0, 0), "to": P(0, 5), "spacings": [3.0, 0.0]}}, {}),
        ("eksi aralıklı seri reddedilir", {"layerId": "aks", "series": {"from": P(0, 0), "to": P(0, 5), "spacings": [-1.5]}}, {}),
        ("başı ve sonu aynı seri reddedilir", {"layerId": "aks", "series": {"from": P(2, 2), "to": P(2, 2), "spacings": [3.0]}}, {}),
        ("sonsuz aralık reddedilir", {"layerId": "aks", "series": {"from": P(0, 0), "to": P(0, 5), "spacings": [3.0]}}, {"non_finite": {"series.spacings[0]": "NaN"}}),
        ("olmayan kat reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0), P(5, 0)], "label": "A", "arch": {"level": "yok"}}]}, {}),
    ])
    common_refusals(c, GRIDS, one)
    return c.cases


def system_cases():
    """Aks ağı (ADR 0707): two families of grids at right angles, turned, with columns at their crossings."""
    c = Cases()
    base = {"origin": P(0, 20), "x": [6.0, 6.0, 4.5], "y": [5.0, 5.0]}
    turn = math.pi / 6
    cols = {"width": 0.3, "depth": 0.5, "fill": True, "tagStart": "S1"}
    life(c, GRIDS, {"layerId": "aks", "system": {**base, "columns": cols}}, "Kolonlu aks ağı")
    for name, inp in [
        ("aks ağı: 1–4 ve A–C, öntanımlı 1.5 m uzatma", {"layerId": "aks", "system": base}),
        ("30° döndürülmüş aks ağı", {"layerId": "aks", "system": {**base, "angle": turn}}),
        ("döndürülmüş ağın kolonları ağın açısıyla döner", {"layerId": "kolon", "system": {**base, "angle": turn, "columns": {"width": 0.4}}}),
        ("yuvarlak kolonlar kendi dönüşüyle, türüyle", {"layerId": "kolon", "system": {**base, "columns": {"shape": "round", "width": 0.5, "rotation": 0.25, "type": "C1"}}}),
        ("ilk adlar verilir: harfler x'te, sayılar y'de", {"layerId": "aks", "system": {**base, "xStart": "A", "yStart": "1", "columns": {"width": 0.3}}}),
        ("yalnız y aralıkları: x'te tek aks", {"layerId": "aks", "system": {"origin": P(40, 0), "y": [4.0, 4.0]}}),
        ("tek akslı iki aile: iki uzatma boyu aks", {"layerId": "aks", "system": {"origin": P(40, 30), "extension": 2.0}}),
        ("uzatma 0.5, başında balon, 10 mm balon", {"layerId": "aks", "system": {**base, "extension": 0.5, "bubbles": "start", "bubbleSize": 10.0}}),
        ("uzatma sıfırken akslar en dış akslarda biter", {"layerId": "aks", "system": {**base, "extension": 0.0}}),
        ("katı ve tadilat durumuyla ağ, renk ve kalınlıkla; kolonlar katla", {"layerId": "aks", "color": "#c03030", "lineWeight": 0.18, "system": {**base, "arch": {"level": "zemin", "phase": "new"}, "columns": {"width": 0.3}}}),
        ("aks ve seriyle birlikte: ağ en sonda", {"layerId": "aks", "grids": [{"pts": [P(50, 0), P(50, 10)], "label": "M"}], "series": {"from": P(52, 0), "to": P(52, 10), "spacings": [2.0]}, "system": {"origin": P(60, 0), "x": [3.0], "y": [3.0]}}),
        ("y ailesi H'den: I harfi atlanır", {"layerId": "aks", "system": {"origin": P(0, 60), "x": [5.0], "y": [3.0, 3.0, 3.0], "yStart": "H"}}),
        ("eğik başlangıç ve -90° dönüş", {"layerId": "aks", "system": {"origin": P(7.25, -3.5), "angle": -math.pi / 2, "x": [4.0], "y": [2.5, 2.5]}}),
    ]:
        c.add(name, [create_step(Drawing(), GRIDS, "execute", inp)])
    refusals(c, GRIDS, [
        ("ağın eksi aralığı reddedilir", {"layerId": "aks", "system": {**base, "x": [6.0, -1.0]}}, {}),
        ("ağın sıfır aralığı reddedilir", {"layerId": "aks", "system": {**base, "y": [0.0]}}, {}),
        ("ağın sonsuz aralığı reddedilir", {"layerId": "aks", "system": base}, {"non_finite": {"system.y[1]": "Infinity"}}),
        ("ağın sonsuz açısı reddedilir", {"layerId": "aks", "system": {**base, "angle": 0.5}}, {"non_finite": {"system.angle": "NaN"}}),
        ("ağın sonsuz başlangıcı reddedilir", {"layerId": "aks", "system": base}, {"non_finite": {"system.origin.x": "Infinity"}}),
        ("eksi uzatma reddedilir", {"layerId": "aks", "system": {**base, "extension": -1.0}}, {}),
        ("tek akslı yönde sıfır uzatma reddedilir", {"layerId": "aks", "system": {"origin": P(0, 0), "x": [3.0], "extension": 0.0}}, {}),
        ("boş ilk ad reddedilir", {"layerId": "aks", "system": {**base, "xStart": "  "}}, {}),
        ("sıfır balon çapı reddedilir", {"layerId": "aks", "system": {**base, "bubbleSize": 0.0}}, {}),
        ("sıfır kolon eni reddedilir", {"layerId": "aks", "system": {**base, "columns": {"width": 0.0}}}, {}),
        ("sonsuz kolon eni reddedilir", {"layerId": "aks", "system": {**base, "columns": {"width": 0.3}}}, {"non_finite": {"system.columns.width": "NaN"}}),
        ("boş kolon türü reddedilir", {"layerId": "aks", "system": {**base, "columns": {"width": 0.3, "type": " "}}}, {}),
        ("ağın olmayan katı reddedilir", {"layerId": "aks", "system": {**base, "arch": {"level": "yok"}}}, {}),
    ])
    common_refusals(c, GRIDS, {"layerId": "aks", "system": base})
    return c.cases


def radial_cases():
    """Eğrisel aks ağı (ADR 0725 §1): radial grids and arcs round a centre, with columns at their crossings; gapped
    grids (§5)."""
    c = Cases()
    base = {"center": P(0, 40), "turns": [math.pi / 6, math.pi / 6, math.pi / 6], "radius": 6.0, "rings": [4.0, 4.0]}
    cols = {"width": 0.3, "depth": 0.5, "fill": True, "tagStart": "S1"}
    life(c, GRIDS, {"layerId": "aks", "radial": {**base, "columns": cols}}, "Kolonlu eğrisel aks ağı")
    for name, inp in [
        ("eğrisel ağ: 1–4 radyal, A–C yay, öntanımlı 1.5 m uzatma", {"layerId": "aks", "radial": base}),
        ("ilk radyal 15°'de, saat yönünde dönen akslar", {"layerId": "aks", "radial": {**base, "angle": math.pi / 12, "turns": [-math.pi / 4, -math.pi / 4]}}),
        ("tek yay, dört radyal: yay iki uçta uzar", {"layerId": "aks", "radial": {"center": P(40, 0), "turns": [0.5, 0.5, 0.5], "radius": 8.0}}),
        ("tek radyal, üç yay: radyal yaylardan uzar", {"layerId": "aks", "radial": {"center": P(40, 30), "radius": 5.0, "rings": [3.0, 3.0]}}),
        ("uzatma ilk yaydan büyük: radyal merkezden başlar", {"layerId": "aks", "radial": {**base, "radius": 1.0, "extension": 2.5}}),
        ("tam tura yakın: yayın ucu kalan açının dörtte birinde kalır", {"layerId": "aks", "radial": {"center": P(0, 80), "turns": [math.pi / 6] * 11, "radius": 4.0, "rings": [3.0]}}),
        ("uzatma sıfırken akslar en dış akslarda biter", {"layerId": "aks", "radial": {**base, "extension": 0.0}}),
        ("ilk adlar verilir, başında balon, 10 mm balon", {"layerId": "aks", "radial": {**base, "radialStart": "R1", "arcStart": "H", "bubbles": "start", "bubbleSize": 10.0}}),
        ("kesik eğrisel ağ: akslar uçlarında 12 mm", {"layerId": "aks", "radial": {**base, "ends": 12.0}}),
        ("kolonlar radyal aksın yönüyle, üstüne verilen dönüşle", {"layerId": "kolon", "radial": {**base, "columns": {"width": 0.4, "rotation": 0.25}}}),
        ("yuvarlak kolonlar, katı ve tadilat durumuyla ağ", {"layerId": "aks", "radial": {**base, "arch": {"level": "zemin", "phase": "new"}, "columns": {"shape": "round", "width": 0.5}}}),
        ("L kolonlar sol alt köşeleriyle kesişimde", {"layerId": "kolon", "radial": {**base, "columns": {"shape": "lShape", "width": 0.6, "depth": 0.6, "legs": [0.25, 0.25], "anchor": "bottomLeft"}}}),
        ("aks ağıyla birlikte: eğrisel ağ en sonda", {"layerId": "aks", "system": {"origin": P(60, 0), "x": [3.0], "y": [3.0]}, "radial": {"center": P(80, 0), "turns": [0.4], "radius": 5.0}}),
        ("kesik aks: uçlarında 15 mm, ortası boş", {"layerId": "aks", "grids": [{"pts": [P(0, 60), P(20, 60)], "label": "K1", "ends": 15.0}]}),
        ("kesik seri ve kesik aks ağı", {"layerId": "aks", "series": {"from": P(30, 50), "to": P(30, 70), "spacings": [5.0], "start": "S", "ends": 10.0},
                                          "system": {"origin": P(50, 50), "x": [4.0], "y": [4.0], "ends": 8.0}}),
    ]:
        c.add(name, [create_step(Drawing(), GRIDS, "execute", inp)])
    refusals(c, GRIDS, [
        ("sıfır açı reddedilir", {"layerId": "aks", "radial": {**base, "turns": [0.5, 0.0]}}, {}),
        ("iki yöne dönen açılar reddedilir", {"layerId": "aks", "radial": {**base, "turns": [0.5, -0.5]}}, {}),
        ("tam tur ve ötesi reddedilir", {"layerId": "aks", "radial": {**base, "turns": [math.pi, math.pi]}}, {}),
        ("eksi yay aralığı reddedilir", {"layerId": "aks", "radial": {**base, "rings": [4.0, -1.0]}}, {}),
        ("sıfır yarıçap reddedilir", {"layerId": "aks", "radial": {**base, "radius": 0.0}}, {}),
        ("sonsuz yarıçap reddedilir", {"layerId": "aks", "radial": base}, {"non_finite": {"radial.radius": "Infinity"}}),
        ("sonsuz açı aralığı reddedilir", {"layerId": "aks", "radial": base}, {"non_finite": {"radial.turns[1]": "NaN"}}),
        ("sonsuz merkez reddedilir", {"layerId": "aks", "radial": base}, {"non_finite": {"radial.center.y": "-Infinity"}}),
        ("eksi uzatma reddedilir", {"layerId": "aks", "radial": {**base, "extension": -0.5}}, {}),
        ("tek yayda sıfır uzatma reddedilir", {"layerId": "aks", "radial": {"center": P(0, 0), "turns": [0.5], "radius": 5.0, "extension": 0.0}}, {}),
        ("boş ilk ad reddedilir", {"layerId": "aks", "radial": {**base, "arcStart": " "}}, {}),
        ("sıfır kesik uç reddedilir", {"layerId": "aks", "grids": [{"pts": [P(0, 0), P(5, 0)], "label": "A", "ends": 0.0}]}, {}),
        ("1000 mm'den uzun kesik uç reddedilir", {"layerId": "aks", "radial": {**base, "ends": 1200.0}}, {}),
        ("sonsuz kesik uç reddedilir", {"layerId": "aks", "series": {"from": P(0, 0), "to": P(0, 5), "spacings": [3.0], "ends": 5.0}}, {"non_finite": {"series.ends": "NaN"}}),
        ("eğrisel ağın kolonunda kolsuz L reddedilir", {"layerId": "aks", "radial": {**base, "columns": {"shape": "lShape", "width": 0.6}}}, {}),
        ("eğrisel ağın olmayan katı reddedilir", {"layerId": "aks", "radial": {**base, "arch": {"level": "yok"}}}, {}),
    ])
    common_refusals(c, GRIDS, {"layerId": "aks", "radial": base})
    return c.cases


def form_cases():
    """Kolonun hizası ve L kolon (ADR 0725 §2, §3): put by any of its box's nine points, an L by its legs."""
    c = Cases()
    one = col([{"at": P(3, 3), "width": 0.3, "depth": 0.5, "anchor": "bottomLeft"}])
    life(c, COLUMNS, one, "Sol alt köşesiyle konan kolon")
    for name, inp in [
        ("L kolon kollarıyla", col([{"at": P(4, 4), "shape": "lShape", "width": 0.6, "depth": 0.5, "legs": [0.25, 0.3]}])),
        ("L kolon üstüyle, dönük ve dolu", col([{"at": P(4, 4), "shape": "lShape", "width": 0.6, "depth": 0.6, "legs": [0.2, 0.2], "anchor": "top", "rotation": 0.5, "fill": True}])),
        ("akslara bağlı kolon sağ üst köşesiyle kesişimde (A-1)", col([{"grids": [uid_of(3), uid_of(1)], "width": 0.4, "anchor": "topRight"}])),
        ("yuvarlak kolon solundan", col([{"at": P(5, 5), "shape": "round", "width": 0.5, "anchor": "left"}])),
        ("kesişimlerde alt kenarlarıyla kolonlar", {"layerId": "kolon", "crossings": {"grids": [uid_of(1), uid_of(2), uid_of(3), uid_of(4)], "width": 0.3, "depth": 0.5, "anchor": "bottom"}}),
        ("dokuz noktanın hepsiyle kolonlar", col([{"at": P(float(k), 9.0), "width": 0.3, "depth": 0.5, "anchor": a} for k, a in enumerate(
            ["center", "left", "right", "bottom", "top", "bottomLeft", "bottomRight", "topLeft", "topRight"])])),
    ]:
        c.add(name, [create_step(Drawing(), COLUMNS, "execute", inp)])
    for name, inp in [
        ("aks ağının kolonları sol üst köşeleriyle", {"layerId": "aks", "system": {"origin": P(0, 20), "x": [6.0, 6.0], "y": [5.0], "columns": {"width": 0.3, "depth": 0.3, "anchor": "topLeft"}}}),
        ("aks ağının L kolonları", {"layerId": "aks", "system": {"origin": P(0, 20), "x": [6.0], "y": [5.0], "columns": {"shape": "lShape", "width": 0.5, "legs": [0.2, 0.2]}}}),
        ("aks ağında kalın kollu L reddedilir", {"layerId": "aks", "system": {"origin": P(0, 20), "x": [6.0], "y": [5.0], "columns": {"shape": "lShape", "width": 0.5, "legs": [0.5, 0.2]}}}),
    ]:
        c.add(name, [create_step(Drawing(), GRIDS, "execute", inp, with_command=True)])
    refusals(c, COLUMNS, [
        ("kolsuz L kolon reddedilir", col([{"at": P(0, 0), "shape": "lShape", "width": 0.5}]), {}),
        ("dikdörtgen kolonun kolu reddedilir", col([{"at": P(0, 0), "width": 0.5, "legs": [0.1, 0.1]}]), {}),
        ("sıfır kalın kol reddedilir", col([{"at": P(0, 0), "shape": "lShape", "width": 0.5, "legs": [0.0, 0.2]}]), {}),
        ("boyu kadar kalın kol reddedilir", col([{"at": P(0, 0), "shape": "lShape", "width": 0.6, "depth": 0.4, "legs": [0.4, 0.2]}]), {}),
        ("eni kadar kalın ikinci kol reddedilir", col([{"at": P(0, 0), "shape": "lShape", "width": 0.6, "depth": 0.4, "legs": [0.2, 0.6]}]), {}),
        ("eksi kol reddedilir", col([{"at": P(0, 0), "shape": "lShape", "width": 0.5, "legs": [0.2, -0.1]}]), {}),
        ("sonsuz kol reddedilir", col([{"at": P(0, 0), "shape": "lShape", "width": 0.5, "legs": [0.2, 0.2]}]), {"non_finite": {"columns[0].legs[1]": "Infinity"}}),
        ("kesişimlerde kolsuz L reddedilir", {"layerId": "kolon", "crossings": {"grids": [uid_of(1), uid_of(3)], "shape": "lShape", "width": 0.5}}, {}),
    ])
    common_refusals(c, COLUMNS, one)
    return c.cases


def norm_angle(a):
    r = math.fmod(a, 2 * math.pi)
    return r + 2 * math.pi if r < 0 else r


def mirrored_column(f, a, b):
    """A column mirrored across the line through `a` and `b` (ADR 0725 §2, §3): its point mirrored, its turn the
    mirror's less its own; a rectangle's or a circle's anchor flipped across its depth; an L a quarter turn less, its
    width and depth and its legs swapped, its anchor's halves swapped."""
    dx, dy = b["x"] - a["x"], b["y"] - a["y"]
    ll = dx * dx + dy * dy
    cos2, sin2 = (dx * dx - dy * dy) / ll, 2 * dx * dy / ll
    px, py = f["at"]["x"] - a["x"], f["at"]["y"] - a["y"]
    g = copy.deepcopy(f)
    g["at"] = P(a["x"] + cos2 * px + sin2 * py, a["y"] + sin2 * px - cos2 * py)
    rot = norm_angle(math.atan2(sin2, cos2) - f.get("rotation", 0.0))
    names = {"center": (0, 0), "left": (-1, 0), "right": (1, 0), "bottom": (0, -1), "top": (0, 1), "bottomLeft": (-1, -1),
             "bottomRight": (1, -1), "topLeft": (-1, 1), "topRight": (1, 1)}
    ux, uy = names[f.get("anchor", "center")]
    if f.get("shape") == "lShape":
        width, depth = f["width"], f.get("depth", f["width"])
        g["width"], g["depth"] = depth, width
        g["legs"] = [f["legs"][1], f["legs"][0]]
        rot = norm_angle(rot - math.pi / 2)
        ux, uy = uy, ux
    else:
        uy = -uy
    anchor = next(n for n, u in names.items() if u == (ux, uy))
    g.pop("anchor", None)
    if anchor != "center":
        g["anchor"] = anchor
    g.pop("rotation", None)
    if rot:
        g["rotation"] = rot
    return g


def form_edit_cases():
    """Mimari nesneyi düzenle with the anchor, the L and the gapped grid (ADR 0725 §2, §3, §5): set, swapped back, refused;
    a column tied to grids keeps its anchor where they cross; a mirror."""
    c = Cases()

    def with_column(**kw):
        d = Drawing()
        made = create_step(d, COLUMNS, "execute", col([{"at": P(3, 3), "width": 0.3, **kw}]), with_command=True)
        return d, made, d.next - 1

    def one(d, uids, op, **kw):
        return edit_step(d, "execute", {"uids": uids, "operation": op}, **kw)

    d, made, k = with_column(depth=0.5)
    c.add("Değiştir: kolonun hizası; yeri kalır, gövdesi kayar", [made, one(d, [uid_of(k)], {"kind": "set", "anchor": "bottomLeft"})])
    d, made, k = with_column(depth=0.5, anchor="topRight")
    c.add("Değiştir: ortaya dönen hiza yazılmaz", [made, one(d, [uid_of(k)], {"kind": "set", "anchor": "center"})])
    d, made, k = with_column(depth=0.5)
    c.add("Değiştir: dikdörtgen kolon L olur, kollarıyla", [made, one(d, [uid_of(k)], {"kind": "set", "shape": "lShape", "width": 0.6, "legs": [0.2, 0.25]})])
    d, made, k = with_column(depth=0.5, shape="lShape", legs=[0.2, 0.2])
    c.add("Değiştir: L kolon dikdörtgen olunca kolları kalkar", [made, one(d, [uid_of(k)], {"kind": "set", "shape": "rect"})])
    d, made, k = with_column(depth=0.5, shape="lShape", legs=[0.2, 0.2])
    c.add("Değiştir: L kolonun kolları ve dönüşü", [made, one(d, [uid_of(k)], {"kind": "set", "legs": [0.1, 0.15], "rotation": 1.0})])
    d = Drawing()
    c.add("Değiştir: aksı kesik yapar, null bütün aksa döndürür", [one(d, [uid_of(1)], {"kind": "set", "ends": 12.0}),
                                                                  one(d, [uid_of(1)], {"kind": "set", "ends": None})])
    d, made, k = with_column(grids=[uid_of(1), uid_of(3)], anchor="bottomLeft")
    c.add("akslara bağlı hizalı kolon aks taşınınca köşesiyle izler", [made, other_step(d, "cad.entities.transform",
          {"uids": [uid_of(1)], "transform": {"kind": "move", "dx": 1.5, "dy": 0.0}},
          lambda d: (d.objs.__setitem__(1, (d.objs[1][0], d.objs[1][1], dict(d.objs[1][2], pts=[P(1.5, -2), P(1.5, 12)]))), d.follow())[1], [1])])
    for name, kw, line in [
        ("aynalanan hizalı kolonun hizası boyunca döner", {"depth": 0.5, "anchor": "topLeft", "rotation": 0.5}, (P(10, 0), P(10, 10))),
        ("aynalanan L kolon çeyrek tur az döner, kolları değişir", {"depth": 0.5, "shape": "lShape", "width": 0.6, "legs": [0.2, 0.3], "anchor": "bottomRight"}, (P(10, 0), P(10, 10))),
        ("eğik eksende aynalanan L kolon", {"depth": 0.4, "shape": "lShape", "width": 0.7, "legs": [0.15, 0.25], "anchor": "top", "rotation": 0.3}, (P(0, 0), P(4, 3))),
    ]:
        d, made, k = with_column(**kw)

        def mirror(d, k=k, line=line):
            kind, ly, f = d.objs[k]
            d.objs[k] = (kind, ly, mirrored_column(f, *line))
            return []
        c.add(name, [made, other_step(d, "cad.entities.transform",
                                      {"uids": [uid_of(k)], "transform": {"kind": "mirror", "a": line[0], "b": line[1]}}, mirror, [k])])
    for name, inp, kw in [
        ("aksın kolu yok", {"uids": [uid_of(1)], "operation": {"kind": "set", "legs": [0.1, 0.1]}}, {}),
        ("merdivenin hizası yok", {"uids": [uid_of(8)], "operation": {"kind": "set", "anchor": "left"}}, {}),
        ("kolonun kesik ucu yok, aks ve kolon birlikte", {"uids": [uid_of(1)], "operation": {"kind": "set", "ends": 5.0, "anchor": "top"}}, {}),
        ("sıfır kesik uç reddedilir", {"uids": [uid_of(2)], "operation": {"kind": "set", "ends": 0.0}}, {}),
        ("sonsuz kesik uç reddedilir", {"uids": [uid_of(2)], "operation": {"kind": "set", "ends": 5.0}}, {"non_finite": {"operation.ends": "NaN"}}),
    ]:
        c.add(name, [edit_step(Drawing(), "execute", inp, **kw)])
    d, made, k = with_column(depth=0.5)
    c.add("dikdörtgen kolona kol reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "legs": [0.1, 0.1]})])
    d, made, k = with_column(depth=0.5)
    c.add("kolsuz L reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "shape": "lShape"})])
    d, made, k = with_column(depth=0.5, shape="lShape", legs=[0.2, 0.2])
    c.add("kalın kol reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "legs": [0.5, 0.2]})])
    d, made, k = with_column(depth=0.5, shape="lShape", legs=[0.2, 0.2])
    c.add("L kolon daralınca kalın kalan kol reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "width": 0.2})])
    d, made, k = with_column(depth=0.5, shape="lShape", legs=[0.2, 0.2])
    c.add("sonsuz kol reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "legs": [0.1, 0.1]}, non_finite={"operation.legs[0]": "Infinity"})])
    d, made, k = with_column(depth=0.5)
    c.add("Plan hizanın değişimini yazmadan gösterir", [made, edit_step(d, "plan", {"uids": [uid_of(k)], "operation": {"kind": "set", "anchor": "right"}})])
    return c.cases


def col(n, layer="kolon", **kw):
    return {"layerId": layer, "columns": n, **kw}


def column_cases():
    c = Cases()
    one = col([{"at": P(3, 3), "width": 0.3, "depth": 0.5}])
    life(c, COLUMNS, one, "Dikdörtgen kolon")
    for name, inp in [
        ("yuvarlak, dolu, etiketli ve türlü kolon", col([{"at": P(4, 4), "shape": "round", "width": 0.4, "fill": True, "tag": "S9", "type": "Betonarme"}])),
        ("döndürülmüş kolon", col([{"at": P(4, 4), "width": 0.3, "depth": 0.6, "rotation": 0.5}])),
        ("akslara bağlı kolon kesişimde durur, konumu harfli aks önce (A-1)", col([{"grids": [uid_of(3), uid_of(1)], "width": 0.4}])),
        ("akslara bağlı kolonun verilen merkezi kesişime gider (B-2)", col([{"at": P(6.1, 5.1), "grids": [uid_of(2), uid_of(4)], "width": 0.4}])),
        ("etiketsiz kolonlar başlangıç etiketinden artar, kendi etiketi olan atlanmaz", col([{"at": P(0, 0), "width": 0.3}, {"at": P(1, 0), "width": 0.3, "tag": "Ö"}, {"at": P(2, 0), "width": 0.3}], tagStart="S1")),
        ("aks kesişimlerinin hepsine kolon (paralel akslar atlanır)", {"layerId": "kolon", "crossings": {"grids": [uid_of(1), uid_of(2), uid_of(3), uid_of(4)], "width": 0.3, "depth": 0.5, "fill": True}, "tagStart": "S1"}),
        ("kesişimlerde yuvarlak kolon, aksın dışındaki kesişim atlanır", {"layerId": "kolon", "crossings": {"grids": [uid_of(7), uid_of(3), uid_of(5)], "shape": "round", "width": 0.5}}),
        ("tek kolon ve kesişimler birlikte", {"layerId": "kolon", "columns": [{"at": P(9, 9), "width": 0.25}], "crossings": {"grids": [uid_of(2), uid_of(4)], "width": 0.3}}),
        # Its material (docs/adr/8041 §2).
        ("çelik kolon", col([{"at": P(4, 4), "width": 0.3, "material": "Çelik"}])),
        # Dikme (docs/adr/8070 §8): a member of its type, of its own height.
        ("dikme: POST tipi, kendi yüksekliği ve malzemesiyle", col([{"at": P(4, 4), "width": 0.1, "depth": 0.1, "height": 2.4,
                                                                     "material": "Çelik", "member": {"predefined": "POST"}}])),
        ("kullanıcı tanımlı dikme adıyla", col([{"at": P(4, 4), "width": 0.12, "member": {"predefined": "USERDEFINED",
                                                                                            "name": "Pergola dikmesi"}}])),
        ("ara dikme: STUD tipi ve adı", col([{"at": P(4, 4), "width": 0.05, "depth": 0.1,
                                             "member": {"predefined": "STUD", "name": "Ara dikme"}}])),
        ("kendi yüksekliği olan kolon eleman değildir", col([{"at": P(4, 4), "width": 0.3, "height": 4.5}])),
        ("katlı dikme, katın yüksekliği", col([{"at": P(4, 4), "width": 0.1, "member": {"predefined": "POST"},
                                               "arch": {"level": "zemin"}}])),
        ("akslara bağlı dikme", col([{"grids": [uid_of(3), uid_of(1)], "width": 0.1, "member": {"predefined": "POST"}}])),
    ]:
        c.add(name, [create_step(Drawing(), COLUMNS, "execute", inp)])
    refusals(c, COLUMNS, [
        ("kolon ve kesişim verilmezse reddedilir", {"layerId": "kolon"}, {}),
        ("sonsuz en reddedilir", col([{"at": P(0, 0), "width": 0.3}]), {"non_finite": {"columns[0].width": "NaN"}}),
        ("sonsuz merkez reddedilir", col([{"at": P(0, 0), "width": 0.3}]), {"non_finite": {"columns[0].at.y": "-Infinity"}}),
        ("yeri verilmeyen kolon reddedilir", col([{"width": 0.3}]), {}),
        ("sıfır enli kolon reddedilir", col([{"at": P(0, 0), "width": 0.0}]), {}),
        ("tek aksa bağlanan kolon reddedilir", col([{"grids": [uid_of(1)], "width": 0.3}]), {}),
        ("aynı aksa iki kez bağlanan kolon reddedilir", col([{"grids": [uid_of(1), uid_of(1)], "width": 0.3}]), {}),
        ("boş etiketli kolon reddedilir", col([{"at": P(0, 0), "width": 0.3, "tag": " "}]), {}),
        ("boş malzemeli kolon reddedilir", col([{"at": P(0, 0), "width": 0.3, "material": ""}]), {}),
        ("kimlik olmayan aks reddedilir", col([{"grids": ["aks-a", uid_of(3)], "width": 0.3}]), {}),
        ("olmayan aks reddedilir", col([{"grids": [MISSING, uid_of(3)], "width": 0.3}]), {}),
        ("aks olmayan nesne reddedilir", col([{"grids": [uid_of(1), uid_of(6)], "width": 0.3}]), {}),
        ("paralel akslar reddedilir", col([{"grids": [uid_of(1), uid_of(2)], "width": 0.3}]), {}),
        ("tek akslı kesişim isteği reddedilir", {"layerId": "kolon", "crossings": {"grids": [uid_of(1)], "width": 0.3}}, {}),
        ("kesişimde aks olmayan nesne reddedilir", {"layerId": "kolon", "crossings": {"grids": [uid_of(1), uid_of(8)], "width": 0.3}}, {}),
        ("olmayan kat reddedilir", col([{"at": P(0, 0), "width": 0.3, "arch": {"level": "yok"}}]), {}),
        # docs/adr/8070 §8.
        ("NOTDEFINED dikmenin tipi değildir", col([{"at": P(0, 0), "width": 0.1, "member": {"predefined": "NOTDEFINED"}}]), {}),
        ("küçük harfli eleman tipi reddedilir", col([{"at": P(0, 0), "width": 0.1, "member": {"predefined": "post"}}]), {}),
        ("adsız kullanıcı tanımlı dikme reddedilir", col([{"at": P(0, 0), "width": 0.1, "member": {"predefined": "USERDEFINED"}}]), {}),
        ("boş eleman adı reddedilir", col([{"at": P(0, 0), "width": 0.1, "member": {"predefined": "POST", "name": ""}}]), {}),
        ("kenarı boşluklu eleman adı reddedilir", col([{"at": P(0, 0), "width": 0.1, "member": {"predefined": "POST", "name": " Dikme"}}]), {}),
        ("121 karakterlik eleman adı reddedilir", col([{"at": P(0, 0), "width": 0.1, "member": {"predefined": "POST", "name": "d" * 121}}]), {}),
        ("sıfır yükseklikli kolon reddedilir", col([{"at": P(0, 0), "width": 0.3, "height": 0.0}]), {}),
        ("100 m'den yüksek kolon reddedilir", col([{"at": P(0, 0), "width": 0.3, "height": 101.0}]), {}),
        ("sonsuz yükseklik reddedilir", col([{"at": P(0, 0), "width": 0.3, "height": 3.0}]), {"non_finite": {"columns[0].height": "NaN"}}),
    ])
    common_refusals(c, COLUMNS, one)
    # The document keeps a column with its grids (ADR 0343 §3).
    d = Drawing()
    made = create_step(d, COLUMNS, "execute", col([{"grids": [uid_of(1), uid_of(3)], "width": 0.4}]))
    col_id = d.next - 1

    def moved(d):
        k, ly, f = d.objs[1]
        d.objs[1] = (k, ly, dict(f, pts=[P(1, -2), P(1, 12)]))
        return d.follow()
    c.add("aks taşınınca bağlı kolon kesişimde kalır", [made, other_step(d, "cad.entities.transform",
                                                                       {"uids": [uid_of(1)], "transform": {"kind": "move", "dx": 1.0, "dy": 0.0}}, moved, [1])])
    d = Drawing()
    made = create_step(d, COLUMNS, "execute", col([{"grids": [uid_of(1), uid_of(3)], "width": 0.4}]))

    def gone(d):
        del d.objs[1]
        return d.follow()
    step = other_step(d, "cad.entities.delete", {"uids": [uid_of(1)]}, gone, [])
    # The grid's id names an object no longer there: the column keeps it, said as any.
    step["expect"]["entities"][str(col_id)]["grids"] = "$any"
    c.add("aks silinince kolon yerinde kalır, bağı kopar (gridGone)", [made, step])
    assert d.objs[col_id][2]["broken"] == "gridGone"
    return c.cases


def other_step(d, command, inp, change, also):
    ids = change(d)
    return {"op": "execute", "command": command, "input": inp, "result": {"status": "completed", "output": "$any", "warnings": "$any"},
            "within": 1e-9, "expect": {"ids": d.ids(), "entities": {str(i): entity(d, i) for i in list(also) + ids}, "revision": "changed"}}


# A balanced stair's L (docs/adr/8045 §1): 2.80 and 2.24 m flights, 1.00 m wide, 18 risers of 0.17 m, 0.28 m treads.
BALANCED_L = {"pts": [P(0, 30), P(F(14, 5), 30), P(F(14, 5), F(806, 25))], "width": 1.0, "risers": 18,
              "riserHeight": 0.17, "tread": 0.28}


def stair(**kw):
    s = {"pts": [P(0, 30), P(F(15, 4), 30)], "width": 1.2, "risers": 16, "riserHeight": 0.175, "tread": 0.25}
    s.update(kw)
    return {"layerId": "merdiven", "stairs": [s]}


def stair_cases():
    c = Cases()
    life(c, STAIRS, stair(), "Düz merdiven")
    for name, inp in [
        ("yol uzunsa stair_long uyarısı", stair(pts=[P(0, 30), P(4, 30)])),
        ("yol kısaysa stair_short uyarısı", stair(pts=[P(0, 30), P(3, 30)])),
        ("Blondel oranı dışında stair_step_rule uyarısı", stair(riserHeight=0.20, tread=0.30, pts=[P(0, 30), P(4.5, 30)])),
        ("L merdiven, sahanlık genişlik kadar", stair(pts=[P(0, 30), P(3, 30), P(3, 33)], width=1.0, risers=10, riserHeight=0.18, tread=0.3)),
        ("U merdiven, kesme çizgisi ve numaralar", stair(pts=[P(0, 30), P(3, 30), P(3, 32), P(0, 32)], width=1.0, risers=18, riserHeight=0.17, tread=0.28, cut=9, numbering=True)),
        ("L merdiven, kısa sahanlık", stair(pts=[P(0, 30), P(2, 30), P(2, 32)], width=1.0, risers=12, riserHeight=0.16, tread=0.3, landing=0.5)),
        ("katın yüksekliğini tutmayan rıhtlar stair_rise_level uyarısı", stair(arch={"level": "zemin"})),
        ("katın yüksekliğini tutan rıhtlarda uyarı yok", stair(risers=18, riserHeight=0.17, tread=0.28, pts=[P(0, 30), P(5.04, 30)], arch={"level": "zemin"})),
        ("yüksekliği bilinmeyen katta rıht denetlenmez", stair(arch={"level": "kat-1"})),
        # docs/adr/8045 §1: balanced turns, no landing.
        ("balansmanlı L merdiven, dönüşün iki yanında 5 basamak", stair(**BALANCED_L, winders=5)),
        ("balansmanlı U merdiven", stair(pts=[P(0, 30), P(4, 30), P(4, 34), P(0, 34)], width=1.0, risers=30,
                                         riserHeight=0.17, tread=0.28, winders=5)),
    ]:
        c.add(name, [create_step(Drawing(), STAIRS, "execute", inp)])
    refusals(c, STAIRS, [
        ("merdiven verilmezse reddedilir", {"layerId": "merdiven", "stairs": []}, {}),
        ("sonsuz basamak reddedilir", stair(), {"non_finite": {"stairs[0].tread": "Infinity"}}),
        ("sonsuz köşe reddedilir", stair(), {"non_finite": {"stairs[0].pts[0].x": "NaN"}}),
        ("beş noktalı yol reddedilir", stair(pts=[P(0, 0), P(1, 0), P(1, 1), P(2, 1), P(2, 2)]), {}),
        ("tek noktalı yol reddedilir", stair(pts=[P(0, 0)]), {}),
        ("ard arda aynı nokta reddedilir", stair(pts=[P(0, 0), P(2, 0), P(2, 0)]), {}),
        ("sıfır genişlik reddedilir", stair(width=0.0), {}),
        ("eksi rıht yüksekliği reddedilir", stair(riserHeight=-0.17), {}),
        ("sıfır rıht sayısı reddedilir", stair(risers=0), {}),
        ("rıht sayısından büyük kesme reddedilir", stair(cut=20), {}),
        ("olmayan kat reddedilir", stair(arch={"level": "yok"}), {}),
        # docs/adr/8045 §1.
        ("düz merdivende balansman reddedilir", stair(winders=5), {}),
        ("sıfır balansman reddedilir", stair(**BALANCED_L, winders=0), {}),
        ("sahanlık ve balansman birlikte reddedilir", stair(**BALANCED_L, landing=1.0, winders=5), {}),
        ("dönüşün kaybından kısa balansman reddedilir", stair(**BALANCED_L, winders=3), {}),
        ("kola sığmayan balansman reddedilir", stair(**BALANCED_L, winders=11), {}),
        ("iki dönüşün çakışan balansmanı reddedilir", stair(pts=[P(0, 30), P(3, 30), P(3, F(163, 5)), P(0, F(163, 5))],
                                                             width=1.0, risers=30, riserHeight=0.17, tread=0.28, winders=5), {}),
        ("döner merdivende balansman reddedilir", stair(pts=[P(F(3, 2), 30), P(F(-3, 2), 30)], bulges=[1.0, 0.0], width=1.0,
                                                         risers=17, riserHeight=0.175, tread=0.28, winders=5), {}),
    ])
    common_refusals(c, STAIRS, stair())
    return c.cases


def design(**kw):
    """docs/adr/0704: a stair drawn from its height, fitted to its risers."""
    s = {"pts": [P(0, 30), P(5, 30)], "width": 1.2, "height": 3.0, "tread": 0.28, "fit": True}
    s.update(kw)
    for k in [k for k, v in s.items() if v is None]:
        del s[k]
    return {"layerId": "merdiven", "stairs": [s]}


def design_cases():
    c = Cases()
    life(c, STAIRS, design(), "Yükseklikten düz merdiven, yola sığar")
    for name, inp in [
        ("3,00 m ve en fazla 18 cm rıht: 17 rıht", design(maxRiser=0.18)),
        ("verilen 20 rıht: rıht yüksekliği yükseklikten", design(risers=20)),
        ("verilen rıht en fazla rıhtı aşarsa stair_riser_high uyarısı", design(risers=15, maxRiser=0.18)),
        ("tam bölünen 2,80 m / 17,5 cm: 16 rıht, fazladan rıht yok", design(height=2.8)),
        ("kesme yüksekliği 1,10 m: kesme 6. rıhtta", design(cutHeight=1.1, numbering=True)),
        ("ilk rıhttan alçak kesme yüksekliği: kesme 1. rıhtta", design(cutHeight=0.1)),
        ("merdivenden yüksek kesme yüksekliği: kesme son rıhtta", design(cutHeight=5.0)),
        ("L merdiven: son kol rıhtlara göre biter", design(pts=[P(0, 30), P(3, 30), P(3, 33)], width=1.0)),
        ("U merdiven, kollar arası dar: tek sahanlık, son kol rıhtlara göre", design(pts=[P(0, 30), P(3, 30), P(3, 31.3), P(0, 31.3)])),
        ("kısa yol yola sığdırılınca uzar", design(pts=[P(0, 30), P(2, 30)])),
        ("ters yöne çizilen merdiven yola sığar", design(pts=[P(10, 30), P(9, 30)])),
        ("eğik (3-4-5) merdiven yola sığar", design(pts=[P(0, 30), P(0.75, 31)])),
        ("sığdırmasız kısa yol stair_short uyarısıyla yazılır", design(pts=[P(0, 30), P(2, 30)], fit=None)),
        ("zemin kattan 3,06 m: 18 × 17 cm, stair_rise_level yok", design(height=3.06, arch={"level": "zemin"})),
        ("iki yan korkuluklu U merdiven (ADR 0705)", design(pts=[P(0, 30), P(3, 30), P(3, 31.3), P(0, 31.3)], railings="both", cutHeight=1.1)),
        ("sol korkuluklu düz merdiven", design(railings="left")),
        ("verilen rıhtlarla sağ korkuluk (eski girdi)", stair(railings="right")),
    ]:
        c.add(name, [create_step(Drawing(), STAIRS, "execute", inp)])
    c.add("plan yükseklikten hesaplanan merdiveni gösterir", [create_step(Drawing(), STAIRS, "plan", design(cutHeight=1.1))])
    refusals(c, STAIRS, [
        ("yükseklikle rıht yüksekliği birlikte reddedilir", design(riserHeight=0.17), {}),
        ("yüksekliksiz en fazla rıht reddedilir", design(height=None, risers=18, riserHeight=0.17, maxRiser=0.18), {}),
        ("sıfır yükseklik reddedilir", design(height=0.0), {}),
        ("sıfır en fazla rıht reddedilir", design(maxRiser=0.0), {}),
        ("400'den çok rıht isteyen yükseklik reddedilir", design(height=80.0, maxRiser=0.1), {}),
        ("kesme rıhtı ve kesme yüksekliği birlikte reddedilir", design(cut=6, cutHeight=1.1), {}),
        ("eksi kesme yüksekliği reddedilir", design(cutHeight=-1.0), {}),
        ("rıhtlar son kola varmadan biterse sığdırma reddedilir", design(pts=[P(0, 30), P(8, 30), P(8, 32)]), {}),
        ("sonsuz yükseklik reddedilir", design(), {"non_finite": {"stairs[0].height": "NaN"}}),
        ("sonsuz kesme yüksekliği reddedilir", design(cutHeight=1.1), {"non_finite": {"stairs[0].cutHeight": "Infinity"}}),
        ("rıhtı da yüksekliği de olmayan merdiven reddedilir", design(height=None), {}),
    ])
    return c.cases


def curved(**kw):
    """docs/adr/0709: a curved stair round (0, 30), 1.5 m on its walking line, from its height, fitted to its risers."""
    s = {"pts": [P(1.5, 30), P(-1.5, 30)], "bulges": [1.0, 0.0], "width": 1.0, "height": 3.0, "tread": 0.28, "fit": True}
    s.update(kw)
    for k in [k for k, v in s.items() if v is None]:
        del s[k]
    return {"layerId": "merdiven", "stairs": [s]}


def curved_cases():
    c = Cases()
    life(c, STAIRS, curved(), "Yükseklikten döner merdiven, rıhtlara göre biter")
    quarter = math.tan(math.pi / 8)
    for name, inp in [
        ("saat yönünde döner merdiven, iki yan korkuluk ve numaralar", curved(bulges=[-1.0, 0.0], railings="both", numbering=True)),
        ("kesme yüksekliği 1,10 m: kesme 6. rıhtta, korkuluğun üstü ayrı", curved(cutHeight=1.1, railings="left")),
        ("270° döner merdiven, 4,20 m, 1,20 m yarıçap", curved(pts=[P(1.2, 30), P(0, 31.2)], bulges=[quarter, 0.0], width=1.0, height=4.2, tread=0.25)),
        ("verilen rıhtlarla döner merdiven, yol uzun: stair_long", curved(height=None, fit=None, risers=12, riserHeight=0.175)),
        ("çeyrek dönüş yetmez: stair_short (sığdırmasız)", curved(pts=[P(1.5, 30), P(0, 31.5)], bulges=[quarter, 0.0], fit=None)),
        ("Blondel dışı döner merdiven: stair_step_rule", curved(height=None, fit=None, risers=10, riserHeight=0.2, tread=0.32)),
        ("kattan döner merdiven: stair_rise_level yok", curved(height=3.06, arch={"level": "zemin"})),
        ("kattan döner merdiven: rıhtlar katı tutmuyor", curved(height=None, fit=None, risers=12, riserHeight=0.175, arch={"level": "zemin"})),
        ("düz ve döner merdiven birlikte", {"layerId": "merdiven", "stairs": [curved()["stairs"][0], design()["stairs"][0]]}),
        ("eğik yaylı yürüme çizgisi (3-4-5 kiriş)", curved(pts=[P(0, 30), P(2.4, 33.2)], bulges=[0.5, 0.0], width=1.2, height=2.8)),
        ("saat yönünde 1,80 m yarıçap, sağ korkuluk, sığdırmasız", curved(pts=[P(6.8, 35), P(5, 33.2)], bulges=[-quarter, 0.0], width=1.1, fit=None, height=None, risers=8, riserHeight=0.175, tread=0.27, railings="right")),
    ]:
        c.add(name, [create_step(Drawing(), STAIRS, "execute", inp)])
    c.add("plan döner merdiveni rıhtlarıyla gösterir", [create_step(Drawing(), STAIRS, "plan", curved(cutHeight=1.1))])
    # A mirror turns the stair's arc over (docs/adr/0709): the bulge's sign changes with the points.
    d = Drawing()
    made = create_step(d, STAIRS, "execute", curved(height=None, fit=None, risers=17, riserHeight=0.175))

    def mirrored(d):
        k, ly, f = d.objs[d.next - 1]
        f = dict(f, pts=[{"x": -q["x"], "y": q["y"]} for q in f["pts"]], bulges=[-f["bulges"][0], 0.0])
        d.objs[d.next - 1] = (k, ly, f)
        return []
    c.add("aynalanan döner merdivenin yayı ters döner", [made, other_step(
        d, "cad.entities.transform", {"uids": [uid_of(d.next - 1)], "transform": {"kind": "mirror", "a": {"x": 0, "y": 0}, "b": {"x": 0, "y": 10}}},
        mirrored, [d.next - 1])])
    refusals(c, STAIRS, [
        ("üç noktalı yolda büküm reddedilir", curved(pts=[P(0, 30), P(3, 30), P(3, 33)], bulges=[0.5, 0.0]), {}),
        ("tek büküm reddedilir", curved(bulges=[1.0]), {}),
        ("ikinci büküm sıfır değilse reddedilir", curved(bulges=[1.0, 0.5]), {}),
        ("sıfır büküm (düz) reddedilir", curved(bulges=[0.0, 0.0]), {}),
        ("yarıçap genişliğin yarısından küçükse reddedilir", curved(pts=[P(0.5, 30), P(-0.5, 30)], width=1.2), {}),
        ("yarıçap tam yarı genişlikse reddedilir", curved(pts=[P(0.5, 30), P(-0.5, 30)], width=1.0), {}),
        ("sonsuz büküm reddedilir", curved(), {"non_finite": {"stairs[0].bulges[0]": "NaN"}}),
        ("sonsuz ikinci büküm reddedilir", curved(), {"non_finite": {"stairs[0].bulges[1]": "Infinity"}}),
        ("rıhtlar bir turdan uzunsa sığdırma reddedilir", curved(pts=[P(0.4, 30), P(-0.4, 30)], width=0.6), {}),
    ])
    return c.cases


def rdesign(**kw):
    """docs/adr/0705: a ramp fitted to its rise over its slope."""
    r = {"pts": [P(0, 40), P(5, 40)], "width": 1.5, "rise": 0.5, "slope": 6.25, "fit": True}
    r.update(kw)
    for k in [k for k, v in r.items() if v is None]:
        del r[k]
    return {"layerId": "merdiven", "ramps": [r]}


def ramp_design_cases():
    c = Cases()
    life(c, RAMPS, rdesign(), "Eğimden düz rampa, son kol eğime göre")
    for name, inp in [
        ("L rampa: son kol eğime göre biter", rdesign(pts=[P(0, 40), P(4, 40), P(4, 42)])),
        ("U rampa, 2 m sahanlıklar üst üste: bir kez sayılır", rdesign(pts=[P(0, 40), P(6, 40), P(6, 41.6), P(0, 41.6)], landing=2.0)),
        ("inen rampa: eksi kot farkı da eğime göre biter", rdesign(pts=[P(0, 40), P(0, 37)], rise=-0.3, slope=5.0, base=0.3)),
        ("eğik (3-4-5) rampa eğime göre biter", rdesign(pts=[P(0, 40), P(0.75, 41)], slope=8.0)),
        ("ters yöne çizilen rampa", rdesign(pts=[P(10, 40), P(9, 40)])),
        ("en uzun kol 9 m: 24 m eğimli kola iki ara sahanlık", rdesign(pts=[P(0, 40), P(30, 40)], rise=1.2, slope=5.0, landing=1.5, maxRun=9.0)),
        ("kolları kısa rampa en uzun kolla değişmez", rdesign(maxRun=9.0)),
        ("eğime göre bitmeyen uzun rampa da bölünür", rdesign(pts=[P(0, 40), P(20, 40)], rise=0.8, slope=None, fit=None, maxRun=6.0)),
        ("L rampada dönüşten sonra kalan uzun kol bölünür", rdesign(pts=[P(0, 40), P(6, 40), P(6, 60)], rise=1.0, slope=5.0, maxRun=8.0)),
        ("inen uzun rampa ara sahanlıkla", rdesign(pts=[P(0, 40), P(-30, 40)], rise=-1.2, slope=5.0, base=1.2, maxRun=9.0)),
        ("tam en uzun kol kadar olan kol bölünmez", rdesign(pts=[P(0, 40), P(10, 40)], rise=0.5, slope=5.0, maxRun=10.0)),
        ("sıfır en uzun kol reddedilir", rdesign(maxRun=0.0)),
        ("eksi en uzun kol reddedilir", rdesign(maxRun=-1.0)),
        ("100 m'yi aşan en uzun kol reddedilir", rdesign(maxRun=101.0)),
        ("kısa yol eğime göre uzar", rdesign(pts=[P(0, 40), P(2, 40)])),
        ("uzun yol eğime göre kısalır", rdesign(pts=[P(0, 40), P(20, 40)])),
        ("başlangıç kotlu rampa: +0.30'dan +0.80'e", rdesign(base=0.3)),
        ("sığdırmasız uzun yol ramp_slope_mismatch uyarısıyla", rdesign(pts=[P(0, 40), P(20, 40)], fit=None)),
        ("iki yan korkuluklu rampa", rdesign(railings="both")),
        ("sol korkuluklu L rampa", rdesign(pts=[P(0, 40), P(4, 40), P(4, 42)], railings="left")),
        ("katlı rampa eğime göre biter", rdesign(arch={"level": "zemin"})),
    ]:
        c.add(name, [create_step(Drawing(), RAMPS, "execute", inp)])
    c.add("plan eğime göre biten rampayı gösterir", [create_step(Drawing(), RAMPS, "plan", rdesign(railings="right"))])
    refusals(c, RAMPS, [
        ("eğimsiz rampa eğime göre bitirilemez", rdesign(slope=None), {}),
        ("kot farkı sıfırken eğime göre bitirilemez", rdesign(rise=0.0), {}),
        ("eğimli uzunluk dönüşten önce biterse reddedilir", rdesign(pts=[P(0, 40), P(12, 40), P(12, 43)]), {}),
        ("sonsuz kot farkı önce reddedilir", rdesign(), {"non_finite": {"ramps[0].rise": "NaN"}}),
        ("sıfır genişlik sığdırmadan önce reddedilir", rdesign(width=0.0), {}),
    ])
    return c.cases


def ramp(**kw):
    r = {"pts": [P(0, 40), P(10, 40)], "width": 1.5, "rise": 0.5, "slope": 5.0}
    r.update(kw)
    return {"layerId": "merdiven", "ramps": [r]}


def ramp_cases():
    c = Cases()
    life(c, RAMPS, ramp(), "Eğimi uyan rampa")
    plain = ramp()
    del plain["ramps"][0]["slope"]
    for name, inp in [
        ("eğimsiz rampa", plain),
        ("eğimi uymayan L rampa ramp_slope_mismatch uyarısı", ramp(pts=[P(0, 40), P(6, 40), P(6, 46)], rise=0.6, slope=6.0)),
        ("sahanlığı bütün yolu alan rampa ramp_no_run uyarısı", ramp(pts=[P(0, 40), P(1, 40), P(1, 41)], landing=5.0, slope=None)),
        ("eksi başlangıç kotuyla inen rampa", ramp(pts=[P(0, 40), P(0, 50)], width=1.2, rise=-0.5, base=-0.3, slope=None)),
        ("U rampa, kısa sahanlık", ramp(pts=[P(0, 40), P(5, 40), P(5, 43), P(0, 43)], landing=1.0, slope=None)),
        ("katlı rampa", ramp(arch={"level": "zemin", "phase": "existing"})),
    ]:
        for r in inp["ramps"]:
            if r.get("slope") is None:
                r.pop("slope", None)
        c.add(name, [create_step(Drawing(), RAMPS, "execute", inp)])
    refusals(c, RAMPS, [
        ("rampa verilmezse reddedilir", {"layerId": "merdiven", "ramps": []}, {}),
        ("sonsuz yükseklik reddedilir", ramp(), {"non_finite": {"ramps[0].rise": "NaN"}}),
        ("sonsuz köşe reddedilir", ramp(), {"non_finite": {"ramps[0].pts[1].y": "Infinity"}}),
        ("tek noktalı rampa reddedilir", ramp(pts=[P(0, 0)]), {}),
        ("sıfır genişlik reddedilir", ramp(width=0.0), {}),
        ("çok yüksek rampa reddedilir", ramp(rise=2000.0), {}),
        ("sıfır eğim reddedilir", ramp(slope=0.0), {}),
        ("sıfır sahanlık reddedilir", ramp(landing=0.0), {}),
        ("olmayan kat reddedilir", ramp(arch={"level": "yok"}), {}),
    ])
    common_refusals(c, RAMPS, ramp())
    return c.cases

def beam(**kw):
    b = {"pts": [P(0, 50), P(5, 50)], "width": 0.25, "height": 0.5}
    b.update(kw)
    return {"layerId": "cizim", "beams": [b]}


def beam_cases():
    """docs/adr/8041 §1: beams written as given, their defaults left out; their refusals."""
    c = Cases()
    life(c, BEAMS, beam(tag="K101", arch={"level": "zemin"}), "Zemin katın tavanında 25/50 kiriş")
    for name, inp in [
        ("L kiriş, sol yüzü eksende, kot farkıyla", beam(pts=[P(0, 50), P(5, 50), P(5, 54)], width=0.3, height=0.6, justify="left",
                                                        offset=-0.05, tag="K102")),
        ("sağ yüzü eksende kiriş, malzemesiyle", beam(justify="right", material="Betonarme C30")),
        ("ortada hiza ve sıfır kot farkı yazılmaz", beam(justify="center", offset=0.0)),
        ("tadilatta ilave kiriş", beam(arch={"level": "kat-1", "phase": "new"})),
        ("iki kiriş tek adımda", {"layerId": "cizim", "beams": [beam()["beams"][0], beam(pts=[P(5, 50), P(5, 55)], tag="K103")["beams"][0]]}),
        ("renkli ve kalın kiriş", {**beam(), "color": "#cc3300", "lineWeight": 0.35}),
        # Lintels and bond beams (docs/adr/8041 §3).
        ("kapının başında lento: kattan yüksekliğiyle", beam(width=0.2, height=0.2, role="lintel", baseOffset=2.1, tag="L101")),
        ("duvarın içinde hatıl", beam(width=0.2, height=0.2, role="bondBeam", baseOffset=1.0, tag="H101")),
        ("kirişin varsayılan türü yazılmaz", beam(role="beam")),
        # Kayıt (docs/adr/8070 §8): a member of its type.
        ("kayıt: kullanıcı tanımlı Kayıt, kattan yüksekliğiyle", beam(width=0.05, height=0.1, baseOffset=1.0, material="Çelik",
                                                                    member={"predefined": "USERDEFINED", "name": "Kayıt"})),
        ("aşık: PURLIN tipiyle", beam(width=0.08, height=0.16, member={"predefined": "PURLIN"})),
        ("asılı kayıt, kot farkıyla", beam(width=0.05, height=0.1, offset=-0.2, member={"predefined": "USERDEFINED", "name": "Cephe kaydı"})),
        # Eğimli eleman (ADR 8130): a member's rise along its straight axis; 0 is level.
        ("eğimli mertek: 5 m boyunca 3 m yükselir", beam(width=0.05, height=0.1, baseOffset=2.5, material="Ahşap",
                                                      member={"predefined": "RAFTER"}, rise=3.0)),
        ("aşağı inen payanda", beam(width=0.08, height=0.08, baseOffset=2.0, member={"predefined": "BRACE"}, rise=-1.5)),
        ("sıfır yükselme düz yazılır", beam(width=0.05, height=0.1, member={"predefined": "PURLIN"}, rise=0.0)),
        # Footings (docs/adr/8172): pad and strip footings at their base under the storey's floor.
        ("tekil temel: 150 × 150, 50 cm, üstü −0.30", beam(pts=[P(-0.75, 50), P(0.75, 50)], width=1.5, height=0.5,
                                                         role="padFooting", baseOffset=-0.8, tag="T101")),
        ("dikdörtgen tekil temel, döndürülmüş eksenle", beam(pts=[P(0, 49), P(1.2, 50.6)], width=1.0, height=0.6,
                                                             role="padFooting", baseOffset=-0.9, tag="T102")),
        ("sürekli temel: 60 cm genişlik, 50 cm yükseklik", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8)),
        ("L sürekli temel, sol yüzü eksende", beam(pts=[P(0, 50), P(5, 50), P(5, 54)], width=0.6, height=0.5, justify="left",
                                                    role="stripFooting", baseOffset=-0.8, tag="ST1")),
        ("C30 betonlu sürekli temel, katıyla", beam(width=0.8, height=0.6, role="stripFooting", baseOffset=-1.1,
                                                    material="Betonarme C30", arch={"level": "zemin"})),
        ("tadilatta ilave tekil temel", beam(pts=[P(0, 50), P(1, 50)], width=1.0, height=0.4, role="padFooting", baseOffset=-0.6,
                                            arch={"level": "zemin", "phase": "new"})),
        ("bodrum altında derin temel: kattan −3 m", beam(width=1.2, height=0.8, role="stripFooting", baseOffset=-3.0)),
        ("temel ve kiriş tek adımda", {"layerId": "cizim", "beams": [
            beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8)["beams"][0],
            beam(pts=[P(0, 50), P(0, 55)], tag="K201")["beams"][0]]}),
        ("iki tekil temel tek adımda", {"layerId": "cizim", "beams": [
            beam(pts=[P(-0.75, 50), P(0.75, 50)], width=1.5, height=0.5, role="padFooting", baseOffset=-0.8, tag="T1")["beams"][0],
            beam(pts=[P(4.25, 50), P(5.75, 50)], width=1.5, height=0.5, role="padFooting", baseOffset=-0.8, tag="T2")["beams"][0]]}),
        ("renkli ve kalın sürekli temel", {**beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8), "color": "#806040",
                                           "lineWeight": 0.35}),
        # Profiles (docs/adr/8173): a facade moulding along a wall's face, a coping on a wall's top.
        ("cephe silmesi: 5 cm çıkıntı, 20 cm, kattan 2.90", beam(width=0.05, height=0.2, justify="right", baseOffset=2.9,
                                                                 covering={"predefined": "MOLDING", "name": "Cephe silmesi"})),
        ("taş harpuşta: 35 cm, 5 cm, duvarın tepesinde", beam(width=0.35, height=0.05, baseOffset=1.0, material="Taş",
                                                              covering={"predefined": "COPING"}, arch={"level": "zemin"})),
        ("subasman silmesi, L eksen, kullanıcı tanımlı", beam(pts=[P(0, 50), P(5, 50), P(5, 54)], width=0.03, height=0.5,
                                                              justify="left", baseOffset=0.0,
                                                              covering={"predefined": "USERDEFINED", "name": "Subasman silmesi"})),
    ]:
        c.add(name, [create_step(Drawing(), BEAMS, "execute", inp)])
    life(c, BEAMS, beam(pts=[P(-0.75, 50), P(0.75, 50)], width=1.5, height=0.5, role="padFooting", baseOffset=-0.8, tag="T101",
                        arch={"level": "zemin"}), "Zemin katın altında 150/150/50 tekil temel")
    refusals(c, BEAMS, [
        ("kiriş verilmezse reddedilir", {"layerId": "cizim", "beams": []}, {}),
        ("sonsuz genişlik reddedilir", beam(), {"non_finite": {"beams[0].width": "NaN"}}),
        ("sonsuz köşe reddedilir", beam(), {"non_finite": {"beams[0].pts[1].x": "Infinity"}}),
        ("sonsuz kot farkı reddedilir", beam(offset=0.1), {"non_finite": {"beams[0].offset": "-Infinity"}}),
        ("tek noktalı eksen reddedilir", beam(pts=[P(0, 50)]), {}),
        ("art arda aynı nokta reddedilir", beam(pts=[P(0, 50), P(0, 50), P(5, 50)]), {}),
        ("sıfır genişlik reddedilir", beam(width=0.0), {}),
        ("3 m'den geniş kiriş reddedilir", beam(width=3.5), {}),
        ("6 m yükseklik reddedilir", beam(height=6.0), {}),
        ("12 m kot farkı reddedilir", beam(offset=12.0), {}),
        ("kattan yükseklik ve kot farkı birlikte reddedilir", beam(role="lintel", baseOffset=2.1, offset=0.1), {}),
        ("12 m kattan yükseklik reddedilir", beam(baseOffset=12.0), {}),
        ("sonsuz kattan yükseklik reddedilir", beam(baseOffset=1.0), {"non_finite": {"beams[0].baseOffset": "NaN"}}),
        ("boşluklu numara reddedilir", beam(tag=" K1"), {}),
        ("olmayan kat reddedilir", beam(arch={"level": "yok"}), {}),
        # docs/adr/8070 §8.
        ("lento kayıt olamaz", beam(width=0.2, height=0.2, role="lintel", baseOffset=2.1, member={"predefined": "USERDEFINED", "name": "Kayıt"}), {}),
        ("hatıl kayıt olamaz", beam(width=0.2, height=0.2, role="bondBeam", baseOffset=1.0, member={"predefined": "PURLIN"}), {}),
        ("listede olmayan kayıt tipi reddedilir", beam(member={"predefined": "RAIL"}), {}),
        ("adsız kullanıcı tanımlı kayıt reddedilir", beam(member={"predefined": "USERDEFINED"}), {}),
        # ADR 8130.
        ("çerçevenin kirişi eğimli olmaz", beam(rise=1.0), {}),
        ("eğimli elemanın üç noktası olmaz", beam(pts=[P(0, 50), P(5, 50), P(5, 54)], member={"predefined": "BRACE"}, rise=1.0), {}),
        ("12 m yükselme reddedilir", beam(member={"predefined": "RAFTER"}, rise=12.0), {}),
        ("sonsuz yükselme reddedilir", beam(member={"predefined": "RAFTER"}, rise=1.0), {"non_finite": {"beams[0].rise": "NaN"}}),
        # docs/adr/8172.
        ("tabansız tekil temel reddedilir", beam(width=1.5, height=0.5, role="padFooting"), {}),
        ("tabansız sürekli temel reddedilir", beam(width=0.6, height=0.5, role="stripFooting"), {}),
        ("kot farklı temel reddedilir", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8, offset=0.1), {}),
        ("temel kayıt olamaz", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8,
                                    member={"predefined": "USERDEFINED", "name": "Kayıt"}), {}),
        ("3 m'den geniş temel reddedilir", beam(width=3.2, height=0.5, role="padFooting", baseOffset=-0.8), {}),
        ("sıfır yükseklikli temel reddedilir", beam(width=0.6, height=0.0, role="stripFooting", baseOffset=-0.8), {}),
        ("12 m derin temel reddedilir", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-12.0), {}),
        ("sonsuz tabanlı temel reddedilir", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8),
         {"non_finite": {"beams[0].baseOffset": "-Infinity"}}),
        ("tek noktalı temel reddedilir", beam(pts=[P(0, 50)], width=1.5, height=0.5, role="padFooting", baseOffset=-0.8), {}),
        ("olmayan kattaki temel reddedilir", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8,
                                                  arch={"level": "yok"}), {}),
        # docs/adr/8173.
        ("tabansız profil reddedilir", beam(width=0.05, height=0.2, covering={"predefined": "MOLDING", "name": "Cephe silmesi"}), {}),
        ("lento profil olamaz", beam(width=0.2, height=0.2, role="lintel", baseOffset=2.1, covering={"predefined": "MOLDING"}), {}),
        ("temel profil olamaz", beam(width=0.6, height=0.5, role="stripFooting", baseOffset=-0.8, covering={"predefined": "COPING"}),
         {}),
        ("kayıt profil olamaz", beam(width=0.05, height=0.1, baseOffset=1.0, member={"predefined": "PURLIN"},
                                     covering={"predefined": "MOLDING"}), {}),
        ("listede olmayan profil tipi reddedilir", beam(width=0.05, height=0.2, baseOffset=1.0, covering={"predefined": "SILL"}), {}),
        ("adsız kullanıcı tanımlı profil reddedilir", beam(width=0.05, height=0.2, baseOffset=1.0,
                                                           covering={"predefined": "USERDEFINED"}), {}),
        ("eğimli profil reddedilir", beam(width=0.05, height=0.2, baseOffset=1.0, covering={"predefined": "MOLDING"}, rise=0.5), {}),
    ])
    common_refusals(c, BEAMS, beam())
    return c.cases


def railing(**kw):
    r = {"pts": [P(0, 50), P(3, 50), P(3, 51.2)]}
    r.update(kw)
    return {"layerId": "cizim", "railings": [r]}


def railing_cases():
    """docs/adr/8045 §3: railings written with PAİY 38's 1.10 m and the top rail's 5 cm unless given, their other
    defaults left out; their refusals."""
    c = Cases()
    life(c, RAILINGS, railing(arch={"level": "kat-1"}), "Sahanlığın boş kenarına korkuluk")
    void = [P(5, 52), P(9, 52), P(9, 55), P(5, 55)]
    for name, inp in [
        ("galeri boşluğunun çevresine kapalı cam korkuluk", railing(pts=void, closed=True, infill="glass", width=0.06)),
        ("dikey çubuk aralığı ve kot farkıyla", railing(gap=0.09, offset=-0.05, height=1.2)),
        ("PAİY'nin 0,10 m aralığı verilince yazılır", railing(gap=0.1)),
        ("açık, varsayılan dolgu ve sıfır kot farkı yazılmaz", railing(closed=False, infill="balusters", offset=0.0)),
        ("1,10 m'den alçak korkuluk da yazılır (denetim söyler)", railing(height=0.9, infill="solid")),
        ("tadilatta ilave korkuluk", railing(arch={"level": "kat-1", "phase": "new"})),
        ("iki korkuluk tek adımda", {"layerId": "cizim", "railings": [railing()["railings"][0], railing(pts=void, closed=True)["railings"][0]]}),
        ("renkli ve kalın korkuluk", {**railing(), "color": "#cc3300", "lineWeight": 0.35}),
    ]:
        c.add(name, [create_step(Drawing(), RAILINGS, "execute", inp)])
    refusals(c, RAILINGS, [
        ("korkuluk verilmezse reddedilir", {"layerId": "cizim", "railings": []}, {}),
        ("sonsuz yükseklik reddedilir", railing(height=1.1), {"non_finite": {"railings[0].height": "NaN"}}),
        ("sonsuz köşe reddedilir", railing(), {"non_finite": {"railings[0].pts[1].x": "Infinity"}}),
        ("sonsuz çubuk aralığı reddedilir", railing(gap=0.1), {"non_finite": {"railings[0].gap": "Infinity"}}),
        ("sonsuz kot farkı reddedilir", railing(offset=0.1), {"non_finite": {"railings[0].offset": "-Infinity"}}),
        ("tek noktalı açık çizgi reddedilir", railing(pts=[P(0, 50)]), {}),
        ("iki noktalı kapalı çizgi reddedilir", railing(pts=[P(0, 50), P(3, 50)], closed=True), {}),
        ("art arda aynı nokta reddedilir", railing(pts=[P(0, 50), P(0, 50), P(3, 50)]), {}),
        ("kapalı çizginin ilk noktası sonda yinelenince reddedilir", railing(pts=void + [P(5, 52)], closed=True), {}),
        ("sıfır yükseklik reddedilir", railing(height=0.0), {}),
        ("3 m'den yüksek korkuluk reddedilir", railing(height=3.5), {}),
        ("sıfır küpeşte reddedilir", railing(width=0.0), {}),
        ("0,5 m'den geniş küpeşte reddedilir", railing(width=0.6), {}),
        ("sıfır çubuk aralığı reddedilir", railing(gap=0.0), {}),
        ("1 m'den geniş çubuk aralığı reddedilir", railing(gap=1.5), {}),
        ("12 m kot farkı reddedilir", railing(offset=12.0), {}),
        ("olmayan kat reddedilir", railing(arch={"level": "yok"}), {}),
    ])
    common_refusals(c, RAILINGS, railing())
    return c.cases


def ring(*pts):
    return {"pts": [P(x, y) for x, y in pts]}


BLOCK = ring((0, 60), (20, 60), (20, 72), (0, 72))


def mass(**kw):
    m = {"parts": [{"outer": BLOCK}], "height": 15.0}
    m.update(kw)
    return {"layerId": "cizim", "masses": [m]}


def mass_cases():
    """docs/adr/8178: masses written with their footprint and height, their bottom only when not 0, their name and
    level when given; a mass's rings, height, bottom and name refused with its own code (`invalid_mass`)."""
    c = Cases()
    life(c, MASSES, mass(arch={"level": "zemin"}), "Zemin katta 20 × 12 m, 15 m yüksek blok")
    court = {"outer": ring((30, 60), (50, 60), (50, 80), (30, 80)), "holes": [ring((36, 66), (44, 66), (44, 74), (36, 74))]}
    for name, inp in [
        ("avlulu kütle: oturumun deliği", mass(parts=[court], height=9.0)),
        ("adı ve taban kot farkıyla", mass(name="Blok A", offset=3.06, height=30.0)),
        ("1. katta kütle", mass(arch={"level": "kat-1"}, height=6.12)),
        ("sıfır taban kot farkı yazılmaz", mass(offset=0.0)),
        ("tadilatta yeni kütle", mass(arch={"level": "zemin", "phase": "new"})),
        ("iki parçalı kütle", mass(parts=[{"outer": BLOCK}, court])),
        ("iki kütle tek adımda", {"layerId": "cizim", "masses": [mass()["masses"][0], mass(parts=[court], name="Avlulu")["masses"][0]]}),
        ("renkli ve kalın kütle", {**mass(), "color": "#cc3300", "lineWeight": 0.35}),
    ]:
        c.add(name, [create_step(Drawing(), MASSES, "execute", inp)])
    refusals(c, MASSES, [
        ("kütle verilmezse reddedilir", {"layerId": "cizim", "masses": []}, {}),
        ("sonsuz yükseklik reddedilir", mass(height=15.0), {"non_finite": {"masses[0].height": "NaN"}}),
        ("sonsuz köşe reddedilir", mass(), {"non_finite": {"masses[0].parts[0].outer.pts[1].x": "Infinity"}}),
        ("sonsuz kot farkı reddedilir", mass(offset=1.0), {"non_finite": {"masses[0].offset": "-Infinity"}}),
        ("oturumsuz kütle reddedilir", mass(parts=[]), {}),
        ("iki köşeli halka reddedilir", mass(parts=[{"outer": ring((0, 60), (20, 60))}]), {}),
        ("iki köşeli delik reddedilir", mass(parts=[{"outer": BLOCK, "holes": [ring((5, 62), (8, 62))]}]), {}),
        ("sıfır yükseklik reddedilir", mass(height=0.0), {}),
        ("300 m'den yüksek kütle reddedilir", mass(height=320.0), {}),
        ("101 m taban kot farkı reddedilir", mass(offset=101.0), {}),
        ("boş ad reddedilir", mass(name=""), {}),
        ("kenarı boşluklu ad reddedilir", mass(name=" Blok A"), {}),
        ("olmayan kat reddedilir", mass(arch={"level": "yok"}), {}),
    ])
    common_refusals(c, MASSES, mass())
    return c.cases


CHIMNEY = {"kind": "chimney", "at": {"x": 9.0, "y": 56.0}, "width": 0.4, "depth": 0.4}
VENT = {"kind": "vent", "at": {"x": 3.0, "y": 52.0}, "width": 0.6, "depth": 0.6}
WINDOW = {"kind": "window", "at": {"x": 6.0, "y": 51.5}, "width": 0.78, "depth": 1.18}
DOWNPIPE = {"kind": "downpipe", "at": {"x": 6.0, "y": 49.9}, "width": 0.1, "depth": 0.1}


def roof(**kw):
    r = {"pts": [P(0, 50), P(12, 50), P(12, 59), P(0, 59)], "slopes": [33.0, 33.0, 33.0, 33.0]}
    r.update(kw)
    return {"layerId": "cizim", "roofs": [r]}


def roof_cases():
    """docs/adr/8044 §1: roofs written as given, their defaults left out; their refusals."""
    c = Cases()
    life(c, ROOFS, roof(overhang=0.5, arch={"level": "kat-1"}), "12 × 9 m kırma çatı, 50 cm saçaklı")
    for name, inp in [
        ("beşik çatı: uzun kenarlar %40, kısalar kalkan", roof(slopes=[40.0, None, 40.0, None])),
        ("tek eğimli çatı: güneye %10", roof(slopes=[10.0, None, None, None])),
        ("düz çatı: hiçbir kenar eğimli değil", roof(slopes=[None, None, None, None])),
        ("saat yönünde verilen saçak", roof(pts=[P(0, 50), P(0, 59), P(12, 59), P(12, 50)])),
        ("kot farkı, kalınlık ve kaplama", roof(offset=0.3, thickness=0.3, material="Kiremit")),
        ("sıfır kot farkı yazılmaz", roof(offset=0.0)),
        ("tadilatta ilave çatı", roof(arch={"level": "kat-1", "phase": "new"})),
        ("beşgen kırma çatı", roof(pts=[P(0, 50), P(12, 50), P(12, 56), P(6, 64), P(0, 56)], slopes=[40.0] * 5)),
        ("iki çatı tek adımda", {"layerId": "cizim", "roofs": [roof()["roofs"][0],
                                                          roof(pts=[P(20, 50), P(28, 50), P(28, 56), P(20, 56)])["roofs"][0]]}),
        ("renkli ve kalın çatı", {**roof(), "color": "#cc3300", "lineWeight": 0.35}),
        ("duman bacası ve çatı penceresi", roof(parts=[CHIMNEY, WINDOW])),
        ("50 cm'lik, dönük hava bacası", roof(parts=[{**VENT, "rotation": 0.5, "rise": 0.5}])),
        ("oluklu ve kar siperlikli çatı", roof(gutter=0.15, snowGuard=0.3)),
        ("saçak ucundaki kar siperliği", roof(slopes=[40.0, None, 40.0, None], snowGuard=0.0)),
        ("oluğun altında iki iniş borusu", roof(gutter=0.15, parts=[DOWNPIPE, {**DOWNPIPE, "at": P(-0.075, 49.925)}])),
        # An eaves line turning in (ADR 8071 §10): drawn by its straight skeleton, a valley at each inner corner.
        ("L biçimli saçak: içe dönen köşede dere", roof(pts=[P(0, 50), P(10, 50), P(10, 54), P(4, 54), P(4, 60), P(0, 60)],
                                                       slopes=[33.0] * 6)),
        ("T biçimli saçak, kanatları kalkanlı",
         roof(pts=[P(0, 50), P(12, 50), P(12, 54), P(8, 54), P(8, 60), P(4, 60), P(4, 54), P(0, 54)],
              slopes=[33.0, None, 33.0, 33.0, 33.0, 33.0, 33.0, None])),
        ("L biçimli çatının bacası", roof(pts=[P(0, 50), P(10, 50), P(10, 54), P(4, 54), P(4, 60), P(0, 60)],
                                          slopes=[33.0] * 6, parts=[{**CHIMNEY, "at": P(2, 57)}])),
        # Its layers (ADR 8071 §8), top down, their thicknesses its own.
        ("katmanlı çatı: kaplama, lata, kaplama tahtası, mertek", roof(layers=ROOF_BUILD_UP)),
        ("tek katmanlı çatı: yalnız kaplama", roof(layers=[{"kind": "covering", "thickness": 0.05}])),
    ]:
        c.add(name, [create_step(Drawing(), ROOFS, "execute", inp)])
    refusals(c, ROOFS, [
        ("çatı verilmezse reddedilir", {"layerId": "cizim", "roofs": []}, {}),
        ("sonsuz köşe reddedilir", roof(), {"non_finite": {"roofs[0].pts[1].x": "Infinity"}}),
        ("sonsuz kot farkı reddedilir", roof(offset=0.1), {"non_finite": {"roofs[0].offset": "NaN"}}),
        ("sonsuz eğim reddedilir", roof(), {"non_finite": {"roofs[0].slopes[1]": "Infinity"}}),
        ("iki noktalı saçak reddedilir", roof(pts=[P(0, 50), P(12, 50)], slopes=[33.0, 33.0]), {}),
        ("art arda aynı nokta reddedilir", roof(pts=[P(0, 50), P(12, 50), P(12, 50), P(0, 59)]), {}),
        ("eğim sayısı kenarlardan az reddedilir", roof(slopes=[33.0, 33.0, 33.0]), {}),
        ("sıfır eğim reddedilir", roof(slopes=[0.0, None, 33.0, None]), {}),
        ("%600 eğim reddedilir", roof(slopes=[600.0, None, None, None]), {}),
        ("12 m kot farkı reddedilir", roof(offset=12.0), {}),
        ("sıfır kalınlık reddedilir", roof(thickness=0.0), {}),
        ("eksi saçak reddedilir", roof(overhang=-0.1), {}),
        ("boşluklu kaplama reddedilir", roof(material=" Kiremit"), {}),
        ("doğru üzerindeki saçak reddedilir", roof(pts=[P(0, 50), P(6, 50), P(12, 50)], slopes=[33.0] * 3), {}),
        ("kendini kesen saçak reddedilir", roof(pts=[P(0, 50), P(6, 54), P(6, 50), P(0, 56)], slopes=[33.0] * 4), {}),
        ("bir doğrudaki iki kenarın eğimi farklıysa reddedilir",
         roof(pts=[P(0, 50), P(5, 50), P(10, 50), P(10, 56), P(0, 56)], slopes=[33.0, 45.0, 33.0, 33.0, 33.0]), {}),
        ("bir doğrudaki kenarın biri kalkansa reddedilir",
         roof(pts=[P(0, 50), P(5, 50), P(10, 50), P(10, 56), P(0, 56)], slopes=[33.0, None, 33.0, 33.0, 33.0]), {}),
        ("olmayan kat reddedilir", roof(arch={"level": "yok"}), {}),
        ("sonsuz baca yeri reddedilir", roof(parts=[CHIMNEY]), {"non_finite": {"roofs[0].parts[0].at.y": "NaN"}}),
        ("sonsuz pencere derinliği reddedilir", roof(parts=[WINDOW]), {"non_finite": {"roofs[0].parts[0].depth": "Infinity"}}),
        ("sıfır enli baca reddedilir", roof(parts=[{**CHIMNEY, "width": 0.0}]), {}),
        ("pencereye yükseklik verilmez", roof(parts=[{**WINDOW, "rise": 0.3}]), {}),
        ("12 m yükselen hava bacası reddedilir", roof(parts=[{**VENT, "rise": 12.0}]), {}),
        ("çatının dışındaki baca reddedilir", roof(parts=[{**CHIMNEY, "at": P(15, 55)}]), {}),
        ("kırmaya taşan pencere reddedilir", roof(parts=[{**WINDOW, "at": P(1, 50.7)}]), {}),
        ("saçağın dışındaki pencere reddedilir", roof(parts=[{**WINDOW, "at": P(6, 49)}]), {}),
        ("düz çatıya pencere konmaz", roof(slopes=[None] * 4, parts=[WINDOW]), {}),
        ("sonsuz oluk reddedilir", roof(gutter=0.15), {"non_finite": {"roofs[0].gutter": "Infinity"}}),
        ("60 cm oluk reddedilir", roof(gutter=0.6), {}),
        ("eksi kar siperliği reddedilir", roof(snowGuard=-0.1), {}),
        ("oluksuz çatıya iniş borusu reddedilir", roof(parts=[DOWNPIPE]), {}),
        ("saçağın içindeki iniş borusu reddedilir", roof(gutter=0.15, parts=[{**DOWNPIPE, "at": P(6, 51)}]), {}),
        ("oluktan uzak iniş borusu reddedilir", roof(gutter=0.15, parts=[{**DOWNPIPE, "at": P(6, 49)}]), {}),
        ("kalkanın yanındaki iniş borusu reddedilir",
         roof(slopes=[33.0, None, 33.0, None], gutter=0.15, parts=[{**DOWNPIPE, "at": P(12.1, 54.5)}]), {}),
        ("iniş borusuna yükseklik verilmez", roof(gutter=0.15, parts=[{**DOWNPIPE, "rise": 1.0}]), {}),
        # A roof's layers' refusals (ADR 8071 §8).
        ("katmanlı çatıya ayrıca kalınlık verilmez", roof(thickness=0.25, layers=ROOF_BUILD_UP), {}),
        ("sırası bozuk katmanlar reddedilir", roof(layers=[{"kind": "rafters", "thickness": 0.12},
                                                         {"kind": "covering", "thickness": 0.03}]), {}),
        ("aynı katman iki kez verilmez", roof(layers=[{"kind": "covering", "thickness": 0.03},
                                                     {"kind": "covering", "thickness": 0.02}]), {}),
        ("sıfır kalınlıklı katman reddedilir", roof(layers=[{"kind": "covering", "thickness": 0.0}]), {}),
        ("1 m'den kalın katman reddedilir", roof(layers=[{"kind": "rafters", "thickness": 1.5}]), {}),
        ("toplamı 2 m'yi aşan katmanlar reddedilir", roof(layers=[{"kind": "covering", "thickness": 1.0},
                                                                 {"kind": "battens", "thickness": 0.75},
                                                                 {"kind": "rafters", "thickness": 0.5}]), {}),
        ("boşluklu katman malzemesi reddedilir", roof(layers=[{"kind": "covering", "thickness": 0.03, "material": " Kiremit"}]),
         {}),
    ])
    common_refusals(c, ROOFS, roof())
    return c.cases


# A pitched roof's build-up for the cases (ADR 8071 §8): not KentOS's values, the cases' own.
ROOF_BUILD_UP = [{"kind": "covering", "thickness": 0.03, "material": "Kiremit"}, {"kind": "battens", "thickness": 0.03},
                 {"kind": "boarding", "thickness": 0.025, "material": "Çam"}, {"kind": "rafters", "thickness": 0.125,
                                                                               "material": "Çam"}]


def ramp_level_cases():
    """docs/adr/0723 §2: a ramp's start bound to its level: written, followed when the level rises, set and freed."""
    c = Cases()

    def bound(level="zemin", offset=0.0, **kw):
        return ramp(arch={"level": level}, baseOffset=offset, **kw)

    life(c, RAMPS, bound("kat-1", -0.15), "1. katın 15 cm altından çıkan kata bağlı rampa")
    for name, inp in [
        ("zemin kata bağlı rampa: başlangıcı katın kotu", bound()),
        ("1. kata bağlı rampa: başlangıcı 1. katın kotu", bound("kat-1")),
        ("1. kattan inen kata bağlı rampa", bound("kat-1", 0.0, pts=[P(0, 40), P(-10, 40)], rise=-0.5)),
        ("kata bağlı, eğime göre biten ve en uzun kollu rampa", bound("kat-1", 0.3, pts=[P(0, 40), P(30, 40)], rise=1.2,
                                                                       landing=1.5, fit=True, maxRun=9.0)),
        ("kata bağlı, kotu katın 2 cm üstünde başlayan rampa", bound("zemin", 0.02)),
    ]:
        c.add(name, [create_step(Drawing(), RAMPS, "execute", inp)])
    nan = bound("kat-1", 0.0)
    refusals(c, RAMPS, [
        ("başlangıç kotu ve kata göre fark birlikte reddedilir", bound("kat-1", 0.1, base=3.0), {}),
        ("katsız rampa kata bağlanamaz", ramp(baseOffset=0.0), {}),
        ("olmayan kata bağlı rampa reddedilir", bound("yok"), {}),
        ("kata göre fark 1000 m'den çok reddedilir", bound("kat-1", -1000.5), {}),
        ("sonsuz kata göre fark reddedilir", nan, {"non_finite": {"ramps[0].baseOffset": "Infinity"}}),
    ])
    # The level raised (a project setting, no undo step): a bound ramp's start follows it in place; one with a base of
    # its own stays.
    raised = [LEVELS[0], {**LEVELS[1], "elevation": 6.5}]
    for name, inp in [
        ("kat yükselince bağlı rampanın başlangıcı da yükselir, geri alma adımı olmadan", bound("kat-1", -0.15)),
        ("kat yükselince kendi kotlu rampa yerinde kalır", ramp(arch={"level": "kat-1"}, base=0.45)),
    ]:
        d = Drawing()
        made = create_step(d, RAMPS, "execute", inp)
        f = copy.deepcopy(d.objs[NEW][2])
        level_bound(f, raised)
        after = {"kind": "ramp", "id": NEW, "layerId": "merdiven", "attrs": {}, **f}
        c.add(name, [made,
                     {"op": "execute", "command": "cad.settings.set", "input": {"arch": {"levels": raised}}, "result": "$any",
                      "within": 1e-9,
                      "expect": {"ids": IDS + [NEW], "entities": {str(NEW): after}, "settings": {"arch": {"levels": raised}},
                                 "canUndo": True, "canRedo": False}},
                     {"op": "undo", "returns": "Rampa", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}},
                     {"op": "redo", "returns": "Rampa", "within": 1e-9,
                      "expect": {"ids": IDS + [NEW], "entities": {str(NEW): after}}}])

    def one(d, uids, op, **kw):
        return edit_step(d, "execute", {"uids": uids, "operation": op}, **kw)

    def with_bound(level="zemin", offset=0.1):
        d = Drawing()
        return d, create_step(d, RAMPS, "execute", bound(level, offset), with_command=True)

    d = Drawing()
    c.add("Değiştir: rampa kata bağlanır, başlangıcı katın kotu artı fark",
          [one(d, [uid_of(9)], {"kind": "set", "level": "kat-1", "baseOffset": 0.2})])
    d = Drawing()
    c.add("Değiştir: kata göre fark katsız rampada reddedilir", [one(d, [uid_of(9)], {"kind": "set", "baseOffset": 0.2})])
    d, made = with_bound()
    c.add("Değiştir: null kat bağını kaldırır, başlangıç kotu yerinde kalır",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "baseOffset": None})])
    d, made = with_bound()
    c.add("Değiştir: kendi başlangıç kotu yazılınca kat bağı kalkar", [made, one(d, [uid_of(NEW)], {"kind": "set", "base": 0.8})])
    d, made = with_bound()
    c.add("Değiştir: bağlı rampanın katı değişince başlangıcı yeni katı izler",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "level": "kat-1"})])
    d, made = with_bound()
    c.add("Değiştir: bağlı rampanın farkı değişince başlangıcı da değişir",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "baseOffset": -0.3})])
    d, made = with_bound()
    c.add("Değiştir: bağlı rampanın katı kaldırılamaz", [made, one(d, [uid_of(NEW)], {"kind": "set", "level": None})])
    d, made = with_bound()
    c.add("Değiştir: başlangıç kotu ve fark birlikte reddedilir",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "base": 1.0, "baseOffset": 0.0})])
    d = Drawing()
    c.add("Değiştir: merdivene kata göre fark reddedilir", [one(d, [uid_of(8)], {"kind": "set", "baseOffset": 0.0})])
    d, made = with_bound()
    c.add("Değiştir: sonsuz kata göre fark reddedilir",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "baseOffset": 0.0}, non_finite={"operation.baseOffset": "NaN"})])
    d, made = with_bound()
    c.add("Değiştir: bağlı rampanın planı yeni başlangıcı gösterir",
          [made, edit_step(d, "plan", {"uids": [uid_of(NEW)], "operation": {"kind": "set", "level": "kat-1", "baseOffset": 0.5}})])
    return c.cases

def stair_level_cases():
    """docs/adr/0724 §1, §3: a stair's rise bound to its level's height: drawn from it, followed when it changes, set and
    freed; a curved stair's centre post."""
    c = Cases()

    def bound(level="zemin", **kw):
        return design(height=None, heightFromLevel=True, arch={"level": level}, **kw)

    life(c, STAIRS, bound(), "Zemin katın yüksekliğine bağlı merdiven")
    for name, inp in [
        ("kata bağlı, en fazla 18 cm rıhtla 17 rıht", bound(maxRiser=0.18)),
        ("kata bağlı, verilen 20 rıht: rıht yüksekliği katın yüksekliğinden", bound(risers=20)),
        ("kata bağlı U merdiven, kesme yüksekliği 1,10 m", bound(pts=[P(0, 30), P(3, 30), P(3, 32), P(0, 32)], width=1.0,
                                                                 cutHeight=1.1)),
        ("kata bağlı döner merdiven, merkez direğiyle", curved(height=None, heightFromLevel=True, arch={"level": "zemin"}, post=0.2)),
        ("döner merdivenin merkez direği, iki yan korkuluk", curved(post=0.3, railings="both")),
        ("heightFromLevel false: yükseklik kendisi", design(heightFromLevel=False, arch={"level": "zemin"})),
    ]:
        c.add(name, [create_step(Drawing(), STAIRS, "execute", inp)])
    refusals(c, STAIRS, [
        ("yükseklik ve kat bağı birlikte reddedilir", design(heightFromLevel=True, arch={"level": "zemin"}), {}),
        ("katsız merdiven kata bağlanamaz", design(height=None, heightFromLevel=True), {}),
        ("olmayan kata bağlı merdiven reddedilir", bound("yok"), {}),
        ("yüksekliği olmayan kata bağlanamaz", bound("kat-1"), {}),
        ("düz merdivende merkez direği reddedilir", design(post=0.2), {}),
        ("sıfır merkez direği reddedilir", curved(post=0.0), {}),
        ("iç yarıçaptan büyük merkez direği reddedilir", curved(post=2.0), {}),
        ("sonsuz merkez direği reddedilir", curved(post=0.2), {"non_finite": {"stairs[0].post": "NaN"}}),
    ])
    # The level's height raised (a project setting, no undo step): a bound stair's risers follow it, their count kept;
    # one with a height of its own stays.
    raised = [{**LEVELS[0], "height": 3.4}, LEVELS[1]]
    for name, inp in [
        ("kat yükselince bağlı merdivenin rıhtları da yükselir, geri alma adımı olmadan", bound()),
        ("kat yükselince kendi yükseklikli merdiven yerinde kalır", design(arch={"level": "zemin"})),
    ]:
        d = Drawing()
        made = create_step(d, STAIRS, "execute", inp)
        f = copy.deepcopy(d.objs[NEW][2])
        stair_bound(f, raised)
        after = {"kind": "stair", "id": NEW, "layerId": "merdiven", "attrs": {}, **f}
        c.add(name, [made,
                     {"op": "execute", "command": "cad.settings.set", "input": {"arch": {"levels": raised}}, "result": "$any",
                      "within": 1e-9,
                      "expect": {"ids": IDS + [NEW], "entities": {str(NEW): after}, "settings": {"arch": {"levels": raised}},
                                 "canUndo": True, "canRedo": False}},
                     {"op": "undo", "returns": "Merdiven", "expect": {"ids": IDS, "canUndo": False, "canRedo": True}},
                     {"op": "redo", "returns": "Merdiven", "within": 1e-9,
                      "expect": {"ids": IDS + [NEW], "entities": {str(NEW): after}}}])

    def one(d, uids, op, **kw):
        return edit_step(d, "execute", {"uids": uids, "operation": op}, **kw)

    def made_with(inp):
        d = Drawing()
        return d, create_step(d, STAIRS, "execute", inp, with_command=True)

    d = Drawing()
    c.add("Değiştir: merdivene kat verilip yüksekliği kata bağlanır, rıhtı katın yüksekliğinden",
          [one(d, [uid_of(8)], {"kind": "set", "level": "zemin", "heightFromLevel": True})])
    d, made = made_with(bound())
    c.add("Değiştir: rıht sayısı değişince bağlı merdivenin rıhtı katın yüksekliğinden",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "risers": 20})])
    d, made = made_with(bound())
    c.add("Değiştir: kendi rıht yüksekliği kat bağını kaldırır", [made, one(d, [uid_of(NEW)], {"kind": "set", "riserHeight": 0.16})])
    d, made = made_with(bound())
    c.add("Değiştir: false kat bağını kaldırır, rıhtlar yerinde kalır",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "heightFromLevel": False})])
    d, made = made_with(bound())
    c.add("Değiştir: rıht yüksekliği ve kat bağı birlikte reddedilir",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "riserHeight": 0.16, "heightFromLevel": True})])
    d = Drawing()
    c.add("Değiştir: yüksekliği olmayan kata bağlanamaz",
          [one(d, [uid_of(8)], {"kind": "set", "level": "kat-1", "heightFromLevel": True})])
    d = Drawing()
    c.add("Değiştir: katsız merdiven kata bağlanamaz", [one(d, [uid_of(8)], {"kind": "set", "heightFromLevel": True})])
    d, made = made_with(bound())
    c.add("Değiştir: bağlı merdivenin katı kaldırılamaz", [made, one(d, [uid_of(NEW)], {"kind": "set", "level": None})])
    d = Drawing()
    c.add("Değiştir: rampaya kat yüksekliği bağı reddedilir", [one(d, [uid_of(9)], {"kind": "set", "heightFromLevel": True})])
    d, made = made_with(curved())
    c.add("Değiştir: döner merdivene merkez direği, sonra null kaldırır",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "post": 0.25}), one(d, [uid_of(NEW)], {"kind": "set", "post": None})])
    d = Drawing()
    c.add("Değiştir: düz merdivene merkez direği reddedilir", [one(d, [uid_of(8)], {"kind": "set", "post": 0.2})])
    d, made = made_with(curved(post=0.2))
    c.add("Değiştir: merdiven genişleyince sığmayan merkez direği reddedilir",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "width": 2.9})])
    d, made = made_with(curved())
    c.add("Değiştir: sonsuz merkez direği reddedilir",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "post": 0.2}, non_finite={"operation.post": "NaN"})])
    d, made = made_with(bound())
    c.add("Değiştir: bağlı merdivenin planı katın yüksekliğinden rıhtı gösterir",
          [made, edit_step(d, "plan", {"uids": [uid_of(NEW)], "operation": {"kind": "set", "risers": 17}})])
    # docs/adr/8045 §1: balanced turns given and taken away; a landing goes with them.
    d, made = made_with(stair(**BALANCED_L, landing=0.9))
    c.add("Değiştir: L merdivene balansman, sahanlığı kalkar; null sahanlığa döner",
          [made, one(d, [uid_of(NEW)], {"kind": "set", "winders": 5}), one(d, [uid_of(NEW)], {"kind": "set", "winders": None})])
    d, made = made_with(stair(**BALANCED_L))
    c.add("Değiştir: kola sığmayan balansman reddedilir", [made, one(d, [uid_of(NEW)], {"kind": "set", "winders": 11})])
    d = Drawing()
    c.add("Değiştir: düz merdivene balansman reddedilir", [one(d, [uid_of(8)], {"kind": "set", "winders": 5})])
    return c.cases

# ── cad.arch.edit ──────────────────────────────────────────────────────────────────────────────────────────────


FIELDS = [  # wire name, kinds, nullable
    # A mass's name its label (docs/adr/8178).
    ("label", ("grid", "mass"), False), ("bubbles", ("grid",), False), ("bubbleSize", ("grid",), True), ("ends", ("grid",), True),
    ("shape", ("column",), False), ("width", ("column", "stair", "ramp", "beam", "railing"), False), ("depth", ("column",), True),
    ("legs", ("column",), False), ("anchor", ("column",), False), ("rotation", ("column",), False), ("type", ("column",), True), ("tag", ("column", "beam"), True), ("fill", ("column",), False),
    # A column's: its storey's height again (docs/adr/8070 §8).
    ("risers", ("stair",), False), ("riserHeight", ("stair",), False), ("heightFromLevel", ("stair", "column"), False),
    ("post", ("stair",), True), ("tread", ("stair",), False),
    ("landing", ("stair", "ramp"), True), ("cut", ("stair",), True), ("winders", ("stair",), True),
    ("numbering", ("stair",), False),
    ("railings", ("stair", "ramp"), True),
    # A ramp's; a sloped member's (ADR 8130), 0 level.
    ("rise", ("ramp", "beam"), False), ("slope", ("ramp",), True), ("base", ("ramp",), True), ("baseOffset", ("ramp", "beam"), True),
    # A beam's (docs/adr/8041 §1).
    # A beam's (docs/adr/8041 §1); a roof's offset its eaves over its storey's top (docs/adr/8044 §1).
    # A railing's height its top over its floor, its offset its floor over its storey's (docs/adr/8045 §3).
    # A column's own height (docs/adr/8070 §8).
    # A mass's height and bottom over its storey's floor (docs/adr/8178).
    ("height", ("beam", "railing", "column", "mass"), False), ("justify", ("beam",), False), ("offset", ("beam", "roof", "railing", "mass"), False), ("role", ("beam",), False),
    # A column's, a beam's (docs/adr/8041 §2) or a roof's.
    ("material", ("column", "beam", "roof"), True),
    # A post's or a rail's type and name (docs/adr/8070 §8); null: the frame's column or beam again.
    ("member", ("column", "beam"), True),
    # A roof's (docs/adr/8044 §1, §6).
    ("slopes", ("roof",), False), ("thickness", ("roof",), True), ("overhang", ("roof",), True),
    ("gutter", ("roof",), True), ("snowGuard", ("roof",), True), ("parts", ("roof",), False),
    # A roof's layers, all of them (ADR 8071 §8): its thickness theirs; empty: one build-up again.
    ("layers", ("roof",), False),
    # A railing's (docs/adr/8045 §3); null gap: PAİY 38/4's 0.10 m.
    ("infill", ("railing",), False), ("gap", ("railing",), True),
    ("level", ("grid", "column", "stair", "ramp", "beam", "roof", "railing", "mass"), True),
    ("phase", ("grid", "column", "stair", "ramp", "beam", "roof", "railing", "mass"), True),
]
KIND_NAME = {"grid": "aks", "column": "kolon", "stair": "merdiven", "ramp": "rampa", "beam": "kiriş", "roof": "çatı",
             "railing": "korkuluk", "mass": "kütle"}
DEFAULTS = {"bubbles": "both", "shape": "rect", "rotation": 0.0, "fill": False, "numbering": False, "heightFromLevel": False,
            "anchor": "center", "justify": "center", "offset": 0.0, "role": "beam", "parts": [], "infill": "balusters"}
NUMBERS = [("bubbleSize", "Balon çapı"), ("ends", "Kesik aksın ucu"), ("width", "Genişlik"), ("depth", "Boy"),
           ("legs[0]", "L kolonun kolu"), ("legs[1]", "L kolonun kolu"), ("rotation", "Dönüş"),
           ("riserHeight", "Rıht yüksekliği"), ("post", "Merkez direği"), ("tread", "Basamak derinliği"), ("landing", "Sahanlık"),
           ("rise", "Yükseklik"), ("slope", "Eğim"), ("base", "Başlangıç kotu"), ("baseOffset", "Kata göre başlangıç kotu"),
           ("height", "Yükseklik"), ("offset", "Kot farkı"), ("thickness", "Kalınlık"), ("overhang", "Saçak"),
           ("gutter", "Oluk"), ("snowGuard", "Kar siperliği"), ("gap", "Çubuk aralığı")]


def set_field(f, name, value):
    if name == "label":
        name = "name"
    if name in ("level", "phase"):
        arch = dict(f.get("arch", {}))
        if value is None:
            arch.pop(name, None)
        else:
            arch[name] = value
        if arch:
            f["arch"] = arch
        else:
            f.pop("arch", None)
        return
    if name == "base":
        # A base of its own frees a ramp from its level (docs/adr/0723 §2).
        f.pop("baseOffset", None)
    if name == "riserHeight":
        # A riser height of its own frees a stair from its level's height (docs/adr/0724 §1).
        f.pop("heightFromLevel", None)
    if name == "winders" and value is not None:
        # Balanced turns take the landings' place (docs/adr/8045 §1).
        f.pop("landing", None)
    if name == "shape" and value != "lShape":
        # Another shape has no legs (docs/adr/0725 §3).
        f.pop("legs", None)
    if value is None or DEFAULTS.get(name, object()) == value:
        f.pop(name, None)
    else:
        f[name] = value


def problem_of(kind, f, path):
    return {"grid": grid_problem, "column": column_problem, "stair": stair_problem, "ramp": ramp_problem,
            "beam": beam_problem, "roof": roof_problem, "railing": railing_problem, "mass": mass_problem}[kind](f, path)


def edit(d, inp, conflict=False):
    uids = inp["uids"]
    if not uids:
        return refusal("no_entities", "Düzenlenecek aks, kolon, kiriş, merdiven, rampa, çatı, korkuluk ya da kütle verilmedi. En az bir nesnenin kalıcı kimliğini verin.", "uids"), None
    for i, u in enumerate(uids):
        if not is_uid(u):
            return refusal("invalid_uid", f"“{u}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.", f"uids[{i}]"), None
    found, seen = [], set()
    for i, u in enumerate(uids):
        if u in seen:
            continue
        seen.add(u)
        oid = int(u[7:]) if u.startswith("$uidOf:") else None
        if oid not in d.objs:
            return refusal("entity_not_found", f"“{u}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.", f"uids[{i}]"), None
        found.append((i, oid))
    for i, oid in found:
        if d.objs[oid][0] not in KIND_NAME:
            return refusal("not_arch_element", "Nesne aks, kolon, kiriş, merdiven, rampa, çatı, korkuluk ya da kütle değil; Mimari nesneyi düzenle yalnız bunları değiştirir.", f"uids[{i}]"), None
    op = inp["operation"]
    out, warnings = [], []
    if op["kind"] == "set":
        given = [(n, kinds, nul) for n, kinds, nul in FIELDS if n in op]
        if not given:
            return refusal("nothing_to_set", "Değiştirilecek bir alan verilmedi.", "operation"), None
        for _, oid in found:
            kind = d.objs[oid][0]
            bad = next((n for n, kinds, _ in given if kind not in kinds), None)
            if bad:
                return refusal("field_not_for_kind", f"“{bad}” alanı {KIND_NAME[kind]} nesnesinde yok.", f"operation.{bad}"), None
        for n, name in NUMBERS:
            v = op.get("legs", [None, None])[int(n[5])] if n.startswith("legs[") else op.get(n)
            if v is not None and not math.isfinite(v):
                return not_finite(name, f"operation.{n}"), None
        # A roof's slopes and parts (docs/adr/8044 §1, §6).
        for k, x in enumerate(op.get("slopes") or []):
            if x is not None and not math.isfinite(x):
                return not_finite("Eğim", f"operation.slopes[{k}]"), None
        r = roof_parts_not_finite(op.get("parts"), "operation")
        if r:
            return r, None
        if "riserHeight" in op and op.get("heightFromLevel") is True:
            return refusal("invalid_stair", "Rıht yüksekliği ya kendisi (riserHeight) ya katın yüksekliğinden (heightFromLevel) "
                                            "verilir; ikisi birden verilmez.", "operation.heightFromLevel"), None
        if "height" in op and op.get("heightFromLevel") is True:
            return refusal("invalid_column", "Kolonun yüksekliği ya kendisi (height) ya da katın yüksekliğinden (heightFromLevel) "
                                             "verilir; ikisi birden verilmez.", "operation.heightFromLevel"), None
        if "base" in op and "baseOffset" in op:
            return refusal("invalid_ramp", BOTH_BASES, "operation.baseOffset"), None
        for i, oid in found:
            kind, ly, f = d.objs[oid]
            f = copy.deepcopy(f)
            for n, _, _ in given:
                # A column's height of its own, or its storey's again (docs/adr/8070 §8).
                if kind == "column" and n == "heightFromLevel":
                    if op[n] is True:
                        f.pop("height", None)
                    continue
                # A roof's layers (ADR 8071 §8): its own thickness given up; none, one build-up again.
                if kind == "roof" and n == "layers":
                    f.pop("thickness", None)
                    if op[n]:
                        f["layers"] = op[n]
                    else:
                        f.pop("layers", None)
                    continue
                set_field(f, n, op[n])
            # A sloped member's rise 0 levels it; one made the frame's beam again is level (ADR 8130).
            if kind == "beam" and (f.get("rise") == 0.0 or ("member" in op and op["member"] is None)):
                f.pop("rise", None)
            path = f"uids[{i}]"
            r = problem_of(kind, f, path)
            if r:
                return r, None
            if kind == "column":
                r = settled_on(d, f, path)
                if r:
                    return r, None
            r = level_check(f.get("arch"), "operation.level")
            if r:
                return r, None
            if kind == "ramp":
                level_bound(f)
                warnings += ramp_warnings(f, path)
            if kind == "stair":
                # Bound now (docs/adr/0724 §1): its level must have a height; its riser height read from it.
                if op.get("heightFromLevel") is True and f.get("heightFromLevel"):
                    lv = level_of((f.get("arch") or {}).get("level"))
                    if lv is None or lv.get("height") is None or not f.get("risers"):
                        return refusal("invalid_stair", "Merdivenin katının yüksekliği yok; merdiven onu izleyemez. Proje "
                                                        "ayarları › Mimari'de katın yüksekliğini verin.", "operation.heightFromLevel"), None
                stair_bound(f)
                warnings += stair_warnings(f, path)
            out.append((oid, f))
    elif op["kind"] == "renumber":
        kinds = [d.objs[oid][0] for _, oid in found]
        if kinds[0] not in ("grid", "column") or any(k != kinds[0] for k in kinds):
            return refusal("mixed_kinds", "Numarala yalnız aksları ya da yalnız kolonları numaralar; ikisi birlikte ya da başka tür verilmez.", "uids"), None
        label = op["start"]
        for k, (i, oid) in enumerate(found):
            if k:
                label = next_label(label)
            kind, ly, f = d.objs[oid]
            f = copy.deepcopy(f)
            f["name" if kind == "grid" else "tag"] = label
            r = problem_of(kind, f, f"uids[{i}]")
            if r:
                return r, None
            out.append((oid, f))
    elif op["kind"] == "attach":
        for _, oid in found:
            kind = d.objs[oid][0]
            if kind != "column":
                return refusal("field_not_for_kind", f"Akslara yalnız kolon bağlanır; {KIND_NAME[kind]} bağlanmaz.", "operation.grids"), None
        for i, oid in found:
            f = copy.deepcopy(d.objs[oid][2])
            f["grids"] = op["grids"]
            f.pop("place", None)
            f.pop("broken", None)
            r = settled_on(d, f, "operation")
            if r:
                return r, None
            out.append((oid, f))
    elif op["kind"] == "detach":
        for i, oid in found:
            kind = d.objs[oid][0]
            if kind != "column":
                return refusal("field_not_for_kind", f"Bağı yalnız kolonun kopar; {KIND_NAME[kind]} bağlı değildir.", "operation"), None
            f = copy.deepcopy(d.objs[oid][2])
            for k in ("grids", "place", "broken"):
                f.pop(k, None)
            out.append((oid, f))
    r = revision(inp, conflict)
    if r:
        return r, None
    for i, oid in found:
        if d.objs[oid][1] == "kilitli":
            return refusal("layer_locked", f"“Kilitli katman” katmanı kilitli; üzerindeki {KIND_NAME[d.objs[oid][0]]} düzenlenemez. Kilidi Katmanlar panelinden açın.", f"uids[{i}]"), None
    return {"warnings": warnings}, out


def edit_step(d, op, inp, non_finite=None, conflict=False):
    result, work = edit(d, with_non_finite(inp, non_finite or {}), conflict)
    s = {"op": op}
    if op == "execute" or op == "plan" or op == "validate":
        s["command"] = EDIT
    s["input"] = inp
    if non_finite:
        s["nonFinite"] = non_finite
    if work is None:
        s["result"] = result
        s["expect"] = {"ids": d.ids(), "revision": "same"}
        return s
    if op == "validate":
        s["result"] = {"status": "completed", "output": None, "warnings": result["warnings"]}
        s["expect"] = {"ids": d.ids(), "revision": "same"}
        return s
    if op == "plan":
        out = [{"kind": d.objs[oid][0], "id": oid, "layerId": d.objs[oid][1], "attrs": {}, **f} for oid, f in work]
        s["result"] = {"status": "completed", "output": {"elements": out, "revision": "$current"}, "warnings": result["warnings"]}
        s["within"] = 1e-9
        s["expect"] = {"ids": d.ids(), "revision": "same"}
        return s
    for oid, f in work:
        k, ly, _ = d.objs[oid]
        d.objs[oid] = (k, ly, f)
    followed = d.follow()
    changed = [oid for oid, _ in work]
    s["result"] = {"status": "completed", "output": {"elements": [entity(d, oid) for oid in changed], "revision": "$current"},
                   "warnings": result["warnings"]}
    s["within"] = 1e-9
    s["expect"] = {"ids": d.ids(), "entities": {str(i): entity(d, i) for i in changed + [x for x in followed if x not in changed]},
                   "canUndo": True, "dirty": True, "revision": "changed"}
    return s


def edit_cases():
    c = Cases()

    def with_column(**kw):
        d = Drawing()
        made = create_step(d, COLUMNS, "execute", col([{"at": P(3, 3), "width": 0.3, **kw}]), with_command=True)
        return d, made, d.next - 1

    def one(d, uids, op, **kw):
        return edit_step(d, "execute", {"uids": uids, "operation": op}, **kw)

    d = Drawing()
    c.add("Değiştir: aksın etiketi, balonları ve balon çapı", [one(d, [uid_of(1)], {"kind": "set", "label": "A1", "bubbles": "end", "bubbleSize": 12.0})])
    d = Drawing()
    c.add("Değiştir: null balon çapını kaldırır", [one(d, [uid_of(2)], {"kind": "set", "bubbleSize": 12.0}),
                                                   one(d, [uid_of(2)], {"kind": "set", "bubbleSize": None})])
    d, made, k = with_column()
    c.add("Değiştir: kolonun biçimi, ölçüleri, dönüşü, türü, etiketi ve dolgusu", [made, one(d, [uid_of(k)], {"kind": "set", "shape": "round", "width": 0.45, "rotation": 0.3, "type": "Çelik", "tag": "S4", "fill": True})])
    d, made, k = with_column(depth=0.6, type="Betonarme")
    c.add("Değiştir: null kolonun boyunu ve türünü kaldırır", [made, one(d, [uid_of(k)], {"kind": "set", "depth": None, "type": None})])
    # A column's material (docs/adr/8041 §2): null back to Betonarme.
    d, made, k = with_column(material="Çelik")
    c.add("Değiştir: kolonun malzemesi; null Betonarme'ye döndürür", [made, one(d, [uid_of(k)], {"kind": "set", "material": "Ahşap"}),
                                                                       one(d, [uid_of(k)], {"kind": "set", "material": None})])
    d = Drawing()
    c.add("Değiştir: merdivenin rıhtları uyarılarıyla", [one(d, [uid_of(8)], {"kind": "set", "risers": 17, "riserHeight": 0.18})])
    d = Drawing()
    c.add("Değiştir: merdivenin sahanlığı, kesmesi ve numaraları", [one(d, [uid_of(8)], {"kind": "set", "landing": 1.0, "cut": 8, "numbering": True})])
    d = Drawing()
    c.add("Değiştir: rampanın eğimi uymayınca uyarı", [one(d, [uid_of(9)], {"kind": "set", "slope": 8.0})])

    # A mass's name, height, bottom and storey (docs/adr/8178); its rings and height refused as a space's.
    def with_mass(**kw):
        d = Drawing()
        made = create_step(d, MASSES, "execute", mass(**kw), with_command=True)
        return d, made, d.next - 1

    d, made, k = with_mass(arch={"level": "zemin"})
    c.add("Değiştir: kütlenin adı, yüksekliği ve taban kot farkı",
          [made, one(d, [uid_of(k)], {"kind": "set", "label": "Blok B", "height": 21.0, "offset": 0.5})])
    d, made, k = with_mass(offset=3.0)
    c.add("Değiştir: kütlenin katı; sıfır taban kot farkı yazılmaz",
          [made, one(d, [uid_of(k)], {"kind": "set", "level": "kat-1", "offset": 0.0})])
    d, made, k = with_mass()
    c.add("Değiştir: sıfır yükseklikli kütle reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "height": 0.0})])
    d, made, k = with_mass()
    c.add("Değiştir: kütlede olmayan alan reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "width": 2.0})])
    d, made, k = with_mass()
    c.add("Değiştir: kütlenin boş adı reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "label": " "})])

    # A beam's fields (docs/adr/8041 §1).
    def with_beam(**kw):
        d = Drawing()
        made = create_step(d, BEAMS, "execute", beam(**kw), with_command=True)
        return d, made, d.next - 1

    d, made, k = with_beam(tag="K101")
    c.add("Değiştir: kirişin ölçüleri, hizası, kot farkı, numarası ve malzemesi",
          [made, one(d, [uid_of(k)], {"kind": "set", "width": 0.3, "height": 0.6, "justify": "left", "offset": -0.05,
                                      "tag": "K201", "material": "Betonarme C30"})])
    d, made, k = with_beam(tag="K101", material="Çelik", justify="right", offset=0.1)
    c.add("Değiştir: kirişin varsayılana dönen alanları yazılmaz, null numarayı ve malzemeyi kaldırır",
          [made, one(d, [uid_of(k)], {"kind": "set", "justify": "center", "offset": 0.0, "tag": None, "material": None})])
    d, made, k = with_beam()
    c.add("Değiştir: kirişin katı ve tadilat durumu", [made, one(d, [uid_of(k)], {"kind": "set", "level": "zemin", "phase": "existing"})])
    # Its role and base (docs/adr/8041 §3): a beam made a lintel at 2.10; null base and the beam's role back.
    d, made, k = with_beam()
    c.add("Değiştir: kirişi lentoya çevirir, kattan yüksekliğiyle",
          [made, one(d, [uid_of(k)], {"kind": "set", "role": "lintel", "baseOffset": 2.1, "height": 0.2})])
    d, made, k = with_beam(role="bondBeam", baseOffset=1.0)
    c.add("Değiştir: null kattan yükseklik ve kiriş türü varsayılana döner",
          [made, one(d, [uid_of(k)], {"kind": "set", "role": "beam", "baseOffset": None})])
    d, made, k = with_beam()
    c.add("Değiştir: kirişe 6 m yükseklik reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "height": 6.0})])
    d, made, k = with_beam()
    c.add("Değiştir: sonsuz kot farkı reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "offset": 0.2}, non_finite={"operation.offset": "NaN"})])
    d = Drawing()
    c.add("Değiştir: kolona kirişin yüksekliği reddedilir", [one(d, [uid_of(9)], {"kind": "set", "height": 0.5})])
    # Dikme ve kayıt (docs/adr/8070 §8): a column a post and back, its own height and its storey's again; a beam a rail.
    d, made, k = with_column()
    c.add("Değiştir: kolon dikme olur, null kolona döndürür",
          [made, one(d, [uid_of(k)], {"kind": "set", "member": {"predefined": "POST"}, "material": "Çelik"}),
           one(d, [uid_of(k)], {"kind": "set", "member": None})])
    d, made, k = with_column(member={"predefined": "POST"})
    c.add("Değiştir: dikmenin tipi ve adı", [made, one(d, [uid_of(k)], {"kind": "set", "member": {"predefined": "USERDEFINED",
                                                                                                    "name": "Saçak dikmesi"}})])
    d, made, k = with_column()
    c.add("Değiştir: kolonun kendi yüksekliği, heightFromLevel katınkine döndürür",
          [made, one(d, [uid_of(k)], {"kind": "set", "height": 2.4}),
           one(d, [uid_of(k)], {"kind": "set", "heightFromLevel": True})])
    d, made, k = with_column(height=2.4, member={"predefined": "POST"})
    c.add("Değiştir: dikmenin yüksekliği", [made, one(d, [uid_of(k)], {"kind": "set", "height": 3.2})])
    d, made, k = with_column()
    c.add("Değiştir: kolonun yüksekliği ve heightFromLevel birlikte reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "height": 2.4, "heightFromLevel": True})])
    d, made, k = with_column()
    c.add("Değiştir: adsız kullanıcı tanımlı dikme reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "member": {"predefined": "USERDEFINED"}})])
    d, made, k = with_beam()
    c.add("Değiştir: kiriş kayıt olur, null kirişe döndürür",
          [made, one(d, [uid_of(k)], {"kind": "set", "member": {"predefined": "USERDEFINED", "name": "Kayıt"}}),
           one(d, [uid_of(k)], {"kind": "set", "member": None})])
    d, made, k = with_beam(member={"predefined": "USERDEFINED", "name": "Kayıt"})
    c.add("Değiştir: kayıt lentoya çevrilemez", [made, one(d, [uid_of(k)], {"kind": "set", "role": "lintel", "baseOffset": 2.1})])
    # Eğimli eleman (ADR 8130): a member's rise; 0 levels it; the frame's beam is level.
    d, made, k = with_beam(width=0.05, height=0.1, baseOffset=2.5, member={"predefined": "RAFTER"})
    c.add("Değiştir: merteğe yükselme verilir, 0 düzler",
          [made, one(d, [uid_of(k)], {"kind": "set", "rise": 2.0}), one(d, [uid_of(k)], {"kind": "set", "rise": 0.0})])
    d, made, k = with_beam(width=0.05, height=0.1, member={"predefined": "BRACE"}, rise=1.0)
    c.add("Değiştir: eğimli payanda çerçevenin kirişine dönünce düzleşir", [made, one(d, [uid_of(k)], {"kind": "set", "member": None})])
    d, made, k = with_beam()
    c.add("Değiştir: çerçevenin kirişine yükselme verilmez", [made, one(d, [uid_of(k)], {"kind": "set", "rise": 1.0})])
    d = Drawing()
    c.add("Değiştir: merdivene eleman reddedilir", [one(d, [uid_of(8)], {"kind": "set", "member": {"predefined": "POST"}})])
    d, made, k = with_beam()
    c.add("Değiştir: kirişe kolonun dolgusu reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "fill": True})])
    # A roof's fields and parts (docs/adr/8044 §1, §6): its chimneys and windows written whole, as the tools add them.
    def with_roof(**kw):
        d = Drawing()
        made = create_step(d, ROOFS, "execute", roof(**kw), with_command=True)
        return d, made, d.next - 1

    d, made, k = with_roof()
    c.add("Değiştir: çatıya duman bacası ve çatı penceresi", [made, one(d, [uid_of(k)], {"kind": "set", "parts": [CHIMNEY, WINDOW]})])
    d, made, k = with_roof(parts=[CHIMNEY, VENT])
    c.add("Değiştir: boş liste çatının bacalarını kaldırır", [made, one(d, [uid_of(k)], {"kind": "set", "parts": []})])
    d, made, k = with_roof(overhang=0.5)
    c.add("Değiştir: çatının eğimleri, kot farkı, kalınlığı, saçağı ve kaplaması",
          [made, one(d, [uid_of(k)], {"kind": "set", "slopes": [40.0, None, 40.0, None], "offset": 0.1, "thickness": 0.35,
                                      "overhang": 0.6, "material": "Kayrak"})])
    d, made, k = with_roof(offset=0.1, thickness=0.3, overhang=0.5, material="Kayrak")
    c.add("Değiştir: null çatının kalınlığını, saçağını ve kaplamasını kaldırır, sıfır kot farkı yazılmaz",
          [made, one(d, [uid_of(k)], {"kind": "set", "offset": 0.0, "thickness": None, "overhang": None, "material": None})])
    d, made, k = with_roof()
    c.add("Değiştir: çatının katı ve tadilat durumu", [made, one(d, [uid_of(k)], {"kind": "set", "level": "kat-1", "phase": "new"})])
    d, made, k = with_roof()
    c.add("Değiştir: çatının dışındaki baca reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "parts": [{**CHIMNEY, "at": P(15, 55)}]})])
    d, made, k = with_roof(parts=[WINDOW])
    c.add("Değiştir: düzleşen çatının penceresi reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "slopes": [None] * 4})])
    d, made, k = with_roof()
    c.add("Değiştir: eğim sayısı kenarlardan az reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "slopes": [33.0, 33.0]})])
    d, made, k = with_roof()
    c.add("Değiştir: sonsuz çatı eğimi reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "slopes": [33.0] * 4}, non_finite={"operation.slopes[2]": "NaN"})])
    d, made, k = with_roof()
    c.add("Değiştir: sonsuz baca eni reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "parts": [CHIMNEY]}, non_finite={"operation.parts[0].width": "Infinity"})])
    d, made, k = with_roof()
    c.add("Değiştir: sonsuz saçak reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "overhang": 0.5}, non_finite={"operation.overhang": "NaN"})])
    d, made, k = with_roof()
    c.add("Değiştir: sıfır kalınlıklı çatı reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "thickness": 0.0})])
    d, made, k = with_roof()
    c.add("Değiştir: çatıya kirişin yüksekliği reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "height": 0.5})])
    d = Drawing()
    c.add("Değiştir: merdivene çatının bacaları reddedilir", [one(d, [uid_of(8)], {"kind": "set", "parts": []})])
    # A roof's gutter and snow guard (docs/adr/8044 §8): set, then null takes them away.
    d, made, k = with_roof()
    c.add("Değiştir: çatıya oluk ve kar siperliği, null kaldırır",
          [made, one(d, [uid_of(k)], {"kind": "set", "gutter": 0.15, "snowGuard": 0.3}),
           one(d, [uid_of(k)], {"kind": "set", "gutter": None, "snowGuard": None})])
    d, made, k = with_roof()
    c.add("Değiştir: 3 m içerideki kar siperliği reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "snowGuard": 3.0})])
    # A roof's layers (ADR 8071 §8): given, its own thickness given up; taken away, one build-up again.
    d, made, k = with_roof(thickness=0.3)
    c.add("Değiştir: çatıya katmanlar verilir, kalınlığı onların toplamı olur",
          [made, one(d, [uid_of(k)], {"kind": "set", "layers": ROOF_BUILD_UP})])
    d, made, k = with_roof(layers=ROOF_BUILD_UP)
    c.add("Değiştir: boş liste çatının katmanlarını kaldırır", [made, one(d, [uid_of(k)], {"kind": "set", "layers": []})])
    d, made, k = with_roof(layers=ROOF_BUILD_UP)
    c.add("Değiştir: katmanlı çatıya kalınlık verilmez", [made, one(d, [uid_of(k)], {"kind": "set", "thickness": 0.3})])
    d, made, k = with_roof()
    c.add("Değiştir: sırası bozuk katmanlar reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "layers": [{"kind": "rafters", "thickness": 0.12},
                                                                  {"kind": "covering", "thickness": 0.03}]})])
    d, made, k = with_roof()
    c.add("Değiştir: sonsuz oluk reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "gutter": 0.15}, non_finite={"operation.gutter": "NaN"})])

    # A railing's fields (docs/adr/8045 §3).
    def with_railing(**kw):
        d = Drawing()
        made = create_step(d, RAILINGS, "execute", railing(**kw), with_command=True)
        return d, made, d.next - 1

    d, made, k = with_railing()
    c.add("Değiştir: korkuluğun yüksekliği, küpeştesi, dolgusu ve kot farkı",
          [made, one(d, [uid_of(k)], {"kind": "set", "height": 1.2, "width": 0.06, "infill": "glass", "offset": 0.05})])
    d, made, k = with_railing(gap=0.09, infill="solid", offset=0.1)
    c.add("Değiştir: null çubuk aralığını kaldırır, varsayılan dolgu ve sıfır kot farkı yazılmaz",
          [made, one(d, [uid_of(k)], {"kind": "set", "gap": None, "infill": "balusters", "offset": 0.0})])
    d, made, k = with_railing()
    c.add("Değiştir: korkuluğun katı ve tadilat durumu", [made, one(d, [uid_of(k)], {"kind": "set", "level": "zemin", "phase": "existing"})])
    d, made, k = with_railing()
    c.add("Değiştir: sıfır yükseklikli korkuluk reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "height": 0.0})])
    d, made, k = with_railing()
    c.add("Değiştir: 1 m'den geniş çubuk aralığı reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "gap": 1.5})])
    d, made, k = with_railing()
    c.add("Değiştir: sonsuz çubuk aralığı reddedilir",
          [made, one(d, [uid_of(k)], {"kind": "set", "gap": 0.1}, non_finite={"operation.gap": "NaN"})])
    d, made, k = with_railing()
    c.add("Değiştir: korkuluğa merdivenin basamağı reddedilir", [made, one(d, [uid_of(k)], {"kind": "set", "tread": 0.3})])
    d = Drawing()
    c.add("Değiştir: merdivene korkuluğun dolgusu reddedilir", [one(d, [uid_of(8)], {"kind": "set", "infill": "glass"})])
    d = Drawing()
    c.add("Değiştir: null rampanın eğimini kaldırır, başlangıç kotu", [one(d, [uid_of(9)], {"kind": "set", "slope": None, "base": 0.45})])
    d = Drawing()
    c.add("Değiştir: genişlik merdivene ve rampaya birlikte", [one(d, [uid_of(8), uid_of(9)], {"kind": "set", "width": 1.4})])
    d = Drawing()
    c.add("Değiştir: merdivene ve rampaya iki yan korkuluk (ADR 0705)", [one(d, [uid_of(8), uid_of(9)], {"kind": "set", "railings": "both"})])
    d = Drawing()
    c.add("Değiştir: korkuluk yanı sola, sonra null kaldırır", [one(d, [uid_of(8)], {"kind": "set", "railings": "left"}),
                                                              one(d, [uid_of(8)], {"kind": "set", "railings": None})])
    d = Drawing()
    c.add("Değiştir: aksa korkuluk reddedilir", [one(d, [uid_of(1)], {"kind": "set", "railings": "right"})])
    d = Drawing()
    c.add("Değiştir: kat ve tadilat durumu her türde, null kaldırır", [one(d, [uid_of(1), uid_of(8)], {"kind": "set", "level": "kat-1", "phase": "new"}),
                                                             one(d, [uid_of(1)], {"kind": "set", "level": None})])
    d = Drawing()
    c.add("Numarala: akslar verilen sırayla", [one(d, [uid_of(2), uid_of(1), uid_of(7)], {"kind": "renumber", "start": "1"})])
    d, made, k = with_column()
    d2 = d
    made2 = create_step(d2, COLUMNS, "execute", col([{"at": P(4, 4), "width": 0.3}]), with_command=True)
    c.add("Numarala: kolonların etiketleri", [made, made2, one(d2, [uid_of(k), uid_of(k + 1)], {"kind": "renumber", "start": "K1"})])
    d, made, k = with_column()
    c.add("Akslara bağla: kolon kesişime gider (B-2)", [made, one(d, [uid_of(k)], {"kind": "attach", "grids": [uid_of(2), uid_of(4)]})])
    d, made, k = with_column(grids=[uid_of(1), uid_of(3)])
    c.add("Bağı kopar: kolon yerinde kalır", [made, one(d, [uid_of(k)], {"kind": "detach"})])
    d, made, k = with_column(grids=[uid_of(1), uid_of(3)])
    c.add("Aksın etiketi değişince bağlı kolonun konumu da değişir", [made, one(d, [uid_of(1)], {"kind": "set", "label": "D"})])
    d, made, k = with_column(grids=[uid_of(1), uid_of(3)])
    c.add("Akslar numaralanınca bağlı kolonun konumu izler", [made, one(d, [uid_of(1), uid_of(3)], {"kind": "renumber", "start": "E"})])
    d = Drawing()
    c.add("Değiştir: kısa basamak yolu uzun bırakır, Blondel dışı", [one(d, [uid_of(8)], {"kind": "set", "tread": 0.2})])
    d = Drawing()
    c.add("Değiştir: kat verilince rıhtlar katın yüksekliğiyle denetlenir", [one(d, [uid_of(8)], {"kind": "set", "level": "zemin"})])
    d = Drawing()
    inp = ramp(pts=[P(0, 40), P(4, 40), P(4, 44)])
    inp["ramps"][0].pop("slope")
    made = create_step(d, RAMPS, "execute", inp, with_command=True)
    c.add("Değiştir: sahanlık bütün yolu alınca ramp_no_run", [made, one(d, [uid_of(d.next - 1)], {"kind": "set", "landing": 20.0})])
    d = Drawing()
    c.add("Doğrula yazmaz", [edit_step(d, "validate", {"uids": [uid_of(8)], "operation": {"kind": "set", "tread": 0.3}})])
    d = Drawing()
    c.add("Plan yazmadan gösterir", [edit_step(d, "plan", {"uids": [uid_of(8)], "operation": {"kind": "set", "tread": 0.3}})])
    d = Drawing()
    c.add("Yazılır ve geri alınır", [one(d, [uid_of(9)], {"kind": "set", "rise": 0.6}),
                                     {"op": "undo", "returns": "Mimari nesneyi düzenle", "expect": {"canRedo": True, "revision": "changed"}}])
    for name, inp, kw in [
        ("kimlik verilmezse reddedilir", {"uids": [], "operation": {"kind": "detach"}}, {}),
        ("geçersiz kimlik reddedilir", {"uids": ["aks"], "operation": {"kind": "detach"}}, {}),
        ("olmayan nesne reddedilir", {"uids": [MISSING], "operation": {"kind": "detach"}}, {}),
        ("mimari olmayan nesne reddedilir", {"uids": [uid_of(6)], "operation": {"kind": "set", "level": "zemin"}}, {}),
        ("boş değişiklik reddedilir", {"uids": [uid_of(1)], "operation": {"kind": "set"}}, {}),
        ("aksın genişliği yok", {"uids": [uid_of(1)], "operation": {"kind": "set", "width": 1.0}}, {}),
        ("merdivenin etiketi yok", {"uids": [uid_of(8)], "operation": {"kind": "set", "label": "M"}}, {}),
        ("rampanın rıhtı yok, merdiven ve rampa birlikte", {"uids": [uid_of(8), uid_of(9)], "operation": {"kind": "set", "risers": 12}}, {}),
        ("sonsuz genişlik reddedilir", {"uids": [uid_of(8)], "operation": {"kind": "set", "width": 1.0}}, {"non_finite": {"operation.width": "NaN"}}),
        ("sıfır enli rampa reddedilir", {"uids": [uid_of(9)], "operation": {"kind": "set", "width": 0.0}}, {}),
        ("sıfır rıht reddedilir", {"uids": [uid_of(8)], "operation": {"kind": "set", "risers": 0}}, {}),
        ("boş aks etiketi reddedilir", {"uids": [uid_of(1)], "operation": {"kind": "set", "label": " "}}, {}),
        ("olmayan kat reddedilir", {"uids": [uid_of(9)], "operation": {"kind": "set", "level": "yok"}}, {}),
        ("aks ve merdiven birlikte numaralanmaz", {"uids": [uid_of(1), uid_of(8)], "operation": {"kind": "renumber", "start": "A"}}, {}),
        ("merdiven numaralanmaz", {"uids": [uid_of(8)], "operation": {"kind": "renumber", "start": "1"}}, {}),
        ("aks akslara bağlanmaz", {"uids": [uid_of(1)], "operation": {"kind": "attach", "grids": [uid_of(2), uid_of(3)]}}, {}),
        ("rampanın bağı koparılmaz", {"uids": [uid_of(9)], "operation": {"kind": "detach"}}, {}),
        ("kilitli katmandaki aks düzenlenmez", {"uids": [uid_of(5)], "operation": {"kind": "set", "label": "L"}}, {}),
        ("geçersiz beklenen sürüm reddedilir", {"uids": [uid_of(1)], "operation": {"kind": "set", "label": "Q"}, "expectedRevision": "07"}, {}),
    ]:
        c.add(name, [edit_step(Drawing(), "execute", inp, **kw)])
    d, made, k = with_column()
    c.add("sıfır enli kolon reddedilir", [made, edit_step(d, "execute", {"uids": [uid_of(k)], "operation": {"kind": "set", "width": 0.0}})])
    d, made, k = with_column()
    c.add("paralel akslara bağlanmaz", [made, edit_step(d, "execute", {"uids": [uid_of(k)], "operation": {"kind": "attach", "grids": [uid_of(1), uid_of(2)]}})])
    d, made, k = with_column()
    c.add("aks olmayana bağlanmaz", [made, edit_step(d, "execute", {"uids": [uid_of(k)], "operation": {"kind": "attach", "grids": [uid_of(6), uid_of(1)]}})])
    d = Drawing()
    made = edit_step(d, "execute", {"uids": [uid_of(1)], "operation": {"kind": "set", "label": "Q"}})
    stale = edit_step(d, "execute", {"uids": [uid_of(1)], "operation": {"kind": "set", "label": "R"}, "expectedRevision": "$prepared"}, conflict=True)
    c.add("sürüm değişince yazılmaz (çakışma)", [{"op": "captureRevision", "as": "prepared"}, made, stale])
    return c.cases


def document(command, title, cases):
    note = ("ADR 0343 §1–§4. Beklenenler scripts/fixtures/arch_command_cases.py'nin ADR'den yazılmış kurallarından, KentOS kodu olmadan; "
            "akslar düz ve eksenlere paralel, kesişimleri kesirlerle. Kurulumdaki çizimde 9 nesne var; yeni nesne 10'dan başlar.")
    return {"format": "kentos.command-cases", "version": 1, "command": command, "commandVersion": 1, "title": title, "note": note,
            "setup": SETUP, "cases": cases}


def files():
    return {
        "cad.grids.create.json": document(GRIDS, "Aks: tek aks, seri, etiketlerin sırası, balonlar, yaylı aks; doğrulama, plan, yazma, geri alma, retler", grid_cases()),
        "cad.columns.create.json": document(COLUMNS, "Kolon: merkezden, akslara bağlı, aks kesişimleri, etiketler; aksla gitmek; retler", column_cases()),
        "cad.stairs.create.json": document(STAIRS, "Merdiven: düz, L, U; sahanlık, kesme, numaralar; denetimlerin uyarıları; retler", stair_cases()),
        "cad.stairs.create.design.json": document(STAIRS, "Merdiven yükseklikten: rıht sayısı ve yüksekliği, kesme yüksekliği, yola sığdırma, tek sahanlıklı U; retler (ADR 0704)", design_cases()),
        "cad.stairs.create.curved.json": document(STAIRS, "Döner merdiven: yaylı yürüme çizgisi, yükseklikten rıhtlara göre biten yay, iki yön, kesme ve korkuluk, ayna; retler (ADR 0709)", curved_cases()),
        "cad.ramps.create.json": document(RAMPS, "Rampa: düz, L, U; eğim, başlangıç kotu, sahanlık; denetimlerin uyarıları; retler", ramp_cases()),
        "cad.beams.create.json": document(BEAMS, "Kiriş: eksen, genişlik, yükseklik, hiza, kot farkı, numara, malzeme; doğrulama, plan, yazma, geri alma; retler (ADR 8041 §1)", beam_cases()),
        "cad.railings.create.json": document(RAILINGS, "Korkuluk: çizgi, kapalı, yükseklik (PAİY 38/1 1,10 m), küpeşte, dolgu, çubuk aralığı (PAİY 38/4 0,10 m), kot farkı; doğrulama, plan, yazma, geri alma; retler (ADR 8045 §3)", railing_cases()),
        "cad.masses.create.json": document(MASSES, "Kütle: oturum (delikli, çok parçalı), yükseklik, taban kot farkı, ad, kat; doğrulama, plan, yazma, geri alma; retler (ADR 8178)", mass_cases()),
        "cad.roofs.create.json": document(ROOFS, "Çatı: saçak çizgisi, kenarların eğimi ya da kalkanı, kot farkı, kalınlık, saçak, kaplama; doğrulama, plan, yazma, geri alma; retler (ADR 8044 §1)", roof_cases()),
        "cad.ramps.create.design.json": document(RAMPS, "Rampa eğimden: son kol eğime göre, üst üste sahanlık bir kez, korkuluk; retler (ADR 0705)", ramp_design_cases()),
        "cad.ramps.create.levels.json": document(RAMPS, "Rampa katına bağlı: başlangıcı katın kotu artı fark, kat yükselince izler; değiştir, bağı kaldır; retler (ADR 0723 §2)", ramp_level_cases()),
        "cad.stairs.create.levels.json": document(STAIRS, "Merdiven katın yüksekliğine bağlı: rıhtları katın yüksekliğinden, kat değişince izler; değiştir, bağı kaldır; döner merdivenin merkez direği; retler (ADR 0724 §1, §3)", stair_level_cases()),
        "cad.grids.create.system.json": document(GRIDS, "Aks ağı: iki yönde aralık listeleri, açı, uzatma, ilk adlar, kesişimlerde akslara bağlı kolonlar; retler (ADR 0707)", system_cases()),
        "cad.grids.create.radial.json": document(GRIDS, "Eğrisel aks ağı ve kesik aks: radyal akslar ve yaylar, açılar, uzatma, ilk adlar, kesişimlerde akslara bağlı kolonlar; kesik aks, seri ve ağ; retler (ADR 0725 §1, §5)", radial_cases()),
        "cad.columns.create.forms.json": document(COLUMNS, "Kolonun hizası ve L kolon: dokuz nokta, akslara bağlı hizalı kolon, kesişimler ve aks ağı; L'nin kolları; retler (ADR 0725 §2, §3)", form_cases()),
        "cad.arch.edit.forms.json": document(EDIT, "Mimari nesneyi düzenle: hiza, L kolon, kesik aks; aksla giden hizalı kolon, aynalanan kolon; retler (ADR 0725 §2, §3, §5)", form_edit_cases()),
        "cad.arch.edit.json": document(EDIT, "Mimari nesneyi düzenle: değiştir, numarala, akslara bağla, bağı kopar; kolonun akslarla gitmesi; retler", edit_cases()),
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    bad = 0
    for name, doc in files().items():
        path = OUT / name
        text = json.dumps(xyz_wire.wire(doc), ensure_ascii=False, indent=2) + "\n"
        assert len(doc["cases"]) >= 20, (name, len(doc["cases"]))
        if args.check:
            if not path.exists() or path.read_text() != text:
                print(f"{path.relative_to(ROOT)} başvurudan farklı; --check'siz yeniden yazın ve farkı okuyun.")
                bad += 1
            else:
                print(f"{doc['command']}: {len(doc['cases'])} durum başvuruyla aynı.")
            continue
        path.write_text(text)
        print(f"{path.relative_to(ROOT)}: {len(doc['cases'])} durum yazıldı.")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
