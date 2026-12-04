"""The shared cases of Kot ver on the kinds in a plane and the curves (cad.shapes.edit, `elevation`; docs/adr/9407
decision 20).

    python3 scripts/fixtures/elevation_kinds_cases.py           # writes the file
    python3 scripts/fixtures/elevation_kinds_cases.py --check   # compares

Writes fixtures/commands/v1/cad.shapes.edit.kinds.json, without KentOS code. The rules, from the decision's text:

- A kind in a plane (a circle, an arc, an ellipse, a text, a hatch, a block's insert, a leader, a table, an image) has
  one Z, its plane's: Sabit writes it, Artır adds to it when there is one, Sıfırla takes it away. 0 is a Z, not none.
- A spline takes them at its points, a NURBS curve at its control points and its fit points (the curve passes through
  them: they move with it). Artır adds only to the points that have one; a point without stays without.
- Sıfırla writes no Z and says nothing: Kot ver's write is the Zs it gives, none of them lost.
- A dimension (its Zs are its own values), a construction line and a ray take none: they are counted as skipped; a
  selection of only those is refused (`not_a_path`). Artır on objects without any Z is refused (`no_elevation`).
- Yol boyunca doldur fills a spline's points along the curve and a NURBS curve's control points along the path
  through them (decision 22). The drawing's spline is symmetric, so its middle point takes the mean of its ends' Zs
  whatever its spans' lengths, and the NURBS curve's control polygon has equal sides: the lengths along the curves are
  the fill cases' (elevation_fill_cases.py). A NURBS curve's fit points without any Z are not missing and stay so, as
  the drawing check counts them. A curve no rule reaches (one point with a Z) is said (`elevation_unfilled`); when
  only such curves were to fill, nothing is written (`nothing_to_fill`). A kind in a plane has no missing Z.

Every Z is a sum of halves and quarters, exact in binary; the spline's fill is compared within 1e-9.
"""
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

POLYGON = json.loads((OUT / "cad.polygon.create.json").read_text(encoding="utf-8"))
X, Y = 487000, 4420000
FILE = OUT / "cad.shapes.edit.kinds.json"
BLOCK = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d5101"
PLANE_KINDS = xyz_wire.PLANE_KINDS
with_zs = xyz_wire.with_zs


def W(p):
    return {"x": X + p[0], "y": Y + p[1]}


def obj(i, kind, layer="yapi", z=None, **fields):
    e = {"kind": kind, "id": i, "layerId": layer, "attrs": {}, **fields}
    if z is not None:
        e["z"] = z
    return e


ENTITIES = [
    obj(1, "circle", c=W((0, 0)), r=2),
    obj(2, "circle", z=5, c=W((10, 0)), r=1),
    obj(3, "arc", c=W((20, 0)), r=2, a0=0, a1=1.5),
    obj(4, "ellipse", z=3, c=W((30, 0)), major={"x": 2, "y": 0}, ratio=0.5, t0=0, t1=3),
    obj(5, "text", p=W((40, 0)), text="Kot", height=1, rotation=0),
    obj(6, "hatch", z=2, ring=[W((50, 0)), W((52, 0)), W((52, 2))],
        pattern={"type": "solid", "angle": 0, "spacing": 1}),
    obj(7, "insert", z=4, block=BLOCK, p=W((60, 0)), scale=1, rotation=0),
    obj(8, "leader", pts=[W((70, 0)), W((72, 2))], text="Not", height=0.25, rotation=0),
    obj(9, "table", z=6, p=W((80, 0)), rotation=0, height=0.25, rows=[0.5, 0.5], columns=[1, 2],
        cells=[["A", "B"], ["1", "2"]]),
    obj(10, "image", p=W((90, 0)), width=2, height=1.5, rotation=0, file="foto.png"),
    obj(11, "spline", pts=[W((100, 0)), W((101, 1)), W((102, 0))], closed=False),
    obj(12, "spline", pts=[W((110, 0)), W((111, 1)), W((112, 0))], closed=False, zs=[1, None, 3]),
    obj(13, "nurbs", degree=2, ctrl=[W((120, 0)), W((121, 1)), W((122, 0)), W((123, 1))],
        knots=[0, 0, 0, 0.5, 1, 1, 1], fit=[W((120, 0)), W((123, 1))], fitTolerance=0.01, zs=[1, 2, 3, 4],
        fitZs=[1, 4]),
    obj(14, "nurbs", degree=1, ctrl=[W((130, 0)), W((134, 0))], knots=[0, 0, 1, 1]),
    obj(15, "xline", p=W((140, 0)), dir={"x": 0.6, "y": 0.8}),
    obj(16, "dimension", a=W((150, 0)), b=W((154, 0)), za=1, zb=2, offset=0.5, height=0.25, style="slope"),
    obj(17, "ray", p=W((160, 0)), dir={"x": 1, "y": 0}),
    obj(18, "circle", layer="kilitli", z=1, c=W((170, 0)), r=1),
    # A path with a missing Z between two: Yol boyunca doldur fills it beside the curves.
    obj(19, "polyline", pts=[W((180, 0)), W((182, 0)), W((184, 0))], zs=[1, None, 3]),
    # Control points with a missing Z, fit points without any: only the control point is missing.
    obj(20, "nurbs", degree=2, ctrl=[W((190, 0)), W((191, 1)), W((192, 0)), W((193, 1))],
        knots=[0, 0, 0, 0.5, 1, 1, 1], fit=[W((190, 0)), W((193, 1))], fitTolerance=0.01, zs=[1, None, 3, 4]),
    # A curve with one Z: no rule reaches its other points.
    obj(21, "spline", pts=[W((200, 0)), W((201, 1)), W((202, 0))], closed=False, zs=[1, None, None]),
]
BLOCKS = [{"id": BLOCK, "name": "Kapı", "base": {"x": 0, "y": 0}, "entities": [
    {"kind": "line", "id": 1, "layerId": "yapi", "attrs": {}, "a": {"x": 0, "y": 0}, "b": {"x": 1, "y": 0}}]}]
