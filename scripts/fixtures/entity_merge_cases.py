#!/usr/bin/env python3
"""The three-way merge of an object two editors changed (docs/adr/0553 §4, 0648 §1), written from the ADRs without KentOS
code: against the copy both started from (the base), every top-level field of the object's JSON except `id` takes the side
that changed it; `attrs` are merged one attribute at a time by the same rule; a field (or an attribute, named
`attrs.<name>`) both changed to different values is a clash; both changed alike, it is that value. `id` is mine's. An
absent field is a value too (removing is a change). The clashes are listed in the order of the fields' names (an
attribute at `attrs`, by its name).

A point's place and its Z are fields apart (docs/adr/9407 decision 16): the JSON writes a Z in its point (`{x, y, z}`), and
before the merge the Zs of a point's place and of a line's or a dimension's two ends become fields of their own (`p.z`,
`a.z`, `b.z`), a path's vertices' Zs one field (`pts.z`, null for a vertex without one); a hole's and a part's stay in
`holes` and `parts`. After it they go back into their points: a path's Zs from one side and its vertices from the other
that are not one per vertex are a clash of `pts` and `pts.z`, and a multi-point's place and other points are one list (a
point without a `z` in a list with Zs has none: null).

A Veri girişi reads only some attributes (docs/adr/0737 §1): its base and its copy are as it read them, so before the merge
both take the attributes it does not read (a case's `hidden`) from the stored copy (theirs) and drop their own of those
names; those stay as stored and are neither a clash nor named among theirs.

The cases are written with their Zs in their points (`xyz_wire`).

    python3 scripts/fixtures/entity_merge_cases.py           # writes fixtures/cloud/v1/merge.json
    python3 scripts/fixtures/entity_merge_cases.py --check   # compares
"""
import copy
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/cloud/v1/merge.json"
MISSING = object()
ENDS = ("p", "a", "b")


def split(e):
    """The object with its places' Zs as fields of their own; a point without a Z has none (its null dropped)."""
    e = copy.deepcopy(e)
    for key in ENDS:
        if isinstance(e.get(key), dict) and "z" in e[key]:
            z = e[key].pop("z")
            if z is not None:
                e[f"{key}.z"] = z
    pts = e.get("pts")
    if isinstance(pts, list) and any("z" in p for p in pts):
        e["pts.z"] = [p.pop("z", None) for p in pts]
    if e.get("kind") == "point":
        for q in e.get("parts") or []:
            if q["p"].get("z", 0) is None:
                q["p"].pop("z")
    return e


def join(e):
    """The Zs back in their points, or the fields that do not go together; each list as the JSON writes it."""
    for key in ENDS:
        if f"{key}.z" in e:
            z = e.pop(f"{key}.z")
            if not isinstance(e.get(key), dict):
                return [key, f"{key}.z"]
            e[key]["z"] = z
    if "pts.z" in e:
        zs = e.pop("pts.z")
        if not isinstance(e.get("pts"), list) or len(e["pts"]) != len(zs):
            return ["pts", "pts.z"]
        for p, z in zip(e["pts"], zs):
            p["z"] = z
    if e.get("kind") == "point":
        points = [e["p"]] + [q["p"] for q in e.get("parts") or []]
    elif e.get("kind") in ("line", "dimension"):
        points = [e["a"], e["b"]]
    else:
        points = []
    if any("z" in p for p in points):
        for p in points:
            p.setdefault("z", None)
    return None


def pick(b, m, t):
    if m == b and t == b:
        return "same", m
    if t == b:
        return "mine", m
    if m == b:
        return "theirs", t
    if m == t:
        return "same", m
    return "clash", None


