"""The contract's points with their Zs (docs/adr/9407 §5 and decision 16, plan/geometri.md GM-26): a drawing object's or
a geometry's elevations, written before as fields beside its places (`zs`, `za`, `zb`, a point's `z`), are in the
points themselves, `{x, y, z}`. The shared cases' generators write their drawings, inputs and answers through `wire`,
so the cases say the contract as it is; one that reads another fixture as its input reads it through `unwire`, as its
reference reads the Zs beside the places. The rule is written here from the contract's text, without KentOS code.

A list of points is one: a path's vertices (a polyline's or an area's, a hole's, a part's, each its own list), a line's
or a dimension's two points, a point's place with a multi-point's other points, a spline's points, a NURBS curve's
control points and its fit points (decision 18: the old fields `zs` and `fitZs`).

- A list with a Z gives every one of its points a `z`: a number, or null for a point without one.
- A list without any gives none. A geometry's `zs` written with only nulls is a list with Zs, every one null (the edit's
  "none" against an absent `zs`, docs/adr/9407 decision 11).
- A dimension's third point (`c`) is no point of the list.

Old fields are read and turned; a point that has a `z` beside an old field is a mistake in the generator. Three things
are left as they are:

- an object whose points are not the contract's `{x, y}` (a reader's own `[x, y]`): not the contract's JSON;
- an object whose Zs are not one per point (docs/adr/9407 decision 6): the case sends the old form on purpose;
- a step's input when the step puts a non-finite number into an old field (`nonFinite` naming a `zs`, `za`, `zb` or
  `z`): the case sends that old field.

A case's expected fields of an object (`expect.fields`, by slot; docs/adr/0257 §3) name only what the case checks. A
point named with its Z takes its Z; a Z named without its point is named by its point, `p.z`, `a.z`, `b.z`, or `pts.z`
for a path's (the runners read a point's Z, null without one, and a path's Zs, one per vertex, null when no vertex has
one). A kind in a plane (a circle, an arc, an ellipse, a text, a hatch, a block's insert, a leader, a table, an image;
decision 18) has one `z`, its plane's, beside its places: expected fields that name such a `kind` keep their `z`."""

import re

KINDS = ("point", "line", "polyline", "polygon", "dimension", "spline", "nurbs")
# The kinds in a plane (docs/adr/9407 decision 18): their `z` is the plane's, not a point's.
PLANE_KINDS = ("circle", "arc", "ellipse", "text", "hatch", "insert", "leader", "table", "image")
# A curve's lists of points and their Zs' old fields beside them (docs/adr/9407 decision 18).
CURVES = {"spline": (("pts", "zs"),), "nurbs": (("ctrl", "zs"), ("fit", "fitZs"))}
OLD_Z = re.compile(r"\.(zs|za|zb|z)(\[\d+\])?$")


class _Kept(Exception):
    """An object the cases send in the old form on purpose."""


def _with_z(p, z):
    if not isinstance(p, dict) or "z" in p:
        raise ValueError(f"a point with its own z beside an old field: {p!r}")
    return {**p, "z": z}


def _path(d):
    """A path's `zs` into its points, then its holes' and parts' (a part's holes too)."""
    out = dict(d)
    if "zs" in out:
        zs = out.pop("zs")
        if zs is not None:
            pts = out["pts"]
            if len(zs) != len(pts):
                raise _Kept(f"{len(zs)} zs for {len(pts)} points")
            out["pts"] = [_with_z(p, z) for p, z in zip(pts, zs)]
    for key in ("holes", "parts"):
        if isinstance(out.get(key), list):
            out[key] = [_path(r) for r in out[key]]
    return out


def _curve(d, lists):
    """A spline's or a NURBS curve's Zs beside its lists (`zs`, `fitZs`) into their points, each list its own."""
    out = dict(d)
    for pts_key, zs_key in lists:
        if zs_key in out:
            zs = out.pop(zs_key)
            if zs is not None:
                pts = out.get(pts_key)
                if not isinstance(pts, list) or len(zs) != len(pts):
                    raise _Kept(f"{len(zs)} {zs_key} for {pts_key} {pts!r}")
                out[pts_key] = [_with_z(p, z) for p, z in zip(pts, zs)]
    return out


def _ends(d):
    """A line's or a dimension's `za` and `zb`, or a geometry's line's two `zs`, into its two points."""
    out = dict(d)
    zs = None
    if "zs" in out:
        zs = out.pop("zs")
        if zs is not None and len(zs) != 2:
            raise _Kept(f"{len(zs)} zs for a line's two ends")
    za, zb = out.pop("za", None), out.pop("zb", None)
    if zs is None and (za is not None or zb is not None):
        zs = [za, zb]
    elif zs is not None and (za is not None or zb is not None):
        raise ValueError(f"a line's zs beside za or zb: {d!r}")
    if zs is not None:
        out["a"], out["b"] = _with_z(out["a"], zs[0]), _with_z(out["b"], zs[1])
    return out