SETUP = {**{k: v for k, v in POLYGON["setup"].items() if k != "entities"}, "entities": ENTITIES, "blocks": BLOCKS}
IDS = [e["id"] for e in ENTITIES]
BY_ID = {e["id"]: e for e in ENTITIES}
UNCHANGED = {"ids": IDS, "dirty": False, "revision": "same"}
TAKES = {"point", "line", "polyline", "polygon", "spline", "nurbs", *PLANE_KINDS}


def U(i):
    return f"$uidOf:{i}"


# ── The reference: the rules above ──────────────────────────────────────────────────────────────────────────────


def give(z, mode, v):
    """One Z after Kot ver: Sabit `v`, Artır `v` onto a Z there is, Sıfırla none."""
    if mode == "set":
        return v
    if mode == "raise":
        return None if z is None else z + v
    return None


def has_any(e):
    if e["kind"] in PLANE_KINDS:
        return e.get("z") is not None
    return any(z is not None for z in (e.get("zs") or []) + (e.get("fitZs") or []))


def after(i, mode, v=None):
    """Object i's fields after Kot ver."""
    e = BY_ID[i]
    if e["kind"] in PLANE_KINDS:
        return {"kind": e["kind"], "z": give(e.get("z"), mode, v)}
    if e["kind"] == "spline":
        zs = [give(z, mode, v) for z in e.get("zs") or [None] * len(e["pts"])]
        return {"kind": "spline", "zs": zs if any(z is not None for z in zs) else None}
    assert e["kind"] == "nurbs"
    fields = {"ctrl": with_zs(e["ctrl"], [give(z, mode, v) for z in e.get("zs") or [None] * len(e["ctrl"])])}
    if "fit" in e:
        fields["fit"] = with_zs(e["fit"], [give(z, mode, v) for z in e.get("fitZs") or [None] * len(e["fit"])])
    return fields


def chosen(ids, mode):
    """The objects written: the ones that take a Z; Artır's only those with one."""
    return [i for i in ids if BY_ID[i]["kind"] in TAKES and (mode != "raise" or has_any(BY_ID[i]))]


# ── The command's words ───────────────────────────────────────────────────────────────────────────────────────────

NONE_TAKES = ("Seçimde kot alan nesne yok: ölçü, yardımcı çizgi, ışın, raster, nokta bulutu, yapı öğesi ve kayıt kot "
              "almaz. Çizgi, alan, nokta, eğri, daire, yazı ya da blok seçin.")
NOTHING_TO_RAISE = ("Seçili nesnelerin hiçbirinde kot yok; fark eklenecek bir şey bulunamadı. Önce Sabit ile kot "
                    "verin.")
NONE_MISSING = "Seçili nesnelerde eksik kot yok: hiçbirinde Z'li ve Z'siz köşe bir arada değil."
CURVE_UNFILLED = "eğrisinde değer alınacak iki Z'li nokta yok"
CURVES_UNFILLED = ("Seçili eğrilerin eksik kotları doldurulamıyor: eğrilerinde değer alınacak iki Z'li nokta yok. Eğriye "
                   "tek kot uygunsa Sabit ile verin.")