def merge(base, mine, theirs):
    base, mine, theirs = split(base), split(mine), split(theirs)
    out, from_mine, from_theirs, clashes = {}, [], [], []
    for key in sorted(set(base) | set(mine) | set(theirs)):
        if key == "id":
            if "id" in mine:
                out["id"] = mine["id"]
            continue
        if key == "attrs":
            ba, ma, ta = base.get("attrs", {}), mine.get("attrs", {}), theirs.get("attrs", {})
            merged = {}
            for name in sorted(set(ba) | set(ma) | set(ta)):
                side, v = pick(ba.get(name, MISSING), ma.get(name, MISSING), ta.get(name, MISSING))
                if side == "mine":
                    from_mine.append(f"attrs.{name}")
                elif side == "theirs":
                    from_theirs.append(f"attrs.{name}")
                elif side == "clash":
                    clashes.append(f"attrs.{name}")
                    v = ma.get(name, MISSING)
                if v is not MISSING:
                    merged[name] = v
            if merged or "attrs" in mine or "attrs" in theirs:
                out["attrs"] = merged
            continue
        side, v = pick(base.get(key, MISSING), mine.get(key, MISSING), theirs.get(key, MISSING))
        if side == "mine":
            from_mine.append(key)
        elif side == "theirs":
            from_theirs.append(key)
        elif side == "clash":
            clashes.append(key)
            v = mine.get(key, MISSING)
        if v is not MISSING:
            out[key] = v
    if clashes:
        return {"clashes": clashes}
    out = copy.deepcopy(out)
    apart = join(out)
    if apart:
        return {"clashes": apart}
    return {"merged": out, "fromMine": from_mine, "fromTheirs": from_theirs}


def merge_reading(base, mine, theirs, hidden):
    def read(e):
        e = copy.deepcopy(e)
        attrs = {k: v for k, v in e.get("attrs", {}).items() if k not in hidden}
        for k, v in theirs.get("attrs", {}).items():
            if k in hidden:
                attrs[k] = v
        e["attrs"] = attrs
        return e
    return merge(read(base), read(mine), theirs)


def point(x=487000.0, y=4420000.0, **extra):
    e = {"kind": "point", "id": 1, "layerId": "parsel", "attrs": {"ad": "A1", "ada": "101"}, "p": {"x": x, "y": y}}
    e.update(extra)
    return e


def polygon(pts=None, **extra):
    pts = pts or [[0, 0], [10, 0], [10, 10], [0, 10]]
    e = {"kind": "polygon", "id": 4, "layerId": "parsel", "attrs": {"parsel_no": "5", "malik": "Ali"},
         "pts": [{"x": 487000 + x, "y": 4420000 + y} for x, y in pts]}
    e.update(extra)
    return e


def line(**extra):
    e = {"kind": "line", "id": 2, "layerId": "yol", "attrs": {}, "a": {"x": 487000.0, "y": 4420000.0},
         "b": {"x": 487050.0, "y": 4420000.0}}
    e.update(extra)
    return e


def with_attrs(e, **attrs):
    e = copy.deepcopy(e)
    for k, v in attrs.items():
        if v is None:
            e["attrs"].pop(k, None)
        else:
            e["attrs"][k] = v
    return e