def _point(d):
    """A point's `z` into its place and a multi-point's other points' into theirs: all of them when one has a Z."""
    out = dict(d)
    parts = [dict(q) for q in out["parts"]] if isinstance(out.get("parts"), list) else None
    zs = [out.pop("z", None)] + [q.pop("z", None) for q in parts or []]
    if any(z is not None for z in zs):
        out["p"] = _with_z(out["p"], zs[0])
        for q, z in zip(parts or [], zs[1:]):
            q["p"] = _with_z(q["p"], z)
    if parts is not None:
        out["parts"] = parts
    return out


def _rings(d):
    """A path's lists of points: its own, its holes', its parts' (a part's holes too)."""
    yield d.get("pts")
    for key in ("holes", "parts"):
        for r in d.get(key) or []:
            if isinstance(r, dict):
                yield from _rings(r)


def _contracts(points):
    return all(isinstance(p, dict) for p in points)


def _object(d):
    kind = d.get("kind")
    try:
        if kind == "point" and "p" in d:
            parts = d.get("parts") if isinstance(d.get("parts"), list) else []
            if _contracts([d["p"]] + [q.get("p") for q in parts]):
                return _point(d)
        if kind in ("line", "dimension") and "a" in d and "b" in d and _contracts([d["a"], d["b"]]):
            return _ends(d)
        if kind in ("polyline", "polygon") and isinstance(d.get("pts"), list):
            if all(isinstance(r, list) and _contracts(r) for r in _rings(d)):
                return _path(d)
        if kind in CURVES and all(isinstance(d.get(k), list) and _contracts(d[k]) for k, _ in CURVES[kind] if k in d):
            return _curve(d, CURVES[kind])
    except _Kept:
        pass
    return d


def _named(f):
    """An object's expected fields with its Zs in its points, or by them."""
    out = dict(f)
    try:
        if "zs" in out:
            zs = out.pop("zs")
            if isinstance(out.get("pts"), list):
                if zs is not None:
                    if len(zs) != len(out["pts"]):
                        raise _Kept(f"{len(zs)} zs for {len(out['pts'])} points")
                    out["pts"] = [_with_z(p, z) for p, z in zip(out["pts"], zs)]
            elif "pts" not in out:
                out["pts.z"] = zs
        for key in ("holes", "parts"):
            if isinstance(out.get(key), list):
                out[key] = [_path(r) if isinstance(r, dict) and isinstance(r.get("pts"), list) else r
                            for r in out[key]]
        if "za" in out or "zb" in out:
            named = {"a": "za" in out, "b": "zb" in out}
            za, zb = out.pop("za", None), out.pop("zb", None)
            listed = za is not None or zb is not None
            for end, z in (("a", za), ("b", zb)):
                if isinstance(out.get(end), dict):
                    if listed:
                        out[end] = _with_z(out[end], z)
                elif end not in out and named[end]:
                    out[f"{end}.z"] = z
        if "z" in out and out.get("kind") not in PLANE_KINDS:
            z = out.pop("z")
            if isinstance(out.get("p"), dict):
                if z is not None:
                    out["p"] = _with_z(out["p"], z)
            elif "p" not in out:
                out["p.z"] = z
    except _Kept:
        return f
    # A Z named by its point takes its old name's place, so a written case reads as the turned one.
    placed = {}
    for k in f:
        if k in out:
            placed[k] = out[k]
        elif NAMED.get(k) in out and NAMED[k] not in f:
            placed[NAMED[k]] = out[NAMED[k]]
    placed.update((k, v) for k, v in out.items() if k not in placed)
    return placed


NAMED = {"z": "p.z", "za": "a.z", "zb": "b.z", "zs": "pts.z"}


def _by_slot(fields):
    return isinstance(fields, dict) and fields and all(isinstance(k, str) and k.isdigit() for k in fields)


def with_zs(pts, zs):
    """A list of points as the contract writes it: each with its Z (null without) when one has one, else the points
    as they are."""
    if any(z is not None for z in zs):
        return [{**p, "z": z} for p, z in zip(pts, zs)]
    return list(pts)


def wire(value):
    """`value` with every drawing object's and geometry's Zs in its points; everything else as it was."""
    if isinstance(value, list):
        return [wire(v) for v in value]
    if isinstance(value, dict):
        sends_old = isinstance(value.get("nonFinite"), dict) and any(OLD_Z.search(k) for k in value["nonFinite"])
        out = {k: (v if sends_old and k == "input" else wire(v)) for k, v in value.items()}
        if out.get("kind") in KINDS:
            out = _object(out)
        if _by_slot(out.get("fields")):
            out["fields"] = {k: _named(f) if isinstance(f, dict) else f for k, f in out["fields"].items()}
        return out
    return value