LOCKED = "“Kilitli katman” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın."


def missing(e):
    """A curve's points without a Z: its points, a NURBS curve's control points, its fit points only with Zs."""
    lists = [("pts", "zs")] if e["kind"] == "spline" else [("ctrl", "zs"), ("fit", "fitZs")]
    n = 0
    for pts, zs in lists:
        if pts in e and (zs in e or pts != "fit"):
            n += sum(1 for z in e.get(zs) or [None] * len(e[pts]) if z is None)
    return n


def unfilled(i, at):
    return {"code": "elevation_unfilled", "path": f"work.ids[{at}]",
            "message": f"“{U(i)}” nesnesinin {missing(BY_ID[i])} noktası doldurulamadı: {CURVE_UNFILLED}; eğriye tek "
                       "kot uygunsa Sabit ile verin."}


# ── The cases ─────────────────────────────────────────────────────────────────────────────────────────────────────

MODES = {"set": lambda v: {"mode": "set", "z": v}, "raise": lambda v: {"mode": "raise", "by": v},
         "clear": lambda v: {"mode": "clear"}, "fill": lambda v: {"mode": "fill"}}


def work(ids, mode, v=None):
    return {"work": {"kind": "elevation", "ids": [U(i) for i in ids], "elevation": MODES[mode](v)}}


def out(changed, skipped, count=0):
    return {"changed": [U(i) for i in changed], "before": 0, "after": 0, "objects": len(changed),
            "skipped": skipped, "count": count, "distance": 0, "revision": "$current"}


def done(name, ids, mode, v=None):
    """Kot ver on `ids`: the objects that take it written by the rules, the rest counted as skipped; undone."""
    written = chosen(ids, mode)
    step = {"op": "execute", "input": work(ids, mode, v),
            "result": {"status": "completed", "output": out(written, len(ids) - len(written)), "warnings": []},
            "expect": {"ids": IDS, "canUndo": True, "dirty": True,
                       "fields": {str(i): after(i, mode, v) for i in written}}}
    back = {"op": "undo", "returns": "Kot ver",
            "expect": {"ids": IDS, "canUndo": False, "canRedo": True,
                       "fields": {str(i): after(i, "raise", 0) if has_any(BY_ID[i]) else after(i, "clear")
                                  for i in written}}}
    return {"name": name, "steps": [step, back]}


# Yol boyunca doldur on the curves and the path: each one's missing Z in the middle of two with Zs, at equal lengths
# along it (decision 22; the module's docstring).
FILLED = {12: {"kind": "spline", "zs": [1, 2, 3]},
          20: {"ctrl": with_zs(BY_ID[20]["ctrl"], [1, 2, 3, 4]), "fit": BY_ID[20]["fit"]},
          19: {"zs": [1, 2, 3]}}


def filled_in(name, ids):
    """Yol boyunca doldur on `ids`: each object's one missing Z filled; undone."""
    step = {"op": "execute", "input": work(ids, "fill"),
            "result": {"status": "completed", "output": out(ids, 0, count=len(ids)), "warnings": []},
            "expect": {"ids": IDS, "canUndo": True, "dirty": True, "fields": {str(i): FILLED[i] for i in ids}},
            "within": 1e-9}
    back = {"op": "undo", "returns": "Kot ver",
            "expect": {"fields": {str(i): after(i, "raise", 0) for i in ids if BY_ID[i]["kind"] != "polyline"}}}
    return {"name": name, "steps": [step, back]}


def refused(name, ids, mode, code, message, v=None, path="work.ids", non_finite=None):
    step = {"op": "execute", "input": work(ids, mode, v)}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = {"status": "failed", "error": {"code": code, "message": message, "path": path}}
    step["expect"] = UNCHANGED
    return {"name": name, "steps": [step]}