def cases():
    out = []

    def add(name, base, mine, theirs):
        base, mine, theirs = xyz_wire.wire(base), xyz_wire.wire(mine), xyz_wire.wire(theirs)
        out.append({"name": name, "base": base, "mine": mine, "theirs": theirs, **merge(base, mine, theirs)})

    b = point()
    add("ikisi de değiştirmedi: aynı", b, b, b)
    add("yalnız benim taşımam", b, point(487005.0), b)
    add("yalnız onların taşıması", b, b, point(487005.0))
    add("ben taşıdım, onlar öznitelik değiştirdi: ikisi de", b, point(487005.0), with_attrs(b, ada="102"))
    add("aynı özniteliği farklı: çatışma", b, with_attrs(b, ada="102"), with_attrs(b, ada="103"))
    add("aynı özniteliği aynı değere: çatışma değil", b, with_attrs(b, ada="102"), with_attrs(b, ada="102"))
    add("farklı öznitelikler: ikisi de", b, with_attrs(b, ad="A2"), with_attrs(b, ada="102"))
    add("ben öznitelik ekledim, onlar sildi başkasını", b, with_attrs(b, kod="K"), with_attrs(b, ada=None))
    add("ben sildim, onlar değiştirdi: çatışma", b, with_attrs(b, ada=None), with_attrs(b, ada="102"))
    add("ikisi de aynı özniteliği sildi", b, with_attrs(b, ada=None), with_attrs(b, ada=None))
    add("ikisi de farklı yere taşıdı: geometri çatışması", b, point(487005.0), point(487006.0))
    add("ikisi de aynı yere taşıdı", b, point(487005.0), point(487005.0))
    add("onlar etiket verdi, ben renk", b, point(color="#FF0000"), point(label="kapı"))
    add("ikisi farklı etiket: çatışma", b, point(label="a"), point(label="b"))
    add("onlar katmanını değiştirdi, ben taşıdım", b, point(487005.0), point(layerId="nokta"))
    add("ikisi farklı katmana: çatışma", b, point(layerId="a"), point(layerId="b"))
    add("benim yuvamın kimliği kalır", b, point(487005.0, id=9), point(label="x"))
    add("kot yalnız onlarda", b, point(487005.0), point(z=1024.5))
    add("geometri ve iki öznitelik çatışması, sırası adlarına göre", b,
        with_attrs(point(487005.0), ad="B", ada="1"), with_attrs(point(487006.0), ad="C", ada="2"))
    pb = polygon()
    add("alan: ben köşe taşıdım, onlar malik değiştirdi", pb, polygon([[0, 0], [12, 0], [10, 10], [0, 10]]),
        with_attrs(pb, malik="Veli"))
    add("alan: ikisi de köşe taşıdı farklı: çatışma", pb, polygon([[0, 0], [12, 0], [10, 10], [0, 10]]),
        polygon([[0, 0], [11, 0], [10, 10], [0, 10]]))
    add("alan: onlar delik ekledi, ben parsel no", pb, with_attrs(pb, parsel_no="6"),
        polygon(holes=[{"pts": [{"x": 487002, "y": 4420002}, {"x": 487004, "y": 4420002}, {"x": 487004, "y": 4420004}]}]))
    lb = line()
    add("çizgi: ben bir ucu, onlar öbür ucu", lb, line(a={"x": 487001.0, "y": 4420000.0}),
        line(b={"x": 487051.0, "y": 4420000.0}))
    add("çizgi: öznitelik yokken ikisi de ekledi farklı", lb, with_attrs(lb, ad="X"), with_attrs(lb, ad="Y"))
    add("çizgi: öznitelik yokken yalnız onlar ekledi", lb, lb, with_attrs(lb, ad="Y"))
    # The Zs in the points (docs/adr/9407 decision 16): the place and its Z are fields apart, as before.
    add("kotu ikisi farklı verdi: çatışma", b, point(z=1024.5), point(z=1025.0))
    add("ben kotu sildim, onlar taşıdı", point(z=1024.5), point(), point(487005.0, z=1024.5))
    add("çizgi: ben bir ucu taşıdım, onlar uçlara kot verdi", lb, line(a={"x": 487001.0, "y": 4420000.0}),
        line(za=1020.0, zb=1021.5))
    add("çizgi: onlar yalnız bir uca kot verdi, ben öbür ucu taşıdım", lb, line(b={"x": 487051.0, "y": 4420000.0}),
        line(za=1020.0))
    add("alan: ben köşe taşıdım, onlar köşelere kot verdi", pb, polygon([[0, 0], [12, 0], [10, 10], [0, 10]]),
        polygon(zs=[1000.0, 1001.0, None, 1003.0]))
    add("alan: ben köşe ekledim, onlar köşelere kot verdi: çatışma", pb,
        polygon([[0, 0], [12, 0], [10, 10], [5, 12], [0, 10]]), polygon(zs=[1000.0, 1001.0, 1002.0, 1003.0]))
    add("alan: ikisi köşelere farklı kot verdi: çatışma", pb, polygon(zs=[1000.0, 1001.0, 1002.0, 1003.0]),
        polygon(zs=[1000.0, 1001.0, 1002.5, 1003.0]))
    add("çoklu nokta: ben kot verdim, onlar nokta ekledi", b, point(z=1024.5),
        point(parts=[{"p": {"x": 487010.0, "y": 4420010.0}}]))
    add("çizgi: ben bir uca, onlar öbür uca kot verdi: ikisi de", lb, line(zb=1021.5), line(za=1020.0))
    add("çoklu nokta: ben yerine kot verdim, onlar öbür noktayı taşıdı",
        point(parts=[{"p": {"x": 487010.0, "y": 4420010.0}}]),
        point(z=1024.5, parts=[{"p": {"x": 487010.0, "y": 4420010.0}}]),
        point(parts=[{"p": {"x": 487011.0, "y": 4420010.0}}]))
    add("çoklu nokta: onlar öbür noktaya kot verdi, ben yerini taşıdım",
        point(parts=[{"p": {"x": 487010.0, "y": 4420010.0}}]),
        point(487005.0, parts=[{"p": {"x": 487010.0, "y": 4420010.0}}]),
        point(parts=[{"p": {"x": 487010.0, "y": 4420010.0}, "z": 1030.0}]))

    # A Veri girişi (docs/adr/0737 §1): the stored copy has the hidden `not`; the entry's copies lack it.
    def entry(name, base, mine, theirs, hidden=("not",)):
        hidden = list(hidden)
        out.append({"name": name, "hidden": hidden, "base": base, "mine": mine, "theirs": theirs,
                    **merge_reading(base, mine, theirs, hidden)})

    full = with_attrs(polygon(), durum="iyi", kat="2", **{"not": "Yalnız ofis görür."})
    seen = with_attrs(full, **{"not": None})
    entry("Veri girişi: ben görünen alanı, onlar gizli alanı: ikisi de, gizli adı söylenmez", seen,
          with_attrs(seen, durum="kotu"), with_attrs(full, **{"not": "Ofis notu 2"}))
    entry("Veri girişi: onlar köşe taşıdı, ben görünen alanı", seen, with_attrs(seen, kat="3"),
          with_attrs(polygon([[0, 0], [12, 0], [10, 10], [0, 10]]), durum="iyi", kat="2", **{"not": "Yalnız ofis görür."}))
    entry("Veri girişi: aynı görünen alanı farklı: çatışma", seen, with_attrs(seen, kat="3"),
          with_attrs(full, kat="4"))
    entry("Veri girişi: aynı görünen alanı aynı değere", seen, with_attrs(seen, kat="3"), with_attrs(full, kat="3"))
    entry("Veri girişi: onlar başka görünen alanı, ben birini", seen, with_attrs(seen, durum="kotu"),
          with_attrs(full, kat="5"))
    entry("Veri girişi: onlar gizli alanı sildi, ben görünen alanı", seen, with_attrs(seen, durum="kotu"),
          with_attrs(full, **{"not": None}))
    entry("Veri girişi: kopyasında gizli alan gönderse de saklı kopyanınki kalır", seen,
          with_attrs(seen, durum="kotu", **{"not": "uydurma"}), full)
    entry("Veri girişi: tabanında gizli alanın eski değeri olsa da onlarınki kalır",
          with_attrs(full, **{"not": "eski"}), with_attrs(seen, durum="kotu"), with_attrs(full, **{"not": "yeni"}))
    entry("Veri girişi: şekli yalnız ben değiştirdim: benimki (sunucunun denetimi sonra reddeder)", seen,
          with_attrs(polygon([[0, 0], [11, 0], [10, 10], [0, 10]]), durum="iyi", kat="2"), full)
    entry("Veri girişi: ikimiz şekli farklı değiştirdik: çatışma", seen,
          with_attrs(polygon([[0, 0], [11, 0], [10, 10], [0, 10]]), durum="iyi", kat="2"),
          with_attrs(polygon([[0, 0], [12, 0], [10, 10], [0, 10]]), durum="iyi", kat="2", **{"not": "Yalnız ofis görür."}))
    entry("Veri girişi: gizli alan yokken düz birleştirme gibi", seen, with_attrs(seen, durum="kotu"),
          with_attrs(seen, kat="5"), hidden=())
    entry("Veri girişi: bütün öznitelikleri gizli: yalnız onlarınki kalır", seen,
          with_attrs(seen, durum="kotu", kat="9"), with_attrs(full, kat="6"), hidden=("durum", "kat", "malik", "not", "parsel_no"))
    entry("Veri girişi: ben görünen alanı sildim, onlar değiştirmedi", seen, with_attrs(seen, kat=None), full)
    entry("Veri girişi: ben sildim, onlar değiştirdi: çatışma", seen, with_attrs(seen, kat=None), with_attrs(full, kat="4"))
    return out


def main():
    data = {"format": "kentos.entity-merge-cases", "version": 1, "cases": cases()}
    text = json.dumps(data, ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT.relative_to(ROOT)} güncel değil; betiği --check'siz çalıştırın", file=sys.stderr)
            return 1
        print(f"{OUT.relative_to(ROOT)} güncel: {len(data['cases'])} durum.")
        return 0
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(data['cases'])} durum")
    return 0


if __name__ == "__main__":
    sys.exit(main())