def _bare(p):
    return {k: v for k, v in p.items() if k != "z"}


def _unpath(d):
    out = dict(d)
    pts = out.get("pts")
    if isinstance(pts, list) and any(isinstance(p, dict) and "z" in p for p in pts):
        if "zs" in out:
            raise ValueError(f"a path's zs beside its points' z: {d!r}")
        out["zs"] = [p.get("z") for p in pts]
        out["pts"] = [_bare(p) for p in pts]
    for key in ("holes", "parts"):
        if isinstance(out.get(key), list):
            out[key] = [_unpath(r) if isinstance(r, dict) else r for r in out[key]]
    return out


def _uncurve(d, lists):
    out = dict(d)
    for pts_key, zs_key in lists:
        pts = out.get(pts_key)
        if isinstance(pts, list) and any(isinstance(p, dict) and "z" in p for p in pts):
            if zs_key in out:
                raise ValueError(f"a curve's {zs_key} beside its points' z: {d!r}")
            out[zs_key] = [p.get("z") for p in pts]
            out[pts_key] = [_bare(p) for p in pts]
    return out


def _unends(d):
    out = dict(d)
    if any(isinstance(out.get(k), dict) and "z" in out[k] for k in ("a", "b")):
        if "za" in out or "zb" in out:
            raise ValueError(f"a line's za or zb beside its points' z: {d!r}")
        for end, key in (("a", "za"), ("b", "zb")):
            z = out[end].get("z")
            out[end] = _bare(out[end])
            if z is not None:
                out[key] = z
    return out


def _unpoint(d):
    out = dict(d)
    parts = [dict(q) for q in out["parts"]] if isinstance(out.get("parts"), list) else None
    for q in [out] + (parts or []):
        if isinstance(q.get("p"), dict) and "z" in q["p"]:
            if "z" in q:
                raise ValueError(f"a point's z beside its place's z: {d!r}")
            z = q["p"].get("z")
            q["p"] = _bare(q["p"])
            if z is not None:
                q["z"] = z
    if parts is not None:
        out["parts"] = parts
    return out


def unwire(value):
    """`value` with every drawing object's Zs in the fields beside its places, as the objects wrote them before
    (`zs`, `za` and `zb` when there is one, a point's and a part's `z` when there is one, a NURBS curve's `fitZs`): for
    a reader of that form, such as `.kcad` v2's own fields. An object already so is left as it is."""
    if isinstance(value, list):
        return [unwire(v) for v in value]
    if isinstance(value, dict):
        out = {k: unwire(v) for k, v in value.items()}
        kind = out.get("kind")
        if kind == "point" and "p" in out:
            return _unpoint(out)
        if kind in ("line", "dimension") and "a" in out and "b" in out:
            return _unends(out)
        if kind in ("polyline", "polygon") and isinstance(out.get("pts"), list):
            return _unpath(out)
        if kind in CURVES:
            return _uncurve(out, CURVES[kind])
        return out
    return value