def cases():
    every = [i for i in range(1, 15)]
    fields = {str(i): after(i, "set", 8.5) for i in every}
    return [
        done("Sabit: daire, yay ve elips düzlemiyle", [1, 3, 4], "set", 2.5),
        done("Sabit: yazı, tarama ve blok düzlemiyle", [5, 6, 7], "set", 12.75),
        done("Sabit: kılavuz, tablo ve resim düzlemiyle", [8, 9, 10], "set", -3.5),
        done("Sabit: 0 bir kottur, kotsuzluk değil", [10, 1], "set", 0),
        done("Sabit: eğrinin bütün noktaları, eksik olanlar da", [11, 12], "set", 7),
        done("Sabit: NURBS'in denetim ve geçiş noktaları birlikte", [13], "set", 2),
        done("Sabit: geçiş noktası olmayan NURBS", [14], "set", -1.5),
        done("Sabit: kot almayan ölçü, yardımcı çizgi ve ışın atlanır", [1, 15, 16, 17], "set", 1.25),
        done("Artır: düzlemi kotlu olanlar, kotsuz daire atlanır", [1, 2, 4, 6], "raise", 1.25),
        done("Artır: eğrinin yalnız kotlu noktaları, kotsuz nokta kotsuz kalır", [12], "raise", 0.5),
        done("Artır: NURBS'in denetim ve geçiş noktaları aynı farkla", [13], "raise", -1),
        done("Artır: blok ve tablo", [7, 9], "raise", 10),
        refused("Artır: kotu olan nesne yok", [1, 11, 14], "raise", "no_elevation", NOTHING_TO_RAISE, v=1),
        done("Sıfırla: düzlemlerin kotu kalkar, kaybolan kot uyarısı olmaz", [2, 4, 6, 7, 9], "clear"),
        done("Sıfırla: eğrilerin ve NURBS'in geçiş noktalarının kotu kalkar", [12, 13], "clear"),
        refused("Kot almayan türler: ölçü, yardımcı çizgi, ışın", [15, 16, 17], "set", "not_a_path", NONE_TAKES, v=1),
        refused("Kilitli katmandaki daire yazılmaz", [18], "set", "layer_locked", LOCKED, v=1, path="work"),
        refused("Kot sonlu değil", [1], "set", "not_finite",
                "Kot sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin.", v=1, path="work.elevation.z",
                non_finite={"work.elevation.z": "Infinity"}),
        filled_in("Yol boyunca doldur: spline'ın eksik noktası eğri boyunca dolar", [12]),
        filled_in("Yol boyunca doldur: NURBS'in eksik denetim noktası denetim çokgeni boyunca dolar, Z'siz geçiş "
                  "noktaları kalır", [20]),
        filled_in("Yol boyunca doldur: yol ve eğriler birlikte dolar", [12, 20, 19]),
        refused("Yol boyunca doldur: tek Z'li eğri doldurulamaz, hiçbir şey yazılmaz", [21], "fill", "nothing_to_fill",
                CURVES_UNFILLED),
        {"name": "Yol boyunca doldur: yol dolar, tek Z'li eğrinin noktaları söylenir", "steps": [
            {"op": "execute", "input": work([21, 19], "fill"),
             "result": {"status": "completed", "output": out([19], 1, count=1), "warnings": [unfilled(21, 0)]},
             "expect": {"ids": IDS, "canUndo": True, "dirty": True, "fields": {"19": {"zs": [1, 2, 3]}}}},
            {"op": "undo", "returns": "Kot ver", "expect": {"fields": {"19": {"zs": [1, None, 3]}}}}]},
        refused("Yol boyunca doldur: düzlemdeki türde eksik kot olmaz", [2, 6, 1], "fill", "nothing_to_fill",
                NONE_MISSING),
        {"name": "Plan: Kot ver yazmaz", "steps": [
            {"op": "plan", "input": work([1, 12], "set", 3),
             "result": {"status": "completed", "output": "$any", "warnings": []}, "expect": UNCHANGED}]},
        {"name": "Düzlemlerin ve eğrilerin kotu dosyayla gelir", "steps": [
            {"op": "execute", "input": work(every, "set", 8.5),
             "result": {"status": "completed", "output": out(every, 0), "warnings": []},
             "expect": {"dirty": True, "fields": fields}},
            {"op": "reopen", "expect": {"fields": fields}}]},
    ]


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.shapes.edit", "commandVersion": 1,
            "title": "Kot ver: düzlemdeki türler ve eğriler",
            "note": "Written by scripts/fixtures/elevation_kinds_cases.py from the rules of docs/adr/9407 decision 20; "
                    "do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def main():
    text = json.dumps(xyz_wire.wire(build()), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        if not FILE.exists() or FILE.read_text(encoding="utf-8") != text:
            print("cad.shapes.edit.kinds durumları güncel değil; betiği --check'siz çalıştırın.")
            sys.exit(1)
        print(f"cad.shapes.edit.kinds durumları güncel: {len(build()['cases'])} durum.")
        return
    FILE.write_text(text, encoding="utf-8")
    print(f"yazıldı: {FILE.relative_to(ROOT)} ({len(build()['cases'])} durum)")


if __name__ == "__main__":
    main()