if __name__ == "__main__":
    # The rule on the contract's examples (docs/adr/9407 §5).
    path = {"kind": "polyline", "pts": [{"x": 0, "y": 0}, {"x": 1, "y": 0}], "zs": [100.0, None]}
    assert wire(path) == {"kind": "polyline", "pts": [{"x": 0, "y": 0, "z": 100.0}, {"x": 1, "y": 0, "z": None}]}
    line = {"kind": "line", "a": {"x": 0, "y": 0}, "b": {"x": 3, "y": 4}, "za": 5.0}
    assert wire(line) == {"kind": "line", "a": {"x": 0, "y": 0, "z": 5.0}, "b": {"x": 3, "y": 4, "z": None}}
    flat = {"kind": "line", "a": {"x": 0, "y": 0}, "b": {"x": 3, "y": 4}, "za": None}
    assert wire(flat) == {"kind": "line", "a": {"x": 0, "y": 0}, "b": {"x": 3, "y": 4}}
    geometry_line = {"kind": "line", "a": {"x": 0, "y": 0}, "b": {"x": 3, "y": 4}, "zs": [None, None]}
    assert wire(geometry_line)["a"] == {"x": 0, "y": 0, "z": None}
    point = {"kind": "point", "p": {"x": 1, "y": 2}, "z": 3.0, "parts": [{"p": {"x": 4, "y": 5}}]}
    assert wire(point) == {"kind": "point", "p": {"x": 1, "y": 2, "z": 3.0},
                           "parts": [{"p": {"x": 4, "y": 5, "z": None}}]}
    single = {"kind": "point", "p": {"x": 1, "y": 2}, "z": 3.0}
    assert wire(single) == {"kind": "point", "p": {"x": 1, "y": 2, "z": 3.0}}
    alone = {"kind": "point", "p": {"x": 1, "y": 2}, "parts": [{"p": {"x": 4, "y": 5}}]}
    assert wire(alone) == alone
    area = {"kind": "polygon", "pts": [{"x": 0, "y": 0}] * 3, "holes": [{"pts": [{"x": 1, "y": 1}] * 3,
                                                                          "zs": [1, 2, 3]}]}
    assert wire(area)["holes"][0]["pts"][2] == {"x": 1, "y": 1, "z": 3}
    assert wire(area)["pts"][0] == {"x": 0, "y": 0}
    dimension = {"kind": "dimension", "a": {"x": 0, "y": 0}, "b": {"x": 4, "y": 3}, "c": {"x": 1, "y": 1}, "zb": 2}
    assert wire(dimension) == {"kind": "dimension", "a": {"x": 0, "y": 0, "z": None}, "b": {"x": 4, "y": 3, "z": 2},
                               "c": {"x": 1, "y": 1}}
    assert wire({"kind": "polyline", "pts": [{"x": 0, "y": 0}]}) == {"kind": "polyline", "pts": [{"x": 0, "y": 0}]}
    # Left as they are: a reader's own points, Zs that are no path's, an old field a step makes non-finite.
    own = {"kind": "line", "a": [0, 0], "b": [1, 0], "za": 1.0}
    assert wire(own) == own
    short = {"kind": "polyline", "pts": [{"x": 0, "y": 0}, {"x": 1, "y": 0}], "zs": [5.0]}
    assert wire({"objects": [short, path]}) == {"objects": [short, wire(path)]}
    step = {"op": "execute", "input": {"geometry": line}, "nonFinite": {"geometry.za": "Infinity"}, "result": [path]}
    assert wire(step) == {**step, "result": [wire(path)]}
    # Expected fields: a point with its Z, a Z without its point by the point's name.
    named = {"fields": {"5": {"z": 104.4}, "7": {"za": 1.0, "zb": None}, "8": {"pts": [{"x": 0, "y": 0}], "zs": [2.0]},
                        "9": {"zs": [None, 3.0]}, "10": {"p": {"x": 1, "y": 2}, "z": 5.0, "attrs": {}},
                        "11": {"kind": "polyline", "a": None, "za": None, "zb": None}}}
    assert wire(named) == {"fields": {"5": {"p.z": 104.4}, "7": {"a.z": 1.0, "b.z": None},
                                      "8": {"pts": [{"x": 0, "y": 0, "z": 2.0}]}, "9": {"pts.z": [None, 3.0]},
                                      "10": {"p": {"x": 1, "y": 2, "z": 5.0}, "attrs": {}},
                                      "11": {"kind": "polyline", "a": None, "b.z": None}}}, wire(named)
    # A kind in a plane's Z is its plane's: kept beside its places.
    plane = {"fields": {"6": {"kind": "text", "z": 100}, "9": {"kind": "circle", "z": None, "c": {"x": 1, "y": 2}}}}
    assert wire(plane) == plane, wire(plane)
    # A spline's points and a NURBS curve's control and fit points, each list its own (decision 18).
    spline = {"kind": "spline", "pts": [{"x": 0, "y": 0}, {"x": 1, "y": 1}, {"x": 2, "y": 0}], "closed": False,
              "zs": [1.0, None, 3.0]}
    assert wire(spline)["pts"] == [{"x": 0, "y": 0, "z": 1.0}, {"x": 1, "y": 1, "z": None}, {"x": 2, "y": 0, "z": 3.0}]
    nurbs = {"kind": "nurbs", "degree": 1, "ctrl": [{"x": 0, "y": 0}, {"x": 4, "y": 0}], "knots": [0, 0, 1, 1],
             "fit": [{"x": 0, "y": 0}, {"x": 4, "y": 0}], "fitZs": [7.0, 8.0]}
    assert wire(nurbs)["ctrl"] == nurbs["ctrl"] and wire(nurbs)["fit"][1] == {"x": 4, "y": 0, "z": 8.0}
    plain = {"kind": "spline", "pts": [{"x": 0, "y": 0}, {"x": 1, "y": 1}], "closed": True}
    assert wire(plain) == plain
    # Back to the old fields: the inverse on objects (a geometry's line takes `za`, `zb` as an object's does).
    for old in (path, line, point, single, alone, area, dimension, short, spline, nurbs, plain):
        assert unwire(wire(old)) == {k: v for k, v in old.items() if v is not None}, old
    print("xyz_wire: örnekler doğru")
