"""Independent reference writer of the KCAD v2 fixtures (docs/specs/kcad-v2.md, docs/adr/0025).

Writes fixtures/kcad/v2 with Python's standard library only, never with KentOS
code: every valid file is encoded here from a drawing written by hand in the
contract's JSON form (`*.json`, the `DocumentSnapshotV2` shape), every broken
one is built byte by byte to break exactly one rule of the specification.
The Rust codec must write the valid files byte for byte from the same
drawings and refuse the broken ones with the same error codes; the browser's
build of it and tools/kcad/kcad.py (the independent reader) read them too.
expected.json, written by hand from the specification, says what each file is.

    python3 scripts/fixtures/kcad_v2_reference.py           # writes the fixtures
    python3 scripts/fixtures/kcad_v2_reference.py --check   # writes nothing; compares and reads

`--check` rebuilds every file in memory and compares it with the one on disk,
then reads every file listed in expected.json with the reader and compares the
outcome: the sniffed kind, the error code, or the drawing (floats bit for bit).

migrated.json is not written by hand: it is fixtures/document/v1/sample.json
(the web app's recorded v1 sample) with the ids the independent v1 reference
derived for it (fixtures/document/v1/identity/expected.json, docs/adr/0014),
the project id and the migration source, its former Hibrit mode left out (a
project type not asked yet, docs/adr/0165 §1); so it is what opening that v1
file and saving it as v2 must give on every platform.
"""
import base64
import copy
import hashlib
import json
import math
import re
import unicodedata
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / "fixtures/kcad/v2"
sys.dont_write_bytecode = True  # no __pycache__ in the tree
sys.path.insert(0, str(ROOT / "tools/kcad"))
import kcad  # noqa: E402  (the independent reader, for --check)
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  (the contract's points with their Zs, docs/adr/9407 decision 16)

MAGIC = b"\x89KCAD\r\n\x1a\n"

# ── CBOR, KentOS profile 1 (spec §5) ────────────────────────────────────


# A text's alignments (spec §6.6, docs/adr/0145); the left of the baseline is the field's absence.
TEXT_ALIGNS = ("baselineCenter", "baselineRight", "bottomLeft", "bottomCenter", "bottomRight", "middleLeft", "middleCenter", "middleRight", "topLeft", "topCenter", "topRight")
# A dimension's kinds (spec §6.6); schema 9 added the last five (docs/adr/0147).
DIMENSION_STYLES = ("aligned", "linear", "angular", "radius", "diameter", "ordinate", "arcLength", "jogged", "azimuth", "slope",
                    "centerMark", "centerLine", "elevation")
SCHEMA_9_STYLES = DIMENSION_STYLES[5:10]
# Schema 62 (docs/adr/0322): the centre mark, the axis and the level.
SCHEMA_62_STYLES = DIMENSION_STYLES[10:]
# A leader's arrowheads (spec §6.6, docs/adr/0146); the filled arrow is the field's absence. Schema 30 added the DXF
# others (docs/adr/0205 §7).
LEADER_ARROWS = ("open", "dot", "none")
LEADER_ARROWS_30 = ("closed", "open30", "open90", "dotSmall", "dotBlank", "oblique", "archTick", "boxFilled", "boxBlank", "datumFilled")
# Schema 30 (docs/adr/0205): the annotation heights' kinds, a dimension's line fields and their bounds.
ANNOTATION_KINDS = ("text", "leader", "dimension", "table", "coordinate", "station", "measure")
LINE_TYPES = ("continuous", "dashed", "dashdot", "dotted")
DIMENSION_LINES = ("dimLineColor", "dimLineWeight", "dimLineType", "extColor", "extWeight", "extLineType", "textColor")
# Schema 21 (docs/adr/0183): the drawing typefaces and a dimension's arrowheads by name.
# DrawingFont's order: a typed column holds a face's place in it; Arial and Times New Roman came last (docs/adr/9311).
DRAWING_FONTS = ("barlow", "arimo", "overpass", "quicksand", "architects-daughter", "courier-prime", "plex-mono", "arial",
                 "times-new-roman")
DIMENSION_ARROWS = ("closed", "open", "dot", "none")
# Schema 23 (docs/adr/0186): a hatch's pattern kinds and a gradient's shapes by name.
HATCH_TYPES = ("solid", "lines", "cross", "pattern", "gradient")
GRADIENT_SHAPES = ("linear", "cylinder", "spherical")


def head(major, arg):
    """An initial byte and its argument in the shortest form."""
    if arg < 24:
        return bytes([major << 5 | arg])
    if arg < 1 << 8:
        return bytes([major << 5 | 24, arg])
    if arg < 1 << 16:
        return bytes([major << 5 | 25]) + arg.to_bytes(2, "big")
    if arg < 1 << 32:
        return bytes([major << 5 | 26]) + arg.to_bytes(4, "big")
    return bytes([major << 5 | 27]) + arg.to_bytes(8, "big")


def uint(n):
    assert type(n) is int and 0 <= n < 1 << 64
    return head(0, n)


def integer(n):
    assert type(n) is int and -(1 << 64) <= n < 1 << 64
    return head(0, n) if n >= 0 else head(1, -1 - n)


def f64(x):
    x = float(x)
    assert math.isfinite(x), "NaN ya da sonsuz yazılamaz"
    return b"\xfb" + struct.pack(">d", x)


def text(s):
    raw = s.encode("utf-8")
    return head(3, len(raw)) + raw


def blob(b):
    return head(2, len(b)) + b


def array(items):
    return head(4, len(items)) + b"".join(items)


def cmap(entries):
    """A map with text keys in RFC 8949 §4.2.1 order: by the bytes of the encoded key."""
    keyed = sorted((text(k), v) for k, v in entries.items())
    return head(5, len(keyed)) + b"".join(k + v for k, v in keyed)


def raw_map(pairs):
    """A map written in the given order (for broken fixtures)."""
    return head(5, len(pairs)) + b"".join(k + v for k, v in pairs)


def opaque(v):
    """A JSON value of the opaque parts (styles, renderers): integers and floats stay apart."""
    if v is None:
        return b"\xf6"
    if v is True:
        return b"\xf5"
    if v is False:
        return b"\xf4"
    if type(v) is int:
        return integer(v)
    if type(v) is float:
        return f64(v)
    if type(v) is str:
        return text(v)
    if type(v) is list:
        return array([opaque(x) for x in v])
    if type(v) is dict:
        return cmap({k: opaque(x) for k, x in v.items()})
    raise TypeError(type(v))


# ── Document schemas 2 to 6 (spec §6), from the contract's JSON form ────


def uid_bytes(u):
    raw = bytes.fromhex(u.replace("-", ""))
    assert len(raw) == 16 and u == kcad.uuid_text(raw), u
    return raw


def point(p):
    assert set(p) == {"x", "y"}, p
    return array([f64(p["x"]), f64(p["y"])])


def points(list_):
    return array([point(p) for p in list_])


def floats(list_):
    return array([f64(x) for x in list_])


def fields(obj, table, where):
    """The encoded fields of `obj` by `table` {name: (encode, required)}; unknown or missing ones stop the writer."""
    unknown = set(obj) - set(table)
    assert not unknown, f"{where}: bilinmeyen alan {sorted(unknown)}"
    out = {}
    for name, (encode, required) in table.items():
        if name in obj:
            out[name] = encode(obj[name])
        else:
            assert not required, f"{where}: {name} eksik"
    return out


def enum(values):
    def encode(v):
        assert v in values, v
        return text(v)

    return encode


# ── The project's coordinate systems and datum choices (schema 13, spec §6.4.1, docs/adr/0168) ──────────────────

REGISTRY_DATUMS = ("TUREF", "ED50", "WGS84")


def finite(v):
    assert isinstance(v, float) and math.isfinite(v), v
    return f64(v)


def three(v):
    assert len(v) == 3, v
    return array([finite(x) for x in v])


def helmert(h):
    assert h["convention"] in ("positionVector", "coordinateFrame"), h
    assert "accuracy" not in h or h["accuracy"] >= 0, h
    return cmap(fields(h, {"translation": (three, True), "rotation": (three, True), "scale": (finite, True),
                           "convention": (text, True), "accuracy": (finite, False)}, "helmert"))


def custom_datum(d):
    e = d["ellipsoid"]
    assert d["name"].strip() and e["name"].strip() and e["semiMajor"] > 0 and e["inverseFlattening"] > 1, d
    ellipsoid = cmap(fields(e, {"name": (text, True), "semiMajor": (finite, True), "inverseFlattening": (finite, True)},
                            "ellipsoid"))
    return cmap(fields(d, {"name": (text, True), "ellipsoid": (lambda _: ellipsoid, True), "toWgs84": (helmert, False)},
                       "customDatum"))


def plane(p):
    if p["kind"] == "similarity":
        assert p["scale"] > 0, p
        table = {k: (finite, True) for k in ("east", "north", "rotation", "scale")}
    else:
        assert p["kind"] == "affine" and p["a"] * p["e"] - p["b"] * p["d"] != 0, p
        table = {k: (finite, True) for k in "abcdef"}
    return cmap(fields(p, {"kind": (text, True), **table}, "plane"))


def crs_base(b):
    assert ("srid" in b) != ("definition" in b), b
    if "srid" in b:
        assert b["srid"] != 0, b
        return cmap({"srid": uint(b["srid"])})
    assert b["definition"]["system"]["kind"] == "tm", b
    return cmap({"definition": crs_definition(b["definition"])})


def crs_system(s):
    kind = s["kind"]
    if kind in ("tm", "geographic"):
        assert ("datum" in s) != ("customDatum" in s), s
    if kind == "tm":
        assert s["scaleFactor"] > 0 and -180 <= s["centralMeridian"] <= 180 and -90 <= s.get("latitudeOfOrigin", 0.0) <= 90, s
        table = {"kind": (text, True), "datum": (enum(REGISTRY_DATUMS), False), "customDatum": (custom_datum, False),
                 "latitudeOfOrigin": (finite, False), "centralMeridian": (finite, True), "scaleFactor": (finite, True),
                 "falseEasting": (finite, True), "falseNorthing": (finite, True)}
    elif kind == "geographic":
        table = {"kind": (text, True), "datum": (enum(REGISTRY_DATUMS), False), "customDatum": (custom_datum, False)}
    else:
        assert kind == "local", s
        table = {"kind": (text, True), "base": (crs_base, True), "plane": (plane, True)}
    return cmap(fields(s, table, "system"))


def crs_definition(d):
    assert d["name"].strip(), d
    return cmap(fields(d, {"name": (text, True), "system": (crs_system, True)}, "definition"))


def grid_choice(g):
    assert re.fullmatch(r"[0-9a-f]{64}", g["id"]) and g["size"] > 0 and ("accuracy" not in g or g["accuracy"] >= 0), g
    return cmap(fields(g, {"id": (text, True), "file": (text, True), "size": (uint, True), "accuracy": (finite, False)},
                       "grid"))


def datum_transforms(ts):
    pairs = []
    out = []
    for t in ts:
        assert t["from"] in REGISTRY_DATUMS and t["to"] in REGISTRY_DATUMS and t["from"] != t["to"], t
        assert ("helmert" in t) != ("grid" in t) and t["name"].strip(), t
        pair = frozenset((t["from"], t["to"]))
        assert pair not in pairs, "bir datum çifti için en çok bir seçim"
        pairs.append(pair)
        out.append(cmap(fields(t, {"from": (text, True), "to": (text, True), "name": (text, True),
                                   "helmert": (helmert, False), "grid": (grid_choice, False)}, "datumTransform")))
    return array(out)


def settings(s):
    second = s.get("secondSrid")
    has_system = s["srid"] != 0 or "customCrs" in s
    # A second coordinate system is another system than the project's own; a project without one has none (docs/adr/0167
    # §1; a definition of its own is one, 0168 §1).
    assert second is None or (second != 0 and has_system and second != s["srid"]), "ikinci sistem projeninkinden başka olmalı"
    assert "customCrs" not in s or s["srid"] == 0, "kendi tanımı yalnız srid 0 projede"
    assert "lengthStyle" not in s or s.get("drawingUnit") in ("in", "ft"), "ayak ve inç biçimi yalnız inç ya da ayak biriminde"
    assert "secondCustomCrs" not in s or (second is None and has_system), "ikinci tanım ikinci EPSG koduyla birlikte olmaz"
    return cmap(
        fields(
            s,
            {
                "srid": (uint, True),
                "lengthDecimals": (uint, True),
                "areaDecimals": (uint, True),
                "areaUnit": (enum(("m2", "donum", "ha")), True),
                "angleUnit": (enum(("grad", "deg")), True),
                "plotScale": (f64, True),
                "workspace": (enum(("hybrid", "cad", "gis", "plan3d", "disaster")), False),
                # Schema 135: what a CAD project is drawn for.
                "cadWork": (enum(("architecture",)), False),
                "drawingFont": (enum(DRAWING_FONTS), False),
                # Schema 50 (docs/adr/0262 §1): inches and feet too, written only in schema 50.
                "drawingUnit": (enum(("mm", "cm", "m", "in", "ft")), False),
                "secondSrid": (uint, False),
                # Schema 98: the map's system.
                "mapSrid": (uint, False),
                # Schema 102 (docs/adr/0622 §5): Otomatik seçim, written only when the project chose.
                "autoSelect": (boolean, False),
                "customCrs": (crs_definition, False),
                "secondCustomCrs": (crs_definition, False),
                "datumTransforms": (datum_transforms, False),
                "layerStates": (layer_states, False),
                "textStyles": (text_styles, False),
                "dimensionStyles": (dimension_styles, False),
                # Schema 67 (docs/adr/0326 §4): the leader styles, as their JSON.
                "leaderStyles": (opaque, False),
                "annotation": (annotation, False),
                # Schema 37: the project's variables.
                "variables": (variables, False),
                # Schema 49 (docs/adr/0261 §1): the current UCS (none: the world) and the named ones.
                "ucs": (ucs, False),
                "namedUcs": (named_ucs, False),
                # Schema 52 (docs/adr/0285 §1): the project's named views.
                "namedViews": (named_views, False),
                # Schema 146 (docs/adr/0783 §2): the project's view templates.
                "viewTemplates": (view_templates, False),
                # Schema 50 (docs/adr/0262 §2): how lengths are written; decimal is no setting.
                "lengthStyle": (enum(("architectural", "engineering", "fractional")), False),
                # Schema 56 (docs/adr/0313 §1): the project's line types with patterns and its line type scale.
                "lineTypes": (line_types, False),
                "lineTypeScale": (line_type_scale, False),
                # Schema 75 (docs/adr/0339 §2, §3): the wall styles and the architectural settings, as their JSON.
                "wallStyles": (opaque, False),
                "arch": (opaque, False),
                "standardDocs": (opaque, False),
                # Schema 183 (docs/adr/1100 §3): the approved sheet template revisions, as their JSON.
                "approvedSheetTemplates": (opaque, False),
                # Schema 190 (docs/adr/1129): the accepted standards findings, as their JSON.
                "standardExceptions": (opaque, False),
                # Schema 185 (docs/adr/1126 §2): the table styles, as their JSON.
                "tableStyles": (opaque, False),
                # Schema 180 (docs/adr/1000 §2): the review notes, as their JSON.
                "reviewNotes": (opaque, False),
                # Schema 255 (usage review UR-003): the layer each annotation tool draws on, as their JSON.
                "toolLayers": (opaque, False),
                # The extension `kentos.pens` (ADR 9369): the project's named pens, as their JSON; the header names it.
                "pens": (opaque, False),
                # The extension `kentos.working-elevation` (ADR 9407 §4): the project's working elevation; the header
                # names it.
                "workingElevation": (finite, False),
                # Schema 71 (docs/adr/0331 §1): the project's own hatch patterns, as their JSON.
                "hatchPatterns": (opaque, False),
                # Schema 84 (docs/adr/0349 §1): the external references' search paths, in order.
                "xrefPaths": (lambda ps: array([text(p) for p in ps]), False),
                # Schema 85 (docs/adr/0519 §1): what the elevations are and the coordinates' epoch.
                "heights": (heights, False),
                "coordinateEpoch": (finite, False),
            },
            "settings",
        )
    )


def heights(h):
    """What the elevations are (schema 85, docs/adr/0519 §1): the kind, and for orthometric heights the vertical
    system and the geoid model (its name and its file's SHA-256)."""
    assert h["kind"] in ("ellipsoidal", "orthometric"), h
    assert h["kind"] == "orthometric" or ("verticalSrid" not in h and "geoid" not in h), h
    return cmap(fields(h, {"kind": (text, True), "verticalSrid": (uint, False),
                           "geoid": (lambda g: cmap(fields(g, {"name": (text, True), "sha256": (text, False)}, "geoid")),
                                     False)}, "heights"))


def annotation(h):
    """The project's annotation heights (schema 30, spec §6.4.6, docs/adr/0205 §1): a kind's height on paper, over 0 and
    at most 100 mm; not empty."""
    assert h and all(0 < h[k] <= 100 for k in h), h
    return cmap(fields(h, {k: (finite, False) for k in ANNOTATION_KINDS}, "annotation"))


def hex_colour(c):
    assert len(c) == 7 and c[0] == "#" and all(ch in "0123456789abcdefABCDEF" for ch in c[1:]), c
    return text(c)


def line_weight(w):
    assert 0 <= w <= 100, w
    return finite(w)


# A dimension's and a dimension style's lines (schema 30, docs/adr/0205 §6).
LINE_FIELDS = {
    "dimLineColor": (hex_colour, False),
    "dimLineWeight": (line_weight, False),
    "dimLineType": (enum(LINE_TYPES), False),
    "extColor": (hex_colour, False),
    "extWeight": (line_weight, False),
    "extLineType": (enum(LINE_TYPES), False),
    "textColor": (hex_colour, False),
}


def leader_arrow_size(x):
    assert 0.1 <= x <= 10, x
    return finite(x)


# A point cloud's formats and looks (schema 31): pixels and round points are the fields' absence.
CLOUD_FORMATS = ("las", "laz", "copc", "xyz")
CLOUD_RENDERS = ("rgb", "classification", "elevation", "intensity", "returns", "single")


def cloud_source(f):
    """A point cloud's file (schema 31): its one source, format, points and bounds."""
    table = {
        "asset": (text, False),
        "file": (text, False),
        "url": (text, False),
        "format": (enum(CLOUD_FORMATS), True),
        "count": (uint, True),
        "bounds": (floats, True),
        # Schema 251: the file's place in the drawing, 16 numbers row by row.
        "pose": (floats, False),
    }
    return cmap(fields(f, table, "nokta bulutunun dosyası"))


def cloud_style(st):
    """A point cloud's look (schema 31): `render` and `size`, the rest only when not their default."""
    table = {
        "render": (enum(CLOUD_RENDERS), True),
        "ramp": (enum(RASTER_RAMPS), False),
        "invert": (lambda b: boolean(b) if b is True else None, False),
        "min": (f64, False),
        "max": (f64, False),
        "hidden": (lambda hs: array([uint(h) for h in hs]) if hs else None, False),
        "rgb8": (lambda b: boolean(b) if b is True else None, False),
        "size": (f64, True),
        "sizeUnit": (enum(("m",)), False),
        "shape": (enum(("square",)), False),
    }
    out = fields(st, table, "nokta bulutunun görünüşü")
    assert all(out.get(k, True) is not None for k in ("invert", "rgb8", "hidden")), "varsayılanlar alan değildir"
    return cmap(out)


def cloud_shape(e):
    """The contract's point cloud rule, as far as an example needs it held."""
    assert 1 <= len(e["sources"]) <= 4096, "nokta bulutunun dosyaları"
    assert all(sum(k in f for k in ("asset", "file", "url")) == 1 for f in e["sources"]), "her dosyanın tek kaynağı olmalı"
    assert sum(f["count"] for f in e["sources"]) == e["count"], "nokta sayısı dosyalarınkinin toplamı"
    st = e["style"]
    assert 0.5 <= st["size"] <= 32.0, "noktanın boyu"
    assert st["render"] not in ("elevation", "intensity") or ("min" in st and "max" in st and st["min"] < st["max"]), "rampanın aralığı"
    assert 0.1 <= e.get("opacity", 1.0) <= 1.0, "donukluk 0,1 ile 1 arasında"


def style_names(styles):
    """The style tables' name rule (schema 21, docs/adr/0183 §5): an id neither empty nor twice; a name not empty, without
    spaces at its ends, at most 64 letters, without a control character, not “Standart” and not twice, whatever its
    letters' case."""
    assert styles, "boş liste yazılmaz"
    ids, names = set(), set()
    for st in styles:
        name = st["name"]
        assert st["id"] and st["id"] not in ids, "stilin kimliği boş ya da iki kez"
        assert name.strip() == name and name and len(name) <= 64, "stilin adı boş, boşluklu ya da uzun"
        assert name.lower() != "standart" and name.lower() not in names, "stilin adı ayrılmış ya da iki kez"
        ids.add(st["id"])
        names.add(name.lower())


def text_styles(styles):
    """The project's named text styles (schema 21, docs/adr/0183 §2): a typeface by name, bold and italic only when true,
    the slant, the height on paper (mm), the width factor (never 1) and the DXF typeface file."""
    style_names(styles)
    flag = (lambda b: boolean(b) if b is True else None, False)
    table = {
        "id": (text, True),
        "name": (text, True),
        "font": (enum(DRAWING_FONTS), True),
        "bold": flag,
        "italic": flag,
        "oblique": (f64, False),
        "height": (f64, False),
        "widthFactor": (f64, False),
        "fontFile": (text, False),
        # Schema 184 (docs/adr/1120 §4): the Big Font beside an SHX font.
        "bigFontFile": (text, False),
    }
    for st in styles:
        assert st.get("widthFactor", 2.0) != 1.0, "genişlik çarpanı 1 yazılmaz"
        assert st.get("oblique", 1.0) != 0.0 and abs(st.get("oblique", 1.0)) < 85.0, "eğiklik sınır dışında"
    return array([cmap(fields(st, table, "textStyle")) for st in styles])


def dimension_styles(styles):
    """The project's named dimension styles (schema 21, docs/adr/0183 §3): the value's height on paper (mm), the
    arrowheads by name and the sizes (mm), the value's place, decimals, unit, prefix, suffix and typeface."""
    style_names(styles)
    table = {
        "id": (text, True),
        "name": (text, True),
        "height": (f64, True),
        "arrow": (enum(DIMENSION_ARROWS), False),
        "arrowSize": (f64, False),
        "extOffset": (f64, False),
        "extBeyond": (f64, False),
        "textGap": (f64, False),
        "textPlace": (enum(("centre",)), False),
        "decimals": (uint, False),
        "unit": (enum(("mm", "cm", "m")), False),
        "prefix": (text, False),
        "suffix": (text, False),
        "font": (enum(DRAWING_FONTS), False),
        # Schema 186 (docs/adr/1023): the text style its value is written in, by name.
        "textStyle": (text, False),
        **LINE_FIELDS,
        # Schema 61 (docs/adr/0321): its options, as their JSON.
        "options": (opaque, False),
    }
    return array([cmap(fields(st, table, "dimensionStyle")) for st in styles])


def layer_states(states):
    """The project's named layer states (schema 19, docs/adr/0177 §4): an id and a name, neither empty nor twice (a name
    as written, the spaces at its ends aside); in each, the nodes, none empty or twice, each with its visibility and,
    when kept, its lock and a layer's style."""
    assert states, "boş liste yazılmaz"
    ids, names, out = set(), set(), []
    for st in states:
        name = st["name"].strip()
        assert st["id"] and st["id"] not in ids, "katman durumunun kimliği boş ya da iki kez"
        assert name and name not in names, "katman durumunun adı boş ya da iki kez"
        ids.add(st["id"])
        names.add(name)
        seen, nodes = set(), []
        for n in st["nodes"]:
            assert n["node"] and n["node"] not in seen, "düğüm boş ya da iki kez"
            seen.add(n["node"])
            # Schema 55 (docs/adr/0311 §3): the node's own freeze and printing, kept by every state since.
            nodes.append(cmap(fields(n, {"node": (text, True), "style": (layer_style, False), "locked": (boolean, False), "visible": (boolean, True),
                                         "frozen": (boolean, False), "plot": (boolean, False)}, "layerStateNode")))
        out.append(cmap(fields(st, {"id": (text, True), "name": (text, True), "nodes": (lambda _: array(nodes), True)}, "layerState")))
    return array(out)


def attachments(xs):
    """An object's photos and documents (schema 40, docs/adr/0225 §1): an empty list not written; each its name and one
    source (an embedded asset, a linked file or a web address), its note when given."""
    assert xs, "boş ek listesi yazılmaz"
    assert len(xs) <= 64, "en çok 64 ek"
    for a in xs:
        assert sum(k in a for k in ("asset", "file", "url")) == 1, f"ekin tek kaynağı olmalı: {a}"
        assert a["name"].strip(), "ekin adı boş"
    return array([cmap(fields(a, {"name": (text, True), "asset": (text, False), "file": (text, False), "url": (text, False), "note": (text, False)}, "attachment"))
                  for a in xs])


BLEND_MODES = ("multiply", "screen", "overlay", "darken", "lighten", "colorDodge", "colorBurn", "hardLight", "softLight", "difference", "exclusion", "addition")


def layer_mask(m):
    """A layer's mask (schema 41, docs/adr/0226 §3): which of its labels and markers cut (each written only when on, one
    at least), how far they grow (0–10 paper mm) and the 1–64 layers they cut into, each once."""
    assert m.get("labels") is True or m.get("markers") is True, "maskenin kaynağı yok"
    assert all(m.get(k, True) is True for k in ("labels", "markers")), "maskenin kaynağı yalnız açıkken yazılır"
    assert 0 <= m["size"] <= 10, "maskenin boyu 0–10 mm"
    ts = m["targets"]
    assert 1 <= len(ts) <= 64 and len(set(ts)) == len(ts) and all(t.strip() for t in ts), f"maskelenenler: {ts}"
    return cmap(fields(m, {"size": (f64, True), "labels": (boolean, False), "markers": (boolean, False), "targets": (lambda xs: array([text(x) for x in xs]), True)}, "mask"))


def layer_compose(c):
    """A layer's composition (schema 41, docs/adr/0226 §3, §4): its opacity when not 1 (0–1), its blending mode when not
    normal, its mask; one of them at least."""
    assert c, "katman çizimi boş"
    assert "opacity" not in c or 0 <= c["opacity"] < 1, "saydamlık 0 ile 1 arasında; 1 yazılmaz"
    assert "blend" not in c or c["blend"] in BLEND_MODES, "normal kip yazılmaz"
    return cmap(fields(c, {"opacity": (f64, False), "blend": (enum(BLEND_MODES), False), "mask": (layer_mask, False)}, "compose"))


def not_null(v):
    assert v is not None
    return opaque(v)


def line_type_scale(x):
    """Schema 56's LTSCALE (docs/adr/0313 §3): above 0, at most 1000, never 1 (its absence)."""
    assert 0 < x <= 1000 and x != 1.0, "çizgi tipi ölçeği 0'dan büyük, en çok 1000, 1 yazılmaz"
    return f64(x)


def pattern_place(p):
    """A complex element's placing: only what is not its default (scale 1, the rest 0 or false)."""
    assert p.get("scale", 1.0) > 0, "ölçek 0'dan büyük"
    return {"scale": (lambda x: f64(x) if x != 1.0 else None, False), "rotation": (lambda x: f64(x) if x != 0.0 else None, False),
            "absolute": (lambda b: boolean(b) if b else None, False), "upright": (lambda b: boolean(b) if b else None, False),
            "x": (lambda x: f64(x) if x != 0.0 else None, False), "y": (lambda x: f64(x) if x != 0.0 else None, False)}


def pattern_element(el):
    """A pattern's element (docs/adr/0313 §1): a length; a text or a shape takes none (0)."""
    assert ("text" not in el and "shape" not in el) or el["length"] == 0.0, "yazı ya da şeklin uzunluğu 0"
    def text_el(t):
        return cmap(fields(t, {"text": (text, True), "style": (text, True), **pattern_place(t)}, "patternText"))
    def shape_el(s):
        return cmap(fields(s, {"name": (text, True), "file": (text, True), **pattern_place(s)}, "patternShape"))
    return cmap(fields(el, {"length": (f64, True), "text": (text_el, False), "shape": (shape_el, False)}, "patternElement"))


# The most elements a stored pattern has (docs/adr/1001 §1); a broken sample lifts it for one call.
MOST_STORED_ELEMENTS = [256]


def line_types(types):
    """Schema 56's line types (docs/adr/0313 §1): not empty; names neither empty nor twice (case aside); at most 12
    elements, the first that draws not a gap; a unit, `paper` or `drawing`."""
    assert types, "boş liste yazılmaz"
    seen = set()
    out = []
    for t in types:
        name = t["name"]
        assert name and name.strip() == name and name.lower() not in seen, "çizgi tipinin adı boş ya da iki kez"
        seen.add(name.lower())
        assert len(t["elements"]) <= MOST_STORED_ELEMENTS[0], "en çok 256 öğe"
        drawn = [e["length"] for e in t["elements"] if "text" not in e and "shape" not in e]
        assert not drawn or drawn[0] >= 0, "desen bir çizgi ya da noktayla başlar"
        out.append(cmap(fields(t, {"name": (text, True), "description": (lambda s: text(s) if s else None, False),
                                   "elements": (lambda es: array([pattern_element(e) for e in es]), True),
                                   "unit": (enum(("paper", "drawing")), True), "source": (text, False)}, "lineType")))
    return array(out)


def layer_style(s):
    return cmap(
        fields(
            s,
            {
                "color": (text, True),
                "lineType": (enum(("continuous", "dashed", "dashdot", "dotted")), True),
                "lineWeight": (f64, True),
                "fill": (text, False),
                "point": (lambda p: cmap(fields(p, {"symbol": (enum(("ring", "cross", "triangle")), True), "size": (f64, True)}, "point")), False),
                "pickInterior": (lambda b: b"\xf5" if b else b"\xf4", False),
                "renderer": (not_null, False),
                # Schema 56 (docs/adr/0313 §1): a project line type by its name.
                "linePattern": (text, False),
            },
            "style",
        )
    )


def boolean(b):
    assert type(b) is bool
    return b"\xf5" if b else b"\xf4"


LAYER_SNAP_KINDS = ("endpoint", "midpoint", "center", "node", "intersection", "perpendicular", "tangent", "nearest", "centroid", "extension", "parallel", "grid")


def layer_snap(s):
    """A layer's own snapping (schema 10, docs/adr/0163 §4): exactly one of `off` (true only) and a non-empty list of
    known, distinct kinds."""
    assert set(s) <= {"off", "kinds"} and (s.get("off") is True) != ("kinds" in s) and s.get("off", True) is True, f"katman keneti: {s}"
    if "kinds" in s:
        k = s["kinds"]
        assert k and len(set(k)) == len(k) and all(x in LAYER_SNAP_KINDS for x in k), f"katman keneti: {k}"
        return cmap({"kinds": array([text(x) for x in k])})
    return cmap({"off": boolean(True)})


FIELD_KINDS = ("text", "integer", "decimal", "date", "boolean", "datetime", "time", "bigint", "instant", "uuid", "json", "binary")
# schema 104's field kinds.
WIDE_KINDS = ("bigint", "instant", "uuid", "json", "binary")


def layer_field(f):
    """A layer's field (schema 26): its name and kind, then what it has; `required` only when true."""
    assert f.get("required", True) is True, f"alan {f.get('name')}: required yalnız true yazılır"
    # Schema 72: a retired value, a value's description.
    choice = lambda c: cmap(fields(c, {"code": (text, True), "label": (text, True), "retired": (boolean, False),
                                       "description": (text, False)},
                                   "değer"))
    table = {
        # Schema 72: the field's stable id, when it has one.
        "id": (text, False),
        "name": (text, True),
        "alias": (text, False),
        "kind": (enum(FIELD_KINDS), True),
        "length": (uint, False),
        "scale": (uint, False),
        "min": (text, False),
        "max": (text, False),
        "values": (lambda vs: array([choice(c) for c in vs]), False),
        "required": (boolean, False),
        "default": (text, False),
        # Schema 72: several codes of the list.
        "multiple": (boolean, False),
        "minExclusive": (boolean, False),
        "maxExclusive": (boolean, False),
        "unit": (text, False),
        # Schema 107: its values do not leave the drawing; only `true` is written.
        "withheld": (boolean, False),
    }
    for flag in ("minExclusive", "maxExclusive"):
        assert f.get(flag, True) is True, f"alan {f.get('name')}: {flag} yalnız true yazılır"
    return cmap(fields(f, table, f"alan {f.get('name')}"))


def nonempty(encode):
    """A list of schema 32: written only when it is not empty."""

    def enc(list_):
        assert list_, "boş liste yazılmaz"
        return array([encode(x) for x in list_])

    return enc


# Schema 49 (docs/adr/0261 §1): a UCS is an origin within 10 000 km and an angle in [0, 2π); the current one is never
# the world's (that is no setting); names trimmed, 1 to 64 characters without control characters, unique, at most 100.
UCS_REACH = 1.0e7
TAU = 2.0 * math.pi


def ucs_frame(u):
    o = u["origin"]
    assert all(math.isfinite(v) and abs(v) <= UCS_REACH for v in (o["x"], o["y"])), u
    assert math.isfinite(u["angle"]) and 0.0 <= u["angle"] < TAU, u
    return {"origin": (point, True), "angle": (f64, True)}


def ucs(u):
    assert not (u["origin"]["x"] == 0 and u["origin"]["y"] == 0 and u["angle"] == 0), "dünya UCS'i yazılmaz"
    return cmap(fields(u, ucs_frame(u), "ucs"))


def named_ucs(list_):
    names = [n["name"] for n in list_]
    assert len(names) <= 100 and len(set(names)) == len(names), names
    for n in names:
        assert n == n.strip() and 0 < len(n) <= 64 and not any(unicodedata.category(c) == "Cc" for c in n), n

    def one(n):
        return cmap(fields(n, {"name": (text, True), **ucs_frame(n)}, "namedUcs"))

    return nonempty(one)(list_)


# Schema 52 (docs/adr/0285 §1): a named view is a middle within 10 000 km, a width and a height above 0 and at most
# 20 000 km, a twist in [0, 2π); names trimmed, 1 to 64 characters without control characters, unique, at most 100.
VIEW_SIZE = 2.0e7


# A view recipe (schema 141, docs/adr/0774 §1): a version of at least 1, then at least one of a level (an id; `below`
# written only true), a phase view, a layer state's name (1 to 64 characters), the categories left out (each once, in
# their order) and a scale's denominator from 1 to 100 000; no field at its default.
RECIPE_CATEGORIES = ("dimensions", "tags", "texts", "hatches", "blocks", "spaces", "grids", "viewmarks")
RECIPE_PHASES = ("all", "existing", "demolition", "proposed", "renovation")
RECIPE_DETAILS = ("schematic", "standard", "detailed")


def view_recipe(r):
    assert type(r["version"]) is int and r["version"] >= 1, r
    assert set(r) - {"version"}, "boş görünüş tarifi yazılmaz"
    if "level" in r:
        lv = r["level"]
        assert lv["id"].strip() and len(lv["id"]) <= 64 and lv.get("below", True) is True, lv
    if "phase" in r:
        assert r["phase"] in RECIPE_PHASES, r
    if "layerState" in r:
        assert r["layerState"].strip() and len(r["layerState"]) <= 64, r
    if "hidden" in r:
        assert r["hidden"] and len(set(r["hidden"])) == len(r["hidden"]), r
        assert all(c in RECIPE_CATEGORIES for c in r["hidden"]), r
    if "scale" in r:
        assert type(r["scale"]) is int and 1 <= r["scale"] <= 100_000, r
    # Schema 143 (docs/adr/0781): the walls' detail, the crop (written only true).
    if "detail" in r:
        assert r["detail"] in RECIPE_DETAILS, r
    if "crop" in r:
        assert r["crop"] is True, r
    if LENIENT:
        r = dict(r)
    # Schema 146 (docs/adr/0783): the pens (each category once, a weight from 0 to 5 mm or a colour #rrggbb or both),
    # black and white (written only true), the template it follows (then only the level and the crop are its own).
    if "pens" in r and not LENIENT:
        ofs = [x["of"] for x in r["pens"]]
        assert ofs and len(set(ofs)) == len(ofs) and all(o in PEN_CATEGORIES for o in ofs), r
        for x in r["pens"]:
            assert set(x) - {"of"} and set(x) <= {"of", "weight", "color"}, x
            assert "weight" not in x or 0.0 <= x["weight"] <= 5.0, x
            assert "color" not in x or re.fullmatch(r"#[0-9a-fA-F]{6}", x["color"]), x
    if "mono" in r:
        assert r["mono"] is True, r
    if "template" in r and not LENIENT:
        assert r["template"].strip() and not set(r) - {"version", "level", "crop", "template", "options", "combo"}, r
    pen = lambda x: cmap(fields(x, {"of": (text, True), "weight": (f64, False), "color": (text, False)}, "recipe.pens"))  # noqa: E731
    # Schema 149 (docs/adr/0788 §3): the design options the view shows, each set once.
    if "options" in r:
        sets = [c["set"] for c in r["options"]]
        assert sets and len(set(sets)) == len(sets), r
    choice = lambda c: cmap(fields(c, {"set": (text, True), "option": (text, True)}, "recipe.options"))  # noqa: E731
    level = lambda lv: cmap(fields(lv, {"id": (text, True), "below": (lambda b: b"\xf5", False)}, "recipe.level"))  # noqa: E731
    return cmap(fields(r, {"version": (uint, True), "level": (level, False), "phase": (text, False),
                           "layerState": (text, False), "hidden": (lambda xs: array([text(x) for x in xs]), False),
                           "scale": (uint, False), "detail": (text, False), "crop": (lambda b: b"\xf5", False),
                           "pens": (lambda xs: array([pen(x) for x in xs]), False), "mono": (lambda b: b"\xf5", False),
                           "template": (text, False),
                           "options": (lambda xs: array([choice(x) for x in xs]), False),
                           # Schema 154 (docs/adr/0808): the combination of design options it shows, by its id.
                           "combo": (text, False)}, "recipe"))


# Schema 146 (docs/adr/0783 §2): the project's view templates, at most 50: an id and a name (unique) and a recipe with no
# level, crop or template; not empty.
PEN_CATEGORIES = ("walls", "openings", "columns", "stairs", "slabs", "spaces", "dimensions", "tags", "texts", "hatches",
                  "blocks", "grids", "viewmarks", "others")


# Broken samples of schema 146 are written with the writer's checks off (`raw_document`).
LENIENT = False


def view_templates(list_):
    if LENIENT:
        return array([cmap(fields(t, {"id": (text, True), "name": (text, True), "recipe": (view_recipe, True)}, "viewTemplates"))
                      for t in list_])
    assert 0 < len(list_) <= 50, list_
    for k in ("id", "name"):
        vals = [t[k] for t in list_]
        assert len(set(vals)) == len(vals) and all(v == v.strip() and 0 < len(v) <= 64 for v in vals), vals
    for t in list_:
        assert not {"level", "crop", "template", "options", "combo"} & set(t["recipe"]), t
    return array([cmap(fields(t, {"id": (text, True), "name": (text, True), "recipe": (view_recipe, True)}, "viewTemplates"))
                  for t in list_])


def named_views(list_):
    names = [v["name"] for v in list_]
    assert len(names) <= 100 and len(set(names)) == len(names), names
    for v in list_:
        n = v["name"]
        assert n == n.strip() and 0 < len(n) <= 64 and not any(unicodedata.category(c) == "Cc" for c in n), n
        c = v["center"]
        assert all(math.isfinite(x) and abs(x) <= UCS_REACH for x in (c["x"], c["y"])), v
        assert all(math.isfinite(v[k]) and 0.0 < v[k] <= VIEW_SIZE for k in ("width", "height")), v
        assert math.isfinite(v["twist"]) and 0.0 <= v["twist"] < TAU, v

    def one(v):
        # Schema 81 (docs/adr/0345 §2): a view's id when it has its own, never empty.
        assert v.get("id", "?"), "boş görünüm kimliği yazılmaz"
        return cmap(fields(v, {"id": (text, False), "name": (text, True), "center": (point, True), "width": (f64, True), "height": (f64, True), "twist": (f64, True),
                               # Schema 141 (docs/adr/0774 §1): the view's recipe.
                               "recipe": (view_recipe, False)}, "namedViews"))

    return nonempty(one)(list_)


# Schema 37: the project's `@` variables; a label only when not empty, a value only when given.
VARIABLE_KINDS = ("text", "number", "bool", "date")


def variable_value(v):
    if v is None:
        return b"\xf6"
    if type(v) is bool:
        return boolean(v)
    if type(v) is float:
        return f64(v)
    return text(v)


def variable(v):
    assert v.get("label", "x") != "", "boş etiket yazılmaz"
    table = {"name": (text, True), "label": (text, False), "kind": (enum(VARIABLE_KINDS), True), "value": (variable_value, False)}
    return cmap(fields(v, table, f"değişken {v.get('name')}"))


def variables(list_):
    return nonempty(variable)(list_)


def layer(n):
    assert "snap" not in n or n["type"] == "layer", f"layer {n.get('id')}: grubun keneti olmaz"
    assert "fields" not in n or (n["type"] == "layer" and n["fields"]), f"layer {n.get('id')}: alanlar yalnız katmanın, boş değil"
    assert not ({"service", "feed"} & set(n)) or n["type"] == "layer", f"layer {n.get('id')}: servis ve kaynak yalnız katmanın"
    assert not {"service", "feed"} <= set(n), f"layer {n.get('id')}: servis ve kaynak birlikte olmaz"
    assert "filter" not in n or (n["type"] == "layer" and "service" not in n), f"layer {n.get('id')}: süzgeç yalnız nesnesi olan katmanın"
    assert not ({"actions", "card"} & set(n)) or (n["type"] == "layer" and "service" not in n), f"layer {n.get('id')}: eylemler ve kart yalnız nesnesi olan katmanın"
    assert "compose" not in n or n["type"] == "layer", f"layer {n.get('id')}: katman çizimi yalnız katmanın"
    return cmap(layer_entries(n))


def layer_entries(n):
    """A layer's or group's encoded fields by key."""
    return (
        fields(
            n,
            {
                "id": (text, True),
                "name": (text, True),
                "snap": (layer_snap, False),
                # Schema 26: the schema of its objects' attributes.
                "fields": (lambda fs: array([layer_field(f) for f in fs]), False),
                # Schema 41 (docs/adr/0226 §3, §4): a layer's opacity, blending mode and mask.
                "compose": (layer_compose, False),
                # Schema 48 (docs/adr/0260 §4): a layer or group not printed; only `false` is written.
                "plot": (lambda b: boolean(b) if b is False else None, False),
                # Schema 55 (docs/adr/0311 §1): a layer or group frozen; only `true` is written.
                "frozen": (lambda b: boolean(b) if b is True else None, False),
                "derivation": (opaque, False),
                # Schema 102 (docs/adr/0622 §5): what the layer holds.
                "geometry": (enum(("point", "line", "area", "annotation")), False),
                "type": (enum(("group", "layer")), True),
                "visible": (boolean, True),
                "locked": (boolean, True),
                "expanded": (boolean, True),
                "style": (layer_style, True),
                "children": (lambda c: array([layer(x) for x in c]), True),
            },
            f"layer {n.get('id')}",
        )
    )


def elevations(list_):
    """A list of elevations (schema 4, docs/adr/0142): a float, or `null` for a vertex without one."""
    return array([b"\xf6" if z is None else f64(z) for z in list_])


def ring(r):
    assert "zs" not in r or len(r["zs"]) == len(r["pts"]), "delik: kot sayısı köşe sayısına eşit olmalı"
    return cmap(fields(r, {"pts": (points, True), "bulges": (floats, False), "zs": (elevations, False)}, "ring"))


def part(pt):
    """A part of a multi-part area past its first (schema 5, docs/adr/0143): its ring, arcs, holes and elevations."""
    assert "zs" not in pt or len(pt["zs"]) == len(pt["pts"]), "parça: kot sayısı köşe sayısına eşit olmalı"
    table = {"pts": (points, True), "bulges": (floats, False), "holes": (lambda h: array([ring(r) for r in h]), False), "zs": (elevations, False)}
    return cmap(fields(pt, table, "part"))


def line_part(pt):
    """A part of a multi-part polyline past its first (schema 17, docs/adr/0174): two vertices or more, its arcs and
    elevations; no holes."""
    assert len(pt["pts"]) >= 2, "çoklu çizginin parçası: en az iki köşe"
    assert "zs" not in pt or len(pt["zs"]) == len(pt["pts"]), "parça: kot sayısı köşe sayısına eşit olmalı"
    assert "ms" not in pt or len(pt["ms"]) == len(pt["pts"]), "parça: ölçü sayısı köşe sayısına eşit olmalı"
    # Schema 39: its measures, as its elevations.
    return cmap(fields(pt, {"pts": (points, True), "bulges": (floats, False), "zs": (elevations, False), "ms": (elevations, False)}, "line part"))


def point_part(pp):
    """A point of a multi-point object past its first (schema 17, docs/adr/0174): its place and elevation."""
    return cmap(fields(pp, {"p": (point, True), "z": (f64, False)}, "point part"))


def text_run(r):
    """A multi-line text's run (schema 20, docs/adr/0182): its range, a flag only when true, its script and colour."""
    flag = (lambda b: boolean(b) if b is True else None, False)
    table = {"start": (uint, True), "end": (uint, True), "bold": flag, "italic": flag, "underline": flag, "script": (enum(("super", "sub", "stack")), False), "color": (text, False)}
    return cmap(fields(r, table, "run"))


def path_fields(holes):
    table = {"pts": (points, True), "bulges": (floats, False), "zs": (elevations, False)}
    if holes:
        table["holes"] = (lambda h: array([ring(r) for r in h]), False)
        # Schema 5 (docs/adr/0143): an area's parts.
        table["parts"] = (lambda ps: array([part(pt) for pt in ps]), False)
    else:
        # Schema 17 (docs/adr/0174): a polyline's parts.
        table["parts"] = (lambda ps: array([line_part(pt) for pt in ps]), False)
        # Schema 39: a polyline's measures, a route's; an area has none.
        table["spaceSeparator"] = (opaque, False)
        table["ms"] = (elevations, False)
        # Schema 46 (docs/adr/0258): a closed line, written only when closed; each vertex's edge's widths.
        table["closed"] = (lambda b: boolean(b) if b is True else None, False)
        table["widths"] = (lambda ws: array([floats(w) for w in ws]), False)
    return table


def polyline_extras(e):
    """A closed and a wide polyline's rules (schema 46, docs/adr/0258), as a writer keeps them."""
    closed, widths = e.get("closed", False), e.get("widths")
    assert closed is not False or "closed" not in e, "kapalılık false yazılmaz"
    if closed or widths is not None:
        assert "parts" not in e, "kapalı ya da genişlikli çoklu çizgi tek parçalıdır"
    assert not closed or len(e["pts"]) >= 2, "kapalı çoklu çizginin en az iki köşesi olmalı"
    if widths is not None:
        assert len(widths) == len(e["pts"]), "her köşeye bir genişlik çifti"
        assert all(len(w) == 2 and w[0] >= 0 and w[1] >= 0 for w in widths), "genişlik sıfır ya da büyük"
        assert closed or widths[-1] == [0.0, 0.0], "açık çizginin son genişliği [0, 0]"
        assert any(a != 0 or b != 0 for a, b in widths), "bütün genişlikler sıfır yazılmaz"


def nurbs_rule(e):
    """A NURBS curve's numbers make a curve (schema 47, docs/adr/0259 §1), as a writer keeps them."""
    p, ctrl, knots = e["degree"], e["ctrl"], e["knots"]
    n = len(ctrl)
    assert type(p) is int and 1 <= p <= 11, "derece 1 ile 11 arasında"
    assert p + 1 <= n <= 100_000, "en az derece + 1 denetim noktası"
    assert len(knots) == n + p + 1, "düğüm sayısı denetim noktası + derece + 1"
    assert all(math.isfinite(k) for k in knots) and all(a <= b for a, b in zip(knots, knots[1:])), "düğümler sonlu, azalmaz"
    assert knots[n] > knots[p], "eğrinin aralığı boş değil"
    inner = knots[1:-1]
    run = 1
    for a, b in zip(inner, inner[1:]):
        run = run + 1 if a == b else 1
        assert run <= p, "iç düğüm en çok derece kez"
    if "weights" in e:
        assert len(e["weights"]) == n and all(math.isfinite(w) and w > 0 for w in e["weights"]), "ağırlıklar pozitif"
    assert "tangents" not in e or len(e["tangents"]) == 2, "iki teğet"
    assert e.get("fitTolerance", 0.0) >= 0.0, "geçiş toleransı sıfır ya da büyük"
    assert e.get("closed", True) is True and e.get("periodic", True) is True, "closed ve periodic yalnız true yazılır"


# A table's columns' alignments and lines (schema 22, docs/adr/0184): all lines is the field's absence, no value.
TABLE_ALIGNS = ("left", "center", "right")
TABLE_GRIDS = ("outer", "rows", "none")


def table_source(src):
    """Where a table's rows came from (schema 22): a schedule's kind and its objects' persistent ids, or a file's name
    and sheet."""
    if src["kind"] == "file":
        return cmap(fields(src, {"kind": (text, True), "name": (text, True), "sheet": (text, False)}, "kaynak"))
    assert src["objects"], "kaynağın nesnesi olmalı"
    return cmap(fields(src, {"kind": (enum(("coordinates", "areas", "attributes")), True), "objects": (lambda os: array([blob(uid_bytes(u)) for u in os]), True)}, "kaynak"))


def table_shape(e):
    """The contract's table rule, as far as an example needs it held (docs/adr/0184 §1)."""
    n, m = len(e["rows"]), len(e["columns"])
    assert 0 < n and 0 < m and len(e["cells"]) == n and all(len(r) == m for r in e["cells"]), "hücreler satır ve sütun sayısı kadar"
    # A line break is a cell's (schema 182, docs/adr/1030 §7), at most 20 lines; no other control character.
    assert all(not any((ord(c) < 32 and c != "\n") or 0x7F <= ord(c) <= 0x9F for c in w) and w.count("\n") < 20
               for r in e["cells"] for w in r), "hücrede satır sonundan başka denetim karakteri yok"
    assert e.get("merges", [None]), "boş birleşik alan listesi yazılmaz"
    assert len(e.get("aligns", e["columns"])) == m, "her sütunun hizası"
    if "frame" in e:
        assert 0 < 2 * e["frame"] < min(sum(e["columns"]), sum(e["rows"])), "çerçeve tablonun içinde"


def table_parts(e):
    """A table's contract form as the file holds it (schema 68, docs/adr/0327 §4–§5): a block schedule's source under
    `schedule`, a linked file's path, digest, copy and rule under `link` beside its name and sheet."""
    src = e.get("source")
    if src is None or src["kind"] not in ("blocks", "file", "schedule", "extraction", "zoning", "parking", "shelter"):
        return e
    e = dict(e)
    # Schema 80 (docs/adr/0344 §3): a schedule of the drawing's objects as a block schedule; schema 182's data
    # extraction table too (docs/adr/1030 §6), schema 222's Emsal ve TAKS tablosu (docs/adr/8030).
    if src["kind"] in ("blocks", "schedule", "extraction", "zoning", "parking", "shelter"):
        assert src.get("names", [None]), "boş ad listesi yazılmaz"
        e["schedule"] = e.pop("source")
        return e
    link = {k: src[k] for k in ("path", "digest", "copy", "overrides") if k in src and not (k == "overrides" and src[k] == "keep")}
    if link:
        e["source"] = {k: src[k] for k in ("kind", "name", "sheet") if k in src}
        e["link"] = link
    return e


def image_shape(e):
    """The contract's picture rule, as far as an example needs it held (docs/adr/0192 §1)."""
    assert 0 < e["width"] <= 1e7 and 0 < e["height"] <= 1e7, "resmin boyu sıfırdan büyük"
    assert ("asset" in e) != ("file" in e), "resmin tek kaynağı olmalı"
    assert all(0 <= q["x"] <= 1 and 0 <= q["y"] <= 1 for q in e.get("clip", [])) and len(e.get("clip", [None] * 3)) >= 3, "kırpma resmin içinde"
    assert 0.1 <= e.get("opacity", 1.0) <= 1.0, "donukluk 0,1 ile 1 arasında"


# A raster's samples, looks, stretches and resamplings (schema 29): no stretch and the bilinear are the
# fields' absence, no value.
RASTER_SAMPLES = ("u8", "i8", "u16", "i16", "u32", "i32", "f32", "f64")
RASTER_RENDERS = ("rgb", "gray", "palette", "ramp", "hillshade", "rampShade")
RASTER_STRETCHES = ("minMax", "percent", "manual")
RASTER_RAMPS = ("Gri", "Arazi", "Spektral", "Viridis", "Mavi-kırmızı", "Sıcaklık")


def raster_style(st):
    """A raster's look (schema 29): `render` and `bands`, the rest only when not their default."""
    table = {
        "render": (enum(RASTER_RENDERS), True),
        "bands": (lambda bs: array([uint(b) for b in bs]), True),
        "stretch": (enum(RASTER_STRETCHES), False),
        "min": (f64, False),
        "max": (f64, False),
        "ramp": (enum(RASTER_RAMPS), False),
        "invert": (lambda b: boolean(b) if b is True else None, False),
        "azimuth": (f64, False),
        "altitude": (f64, False),
        "zFactor": (f64, False),
        "nodata": (f64, False),
        "resampling": (enum(("nearest",)), False),
        # Schema 38: a mesh's lines.
        "edges": (text, False),
    }
    out = fields(st, table, "rasterin görünüşü")
    assert out.get("invert", True) is not None, "invert yalnız true yazılır"
    return cmap(out)


def raster_dataset(d):
    """A raster's NetCDF variable and slice (schema 38): `variable`; `vector`, `mesh`, `dims` and
    `followTime` only when given (no empty list, no false)."""
    def dim(x):
        table = {
            "name": (text, True),
            "index": (uint, True),
            "values": (floats, True),
            "time": (lambda b: boolean(b) if b is True else None, False),
            "units": (text, False),
        }
        return cmap(fields(x, table, "veri setinin boyutu"))

    assert d.get("dims", [None]), "boş dilim boyutu listesi yazılmaz"
    table = {
        "variable": (text, True),
        "vector": (text, False),
        "mesh": (text, False),
        "dims": (lambda ds: array([dim(x) for x in ds]), False),
        "followTime": (lambda b: boolean(b) if b is True else None, False),
    }
    return cmap(fields(d, table, "rasterin veri seti"))


def raster_shape(e):
    """The contract's raster rule, as far as an example needs it held."""
    _, a, b, _, c, d = e["affine"]
    assert a * d - b * c != 0.0, "rasterin dönüşümü tersinmeli"
    assert 1 <= e["width"] <= 4_000_000 and 1 <= e["height"] <= 4_000_000 and 1 <= e["bands"] <= 255, "rasterin boyu ve bantları"
    assert sum(k in e for k in ("asset", "file", "url")) == 1, "rasterin tek kaynağı olmalı"
    st = e["style"]
    assert len(st["bands"]) in ((3, 4) if st["render"] == "rgb" else (1,)) and all(1 <= x <= e["bands"] for x in st["bands"]), "görünüşün bantları"
    assert st.get("stretch") != "manual" or st["min"] < st["max"], "elle gerdirmenin aralığı"
    assert 0.1 <= e.get("opacity", 1.0) <= 1.0, "donukluk 0,1 ile 1 arasında"


KINDS = {
    # Schema 17 (docs/adr/0174): a multi-point object's points past its first.
    "point": {"p": (point, True), "z": (f64, False), "parts": (lambda ps: array([point_part(pp) for pp in ps]), False)},
    # A line's end without an elevation has no key (spec §5.2): `null` is only for a vertex in `zs`.
    # Schema 39: its ends' measures, as its elevations.
    "line": {"a": (point, True), "b": (point, True), "za": (f64, False), "zb": (f64, False), "ma": (f64, False), "mb": (f64, False)},
    "polyline": path_fields(False),
    "polygon": path_fields(True),
    "circle": {"c": (point, True), "r": (f64, True)},
    "arc": {"c": (point, True), "r": (f64, True), "a0": (f64, True), "a1": (f64, True)},
    "ellipse": {"c": (point, True), "major": (point, True), "ratio": (f64, True), "t0": (f64, True), "t1": (f64, True)},
    "spline": {"pts": (points, True), "closed": (boolean, True)},
    # Schema 47 (docs/adr/0259): a NURBS curve, its numbers as given; `closed` and `periodic` only when true; the fit
    # points' end tangents a pair, `null` where none was given.
    "nurbs": {
        "degree": (uint, True),
        "ctrl": (points, True),
        "knots": (floats, True),
        "weights": (floats, False),
        "closed": (lambda b: boolean(b) if b is True else None, False),
        "periodic": (lambda b: boolean(b) if b is True else None, False),
        "fit": (points, False),
        "tangents": (lambda t: array([b"\xf6" if x is None else point(x) for x in t]), False),
        "fitTolerance": (f64, False),
    },
    "xline": {"p": (point, True), "dir": (point, True)},
    "ray": {"p": (point, True), "dir": (point, True)},
    # Schema 75 (docs/adr/0339 §4): a wall; `closed` only when true, `offset` only when not 0, `caps` only when open;
    # its components and architectural information as their JSON.
    "wall": {
        "pts": (points, True),
        "bulges": (floats, False),
        "closed": (lambda b: boolean(b) if b is True else None, False),
        "width": (f64, True),
        # Written as given: the readers refuse a justification they do not know (a broken sample writes one).
        "justify": (text, True),
        "offset": (lambda x: f64(x) if x != 0 else None, False),
        "style": (text, False),
        "components": (opaque, False),
        "caps": (lambda c: text(c) if c == "open" else None, False),
        "fill": (text, False),
        "height": (f64, False),
        "arch": (opaque, False),
        # Schema 76 (docs/adr/0340 §1): its joins as their JSON, its cleanup as given (only off makes a wall; a broken
        # sample writes it on).
        "joins": (opaque, False),
        "cleanup": (boolean, False),
        # Architecture data 3 (docs/adr/8070 §7): a curtain wall's grid as its JSON.
        "curtain": (opaque, False),
    },
    # Schema 79 (docs/adr/0343 §1): a grid, a column, a stair, a ramp; its fields as one map under its kind's name.
    "grid": {"grid": (opaque, True)},
    "column": {"column": (opaque, True)},
    "stair": {"stair": (opaque, True)},
    "ramp": {"ramp": (opaque, True)},
    # Schema 80 (docs/adr/0344 §1): a tag; its fields as one map.
    "tag": {"tag": (opaque, True)},
    # Schema 81 (docs/adr/0345 §1): a view mark; its fields as one map.
    "viewmark": {"viewmark": (opaque, True)},
    # Schema 123 (docs/adr/0722): a slab; its fields as one map.
    "slab": {"slab": (opaque, True)},
    # Schema 234 (docs/adr/8041 §1): a beam; its fields as one map.
    "beam": {"beam": (opaque, True)},
    # Schema 237 (docs/adr/8044 §1): a roof; its fields as one map.
    "roof": {"roof": (opaque, True)},
    # Schema 242 (docs/adr/8045 §3): a free-standing railing; its fields as one map.
    "railing": {"railing": (opaque, True)},
    # Schema 78 (docs/adr/0342 §1): a space; its parts and the rest of its fields, each as one map.
    "space": {
        "parts": (opaque, True),
        "space": (opaque, True),
    },
    # Schema 77 (docs/adr/0341 §1): an opening; its wall, place along it, width and jambs, the rest as one map.
    "opening": {
        "host": (text, True),
        "at": (f64, True),
        "width": (f64, True),
        "place": (points, True),
        "opening": (opaque, True),
    },
    # Schema 7 (docs/adr/0145): an alignment by name, a width factor, `mask` only when true.
    "text": {
        "p": (point, True),
        "text": (text, True),
        "height": (f64, True),
        "rotation": (f64, True),
        "align": (enum(TEXT_ALIGNS), False),
        "widthFactor": (f64, False),
        "mask": (lambda b: boolean(b) if b is True else None, False),
        # Schema 18 (docs/adr/0175 §4): the object whose label it writes, its persistent id, and the scale's denominator.
        "labelOf": (lambda u: blob(uid_bytes(u)), False),
        "labelScale": (f64, False),
        # Schema 20 (docs/adr/0182 §1): a multi-line text's box, line spacing and letter formats.
        "boxWidth": (f64, False),
        "lineSpacing": (f64, False),
        "runs": (lambda rs: array([text_run(r) for r in rs]), False),
        # Schema 21 (docs/adr/0183 §2): its style, typeface, bold and italic only when true, slant.
        "textStyle": (text, False),
        "font": (enum(DRAWING_FONTS), False),
        "bold": (lambda b: boolean(b) if b is True else None, False),
        "italic": (lambda b: boolean(b) if b is True else None, False),
        "oblique": (f64, False),
        # Schema 25 (docs/adr/0196 §1): the curve its letters stand on, in its frame; bulges only when an edge bends.
        "path": (lambda c: cmap(fields(c, {"pts": (points, True), "bulges": (lambda b: array([f64(x) for x in b]), False)}, "eğri")), False),
        # Schema 63 (docs/adr/0322 §5): the fields set apart from its style, by name.
        "overrides": (lambda o: opaque(o) if o else None, False),
        # Schema 64 (docs/adr/0323): its scales, as their JSON.
        "annotative": (opaque, False),
        # Schema 65 (docs/adr/0324 §1): its indents, tab stops and columns, as their JSON.
        "layout": (opaque, False),
        # Schema 66 (docs/adr/0325 §1): its fields, as their JSON.
        "fields": (opaque, False),
    },
    # Schema 9 (docs/adr/0147): five more kinds by name, `mask` only when true, a slope's two elevations.
    "dimension": {
        "a": (point, True),
        "b": (point, True),
        "offset": (f64, True),
        "height": (f64, True),
        "text": (text, False),
        "style": (enum(DIMENSION_STYLES), False),
        "angle": (f64, False),
        "c": (point, False),
        "mask": (lambda b: boolean(b) if b is True else None, False),
        "za": (f64, False),
        "zb": (f64, False),
        # Schema 21 (docs/adr/0183 §3): its style, arrowheads by name, sizes (times its height), the value's place,
        # decimals, unit, prefix, suffix and typeface.
        "dimStyle": (text, False),
        "arrow": (enum(DIMENSION_ARROWS), False),
        "arrowSize": (f64, False),
        "extOffset": (f64, False),
        "extBeyond": (f64, False),
        "textGap": (f64, False),
        "textPlace": (enum(("centre",)), False),
        "decimals": (uint, False),
        "unit": (enum(("mm", "cm", "m")), False),
        "prefix": (text, False),
        "suffix": (text, False),
        "font": (enum(DRAWING_FONTS), False),
        # Schema 30 (docs/adr/0205 §6): its lines.
        **LINE_FIELDS,
        # Schema 43 (docs/adr/0249 §4): what its points follow; only in the drawing.
        "refs": (lambda r: dimension_refs(r), False),
        # Schema 61 (docs/adr/0321): its options, its moved value and its breaks, as their JSON.
        "options": (opaque, False),
        "textShift": (opaque, False),
        "breaks": (lambda b: opaque(b) if b else None, False),
        # Schema 63 (docs/adr/0322 §5): the fields set apart from its style, by name.
        "overrides": (lambda o: opaque(o) if o else None, False),
        # Schema 64 (docs/adr/0323): its scales, as their JSON.
        "annotative": (opaque, False),
        # Schema 121 (docs/adr/0721 §2): a Kot's level, as its JSON.
        "level": (opaque, False),
    },
    # Schema 23 (docs/adr/0186): a pattern's name, scale and families, a gradient; the objects it follows, only in the drawing.
    "hatch": {
        "ring": (points, True),
        "holes": (lambda h: array([points(r) for r in h]), False),
        "pattern": (lambda p: hatch_pattern(p), True),
        "assoc": (lambda a: hatch_assoc(a), False),
        # Schema 69 (docs/adr/0328 §1): its exact boundary, as its JSON.
        "boundary": (opaque, False),
        # Schema 71 (docs/adr/0331 §3): its scales, as their JSON.
        "annotative": (opaque, False),
    },
    # Schema 6 (docs/adr/0144): the definition's id; `mirror` only when true.
    "insert": {"block": (lambda u: blob(uid_bytes(u)), True), "p": (point, True), "scale": (f64, True), "rotation": (f64, True), "mirror": (lambda b: boolean(b) if b is True else None, False),
               # Schema 57 (docs/adr/0315 §3): its own y factor, only when it is not the x one.
               "yScale": (f64, False),
               # Schema 58 (docs/adr/0317 §1): where it shows its moved attributes, none written empty.
               "attributePlaces": (lambda m: cmap({k: point(v) for k, v in m.items()}), False),
               # Schema 59 (docs/adr/0318 §3): its parameter values, none written empty.
               "parameters": (lambda m: cmap({k: param_value(v) for k, v in m.items()}), False),
               # Schema 85 (docs/adr/0351 §1): its clipping, as its JSON.
               "clipping": (opaque, False),
               # Schema 131 (docs/adr/0733 §1): its level and phase, as their JSON; none written empty.
               "arch": (lambda a: opaque(a) if a else None, False),
               # The extension `kentos.annotative-inserts` (ADR 9385): its scales, as their JSON.
               "annotative": (opaque, False)},
    # Schema 22 (docs/adr/0184): one-line cells row by row, merged ranges, alignments, a heading row only when true, lines
    # by name, a frame's width, a text's face, a source; only in the drawing.
    "table": {
        "p": (point, True),
        "rotation": (f64, True),
        "height": (f64, True),
        "rows": (floats, True),
        "columns": (floats, True),
        "cells": (lambda rs: array([array([text(w) for w in r]) for r in rs]), True),
        "merges": (lambda ms: array([cmap({k: uint(g[k]) for k in ("row", "col", "rows", "cols")}) for g in ms]), False),
        "aligns": (lambda a: array([enum(TABLE_ALIGNS)(x) for x in a]), False),
        "header": (lambda b: boolean(b) if b is True else None, False),
        "grid": (enum(TABLE_GRIDS), False),
        "frame": (f64, False),
        "textStyle": (text, False),
        "font": (enum(DRAWING_FONTS), False),
        "bold": (lambda b: boolean(b) if b is True else None, False),
        "italic": (lambda b: boolean(b) if b is True else None, False),
        "oblique": (f64, False),
        "source": (table_source, False),
        # Schema 68 (docs/adr/0327): the cells' styles, formulas and fields, a linked file's data and a block schedule,
        # as their JSON.
        "styles": (opaque, False),
        "formulas": (opaque, False),
        "fields": (opaque, False),
        "link": (opaque, False),
        "schedule": (opaque, False),
        # Schema 182 (docs/adr/1030 §7): its parts, as their JSON.
        "breaks": (opaque, False),
        # Schema 185 (docs/adr/1126 §3): the table style it follows, by id.
        "tableStyle": (text, False),
    },
    # Schema 24 (docs/adr/0192): a picture's frame, one source, its clip in its own fractions, its opacity; `mirror`
    # only when true; only in the drawing.
    "image": {
        "p": (point, True),
        "width": (f64, True),
        "height": (f64, True),
        "rotation": (f64, True),
        "mirror": (lambda b: boolean(b) if b is True else None, False),
        "asset": (text, False),
        "file": (text, False),
        "clip": (points, False),
        "opacity": (f64, False),
    },
    # Schema 29: a raster's affine, size, bands and samples, one source, its file's system, its look
    # and opacity; only in the drawing.
    "raster": {
        "affine": (floats, True),
        "width": (uint, True),
        "height": (uint, True),
        "bands": (uint, True),
        "sample": (enum(RASTER_SAMPLES), True),
        "asset": (text, False),
        "file": (text, False),
        # Schema 31: an address read by ranges.
        "url": (text, False),
        "srid": (uint, True),
        "style": (raster_style, True),
        "opacity": (f64, False),
        # Schema 38: a NetCDF variable and its slice.
        "dataset": (raster_dataset, False),
        # Schema 88: its georeference record, the contract's JSON.
        "georef": (opaque, False),
        # Schema 103: the GeoPackage tile table it shows from its file, the contract's JSON.
        "tiles": (opaque, False),
    },
    # Schema 31: a point cloud's files, their bounds and points together, the files' system, its look
    # and opacity; only in the drawing.
    "pointcloud": {
        "sources": (lambda fs: array([cloud_source(f) for f in fs]), True),
        "bounds": (floats, True),
        "count": (uint, True),
        "srid": (uint, True),
        "style": (cloud_style, True),
        "opacity": (f64, False),
    },
    # Schema 72: a record without a geometry, only in the drawing; no fields of its own.
    "record": {},
    # Schema 8 (docs/adr/0146): two vertices or more, a note only when there is one, an arrowhead by name, `mask` only when true.
    # Schema 30 (docs/adr/0205 §7): the DXF arrowheads, the arrowhead's size times the note's height.
    "leader": {
        "pts": (points, True),
        "text": (text, False),
        "height": (f64, True),
        "rotation": (f64, True),
        "arrow": (enum(LEADER_ARROWS + LEADER_ARROWS_30), False),
        "mask": (lambda b: boolean(b) if b is True else None, False),
        "arrowSize": (leader_arrow_size, False),
        # Schema 64 (docs/adr/0323): its scales, as their JSON.
        "annotative": (opaque, False),
        # Schema 67 (docs/adr/0326): its arms, tip and content blocks as their JSON, its style's id.
        "arms": (opaque, False),
        "tip": (opaque, False),
        "blocks": (opaque, False),
        "leaderStyle": (text, False),
    },
}
# The extension `kentos.xyz` (ADR 9407 decision 18): the plane's Z of nine kinds, `z`; a spline's Zs beside its points,
# `zs`; a NURBS curve's control points' and fit points' Zs, `zs` and `fitZs`, one per point, `null` a point without.
PLANE_Z_KINDS = ("circle", "arc", "ellipse", "text", "hatch", "insert", "leader", "table", "image")
CURVE_ZS = {"spline": (("pts", "zs"),), "nurbs": (("ctrl", "zs"), ("fit", "fitZs"))}
# Whether the Z rules hold while encoding: off only for a broken fixture (`xyz_unchecked`).
XYZ_RULES = [True]
for _kind in PLANE_Z_KINDS:
    KINDS[_kind]["z"] = (f64, False)
for _kind, _lists in CURVE_ZS.items():
    for _, _zs in _lists:
        KINDS[_kind][_zs] = (elevations, False)


def pattern_line(l):
    """A pattern's family (schema 23, docs/adr/0186 §1): its angle, origin, offset and, only when it has any, its dashes."""
    assert l.get("dashes", [None]), "boş kesik listesi yazılmaz"
    pair = lambda xy: point({"x": xy[0], "y": xy[1]})
    return cmap(fields(l, {"angle": (f64, True), "origin": (pair, True), "offset": (pair, True), "dashes": (floats, False)}, "desen ailesi"))


def hatch_gradient(g):
    """A gradient (schema 23): its shape by name, its second colour, `inverted` only when true."""
    out = fields(g, {"shape": (enum(GRADIENT_SHAPES), True), "color2": (text, True), "inverted": (lambda b: boolean(b) if b is True else None, False)}, "degrade")
    assert out.get("inverted", True) is not None, "inverted yalnız true yazılır"
    return cmap(out)


def hatch_pattern(p):
    """A hatch's pattern: its kind by name, angle and spacing; schema 23's name, scale, families and gradient."""
    table = {
        "type": (enum(HATCH_TYPES), True),
        "angle": (f64, True),
        "spacing": (f64, True),
        "name": (text, False),
        "scale": (f64, False),
        "lines": (lambda ls: array([pattern_line(l) for l in ls]), False),
        "gradient": (hatch_gradient, False),
        # Schema 71 (docs/adr/0331 §2): where its lines are anchored.
        "origin": (point, False),
        # The extension `kentos.hatch-tiles` (ADR 9388): a tile pattern's drawing.
        "tile": (pattern_tile, False),
    }
    return cmap(fields(p, table, "pattern"))


def pattern_tile(t):
    """A tile pattern's drawing (ADR 9388): its kind by name, size, asset, an SVG's spacing and `stagger` only when true."""
    pair = lambda xy: point({"x": xy[0], "y": xy[1]})  # noqa: E731
    out = fields(t, {"kind": (enum(("svg", "raster")), True), "size": (f64, True), "asset": (text, True),
                     "spacing": (pair, False), "stagger": (lambda b: boolean(b) if b is True else None, False)}, "karo")
    assert out.get("stagger", True) is not None, "stagger yalnız true yazılır"
    return cmap(out)


def hatch_assoc(a):
    """What a hatch's region follows (schema 23, docs/adr/0186 §6): objects by persistent id, empty lists not written; the seed."""
    ids = lambda us: array([blob(uid_bytes(u)) for u in us])
    assert a.get("islands", [None]) and a.get("cutouts", [None]) and a.get("bounds", [None]), "boş liste yazılmaz"
    # Schema 69 (docs/adr/0328 §3): a face's tie names its line work (`bounds`) and no closed object; the reader holds
    # it to one of the two (broken/hatch-assoc-outer-and-bounds.kcad).
    # Schema 70 (docs/adr/0329 §3): the gap a face's line work was closed across.
    return cmap(fields(a, {"gap": (f64, False), "outer": (lambda u: blob(uid_bytes(u)), False), "bounds": (ids, False), "islands": (ids, False), "cutouts": (ids, False), "seed": (point, True)}, "assoc"))


# A reference's places and the numbers each has (docs/adr/0249 §1); the codes of a broken one.
SUBREF_PLACES = {"node": ("part",), "start": (), "end": (), "center": (), "vertex": ("part", "ring", "index"), "mid": ("part", "ring", "index"), "along": ("part", "ring", "index")}
SUBREF_BROKEN = ("object_gone", "kind_changed", "no_such_place", "vertex_gone", "ambiguous", "piece_gone")


def subref(r):
    """A reference (schema 43, docs/adr/0249 §4): the object's persistent id, the place (its kind, then the numbers it
    has, as unsigned integers; an `along` place's `t` last, a float in [0, 1], schema 51, docs/adr/0263 §1), its block
    path when it names a piece inside an insert (unsigned integers, 1 to 16, schema 51, §3), why it broke only when it
    did."""
    place = r["place"]
    numbers = SUBREF_PLACES[place["kind"]]
    extra = ("t",) if place["kind"] == "along" else ()
    assert set(place) == {"kind", *numbers, *extra}, place
    assert all(0 <= place[k] <= 10_000_000 for k in numbers), place
    assert not extra or 0.0 <= place["t"] <= 1.0, place
    assert r.get("broken", SUBREF_BROKEN[0]) in SUBREF_BROKEN, r
    assert "path" not in r or 1 <= len(r["path"]) <= 16, r
    encoded_place = cmap({"kind": text(place["kind"]), **{k: uint(place[k]) for k in numbers}, **{k: f64(place[k]) for k in extra}})
    path = lambda xs: array([uint(x) for x in xs])  # noqa: E731
    return cmap(fields(r, {"uid": (lambda u: blob(uid_bytes(u)), True), "place": (lambda _: encoded_place, True), "path": (path, False), "broken": (text, False)}, "başvuru"))


def dimension_refs(refs):
    """What a dimension's points follow (schema 43, docs/adr/0249 §4): `a`, `b`, `c`; none, no field. Their `rule`
    (schema 60, docs/adr/0320 §1): `curve` or `edges`; `pair` (schema 62, docs/adr/0322); `cross` (schema 118,
    docs/adr/0711)."""
    assert any(k in refs for k in "abc"), "boş başvurular yazılmaz"
    assert refs.get("rule", "curve") in ("curve", "edges", "pair", "cross"), refs
    return cmap(fields(refs, {"a": (subref, False), "b": (subref, False), "c": (subref, False), "rule": (text, False)}, "refs"))


LOOK_PARTS = ("color", "lineType", "lineWeight", "transparency")
# Whether the writer keeps a placed symbol's rule (ADR 9377); off only while a broken fixture is written.
SYMBOL_PLACE_RULES = [True]


def look_rule(e, in_block):
    """An object's look (schema 48, docs/adr/0260), as a writer keeps it."""
    assert "lineTypeScale" not in e or 0 < e["lineTypeScale"] <= 1000, "çizgi tipi ölçeği 0'dan büyük, en çok 1000"
    assert "transparency" not in e or 0 <= e["transparency"] <= 0.9, "saydamlık 0 ile 0,9 arası"
    assert "order" not in e or (not in_block and type(e["order"]) is int and -(2**31) <= e["order"] < 2**31), "çizim sırası çizimin nesnesinin, tam sayı"
    parts = e.get("byLayer", [])
    assert not parts or in_block, "katmana göre parçalar yalnız bloğun nesnesinde"
    assert "byLayer" not in e or parts, "boş liste yazılmaz"
    assert all(p in LOOK_PARTS for p in parts) and [LOOK_PARTS.index(p) for p in parts] == sorted(set(LOOK_PARTS.index(p) for p in parts)), "sırayla ve birer kez"
    assert all(p not in e for p in parts), "kendi değeri olan parça katmana göre olamaz"
    # Schema 54 (docs/adr/0310): an area's mask; only an area has it.
    assert "wipeout" not in e or (e["kind"] == "polygon" and set(e["wipeout"]) == {"frame"} and type(e["wipeout"]["frame"]) is bool), "maske yalnız alanda, { frame }"
    # The extension `kentos.symbol-places` (ADR 9377): a point's own symbol size and turn, its angle written when not 0.
    place = e.get("symbolPlace")
    # The extension `kentos.symbol-of` (ADR 9378): a drawing's point with a symbol of its own.
    assert not SYMBOL_PLACE_RULES[0] or "symbolOf" not in e or (e["kind"] == "point" and "symbol" in e and not in_block), \
        "bağlı sembol yalnız çizimin sembollü noktasında"
    assert not SYMBOL_PLACE_RULES[0] or place is None or (e["kind"] == "point" and "symbol" in e and set(place) <= {"size", "unit", "angle"}
                             and place["unit"] in ("paper", "world") and place.get("angle", 1) != 0), "sembol boyu yalnız sembollü noktada"
    # The extension `kentos.hatch-backgrounds` (ADR 9382): a hatch's background, `#RRGGBB` in capitals.
    assert not SYMBOL_PLACE_RULES[0] or "background" not in e or (
        e["kind"] == "hatch" and re.fullmatch(r"#[0-9A-F]{6}", e["background"])), "arka plan yalnız taramada, #RRGGBB"


def entity(e, uid, index):
    """An object; `uid` None for a block definition's object, which has no persistent id (schema 6). The contract
    writes a point's Z in the point (docs/adr/9407 decision 16); the file keeps the Zs in its own fields beside the
    places (`zs`, `za`, `zb`, `z`), so they are taken out of the points first."""
    e = xyz_wire.unwire(e)
    kind = e["kind"]
    if kind == "wall" and "justify" not in e:
        # A wall that does not say its justification is centred (the drawing contract's default); the file always holds it.
        e = {**e, "justify": "center"}
    assert e["id"] == index + 1, f"nesne {index}: kimlik {e['id']}, dosya sırası {index + 1} vermeli"
    for pts, zs in CURVE_ZS.get(kind, (("pts", "zs"),)):
        assert not XYZ_RULES[0] or zs not in e or (pts in e and len(e[zs]) == len(e[pts])), \
            f"nesne {index} ({kind}): {zs} sayısı {pts} sayısına eşit olmalı"
    assert "ms" not in e or len(e["ms"]) == len(e["pts"]), f"nesne {index} ({kind}): ölçü sayısı köşe sayısına eşit olmalı"
    table = {
        "layerId": (text, True),
        "color": (text, False),
        "attrs": (lambda a: cmap({k: text(v) for k, v in a.items()}), True),
        "label": (text, False),
        "symbol": (text, False),
        # Schema 3 (docs/adr/0139): an object's own line weight, mm.
        "lineWeight": (f64, False),
        # Schema 40 (docs/adr/0225 §1): its photos and documents; the drawing's objects only.
        "attachments": (attachments, False),
        # Schema 48 (docs/adr/0260): its line type, pattern scale, transparency, drawing order (the drawing's
        # objects) and the parts that follow its layer (a block's objects).
        "lineType": (enum(LINE_TYPES), False),
        "lineTypeScale": (f64, False),
        "transparency": (f64, False),
        "order": (integer, False),
        "byLayer": (lambda ps: array([text(p) for p in ps]), False),
        # Schema 54 (docs/adr/0310): an area's mask.
        "wipeout": (lambda w: cmap({"frame": boolean(w["frame"])}), False),
        # Schema 56 (docs/adr/0313 §1): its own project line type by its name.
        "linePattern": (text, False),
        # The extension `kentos.symbol-places` (ADR 9377): a point's own symbol size, its unit and its turn.
        # The extension `kentos.symbol-of` (ADR 9378): the object a point's symbol reads.
        "symbolOf": (lambda u: blob(uid_bytes(u)), False),
        # The extension `kentos.hatch-backgrounds` (ADR 9382): a hatch's background colour.
        "background": (text, False),
        "symbolPlace": (lambda s: cmap({"size": f64(s["size"]), "unit": text(s["unit"]),
                                        **({"angle": f64(s["angle"])} if "angle" in s else {})}), False),
        **KINDS[kind],
        # A broken fixture's `z` on a kind whose file has none (ADR 9407 decision 18).
        **({"z": (f64, False)} if not XYZ_RULES[0] else {}),
    }
    look_rule(e, uid is None)
    assert "attachments" not in e or uid is not None, "blok tanımının nesnesinde ek olmaz"
    if kind == "table":
        assert uid is not None, "blok tanımında tablo olamaz"
        table_shape(e)
        e = table_parts(e)
    if kind == "image":
        assert uid is not None, "blok tanımında resim olamaz"
        image_shape(e)
    if kind == "raster":
        assert uid is not None, "blok tanımında raster olamaz"
        raster_shape(e)
    if kind == "pointcloud":
        assert uid is not None, "blok tanımında nokta bulutu olamaz"
        cloud_shape(e)
    if kind == "opening":
        assert uid is not None, "blok tanımında açıklık olamaz"
        e = opening_parts(e)
    if kind in ("grid", "column", "stair", "ramp", "tag", "viewmark", "slab", "beam", "roof", "railing"):
        assert uid is not None, "blok tanımında aks, kolon, merdiven, rampa, etiket, görünüm işareti ya da döşeme olamaz"
        keep = ("kind", "id", "layerId", "color", "attrs", "label", "symbol", "lineWeight", "attachments",
                "lineType", "lineTypeScale", "transparency", "order", "linePattern")
        own = {k: v for k, v in e.items() if k not in keep}
        e = {**{k: v for k, v in e.items() if k in keep}, kind: own}
    if kind == "space":
        assert uid is not None, "blok tanımında mahal olamaz"
        keep = ("kind", "id", "layerId", "color", "attrs", "label", "symbol", "lineWeight", "attachments",
                "lineType", "lineTypeScale", "transparency", "order", "linePattern", "parts")
        rest = {k: v for k, v in e.items() if k not in keep}
        assert rest.get("method") != "net", "varsayılan yöntem yazılmaz"
        assert rest.get("columns") != "ignore", "varsayılan kolon tercihi yazılmaz"
        assert rest.get("scope") != "project", "varsayılan kaynak kapsamı yazılmaz"
        e = {**{k: v for k, v in e.items() if k in keep}, "space": rest}
    if kind == "polyline":
        polyline_extras(e)
    if kind == "nurbs":
        nurbs_rule(e)
    # A block definition's objects have no persistent ids to name (docs/adr/0186 §6).
    assert "assoc" not in e or uid is not None, "blok tanımının taraması nesnelere bağlı olamaz"
    assert "refs" not in e or uid is not None, "blok tanımının ölçüsü nesnelere bağlı olamaz"
    body = fields({k: v for k, v in e.items() if k not in ("kind", "id")}, table, f"nesne {index} ({kind})")
    assert body.get("header", True) is not None, f"nesne {index}: header yalnız true yazılır"
    assert body.get("mirror", True) is not None, f"nesne {index}: mirror yalnız true yazılır"
    assert kind != "insert" or e.get("yScale", None) != e["scale"], f"nesne {index}: x'e eşit y ölçeği yazılmaz"
    assert body.get("mask", True) is not None, f"nesne {index}: mask yalnız true yazılır"
    assert body.get("closed", True) is not None, f"nesne {index}: closed yalnız true yazılır"
    if uid is not None:
        body["uid"] = blob(uid_bytes(uid))
    return cmap({kind: cmap(body)})


# An opening's fields that are written beside it, not in its map (docs/adr/0341 §1).
OPENING_OWN = ("host", "at", "width", "place")
OPENING_DEFAULTS = {"anchor": "center", "leaves": 1, "operation": "swing", "hand": "start", "side": "left", "showSwing": True}


def opening_parts(e):
    """An opening's object with the rest of its fields gathered into its `opening` map, defaults left out."""
    keep = ("kind", "id", "layerId", "color", "attrs", "label", "symbol", "lineWeight", "attachments",
            "lineType", "lineTypeScale", "transparency", "order", "linePattern", *OPENING_OWN)
    rest = {k: v for k, v in e.items() if k not in keep}
    for k, d in OPENING_DEFAULTS.items():
        if rest.get(k) == d:
            del rest[k]
    assert "form" in rest, "açıklığın biçimi her zaman yazılır"
    return {**{k: v for k, v in e.items() if k in keep}, "opening": rest}


def attribute(a):
    table = {"tag": (text, True), "prompt": (text, False), "value": (text, False), "p": (point, True), "height": (f64, True), "rotation": (f64, True)}
    # Schema 7 (docs/adr/0145): an alignment and a width factor, as a text's.
    table.update({"align": (enum(TEXT_ALIGNS), False), "widthFactor": (f64, False)})
    # Schema 58 (docs/adr/0317 §1): its options, a flag only when on.
    for flag in ("invisible", "constant", "verify", "preset", "movable", "multiline"):
        table[flag] = (lambda b: boolean(b) if b is True else None, False)
    table.update({"boxWidth": (f64, False), "field": (text, False)})
    for flag in ("invisible", "constant", "verify", "preset", "movable", "multiline"):
        assert a.get(flag, True) is not False, f"öznitelik {a.get('tag')}: {flag} yalnız true yazılır"
    return cmap(fields(a, table, "öznitelik"))


def block_publication(p):
    return cmap(fields(p, {"familyId": (lambda u: blob(uid_bytes(u)), True),
                           "typeId": (lambda u: blob(uid_bytes(u)), True), "typeName": (text, True), "release": (uint, True)}, "blok yayını"))


def card(c):
    """A block's card (schema 58, docs/adr/0317 §4): its version, a category and its tags."""
    assert c.get("tags", [None]), "boş etiket listesi yazılmaz"
    return cmap(fields(c, {"category": (text, False), "tags": (lambda ts: array([text(t) for t in ts]), False), "version": (uint, True), "publication": (block_publication, False)}, "kart"))


def definition(b):
    """A block definition (schema 6, docs/adr/0144): its objects written as the drawing's, without persistent ids."""
    assert b.get("attributes", [None]), "boş öznitelik listesi yazılmaz"
    table = {
        "id": (lambda u: blob(uid_bytes(u)), True),
        "name": (text, True),
        "base": (point, True),
        "entities": (lambda es: array([entity(e, None, i) for i, e in enumerate(es)]), True),
        "attributes": (lambda xs: array([attribute(a) for a in xs]), False),
        "description": (text, False),
        # Schema 57 (docs/adr/0315 §4): the unit it is drawn in.
        "units": (enum(("mm", "cm", "m", "in", "ft", "unitless")), False),
        # Schema 58 (docs/adr/0317 §4): its library card.
        "card": (card, False),
        # Schema 59 (docs/adr/0318): its parameters and actions, as their JSON.
        "dynamic": (opaque, False),
        # Schema 83 (docs/adr/0348 §1): its external reference source, as its JSON.
        "xref": (opaque, False),
    }
    return cmap(fields(b, table, f"blok {b.get('name')}"))


def param_value(v):
    """An insert's parameter value (schema 59): true or false, a float, a text or a point [x, y]."""
    if type(v) is bool:
        return boolean(v)
    if type(v) is float:
        return f64(v)
    if type(v) is str:
        return text(v)
    return point(v)


def sheets(s):
    """The project's sheet book (schema 44, docs/adr/0251): the book an opaque map, as the sheet core keeps it; its
    pictures' bytes (base64 in the JSON) under the SHA-256 the book names them by, none given twice; no pictures, no
    field."""
    assert type(s["book"]) is dict, "pafta kitabı bir harita olmalı"
    assert s.get("pictures", [None]), "boş resim listesi yazılmaz"
    seen = set()

    def picture(p):
        raw = base64.b64decode(p["bytes"], validate=True)
        assert hashlib.sha256(raw).hexdigest() == p["sha256"], "resmin baytları SHA-256'sına uymuyor"
        assert p["sha256"] not in seen, "aynı resim iki kez verilmiş"
        seen.add(p["sha256"])
        return cmap({"bytes": blob(raw), "sha256": blob(bytes.fromhex(p["sha256"]))})

    return cmap(fields(s, {"book": (opaque, True), "pictures": (lambda ps: array([picture(p) for p in ps]), False)}, "sheets"))


def assoc_arrays(arrs):
    """The associative arrays (schema 53, docs/adr/0300 §1): each its id, source block, first place, layout (its kind's own
    fields; `fit` only when true) and items (an insert's id when there is one, `kept` only when true); not empty."""
    assert arrs, "boş dizi listesi yazılmaz"

    def layout(lay):
        kind = lay["kind"]
        out = {"kind": text(kind)}
        if kind == "grid":
            out.update(rows=uint(lay["rows"]), cols=uint(lay["cols"]), dx=f64(lay["dx"]), dy=f64(lay["dy"]))
        elif kind == "lattice":
            out.update(rows=uint(lay["rows"]),cols=uint(lay["cols"]),dx=f64(lay["dx"]),dy=f64(lay["dy"]),columnAngle=f64(lay["columnAngle"]),rowAngle=f64(lay["rowAngle"]))
        elif kind == "polar":
            out.update(center=point(lay["center"]), count=uint(lay["count"]), fill=f64(lay["fill"]), rotate=boolean(lay["rotate"]))
        elif kind == "line":
            out.update(count=uint(lay["count"]), dx=f64(lay["dx"]), dy=f64(lay["dy"]))
            if lay.get("fit"):
                out["fit"] = boolean(True)
        else:
            out.update(path=blob(uid_bytes(lay["path"])), count=uint(lay["count"]), align=boolean(lay["align"]))
            if "spacing" in lay:
                out["spacing"] = f64(lay["spacing"])
        return cmap(out)

    def item(it):
        out = {}
        if "uid" in it:
            out["uid"] = blob(uid_bytes(it["uid"]))
        if it.get("kept"):
            out["kept"] = boolean(True)
        return cmap(out)

    def one(a):
        out = {
            "p": point(a["p"]),
            "id": blob(uid_bytes(a["id"])),
            "block": blob(uid_bytes(a["block"])),
            "items": array([item(it) for it in a["items"]]),
            "scale": f64(a["scale"]),
            "layout": layout(a["layout"]),
            "layerId": text(a["layerId"]),
            "rotation": f64(a["rotation"]),
        }
        if a.get("mirror"):
            out["mirror"] = boolean(True)
        return cmap(out)

    return array([one(a) for a in arrs])


def requests(rs):
    """The request ledger (schema 45, docs/adr/0253 §6): the requests a drawing executed, in their order; each its id,
    its fingerprint (32 hex digits, 16 bytes in the file), the command, its version, the revision after it (decimal
    text), its status and the answer then; none twice; no requests, no field."""
    assert rs, "boş istek listesi yazılmaz"
    assert len(rs) <= 256, "en çok 256 istek yazılır"
    seen = set()

    def request(r):
        rid = r["requestId"]
        assert 1 <= len(rid) <= 128 and all(c.isascii() and (c.isalnum() or c in "._:-") for c in rid), rid
        assert rid not in seen, "aynı istek iki kez yazılmış"
        seen.add(rid)
        assert len(r["fingerprint"]) == 32 and all(c in "0123456789abcdef" for c in r["fingerprint"])
        assert r["command"] and r["version"] >= 1 and r["revision"].isdigit()
        assert r["status"] in ("done", "undone")
        assert len(r.get("answer", "").encode("utf-8")) <= 64 * 1024
        return cmap(
            fields(
                r,
                {
                    "requestId": (text, True),
                    "fingerprint": (lambda h: blob(bytes.fromhex(h)), True),
                    "command": (text, True),
                    "version": (uint, True),
                    "revision": (text, True),
                    "status": (text, True),
                    "answer": (text, False),
                },
                "istek",
            )
        )

    return array([request(r) for r in rs])


# The schedule fields docs/adr/0733 added.
SCHEDULE_FIELDS_131 = ("floorFinish", "wallFinish", "ceilingFinish", "baseFinish", "baseboard", "category", "space")


def fixtures_of(es):
    """Whether objects use what docs/adr/0733 added: an insert's level or phase, a space's baseboard finish, a
    schedule of fixtures, one of the new fields, a type filter, a heading or subtotal row."""
    for e in es:
        if e["kind"] == "insert" and e.get("arch"):
            return True
        if e["kind"] == "space" and "base" in (e.get("finishes") or {}):
            return True
        src = (e.get("source") or {}) if e["kind"] == "table" else {}
        if src.get("kind") != "schedule":
            continue
        if (src.get("of") == "fixtures" or any(c["field"] in SCHEDULE_FIELDS_131 for c in src.get("columns", []))
                or "types" in (src.get("filter") or {})
                or any(o.get("header") or o.get("footer") for o in src.get("sort", []))):
            return True
    return False


def raw_document(d):
    """A broken schema-146 sample: the document written with the view templates' checks off."""
    global LENIENT
    LENIENT = True
    try:
        return container(document(d))
    finally:
        LENIENT = False


def arch_data_version(d):
    """The architecture data version a drawing needs: the highest of the versions whose data it holds (0: none)."""
    s = d.get("settings") or {}
    a = s.get("arch") or {}
    program = a.get("program") or {}
    buildings = program.get("buildings") or []
    site = a.get("site") or {}
    objects = list(d.get("entities") or [])
    in_blocks = [e for b in d.get("blocks") or [] for e in b.get("entities") or []]
    everywhere = objects + in_blocks
    notes = [n.get("key") for n in a.get("planNotes") or []]

    def info(e):
        """An object's architecture data: its `arch`, a room separator's own."""
        return (e.get("spaceSeparator") or {}) if e.get("kind") == "polyline" else (e.get("arch") or {})

    def kind(e, k):
        return e.get("kind") == k

    def recipes():
        for r in d.get("casework") or []:
            yield r.get("recipe") or {}
        for m in a.get("modules") or []:
            for r in m.get("runs") or []:
                yield r.get("recipe") or {}

    def schedule(e):
        source = e.get("source") or {}
        return kind(e, "table") and source.get("kind") == "schedule" and source.get("of") in ("beams", "coverings")

    def performance():
        stamped = any((e.get("fireRating") is not None or e.get("exit") is not None) if kind(e, "opening")
                      else (info(e).get("fireRating") is not None or info(e).get("exit") is not None) for e in objects)
        return (stamped or any(w.get("fireRating") is not None for w in s.get("wallStyles") or [])
                or bool(a.get("performance"))
                or any(o.get("fireRating") is not None for o in a.get("openingTypes") or [])
                or any(m.get("strength") is not None for m in a.get("materials") or []))

    rules = [
        (45, lambda: any(kind(e, "mass") for e in objects)),
        (44, lambda: a.get("colorPlan") is not None),
        (43, lambda: site.get("naturalGround") is not None or site.get("gradedGround") is not None),
        (42, lambda: any(kind(e, "beam") and e.get("covering") is not None for e in objects)),
        (41, lambda: any(kind(e, "slab") and e.get("role") == "raft" for e in everywhere)),
        (40, lambda: any(kind(e, "beam") and e.get("role") in ("padFooting", "stripFooting") for e in everywhere)),
        (39, lambda: any(r.get("level") is not None or r.get("fillerEnds") for r in recipes())),
        (38, lambda: any(((b.get("card") or {}).get("element") or {}).get("class") == "electricAppliance"
                         for b in d.get("blocks") or [])),
        (37, lambda: any(((v.get("recipe") or {}).get("ceiling")) is not None for v in s.get("namedViews") or [])
         or any(((v.get("recipe") or {}).get("ceiling")) is not None for v in s.get("viewTemplates") or [])),
        (36, lambda: any(kind(e, "slab") and (e.get("bound") or {}).get("edges") is not None for e in everywhere)),
        (35, lambda: any(b.get("planNotes") for b in buildings)),
        (34, lambda: any(k in ("projectionMost", "basementsMost") for k in notes)),
        (33, lambda: any(k in ("ridgeMost", "roofSlopeMost", "eavesMost") for k in notes)),
        (32, lambda: any(k in ("plinthMost", "plinthLeast") for k in notes)),
        (31, lambda: any(b.get("structure") is not None for b in buildings)),
        (30, lambda: any(b.get("zone") is not None for b in buildings)),
        (29, lambda: any(e.get("kind") == "party" for e in site.get("edges") or [])),
        (28, lambda: a.get("layout") is not None),
        (27, lambda: any((a.get("zoning") or {}).get(k) is not None for k in ("farSource", "coverageSource"))),
        (26, lambda: any(w.get("loadBearing") is not None for w in s.get("wallStyles") or [])),
        (25, lambda: any(info(e).get("protected") is not None or info(e).get("fireStop") is not None for e in objects)),
        (24, lambda: any(info(e).get("shaftVent") is not None for e in objects)),
        (23, lambda: any(m.get("roofClass") is not None for m in a.get("materials") or [])),
        (22, lambda: any(kind(e, "beam") and e.get("rise") is not None for e in everywhere)),
        (21, lambda: any(kind(e, "space") and e.get("emsal") is not None for e in objects)),
        (20, lambda: any(info(e).get("external") is not None
                         or (kind(e, "column") and info(e).get("loadBearing") is not None) for e in objects)),
        (19, lambda: bool(a.get("elementTypes")) or any(info(e).get("elementType") is not None for e in objects)),
        (18, lambda: bool(a.get("underlays"))),
        (17, lambda: bool(a.get("deliveries"))),
        (16, lambda: any(k in ("buildingHeight", "storeys") for k in notes)),
        (15, lambda: a.get("structure") is not None),
        (14, lambda: any(m.get("reaction") is not None for m in a.get("materials") or [])),
        (13, lambda: any(info(e).get("loadBearing") is not None
                         or (kind(e, "roof") and info(e).get("exit") is not None) for e in objects)),
        (12, lambda: a.get("zone") is not None),
        (11, lambda: bool(notes)),
        (10, lambda: bool(a.get("formAnswers"))),
        (9, lambda: bool(program.get("shared")) or any(b.get(k) is not None for b in buildings for k in ("code", "usage", "zero"))),
        (8, lambda: any(kind(e, "roof") and e.get("layers") for e in everywhere)),
        (7, lambda: any(kind(e, "slab") and e.get("slope") is not None for e in everywhere)),
        (6, lambda: any(schedule(e) for e in everywhere)),
        (5, lambda: any(kind(e, "slab") and e.get("covering") is not None for e in objects)),
        (4, lambda: any((kind(e, "column") and (e.get("member") is not None or e.get("height") is not None))
                        or (kind(e, "beam") and e.get("member") is not None) for e in everywhere)),
        (3, lambda: any(kind(e, "wall") and e.get("curtain") is not None for e in everywhere)),
        (2, lambda: any((b.get("card") or {}).get("element") is not None for b in d.get("blocks") or [])),
        (1, performance),
    ]
    return next((version for version, holds in rules if holds()), 0)


def xyz_unchecked(d):
    """`document` without the Z rules (ADR 9407 decision 18): a broken fixture breaks one of them. The object's own
    fields are encoded as given, a line's `z` too (the file's line has none)."""
    XYZ_RULES[0] = False
    try:
        return document(d)
    finally:
        XYZ_RULES[0] = True


def document_unchecked(d):
    """`document` without the placed symbol's rule (ADR 9377): what a broken fixture breaks it with."""
    SYMBOL_PLACE_RULES[0] = False
    try:
        return document(d)
    finally:
        SYMBOL_PLACE_RULES[0] = True


def document(d):
    """The payload of a drawing given in the contract's JSON form (`DocumentSnapshotV2`)."""
    assert d["format"] == "kentos.document" and d["version"] == 2
    assert len(d["uids"]) == len(d["entities"])
    body = fields(
        {k: v for k, v in d.items() if k not in ("format", "version", "uids")},
        {
            "name": (text, True),
            "settings": (settings, True),
            "origin": (point, True),
            "homeView": (lambda b: array([f64(b[k]) for k in ("minX", "minY", "maxX", "maxY")]), False),
            "layers": (lambda ls: array([layer(n) for n in ls]), True),
            "activeLayer": (text, True),
            "entities": (lambda es: array([entity(e, u, i) for i, (e, u) in enumerate(zip(es, d["uids"]))]), True),
            "blocks": (lambda bs: array([definition(b) for b in bs]), False),
            "styles": (lambda s: cmap(fields(s, {"items": (lambda xs: array([opaque(x) for x in xs]), True), "categories": (lambda xs: array([opaque(x) for x in xs]), True)}, "styles")), True),
            "projectId": (lambda u: blob(uid_bytes(u)), False),
            "sheets": (sheets, False),
            "arrays": (assoc_arrays, False),
            "dimensionSets": (opaque, False),
            # Schema 127 (docs/adr/0727 §5): the kitchen runs, as their JSON.
            "casework": (opaque, False),
            # Schema 73 (docs/adr/0334): the constraints and the parameter table, as their JSON.
            "constraints": (opaque, False),
            "requests": (requests, False),
            "migratedFrom": (
                lambda m: cmap(fields(m, {"format": (text, True), "version": (uint, True), "sourceSha256": (lambda h: blob(bytes.fromhex(h)), True)}, "migratedFrom")),
                False,
            ),
        },
        "belge",
    )
    assert d.get("blocks", [None]), "boş blok listesi yazılmaz"
    assert d.get("constraints", {None: None}), "boş kısıt kümesi yazılmaz"
    sets = d.get("dimensionSets") or []
    has_sets = 114 if any("edge" in item for item in sets) else bool(sets)
    assert d.get("casework", [None]), "boş mutfak dizisi listesi yazılmaz"
    schema = schema_of(d["entities"], d.get("blocks"), d["layers"], d["settings"], "sheets" in d, "requests" in d, "arrays" in d, "constraints" in d, has_sets)
    if any(i.get("kind")=="asset" and i.get("format")=="shx" for i in d["styles"]["items"]):
        schema=max(schema,164)
    texts = d["entities"] + [e for b in d.get("blocks", []) for e in b["entities"]]
    if any(e.get("kind") == "text" and e.get("layout", {}).get("engine") for e in texts):
        schema = max(schema, 163)
    if any(a["layout"]["kind"] == "lattice" for a in d.get("arrays", [])):
        schema = max(schema, 161)
    if any(b.get("card", {}).get("publication") is not None for b in d.get("blocks", [])):
        schema = max(schema, 158)
    if any(b.get("dynamic", {}).get("parameterGroups") for b in d.get("blocks", [])):
        schema = max(schema, 159)
    if any(b.get("dynamic", {}).get("typeParameters") or b.get("dynamic", {}).get("typeValues") for b in d.get("blocks", [])):
        schema = max(schema, 160)
    if d.get("casework"):
        # A kitchen run (docs/adr/0727 §5).
        schema = max(schema, 127)
    if any("span" in item for item in sets):
        # A façade's or a space's dimension recipe (docs/adr/0729 §1).
        schema = max(schema, 128)
    if any(item.get("scales") or "tight" in item or any("shift" in m for m in item.get("members", [])) for item in sets):
        # A recipe's sheet scales, its values shifted, a member's value place (docs/adr/0730 §6).
        schema = max(schema, 129)
    if ((d["settings"].get("arch") or {}).get("auditExceptions")):
        # Mimari denetim's exceptions (docs/adr/0732 §3).
        schema = max(schema, 130)
    if fixtures_of(d["entities"]) or any(fixtures_of(b["entities"]) for b in d.get("blocks") or []):
        # A fixture's level, a baseboard's finish, a schedule's fixtures, new fields, type filter or subtotals
        # (docs/adr/0733 §8).
        schema = max(schema, 131)
    if d["settings"].get("standardDocs"):
        schema = max(schema, 165)
    if any(len(t["elements"]) > 12 for t in d["settings"].get("lineTypes", [])):
        # A pattern past a LIN file's 12 elements (docs/adr/1001 §1).
        schema = max(schema, 181)
    if d["settings"].get("reviewNotes"):
        # Review notes bound to objects, a sheet or a view (docs/adr/1000 §2).
        schema = max(schema, 180)
    if d["settings"].get("approvedSheetTemplates"):
        # The sheet template revisions an office standard approved (docs/adr/1100 §3).
        schema = max(schema, 183)
    if any("bigFontFile" in s for s in d["settings"].get("textStyles", [])) or any(
            i.get("kind") == "asset" and i.get("format") == "shx"
            and base64.b64decode(i["data"].split(",", 1)[1]).startswith(
                (b"AutoCAD-86 unifont 1.0\r\n\x1a", b"AutoCAD-86 bigfont 1.0\r\n\x1a"))
            for i in d.get("styles", {}).get("items", [])):
        # A Big Font beside a text style's font, an SHX unifont or Big Font resource (docs/adr/1120 §4).
        schema = max(schema, 184)
    if d["settings"].get("tableStyles") or any(
            e.get("kind") == "table" and "tableStyle" in e for e in d.get("entities", [])):
        # The project's table styles, a table that follows one (docs/adr/1126 §2–§3).
        schema = max(schema, 185)
    if any("textStyle" in st for st in d["settings"].get("dimensionStyles", [])):
        # A dimension style that names the text style of its value (docs/adr/1023).
        schema = max(schema, 186)
    if any("textStyle" in st for st in d["settings"].get("leaderStyles", [])):
        # A leader style that names the text style of its note (docs/adr/1025).
        schema = max(schema, 187)
    if d["settings"].get("standardExceptions"):
        # Standards findings the project accepts with a reason (docs/adr/1129).
        schema = max(schema, 190)

    if "cadWork" in d["settings"]:
        # What a CAD project is drawn for.
        schema = max(schema, 135)
    if (d.get("settings", {}).get("arch") or {}).get("cutHeight") is not None:
        # The project's plan cut height (docs/adr/8012).
        schema = max(schema, 217)
    if (d.get("settings", {}).get("arch") or {}).get("lineGroups") is not None:
        # How the project's plan lines are weighted (docs/adr/8013).
        schema = max(schema, 218)
    if any(e["kind"] == "tag" and e.get("shape") == "ellipse"
           for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]]):
        # A tag framed by an ellipse (docs/adr/8027).
        schema = max(schema, 219)
    if (any("code" in t for t in (d["settings"].get("arch") or {}).get("openingTypes") or [])
            or any(e["kind"] == "tag" and ("{code}" in e.get("content", "") or "{size}" in e.get("content", ""))
                   or e["kind"] == "table" and (e.get("source") or {}).get("kind") == "schedule"
                   and any(isinstance(c, dict) and c.get("field") == "code" for c in e["source"].get("columns", []))
                   for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]])):
        # A door or window type's joinery code, a tag naming it or an opening's size, a schedule's Kod column
        # (docs/adr/8028).
        schema = max(schema, 220)
    if any(e["kind"] == "table" and (e.get("source") or {}).get("kind") == "schedule"
           and (e["source"].get("byLevel")
                or any(isinstance(c, dict) and c.get("field") in ("paiyNet", "paiyGross", "paiyShare", "generalGross")
                       for c in e["source"].get("columns", [])))
           for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]]):
        # A units schedule's Planlı Alanlar İmar Yönetmeliği 4 areas (docs/adr/8029).
        schema = max(schema, 221)
    if ((d.get("settings", {}).get("arch") or {}).get("zoning") is not None
            or any("emsal" in b for b in ((d.get("settings", {}).get("arch") or {}).get("program") or {}).get("briefs", []))
            or any(e["kind"] == "table" and (e.get("source") or {}).get("kind") == "zoning"
                   for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]])):
        # The parcel's zoning, a brief's floor area ratio count, Emsal ve TAKS tablosu (docs/adr/8030).
        schema = max(schema, 222)
    program = (d.get("settings", {}).get("arch") or {}).get("program") or {}
    if ("landTotal" in program
            or any(u.get("kind") == "annex" or any(k in u for k in ("nature", "annexOf", "landFactor"))
                   for u in program.get("units", []))
            or any(e["kind"] == "table" and (e.get("source") or {}).get("kind") == "schedule"
                   and any(isinstance(c, dict) and c.get("field") in ("nature", "annexNet", "annexGross", "annexes",
                                                                       "totalGross", "landShare")
                           for c in e["source"].get("columns", []))
                   for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]])):
        # Kat irtifakı: annexes, a unit's nature and value factor, the land shares' whole, their columns (docs/adr/8031).
        schema = max(schema, 223)
    if (d.get("settings", {}).get("arch") or {}).get("site") is not None:
        # The site plan: the parcel, its edges, ±0.00's elevation, the setback line (docs/adr/8032).
        schema = max(schema, 224)
    if (d.get("settings", {}).get("arch") or {}).get("localRules") is not None:
        # The municipality's regulation the audit reads (docs/adr/8034).
        schema = max(schema, 225)
    if (d.get("settings", {}).get("arch") or {}).get("sprinklers"):
        # The building's sprinkler system (docs/adr/8035).
        schema = max(schema, 226)
    if any(e["kind"] == "table" and (e.get("source") or {}).get("kind") in ("parking", "shelter")
           for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]]):
        # Otopark and Sığınak hesabı (docs/adr/8036).
        schema = max(schema, 227)
    if any((e["kind"] == "space" and any(k in (e.get("finishes") or {}) for k in ("sill", "stair", "railing")))
           or (e["kind"] == "table" and (e.get("source") or {}).get("kind") == "schedule"
               and any(isinstance(c, dict) and c.get("field") in ("sillFinish", "stairFinish", "railingFinish",
                                                                  "doors", "windows")
                       for c in e["source"].get("columns", [])))
           for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]]):
        # Mahal listesi: a space's sill's, stair's and railing's finishes and its columns (docs/adr/8038).
        schema = max(schema, 228)
    if any("material" in t or "uValue" in t for t in (d["settings"].get("arch") or {}).get("openingTypes") or []):
        # A door or window type's frame and leaves and its U value (docs/adr/8038).
        schema = max(schema, 229)
    if any(e["kind"] == "opening" and "phase" in e
           for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]]):
        # A door's or window's own phase (docs/adr/8039).
        schema = max(schema, 230)
    if ((d["settings"].get("arch") or {}).get("phaseView") == "renovation"
            or any((v.get("recipe") or {}).get("phase") == "renovation" for v in d["settings"].get("namedViews", []))):
        # The Tadilat projesi view (docs/adr/8039 §5).
        schema = max(schema, 231)
    if any(e["kind"] == "slab" and e.get("layers")
           for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]]):
        # A slab's layers besides its structure (docs/adr/8040 §2).
        schema = max(schema, 232)
    if any(e["kind"] == "space" and ("floorOffset" in e or "suspendedCeiling" in e) for e in d["entities"]):
        # A room's floor offset and asma tavan (docs/adr/8040 §3).
        schema = max(schema, 233)
    if any(e["kind"] == "beam" for e in d["entities"]):
        # A beam (docs/adr/8041 §1).
        schema = max(schema, 234)
    if any(e["kind"] == "column" and "material" in e for e in d["entities"]):
        # A column's material (docs/adr/8041 §2).
        schema = max(schema, 235)
    if any(e["kind"] == "beam" and ("role" in e or "baseOffset" in e) for e in d["entities"]):
        # A beam's role or its base over its storey's floor (docs/adr/8041 §3).
        schema = max(schema, 236)
    if any(e["kind"] == "roof" for e in d["entities"]):
        # A roof (docs/adr/8044 §1).
        schema = max(schema, 237)
    if any(e["kind"] == "roof" and e.get("parts") for e in d["entities"]):
        # A roof's chimneys, vents and windows (docs/adr/8044 §6).
        schema = max(schema, 238)
    if any(e["kind"] == "roof" and ("gutter" in e or "snowGuard" in e) for e in d["entities"]):
        # A roof's gutter and snow guard (docs/adr/8044 §8).
        schema = max(schema, 239)
    if any(e["kind"] == "roof" and any(p["kind"] == "downpipe" for p in e.get("parts", [])) for e in d["entities"]):
        # A roof's downpipes (docs/adr/8044 §8).
        schema = max(schema, 240)
    if any(e["kind"] == "stair" and "winders" in e for e in d["entities"]):
        # A balanced stair's winders (docs/adr/8045 §1).
        schema = max(schema, 241)
    if any(e["kind"] == "railing" for e in d["entities"]):
        # A free-standing railing (docs/adr/8045 §3).
        schema = max(schema, 242)
    if any(e["kind"] == "pointcloud" and any("pose" in s for s in e["sources"]) for e in d["entities"]):
        # A point cloud file's place in the drawing; 241 and 242 are other work's.
        schema = max(schema, 251)
    tables = [e for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]] if e["kind"] == "table"]
    if any("breaks" in t or (t.get("source") or {}).get("kind") == "extraction"
           or any("\n" in w for r in t["cells"] for w in r) for t in tables):
        # A table's parts, a cell of several lines or a data extraction table (docs/adr/1030).
        schema = max(schema, 182)

    rules = [c["rule"] for c in d.get("constraints", {}).get("constraints", [])]
    if any(type(r.get(k)) is dict and r[k]["element"]["kind"] == "arcEdge" for r in rules for k in ("a", "b", "axis")):
        schema = max(schema, 157)

    if any(type(r.get(k)) is dict and r[k]["element"]["kind"] in ("wall", "jamb") for r in rules for k in ("a", "b", "axis")):
        # A constraint naming a wall's line or an opening's jamb (docs/adr/0770 §4).
        schema = max(schema, 137)

    if any(type(r.get(k)) is dict and r[k]["element"]["kind"] == "boundary" for r in rules for k in ("a", "b", "axis")):
        # A constraint naming a boundary edge, a map bond (docs/adr/2580).
        schema = max(schema, 208)
    if any(type(r.get(k)) is dict and r[k]["element"]["kind"] == "grid" for r in rules for k in ("a", "b", "axis")):
        # A constraint naming a grid's line (docs/adr/8049 §2).
        schema = max(schema, 243)
    if any(type(r.get(k)) is dict and r[k]["element"]["kind"] == "columnSide" for r in rules for k in ("a", "b", "axis")):
        # A constraint naming a column's side (docs/adr/8049 §3).
        schema = max(schema, 244)
    if any("decision" in n for n in d["settings"].get("reviewNotes", [])):
        # A review note recording a decision.
        schema = max(schema, 215)
    if d["settings"].get("toolLayers"):
        # The layer each annotation tool draws on (usage review UR-003).
        schema = max(schema, 255)

    if any(e["kind"] == "text" and "labelOf" in e and "labelScale" not in e for e in d["entities"]):
        # A point's name, a text linked without a scale (docs/adr/9314).
        schema = max(schema, 257)

    def built(e):
        if e["kind"] == "wall":
            return any(c.get("wrap") for c in e.get("components", [])) or any(
                k in e.get("joins", {}) for k in ("startPass", "endPass"))
        return e["kind"] == "slab" and "bound" in e

    if any(built(e) for e in d["entities"]) or any(built(e) for b in d.get("blocks", []) for e in b.get("entities", [])) \
            or any(c.get("wrap") for st in d["settings"].get("wallStyles", []) for c in st["components"]):
        # A turning wall component, a node decision, a bound slab (docs/adr/0771).
        schema = max(schema, 138)

    def typed(es):
        for e in es:
            if e["kind"] == "opening" and any(k in e for k in ("typeVersion", "overrides", "build")):
                return True
            src = (e.get("source") or {}) if e["kind"] == "table" else {}
            if src.get("kind") == "schedule" and any(c["field"] in ("roughWidth", "unitWidth", "leafWidth", "clearWidth")
                                                     for c in src.get("columns", [])):
                return True
        return False

    if ((d["settings"].get("arch") or {}).get("openingTypes") or typed(d["entities"])
            or any(typed(b["entities"]) for b in d.get("blocks") or [])):
        # Door and window types, an opening following one or built, a schedule of widths (docs/adr/0772).
        schema = max(schema, 139)

    def programmed(e):
        if e["kind"] == "space":
            return "unit" in e
        src = e.get("source") or e.get("schedule")
        return e["kind"] == "table" and isinstance(src, dict) and any(
            isinstance(c, dict) and c.get("field") in ("unit", "target", "targetDiff") for c in src.get("columns", []))
    if (d["settings"].get("arch", {}).get("program") or any(programmed(e) for e in d["entities"])
            or any(programmed(e) for b in d.get("blocks", []) for e in b.get("entities", []))):
        # The building program, a space's group, a schedule's program field (docs/adr/0773).
        schema = max(schema, 140)
    if any("recipe" in v for v in d["settings"].get("namedViews", [])):
        # A named view's recipe (docs/adr/0774).
        schema = max(schema, 141)
    if (d["settings"].get("arch") or {}).get("modules"):
        # Room modules and their instances (docs/adr/0775).
        schema = max(schema, 142)
    if any("detail" in v.get("recipe", {}) or "crop" in v.get("recipe", {}) for v in d["settings"].get("namedViews", [])):
        # A view recipe's walls' detail or crop (docs/adr/0781).
        schema = max(schema, 143)

    special_fields = ("drum", "overlap", "track", "bothSides", "lip")

    def special(o):
        return (o.get("operation") in ("revolving", "pocket", "folding")
                or any(k in (o.get("build") or {}) for k in special_fields)
                or any(k in special_fields for k in o.get("overrides") or []))

    def special_entity(e):
        if e["kind"] == "opening":
            return special(e)
        src = e.get("source") or {}
        return e["kind"] == "table" and isinstance(src, dict) and src.get("kind") == "schedule" and any(
            c.get("field") in ("operation", "leaves", "drum", "pocket") for c in src.get("columns", []))
    if (any(special(t) for t in (d["settings"].get("arch") or {}).get("openingTypes") or [])
            or any(special_entity(e) for e in d["entities"])
            or any(special_entity(e) for b in d.get("blocks") or [] for e in b.get("entities", []))):
        # Revolving, pocket and folding doors, a sliding door's track and overlap, a schedule of them (docs/adr/0777).
        schema = max(schema, 144)
    if any("unit" in i for m in (d["settings"].get("arch") or {}).get("modules", []) for i in m.get("instances", [])):
        # A module instance's building-program group (docs/adr/0779).
        schema = max(schema, 145)
    if (d["settings"].get("arch") or {}).get("options") or any(
            (v.get("recipe") or {}).get("options") for v in d["settings"].get("namedViews", [])):
        # Design option sets and a view recipe's options (docs/adr/0788; provisional).
        schema = max(schema, 149)
    pg = (d["settings"].get("arch") or {}).get("program") or {}

    def shared(e):
        src = e.get("source") or e.get("schedule")
        return e["kind"] == "table" and isinstance(src, dict) and any(
            isinstance(c, dict) and c.get("field") in ("share", "gross") for c in src.get("columns", []))
    if ("shareRule" in pg or any("shareWeight" in u for u in pg.get("units", []))
            or any(b.get("levels") or any(w.get("levels") for w in b.get("wings", [])) for b in pg.get("buildings", []))
            or any(shared(e) for e in d["entities"]) or any(shared(e) for b in d.get("blocks", []) for e in b.get("entities", []))):
        # The program's shares, a building's or a wing's levels, a schedule's share field (docs/adr/0784).
        schema = max(schema, 147)
    if d["settings"].get("viewTemplates") or any(k in v.get("recipe", {}) for v in d["settings"].get("namedViews", [])
                                                  for k in ("pens", "mono", "template")):
        # View templates, a recipe's pens, black and white or template (docs/adr/0783).
        schema = max(schema, 146)
    def bound(e):
        return (e["kind"] == "wall" and any("materialId" in c for c in e.get("components", []))) or (
            e["kind"] == "slab" and "materialId" in e)
    if ((d["settings"].get("arch") or {}).get("materials") or any(bound(e) for e in d["entities"])
            or any(bound(e) for b in d.get("blocks", []) for e in b.get("entities", []))
            or any("materialId" in c for s in d["settings"].get("wallStyles", []) for c in s.get("components", []))):
        # The project's building materials and the bindings to them (docs/adr/0785).
        schema = max(schema, 148)

    def multi(o):
        return ((o.get("operation") == "slide" and o.get("leaves", 1) > 2) or "tracks" in (o.get("build") or {})
                or "tracks" in (o.get("overrides") or []))

    def multi_entity(e):
        if e["kind"] == "opening":
            return multi(e)
        src = e.get("source") or {}
        return e["kind"] == "table" and isinstance(src, dict) and src.get("kind") == "schedule" and any(
            c.get("field") in ("tracks", "panels") for c in src.get("columns", []))
    if (any(multi(t) for t in (d["settings"].get("arch") or {}).get("openingTypes") or [])
            or any(multi_entity(e) for e in d["entities"])
            or any(multi_entity(e) for b in d.get("blocks") or [] for e in b.get("entities", []))):
        # Three- and four-leaf sliding doors and windows, their tracks, a schedule of them (docs/adr/0792).
        schema = max(schema, 150)

    def unit_schedule(e):
        src = e.get("source") or e.get("schedule")
        return e["kind"] == "table" and isinstance(src, dict) and src.get("kind") == "schedule" and (
            src.get("of") == "units" or "units" in src
            or any(isinstance(c, dict) and c.get("field") in ("unitKind", "building", "wing", "recordedArea",
                                                              "shareWeight") for c in src.get("columns", []))
            or any(k in (src.get("filter") or {}) for k in ("buildings", "wings", "kinds")))
    if any(unit_schedule(e) for e in d["entities"]) or any(unit_schedule(e) for b in d.get("blocks", [])
                                                            for e in b.get("entities", [])):
        # A schedule of the building program's units (docs/adr/0795; provisional number).
        schema = max(schema, 151)
    if any("storey" in mem for m in (d["settings"].get("arch") or {}).get("modules", []) for mem in m.get("members", [])):
        # A module member on a storey above its instance's base level (docs/adr/0796).
        schema = max(schema, 152)

    def slide_more(o):
        b = o.get("build") or {}
        return o.get("operation") == "slide" and ((o.get("leaves") == 3 and b.get("bothSides"))
                                                  or (o.get("leaves") == 2 and "split" in b))
    if (any(e["kind"] == "opening" and slide_more(e) for e in d["entities"])
            or any(e["kind"] == "opening" and slide_more(e) for b in d.get("blocks") or [] for e in b.get("entities", []))
            or any(slide_more(t) for t in (d["settings"].get("arch") or {}).get("openingTypes", []))):
        # An XOX slide and two unequal sliding leaves (docs/adr/0807).
        schema = max(schema, 153)
    if (d["settings"].get("arch") or {}).get("optionCombos") or any(
            "combo" in (v.get("recipe") or {}) for v in d["settings"].get("namedViews", [])):
        # Combinations of design options, a view recipe's combination (docs/adr/0808).
        schema = max(schema, 154)
    if any("storey" in i for m in (d["settings"].get("arch") or {}).get("modules", []) for i in m.get("instances", [])):
        # A module instance holding one storey only (docs/adr/0811).
        schema = max(schema, 155)
    if any(m.get("runs") or any(i.get("runs") for i in m.get("instances", []))
           or any(mem["entity"]["kind"] in ("column", "stair", "ramp", "slab", "polyline") for mem in m.get("members", []))
           for m in (d["settings"].get("arch") or {}).get("modules", [])):
        # A module's columns, stairs, ramps, slabs and room separators, and its kitchen runs (docs/adr/8050).
        schema = max(schema, 245)
    # Architecture data 1–45 (schema 254's module versions): the newest the drawing holds, as each version's data is
    # described (docs/adr/8068 … 8178); a reader refuses a version's data in an older version.
    arch = arch_data_version(d)
    modules = {"arch": uint(arch)} if arch else {}
    if modules:
        schema = max(schema, 254)
        return (head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap(modules)
                + text("version") + uint(schema) + text("document") + cmap(body))
    return root(cmap(body), version=uint(schema))


def schema_of(entities, blocks=None, layers=(), settings=None, has_sheets=False, has_requests=False, has_arrays=False, has_constraints=False, has_dimension_sets=False):
    """The oldest schema that holds the drawing: 53 with associative arrays (docs/adr/0300), 44 with the project's sheet book (docs/adr/0251), 43 with a dimension's references (docs/adr/0249 §4), 42 with the project's address data, 41 with a layer's composition (docs/adr/0226 §3, §4), 40 with an object's
    attachments or a layer's actions or card (docs/adr/0225), 39 with vertex measures, 38 with a raster's
    dataset or its look's edges, 37 with the settings' variables, 35 with a layer's filter, 34 with a layer's time
    setting, a scenario or a scenario layer's base
    layer, 33 with the project's networks, 32 with a layer drawn
    from a map service or one whose objects came from
    a source, or the project's connections, 31 with a point cloud or a raster read from an address, only in the
    drawing, 30 with the project's annotation heights, a dimension style's or a
    dimension's lines, a leader's arrowhead's size or one of the DXF arrowheads, in the drawing or a block definition
    (docs/adr/0205), 29 with a raster, only in the drawing, 28 with the
    survey settings' a priori standard deviations, 27 with the project's topology settings, 26 with a
    layer's fields, 25 with a text along a
    curve, in the drawing or a block definition
    (docs/adr/0196), 24 with a picture, only in the drawing (docs/adr/0192), 23 with a hatch's pattern of families or gradient (a field of theirs) or
    its tie, in the drawing or a block definition (docs/adr/0186), 22 with a table, only in the drawing (docs/adr/0184), 21 with a text or a dimension style or a text's face or a dimension's look,
    in the drawing or a block definition (docs/adr/0183), 20 with a multi-line text's box, line spacing or letter formats, in the
    drawing or a block definition (docs/adr/0182 §1), 19 with layer states (docs/adr/0177 §4), 18 with a text that writes an
    object's label (docs/adr/0175 §4), 17
    with a multi-part polyline or a multi-point object, in the drawing or
    a block definition (docs/adr/0174), 16 with the survey settings' ground height or reduction to the grid,
 15 with their traverse tolerances, 14 with survey settings, 13 with the project's
    own systems or datum choices (docs/adr/0168), 12 with a second coordinate system (docs/adr/0167 §1), 11 with a local
    project's drawing unit (docs/adr/0165 §2), 10 with a layer's own snapping (docs/adr/0163 §4), 9 with one of
    schema 9's dimension kinds, a dimension's mask or a
    slope's elevations, in the drawing or a block definition (docs/adr/0147), 8 with a leader, in the drawing or a
    block definition (docs/adr/0146), 7 with a text's or an attribute definition's alignment, width factor or mask
    (docs/adr/0145), 6 with block definitions (docs/adr/0144), 5 with an area's parts (docs/adr/0143), 4 with a
    vertex elevation (docs/adr/0142), 3 with an object's own line weight (docs/adr/0139), else 2: a drawing without
    any stays as it was, byte for byte."""
    if any((e["kind"] == "grid" and "ends" in e)
           or (e["kind"] == "column" and ("anchor" in e or "legs" in e or e.get("shape") == "lShape")) for e in entities):
        # A gapped grid, an anchored or an L column (docs/adr/0725).
        return 126
    if any(e["kind"] == "stair" and ("heightFromLevel" in e or "post" in e) for e in entities):
        # A stair bound to its level's height, or with a centre post (docs/adr/0724).
        return 125
    if any(e["kind"] == "ramp" and "baseOffset" in e for e in entities):
        # A ramp bound to its level (docs/adr/0723 §2).
        return 124
    if any(e["kind"] == "slab" for e in entities):
        # A slab (docs/adr/0722).
        return 123
    columned = lambda es: any(e["kind"] == "table" and e.get("source", {}).get("kind") == "blocks"  # noqa: E731
                              and e["source"].get("columns") for e in es)
    if columned(entities) or any(columned(b["entities"]) for b in blocks or []):
        # A block schedule's further columns (docs/adr/0721 §4).
        return 122
    levelled = lambda es: any(e["kind"] == "dimension" and "level" in e for e in es)  # noqa: E731
    if levelled(entities) or any(levelled(b["entities"]) for b in blocks or []):
        # A Kot bound to a level (docs/adr/0721 §2).
        return 121
    arch = (settings or {}).get("arch", {})
    if "activeLevel" in arch or "levelView" in arch:
        # The level and view the drawing opens with (docs/adr/0720).
        return 120
    def recessed(es):
        for e in es:
            if e["kind"] == "opening" and (e.get("form") in ("niche", "flue") or "depth" in e or "inset" in e
                                           or e.get("broken") == "tooDeep"):
                return True
            src = (e.get("source") or {}) if e["kind"] == "table" else {}
            if src.get("kind") == "schedule" and any(f in ("niche", "flue") for f in (src.get("filter") or {}).get("forms", [])):
                return True
        return False
    if recessed(entities) or any(recessed(b["entities"]) for b in blocks or []):
        # A niche, a flue, an opening too deep for its wall, a schedule of niches (docs/adr/0719).
        return 119
    crossed = lambda es: any(e["kind"] == "dimension" and e.get("refs", {}).get("rule") == "cross" for e in es)  # noqa: E731
    if crossed(entities) or any(crossed(b["entities"]) for b in blocks or []):
        # A dimension along a cut (docs/adr/0711).
        return 118
    if any(e["kind"] == "stair" and "bulges" in e for e in entities):
        # A curved stair (docs/adr/0709).
        return 117
    if any(e["kind"] == "space" and e.get("void") for e in entities):
        # A space that is a void (docs/adr/0708).
        return 116
    if any(e["kind"] in ("stair", "ramp") and "railings" in e for e in entities):
        # A stair's or a ramp's railings (docs/adr/0705).
        return 115
    if has_dimension_sets == 114:
        # A recipe's edge (docs/adr/0700).
        return 114
    if has_dimension_sets:
        return 113
    if any((settings or {}).get("arch", {}).get(key) for key in ("spaceNames", "spaceUsages", "spaceNumberPrefixes")):
        return 112
    if any("spaceSeparator" in e for e in entities) or any("spaceSeparator" in e for b in (blocks or []) for e in b["entities"]):
        return 111
    if any(e["kind"] == "space" and ("sources" in e or e.get("broken")=="sourceUnavailable") for e in entities):
        return 110
    if any(e["kind"] == "space" and e.get("scope", "project") != "project" for e in entities):
        return 109
    if any(e["kind"] == "space" and (e.get("columns", "ignore") != "ignore" or e.get("broken") in ("noFreeArea", "invalidBoundarySource")) for e in entities):
        return 108
    # Schema 107: a layer field whose values do not leave the drawing.
    def withheld(nodes):
        return any(any("withheld" in f for f in n.get("fields", [])) or withheld(n.get("children", [])) for n in nodes)
    if withheld(layers):
        return 107
    # Schema 106: a layer's derivation record.
    def described(nodes):
        return any("derivation" in n or described(n.get("children", [])) for n in nodes)
    if described(layers):
        return 106
    # Schema 104: a layer field of a kind of its own.
    def wide(nodes):
        return any(any(f["kind"] in WIDE_KINDS for f in n.get("fields", [])) or wide(n.get("children", []))
                   for n in nodes)
    if wide(layers):
        return 104
    # Schema 103: a raster showing a GeoPackage tile table.
    if any(e["kind"] == "raster" and "tiles" in e for e in entities):
        return 103
    # Schema 102 (docs/adr/0622 §5): a layer's type, the project's Otomatik seçim.
    def typed(nodes):
        return any("geometry" in n or typed(n.get("children", [])) for n in nodes)
    if "autoSelect" in (settings or {}) or typed(layers):
        return 102
    # Schema 100 (docs/adr/0594 §1): a georeference record's targets' system as a definition.
    if any(e["kind"] == "raster" and "crs" in e.get("georef", {}) for e in entities):
        return 100
    if "mapSrid" in (settings or {}):
        return 98
    # Schema 88: a raster's georeference record.
    if any(e["kind"] == "raster" and "georef" in e for e in entities):
        return 88
    # Schema 86 (docs/adr/0519 §1): what the elevations are, the coordinates' epoch.
    if "heights" in (settings or {}) or "coordinateEpoch" in (settings or {}):
        return 86
    # Schema 85 (docs/adr/0351): an insert's clipping, a PDF underlay's page or look.
    clipped = lambda es: any(e["kind"] == "insert" and "clipping" in e for e in es)  # noqa: E731
    if clipped(entities) or any(clipped(b["entities"]) or "page" in b.get("xref", {}) or "underlay" in b.get("xref", {})
                                for b in blocks or []):
        return 85
    # Schema 84 (docs/adr/0349 §1): the external references' search paths.
    if (settings or {}).get("xrefPaths"):
        return 84
    # Schema 83 (docs/adr/0348): an external reference.
    if any("xref" in b for b in blocks or []):
        return 83
    # Schema 82 (docs/adr/0346): the project's phase view.
    if "phaseView" in (settings or {}).get("arch", {}):
        return 82
    # Schema 81 (docs/adr/0345): a view mark, or a named view with its own id.
    if any(e["kind"] == "viewmark" for e in entities) or any("id" in v for v in (settings or {}).get("namedViews", [])):
        return 81
    # Schema 80 (docs/adr/0344): a tag, or a schedule of the drawing's objects.
    if any(e["kind"] == "tag" or (e["kind"] == "table" and e.get("source", {}).get("kind") == "schedule") for e in entities):
        return 80
    # Schema 79 (docs/adr/0343): a grid, a column, a stair or a ramp.
    if any(e["kind"] in ("grid", "column", "stair", "ramp") for e in entities):
        return 79
    # Schema 78 (docs/adr/0342): a space, or the project's space method.
    if any(e["kind"] == "space" for e in entities) or "spaceMethod" in (settings or {}).get("arch", {}):
        return 78
    # Schema 77 (docs/adr/0341): an opening.
    if any(e["kind"] == "opening" for e in entities):
        return 77
    # Schema 76 (docs/adr/0340): a wall's joins or cleanup, a wall component's priority.
    def ranked(cs):
        return any("priority" in c for c in cs)
    if any(e["kind"] == "wall" and ("joins" in e or "cleanup" in e or ranked(e.get("components", []))) for e in entities) \
            or any(ranked(st["components"]) for st in (settings or {}).get("wallStyles", [])):
        return 76
    # Schema 75 (docs/adr/0339): a wall, a wall style or the architectural settings.
    if any(e["kind"] == "wall" for e in entities) or "wallStyles" in (settings or {}) or "arch" in (settings or {}):
        return 75
    # Schema 73 (docs/adr/0334): constraints or parameters.
    if has_constraints:
        return 73
    def snaps(nodes):
        return any("snap" in n or snaps(n["children"]) for n in nodes)

    def line_parts(es):
        return any(e["kind"] in ("polyline", "point") and "parts" in e for e in es)

    def paragraphs(es):
        return any(e["kind"] == "text" and any(k in e for k in ("boxWidth", "lineSpacing", "runs")) for e in es)

    face = ("textStyle", "font", "bold", "italic", "oblique")
    look = ("dimStyle", "arrow", "arrowSize", "extOffset", "extBeyond", "textGap", "textPlace", "decimals", "unit", "prefix", "suffix", "font")

    def styled(es):
        return any(
            (e["kind"] == "text" and any(k in e for k in face)) or (e["kind"] == "dimension" and any(k in e for k in look)) for e in es
        )

    def patterned(es):
        defined = ("name", "scale", "lines", "gradient")
        return any(
            e["kind"] == "hatch" and ("assoc" in e or e["pattern"]["type"] in ("pattern", "gradient") or any(k in e["pattern"] for k in defined))
            for e in es
        )

    def schemas(nodes):
        return any("fields" in n or schemas(n["children"]) for n in nodes)

    def annotated(es):
        return any(
            (e["kind"] == "dimension" and any(k in e for k in DIMENSION_LINES))
            or (e["kind"] == "leader" and ("arrowSize" in e or e.get("arrow") in LEADER_ARROWS_30))
            for e in es
        )

    def measured(es):
        return any(any(k in e for k in ("ma", "mb", "ms")) or any("ms" in pt for pt in e.get("parts", []) if e["kind"] == "polyline") for e in es)

    def composed(nodes):
        return any("compose" in n or composed(n["children"]) for n in nodes)

    # Schema 56 (docs/adr/0313): a line type with a pattern, a line type scale, a pattern named by a layer, a state's
    # style or an object.
    def line_patterned(nodes):
        return any("linePattern" in n.get("style", {}) or line_patterned(n.get("children", [])) for n in nodes)

    # Schema 72: a layer field's stable id, its several values, days and times, a range's left-out ends, a unit, a
    # retired or described value.
    def keyed(nodes):
        return any(any("id" in f or f.get("multiple") or f["kind"] in ("datetime", "time")
                       or any(c.get("retired") or "description" in c for c in f.get("values", []))
                       or any(k in f for k in ("minExclusive", "maxExclusive", "unit"))
                       for f in n.get("fields", []))
                   or keyed(n.get("children", [])) for n in nodes)

    if keyed(layers):
        return 72
    # Schema 71 (docs/adr/0331): the project's hatch patterns, a pattern's own origin, an annotative hatch.
    def extras(es):
        return any(e["kind"] == "hatch" and ("origin" in e["pattern"] or "annotative" in e) for e in es)
    if (settings or {}).get("hatchPatterns") or extras(entities) or any(extras(b["entities"]) for b in blocks or []):
        return 71
    # Schema 70 (docs/adr/0329 §3): a face's tie closed across gaps.
    if any(e["kind"] == "hatch" and "gap" in e.get("assoc", {}) for e in entities):
        return 70
    # Schema 69 (docs/adr/0328): a hatch's exact boundary or a face's tie.
    def bounded(es):
        return any(e["kind"] == "hatch" and ("boundary" in e or "bounds" in e.get("assoc", {})) for e in es)
    if bounded(entities) or any(bounded(b["entities"]) for b in blocks or []):
        return 69
    # Schema 68 (docs/adr/0327): a table's styles, formulas, fields, linked file or block schedule.
    def tabled(es):
        def linked(src):
            return src["kind"] == "blocks" or (src["kind"] == "file" and (any(k in src for k in ("path", "digest", "copy")) or src.get("overrides", "keep") != "keep"))
        return any(e["kind"] == "table" and (any(k in e for k in ("styles", "formulas", "fields")) or ("source" in e and linked(e["source"]))) for e in es)
    if tabled(entities):
        return 68
    # Schema 67 (docs/adr/0326): a leader's arms, tip, blocks or style, or the leader styles.
    multi = lambda es: any(e["kind"] == "leader" and any(k in e for k in ("arms", "tip", "blocks", "leaderStyle")) for e in es)  # noqa: E731
    if multi(entities) or any(multi(b["entities"]) for b in blocks or []) or (settings or {}).get("leaderStyles"):
        return 67
    # Schema 66 (docs/adr/0325): a text's fields.
    fielded = lambda es: any(e["kind"] == "text" and "fields" in e for e in es)  # noqa: E731
    if fielded(entities) or any(fielded(b["entities"]) for b in blocks or []):
        return 66
    # Schema 65 (docs/adr/0324): a text's layout or a stacked fraction.
    laid = lambda es: any(e["kind"] == "text" and ("layout" in e or any(r.get("script") == "stack" for r in e.get("runs", []))) for e in es)  # noqa: E731
    if laid(entities) or any(laid(b["entities"]) for b in blocks or []):
        return 65
    # Schema 64 (docs/adr/0323): an annotative text, dimension or leader.
    scaled = lambda es: any(e["kind"] in ("text", "dimension", "leader") and "annotative" in e for e in es)  # noqa: E731
    if scaled(entities) or any(scaled(b["entities"]) for b in blocks or []):
        return 64
    # Schema 63 (docs/adr/0322 §5): a text's or a dimension's overrides.
    overridden = lambda es: any(e["kind"] in ("text", "dimension") and e.get("overrides") for e in es)  # noqa: E731
    if overridden(entities) or any(overridden(b["entities"]) for b in blocks or []):
        return 63
    # Schema 62 (docs/adr/0322): a centre mark, an axis or a level, or the pair rule.
    marked = lambda es: any(e["kind"] == "dimension" and (e.get("style") in SCHEMA_62_STYLES or e.get("refs", {}).get("rule") == "pair") for e in es)  # noqa: E731
    if marked(entities) or any(marked(b["entities"]) for b in blocks or []):
        return 62
    # Schema 61 (docs/adr/0321): a dimension's options, moved value or breaks, or a dimension style's options.
    optioned = lambda es: any(e["kind"] == "dimension" and any(k in e for k in ("options", "textShift", "breaks")) for e in es)  # noqa: E731
    if (optioned(entities) or any(optioned(b["entities"]) for b in blocks or [])
            or any("options" in st for st in (settings or {}).get("dimensionStyles", []))):
        return 61
    # Schema 60 (docs/adr/0320 §1): a dimension's references' rule.
    if any(e["kind"] == "dimension" and "rule" in e.get("refs", {}) for e in entities):
        return 60
    # Schema 59 (docs/adr/0318): a block's dynamic part or an insert's parameter values.
    valued = lambda es: any(e["kind"] == "insert" and "parameters" in e for e in es)  # noqa: E731
    if valued(entities) or any("dynamic" in b or valued(b["entities"]) for b in blocks or []):
        return 59
    # Schema 58 (docs/adr/0317 §1, §4): an attribute's option, an insert's moved attribute or a block's card.
    options = ("invisible", "constant", "verify", "preset", "movable", "multiline", "boxWidth", "field")
    placed = lambda es: any(e["kind"] == "insert" and "attributePlaces" in e for e in es)  # noqa: E731
    if placed(entities) or any("card" in b or placed(b["entities"]) or any(k in a for a in b.get("attributes", []) for k in options)
                               for b in blocks or []):
        return 58
    # Schema 57 (docs/adr/0315 §3, §4): an insert's own y factor, of the drawing or of a definition, or a block's unit.
    stretched = lambda es: any(e["kind"] == "insert" and "yScale" in e for e in es)  # noqa: E731
    if stretched(entities) or any("units" in b or stretched(b["entities"]) for b in blocks or []):
        return 57
    named_pattern = lambda es: any("linePattern" in e for e in es)  # noqa: E731
    s_ = settings or {}
    if ("lineTypes" in s_ or "lineTypeScale" in s_ or line_patterned(layers)
            or any("linePattern" in n.get("style", {}) for st in s_.get("layerStates", []) for n in st["nodes"])
            or named_pattern(entities) or any(named_pattern(b["entities"]) for b in blocks or [])):
        return 56
    # Schema 55 (docs/adr/0311): a frozen node, or a layer state keeping freezes and printing.
    def frozen(nodes):
        return any(n.get("frozen") is True or frozen(n["children"]) for n in nodes)

    if frozen(layers) or any("frozen" in n or "plot" in n for st in (settings or {}).get("layerStates", []) for n in st["nodes"]):
        return 55
    # Schema 54 (docs/adr/0310): an area's mask, a block definition's too.
    masked = lambda es: any("wipeout" in e for e in es)  # noqa: E731
    if masked(entities) or any(masked(b["entities"]) for b in blocks or []):
        return 54
    # Schema 53 (docs/adr/0300): an associative array.
    if has_arrays:
        return 53
    # Schema 52 (docs/adr/0285): a named view.
    if settings and "namedViews" in settings:
        return 52
    # Schema 51 (docs/adr/0263): a dimension's reference along an edge or inside a block.
    def extended(r):
        return r["place"]["kind"] == "along" or "path" in r

    if any(e["kind"] == "dimension" and any(extended(r) for r in e.get("refs", {}).values()) for e in entities):
        return 51
    # Schema 50 (docs/adr/0262): a drawing in inches or feet, or a length style.
    if settings and (settings.get("drawingUnit") in ("in", "ft") or "lengthStyle" in settings):
        return 50
    # Schema 49 (docs/adr/0261): the current UCS or a named one.
    if settings and ("ucs" in settings or "namedUcs" in settings):
        return 49
    # Schema 48 (docs/adr/0260): an object's look, a block definition's too, or a layer not printed.
    looked = lambda es: any(k in e for e in es for k in ("lineType", "lineTypeScale", "transparency", "order", "byLayer"))  # noqa: E731

    def unprinted(nodes):
        return any(n.get("plot") is False or unprinted(n["children"]) for n in nodes)

    if looked(entities) or any(looked(b["entities"]) for b in blocks or []) or unprinted(layers):
        return 48
    # Schema 47 (docs/adr/0259): a NURBS curve, a block definition's too.
    def curved(es):
        return any(e["kind"] == "nurbs" for e in es)

    if curved(entities) or any(curved(b["entities"]) for b in blocks or []):
        return 47
    # Schema 46 (docs/adr/0258): a closed or a wide polyline, a block definition's too.
    def extras(es):
        return any(e["kind"] == "polyline" and ("closed" in e or "widths" in e) for e in es)

    if extras(entities) or any(extras(b["entities"]) for b in blocks or []):
        return 46
    if has_requests:
        return 45
    if has_sheets:
        return 44
    if any(e["kind"] == "dimension" and "refs" in e for e in entities):
        return 43
    if composed(layers):
        return 41
    if any("attachments" in e for e in entities):
        return 40
    if measured(entities) or any(measured(b["entities"]) for b in blocks or []):
        return 39
    if any(e["kind"] == "raster" and ("dataset" in e or "edges" in e["style"]) for e in entities):
        return 38
    if settings and "variables" in settings:
        return 37
    if any(e["kind"] == "pointcloud" or (e["kind"] == "raster" and "url" in e) for e in entities):
        return 31
    if settings and ("annotation" in settings or any(k in st for st in settings.get("dimensionStyles", []) for k in DIMENSION_LINES)):
        return 30
    if annotated(entities) or any(annotated(b["entities"]) for b in blocks or []):
        return 30
    if any(e["kind"] == "raster" for e in entities):
        return 29
    if schemas(layers):
        return 26
    if any(e["kind"] == "text" and "path" in e for e in [*entities, *(x for b in blocks or [] for x in b["entities"])]):
        return 25
    if any(e["kind"] == "image" for e in entities):
        return 24
    if patterned(entities) or any(patterned(b["entities"]) for b in blocks or []):
        return 23
    if any(e["kind"] == "table" for e in entities):
        return 22
    if settings and (settings.get("textStyles") or settings.get("dimensionStyles")):
        return 21
    if styled(entities) or any(styled(b["entities"]) for b in blocks or []):
        return 21
    if paragraphs(entities) or any(paragraphs(b["entities"]) for b in blocks or []):
        return 20
    if settings and settings.get("layerStates"):
        return 19
    # A block definition's texts have no link (their objects have no persistent ids).
    if any(e["kind"] == "text" and ("labelOf" in e or "labelScale" in e) for e in entities):
        return 18
    if line_parts(entities) or any(line_parts(b["entities"]) for b in blocks or []):
        return 17
    if settings and any(k in settings for k in ("customCrs", "secondCustomCrs", "datumTransforms")):
        return 13
    if settings and "secondSrid" in settings:
        return 12
    if settings and "drawingUnit" in settings:
        return 11
    if snaps(layers):
        return 10

    def new_dimensions(es):
        return any(
            e["kind"] == "dimension" and (e.get("style") in SCHEMA_9_STYLES or any(k in e for k in ("mask", "za", "zb")))
            for e in es
        )

    if new_dimensions(entities) or any(new_dimensions(b["entities"]) for b in blocks or []):
        return 9
    if any(e["kind"] == "leader" for e in entities) or any(e["kind"] == "leader" for b in blocks or [] for e in b["entities"]):
        return 8
    extras = ("align", "widthFactor", "mask")

    def texts(es):
        return any(e["kind"] == "text" and any(k in e for k in extras) for e in es)

    if texts(entities) or any(texts(b["entities"]) or any(k in a for a in b.get("attributes", []) for k in extras) for b in blocks or []):
        return 7
    if blocks:
        return 6

    def elevated(e):
        holes = e.get("holes", []) if e["kind"] == "polygon" else []
        return any(k in e for k in ("za", "zb", "zs")) or any("zs" in h for h in holes)

    if any(e["kind"] == "polygon" and "parts" in e for e in entities):
        return 5
    if any(elevated(e) for e in entities):
        return 4
    return 3 if any("lineWeight" in e for e in entities) else 2


def root(document_bytes, version=b"\x02"):
    """The payload's top map: format, version, document (already in canonical order)."""
    return head(5, 3) + text("format") + text("kentos.document") + text("version") + version + text("document") + document_bytes


# ── Container (spec §3) ─────────────────────────────────────────────────


def container(payload, *, major=2, minor=0, min_reader=0, encoding=1, codec=0, flags=0, extensions=(), payload_length=None, decoded_length=None):
    ext = b"".join(bytes([len(n)]) + n.encode("ascii") for n in extensions)
    header = (
        MAGIC
        + bytes([major, minor, min_reader])
        + (36 + len(ext)).to_bytes(2, "little")
        + bytes([encoding, codec])
        + (len(payload) if payload_length is None else payload_length).to_bytes(8, "little")
        + (len(payload) if decoded_length is None else decoded_length).to_bytes(8, "little")
        + flags.to_bytes(2, "little")
        + len(extensions).to_bytes(2, "little")
        + ext
    )
    body = header + payload
    return body + hashlib.sha256(body).digest()


# ── The drawings ────────────────────────────────────────────────────────


def load(name):
    return json.loads((DIR / name).read_text("utf-8"))


def migrated():
    """fixtures/document/v1/sample.json opened (derived ids, ADR 0014) and saved as v2: its content in the contract's JSON form."""
    v1 = json.loads((ROOT / "fixtures/document/v1/sample.json").read_text("utf-8"))
    ids = json.loads((ROOT / "fixtures/document/v1/identity/expected.json").read_text("utf-8"))["cases"][0]
    assert ids["name"] == "sample"
    assert [e["id"] for e in v1["entities"]] == [e["id"] for e in ids["entities"]] == list(range(1, len(v1["entities"]) + 1))

    def typed(v, fields_):
        # The v1 JSON writes whole floats as integers ("plotScale": 1000); the contract reads them as float64.
        return {k: (float(x) if k in fields_ else x) for k, x in v.items()}

    def layer_(n):
        style = typed(n["style"], {"lineWeight"})
        if "point" in style:
            style["point"] = typed(style["point"], {"size"})
        return {**n, "style": style, "children": [layer_(c) for c in n["children"]]}

    floats_ = {"z", "r", "a0", "a1", "ratio", "t0", "t1", "height", "rotation", "offset", "angle"}

    def entity_(e):
        out = {}
        for k, v in e.items():
            if k in ("p", "a", "b", "c", "major", "dir"):
                v = {"x": float(v["x"]), "y": float(v["y"])}
            elif k in ("pts", "ring"):
                v = [{"x": float(p["x"]), "y": float(p["y"])} for p in v]
            elif k == "bulges":
                v = [float(x) for x in v]
            elif k == "holes" and e["kind"] == "polygon":
                v = [{**r, "pts": [{"x": float(p["x"]), "y": float(p["y"])} for p in r["pts"]], **({"bulges": [float(x) for x in r["bulges"]]} if "bulges" in r else {})} for r in v]
            elif k == "holes":
                v = [[{"x": float(p["x"]), "y": float(p["y"])} for p in r] for r in v]
            elif k == "pattern":
                v = typed(v, {"angle", "spacing"})
            elif k in floats_:
                v = float(v)
            out[k] = v
        return out

    settings = typed(v1["settings"], {"plotScale"})
    # The former Hibrit mode is a project type not asked yet: not written (docs/adr/0165 §1).
    if settings.get("workspace") == "hybrid":
        del settings["workspace"]
    return {
        "format": "kentos.document",
        "version": 2,
        "name": v1["name"],
        "settings": settings,
        "origin": {"x": float(v1["origin"]["x"]), "y": float(v1["origin"]["y"])},
        "homeView": {k: float(x) for k, x in v1["homeView"].items()},
        "layers": [layer_(n) for n in v1["layers"]],
        "activeLayer": v1["activeLayer"],
        "entities": [entity_(e) for e in v1["entities"]],
        "uids": [e["uid"] for e in ids["entities"]],
        "styles": v1["styles"],
        "projectId": ids["project"],
        "migratedFrom": {"format": "kentos.document", "version": 1, "sourceSha256": ids["sourceSha256"]},
    }


def json_text(v):
    return json.dumps(v, ensure_ascii=False, indent=2) + "\n"


# ── Broken files: each breaks exactly one rule ──────────────────────────


def minimal_parts(content):
    """The minimal drawing's document map as {key: encoded value}, to break one entry at a time."""
    d = content
    return {
        "name": text(d["name"]),
        "layers": array([layer(n) for n in d["layers"]]),
        "origin": point(d["origin"]),
        "styles": cmap({"items": array([]), "categories": array([])}),
        "entities": array([entity(e, u, i) for i, (e, u) in enumerate(zip(d["entities"], d["uids"]))]),
        "settings": settings(d["settings"]),
        "activeLayer": text(d["activeLayer"]),
    }


def with_parts(parts):
    return root(cmap(parts))


def broken(minimal_content, minimal_file):
    m = minimal_content
    files = {}
    good = minimal_file
    payload = document(m)

    # The container.
    files["bad-magic.kcad"] = b"\x88" + good[1:]
    files["line-endings.kcad"] = good[:5] + b"\n\x1a\n" + good[9:]
    files["empty.kcad"] = b""
    files["signature-only.kcad"] = good[:7]
    files["header-only.kcad"] = good[:20]
    files["truncated.kcad"] = good[:-10]
    files["trailing-data.kcad"] = good + b"\x00"
    flipped = bytearray(good)
    flipped[36 + 20] ^= 0x01
    files["bad-hash.kcad"] = bytes(flipped)
    files["major-3.kcad"] = container(payload, major=3)
    files["newer-minor.kcad"] = container(payload, minor=1, min_reader=1)
    files["flags.kcad"] = container(payload, flags=1)
    files["unknown-encoding.kcad"] = container(payload, encoding=2)
    files["unknown-codec.kcad"] = container(payload, codec=1)
    files["decoded-length.kcad"] = container(payload, decoded_length=len(payload) + 1)
    files["unknown-extension.kcad"] = container(payload, extensions=("kentos.blocks",))
    files["too-large.kcad"] = container(payload, payload_length=(1 << 30) + 1)

    # The CBOR profile.
    parts = minimal_parts(m)
    files["duplicate-key.kcad"] = container(head(5, 3) + text("format") + text("kentos.document") + text("format") + text("kentos.document") + text("document") + cmap(parts))
    files["unsorted-keys.kcad"] = container(root(raw_map([(text("layers"), parts["layers"]), (text("name"), parts["name"])] + [(text(k), parts[k]) for k in ("origin", "styles", "entities", "settings", "activeLayer")])))
    deep = array([])
    for _ in range(70):
        deep = array([deep])
    files["too-deep.kcad"] = container(with_parts({**parts, "styles": cmap({"items": array([deep]), "categories": array([])})}))
    files["too-long.kcad"] = container(with_parts({**parts, "styles": cmap({"items": b"\x9a\x01\x00\x00\x01" + b"\xf6" * 8, "categories": array([])})}))
    files["too-long-text.kcad"] = container(with_parts({**parts, "name": b"\x7a\x01\x00\x00\x01" + b"a" * 8}))
    files["array-past-end.kcad"] = container(with_parts({**parts, "styles": cmap({"items": b"\x99\xff\xff", "categories": array([])})}))
    files["truncated-cbor.kcad"] = container(payload[:-3])
    files["trailing-cbor.kcad"] = container(payload + b"\x00")
    files["non-shortest-int.kcad"] = container(root(cmap(parts), version=b"\x18\x02"))
    files["non-shortest-length.kcad"] = container(with_parts({**parts, "name": b"\x78\x04" + "Boş".encode("utf-8")}))
    files["narrow-float.kcad"] = container(with_parts({**parts, "origin": array([b"\xfa" + struct.pack(">f", 500000.5), f64(4400000.0)])}))
    files["half-float.kcad"] = container(with_parts({**parts, "origin": array([b"\xf9\x3c\x00", f64(4400000.0)])}))
    files["nan.kcad"] = container(with_parts({**parts, "origin": array([b"\xfb\x7f\xf8\x00\x00\x00\x00\x00\x00", f64(4400000.0)])}))
    files["infinity.kcad"] = container(with_parts({**parts, "origin": array([f64(500000.0), b"\xfb\x7f\xf0\x00\x00\x00\x00\x00\x00"])}))
    files["indefinite.kcad"] = container(with_parts({**parts, "entities": b"\x9f\xff"}))
    tagged = cmap({"uid": b"\xd8\x25" + blob(uid_bytes(m["uids"][0])), "attrs": cmap({}), "layerId": text("0"), "p": point(m["entities"][0]["p"])})
    files["tag.kcad"] = container(with_parts({**parts, "entities": array([cmap({"point": tagged})])}))
    files["undefined.kcad"] = container(with_parts({**parts, "styles": cmap({"items": array([b"\xf7"]), "categories": array([])})}))
    files["reserved-info.kcad"] = container(with_parts({**parts, "styles": cmap({"items": array([b"\x1c"]), "categories": array([])})}))
    files["invalid-utf8.kcad"] = container(with_parts({**parts, "name": b"\x62\xc3\x28"}))
    files["non-text-key.kcad"] = container(with_parts({**parts, "styles": cmap({"items": array([head(5, 1) + b"\x01" + b"\xf6"]), "categories": array([])})}))

    # The document schema.
    files["wrong-format.kcad"] = container(head(5, 3) + text("format") + text("kentos.style") + text("version") + b"\x02" + text("document") + cmap(parts))
    files["schema-version-258.kcad"] = container(root(cmap(parts), version=uint(258)))
    # Schema 254's module versions (docs/adr/8054 §10): `modules` before `version`, refused before the document when
    # this build does not know a module's version, the module or an extension's data.
    def with_modules(modules, version):
        return head(5, 4) + text("format") + text("kentos.document") + text("modules") + modules + text("version") + version + text("document") + cmap(parts)
    files["modules-in-schema-253.kcad"] = container(with_modules(cmap({"arch": uint(1)}), uint(253)))
    files["modules-arch-newer.kcad"] = container(with_modules(cmap({"arch": uint(4000)}), uint(254)))
    files["modules-unknown-module.kcad"] = container(with_modules(cmap({"rail": uint(1)}), uint(254)))
    files["modules-extension.kcad"] = container(with_modules(cmap({"ext": cmap({"mezarlik-bs": uint(1)})}), uint(254)))
    files["modules-empty.kcad"] = container(with_modules(cmap({}), uint(254)))
    files["modules-zero.kcad"] = container(with_modules(cmap({"arch": uint(0)}), uint(254)))
    files["unknown-field.kcad"] = container(with_parts({**parts, "extra": text("?")}))
    files["missing-field.kcad"] = container(with_parts({k: v for k, v in parts.items() if k != "activeLayer"}))
    files["int-for-float.kcad"] = container(with_parts({**parts, "settings": cmap({**{k: v for k, v in settings_parts(m["settings"]).items()}, "plotScale": uint(1000)})}))
    one = m["entities"][0]
    body = {"attrs": cmap({k: text(v) for k, v in one["attrs"].items()}), "layerId": text(one["layerId"]), "p": point(one["p"])}
    files["short-uid.kcad"] = container(with_parts({**parts, "entities": array([cmap({"point": cmap({**body, "uid": blob(bytes(range(1, 16)))})})])}))
    files["nil-uid.kcad"] = container(with_parts({**parts, "entities": array([cmap({"point": cmap({**body, "uid": blob(bytes(16))})})])}))
    same = cmap({"point": cmap({**body, "uid": blob(uid_bytes(m["uids"][0]))})})
    files["duplicate-uid.kcad"] = container(with_parts({**parts, "entities": array([same, same])}))
    # An object's own line weight is schema 3's: in schema 2 it is an unknown field; beyond 0…100 mm a bad value.
    weighed = cmap({"point": cmap({**body, "uid": blob(uid_bytes(m["uids"][0])), "lineWeight": f64(0.35)})})
    files["line-weight-in-schema-2.kcad"] = container(with_parts({**parts, "entities": array([weighed])}))
    heavy = cmap({"point": cmap({**body, "uid": blob(uid_bytes(m["uids"][0])), "lineWeight": f64(100.5)})})
    files["line-weight-too-heavy.kcad"] = container(root(cmap({**parts, "entities": array([heavy])}), version=b"\x03"))
    # Vertex elevations are schema 4's (docs/adr/0142): in schema 2 or 3 they are unknown fields. `zs` has one entry per
    # vertex, a finite float or `null`; a line's end without an elevation has no key, so `null` there is a wrong type.
    common = {"attrs": cmap({}), "layerId": text(one["layerId"]), "uid": blob(uid_bytes(m["uids"][0]))}

    def line(**extra):
        ends = {"a": point(one["p"]), "b": point({"x": one["p"]["x"] + 10.0, "y": one["p"]["y"]})}
        return cmap({"line": cmap({**common, **ends, **extra})})

    def path(kind, vertices, **extra):
        pts = array([point({"x": one["p"]["x"] + i, "y": one["p"]["y"]}) for i in range(vertices)])
        return cmap({kind: cmap({**common, "pts": pts, **extra})})

    def in_schema(n, entity_bytes):
        return container(root(cmap({**parts, "entities": array([entity_bytes])}), version=uint(n)))

    nan, infinity = b"\xfb\x7f\xf8" + bytes(5), b"\xfb\xff\xf0" + bytes(5)
    square_line = lambda dx: array([point({"x": one["p"]["x"] + dx + x, "y": one["p"]["y"]}) for x in (0, 1)])
    files["elevation-in-schema-2.kcad"] = in_schema(2, line(za=f64(105.25)))
    files["elevation-in-schema-3.kcad"] = in_schema(3, path("polyline", 3, zs=elevations([101.5, None, 103.25])))
    files["elevation-wrong-length.kcad"] = in_schema(4, path("polyline", 3, zs=elevations([101.5, 103.25])))
    hole = cmap({"pts": array([point({"x": one["p"]["x"] + i, "y": one["p"]["y"] + 1.0}) for i in range(3)]), "zs": elevations([1.0, 2.0, 3.0, 4.0])})
    files["hole-elevation-wrong-length.kcad"] = in_schema(4, path("polygon", 4, holes=array([hole])))
    files["elevation-nan.kcad"] = in_schema(4, path("polyline", 3, zs=array([f64(101.5), nan, f64(103.25)])))
    files["elevation-infinity.kcad"] = in_schema(4, line(zb=infinity))
    files["elevation-int.kcad"] = in_schema(4, path("polyline", 3, zs=array([f64(101.5), uint(102), f64(103.25)])))
    files["line-elevation-null.kcad"] = in_schema(4, line(za=b"\xf6"))
    # Vertex measures are schema 39's: in schema 38 unknown fields; an area has none (an unknown
    # field there); `ms` has one entry per vertex, a line's end without one no key, as the elevations.
    files["measures-in-schema-38.kcad"] = in_schema(38, line(ma=f64(0.0), mb=f64(10.0)))
    files["measures-in-polygon.kcad"] = in_schema(39, path("polygon", 4, ms=elevations([0.0, 1.0, 2.0, 3.0])))
    files["measure-wrong-length.kcad"] = in_schema(39, path("polyline", 3, ms=elevations([0.0, 1.0])))
    files["line-measure-null.kcad"] = in_schema(39, line(mb=b"\xf6"))
    files["part-measure-wrong-length.kcad"] = in_schema(39, path("polyline", 3, parts=array([cmap({"pts": square_line(5), "ms": elevations([1.0])})])))
    # Attachments are schema 40's (docs/adr/0225 §1): in schema 39 an unknown field; an empty list is not written; each
    # has its name and exactly one source, an address is http or https; the contract's rules broken one at a time.
    attached = lambda xs, n=40: in_schema(n, cmap({"point": cmap({**common, "p": point(one["p"]), "attachments": array(xs)})}))
    tapu = cmap({"name": text("Tapu"), "file": text("belgeler/101-5.pdf")})
    files["attachments-in-schema-39.kcad"] = attached([tapu], 39)
    files["attachments-empty.kcad"] = attached([])
    files["attachment-two-sources.kcad"] = attached([cmap({"name": text("Tapu"), "file": text("a.pdf"), "url": text("https://a.org/a.pdf")})])
    files["attachment-no-source.kcad"] = attached([cmap({"name": text("Tapu")})])
    files["attachment-without-name.kcad"] = attached([cmap({"file": text("a.pdf")})])
    files["attachment-name-blank.kcad"] = attached([cmap({"name": text(" "), "file": text("a.pdf")})])
    files["attachment-ftp.kcad"] = attached([cmap({"name": text("Tapu"), "url": text("ftp://a.org/a.pdf")})])
    files["attachment-note-control.kcad"] = attached([cmap({"name": text("Tapu"), "file": text("a.pdf"), "note": text("a\tb")})])
    files["attachment-unknown-field.kcad"] = attached([cmap({"name": text("Tapu"), "file": text("a.pdf"), "size": uint(10)})])
    # An area's parts are schema 5's (docs/adr/0143): in schema 4 an unknown field, on a polyline too; a part's `zs`
    # has one entry per vertex, as the area's own.
    square = lambda dx: array([point({"x": one["p"]["x"] + dx + x, "y": one["p"]["y"] + y}) for x, y in ((0, 0), (1, 0), (1, 1), (0, 1))])
    files["parts-in-schema-4.kcad"] = in_schema(4, path("polygon", 4, parts=array([cmap({"pts": square(5)})])))
    files["parts-on-polyline.kcad"] = in_schema(5, path("polyline", 3, parts=array([cmap({"pts": square(5)})])))
    files["part-elevation-wrong-length.kcad"] = in_schema(5, path("polygon", 4, parts=array([cmap({"pts": square(5), "zs": elevations([1.0, 2.0])})])))
    files["part-without-points.kcad"] = in_schema(5, path("polygon", 4, parts=array([cmap({"bulges": array([f64(0.5)])})])))
    # A polyline's and a point's parts are schema 17's (docs/adr/0174): in schema 16 unknown fields. A polyline's part
    # has two vertices or more and no holes; a point's part its place.
    two = lambda dx: array([point({"x": one["p"]["x"] + dx + x, "y": one["p"]["y"]}) for x in (0, 1)])
    files["polyline-parts-in-schema-16.kcad"] = in_schema(16, path("polyline", 3, parts=array([cmap({"pts": two(5)})])))
    point_with = lambda **extra: cmap({"point": cmap({**common, "p": point(one["p"]), **extra})})
    files["point-parts-in-schema-16.kcad"] = in_schema(16, point_with(parts=array([cmap({"p": point({"x": one["p"]["x"] + 1.0, "y": one["p"]["y"]})})])))
    files["polyline-part-one-point.kcad"] = in_schema(17, path("polyline", 3, parts=array([cmap({"pts": array([point(one["p"])])})])))
    files["polyline-part-holes.kcad"] = in_schema(17, path("polyline", 3, parts=array([cmap({"pts": two(5), "holes": array([])})])))
    files["point-part-without-place.kcad"] = in_schema(17, point_with(parts=array([cmap({"z": f64(100.0)})])))
    # A text's link to the object whose label it writes is schema 18's (docs/adr/0175 §4): in schema 17 unknown
    # fields; both or neither; a scale finite and over 0; an id of 16 bytes, not nil; no link in a block definition.
    linked = lambda **extra: cmap({"text": cmap({**common, "p": point(one["p"]), "text": text("101"), "height": f64(2.5), "rotation": f64(0.0), **extra})})
    of = blob(uid_bytes("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001"))
    files["text-label-of-in-schema-17.kcad"] = in_schema(17, linked(labelOf=of, labelScale=f64(1000.0)))
    files["text-label-of-without-scale.kcad"] = in_schema(18, linked(labelOf=of))
    files["text-label-scale-without-of.kcad"] = in_schema(18, linked(labelScale=f64(1000.0)))
    files["text-label-scale-zero.kcad"] = in_schema(18, linked(labelOf=of, labelScale=f64(0.0)))
    files["text-label-scale-nan.kcad"] = in_schema(18, linked(labelOf=of, labelScale=b"\xfb\x7f\xf8\x00\x00\x00\x00\x00\x00"))
    files["text-label-of-short.kcad"] = in_schema(18, linked(labelOf=blob(bytes(8)), labelScale=f64(1000.0)))
    files["text-label-of-nil.kcad"] = in_schema(18, linked(labelOf=blob(bytes(16)), labelScale=f64(1000.0)))
    # Blocks are schema 6's (docs/adr/0144): in schema 5 `blocks` is an unknown field and `insert` an unknown kind.
    # A definition's objects have no persistent id; its name (Turkish case folded) and id are once in a drawing; an
    # insert names a definition, its scale is positive, `mirror` is written only when true; no definition holds
    # itself, and nesting is at most 16 levels; the lists the writer leaves out when empty are never empty.
    def block_id(n):
        return f"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d{n:04x}"

    def insert_of(n, **extra):
        return cmap({"insert": cmap({**common, "block": blob(uid_bytes(block_id(n))), "p": point(one["p"]), "scale": f64(1.0), "rotation": f64(0.0), **extra})})

    def content_insert(n, **extra):
        return cmap({"insert": cmap({"attrs": cmap({}), "layerId": text("0"), "block": blob(uid_bytes(block_id(n))), "p": point({"x": 0.0, "y": 0.0}), "scale": f64(1.0), "rotation": f64(0.0), **extra})})

    circle = cmap({"circle": cmap({"attrs": cmap({}), "layerId": text("0"), "c": point({"x": 0.0, "y": 0.0}), "r": f64(0.5)})})

    def block(n, name, inside=None, **extra):
        return cmap({"id": blob(uid_bytes(block_id(n))), "base": point({"x": 0.0, "y": 0.0}), "name": text(name), "entities": array(inside if inside is not None else [circle]), **extra})

    def with_blocks(blocks, entities=None, version=6):
        entries = {**parts, "blocks": array(blocks), "entities": array(entities if entities is not None else [insert_of(1)])}
        return container(root(cmap(entries), version=uint(version)))

    # A block definition's text names no object: its objects have no persistent ids (docs/adr/0175 §4).
    block_text = cmap({"text": cmap({"attrs": cmap({}), "layerId": text("0"), "p": point({"x": 0.0, "y": 0.0}), "text": text("A"), "height": f64(1.0), "rotation": f64(0.0), "labelOf": of, "labelScale": f64(1000.0)})})
    files["block-text-label-of.kcad"] = with_blocks([block(1, "Pafta", [block_text])], version=18)
    # A wall (docs/adr/0339 §4): `closed` only when true, `offset` only when not 0, `caps` only when open; and none in a
    # block definition.
    def wall_of(**extra):
        return cmap({"wall": cmap({"attrs": cmap({}), "layerId": text("0"), "pts": array([point({"x": 0.0, "y": 0.0}), point({"x": 4.0, "y": 0.0})]),
                                   "width": f64(0.2), "justify": text("center"), **extra})})

    files["wall-closed-false.kcad"] = in_schema(75, wall_of(**common, closed=boolean(False)))
    files["wall-offset-zero.kcad"] = in_schema(75, wall_of(**common, offset=f64(0.0)))
    files["wall-caps-closed.kcad"] = in_schema(75, wall_of(**common, caps=text("closed")))
    files["wall-in-block.kcad"] = with_blocks([block(1, "Duvarlı", [wall_of()])], [], version=75)
    # Nor has it attachments (docs/adr/0225 §1): they are the drawing's objects'.
    block_attached = cmap({"circle": cmap({"attrs": cmap({}), "layerId": text("0"), "c": point({"x": 0.0, "y": 0.0}), "r": f64(0.5),
                                           "attachments": array([cmap({"name": text("Foto"), "file": text("a.jpg")})])})})
    files["attachments-in-block.kcad"] = with_blocks([block(1, "Rögar", [block_attached])], version=40)
    files["blocks-in-schema-5.kcad"] = with_blocks([block(1, "Rögar")], entities=[], version=5)
    files["insert-in-schema-5.kcad"] = in_schema(5, insert_of(1))
    files["unknown-block.kcad"] = with_blocks([block(1, "Rögar")], entities=[insert_of(2)])
    files["unknown-block-inside.kcad"] = with_blocks([block(1, "Rögar", [content_insert(3)])])
    files["duplicate-block-name.kcad"] = with_blocks([block(1, "Direk"), block(2, "DİREK")])
    files["duplicate-block-id.kcad"] = with_blocks([block(1, "Direk"), block(1, "Lamba")])
    files["blank-block-name.kcad"] = with_blocks([block(1, " \u3000")])
    files["block-cycle.kcad"] = with_blocks([block(1, "A", [content_insert(2)]), block(2, "B", [circle, content_insert(1)])])
    # A thousand inserts of a block of a thousand circles is a million pieces; one more is too many (docs/adr/0316 §4).
    files["block-too-large.kcad"] = with_blocks([block(1, "Bin", [circle] * 1000), block(2, "Milyon", [content_insert(1)] * 1001)], entities=[])
    files["block-too-deep.kcad"] = with_blocks([block(n, f"K{n}", [content_insert(n + 1)] if n < 17 else None) for n in range(1, 18)])
    files["block-object-uid.kcad"] = with_blocks([block(1, "Rögar", [cmap({"circle": cmap({"attrs": cmap({}), "layerId": text("0"), "uid": blob(uid_bytes(m["uids"][0])), "c": point({"x": 0.0, "y": 0.0}), "r": f64(0.5)})})])])
    files["insert-scale-zero.kcad"] = with_blocks([block(1, "Rögar")], entities=[insert_of(1, scale=f64(0.0))])
    files["insert-mirror-false.kcad"] = with_blocks([block(1, "Rögar")], entities=[insert_of(1, mirror=boolean(False))])
    # An insert's y factor and a block's unit are schema 57's (docs/adr/0315 §3, §4): unknown fields in 56; the factor
    # positive and not the x one, the unit one of six words.
    files["insert-y-scale-in-schema-56.kcad"] = with_blocks([block(1, "Rögar")], entities=[insert_of(1, yScale=f64(2.0))], version=56)
    files["insert-y-scale-equal.kcad"] = with_blocks([block(1, "Rögar")], entities=[insert_of(1, yScale=f64(1.0))], version=57)
    files["insert-y-scale-zero.kcad"] = with_blocks([block(1, "Rögar")], entities=[insert_of(1, yScale=f64(0.0))], version=57)
    files["block-units-in-schema-56.kcad"] = with_blocks([block(1, "Rögar", units=text("mm"))], version=56)
    files["block-units-unknown.kcad"] = with_blocks([block(1, "Rögar", units=text("dm"))], version=57)
    # An attribute's options, an insert's places and a block's card are schema 58's (docs/adr/0317): a flag only true,
    # a constant neither asked nor moved, a box only for a multiline one, a place only for a movable tag and never an
    # empty map, a card's version from 1 and each tag once.
    def attdef(**extra):
        return cmap({"p": point({"x": 0.0, "y": 0.0}), "tag": text("NO"), "height": f64(0.5), "rotation": f64(0.0), **extra})
    files["attribute-option-false.kcad"] = with_blocks([block(1, "Rögar", attributes=array([attdef(invisible=boolean(False))]))], version=58)
    files["attribute-constant-verify.kcad"] = with_blocks([block(1, "Rögar", attributes=array([attdef(constant=boolean(True), verify=boolean(True))]))], version=58)
    files["attribute-box-not-multiline.kcad"] = with_blocks([block(1, "Rögar", attributes=array([attdef(boxWidth=f64(2.0))]))], version=58)
    files["attribute-options-in-schema-57.kcad"] = with_blocks([block(1, "Rögar", attributes=array([attdef(movable=boolean(True))]))], version=57)
    files["insert-place-not-movable.kcad"] = with_blocks([block(1, "Rögar", attributes=array([attdef()]))],
                                                          entities=[insert_of(1, attributePlaces=cmap({"NO": point({"x": 1.0, "y": 1.0})}))], version=58)
    files["insert-places-empty.kcad"] = with_blocks([block(1, "Rögar", attributes=array([attdef(movable=boolean(True))]))],
                                                     entities=[insert_of(1, attributePlaces=cmap({}))], version=58)
    files["block-card-version-zero.kcad"] = with_blocks([block(1, "Rögar", card=cmap({"version": uint(0)}))], version=58)
    files["block-card-tag-twice.kcad"] = with_blocks([block(1, "Rögar", card=cmap({"tags": array([text("Kapı"), text("KAPI")]), "version": uint(1)}))], version=58)
    files["empty-blocks.kcad"] = with_blocks([], entities=[])
    files["empty-attributes.kcad"] = with_blocks([block(1, "Rögar", attributes=array([]))])
    files["duplicate-attribute-tag.kcad"] = with_blocks([block(1, "Rögar", attributes=array([cmap({"p": point({"x": 0.0, "y": 0.0}), "tag": text("NO"), "height": f64(0.5), "rotation": f64(0.0)})] * 2))])
    # A text's alignment, width factor and mask are schema 7's (docs/adr/0145): in schema 6 unknown fields, on a text
    # and on an attribute definition; the left of the baseline is no value but the field's absence; a width factor is
    # over 0 and at most 100; `mask` is written only when true.
    def text_of(**extra):
        return cmap({"text": cmap({**common, "p": point(one["p"]), "text": text("R-12"), "height": f64(2.5), "rotation": f64(0.0), **extra})})

    files["text-align-in-schema-6.kcad"] = in_schema(6, text_of(align=text("middleCenter")))
    files["attribute-align-in-schema-6.kcad"] = with_blocks([block(1, "Rögar", attributes=array([cmap({"p": point({"x": 0.0, "y": 0.0}), "tag": text("NO"), "align": text("middleLeft"), "height": f64(0.5), "rotation": f64(0.0)})]))])
    files["text-align-baseline-left.kcad"] = in_schema(7, text_of(align=text("baselineLeft")))
    files["text-align-unknown.kcad"] = in_schema(7, text_of(align=text("center")))
    files["text-width-factor-zero.kcad"] = in_schema(7, text_of(widthFactor=f64(0.0)))
    files["text-width-factor-too-wide.kcad"] = in_schema(7, text_of(widthFactor=f64(100.5)))
    files["text-width-factor-nan.kcad"] = in_schema(7, text_of(widthFactor=b"\xfb\x7f\xf8\x00\x00\x00\x00\x00\x00"))
    files["text-mask-false.kcad"] = in_schema(7, text_of(mask=boolean(False)))
    # A multi-line text's box, line spacing and runs are schema 20's (docs/adr/0182 §1): in schema 19 unknown fields;
    # a box over 0, a spacing from 0.25 to 4, runs in the text's letters (Unicode scalar values), in order, apart, each
    # with a format (a flag written only when true, a colour not empty), touching runs of one format one; the list is
    # not empty.
    def run_of(start, end, **extra):
        return cmap({"start": uint(start), "end": uint(end), **extra})

    files["paragraph-in-schema-19.kcad"] = in_schema(19, text_of(boxWidth=f64(20.0)))
    files["paragraph-box-zero.kcad"] = in_schema(20, text_of(boxWidth=f64(0.0)))
    files["paragraph-spacing-too-wide.kcad"] = in_schema(20, text_of(lineSpacing=f64(4.5)))
    files["paragraph-runs-empty.kcad"] = in_schema(20, text_of(runs=array([])))
    files["paragraph-run-past-text.kcad"] = in_schema(20, text_of(runs=array([run_of(2, 5, bold=boolean(True))])))
    files["paragraph-run-backwards.kcad"] = in_schema(20, text_of(runs=array([run_of(3, 1, bold=boolean(True))])))
    files["paragraph-run-overlap.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 3, bold=boolean(True)), run_of(2, 4, italic=boolean(True))])))
    files["paragraph-run-touching-same.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 2, bold=boolean(True)), run_of(2, 4, bold=boolean(True))])))
    files["paragraph-run-formatless.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 2)])))
    files["paragraph-run-bold-false.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 2, bold=boolean(False))])))
    # A layout and a stacked fraction are schema 65's (docs/adr/0324): in schema 64 an unknown field and an unknown
    # script; not empty, a left indent not below 0, the first line not left of the box, tabs ascending, columns in a
    # box and 2 to 16 of them, a stack around a mark.
    files["text-layout-in-schema-64.kcad"] = in_schema(64, text_of(layout=cmap({"leftIndent": f64(2.0)})))
    files["text-stack-in-schema-64.kcad"] = in_schema(64, cmap({"text": cmap({**common, "p": point(one["p"]), "text": text("1/2"), "height": f64(2.5), "rotation": f64(0.0), "runs": array([run_of(0, 3, script=text("stack"))])})}))
    files["text-layout-empty.kcad"] = in_schema(65, text_of(layout=cmap({})))
    files["text-layout-left-negative.kcad"] = in_schema(65, text_of(layout=cmap({"leftIndent": f64(-1.0)})))
    files["text-layout-hangs-out.kcad"] = in_schema(65, text_of(layout=cmap({"indent": f64(-3.0), "leftIndent": f64(2.0)})))
    files["text-layout-tabs-descending.kcad"] = in_schema(65, text_of(layout=cmap({"tabs": array([f64(6.0), f64(2.0)])})))
    files["text-layout-columns-boxless.kcad"] = in_schema(65, text_of(layout=cmap({"columns": cmap({"count": uint(2), "gap": f64(1.0), "height": f64(10.0)})})))
    files["text-layout-columns-one.kcad"] = in_schema(65, text_of(boxWidth=f64(20.0), layout=cmap({"columns": cmap({"count": uint(1), "gap": f64(1.0), "height": f64(10.0)})})))
    files["text-stack-without-mark.kcad"] = in_schema(65, text_of(runs=array([run_of(0, 2, script=text("stack"))])))
    # Fields are schema 66's (docs/adr/0325 §1): in schema 65 an unknown field; not empty, in the letters, in order,
    # an attribute's name, a broken field's letters ####, a known source.
    src = cmap({"kind": text("project"), "value": text("scale")})
    fld = lambda s, e, source=src, **more: cmap({"start": uint(s), "end": uint(e), "source": source, **more})  # noqa: E731
    files["text-fields-in-schema-65.kcad"] = in_schema(65, text_of(fields=array([fld(0, 2)])))
    files["text-fields-empty.kcad"] = in_schema(66, text_of(fields=array([])))
    files["text-field-out-of-text.kcad"] = in_schema(66, text_of(fields=array([fld(0, 99)])))
    files["text-fields-overlapping.kcad"] = in_schema(66, text_of(fields=array([fld(0, 3), fld(2, 4)])))
    files["text-field-attribute-nameless.kcad"] = in_schema(66, text_of(fields=array([fld(0, 2, source=cmap({"kind": text("object"), "uid": text("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3001"), "value": text("attribute")}))])))
    files["text-field-broken-letters.kcad"] = in_schema(66, text_of(fields=array([fld(0, 2, broken=text("removed"))])))
    # A leader's arms, tip, blocks and style and the leader styles are schema 67's (docs/adr/0326): in schema 66 unknown
    # fields; not empty, an arm with its tip, blocks without a note, a style's height over 0.
    lead = lambda **extra: cmap({"leader": cmap({**common, "pts": array([point({"x": 1.0, "y": 1.0}), point({"x": 3.0, "y": 3.0})]),  # noqa: E731
                                                 "height": f64(2.5), "rotation": f64(0.0), **extra})})
    arm = lambda *pts: cmap({"pts": array([cmap({"x": f64(x), "y": f64(y)}) for x, y in pts])})  # noqa: E731
    files["leader-arms-in-schema-66.kcad"] = in_schema(66, lead(arms=array([arm((0.0, 2.0))])))
    files["leader-arms-empty.kcad"] = in_schema(67, lead(arms=array([])))
    files["leader-arm-tipless.kcad"] = in_schema(67, lead(arms=array([arm()])))
    files["leader-blocks-with-note.kcad"] = in_schema(67, lead(text=text("Not"), blocks=array([text("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3001")])))
    files["leader-style-height-zero.kcad"] = container(root(cmap({**parts, "settings": cmap({**settings_parts(m["settings"]),
        "leaderStyles": array([cmap({"id": text("s"), "name": text("Not"), "height": f64(0.0)})])})}), version=uint(67)))
    files["text-field-source-unknown.kcad"] = in_schema(66, text_of(fields=array([fld(0, 2, source=cmap({"kind": text("sheet"), "value": text("name")}))])))
    files["paragraph-run-empty-color.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 2, color=text(""))])))
    files["paragraph-run-script-unknown.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 2, script=text("upper"))])))
    files["paragraph-run-unknown-field.kcad"] = in_schema(20, text_of(runs=array([run_of(0, 2, size=f64(2.0))])))
    # A text's face and a dimension's look are schema 21's (docs/adr/0183): in schema 20 unknown fields; a typeface by
    # one of its names, bold and italic written only when true and only with a typeface, a slant not 0 and under 85
    # either way; a dimension's arrowhead by name, its sizes (times its height) from 0 (the arrowhead's over 0) to
    # 100, at most 8 decimals, a prefix and a suffix of one line, 1 to 32 letters.
    def dimension_of(**extra):
        b = {"x": one["p"]["x"] + 10.0, "y": one["p"]["y"]}
        return cmap({"dimension": cmap({**common, "a": point(one["p"]), "b": point(b), "offset": f64(2.0), "height": f64(0.5), **extra})})

    files["style-face-in-schema-20.kcad"] = in_schema(20, text_of(font=text("arimo")))
    # A name no typeface may have: any other is a fonts folder's family (docs/adr/9313), 1-64 letters.
    files["style-face-font-unknown.kcad"] = in_schema(21, text_of(font=text("A" * 65)))
    files["style-face-bold-false.kcad"] = in_schema(21, text_of(font=text("arimo"), bold=boolean(False)))
    files["style-face-bold-without-font.kcad"] = in_schema(21, text_of(bold=boolean(True)))
    files["style-face-oblique-zero.kcad"] = in_schema(21, text_of(font=text("arimo"), oblique=f64(0.0)))
    files["style-face-oblique-steep.kcad"] = in_schema(21, text_of(font=text("arimo"), oblique=f64(85.0)))
    files["style-face-style-empty.kcad"] = in_schema(21, text_of(textStyle=text("")))
    files["style-look-in-schema-20.kcad"] = in_schema(20, dimension_of(arrow=text("closed")))
    files["style-look-arrow-unknown.kcad"] = in_schema(21, dimension_of(arrow=text("tick")))
    files["style-look-arrow-size-zero.kcad"] = in_schema(21, dimension_of(arrowSize=f64(0.0)))
    files["style-look-gap-negative.kcad"] = in_schema(21, dimension_of(extOffset=f64(-0.5)))
    files["style-look-gap-too-wide.kcad"] = in_schema(21, dimension_of(textGap=f64(100.5)))
    files["style-look-decimals-nine.kcad"] = in_schema(21, dimension_of(decimals=uint(9)))
    files["style-look-unit-unknown.kcad"] = in_schema(21, dimension_of(unit=text("km")))
    files["style-look-prefix-empty.kcad"] = in_schema(21, dimension_of(prefix=text("")))
    files["style-look-suffix-line-break.kcad"] = in_schema(21, dimension_of(suffix=text("m\n2")))
    files["style-look-place-unknown.kcad"] = in_schema(21, dimension_of(textPlace=text("below")))

    # The settings' style tables (schema 21): each style's fields; the tables' name rule.
    def with_styles(version, **tables):
        return container(root(cmap({**parts, "settings": cmap({**settings_parts(m["settings"]), **tables})}), version=uint(version)))

    def text_style(**extra):
        return cmap({"id": text("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0101"), "name": text("Ada no"), "font": text("arimo"), **extra})

    def dimension_style(**extra):
        return cmap({"id": text("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0201"), "name": text("Mimari"), "height": f64(3.5), **extra})

    files["style-table-in-schema-20.kcad"] = with_styles(20, textStyles=array([text_style()]))
    files["style-table-name-twice.kcad"] = with_styles(21, textStyles=array([text_style(), text_style(id=text("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0102"), name=text("ADA NO"))]))
    files["style-table-standart.kcad"] = with_styles(21, textStyles=array([text_style(name=text("Standart"))]))
    files["style-table-name-padded.kcad"] = with_styles(21, textStyles=array([text_style(name=text(" Ada no"))]))
    files["style-table-id-empty.kcad"] = with_styles(21, dimensionStyles=array([dimension_style(id=text(""))]))
    files["style-table-font-missing.kcad"] = with_styles(21, textStyles=array([cmap({"id": text("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0101"), "name": text("Ada no")})]))
    files["style-table-width-one.kcad"] = with_styles(21, textStyles=array([text_style(widthFactor=f64(1.0))]))
    files["style-table-height-zero.kcad"] = with_styles(21, dimensionStyles=array([dimension_style(height=f64(0.0))]))
    files["style-table-ratio-too-big.kcad"] = with_styles(21, dimensionStyles=array([dimension_style(textGap=f64(400.0))]))
    files["style-table-unknown-field.kcad"] = with_styles(21, textStyles=array([text_style(color=text("red"))]))
    # A table is schema 22's (docs/adr/0184): in schema 21 an unknown kind; only in the drawing; its rows, columns and
    # cells as many as each other, a cell of one line, a merged range inside it and apart from the others with only its
    # top left cell's words, a heading row and merged ranges written only when there are, a frame inside it, lines by
    # name (all: no field), a source naming objects or a file.
    def table_of(**extra):
        cells = array([array([text("Ad"), text("Alan")]), array([text("7"), text("600.00")])])
        body = {**common, "p": point(one["p"]), "rotation": f64(0.0), "height": f64(1.25), "rows": floats([2.5, 2.5]), "columns": floats([6.0, 8.0]), "cells": cells, **extra}
        return cmap({"table": cmap(body)})

    one_line = lambda words: array([array([text("Ad"), text("Alan")]), array([text(words), text("600.00")])])  # noqa: E731
    files["table-in-schema-21.kcad"] = in_schema(21, table_of())
    files["table-in-block.kcad"] = with_blocks([block(1, "Çizelge", [cmap({"table": cmap({"attrs": cmap({}), "layerId": text("0"), "p": point({"x": 0.0, "y": 0.0}), "rotation": f64(0.0), "height": f64(1.25), "rows": floats([2.5]), "columns": floats([6.0]), "cells": array([array([text("A")])])})})])], version=22)
    files["table-cells-short.kcad"] = in_schema(22, table_of(cells=array([array([text("Ad"), text("Alan")])])))
    files["table-cell-line-break.kcad"] = in_schema(22, table_of(cells=one_line("7\n8")))
    files["table-merge-outside.kcad"] = in_schema(22, table_of(merges=array([cmap({"row": uint(1), "col": uint(1), "rows": uint(2), "cols": uint(1)})])))
    files["table-merge-hides-words.kcad"] = in_schema(22, table_of(merges=array([cmap({"row": uint(0), "col": uint(0), "rows": uint(1), "cols": uint(2)})])))
    files["table-merges-empty.kcad"] = in_schema(22, table_of(merges=array([])))
    files["table-header-false.kcad"] = in_schema(22, table_of(header=boolean(False)))
    files["table-grid-all.kcad"] = in_schema(22, table_of(grid=text("all")))
    files["table-frame-too-wide.kcad"] = in_schema(22, table_of(frame=f64(2.5)))
    files["table-aligns-short.kcad"] = in_schema(22, table_of(aligns=array([text("left")])))
    files["table-source-nil.kcad"] = in_schema(22, table_of(source=cmap({"kind": text("areas"), "objects": array([blob(bytes(16))])})))
    # A hatch's patterns, gradients and ties are schema 23's (docs/adr/0186): in schema 22 the kinds are unknown values
    # and the fields unknown ones; a pattern has a name, a scale and families within their bounds, each family's lines
    # apart and a dash with a length; a gradient a #RRGGBB second colour, `inverted` only when true; a tie names each
    # object once, only in the drawing.
    square = array([point({"x": one["p"]["x"] + x, "y": one["p"]["y"] + y}) for x, y in ((0.0, 0.0), (4.0, 0.0), (4.0, 4.0))])
    family = lambda **extra: cmap({"angle": f64(45.0), "origin": point({"x": 0.0, "y": 0.0}), "offset": point({"x": 0.0, "y": 3.175}), **extra})

    def hatch_of(pattern, **extra):
        return cmap({"hatch": cmap({**common, "ring": square, "pattern": cmap(pattern), **extra})})

    ansi = {"type": text("pattern"), "angle": f64(0.0), "spacing": f64(1.0), "name": text("ANSI31"), "scale": f64(0.5), "lines": array([family()])}
    grad = lambda **g: {"type": text("gradient"), "angle": f64(0.0), "spacing": f64(1.0), "gradient": cmap({"shape": text("linear"), "color2": text("#FFFFFF"), **g})}
    tie = lambda **extra: cmap({"outer": blob(uid_bytes(m["uids"][0])), "seed": point(one["p"]), **extra})
    files["hatch-pattern-in-schema-22.kcad"] = in_schema(22, hatch_of({"type": text("gradient"), "angle": f64(0.0), "spacing": f64(1.0)}))
    files["hatch-name-in-schema-22.kcad"] = in_schema(22, hatch_of({"type": text("lines"), "angle": f64(45.0), "spacing": f64(1.0), "name": text("ANSI31")}))
    files["hatch-assoc-in-schema-22.kcad"] = in_schema(22, hatch_of({"type": text("solid"), "angle": f64(0.0), "spacing": f64(1.0)}, assoc=tie()))
    files["hatch-pattern-without-lines.kcad"] = in_schema(23, hatch_of({k: v for k, v in ansi.items() if k != "lines"}))
    files["hatch-pattern-without-name.kcad"] = in_schema(23, hatch_of({k: v for k, v in ansi.items() if k != "name"}))
    files["hatch-pattern-scale-zero.kcad"] = in_schema(23, hatch_of({**ansi, "scale": f64(0.0)}))
    files["hatch-pattern-lines-apart-zero.kcad"] = in_schema(23, hatch_of({**ansi, "lines": array([family(offset=point({"x": 3.0, "y": 0.0}))])}))
    files["hatch-pattern-dashes-zero.kcad"] = in_schema(23, hatch_of({**ansi, "lines": array([family(dashes=floats([0.0, 0.0]))])}))
    files["hatch-pattern-dashes-empty.kcad"] = in_schema(23, hatch_of({**ansi, "lines": array([family(dashes=array([]))])}))
    files["hatch-pattern-many-dashes.kcad"] = in_schema(23, hatch_of({**ansi, "lines": array([family(dashes=floats([1.0, -1.0] * 9))])}))
    files["hatch-lines-with-name.kcad"] = in_schema(23, hatch_of({"type": text("lines"), "angle": f64(45.0), "spacing": f64(1.0), "name": text("ANSI31")}))
    files["hatch-gradient-without-gradient.kcad"] = in_schema(23, hatch_of({"type": text("gradient"), "angle": f64(0.0), "spacing": f64(1.0)}))
    files["hatch-gradient-colour-name.kcad"] = in_schema(23, hatch_of(grad(color2=text("beyaz"))))
    files["hatch-gradient-inverted-false.kcad"] = in_schema(23, hatch_of(grad(inverted=boolean(False))))
    files["hatch-gradient-shape-unknown.kcad"] = in_schema(23, hatch_of(grad(shape=text("curved"))))
    files["hatch-assoc-twice.kcad"] = in_schema(23, hatch_of(ansi, assoc=tie(islands=array([blob(uid_bytes(m["uids"][0]))]))))
    files["hatch-assoc-seed-nan.kcad"] = in_schema(23, hatch_of(ansi, assoc=cmap({"outer": blob(uid_bytes(m["uids"][0])), "seed": array([nan, f64(0.0)])})))
    files["hatch-assoc-islands-empty.kcad"] = in_schema(23, hatch_of(ansi, assoc=tie(islands=array([]))))
    files["hatch-assoc-in-block.kcad"] = with_blocks([block(1, "Tarama", [cmap({"hatch": cmap({"attrs": cmap({}), "layerId": text("0"), "ring": square, "pattern": cmap(ansi), "assoc": tie()})})])], version=23)
    # A dimension's references are schema 43's (docs/adr/0249 §4): in schema 42 an unknown field, in a block definition
    # too (its objects have no persistent ids to name); no references, no field; an id not nil; a place's kind and a
    # broken one's code known; a field neither the references nor a reference nor a place has, unknown.
    corner = lambda i, **extra: cmap({"uid": blob(uid_bytes(m["uids"][0])), "place": cmap({"kind": text("vertex"), "part": uint(0), "ring": uint(0), "index": uint(i)}), **extra})
    dim_body = {"a": point(one["p"]), "b": point({"x": one["p"]["x"] + 10.0, "y": one["p"]["y"]}), "offset": f64(2.0), "height": f64(2.5)}

    def dimension_of(refs):
        return cmap({"dimension": cmap({**common, **dim_body, "refs": refs})})

    files["dimension-refs-in-schema-42.kcad"] = in_schema(42, dimension_of(cmap({"a": corner(0)})))
    files["dimension-refs-empty.kcad"] = in_schema(43, dimension_of(cmap({})))
    files["dimension-refs-zero-uid.kcad"] = in_schema(43, dimension_of(cmap({"a": cmap({"uid": blob(bytes(16)), "place": cmap({"kind": text("start")})})})))
    files["dimension-refs-unknown-kind.kcad"] = in_schema(43, dimension_of(cmap({"a": cmap({"uid": blob(uid_bytes(m["uids"][0])), "place": cmap({"kind": text("edge")})})})))
    files["dimension-refs-unknown-broken.kcad"] = in_schema(43, dimension_of(cmap({"b": corner(1, broken=text("lost"))})))
    files["dimension-refs-unknown-field.kcad"] = in_schema(43, dimension_of(cmap({"a": corner(0), "d": corner(1)})))
    # A reference along an edge and inside a block are schema 51's (docs/adr/0263): in schema 50 `along` is an unknown
    # place and `path` an unknown field; t within [0, 1]; a path neither empty nor deeper than 16.
    along = lambda t, **extra: cmap({"uid": blob(uid_bytes(m["uids"][0])), "place": cmap({"kind": text("along"), "part": uint(0), "ring": uint(0), "index": uint(1), "t": f64(t)}), **extra})  # noqa: E731
    files["dimension-refs-along-in-schema-50.kcad"] = in_schema(50, dimension_of(cmap({"a": along(0.5)})))
    files["dimension-refs-path-in-schema-50.kcad"] = in_schema(50, dimension_of(cmap({"a": corner(0, path=array([uint(0)]))})))
    files["dimension-refs-along-t-above-one.kcad"] = in_schema(51, dimension_of(cmap({"a": along(1.5)})))
    files["dimension-refs-path-empty.kcad"] = in_schema(51, dimension_of(cmap({"a": corner(0, path=array([]))})))
    files["dimension-refs-path-deep.kcad"] = in_schema(51, dimension_of(cmap({"a": corner(0, path=array([uint(0)] * 17))})))
    # A rule is schema 60's (docs/adr/0320 §1): in schema 59 an unknown field; its name one of two.
    files["dimension-rule-in-schema-59.kcad"] = in_schema(59, dimension_of(cmap({"a": corner(0), "rule": text("curve")})))
    files["dimension-rule-unknown.kcad"] = in_schema(60, dimension_of(cmap({"a": corner(0), "rule": text("arc")})))
    # Options, a moved value and breaks are schema 61's (docs/adr/0321): in schema 60 unknown fields; options not empty,
    # an increment over 0, a symmetric tolerance without a lower value; a break's t within [0, 1]; no field unknown.
    plain = lambda **extra: cmap({"dimension": cmap({**common, **dim_body, **extra})})  # noqa: E731
    files["dimension-options-in-schema-60.kcad"] = in_schema(60, plain(options=cmap({"zeros": text("both")})))
    files["dimension-options-empty.kcad"] = in_schema(61, plain(options=cmap({})))
    files["dimension-options-round-zero.kcad"] = in_schema(61, plain(options=cmap({"round": f64(0.0)})))
    files["dimension-options-symmetric-lower.kcad"] = in_schema(61, plain(options=cmap({"tolerance": cmap({"kind": text("symmetric"), "upper": f64(0.01), "lower": f64(0.01)})})))
    files["dimension-options-unknown-field.kcad"] = in_schema(61, plain(options=cmap({"fit": text("auto"), "color": text("#FF0000")})))
    files["dimension-breaks-t-above-one.kcad"] = in_schema(61, plain(breaks=array([cmap({"line": text("first"), "t": f64(1.5)})])))
    # The marks and the pair rule are schema 62's (docs/adr/0322): in schema 61 an unknown kind and rule; a level has
    # its one elevation.
    files["dimension-center-mark-in-schema-61.kcad"] = in_schema(61, plain(style=text("centerMark")))
    files["dimension-rule-pair-in-schema-61.kcad"] = in_schema(61, dimension_of(cmap({"a": corner(0), "b": corner(1), "rule": text("pair")})))
    files["dimension-elevation-without-z.kcad"] = in_schema(62, plain(style=text("elevation")))
    files["dimension-elevation-with-zb.kcad"] = in_schema(62, plain(style=text("elevation"), za=f64(1.0), zb=f64(2.0)))
    # Overrides are schema 63's (docs/adr/0322 §5): in schema 62 an unknown field; not empty, the kind's names, each once.
    files["dimension-overrides-in-schema-62.kcad"] = in_schema(62, plain(overrides=array([text("decimals")])))
    files["dimension-overrides-empty.kcad"] = in_schema(63, plain(overrides=array([])))
    files["dimension-overrides-unknown.kcad"] = in_schema(63, plain(overrides=array([text("bold")])))
    files["dimension-overrides-twice.kcad"] = in_schema(63, plain(overrides=array([text("arrow"), text("arrow")])))
    # Scales are schema 64's (docs/adr/0323): in schema 63 an unknown field; a scale over 0, the own scale not repeated,
    # ascending, a dimension's scale without a point, a text along a curve not annotative.
    files["annotative-in-schema-63.kcad"] = in_schema(63, plain(annotative=cmap({"at": f64(100.0)})))
    files["annotative-scale-zero.kcad"] = in_schema(64, plain(annotative=cmap({"at": f64(0.0)})))
    files["annotative-own-repeated.kcad"] = in_schema(64, plain(annotative=cmap({"at": f64(100.0), "scales": array([cmap({"scale": f64(100.0)})])})))
    files["annotative-not-ascending.kcad"] = in_schema(64, plain(annotative=cmap({"at": f64(100.0), "scales": array([cmap({"scale": f64(200.0)}), cmap({"scale": f64(50.0)})])})))
    files["annotative-dimension-point.kcad"] = in_schema(64, plain(annotative=cmap({"at": f64(100.0), "scales": array([cmap({"scale": f64(50.0), "point": cmap({"x": f64(1.0), "y": f64(2.0)})})])})))
    files["dimension-text-shift-in-schema-60.kcad"] = in_schema(60, plain(textShift=cmap({"along": f64(1.0), "across": f64(0.0)})))
    files["dimension-refs-in-block.kcad"] = with_blocks([block(1, "Ölçü", [cmap({"dimension": cmap({"attrs": cmap({}), "layerId": text("0"), **dim_body, "refs": cmap({"a": corner(0)})})})])], version=43)
    # A closed and a wide polyline are schema 46's (docs/adr/0258): in schema 45 unknown fields; an area has neither;
    # `closed` only true; widths one pair of two numbers for each vertex, not below 0, the last pair 0 on an open
    # line, not all 0; a closed or wide polyline of one part.
    pair = lambda a, b: floats([a, b])  # noqa: E731
    files["polyline-closed-in-schema-45.kcad"] = in_schema(45, path("polyline", 3, closed=boolean(True)))
    files["polyline-widths-in-schema-45.kcad"] = in_schema(45, path("polyline", 2, widths=array([pair(1.0, 1.0), pair(0.0, 0.0)])))
    files["polyline-closed-false.kcad"] = in_schema(46, path("polyline", 3, closed=boolean(False)))
    files["polyline-widths-count.kcad"] = in_schema(46, path("polyline", 3, widths=array([pair(1.0, 1.0), pair(0.0, 0.0)])))
    files["polyline-widths-negative.kcad"] = in_schema(46, path("polyline", 2, widths=array([pair(-1.0, 1.0), pair(0.0, 0.0)])))
    files["polyline-widths-all-zero.kcad"] = in_schema(46, path("polyline", 2, widths=array([pair(0.0, 0.0), pair(0.0, 0.0)])))
    files["polyline-widths-open-last.kcad"] = in_schema(46, path("polyline", 2, widths=array([pair(1.0, 1.0), pair(1.0, 1.0)])))
    files["polyline-widths-three.kcad"] = in_schema(46, path("polyline", 2, widths=array([floats([1.0, 1.0, 1.0]), pair(0.0, 0.0)])))
    files["polyline-widths-nan.kcad"] = in_schema(46, path("polyline", 2, widths=array([array([nan, f64(1.0)]), pair(0.0, 0.0)])))
    files["polyline-closed-parts.kcad"] = in_schema(46, path("polyline", 3, closed=boolean(True), parts=array([cmap({"pts": square_line(5.0)})])))
    files["polygon-closed.kcad"] = in_schema(46, path("polygon", 3, closed=boolean(True)))
    files["polygon-widths.kcad"] = in_schema(46, path("polygon", 3, widths=array([pair(1.0, 1.0)] * 3)))
    # A NURBS curve is schema 47's (docs/adr/0259): in schema 46 an unknown kind; its numbers a curve's (the degree 1 to
    # 11, as many knots as control points + degree + 1, never decreasing, an inner knot at most degree times, positive
    # weights one per control point, two tangents); `closed` and `periodic` only true.
    def nurbs_of(**extra):
        ctrl = array([point({"x": one["p"]["x"] + i, "y": one["p"]["y"] + (i % 2)}) for i in range(4)])
        body = {**common, "degree": uint(2), "ctrl": ctrl, "knots": floats([0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0])}
        return cmap({"nurbs": cmap({**body, **extra})})

    # An object's look is schema 48's (docs/adr/0260): in schema 47 unknown fields; a scale above 0 and at most 1000,
    # a transparency from 0 to 0.9, a whole order on the drawing's objects only, by-layer parts on a block's only, in
    # order, once, never one with a value of its own; a layer's plot only false.
    files["look-in-schema-47.kcad"] = in_schema(47, line(lineType=text("dashed")))
    files["look-line-type-unknown.kcad"] = in_schema(48, line(lineType=text("hidden")))
    files["look-scale-zero.kcad"] = in_schema(48, line(lineTypeScale=f64(0.0)))
    files["look-transparency-high.kcad"] = in_schema(48, line(transparency=f64(0.95)))
    files["look-order-float.kcad"] = in_schema(48, line(order=f64(1.5)))
    files["look-by-layer-in-drawing.kcad"] = in_schema(48, line(byLayer=array([text("color")])))
    # An area's mask is schema 54's (docs/adr/0310 §1): only an area's, `{ frame }` with frame a boolean and nothing else.
    files["wipeout-on-a-line.kcad"] = in_schema(54, line(wipeout=cmap({"frame": boolean(True)})))
    files["wipeout-without-frame.kcad"] = in_schema(54, path("polygon", 3, wipeout=cmap({})))
    files["wipeout-frame-not-bool.kcad"] = in_schema(54, path("polygon", 3, wipeout=cmap({"frame": uint(1)})))
    files["wipeout-unknown-field.kcad"] = in_schema(54, path("polygon", 3, wipeout=cmap({"fill": boolean(True), "frame": boolean(True)})))
    files["plot-true.kcad"] = container(root(cmap({**parts, "layers": array([cmap({**layer_entries(m["layers"][0]), "plot": boolean(True)})])}), version=uint(48)))
    # A layer's freeze is schema 55's (docs/adr/0311 §1): only true is written.
    files["frozen-false.kcad"] = container(root(cmap({**parts, "layers": array([cmap({**layer_entries(m["layers"][0]), "frozen": boolean(False)})])}), version=uint(55)))
    # The UCS settings are schema 49's (docs/adr/0261 §1): in schema 48 unknown fields; the world's never written as the
    # current one, an angle in [0, 2π), an origin within 10 000 km, names that hold and are unique, an empty list refused.
    def with_ucs(extra, schema=49):
        return container(root(cmap({**parts, "settings": cmap({**settings_parts(m["settings"]), **extra})}), version=uint(schema)))

    def frame_of(x=10.0, y=20.0, a=1.0, **more):
        return cmap({**more, "origin": point({"x": x, "y": y}), "angle": f64(a)})

    files["ucs-in-schema-48.kcad"] = with_ucs({"ucs": frame_of()}, schema=48)
    # Inches, feet and a length style are schema 50's (docs/adr/0262): in schema 49 an inch is an unknown unit and the
    # style an unknown field; a style other than the three refused, decimal too (it is no setting).
    local = {"srid": uint(0)}
    files["drawing-unit-in-in-schema-49.kcad"] = with_ucs({**local, "drawingUnit": text("in")}, schema=49)
    files["length-style-in-schema-49.kcad"] = with_ucs({**local, "drawingUnit": text("mm"), "lengthStyle": text("fractional")}, schema=49)
    files["length-style-decimal.kcad"] = with_ucs({**local, "drawingUnit": text("in"), "lengthStyle": text("decimal")}, schema=50)
    files["length-style-metric.kcad"] = with_ucs({**local, "drawingUnit": text("mm"), "lengthStyle": text("architectural")}, schema=50)
    files["ucs-world.kcad"] = with_ucs({"ucs": frame_of(0.0, 0.0, 0.0)})
    files["ucs-angle-tau.kcad"] = with_ucs({"ucs": frame_of(a=TAU)})
    files["ucs-far.kcad"] = with_ucs({"ucs": frame_of(x=2.0e7)})
    files["named-ucs-empty.kcad"] = with_ucs({"namedUcs": array([])})
    files["named-ucs-twice.kcad"] = with_ucs({"namedUcs": array([frame_of(name=text("A")), frame_of(name=text("A"))])})
    files["named-ucs-blank.kcad"] = with_ucs({"namedUcs": array([frame_of(name=text(" "))])})
    files["named-ucs-unknown-field.kcad"] = with_ucs({"namedUcs": array([frame_of(name=text("A"), note=text("x"))])})
    # The named views are schema 52's (docs/adr/0285 §1): in schema 51 an unknown field; a middle within 10 000 km, a
    # width and a height above 0 and at most 20 000 km, a twist in [0, 2π), names that hold and are unique, an empty
    # list refused, every field required.
    def view_of(name="A", x=10.0, y=20.0, w=30.0, h=20.0, t=0.5, drop=(), **more):
        f = {"name": text(name), "center": point({"x": x, "y": y}), "width": f64(w), "height": f64(h), "twist": f64(t), **more}
        return cmap({k: v for k, v in f.items() if k not in drop})

    files["views-in-schema-51.kcad"] = with_ucs({"namedViews": array([view_of()])}, schema=51)
    files["named-views-empty.kcad"] = with_ucs({"namedViews": array([])}, schema=52)
    files["named-views-twice.kcad"] = with_ucs({"namedViews": array([view_of(), view_of(x=0.0)])}, schema=52)
    files["named-views-blank.kcad"] = with_ucs({"namedViews": array([view_of(name=" ")])}, schema=52)
    files["named-views-width-zero.kcad"] = with_ucs({"namedViews": array([view_of(w=0.0)])}, schema=52)
    files["named-views-twist-tau.kcad"] = with_ucs({"namedViews": array([view_of(t=TAU)])}, schema=52)
    files["named-views-far.kcad"] = with_ucs({"namedViews": array([view_of(x=2.0e7)])}, schema=52)
    files["named-views-unknown-field.kcad"] = with_ucs({"namedViews": array([view_of(note=text("x"))])}, schema=52)
    files["named-views-no-twist.kcad"] = with_ucs({"namedViews": array([view_of(drop=("twist",))])}, schema=52)
    files["nurbs-in-schema-46.kcad"] = in_schema(46, nurbs_of())
    files["nurbs-closed-false.kcad"] = in_schema(47, nurbs_of(closed=boolean(False)))
    files["nurbs-degree-12.kcad"] = in_schema(47, nurbs_of(degree=uint(12)))
    files["nurbs-knot-count.kcad"] = in_schema(47, nurbs_of(knots=floats([0.0, 0.0, 0.0, 1.0, 2.0, 2.0])))
    files["nurbs-knots-decreasing.kcad"] = in_schema(47, nurbs_of(knots=floats([0.0, 0.0, 0.0, 2.0, 1.0, 2.0, 2.0])))
    files["nurbs-inner-knot.kcad"] = in_schema(47, nurbs_of(degree=uint(1), knots=floats([0.0, 0.0, 1.0, 1.0, 2.0, 2.0])))
    files["nurbs-weight-zero.kcad"] = in_schema(47, nurbs_of(weights=floats([1.0, 0.0, 1.0, 1.0])))
    files["nurbs-weight-count.kcad"] = in_schema(47, nurbs_of(weights=floats([1.0, 1.0, 1.0])))
    files["nurbs-knot-nan.kcad"] = in_schema(47, nurbs_of(knots=array([f64(0.0)] * 3 + [nan] + [f64(2.0)] * 3)))
    files["nurbs-tangents-three.kcad"] = in_schema(47, nurbs_of(tangents=array([b"\xf6"] * 3)))
    # A picture is schema 24's (docs/adr/0192): in schema 23 an unknown kind; only in the drawing; a positive size, one
    # source, a clip of three corners or more inside the picture, an opacity from 0.1 to 1, `mirror` only when true.
    def image_of(**extra):
        body = {**common, "p": point(one["p"]), "width": f64(8.0), "height": f64(6.0), "rotation": f64(0.0), "asset": text("resim-0011223344556677"), **extra}
        return cmap({"image": cmap({k: v for k, v in body.items() if v is not None})})

    unit_square = lambda *xy: array([point({"x": x, "y": y}) for x, y in xy])  # noqa: E731
    files["image-in-schema-23.kcad"] = in_schema(23, image_of())
    files["image-in-block.kcad"] = with_blocks([block(1, "Logo", [cmap({"image": cmap({"attrs": cmap({}), "layerId": text("0"), "p": point({"x": 0.0, "y": 0.0}), "width": f64(8.0), "height": f64(6.0), "rotation": f64(0.0), "asset": text("resim-0011223344556677")})})])], version=24)
    files["image-two-sources.kcad"] = in_schema(24, image_of(file=text("logo.png")))
    files["image-no-source.kcad"] = in_schema(24, image_of(asset=None))
    files["image-width-zero.kcad"] = in_schema(24, image_of(width=f64(0.0)))
    files["image-clip-outside.kcad"] = in_schema(24, image_of(clip=unit_square((0.0, 0.0), (1.5, 0.0), (1.5, 1.0))))
    files["image-clip-two-corners.kcad"] = in_schema(24, image_of(clip=unit_square((0.0, 0.0), (1.0, 1.0))))
    files["image-opacity-low.kcad"] = in_schema(24, image_of(opacity=f64(0.05)))
    files["image-mirror-false.kcad"] = in_schema(24, image_of(mirror=boolean(False)))
    files["image-file-line-break.kcad"] = in_schema(24, image_of(asset=None, file=text("foto/\nsaha.jpg")))
    # A raster is schema 29's: in schema 28 an unknown kind; only in the drawing; an affine that
    # inverts, a size and bands within their bounds, one source, a look that suits its bands with its fields' defaults
    # left out, an opacity from 0.1 to 1.
    raster_affine = floats([487100.0, 0.5, 0.0, 4420800.0, 0.0, -0.5])

    def raster_of(style=None, **extra):
        look = style if style is not None else cmap({"render": text("rgb"), "bands": array([uint(1), uint(2), uint(3)])})
        body = {**common, "affine": raster_affine, "width": uint(2000), "height": uint(1500), "bands": uint(3), "sample": text("u8"), "file": text("pafta-12.tif"), "srid": uint(5256), "style": look, **extra}
        return cmap({"raster": cmap({k: v for k, v in body.items() if v is not None})})

    gray = lambda **extra: cmap({"render": text("gray"), "bands": array([uint(1)]), **extra})  # noqa: E731
    files["raster-in-schema-28.kcad"] = in_schema(28, raster_of())
    files["raster-in-block.kcad"] = with_blocks([block(1, "Orto", [cmap({"raster": cmap({"attrs": cmap({}), "layerId": text("0"), "affine": raster_affine, "width": uint(2000), "height": uint(1500), "bands": uint(3), "sample": text("u8"), "file": text("pafta-12.tif"), "srid": uint(5256), "style": cmap({"render": text("rgb"), "bands": array([uint(1), uint(2), uint(3)])})})})])], version=29)
    files["raster-affine-flat.kcad"] = in_schema(29, raster_of(affine=floats([487100.0, 0.5, 0.5, 4420800.0, 0.5, 0.5])))
    files["raster-affine-five.kcad"] = in_schema(29, raster_of(affine=floats([487100.0, 0.5, 0.0, 4420800.0, 0.0])))
    files["raster-width-zero.kcad"] = in_schema(29, raster_of(width=uint(0)))
    files["raster-two-sources.kcad"] = in_schema(29, raster_of(asset=text("raster-0011223344556677")))
    files["raster-no-source.kcad"] = in_schema(29, raster_of(file=None))
    files["raster-sample-unknown.kcad"] = in_schema(29, raster_of(sample=text("u12")))
    files["raster-rgb-two-bands.kcad"] = in_schema(29, raster_of(style=cmap({"render": text("rgb"), "bands": array([uint(1), uint(2)])})))
    files["raster-band-missing.kcad"] = in_schema(29, raster_of(style=gray(bands=array([uint(4)]))))
    files["raster-stretch-none.kcad"] = in_schema(29, raster_of(style=gray(stretch=text("none"))))
    files["raster-manual-upside-down.kcad"] = in_schema(29, raster_of(style=gray(stretch=text("manual"), min=f64(10.0), max=f64(2.0))))
    files["raster-ramp-unknown.kcad"] = in_schema(29, raster_of(style=gray(render=text("ramp"), ramp=text("Gökkuşağı"))))
    files["raster-light-below.kcad"] = in_schema(29, raster_of(style=gray(render=text("hillshade"), altitude=f64(-5.0))))
    files["raster-invert-false.kcad"] = in_schema(29, raster_of(style=gray(invert=boolean(False))))
    files["raster-bilinear-written.kcad"] = in_schema(29, raster_of(style=gray(resampling=text("bilinear"))))
    files["raster-opacity-low.kcad"] = in_schema(29, raster_of(opacity=f64(0.05)))
    # Schema 31: a raster's address beside its file is two sources; an address that is not HTTP; in
    # schema 30 an unknown field.
    files["raster-url-in-schema-30.kcad"] = in_schema(30, raster_of(file=None, url=text("https://ornek.org/orto.tif")))
    files["raster-url-and-file.kcad"] = in_schema(31, raster_of(url=text("https://ornek.org/orto.tif")))
    files["raster-url-ftp.kcad"] = in_schema(31, raster_of(file=None, url=text("ftp://ornek.org/orto.tif")))
    # A raster's NetCDF variable and its look's mesh lines are schema 38's: in schema 37 unknown
    # fields; one band; names given; no empty list, no false; an index within its values; one time dimension, its values
    # not falling; following the slider needs it; lines only on a mesh, as #RRGGBB.
    def dim_of(**extra):
        body = {"name": text("time"), "index": uint(0), "values": floats([0.0, 3600000.0]), "time": boolean(True), **extra}
        return cmap({k: v for k, v in body.items() if v is not None})

    def dataset_of(**extra):
        body = {"variable": text("depth"), "mesh": text("mesh"), "dims": array([dim_of()]), **extra}
        return cmap({k: v for k, v in body.items() if v is not None})

    one_band = dict(bands=uint(1), style=gray())
    files["dataset-in-schema-37.kcad"] = in_schema(37, raster_of(dataset=dataset_of(), **one_band))
    files["dataset-three-bands.kcad"] = in_schema(38, raster_of(dataset=dataset_of()))
    files["dataset-follow-false.kcad"] = in_schema(38, raster_of(dataset=dataset_of(followTime=boolean(False)), **one_band))
    files["dataset-dims-empty.kcad"] = in_schema(38, raster_of(dataset=dataset_of(dims=array([])), **one_band))
    files["dataset-index-out.kcad"] = in_schema(38, raster_of(dataset=dataset_of(dims=array([dim_of(index=uint(2))])), **one_band))
    files["dataset-two-times.kcad"] = in_schema(38, raster_of(dataset=dataset_of(dims=array([dim_of(), dim_of(name=text("t2"))])), **one_band))
    files["dataset-time-falling.kcad"] = in_schema(38, raster_of(dataset=dataset_of(dims=array([dim_of(values=floats([3600000.0, 0.0]))])), **one_band))
    files["dataset-follow-without-time.kcad"] = in_schema(38, raster_of(dataset=dataset_of(dims=array([dim_of(time=None)]), followTime=boolean(True)), **one_band))
    files["dataset-variable-empty.kcad"] = in_schema(38, raster_of(dataset=dataset_of(variable=text(" ")), **one_band))
    files["edges-in-schema-37.kcad"] = in_schema(37, raster_of(bands=uint(1), style=gray(edges=text("#203040"))))
    files["edges-without-mesh.kcad"] = in_schema(38, raster_of(bands=uint(1), style=gray(edges=text("#203040")), dataset=dataset_of(mesh=None)))
    files["edges-not-a-colour.kcad"] = in_schema(38, raster_of(bands=uint(1), style=gray(edges=text("lacivert")), dataset=dataset_of()))
    # A point cloud is schema 31's: in schema 30 an unknown kind; only in the drawing; files each
    # with one source, the points their sum, bounds in order, a look whose range a ramp needs, its defaults left out,
    # a size from 0.5 to 32, an opacity from 0.1 to 1.
    cloud_bounds = floats([487600.0, 4420300.0, 838.9, 487720.0, 4420390.0, 862.7])

    def cloud_file(**extra):
        body = {"file": text("koy.laz"), "format": text("laz"), "count": uint(71212), "bounds": cloud_bounds, **extra}
        return cmap({k: v for k, v in body.items() if v is not None})

    def cloud_of(style=None, sources=None, **extra):
        look = style if style is not None else cmap({"render": text("rgb"), "size": f64(2.0)})
        body = {**common, "sources": array(sources if sources is not None else [cloud_file()]), "bounds": cloud_bounds, "count": uint(71212), "srid": uint(5256), "style": look, **extra}
        return cmap({"pointcloud": cmap({k: v for k, v in body.items() if v is not None})})

    # A record without a geometry: not in a block, no field of its own.
    # Nor a slab: its walls are the drawing's (docs/adr/0722 §1).
    files["slab-in-block.kcad"] = with_blocks([block(1, "Döşeme", [cmap({"slab": cmap({"attrs": cmap({}), "layerId": text("0"),
        "slab": opaque({"parts": [{"outer": {"pts": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}, {"x": 1.0, "y": 1.0}]}}],
                        "thickness": 0.15})})})])], version=123)
    files["pointcloud-in-schema-30.kcad"] = in_schema(30, cloud_of())
    files["pointcloud-in-block.kcad"] = with_blocks([block(1, "Bulut", [cmap({"pointcloud": cmap({"attrs": cmap({}), "layerId": text("0"), "sources": array([cloud_file()]), "bounds": cloud_bounds, "count": uint(71212), "srid": uint(5256), "style": cmap({"render": text("rgb"), "size": f64(2.0)})})})])], version=31)
    files["pointcloud-no-files.kcad"] = in_schema(31, cloud_of(sources=[], count=uint(0)))
    files["pointcloud-two-sources.kcad"] = in_schema(31, cloud_of(sources=[cloud_file(url=text("https://ornek.org/koy.laz"))]))
    files["pointcloud-no-source.kcad"] = in_schema(31, cloud_of(sources=[cloud_file(file=None)]))
    files["pointcloud-url-ftp.kcad"] = in_schema(31, cloud_of(sources=[cloud_file(file=None, url=text("ftp://ornek.org/koy.laz"))]))
    files["pointcloud-format-unknown.kcad"] = in_schema(31, cloud_of(sources=[cloud_file(format=text("e57"))]))
    files["pointcloud-count-not-sum.kcad"] = in_schema(31, cloud_of(count=uint(71213)))
    files["pointcloud-bounds-five.kcad"] = in_schema(31, cloud_of(bounds=floats([487600.0, 4420300.0, 838.9, 487720.0, 4420390.0])))
    files["pointcloud-bounds-upside-down.kcad"] = in_schema(31, cloud_of(bounds=floats([487720.0, 4420300.0, 838.9, 487600.0, 4420390.0, 862.7])))
    files["pointcloud-ramp-without-range.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("elevation"), "size": f64(2.0)})))
    files["pointcloud-size-zero.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("rgb"), "size": f64(0.0)})))
    files["pointcloud-hidden-unsorted.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("classification"), "hidden": array([uint(7), uint(2)]), "size": f64(2.0)})))
    files["pointcloud-hidden-empty.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("classification"), "hidden": array([]), "size": f64(2.0)})))
    files["pointcloud-invert-false.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("rgb"), "invert": boolean(False), "size": f64(2.0)})))
    files["pointcloud-px-written.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("rgb"), "size": f64(2.0), "sizeUnit": text("px")})))
    files["pointcloud-round-written.kcad"] = in_schema(31, cloud_of(style=cmap({"render": text("rgb"), "size": f64(2.0), "shape": text("round")})))
    files["pointcloud-opacity-low.kcad"] = in_schema(31, cloud_of(opacity=f64(0.05)))
    # A text's curve is schema 25's (docs/adr/0196 §1): in schema 24 an unknown field; a vertex at least, as many
    # bulges as vertices, some length, a text of one line, not linked; only `pts` and `bulges` in it.
    def curve(pts, bulges=None, **extra):
        body = {"pts": array([point({"x": x, "y": y}) for x, y in pts]), **({"bulges": array([f64(b) for b in bulges])} if bulges is not None else {}), **extra}
        return cmap(body)

    files["text-path-in-schema-24.kcad"] = in_schema(24, text_of(path=curve([(20.0, 0.0)])))
    files["text-path-empty.kcad"] = in_schema(25, text_of(path=curve([])))
    files["text-path-bulges-count.kcad"] = in_schema(25, text_of(path=curve([(10.0, 0.0), (20.0, 2.0)], [0.2])))
    files["text-path-zero-length.kcad"] = in_schema(25, text_of(path=curve([(0.0, 0.0)])))
    files["text-path-line-break.kcad"] = in_schema(25, text_of(text=text("R-12\nAda"), path=curve([(20.0, 0.0)])))
    files["text-path-box.kcad"] = in_schema(25, text_of(boxWidth=f64(10.0), path=curve([(20.0, 0.0)])))
    files["text-path-linked.kcad"] = in_schema(25, text_of(labelOf=blob(uid_bytes("0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001")), labelScale=f64(500.0), path=curve([(20.0, 0.0)])))
    files["text-path-unknown-field.kcad"] = in_schema(25, text_of(path=curve([(20.0, 0.0)], turn=f64(1.0))))
    files["text-path-without-pts.kcad"] = in_schema(25, text_of(path=cmap({"bulges": array([f64(0.1)])})))
    files["table-source-file-objects.kcad"] = in_schema(22, table_of(source=cmap({"kind": text("file"), "name": text("a.csv"), "objects": array([blob(uid_bytes(m["uids"][0]))])})))
    files["table-bold-without-font.kcad"] = in_schema(22, table_of(bold=boolean(True)))
    files["attribute-width-factor-negative.kcad"] = with_blocks([block(1, "Rögar", attributes=array([cmap({"p": point({"x": 0.0, "y": 0.0}), "tag": text("NO"), "height": f64(0.5), "rotation": f64(0.0), "widthFactor": f64(-1.0)})]))], version=7)
    # A leader is schema 8's (docs/adr/0146): in schema 7 an unknown kind; two vertices or more, a positive height,
    # a note that is not empty, an arrowhead by one of its names (the filled arrow has none), `mask` only when true.
    def leader_of(**extra):
        tip = point(one["p"])
        end = point({"x": one["p"]["x"] + 8.0, "y": one["p"]["y"] + 6.0})
        return cmap({"leader": cmap({**common, "pts": array([tip, end]), "text": text("Mevcut bina"), "height": f64(2.5), "rotation": f64(0.0), **extra})})

    files["leader-in-schema-7.kcad"] = in_schema(7, leader_of())
    files["leader-one-vertex.kcad"] = in_schema(8, leader_of(pts=array([point(one["p"])])))
    files["leader-zero-height.kcad"] = in_schema(8, leader_of(height=f64(0.0)))
    files["leader-empty-note.kcad"] = in_schema(8, leader_of(text=text("")))
    files["leader-filled-arrow.kcad"] = in_schema(8, leader_of(arrow=text("filled")))
    files["leader-mask-false.kcad"] = in_schema(8, leader_of(mask=boolean(False)))
    # The new dimensions are schema 9's (docs/adr/0147): in schema 8 the kinds are unknown values and the fields
    # unknown fields; an arc length and a jogged radius have their centre, a slope its two elevations and nothing
    # else has them; an ordinate's axis is 0 or 90; `mask` is written only when true.
    def dimension_of(**extra):
        a = point(one["p"])
        b = point({"x": one["p"]["x"] + 10.0, "y": one["p"]["y"]})
        return cmap({"dimension": cmap({**common, "a": a, "b": b, "offset": f64(2.0), "height": f64(2.5), **extra})})

    centre = point({"x": one["p"]["x"] + 5.0, "y": one["p"]["y"] - 5.0})
    files["dimension-ordinate-in-schema-8.kcad"] = in_schema(8, dimension_of(style=text("ordinate"), angle=f64(0.0)))
    files["dimension-mask-in-schema-8.kcad"] = in_schema(8, dimension_of(mask=boolean(True)))
    files["dimension-arc-length-without-centre.kcad"] = in_schema(9, dimension_of(style=text("arcLength")))
    files["dimension-jogged-without-centre.kcad"] = in_schema(9, dimension_of(style=text("jogged")))
    files["dimension-slope-without-elevations.kcad"] = in_schema(9, dimension_of(style=text("slope"), za=f64(105.0)))
    files["dimension-elevations-off-slope.kcad"] = in_schema(9, dimension_of(style=text("arcLength"), c=centre, za=f64(105.0)))
    files["dimension-ordinate-axis.kcad"] = in_schema(9, dimension_of(style=text("ordinate"), angle=f64(45.0)))
    files["dimension-mask-false.kcad"] = in_schema(9, dimension_of(mask=boolean(False)))
    files["unknown-kind.kcad"] = container(with_parts({**parts, "entities": array([cmap({"block": cmap({**body, "uid": blob(uid_bytes(m["uids"][0]))})})])}))
    files["two-kinds.kcad"] = container(with_parts({**parts, "entities": array([cmap({"line": cmap({}), "point": cmap({**body, "uid": blob(uid_bytes(m["uids"][0]))})})])}))
    files["point-three-numbers.kcad"] = container(with_parts({**parts, "origin": array([f64(1.0), f64(2.0), f64(3.0)])}))
    top = m["layers"][0]
    nulled = cmap(
        {
            "id": text(top["id"]),
            "name": text(top["name"]),
            "type": text(top["type"]),
            "visible": boolean(top["visible"]),
            "locked": boolean(top["locked"]),
            "expanded": boolean(top["expanded"]),
            "style": cmap({**layer_style_parts(top["style"]), "renderer": b"\xf6"}),
            "children": array([]),
        }
    )
    files["null-renderer.kcad"] = container(with_parts({**parts, "layers": array([nulled])}))
    # A layer's own snapping is schema 10's (docs/adr/0163 §4): in schema 9 an unknown field; on a group, `off: false`,
    # both or neither, an empty list, a repeated or an unknown kind (quadrant comes with endpoint) a bad value.
    def snapped(snap, kind="layer"):
        node = {
            "id": text(top["id"]),
            "name": text(top["name"]),
            "snap": snap,
            "type": text(kind),
            "visible": boolean(top["visible"]),
            "locked": boolean(top["locked"]),
            "expanded": boolean(top["expanded"]),
            "style": cmap(layer_style_parts(top["style"])),
            "children": array([]),
        }
        return cmap({**parts, "layers": array([cmap(node)])})

    off = cmap({"off": boolean(True)})
    files["layer-snap-in-schema-9.kcad"] = container(root(snapped(off), version=uint(9)))
    files["layer-snap-on-group.kcad"] = container(root(snapped(off, "group"), version=uint(10)))
    files["layer-snap-off-false.kcad"] = container(root(snapped(cmap({"off": boolean(False)})), version=uint(10)))
    files["layer-snap-both.kcad"] = container(root(snapped(cmap({"off": boolean(True), "kinds": array([text("endpoint")])})), version=uint(10)))
    files["layer-snap-empty.kcad"] = container(root(snapped(cmap({})), version=uint(10)))
    files["layer-snap-empty-kinds.kcad"] = container(root(snapped(cmap({"kinds": array([])})), version=uint(10)))
    files["layer-snap-unknown-kind.kcad"] = container(root(snapped(cmap({"kinds": array([text("quadrant")])})), version=uint(10)))
    files["layer-snap-repeated-kind.kcad"] = container(root(snapped(cmap({"kinds": array([text("endpoint"), text("endpoint")])})), version=uint(10)))
    # A layer's fields are schema 26's: in schema 25 an unknown field; on a group, an empty list, a
    # name twice (folded), a default that is not the canonical text, `required: false`, an unknown kind, a fraction
    # digit count on a text, a negative length a bad value; an unknown key, a field without its kind, a value without
    # its label refused as such.
    def with_fields(field_list, kind="layer", version=26):
        node = {
            "id": text(top["id"]),
            "name": text(top["name"]),
            "fields": array(field_list),
            "type": text(kind),
            "visible": boolean(top["visible"]),
            "locked": boolean(top["locked"]),
            "expanded": boolean(top["expanded"]),
            "style": cmap(layer_style_parts(top["style"])),
            "children": array([]),
        }
        return container(root(cmap({**parts, "layers": array([cmap(node)])}), version=uint(version)))

    def field(name="Ada", kind="text", **extra):
        return cmap({"name": text(name), "kind": text(kind), **extra})

    files["layer-fields-in-schema-25.kcad"] = with_fields([field()], version=25)
    files["layer-fields-on-group.kcad"] = with_fields([field()], kind="group")
    files["layer-fields-empty.kcad"] = with_fields([])
    files["layer-fields-repeated-name.kcad"] = with_fields([field("İl"), field("il")])
    files["layer-fields-bad-default.kcad"] = with_fields([field("Kat", "integer", default=text("03"))])
    files["layer-fields-required-false.kcad"] = with_fields([field(required=boolean(False))])
    files["layer-fields-unknown-kind.kcad"] = with_fields([field(kind="time")])
    files["layer-fields-scale-on-text.kcad"] = with_fields([field(scale=uint(2))])
    files["layer-fields-negative-length.kcad"] = with_fields([field(length=integer(-1))])
    files["layer-fields-unknown-field.kcad"] = with_fields([field(unit=text("m"))])
    files["layer-fields-without-kind.kcad"] = with_fields([cmap({"name": text("Ada")})])
    files["layer-fields-choice-without-label.kcad"] = with_fields([field(values=array([cmap({"code": text("K")})]))])

    def on_layer(extra, node_type="layer", schema=32, settings_extra=None, entities=None):
        node = {
            "id": text(top["id"]),
            "name": text(top["name"]),
            **extra,
            "type": text(node_type),
            "visible": boolean(top["visible"]),
            "locked": boolean(top["locked"]),
            "expanded": boolean(top["expanded"]),
            "style": cmap(layer_style_parts(top["style"])),
            "children": array([]),
        }
        body = {**parts, "layers": array([cmap(node)])}
        body["entities"] = array([]) if entities is None else entities
        if settings_extra:
            body["settings"] = cmap({**settings_parts(m["settings"]), **settings_extra})
        return container(root(cmap(body), version=uint(schema)))

    # The project's variables are schema 37's: in schema 36 an unknown field; every rule of the
    # contract's `variables_problem` broken one at a time; an empty list and an unknown field refused as such.
    def var(**fields_):
        base = {"kind": text("text"), "name": text("is_no")}
        base.update(fields_)
        return cmap(base)

    def with_variables(list_, schema=37):
        return on_layer({}, schema=schema, settings_extra={"variables": array(list_)})

    files["variables-in-schema-36.kcad"] = with_variables([var()], schema=36)
    files["variables-empty.kcad"] = with_variables([])
    files["variable-duplicate.kcad"] = with_variables([var(), var(name=text("IS_NO"))])
    files["variable-bad-name.kcad"] = with_variables([var(name=text("1a"))])
    files["variable-builtin-name.kcad"] = with_variables([var(name=text("Proje_Adı"))])
    files["variable-number-text.kcad"] = with_variables([var(kind=text("number"), value=text("12"))])
    files["variable-bad-date.kcad"] = with_variables([var(kind=text("date"), value=text("2026-02-29"))])
    files["variable-unknown-kind.kcad"] = with_variables([var(kind=text("list"))])
    files["variable-unknown-field.kcad"] = with_variables([var(note=text("x"))])
    files["variable-no-kind.kcad"] = with_variables([cmap({"name": text("is_no")})])

    forbid = lambda field="tur", *values: cmap({"field": text(field), "values": array([text(v) for v in (values or ("yaya",))])})  # noqa: E731

    # The project's sheet book is schema 44's (docs/adr/0251): in schema 43 an unknown field; the book a map and
    # required; a picture's bytes held to its 32-byte SHA-256, none given twice; an empty picture list refused; a field
    # neither the book's map nor a picture has, unknown.
    logo = b"\x89PNG\r\n\x1a\n KentOS"
    logo_sha = hashlib.sha256(logo).digest()

    def picture_(raw=logo, sha=None, **extra):
        return cmap({"bytes": blob(raw), "sha256": blob(hashlib.sha256(raw).digest() if sha is None else sha), **extra})

    def sheeted(sheets_map, schema=44):
        return container(root(cmap({**parts, "sheets": sheets_map}), version=uint(schema)))

    book_ = opaque({"schema": "kentos.sheet/1", "sheets": []})
    files["sheets-in-schema-43.kcad"] = sheeted(cmap({"book": book_}), schema=43)
    files["sheets-book-not-a-map.kcad"] = sheeted(cmap({"book": opaque(["kentos.sheet/1"])}))
    files["sheets-book-missing.kcad"] = sheeted(cmap({"pictures": array([picture_()])}))
    files["sheets-unknown-field.kcad"] = sheeted(cmap({"book": book_, "assets": array([])}))
    files["sheets-pictures-empty.kcad"] = sheeted(cmap({"book": book_, "pictures": array([])}))
    files["sheets-picture-digest.kcad"] = sheeted(cmap({"book": book_, "pictures": array([picture_(sha=hashlib.sha256(b"baska").digest())])}))
    files["sheets-picture-twice.kcad"] = sheeted(cmap({"book": book_, "pictures": array([picture_(), picture_()])}))
    files["sheets-picture-sha256-length.kcad"] = sheeted(cmap({"book": book_, "pictures": array([picture_(sha=logo_sha[:31])])}))
    files["sheets-picture-unknown-field.kcad"] = sheeted(cmap({"book": book_, "pictures": array([picture_(name=text("logo.png"))])}))

    # The request ledger is schema 45's (docs/adr/0253 §6): in schema 44 an unknown field; not empty; each request's
    # fields its own, all of them but the answer required; the id by its rule and once; the fingerprint 16 bytes; the
    # status done or undone; the revision decimal digits; the version from 1.
    def request_(**over):
        base = {
            "status": text("done"),
            "command": text("cad.entities.delete"),
            "version": uint(1),
            "revision": text("3"),
            "requestId": text("istek-1"),
            "fingerprint": blob(bytes(range(16))),
        }
        return cmap({k: v for k, v in {**base, **over}.items() if v is not None})

    def requested(entries, schema=45):
        return container(root(cmap({**parts, "requests": array(entries)}), version=uint(schema)))

    files["requests-in-schema-44.kcad"] = requested([request_()], schema=44)
    files["requests-empty.kcad"] = requested([])
    files["requests-unknown-field.kcad"] = requested([request_(note=text("?"))])
    files["requests-missing-field.kcad"] = requested([request_(fingerprint=None)])
    files["requests-fingerprint-length.kcad"] = requested([request_(fingerprint=blob(bytes(15)))])
    files["requests-status.kcad"] = requested([request_(status=text("lost"))])
    files["requests-twice.kcad"] = requested([request_(), request_(revision=text("4"))])
    files["requests-id.kcad"] = requested([request_(requestId=text("boşluk var"))])
    files["requests-revision.kcad"] = requested([request_(revision=text("x1"))])
    files["requests-version-zero.kcad"] = requested([request_(version=uint(0))])

    # A layer's composition is schema 41's (docs/adr/0226 §3, §4): in schema 40 an unknown field; on a layer only; what
    # says nothing is not written (an opacity of 1, the normal mode, a mask's switch off); the contract's rules one at a
    # time. A target the tree lacks is skipped when drawn, not refused (the reader's tests read one).
    def composed_(compose, node_type="layer", schema=41):
        node = lambda nid, name, t, extra: cmap({
            "id": text(nid), "name": text(name), **extra, "type": text(t), "visible": boolean(True), "locked": boolean(False),
            "expanded": boolean(True), "style": cmap(layer_style_parts(top["style"])), "children": array([]),
        })
        tree = [node(top["id"], top["name"], node_type, {"compose": compose}), node("hat", "Hatlar", "layer", {})]
        return container(root(cmap({**parts, "layers": array(tree), "entities": array([])}), version=uint(schema)))

    def mask_(**f):
        base = {"labels": boolean(True), "size": f64(1.0), "targets": array([text("hat")]), **f}
        return cmap({k: v for k, v in base.items() if v is not None})

    files["compose-in-schema-40.kcad"] = composed_(cmap({"opacity": f64(0.5)}), schema=40)
    files["compose-on-group.kcad"] = composed_(cmap({"opacity": f64(0.5)}), node_type="group")
    files["compose-empty.kcad"] = composed_(cmap({}))
    files["compose-opacity-one.kcad"] = composed_(cmap({"opacity": f64(1.0)}))
    files["compose-opacity-above-one.kcad"] = composed_(cmap({"opacity": f64(1.5)}))
    files["compose-blend-normal.kcad"] = composed_(cmap({"blend": text("normal")}))
    files["compose-blend-unknown.kcad"] = composed_(cmap({"blend": text("dissolve")}))
    files["compose-unknown-field.kcad"] = composed_(cmap({"opacity": f64(0.5), "shadow": boolean(True)}))
    files["mask-without-source.kcad"] = composed_(cmap({"mask": mask_(labels=None)}))
    files["mask-switch-off.kcad"] = composed_(cmap({"mask": mask_(markers=boolean(False))}))
    files["mask-size-above-ten.kcad"] = composed_(cmap({"mask": mask_(size=f64(10.5))}))
    files["mask-without-targets.kcad"] = composed_(cmap({"mask": mask_(targets=None)}))
    files["mask-targets-empty.kcad"] = composed_(cmap({"mask": mask_(targets=array([]))}))
    files["mask-target-twice.kcad"] = composed_(cmap({"mask": mask_(targets=array([text("hat"), text("hat")]))}))

    files["big-negative.kcad"] = container(with_parts({**parts, "styles": cmap({"items": array([b"\x3b" + b"\xff" * 8]), "categories": array([])})}))
    files["bytes-in-opaque.kcad"] = container(with_parts({**parts, "styles": cmap({"items": array([blob(b"\x01")]), "categories": array([])})}))
    files["bad-enum.kcad"] = container(with_parts({**parts, "settings": cmap({**settings_parts(m["settings"]), "areaUnit": text("acre")})}))
    # A local project's drawing unit is schema 11's (docs/adr/0165 §2): in schema 10 it is an unknown field; only
    # mm, cm and m are units.
    files["drawing-unit-in-schema-10.kcad"] = container(root(cmap({**parts, "settings": cmap({**settings_parts(m["settings"]), "drawingUnit": text("mm")})}), version=uint(10)))
    files["drawing-unit-unknown.kcad"] = container(root(cmap({**parts, "settings": cmap({**settings_parts(m["settings"]), "drawingUnit": text("km")})}), version=uint(11)))
    # A second coordinate system is schema 12's (docs/adr/0167 §1): in schema 11 it is an unknown field; it is another
    # system than the project's own, and a local project has none.
    with_second = lambda second, **more: cmap({**parts, "settings": cmap({**settings_parts({**m["settings"], **more}), "secondSrid": uint(second)})})
    files["second-srid-in-schema-11.kcad"] = container(root(with_second(2322), version=uint(11)))
    files["second-srid-zero.kcad"] = container(root(with_second(0), version=uint(12)))
    files["second-srid-same.kcad"] = container(root(with_second(m["settings"]["srid"]), version=uint(12)))
    files["second-srid-local.kcad"] = container(root(with_second(2322, srid=0), version=uint(12)))
    files["srid-range.kcad"] = container(with_parts({**parts, "settings": cmap({**settings_parts(m["settings"]), "srid": uint(1 << 32)})}))
    # The project's own systems and datum choices are schema 13's (docs/adr/0168): unknown fields in schema 12; a
    # definition of the project's own only without an EPSG code, a second one only instead of a second EPSG code and with
    # a system to be the second of; every definition and choice by its rules.
    tm = {"kind": text("tm"), "datum": text("TUREF"), "centralMeridian": f64(30.0), "scaleFactor": f64(1.0),
          "falseEasting": f64(200000.0), "falseNorthing": f64(0.0)}
    definition = lambda system, name="Tanım": cmap({"name": text(name), "system": cmap(system)})
    with_settings = lambda version, srid=0, **more: container(root(cmap({**parts, "settings": cmap(
        {**settings_parts({**m["settings"], "srid": srid}), **more})}), version=uint(version)))
    files["custom-crs-in-schema-12.kcad"] = with_settings(12, customCrs=definition(tm))
    files["custom-crs-with-srid.kcad"] = with_settings(13, srid=5254, customCrs=definition(tm))
    files["second-custom-with-second-srid.kcad"] = with_settings(13, srid=5254, secondSrid=uint(2320),
                                                                 secondCustomCrs=definition(tm))
    files["second-custom-without-system.kcad"] = with_settings(13, srid=0, secondCustomCrs=definition(tm))
    files["custom-crs-kind-unknown.kcad"] = with_settings(13, customCrs=definition({**tm, "kind": text("lambert")}))
    files["custom-crs-field-of-other-kind.kcad"] = with_settings(13, customCrs=definition(
        {**tm, "plane": cmap({"kind": text("similarity"), "east": f64(0.0), "north": f64(0.0), "rotation": f64(0.0),
                              "scale": f64(1.0)})}))
    files["custom-crs-two-datums.kcad"] = with_settings(13, customCrs=definition({**tm, "customDatum": cmap(
        {"name": text("D"), "ellipsoid": cmap({"name": text("E"), "semiMajor": f64(6378000.0),
                                                "inverseFlattening": f64(298.0)})})}))
    files["custom-crs-flat-ellipsoid.kcad"] = with_settings(13, customCrs=definition({**{k: v for k, v in tm.items() if k != "datum"},
        "customDatum": cmap({"name": text("D"), "ellipsoid": cmap({"name": text("E"), "semiMajor": f64(6378000.0),
                                                                    "inverseFlattening": f64(0.5)})})}))
    folded = cmap({"kind": text("affine"), **{k: f64(v) for k, v in zip("abcdef", (1.0, 2.0, 0.0, 2.0, 4.0, 0.0))}})
    files["custom-crs-folded-plane.kcad"] = with_settings(13, customCrs=definition(
        {"kind": text("local"), "base": cmap({"srid": uint(5254)}), "plane": folded}))
    local_base = cmap({"definition": definition({"kind": text("local"), "base": cmap({"srid": uint(5254)}),
                                                  "plane": cmap({"kind": text("similarity"), "east": f64(0.0), "north": f64(0.0),
                                                                 "rotation": f64(0.0), "scale": f64(1.0)})})})
    files["custom-crs-local-base.kcad"] = with_settings(13, customCrs=definition(
        {"kind": text("local"), "base": local_base, "plane": cmap({"kind": text("similarity"), "east": f64(0.0),
                                                                   "north": f64(0.0), "rotation": f64(0.0), "scale": f64(1.0)})}))
    files["custom-crs-rotation-two.kcad"] = with_settings(13, customCrs=definition({**{k: v for k, v in tm.items() if k != "datum"},
        "customDatum": cmap({"name": text("D"), "ellipsoid": cmap({"name": text("E"), "semiMajor": f64(6378000.0),
                                                                    "inverseFlattening": f64(298.0)}),
                             "toWgs84": cmap({"translation": array([f64(1.0)] * 3), "rotation": array([f64(0.0)] * 2),
                                              "scale": f64(0.0), "convention": text("positionVector")})})}))
    seven = cmap({"translation": array([f64(1.0)] * 3), "rotation": array([f64(0.0)] * 3), "scale": f64(0.0),
                  "convention": text("positionVector")})
    choice = lambda a, b, **more: cmap({"from": text(a), "to": text(b), "name": text("Seçim"), **more})
    files["datum-transform-same.kcad"] = with_settings(13, srid=5254, datumTransforms=array([choice("ED50", "ED50", helmert=seven)]))
    files["datum-transform-twice.kcad"] = with_settings(13, srid=5254, datumTransforms=array(
        [choice("ED50", "TUREF", helmert=seven), choice("TUREF", "ED50", helmert=seven)]))
    files["datum-transform-both.kcad"] = with_settings(13, srid=5254, datumTransforms=array([choice(
        "ED50", "TUREF", helmert=seven, grid=cmap({"id": text("a" * 64), "file": text("g.gsb"), "size": uint(10)}))]))
    files["datum-transform-grid-id.kcad"] = with_settings(13, srid=5254, datumTransforms=array([choice(
        "ED50", "TUREF", grid=cmap({"id": text("A" * 64), "file": text("g.gsb"), "size": uint(10)}))]))
    # The layer states are schema 19's (docs/adr/0177 §4): an unknown field in schema 18; an id and a name, neither empty
    # nor twice; in a state, no node empty or twice; a visibility that is a bool.
    node = lambda n, **more: cmap({"node": text(n), "visible": b"\xf5", **more})
    state = lambda i, name, nodes=None: cmap({"id": text(i), "name": text(name), "nodes": array(nodes if nodes is not None else [node("0")])})
    files["layer-states-in-schema-18.kcad"] = with_settings(18, layerStates=array([state("a", "Görünüm")]))
    files["layer-states-empty-id.kcad"] = with_settings(19, layerStates=array([state("", "Görünüm")]))
    files["layer-states-same-id.kcad"] = with_settings(19, layerStates=array([state("a", "Görünüm"), state("a", "Baskı")]))
    files["layer-states-empty-name.kcad"] = with_settings(19, layerStates=array([state("a", "  ")]))
    files["layer-states-same-name.kcad"] = with_settings(19, layerStates=array([state("a", "Görünüm"), state("b", " Görünüm")]))
    files["layer-states-same-node.kcad"] = with_settings(19, layerStates=array([state("a", "Görünüm", [node("0"), node("0")])]))
    files["layer-states-visible-not-bool.kcad"] = with_settings(19, layerStates=array([state("a", "Görünüm", [cmap({"node": text("0"), "visible": uint(1)})])]))
    files["layer-states-without-visible.kcad"] = with_settings(19, layerStates=array([state("a", "Görünüm", [cmap({"node": text("0")})])]))
    # A state node's freeze and printing are schema 55's (docs/adr/0311 §3); its path only an exported file's.
    files["layer-states-frozen-in-schema-54.kcad"] = with_settings(54, layerStates=array([state("a", "Görünüm", [node("0", frozen=b"\xf4")])]))
    files["layer-states-path.kcad"] = with_settings(55, layerStates=array([state("a", "Görünüm", [node("0", path=text("0"))])]))
    # The line types and their scale are schema 56's (docs/adr/0313 §1): unknown fields in 55; the scale never 1, the
    # list never empty, a name once.
    def line_type_of(name):
        return cmap({"name": text(name), "unit": text("paper"), "elements": array([cmap({"length": f64(1.0)}), cmap({"length": f64(-1.0)})])})
    files["line-type-scale-in-schema-55.kcad"] = with_settings(55, lineTypeScale=f64(2.0))
    files["line-type-scale-one.kcad"] = with_settings(56, lineTypeScale=f64(1.0))
    files["line-types-empty.kcad"] = with_settings(56, lineTypes=array([]))
    files["line-types-same-name.kcad"] = with_settings(56, lineTypes=array([line_type_of("KESIK"), line_type_of("kesik")]))
    # The annotation heights, a dimension's lines and a leader's DXF arrowheads are schema 30's (docs/adr/0205): in
    # schema 29 unknown fields and unknown values; heights not empty, of a known kind, floats over 0 and at most 100 mm;
    # colours #RRGGBB, weights 0 to 100 mm, line types by name; an arrowhead's size 0.1 to 10 times the note's height.
    files["annotation-in-schema-29.kcad"] = with_settings(29, annotation=cmap({"text": f64(3.5)}))
    files["annotation-empty.kcad"] = with_settings(30, annotation=cmap({}))
    files["annotation-zero.kcad"] = with_settings(30, annotation=cmap({"leader": f64(0.0)}))
    files["annotation-too-tall.kcad"] = with_settings(30, annotation=cmap({"dimension": f64(101.0)}))
    files["annotation-unknown-kind.kcad"] = with_settings(30, annotation=cmap({"label": f64(2.0)}))
    files["annotation-int.kcad"] = with_settings(30, annotation=cmap({"text": uint(3)}))
    files["dimension-lines-in-schema-29.kcad"] = in_schema(29, dimension_of(dimLineColor=text("#C0392B")))
    files["dimension-line-colour-not-hex.kcad"] = in_schema(30, dimension_of(dimLineColor=text("red")))
    files["dimension-ext-weight-negative.kcad"] = in_schema(30, dimension_of(extWeight=f64(-0.1)))
    files["dimension-line-type-unknown.kcad"] = in_schema(30, dimension_of(dimLineType=text("zigzag")))
    files["dimension-style-lines-in-schema-29.kcad"] = with_styles(29, dimensionStyles=array([dimension_style(textColor=text("#1F4E79"))]))
    files["dimension-style-text-colour-short.kcad"] = with_styles(30, dimensionStyles=array([dimension_style(textColor=text("#F00"))]))
    files["dimension-style-line-weight-too-big.kcad"] = with_styles(30, dimensionStyles=array([dimension_style(dimLineWeight=f64(101.0))]))
    files["leader-arrow-closed-in-schema-29.kcad"] = in_schema(29, leader_of(arrow=text("closed")))
    files["leader-arrow-size-in-schema-29.kcad"] = in_schema(29, leader_of(arrowSize=f64(1.5)))
    files["leader-arrow-size-too-small.kcad"] = in_schema(30, leader_of(arrowSize=f64(0.05)))
    files["leader-arrow-size-too-big.kcad"] = in_schema(30, leader_of(arrowSize=f64(10.5)))
    files["leader-arrow-unknown.kcad"] = in_schema(30, leader_of(arrow=text("filled")))
    files["bad-source.kcad"] = container(with_parts({**parts, "migratedFrom": cmap({"format": text("kentos.document"), "version": uint(1), "sourceSha256": blob(bytes(31))})}))
    return files


def settings_parts(s):
    out = {"srid": uint(s["srid"]), "lengthDecimals": uint(s["lengthDecimals"]), "areaDecimals": uint(s["areaDecimals"]), "areaUnit": text(s["areaUnit"]), "angleUnit": text(s["angleUnit"]), "plotScale": f64(s["plotScale"])}
    for k in ("workspace", "drawingFont", "drawingUnit"):
        if k in s:
            out[k] = text(s[k])
    return out


def layer_style_parts(s):
    return {"color": text(s["color"]), "lineType": text(s["lineType"]), "lineWeight": f64(s["lineWeight"])}


# ── Writing and checking ────────────────────────────────────────────────


def another_writers(drawing):
    """`drawing` after another writer of the format edited it: a point's name, a line's end, the ellipse gone, a new point,
    a layer unlocked (apps/desktop/src/shell/document.rs applies the same edits by hand)."""
    d = json.loads(json.dumps(drawing))
    first = lambda kind: next(e for e in d["entities"] if e["kind"] == kind)
    first("point")["attrs"] = {"Ad": "P1-web"}
    first("line")["b"]["x"] += 1.5
    remove(d, "ellipse")
    d["entities"].append({"kind": "point", "id": 13, "layerId": "cizim", "attrs": {"Ad": "P2-web"}, "p": {"x": 486520.125, "y": 4420195.75}})
    d["uids"].append("0192f5a0-7c3e-7000-8000-00000000e001")
    tree_layer(d["layers"], "bina")["locked"] = False
    return d


def the_desktops(drawing):
    """`drawing` after the desktop's edits: the parcel's attribute, the text gone, a layer shown."""
    d = json.loads(json.dumps(drawing))
    next(e for e in d["entities"] if e["kind"] == "polygon")["attrs"]["Nitelik"] = "Arsa"
    remove(d, "text")
    tree_layer(d["layers"], "cizim")["visible"] = True
    return d


def remove(d, kind):
    """Takes the drawing's first object of `kind` and its persistent id out; the later ones' slots move up."""
    i = next(i for i, e in enumerate(d["entities"]) if e["kind"] == kind)
    del d["entities"][i], d["uids"][i]
    for slot, e in enumerate(d["entities"], 1):
        e["id"] = slot


def tree_layer(nodes, id_):
    """The node named `id_` in a layer tree."""
    for n in nodes:
        found = n if n["id"] == id_ else tree_layer(n["children"], id_)
        if found:
            return found
    return None


def build():
    """Every fixture file: {path relative to DIR: bytes}."""
    out = {}
    minimal = load("minimal.json")
    drawing = load("drawing.json")
    moved = migrated()
    out["migrated.json"] = json_text(moved).encode("utf-8")
    out["minimal.kcad"] = container(document(minimal))
    out["drawing.kcad"] = container(document(drawing))
    out["migrated.kcad"] = container(document(moved))
    theirs = another_writers(moved)
    out["exchange/web-edited.kcad"] = container(document(theirs))
    out["exchange/desktop-edited.kcad"] = container(document(the_desktops(theirs)))
    out["line-weights.kcad"] = container(document(load("line-weights.json")))
    out["elevations.kcad"] = container(document(load("elevations.json")))
    out["parts.kcad"] = container(document(load("parts.json")))
    out["blocks.kcad"] = container(document(load("blocks.json")))
    out["texts.kcad"] = container(document(load("texts.json")))
    out["leaders.kcad"] = container(document(load("leaders.json")))
    out["dimensions.kcad"] = container(document(load("dimensions.json")))
    out["layer-snap.kcad"] = container(document(load("layer-snap.json")))
    out["drawing-unit.kcad"] = container(document(load("drawing-unit.json")))
    out["second-crs.kcad"] = container(document(load("second-crs.json")))
    out["custom-crs.kcad"] = container(document(load("custom-crs.json")))
    out["custom-second-crs.kcad"] = container(document(load("custom-second-crs.json")))
    out["custom-geographic.kcad"] = container(document(load("custom-geographic.json")))
    out["multi-part-lines.kcad"] = container(document(load("multi-part-lines.json")))
    out["linked-texts.kcad"] = container(document(load("linked-texts.json")))
    out["layer-states.kcad"] = container(document(load("layer-states.json")))
    out["paragraphs.kcad"] = container(document(load("paragraphs.json")))
    out["styles.kcad"] = container(document(load("styles.json")))
    out["tables.kcad"] = container(document(load("tables.json")))
    out["hatches.kcad"] = container(document(load("hatches.json")))
    out["images.kcad"] = container(document(load("images.json")))
    out["text-paths.kcad"] = container(document(load("text-paths.json")))
    out["layer-fields.kcad"] = container(document(load("layer-fields.json")))
    out["rasters.kcad"] = container(document(load("rasters.json")))
    out["annotation.kcad"] = container(document(load("annotation.json")))
    out["pointclouds.kcad"] = container(document(load("pointclouds.json")))
    out["variables.kcad"] = container(document(load("variables.json")))
    out["multidim.kcad"] = container(document(load("multidim.json")))
    out["measures.kcad"] = container(document(load("measures.json")))
    out["attachments.kcad"] = container(document(load("attachments.json")))
    out["compose.kcad"] = container(document(load("compose.json")))
    out["dimension-refs.kcad"] = container(document(load("dimension-refs.json")))
    out["dimension-rules.kcad"] = container(document(load("dimension-rules.json")))
    out["dimension-options.kcad"] = container(document(load("dimension-options.json")))
    out["dimension-marks.kcad"] = container(document(load("dimension-marks.json")))
    out["overrides.kcad"] = container(document(load("overrides.json")))
    out["annotative.kcad"] = container(document(load("annotative.json")))
    out["paragraph-layout.kcad"] = container(document(load("paragraph-layout.json")))
    for name in ("text-engine-only", "text-engine-blocks"):
        profile = document(load(name + ".json"))
        assert profile.count(b"\x67version\x18\xa3") == 1
        out[name + ".kcad"] = container(profile)
        out["broken/" + name + "-in-schema-162.kcad"] = container(
            profile.replace(b"\x67version\x18\xa3", b"\x67version\x18\xa2"))
    shapes = document(load("shape-resources.json"))
    out["shape-resources.kcad"]=container(shapes)
    bad_shape=copy.deepcopy(load("shape-resources.json"))
    bad_shape["styles"]["items"][0]["sha256"]="0"*64
    out["broken/shape-resource-hash.kcad"]=container(document(bad_shape))
    duplicate_shape=copy.deepcopy(load("shape-resources.json"))
    duplicate_shape["styles"]["items"]*=2
    out["broken/shape-resource-duplicate.kcad"]=container(document(duplicate_shape))
    out["broken/shape-resources-in-schema-163.kcad"]=container(shapes.replace(b"\x67version\x18\xa4",b"\x67version\x18\xa3"))
    # Schema 184 (docs/adr/1120 §4): a text style's Big Font beside its SHX font and the unifont/Big Font
    # resources (fixtures/shx/v1); schema 183 refuses the field, a Big Font that is not an .shx file and a
    # unifont whose definition forbids embedding are bad values.
    shx_fonts = load("shx-fonts.json")
    shx_fonts_data = document(shx_fonts)
    assert shx_fonts_data.count(b"\x67version\x18\xb8") == 1, "SHX fonts are schema 184"
    out["shx-fonts.kcad"] = container(shx_fonts_data)
    out["broken/shx-fonts-in-schema-183.kcad"] = container(
        shx_fonts_data.replace(b"\x67version\x18\xb8", b"\x67version\x18\xb7"))
    not_shx = copy.deepcopy(shx_fonts)
    not_shx["settings"]["textStyles"][0]["bigFontFile"] = "kentos-big.ttf"
    out["broken/shx-fonts-big-font-not-shx.kcad"] = container(document(not_shx))
    sealed = copy.deepcopy(shx_fonts)
    raw = (Path(__file__).resolve().parents[2] / "fixtures" / "shx" / "v1" / "kentos-uni-noembed.shx").read_bytes()
    sealed["styles"]["items"][0]["data"] = "data:application/x-autocad-shx;base64," + base64.b64encode(raw).decode()
    sealed["styles"]["items"][0]["sha256"] = hashlib.sha256(raw).hexdigest()
    out["broken/shx-fonts-not-embeddable.kcad"] = container(document(sealed))
    unicode_text = document(load("text-engine.json"))
    assert unicode_text.count(b"\x67version\x18\xa3") == 1
    out["text-engine.kcad"] = container(unicode_text)
    out["broken/text-engine-in-schema-162.kcad"] = container(
        unicode_text.replace(b"\x67version\x18\xa3", b"\x67version\x18\xa2"))
    bad_engine = copy.deepcopy(load("text-engine.json"))
    bad_engine["entities"][0]["layout"]["engine"] = "future"
    out["broken/text-engine-unknown.kcad"] = container(document(bad_engine))
    out["text-fields.kcad"] = container(document(load("text-fields.json")))
    out["multileader.kcad"] = container(document(load("multileader.json")))
    # A table's cells' styles, formulas and fields, a linked file and a block schedule are schema 68's (docs/adr/0327):
    # in schema 67 an unknown field; empty lists, a bad colour, a formula over a field, a link without a file source,
    # a schedule beside a source and a bad digest refused.
    out["table-cells.kcad"] = container(document(load("table-cells.json")))
    payload = document(load("table-cells.json"))
    assert payload.count(b"\x67version\x18\x44") == 1
    out["broken/table-cells-in-schema-67.kcad"] = container(payload.replace(b"\x67version\x18\x44", b"\x67version\x18\x43"))

    def cells_broken(change):
        d = load("table-cells.json")
        change(d)
        return container(document(d))

    out["broken/table-styles-empty.kcad"] = cells_broken(lambda d: d["entities"][2].update(styles=[]))
    out["broken/table-style-colour.kcad"] = cells_broken(lambda d: d["entities"][2]["styles"][0].update(fill="mavi"))
    out["broken/table-style-outside.kcad"] = cells_broken(lambda d: d["entities"][2]["styles"][2].update(rows=4))
    out["broken/table-style-nothing.kcad"] = cells_broken(lambda d: d["entities"][2]["styles"].append({"row": 1, "col": 0, "rows": 1, "cols": 1}))
    out["broken/table-formula-not-formula.kcad"] = cells_broken(lambda d: d["entities"][2]["formulas"][0].update(formula="TOPLA(B3:B4)"))
    out["broken/table-formula-in-merge.kcad"] = cells_broken(lambda d: d["entities"][2]["formulas"].append({"row": 0, "col": 1, "formula": "=1"}))
    out["broken/table-field-on-formula.kcad"] = cells_broken(lambda d: d["entities"][2]["fields"][0].update(col=1))
    out["broken/table-field-unnamed.kcad"] = cells_broken(lambda d: d["entities"][2]["fields"][0]["source"].pop("name"))
    out["broken/table-link-digest.kcad"] = cells_broken(lambda d: d["entities"][3]["source"].update(digest="abc"))
    out["broken/table-link-not-file.kcad"] = cells_broken(lambda d: d["entities"][2].update(link={"path": "alanlar.csv"}))
    out["broken/table-schedule-and-source.kcad"] = cells_broken(lambda d: d["entities"][2].update(schedule={"kind": "blocks"}))
    out["broken/table-schedule-name-empty.kcad"] = cells_broken(lambda d: d["entities"][4]["source"].update(names=[" "]))
    # A hatch's exact boundary and a face's tie are schema 69's (docs/adr/0328): in schema 68 an unknown field; an
    # empty boundary, a loop of one point without a curve, curves not as many as points, a NURBS curve's knots, a tie
    # with both a closed object and bounds refused.
    out["hatch-boundaries.kcad"] = container(document(load("hatch-boundaries.json")))
    payload = document(load("hatch-boundaries.json"))
    assert payload.count(b"\x67version\x18\x45") == 1
    out["broken/hatch-boundary-in-schema-68.kcad"] = container(payload.replace(b"\x67version\x18\x45", b"\x67version\x18\x44"))

    def boundary_broken(change):
        d = load("hatch-boundaries.json")
        change(d)
        return container(document(d))

    out["broken/hatch-boundary-empty.kcad"] = boundary_broken(lambda d: d["entities"][2].update(boundary=[]))
    out["broken/hatch-boundary-point.kcad"] = boundary_broken(lambda d: d["entities"][8]["boundary"][0].update(pts=d["entities"][8]["boundary"][0]["pts"][:1], curves=[None]))
    out["broken/hatch-boundary-curves.kcad"] = boundary_broken(lambda d: d["entities"][8]["boundary"][0]["curves"].append(None))
    out["broken/hatch-boundary-knots.kcad"] = boundary_broken(lambda d: d["entities"][8]["boundary"][0]["curves"][1].update(knots=[0.0, 0.0, 1.0, 1.0, 1.0]))
    out["broken/hatch-boundary-ratio.kcad"] = boundary_broken(lambda d: d["entities"][2]["boundary"][1]["curves"][0].update(ratio=1.5))

    def tied_twice(d):
        d["entities"][7]["assoc"]["outer"] = d["uids"][0]
    out["broken/hatch-assoc-outer-and-bounds.kcad"] = boundary_broken(tied_twice)
    # A face's tie's gap is schema 70's (docs/adr/0329 §3): in schema 69 an unknown field; beside a closed object, or
    # 0, refused.
    out["hatch-gaps.kcad"] = container(document(load("hatch-gaps.json")))
    payload = document(load("hatch-gaps.json"))
    assert payload.count(b"\x67version\x18\x46") == 1
    out["broken/hatch-gap-in-schema-69.kcad"] = container(payload.replace(b"\x67version\x18\x46", b"\x67version\x18\x45"))

    def gap_broken(change):
        d = load("hatch-gaps.json")
        change(d)
        return container(document(d))

    out["broken/hatch-gap-zero.kcad"] = gap_broken(lambda d: d["entities"][4]["assoc"].update(gap=0.0))

    def gap_with_outer(d):
        a = d["entities"][4]["assoc"]
        a.pop("bounds")
        a["outer"] = d["uids"][0]
    out["broken/hatch-gap-with-outer.kcad"] = gap_broken(gap_with_outer)
    # A pattern's origin, an annotative hatch and the project's patterns are schema 71's (docs/adr/0331): in schema
    # 70 unknown fields; a solid hatch's origin or scales, an empty list of patterns, a pattern named twice, refused.
    out["hatch-extras.kcad"] = container(document(load("hatch-extras.json")))
    payload = document(load("hatch-extras.json"))
    assert payload.count(b"\x67version\x18\x47") == 1
    out["broken/hatch-extras-in-schema-70.kcad"] = container(payload.replace(b"\x67version\x18\x47", b"\x67version\x18\x46"))

    def extras_broken(change):
        d = load("hatch-extras.json")
        change(d)
        return container(document(d))

    out["broken/hatch-origin-solid.kcad"] = extras_broken(
        lambda d: d["entities"][2].update(pattern={"type": "solid", "angle": 0.0, "spacing": 1.0, "origin": {"x": 500000.0, "y": 4400000.0}}))
    out["broken/hatch-annotative-solid.kcad"] = extras_broken(
        lambda d: d["entities"][2]["pattern"].update(type="solid"))
    out["broken/hatch-patterns-empty.kcad"] = extras_broken(lambda d: d["settings"].update(hatchPatterns=[]))
    out["broken/hatch-patterns-twice.kcad"] = extras_broken(
        lambda d: d["settings"]["hatchPatterns"].append({**d["settings"]["hatchPatterns"][0], "name": "tugla"}))
    out["sheets.kcad"] = container(document(load("sheets.json")))
    out["requests.kcad"] = container(document(load("requests.json")))
    out["polyline-extras.kcad"] = container(document(load("polyline-extras.json")))
    out["nurbs.kcad"] = container(document(load("nurbs.json")))
    out["look.kcad"] = container(document(load("look.json")))
    out["ucs.kcad"] = container(document(load("ucs.json")))
    out["imperial.kcad"] = container(document(load("imperial.json")))
    out["subref-extras.kcad"] = container(document(load("subref-extras.json")))
    out["views.kcad"] = container(document(load("views.json")))
    out["arrays.kcad"] = container(document(load("arrays.json")))
    lattice=load("arrays-lattice.json")
    payload=document(lattice)
    out["arrays-lattice.kcad"]=container(payload)
    assert payload.count(b"\x67version\x18\xa1")==1
    out["broken/lattice-in-schema-160.kcad"]=container(payload.replace(b"\x67version\x18\xa1",b"\x67version\x18\xa0"))
    assert payload.count(b"\x67lattice")==1
    out["broken/lattice-angles-on-grid.kcad"]=container(payload.replace(b"\x67lattice",b"\x64grid"))
    bad=copy.deepcopy(lattice);bad["arrays"][0]["layout"]["rowAngle"]=23.
    out["broken/lattice-parallel-axes.kcad"]=container(document(bad))
    bad=copy.deepcopy(lattice);bad["arrays"][0]["layout"]["dy"]=0.
    out["broken/lattice-zero-row-gap.kcad"]=container(document(bad))

    # The associative arrays are schema 53's (docs/adr/0300 §1): in schema 52 an unknown field; an unknown block, items not
    # one per place, an insert in two items or not in the drawing, a scale of zero refused.
    def arrays_broken(change):
        d = copy.deepcopy(load("arrays.json"))
        change(d)
        return container(document(d))

    payload = document(load("arrays.json"))
    assert payload.count(b"\x67version\x18\x35") == 1
    out["broken/arrays-in-schema-52.kcad"] = container(payload.replace(b"\x67version\x18\x35", b"\x67version\x18\x34"))
    out["broken/arrays-block-unknown.kcad"] = arrays_broken(lambda d: d["arrays"][0].update(block="0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0bff"))
    out["broken/arrays-items-short.kcad"] = arrays_broken(lambda d: d["arrays"][0]["items"].pop())
    out["broken/arrays-item-twice.kcad"] = arrays_broken(lambda d: d["arrays"][0]["items"][2].update(uid=d["arrays"][0]["items"][0]["uid"]))
    out["broken/arrays-item-missing.kcad"] = arrays_broken(lambda d: d["arrays"][0]["items"][2].update(uid="0192f5a2-2222-7000-8000-0000000000ff"))
    out["broken/arrays-scale-zero.kcad"] = arrays_broken(lambda d: d["arrays"][1].update(scale=0.0))
    out["wipeouts.kcad"] = container(document(load("wipeouts.json")))
    payload = document(load("wipeouts.json"))
    assert payload.count(b"\x67version\x18\x36") == 1
    out["broken/wipeouts-in-schema-53.kcad"] = container(payload.replace(b"\x67version\x18\x36", b"\x67version\x18\x35"))
    publication = document(load("block-publication.json"))
    out["block-publication.kcad"] = container(publication)
    type_prefix = b"\x6bpublication\xa4\x66typeId\x50" + uid_bytes(load("block-publication.json")["blocks"][0]["card"]["publication"]["typeId"])
    assert publication.count(type_prefix) == 1
    out["broken/block-publication-missing-type-id.kcad"] = container(publication.replace(type_prefix, b"\x6bpublication\xa3"))
    out["broken/block-publication-in-schema-157.kcad"] = container(publication.replace(b"\x67version\x18\x9e", b"\x67version\x18\x9d"))
    out["broken/block-publication-unknown-key.kcad"] = container(publication.replace(b"typeName", b"typeNamu"))
    for suffix, value in (("release-zero", {"release": 0}), ("type-blank", {"typeName": " "}),
                          ("family-zero", {"familyId": "00000000-0000-0000-0000-000000000000"}),
                          ("type-id-zero", {"typeId": "00000000-0000-0000-0000-000000000000"})):
        one = copy.deepcopy(load("block-publication.json"))
        one["blocks"][0]["card"]["publication"].update(value)
        out[f"broken/block-publication-{suffix}.kcad"] = container(document(one))
    grouped = document(load("block-parameter-groups.json"))
    out["block-parameter-groups.kcad"] = container(grouped)
    out["broken/block-parameter-groups-in-schema-158.kcad"] = container(grouped.replace(b"\x67version\x18\x9f", b"\x67version\x18\x9e"))
    for suffix, groups in (
        ("empty", []),
        ("blank", [{"name": " ", "parameters": ["Tip"]}]),
        ("control", [{"name": "Kanat\n", "parameters": ["Tip"]}]),
        ("long", [{"name": "k" * 65, "parameters": ["Tip"]}]),
        ("no-members", [{"name": "Kanat", "parameters": []}]),
        ("unknown-member", [{"name": "Kanat", "parameters": ["Tipi"]}]),
        ("member-twice", [{"name": "Kanat", "parameters": ["Tip", "Tip"]}]),
        ("two-groups", [{"name": "Bir", "parameters": ["Tip"]}, {"name": "İki", "parameters": ["Tip"]}]),
        ("name-twice", [{"name": "KANAT", "parameters": ["Tip"]}, {"name": "kanat", "parameters": ["Yön"]}]),
        ("unknown-field", [{"name": "Kanat", "parameters": ["Tip"], "color": "red"}]),
    ):
        one = load("block-parameter-groups.json")
        one["blocks"][0]["dynamic"]["parameterGroups"] = groups
        data = document(one)
        # Empty metadata is an illegal explicit default, even in the new schema.
        if suffix == "empty":
            data = data.replace(b"\x67version\x18\x9e", b"\x67version\x18\x9f")
        out[f"broken/block-parameter-groups-{suffix}.kcad"] = container(data)
    typed = document(load("block-type-values.json"))
    out["block-type-values.kcad"] = container(typed)
    out["broken/block-type-values-in-schema-159.kcad"] = container(typed.replace(b"\x67version\x18\xa0", b"\x67version\x18\x9f"))
    for suffix, apply in (
        ("missing", lambda d: d["blocks"][0]["dynamic"]["typeValues"].clear()),
        ("unknown", lambda d: d["blocks"][0]["dynamic"]["typeParameters"].append("inconnu")),
        ("duplicate", lambda d: d["blocks"][0]["dynamic"]["typeParameters"].append("Genişlik")),
        ("off-rule", lambda d: d["blocks"][0]["dynamic"]["typeValues"].update({"Genişlik":1.7})),
        ("instance", lambda d: d["entities"][0].update(parameters={"Genişlik":1.1})),
    ):
        one=load("block-type-values.json");apply(one)
        out[f"broken/block-type-values-{suffix}.kcad"] = container(document(one))
    out["dynamic-blocks.kcad"] = container(document(load("dynamic-blocks.json")))
    payload = document(load("dynamic-blocks.json"))
    assert payload.count(b"\x67version\x18\x3b") == 1
    out["broken/dynamic-blocks-in-schema-58.kcad"] = container(payload.replace(b"\x67version\x18\x3b", b"\x67version\x18\x3a"))

    def dynamic_broken(change):
        d = load("dynamic-blocks.json")
        change(d)
        return container(document(d))

    dyn = lambda d: d["blocks"][0]["dynamic"]  # noqa: E731
    out["broken/dynamic-action-unfit.kcad"] = dynamic_broken(lambda d: dyn(d)["actions"].append({"kind": "rotate", "parameter": "Genişlik", "pieces": [1]}))
    out["broken/dynamic-piece-unknown.kcad"] = dynamic_broken(lambda d: dyn(d)["actions"][1].update(pieces=[9]))
    out["broken/dynamic-default-off-rule.kcad"] = dynamic_broken(lambda d: dyn(d)["parameters"][0]["rule"].update(min=1.0))
    out["broken/dynamic-name-twice.kcad"] = dynamic_broken(lambda d: dyn(d)["parameters"][1].update(name="Genişlik"))
    out["broken/dynamic-unknown-field.kcad"] = dynamic_broken(lambda d: dyn(d)["parameters"][1].update(color="#FF0000"))
    out["broken/dynamic-lookup-off-rule.kcad"] = dynamic_broken(lambda d: dyn(d)["parameters"][3]["rows"][0]["values"].update({"Genişlik": 0.72}))
    out["broken/parameters-off-rule.kcad"] = dynamic_broken(lambda d: d["entities"][1]["parameters"].update({"Genişlik": 1.5}))
    out["broken/parameters-unknown.kcad"] = dynamic_broken(lambda d: d["entities"][1]["parameters"].update({"Renk": 1.0}))
    out["broken/parameters-empty.kcad"] = dynamic_broken(lambda d: d["entities"][0].update(parameters={}))
    out["broken/parameters-not-dynamic.kcad"] = dynamic_broken(lambda d: d["blocks"][0].pop("dynamic"))
    out["constraints.kcad"] = container(document(load("constraints.json")))
    from arc_edge_cases import files as arc_edge_files
    out.update(arc_edge_files(document, container, load))

    # The constraints are schema 73's (docs/adr/0334 §1): in schema 72 an unknown field; an empty set, a rule whose parts
    # do not fit it, an object the drawing does not hold, parameters reading each other round, a reference constraint
    # with an expression, an unknown field refused.
    payload = document(load("constraints.json"))
    assert payload.count(b"\x67version\x18\x49") == 1
    out["broken/constraints-in-schema-72.kcad"] = container(payload.replace(b"\x67version\x18\x49", b"\x67version\x18\x48"))

    def constraints_broken(change):
        d = copy.deepcopy(load("constraints.json"))
        change(d)
        return container(document(d))

    rule = lambda d, i: d["constraints"]["constraints"][i]["rule"]  # noqa: E731
    param = lambda d, name: next(p for p in d["constraints"]["parameters"] if p["name"] == name)  # noqa: E731
    out["broken/constraints-empty.kcad"] = constraints_broken(lambda d: d.update(constraints={"parameters": [], "constraints": []}))
    out["broken/constraints-unfit.kcad"] = constraints_broken(lambda d: rule(d, 4).update(kind="concentric", b=rule(d, 4)["a"]))
    out["broken/constraints-object-missing.kcad"] = constraints_broken(lambda d: rule(d, 0)["a"].update(uid="0192f5a6-1000-7000-8000-0000000001ff"))
    out["broken/constraints-round.kcad"] = constraints_broken(lambda d: param(d, "genislik").update(expression="d1 + 1"))
    out["broken/constraints-reference-written.kcad"] = constraints_broken(lambda d: param(d, "d3").update(expression="7"))
    out["broken/constraints-unknown-field.kcad"] = constraints_broken(lambda d: d["constraints"]["constraints"][0].update(weight=1.0))

    # The walls (docs/adr/0339 §4): schema 75's; in schema 74 an unknown kind; each field's one way of writing, a path,
    # a width and components that make a wall, no wall in a block, the styles and the levels one of a kind.
    out["walls.kcad"] = container(document(load("walls.json")))
    wall_payload = document(load("walls.json"))
    assert wall_payload.count(b"\x67version\x18\x4b") == 1, "the walls are schema 75"
    out["broken/walls-in-schema-74.kcad"] = container(wall_payload.replace(b"\x67version\x18\x4b", b"\x67version\x18\x4a"))

    def walls_broken(change):
        d = copy.deepcopy(load("walls.json"))
        change(d)
        return container(document(d))

    def wall_field(i, key, value):
        def change(d):
            d["entities"][i][key] = value
        return change

    out["broken/wall-width-zero.kcad"] = walls_broken(wall_field(1, "width", 0.0))
    out["broken/wall-bulges-count.kcad"] = walls_broken(wall_field(2, "bulges", [1.0]))
    out["broken/wall-open-last-bulge.kcad"] = walls_broken(wall_field(1, "bulges", [0.0, 0.5]))
    out["broken/wall-coincident.kcad"] = walls_broken(wall_field(1, "pts", [{"x": 4.0, "y": 0.3}, {"x": 4.0, "y": 0.3}]))
    out["broken/wall-two-rest.kcad"] = walls_broken(lambda d: d["entities"][0]["components"][0].pop("thickness"))
    out["broken/wall-components-too-wide.kcad"] = walls_broken(wall_field(0, "width", 0.09))
    out["broken/wall-components-unknown-field.kcad"] = walls_broken(lambda d: d["entities"][0]["components"][1].update(colour="#FF0000"))
    out["broken/wall-justify-unknown.kcad"] = walls_broken(wall_field(1, "justify", "middle"))
    out["broken/wall-level-empty.kcad"] = walls_broken(lambda d: d["entities"][1]["arch"].update(level=" "))
    out["broken/wall-styles-name-twice.kcad"] = walls_broken(
        lambda d: d["settings"]["wallStyles"].append({**d["settings"]["wallStyles"][0], "id": "kentos-baska"}))
    out["broken/wall-levels-id-twice.kcad"] = walls_broken(lambda d: d["settings"]["arch"]["levels"][1].update(id="zemin"))
    # The walls' joins (docs/adr/0340 §1): schema 76's; in schema 75 unknown fields; an automatic end, a cleanup on and
    # a priority outside 1 to 9 refused, nor is a priority written in schema 75.
    out["wall-joins.kcad"] = container(document(load("wall-joins.json")))
    joins_payload = document(load("wall-joins.json"))
    assert joins_payload.count(b"\x67version\x18\x4c") == 1, "the walls' joins are schema 76"
    out["broken/wall-joins-in-schema-75.kcad"] = container(joins_payload.replace(b"\x67version\x18\x4c", b"\x67version\x18\x4b"))

    def joins_broken(change):
        d = copy.deepcopy(load("wall-joins.json"))
        change(d)
        return container(document(d))

    out["broken/wall-joins-auto.kcad"] = joins_broken(lambda d: d["entities"][0]["joins"].update(end="auto"))
    out["broken/wall-cleanup-true.kcad"] = joins_broken(lambda d: d["entities"][1].update(cleanup=True))
    out["broken/wall-priority-zero.kcad"] = joins_broken(lambda d: d["entities"][0]["components"][0].update(priority=0))
    out["broken/wall-priority-ten.kcad"] = joins_broken(lambda d: d["settings"]["wallStyles"][0]["components"][1].update(priority=10))
    priority_75 = copy.deepcopy(load("walls.json"))
    priority_75["entities"][0]["components"][1]["priority"] = 1
    out["broken/wall-priority-in-schema-75.kcad"] = container(document(priority_75).replace(b"\x67version\x18\x4c", b"\x67version\x18\x4b"))
    # The grids, columns, stairs and ramps (docs/adr/0343 §1): schema 79's; in schema 78 unknown kinds; a blank name, one
    # point, a width of 0, a default written, no risers, a cut past the risers and five points refused.
    # The tags and a schedule of the drawing's objects (docs/adr/0344 §1, §3): schema 80's; in schema 79 an unknown kind;
    # a circle frame written, a size of 0, an unknown place and a schedule without columns refused.
    out["tags.kcad"] = container(document(load("tags.json")))
    tags_payload = document(load("tags.json"))
    assert tags_payload.count(b"\x67version\x18\x50") == 1, "the tags are schema 80"
    out["broken/tags-in-schema-79.kcad"] = container(tags_payload.replace(b"\x67version\x18\x50", b"\x67version\x18\x4f"))

    def tags_broken(change):
        d = copy.deepcopy(load("tags.json"))
        change(d)
        return container(document(d))

    out["broken/tag-default-shape.kcad"] = tags_broken(lambda d: d["entities"][1].update(shape="circle"))
    out["broken/tag-size-zero.kcad"] = tags_broken(lambda d: d["entities"][2].update(size=0.0))
    out["broken/tag-unknown-place.kcad"] = tags_broken(lambda d: d["entities"][2].update(content="{nummer}"))
    out["broken/schedule-no-columns.kcad"] = tags_broken(lambda d: d["entities"][3]["source"].update(columns=[]))
    # The view marks and a named view's id (docs/adr/0345 §1, §2): schema 81's; in schema 80 an unknown kind; a false
    # flip, a detail without its radius, a section's one point, empty words and an empty view id refused.
    out["viewmarks.kcad"] = container(document(load("viewmarks.json")))
    marks_payload = document(load("viewmarks.json"))
    assert marks_payload.count(b"\x67version\x18\x51") == 1, "the view marks are schema 81"
    out["broken/viewmarks-in-schema-80.kcad"] = container(marks_payload.replace(b"\x67version\x18\x51", b"\x67version\x18\x50"))

    def marks_broken(change):
        d = copy.deepcopy(load("viewmarks.json"))
        change(d)
        return container(document(d))

    out["broken/viewmark-flip-false.kcad"] = marks_broken(lambda d: d["entities"][0].update(flip=False))
    out["broken/viewmark-detail-no-radius.kcad"] = marks_broken(lambda d: d["entities"][2].pop("radius"))
    out["broken/viewmark-section-one-point.kcad"] = marks_broken(lambda d: d["entities"][3].update(points=[{"x": 0.0, "y": 0.0}]))
    out["broken/viewmark-words-empty.kcad"] = marks_broken(lambda d: d["entities"][3].update(words={"top": "", "bottom": ""}))
    assert marks_payload.count(b"\x62id\x67v-kesit") == 1
    out["broken/view-id-empty.kcad"] = container(marks_payload.replace(b"\x62id\x67v-kesit", b"\x62id\x60"))
    # The phase view (docs/adr/0346 §2): schema 82's; in schema 81 an unknown field; an unknown view refused.
    out["phases.kcad"] = container(document(load("phases.json")))
    phases_payload = document(load("phases.json"))
    assert phases_payload.count(b"\x67version\x18\x52") == 1, "the phase view is schema 82"
    out["broken/phase-view-in-schema-81.kcad"] = container(phases_payload.replace(b"\x67version\x18\x52", b"\x67version\x18\x51"))
    assert phases_payload.count(b"jdemolition") == 1
    out["broken/phase-view-unknown.kcad"] = container(phases_payload.replace(b"jdemolition", b"jdemolished"))
    # External references (docs/adr/0348 §1): schema 83's; in schema 82 an unknown field; a short digest, an unknown
    # field, a default written and a relative path that is empty refused.
    out["xrefs.kcad"] = container(document(load("xrefs.json")))
    xrefs_payload = document(load("xrefs.json"))
    assert xrefs_payload.count(b"\x67version\x18\x53") == 1, "an external reference is schema 83"
    out["broken/xref-in-schema-82.kcad"] = container(xrefs_payload.replace(b"\x67version\x18\x53", b"\x67version\x18\x52"))

    def xref_broken(change):
        d = copy.deepcopy(load("xrefs.json"))
        change(d)
        return container(document(d))

    out["broken/xref-digest-short.kcad"] = xref_broken(lambda d: d["blocks"][0]["xref"].update(digest="9f2c"))
    out["broken/xref-unknown-field.kcad"] = xref_broken(lambda d: d["blocks"][0]["xref"].update(loadedAt="dün"))
    out["broken/xref-kind-attach-written.kcad"] = xref_broken(lambda d: d["blocks"][0]["xref"].update(kind="attach"))
    out["broken/xref-relative-empty.kcad"] = xref_broken(lambda d: d["blocks"][0]["xref"].update(relative=""))
    out["broken/xref-objects-count.kcad"] = xref_broken(lambda d: d["blocks"][0]["xref"]["objects"].pop())
    # Search paths (docs/adr/0349 §1): schema 84's; in schema 83 an unknown field (an empty list is schema 83 too); a repeated, an
    # untrimmed and a blank path refused.
    out["xref-paths.kcad"] = container(document(load("xref-paths.json")))
    paths_payload = document(load("xref-paths.json"))
    assert paths_payload.count(b"\x67version\x18\x54") == 1, "the search paths are schema 84"
    out["broken/xref-paths-in-schema-83.kcad"] = container(paths_payload.replace(b"\x67version\x18\x54", b"\x67version\x18\x53"))

    def paths_broken(change):
        d = copy.deepcopy(load("xref-paths.json"))
        change(d)
        return container(document(d))

    out["broken/xref-paths-empty.kcad"] = paths_broken(lambda d: d["settings"].update(xrefPaths=[]))
    out["broken/xref-paths-twice.kcad"] = paths_broken(lambda d: d["settings"]["xrefPaths"].append(d["settings"]["xrefPaths"][0]))
    out["broken/xref-paths-untrimmed.kcad"] = paths_broken(lambda d: d["settings"]["xrefPaths"].append(" mimari"))
    out["broken/xref-paths-blank.kcad"] = paths_broken(lambda d: d["settings"]["xrefPaths"].append(""))
    # Clipping and PDF underlays (docs/adr/0351): schema 85's; in schema 84 an unknown field; two corners, no area, a
    # default frame written, an underlay without a page, a fade past 80, page 0 and a default look written refused.
    out["clipping.kcad"] = container(document(load("clipping.json")))
    clip_payload = document(load("clipping.json"))
    assert clip_payload.count(b"\x67version\x18\x55") == 1, "a clipping is schema 85"
    out["broken/clipping-in-schema-84.kcad"] = container(clip_payload.replace(b"\x67version\x18\x55", b"\x67version\x18\x54"))

    def clip_broken(change):
        d = copy.deepcopy(load("clipping.json"))
        change(d)
        return container(document(d))

    out["broken/clipping-two-corners.kcad"] = clip_broken(lambda d: d["entities"][1]["clipping"]["boundary"].pop())
    out["broken/clipping-no-area.kcad"] = clip_broken(lambda d: d["entities"][1]["clipping"].update(
        boundary=[{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 1.0}, {"x": 2.0, "y": 2.0}]))
    out["broken/clipping-frame-hide-written.kcad"] = clip_broken(lambda d: d["entities"][0]["clipping"].update(frame="hide"))
    out["broken/clipping-inverted-false-written.kcad"] = clip_broken(lambda d: d["entities"][0]["clipping"].update(inverted=False))
    out["broken/underlay-without-page.kcad"] = clip_broken(lambda d: d["blocks"][2]["xref"].pop("page"))
    out["broken/underlay-fade-past.kcad"] = clip_broken(lambda d: d["blocks"][2]["xref"]["underlay"].update(fade=90))
    out["broken/underlay-page-zero.kcad"] = clip_broken(lambda d: d["blocks"][2]["xref"].update(page=0))
    out["broken/underlay-default-written.kcad"] = clip_broken(lambda d: d["blocks"][2]["xref"].update(
        underlay={"plot": True}))
    # Heights and the epoch (docs/adr/0519 §1): schema 86's; in schema 85 unknown fields; a kind a project does not keep,
    # a vertical system KentOS does not know, a geoid of an ellipsoidal height, a bad SHA-256, an epoch out of its
    # years and an ellipsoidal height of a local project refused.
    out["heights.kcad"] = container(document(load("heights.json")))
    heights_payload = document(load("heights.json"))
    assert heights_payload.count(b"\x67version\x18\x56") == 1, "the heights are schema 86"
    out["broken/heights-in-schema-85.kcad"] = container(heights_payload.replace(b"\x67version\x18\x56", b"\x67version\x18\x55"))

    def heights_broken(change, writer_check=False):
        d = copy.deepcopy(load("heights.json"))
        change(d)
        global heights
        keep = heights
        heights = lambda h: cmap(fields(h, {"kind": (text, True), "verticalSrid": (uint, False),  # noqa: E731
                                            "geoid": (lambda g: cmap(fields(g, {"name": (text, True), "sha256": (text, False)}, "geoid")), False)},
                                       "heights"))
        try:
            return container(document(d))
        finally:
            heights = keep

    out["broken/heights-unknown-kind.kcad"] = heights_broken(lambda d: d["settings"]["heights"].update(kind="unknown"))
    out["broken/heights-vertical-unknown.kcad"] = heights_broken(lambda d: d["settings"]["heights"].update(verticalSrid=5703))
    out["broken/heights-ellipsoidal-geoid.kcad"] = heights_broken(lambda d: d["settings"]["heights"].update(kind="ellipsoidal"))
    out["broken/heights-geoid-sha.kcad"] = heights_broken(lambda d: d["settings"]["heights"]["geoid"].update(sha256="ABC"))
    out["broken/heights-epoch-years.kcad"] = heights_broken(lambda d: d["settings"].update(coordinateEpoch=1850.0))
    out["broken/heights-local-ellipsoidal.kcad"] = heights_broken(
        lambda d: (d["settings"].update(srid=0, heights={"kind": "ellipsoidal"}), d["settings"].pop("coordinateEpoch")))
    # Georeference records: schema 88's; in schema 87 an unknown field; an unknown field of the
    # record, a default written, an output grid on a placing method, a grid that is not the raster's, a check point
    # left out, too few control points, a check error without check points refused.
    out["georef.kcad"] = container(document(load("georef.json")))
    georef_payload = document(load("georef.json"))
    assert georef_payload.count(b"\x67version\x18\x58") == 1, "the georeference records are schema 88"
    out["broken/georef-in-schema-87.kcad"] = container(georef_payload.replace(b"\x67version\x18\x58", b"\x67version\x18\x57"))

    def georef_broken(change):
        d = copy.deepcopy(load("georef.json"))
        change(d)
        return container(document(d))

    out["broken/georef-unknown-field.kcad"] = georef_broken(lambda d: d["entities"][0]["georef"].update(when="dün"))
    out["broken/georef-default-written.kcad"] = georef_broken(lambda d: d["entities"][1]["georef"]["output"].update(resampling="bilinear"))
    out["broken/georef-output-on-affine.kcad"] = georef_broken(lambda d: d["entities"][0]["georef"].update(output=d["entities"][1]["georef"]["output"]))
    out["broken/georef-grid-misfit.kcad"] = georef_broken(lambda d: d["entities"][1]["georef"]["output"].update(width=901))
    out["broken/georef-check-off.kcad"] = georef_broken(lambda d: d["entities"][0]["georef"]["points"][4].update(off=True))
    out["broken/georef-too-few.kcad"] = georef_broken(lambda d: [p.update(check=True) for p in d["entities"][0]["georef"]["points"][:2]])
    out["broken/georef-check-without-checks.kcad"] = georef_broken(lambda d: [p.pop("check") for p in d["entities"][1]["georef"]["points"] if "check" in p])

    # Withheld fields: schema 107's; in schema 106 an unknown field; `withheld: false` refused.
    out["withheld-fields.kcad"] = container(document(load("withheld-fields.json")))
    wh_payload = document(load("withheld-fields.json"))
    assert wh_payload.count(b"\x67version\x18\x6b") == 1, "the withheld fields are schema 107"
    out["broken/withheld-fields-in-schema-106.kcad"] = container(
        wh_payload.replace(b"\x67version\x18\x6b", b"\x67version\x18\x6a"))
    wh_false = copy.deepcopy(load("withheld-fields.json"))
    wh_false["layers"][0]["fields"][0]["withheld"] = False
    out["broken/withheld-false.kcad"] = container(document(wh_false))
    # Schema 98: the map's system; schema 97 refuses it, and the project's own system or a local project's are refused.
    mapped = copy.deepcopy(minimal)
    mapped["name"] = "Harita sistemi"
    mapped["settings"].update(srid=5256, mapSrid=3857)
    out["map-srid.json"] = json_text(mapped).encode("utf-8")
    mapped_data = document(mapped)
    assert mapped_data.count(b"\x67version\x18\x62") == 1, "the map's system is schema 98"
    out["map-srid.kcad"] = container(mapped_data)
    out["broken/map-srid-in-schema-97.kcad"] = container(
        mapped_data.replace(b"\x67version\x18\x62", b"\x67version\x18\x61"))
    for name, change in (("own", {"mapSrid": 5256}), ("local", {"srid": 0})):
        broken_mapped = copy.deepcopy(mapped)
        broken_mapped["settings"].update(change)
        out[f"broken/map-srid-{name}.kcad"] = container(document(broken_mapped))
    # Schema 106: a layer's derivation record, a drawn elevation's; schema 105 refuses it, and a short digest, a layer
    # named twice and a group's record are refused.
    derived = load("layer-derivation.json")
    derived_data = document(derived)
    assert derived_data.count(b"\x67version\x18\x6a") == 1, "a layer's derivation is schema 106"
    out["layer-derivation.kcad"] = container(derived_data)
    out["broken/layer-derivation-in-schema-105.kcad"] = container(
        derived_data.replace(b"\x67version\x18\x6a", b"\x67version\x18\x69"))

    def derivation_broken(change):
        d = copy.deepcopy(derived)
        change(next(n for n in d["layers"] if "derivation" in n))
        return container(document(d))

    out["broken/derivation-short-digest.kcad"] = derivation_broken(
        lambda n: n["derivation"]["inputs"][0].update(digest="ab"))
    out["broken/derivation-twice.kcad"] = derivation_broken(
        lambda n: n["derivation"]["inputs"].append(dict(n["derivation"]["inputs"][0])))
    out["broken/derivation-on-group.kcad"] = derivation_broken(lambda n: n.update(type="group"))

    # A georeference record's targets' system as a definition (docs/adr/0594 §1): schema 100's; in schema 99 an
    # unknown field; with an EPSG code beside it, empty.
    out["georef-crs.kcad"] = container(document(load("georef-crs.json")))
    defined_payload = document(load("georef-crs.json"))
    assert defined_payload.count(b"\x67version\x18\x64") == 1, "the record's definition is schema 100"
    out["broken/georef-crs-in-schema-99.kcad"] = container(defined_payload.replace(b"\x67version\x18\x64", b"\x67version\x18\x63"))

    def defined_broken(change):
        d = copy.deepcopy(load("georef-crs.json"))
        change(d)
        return container(document(d))

    out["broken/georef-crs-and-srid.kcad"] = defined_broken(lambda d: d["entities"][0]["georef"].update(srid=4326))
    out["broken/georef-crs-empty.kcad"] = defined_broken(lambda d: d["entities"][0]["georef"].update(crs=" "))

    # Schema 113: source selection, layout, members and suppression all persist.
    dimension_sets = load("dimension-sets.json")
    dp = document(dimension_sets)
    out["dimension-sets.kcad"] = container(dp)
    out["broken/dimension-sets-in-schema-112.kcad"] = container(dp.replace(b"\x67version\x18\x71", b"\x67version\x18\x70"))
    def dim_bad(name, change):
        d = copy.deepcopy(dimension_sets)
        change(d["dimensionSets"])
        out["broken/dimension-sets-" + name + ".kcad"] = container(document(d))
    dim_bad("duplicate", lambda sets: sets.append(copy.deepcopy(sets[0])))
    dim_bad("gap-zero", lambda sets: sets[0].update(gapMm=0.0))
    dim_bad("member-twice", lambda sets: sets[0]["members"].append(copy.deepcopy(sets[0]["members"][0])))
    dim_bad("source-path", lambda sets: sets[0]["members"][0]["a"].update(path=[0]))
    dim_bad("unknown", lambda sets: sets[0].update(unknown=True))
    # Schema 114 (docs/adr/0700): a recipe on one edge of a closed wall.
    edges = load("dimension-set-edges.json")
    ep = document(edges)
    assert ep.count(b"\x67version\x18\x72") == 1
    out["dimension-set-edges.kcad"] = container(ep)
    out["broken/dimension-set-edges-in-schema-113.kcad"] = container(ep.replace(b"\x67version\x18\x72", b"\x67version\x18\x71"))
    # Schema 115 (docs/adr/0705): a stair's and a ramp's railings.
    rails = load("railings.json")
    rp = document(rails)
    assert rp.count(b"\x67version\x18\x73") == 1
    out["railings.kcad"] = container(rp)
    out["broken/railings-in-schema-114.kcad"] = container(rp.replace(b"\x67version\x18\x73", b"\x67version\x18\x72"))
    # Schema 116 (docs/adr/0708): a space that is a void.
    voids = load("space-voids.json")
    vp = document(voids)
    assert vp.count(b"\x67version\x18\x74") == 1
    out["space-voids.kcad"] = container(vp)
    out["broken/space-voids-in-schema-115.kcad"] = container(vp.replace(b"\x67version\x18\x74", b"\x67version\x18\x73"))
    # Schema 117 (docs/adr/0709): a curved stair.
    arcs = load("stair-arcs.json")
    ap = document(arcs)
    assert ap.count(b"\x67version\x18\x75") == 1
    out["stair-arcs.kcad"] = container(ap)
    out["broken/stair-arcs-in-schema-116.kcad"] = container(ap.replace(b"\x67version\x18\x75", b"\x67version\x18\x74"))
    # Schema 118 (docs/adr/0711): a dimension along a cut.
    crosses = load("dimension-cross.json")
    cp = document(crosses)
    assert cp.count(b"\x67version\x18\x76") == 1
    out["dimension-cross.kcad"] = container(cp)
    out["broken/dimension-cross-in-schema-117.kcad"] = container(cp.replace(b"\x67version\x18\x76", b"\x67version\x18\x75"))
    # Schema 119 (docs/adr/0719): a niche, a flue and a service hole.
    recesses = load("recesses.json")
    np_ = document(recesses)
    assert np_.count(b"\x67version\x18\x77") == 1
    out["recesses.kcad"] = container(np_)
    out["broken/recesses-in-schema-118.kcad"] = container(np_.replace(b"\x67version\x18\x77", b"\x67version\x18\x76"))
    # Schema 120 (docs/adr/0720): the level and view a drawing opens with, a level's or Katsız (null).
    for name in ("level-state", "level-state-unassigned"):
        lp = document(load(name + ".json"))
        assert lp.count(b"\x67version\x18\x78") == 1
        out[name + ".kcad"] = container(lp)
    lp = document(load("level-state.json"))
    out["broken/level-state-in-schema-119.kcad"] = container(lp.replace(b"\x67version\x18\x78", b"\x67version\x18\x77"))
    def level_bad(name, change):
        d = load("level-state.json")
        change(d["settings"]["arch"])
        out["broken/level-state-" + name + ".kcad"] = container(document(d))
    level_bad("unknown-level", lambda a: a.update(activeLevel="yok"))
    level_bad("without-levels", lambda a: a.pop("levels"))
    level_bad("view-type", lambda a: a.update(levelView="hepsi"))
    # Schema 121 (docs/adr/0721 §2): Kots bound to a level, one with an offset; a Kot without stays as it was.
    kp = document(load("dimension-levels.json"))
    assert kp.count(b"\x67version\x18\x79") == 1
    out["dimension-levels.kcad"] = container(kp)
    out["broken/dimension-levels-in-schema-120.kcad"] = container(kp.replace(b"\x67version\x18\x79", b"\x67version\x18\x78"))
    def kot_bad(name, index, change):
        d = load("dimension-levels.json")
        change(d["entities"][index])
        out["broken/dimension-level-" + name + ".kcad"] = container(document(d))
    kot_bad("not-a-kot", 3, lambda e: (e.pop("style"), e.pop("za"), e.update(level={"id": "zemin"})))
    kot_bad("blank-id", 0, lambda e: e.update(level={"id": ""}))
    kot_bad("far-offset", 1, lambda e: e.update(level={"id": "kat-1", "offset": 1000.5}))
    kot_bad("unknown-field", 1, lambda e: e.update(level={"id": "kat-1", "bogus": 1.0}))
    kot_bad("type", 0, lambda e: e.update(level="kat-1"))
    # Schema 122 (docs/adr/0721 §4): a block schedule with further columns (Revizyon listesi's shape) beside one
    # without, which stays as it was.
    sp = document(load("table-schedule-columns.json"))
    assert sp.count(b"\x67version\x18\x7a") == 1
    out["table-schedule-columns.kcad"] = container(sp)
    out["broken/table-schedule-columns-in-schema-121.kcad"] = container(sp.replace(b"\x67version\x18\x7a", b"\x67version\x18\x79"))
    def columns_bad(name, change):
        d = load("table-schedule-columns.json")
        change(d["entities"][0]["source"])
        out["broken/table-schedule-columns-" + name + ".kcad"] = container(document(d))
    columns_bad("blank", lambda src: src.update(columns=["Tarih", "  "]))
    columns_bad("eleven", lambda src: src.update(columns=[f"S{k}" for k in range(11)]))
    columns_bad("type", lambda src: src.update(columns="Tarih"))
    # Schema 127 (docs/adr/0727 §5): an L kitchen run tied to its two walls, with its wall cabinets and a dishwasher,
    # its objects and the blocks it brought.
    cw = load("casework.json")
    cp = document(cw)
    assert cp.count(b"\x67version\x18\x7f") == 1
    out["casework.kcad"] = container(cp)
    out["broken/casework-in-schema-126.kcad"] = container(cp.replace(b"\x67version\x18\x7f", b"\x67version\x18\x7e"))
    def casework_bad(name, change):
        d = copy.deepcopy(cw)
        change(d["casework"])
        out["broken/casework-" + name + ".kcad"] = container(document(d))
    # Schema 245 (docs/adr/8050): that kitchen with a column and a room separator as one module, its L run kept as the
    # module's recipe and the first instance's run; schema 244 refuses it, a run's key twice and an instance's run
    # naming no run of the module are bad values.
    sc = document(load("module-scope.json"))
    assert sc.count(b"\x67version\x18\xf5") == 1, "the module scope is schema 245"
    out["module-scope.kcad"] = container(sc)
    out["broken/module-scope-in-schema-244.kcad"] = container(sc.replace(b"\x67version\x18\xf5", b"\x67version\x18\xf4"))

    def scope_bad(name, change):
        d = load("module-scope.json")
        change(d["settings"]["arch"]["modules"][0])
        out["broken/module-scope-" + name + ".kcad"] = container(document(d))
    scope_bad("run-twice", lambda m: m["runs"].append(copy.deepcopy(m["runs"][0])))
    scope_bad("run-unknown", lambda m: m["instances"][0]["runs"][0].update(key="0192f5a1-7270-7000-8000-0000000000ff"))
    casework_bad("twice", lambda runs: runs.append(copy.deepcopy(runs[0])))
    casework_bad("ties-short", lambda runs: runs[0]["ties"].pop())
    casework_bad("member-twice", lambda runs: runs[0]["members"].append(copy.deepcopy(runs[0]["members"][0])))
    casework_bad("expected-revision", lambda runs: runs[0]["recipe"].update(expectedRevision="3"))
    casework_bad("three-corners", lambda runs: runs[0]["recipe"].update(through=[{"x": 0.0, "y": 3.0}] * 3))
    casework_bad("unknown", lambda runs: runs[0].update(unknown=True))
    casework_bad("empty-layer", lambda runs: runs[0]["recipe"].update(layerId=""))
    # Schema 128 (docs/adr/0729): a south façade with its window, its corner walls and three grids, as the command
    # writes it; schema 127 refuses its `span`.
    spans = load("dimension-set-spans.json")
    sp = document(spans)
    assert sp.count(b"\x67version\x18\x80") == 1
    out["dimension-set-spans.kcad"] = container(sp)
    out["broken/dimension-set-spans-in-schema-127.kcad"] = container(sp.replace(b"\x67version\x18\x80", b"\x67version\x18\x7f"))
    def span_bad(name, change):
        d = copy.deepcopy(spans)
        change(d["dimensionSets"][0])
        out["broken/dimension-set-spans-" + name + ".kcad"] = container(document(d))
    span_bad("direction", lambda s: s["span"].update(direction={"x": 2.0, "y": 0.0}))
    span_bad("walls-row-without-span", lambda s: (s.pop("span"), s.update(rows=["walls"])))
    span_bad("five-rows", lambda s: s.update(rows=["openings", "walls", "grids", "overall", "openings"]))
    span_bad("edge", lambda s: s.update(edge=1))
    # Schema 129 (docs/adr/0730): the same façade at 1:50 drawn on 1:100 and 1:200 sheets too, its values shifted, one
    # placed by hand, and the north wall's own recipe drawn on 1:100 too; schema 128 refuses them.
    scaled = load("dimension-set-scales.json")
    sc = document(scaled)
    assert sc.count(b"\x67version\x18\x81") == 1
    out["dimension-set-scales.kcad"] = container(sc)
    out["broken/dimension-set-scales-in-schema-128.kcad"] = container(sc.replace(b"\x67version\x18\x81", b"\x67version\x18\x80"))
    def scale_bad(name, change):
        d = copy.deepcopy(scaled)
        change(d["dimensionSets"][0])
        out["broken/dimension-set-scales-" + name + ".kcad"] = container(document(d))
    scale_bad("descending", lambda s: s.update(scales=[200.0, 100.0]))
    scale_bad("below-one", lambda s: s.update(scales=[0.5]))
    scale_bad("same", lambda s: s.update(scales=[100.0, 100.00000000001]))
    scale_bad("keep", lambda s: s.update(tight="keep"))
    # Schema 130 (docs/adr/0732 §3): Mimari denetim's exceptions, one with a note of two lines; schema 129 refuses them.
    excepted = load("audit-exceptions.json")
    xe = document(excepted)
    assert xe.count(b"\x67version\x18\x82") == 1
    out["audit-exceptions.kcad"] = container(xe)
    out["broken/audit-exceptions-in-schema-129.kcad"] = container(xe.replace(b"\x67version\x18\x82", b"\x67version\x18\x81"))
    def exception_bad(name, change):
        d = copy.deepcopy(excepted)
        change(d["settings"]["arch"]["auditExceptions"])
        out["broken/audit-exceptions-" + name + ".kcad"] = container(document(d))
    exception_bad("twice", lambda xs: xs.append(dict(xs[0])))
    exception_bad("digest", lambda xs: xs[0].update(digest="0F3A91C27BE45D68"))
    exception_bad("no-objects", lambda xs: xs[0].update(uids=[]))
    exception_bad("code", lambda xs: xs[0].update(code="Kısa duvar"))
    exception_bad("uid", lambda xs: xs[0].update(uids=["kısa"]))
    # Schema 131 (docs/adr/0733): two fixtures with their level, one without, a bathroom with its baseboard's
    # finish, a fixtures schedule with a type filter, a heading and a subtotal; schema 130 refuses them.
    fixtures = load("schedules-fixtures.json")
    fx = document(fixtures)
    assert fx.count(b"\x67version\x18\x83") == 1
    out["schedules-fixtures.kcad"] = container(fx)
    out["broken/schedules-fixtures-in-schema-130.kcad"] = container(fx.replace(b"\x67version\x18\x83", b"\x67version\x18\x82"))
    def fixture_bad(name, index, change):
        d = copy.deepcopy(fixtures)
        change(d["entities"][index])
        out["broken/schedules-fixtures-" + name + ".kcad"] = container(document(d))
    fixture_bad("type-empty", 4, lambda e: e["source"]["filter"].update(types=["Lavabo", " "]))
    fixture_bad("phase", 1, lambda e: e["arch"].update(phase="sonra"))
    fixture_bad("field", 4, lambda e: e["source"]["columns"].append({"field": "brand"}))
    fixture_bad("of", 4, lambda e: e["source"].update(of="furniture"))
    # Schema 181 (docs/adr/1001 §1): a 16-element pattern; schema 180 refuses it, 257 elements are a bad value.
    long_patterns = load("long-patterns.json")
    long_data = document(long_patterns)
    assert long_data.count(b"\x67version\x18\xb5") == 1
    out["long-patterns.kcad"] = container(long_data)
    out["broken/long-patterns-in-schema-180.kcad"] = container(
        long_data.replace(b"\x67version\x18\xb5", b"\x67version\x18\xb4"))
    too_long = copy.deepcopy(long_patterns)
    too_long["settings"]["lineTypes"][0]["elements"] = [{"length": 1.0}, {"length": -1.0}] * 128 + [{"length": 1.0}]
    MOST_STORED_ELEMENTS[0] = 10**9
    out["broken/long-patterns-257.kcad"] = container(document(too_long))
    MOST_STORED_ELEMENTS[0] = 256
    # Schema 180 (docs/adr/1000 §2): two review notes, one bound to the point with its stamps and a reply, one resolved
    # with a sheet label; schema 179 refuses the field, a repeated id and an empty text are bad values.
    review = load("review-notes.json")
    review_data = document(review)
    assert review_data.count(b"\x67version\x18\xb4") == 1
    out["review-notes.kcad"] = container(review_data)
    out["broken/review-notes-in-schema-179.kcad"] = container(
        review_data.replace(b"\x67version\x18\xb4", b"\x67version\x18\xb3"))
    twice = copy.deepcopy(review)
    twice["settings"]["reviewNotes"][1]["id"] = twice["settings"]["reviewNotes"][0]["id"]
    out["broken/review-notes-duplicate.kcad"] = container(document(twice))
    blank = copy.deepcopy(review)
    blank["settings"]["reviewNotes"][0]["text"] = " Boşluklu"
    out["broken/review-notes-text.kcad"] = container(document(blank))
    # Schema 215: a note recording Detay eşleştirme's acceptance of a candidate, bound to it and to the
    # asset written; schema 214 refuses the field, a decision not bound to its asset and a rejection naming an asset
    # are refused.
    decided = copy.deepcopy(review)
    candidate, asset = review["uids"][0], "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11"
    decided["settings"]["reviewNotes"].append({
        "id": "0192f5b0-1000-7000-8000-000000000003", "number": 4,
        "text": "Detay eşleştirme, Ortofoto adayı: kabul edildi.", "status": "resolved",
        "author": "Ayşe Yılmaz", "createdAt": "2026-11-09T16:00:00+03:00",
        "anchors": [{"uid": candidate, "stamp": "0123456789abcdef"}, {"uid": asset, "stamp": "fedcba9876543210"}],
        "decision": {"command": "map.features.reconcile", "candidate": candidate, "source": "Ortofoto", "accept": True,
                     "asset": asset}})
    out["review-decisions.json"] = json_text(decided).encode("utf-8")
    decided_data = document(decided)
    assert decided_data.count(b"\x67version\x18\xd7") == 1, "a review note's decision is schema 215"
    out["review-decisions.kcad"] = container(decided_data)
    out["broken/review-decisions-in-schema-214.kcad"] = container(
        decided_data.replace(b"\x67version\x18\xd7", b"\x67version\x18\xd6"))
    unbound = copy.deepcopy(decided)
    unbound["settings"]["reviewNotes"][2]["anchors"].pop()
    out["broken/review-decisions-unbound.kcad"] = container(document(unbound))
    rejected = copy.deepcopy(decided)
    del rejected["settings"]["reviewNotes"][2]["decision"]["accept"]
    rejected["settings"]["reviewNotes"][2]["decision"]["reject"] = "Gölge"
    out["broken/review-decisions-reject-with-asset.kcad"] = container(document(rejected))
    # Schema 187 (docs/adr/1025): a leader style naming its note's text style; schema 186 refuses the field, an empty
    # name is refused.
    led = load("leader-text-style.json")
    led_data = document(led)
    assert led_data.count(b"\x67version\x18\xbb") == 1, "a leader style's text style is schema 187"
    out["leader-text-style.kcad"] = container(led_data)
    out["broken/leader-text-style-in-schema-186.kcad"] = container(
        led_data.replace(b"\x67version\x18\xbb", b"\x67version\x18\xba"))
    bad_led = copy.deepcopy(led)
    bad_led["settings"]["leaderStyles"][0]["textStyle"] = ""
    out["broken/leader-text-style-empty.kcad"] = container(document(bad_led))
    # Schema 251: a virtual cloud's two files placed in the drawing without writing them — a quarter
    # turn about the first file's middle and a lift, a small move; the cloud's box their placed boxes; schema 248
    # refuses the field; a place that scales, and one of 15 numbers, are refused.
    posed = load("pointclouds.json")
    ada = next(e for e in posed["entities"] if e["id"] == 2)
    ada["sources"][0]["pose"] = [0.0, -1.0, 0.0, 4908150.0, 1.0, 0.0, 0.0, 3932550.0, 0.0, 0.0, 1.0, 0.5,
                                 0.0, 0.0, 0.0, 1.0]
    ada["sources"][1]["pose"] = [1.0, 0.0, 0.0, 0.25, 0.0, 1.0, 0.0, -0.5, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]

    def placed_box(m, b):
        pts = [[sum(m[4 * i + k] * p[k] for k in range(3)) + m[4 * i + 3] for i in range(3)]
               for p in ([b[0] if j & 1 == 0 else b[3], b[1] if j & 2 == 0 else b[4], b[2] if j & 4 == 0 else b[5]]
                         for j in range(8))]
        return [min(p[a] for p in pts) for a in range(3)] + [max(p[a] for p in pts) for a in range(3)]

    boxes = [placed_box(s["pose"], s["bounds"]) for s in ada["sources"]]
    ada["bounds"] = [min(b[a] for b in boxes) for a in range(3)] + [max(b[a + 3] for b in boxes) for a in range(3)]
    out["pointcloud-poses.json"] = json_text(posed).encode("utf-8")
    posed_data = document(posed)
    assert posed_data.count(b"\x67version\x18\xfb") == 1, "a cloud file's place is schema 251"
    out["pointcloud-poses.kcad"] = container(posed_data)
    out["broken/pointcloud-pose-in-schema-250.kcad"] = container(
        posed_data.replace(b"\x67version\x18\xfb", b"\x67version\x18\xfa"))
    for name, change in (("pose-scaled", lambda s: s.__setitem__(0, 2.0)), ("pose-fifteen", lambda s: s.pop())):
        broken_posed = copy.deepcopy(posed)
        change(next(e for e in broken_posed["entities"] if e["id"] == 2)["sources"][1]["pose"])
        out[f"broken/pointcloud-{name}.kcad"] = container(document(broken_posed))
    # Schema 255 (usage review UR-003): a CAD drawing's dimensions, texts and hatches each on its own layer; schema 254
    # refuses it, a tool twice and a blank layer are refused.
    tooled = copy.deepcopy(minimal)
    tooled["name"] = "Araç katmanları"
    tooled["settings"]["toolLayers"] = [{"tool": "dimension", "layer": "olcu"}, {"tool": "text", "layer": "yazi"},
                                        {"tool": "hatch", "layer": "tarama"}]
    out["tool-layers.json"] = json_text(tooled).encode("utf-8")
    tooled_data = document(tooled)
    assert tooled_data.count(b"\x67version\x18\xff") == 1, "tool layers are schema 255"
    out["tool-layers.kcad"] = container(tooled_data)
    out["broken/tool-layers-in-schema-254.kcad"] = container(
        tooled_data.replace(b"\x67version\x18\xff", b"\x67version\x18\xfe"))
    for name, change in (
            ("tool-twice", lambda t: t[2].update({"tool": "text"})),
            ("blank-layer", lambda t: t[0].update({"layer": " "}))):
        broken_tooled = copy.deepcopy(tooled)
        change(broken_tooled["settings"]["toolLayers"])
        out[f"broken/tool-layers-{name}.kcad"] = container(document(broken_tooled))
    # The extension `kentos.pens` (ADR 9369): the project's named pens, the header naming `kentos.pens`; without the name
    # `pens` is an unknown field, and an empty list, a name twice (Turkish I as Turkish) and a weight twice are refused.
    penned = copy.deepcopy(minimal)
    penned["name"] = "Kalem kalınlıkları"
    penned["settings"]["pens"] = [{"name": "İnce", "weight": 0.18}, {"name": "Orta", "weight": 0.35},
                                  {"name": "Kalın", "weight": 0.7}, {"name": "Pafta çerçevesi", "weight": 1.4}]
    out["pens.json"] = json_text(penned).encode("utf-8")
    penned_data = document(penned)
    assert penned_data.count(b"\x64pens") == 1
    out["pens.kcad"] = container(penned_data, extensions=("kentos.pens",))
    out["broken/pens-without-extension.kcad"] = container(penned_data)
    for name, change in (
            ("empty", lambda p: p.clear()),
            ("name-twice", lambda p: p[1].update({"name": "ince"})),
            ("weight-twice", lambda p: p[3].update({"weight": 0.7}))):
        broken_penned = copy.deepcopy(penned)
        change(broken_penned["settings"]["pens"])
        out[f"broken/pens-{name}.kcad"] = container(document(broken_penned), extensions=("kentos.pens",))
    # The extension `kentos.working-elevation` (ADR 9407 §4): the project's working elevation, the header naming
    # `kentos.working-elevation`; without the name `workingElevation` is an unknown field.
    working = copy.deepcopy(minimal)
    working["name"] = "Çalışma kotu"
    working["settings"]["workingElevation"] = 1203.75
    out["working-elevation.json"] = json_text(working).encode("utf-8")
    working_data = document(working)
    assert working_data.count(b"\x70workingElevation") == 1
    out["working-elevation.kcad"] = container(working_data, extensions=("kentos.working-elevation",))
    out["broken/working-elevation-without-extension.kcad"] = container(working_data)
    # The extension `kentos.xyz` (ADR 9407 decision 18): the plane's Z of the nine kinds, a spline's Zs (one point
    # without), a NURBS curve's control points' and fit points' Zs, and a block definition's circle with its plane's Z,
    # the header naming `kentos.xyz`. Without the name `z`, `zs` and `fitZs` are unknown fields; Zs not one per point,
    # fit points' Zs without fit points and a `z` on a line (whose Zs are its ends') are refused.
    raised = copy.deepcopy(minimal)
    raised["name"] = "Düzlem kotları"
    at = lambda x, y: {"x": 500000.0 + x, "y": 4400000.0 + y}
    block = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e60"
    raised["blocks"] = [{"id": block, "name": "ROGAR", "base": {"x": 0.0, "y": 0.0}, "entities": [
        {"kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": {"x": 0.0, "y": 0.0}, "r": 0.6, "z": -1.5}]}]
    base = {"layerId": "0", "attrs": {}}
    raised["entities"] = [
        {"kind": "circle", **base, "c": at(0, 0), "r": 2.5, "z": 1012.25},
        {"kind": "arc", **base, "c": at(10, 0), "r": 3.0, "a0": 0.0, "a1": 1.5707963267948966, "z": 1012.5},
        {"kind": "ellipse", **base, "c": at(20, 0), "major": {"x": 4.0, "y": 0.0}, "ratio": 0.5, "t0": 0.0,
         "t1": 6.283185307179586, "z": -0.0},
        {"kind": "text", **base, "p": at(0, 10), "text": "Kot 1013.00", "height": 2.0, "rotation": 0.0, "z": 1013.0},
        {"kind": "hatch", **base, "ring": [at(0, 20), at(10, 20), at(10, 30), at(0, 30)],
         "pattern": {"type": "lines", "angle": 45.0, "spacing": 3.0}, "z": 1011.75},
        {"kind": "insert", **base, "block": block, "p": at(20, 20), "scale": 1.0, "rotation": 0.0, "z": 1010.0},
        {"kind": "leader", **base, "pts": [at(30, 0), at(34, 4)], "text": "Rögar", "height": 1.5, "rotation": 0.0,
         "z": 1012.0},
        {"kind": "table", **base, "p": at(40, 40), "rotation": 0.0, "height": 1.25, "rows": [2.5, 2.5],
         "columns": [8.0, 8.0], "cells": [["Nokta", "Z"], ["R1", "1010.00"]], "z": 1014.5},
        {"kind": "image", **base, "p": at(40, 0), "width": 8.0, "height": 6.0, "rotation": 0.0,
         "asset": "resim-00c1f77f23c38466", "z": 1009.0},
        {"kind": "spline", **base, "pts": [at(0, 50), at(5, 55), at(10, 50), at(15, 55)], "closed": False,
         "zs": [1010.0, 1010.5, None, 1011.5]},
        {"kind": "nurbs", **base, "degree": 2, "ctrl": [at(20, 50), at(25, 55), at(30, 50)],
         "knots": [0.0, 0.0, 0.0, 1.0, 1.0, 1.0], "fit": [at(20, 50), at(30, 50)], "zs": [1008.0, 1009.0, 1010.0],
         "fitZs": [1008.0, 1010.0]},
        {"kind": "circle", **base, "c": at(50, 50), "r": 1.0},
    ]
    for i, e in enumerate(raised["entities"]):
        e["id"] = i + 1
    raised["uids"] = [f"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e{70 + i}" for i in range(len(raised["entities"]))]
    out["xyz.json"] = json_text(raised).encode("utf-8")
    raised_data = document(raised)
    out["xyz.kcad"] = container(raised_data, extensions=("kentos.xyz",))
    out["broken/xyz-without-extension.kcad"] = container(raised_data)
    spline, nurbs = raised["entities"][9]["zs"], raised["entities"][10]
    for name, change in (
            ("spline-zs-short", lambda es: es[9].update({"zs": spline[:3]})),
            ("nurbs-zs-long", lambda es: es[10].update({"zs": nurbs["zs"] + [1011.0]})),
            ("fit-zs-short", lambda es: es[10].update({"fitZs": [1008.0]})),
            ("fit-zs-without-fit", lambda es: es[10].pop("fit")),
            ("z-on-a-line", lambda es: es[11].update({"kind": "line", "a": at(50, 50), "b": at(55, 50), "z": 3.0}))):
        broken_raised = copy.deepcopy(raised)
        change(broken_raised["entities"])
        if name == "z-on-a-line":
            line = broken_raised["entities"][11]
            del line["c"], line["r"]
        out[f"broken/xyz-{name}.kcad"] = container(xyz_unchecked(broken_raised), extensions=("kentos.xyz",))
    # The extension `kentos.symbol-places` (ADR 9377): points placed with their own symbol size and turn, one in a block
    # definition too, the header naming `kentos.symbol-places`; without the name `symbolPlace` is an unknown field, and
    # one on a line, one on a point without a symbol, a size of 0, an unknown unit and an angle of 0 written are refused.
    placed = copy.deepcopy(minimal)
    placed["name"] = "Sembol yerleştir"
    tree = {"symbol": "genel.nokta.doga.agac"}
    placed["entities"] = [
        {"kind": "point", "id": 1, "layerId": "0", "attrs": {}, **tree, "symbolPlace": {"size": 3.0, "unit": "paper", "angle": 30.0},
         "p": {"x": 500001.25, "y": 4400002.5}},
        {"kind": "point", "id": 2, "layerId": "0", "attrs": {}, **tree, "symbolPlace": {"size": 6.0, "unit": "paper"},
         "p": {"x": 500011.25, "y": 4400002.5}},
        {"kind": "point", "id": 3, "layerId": "0", "attrs": {}, "symbol": "genel.nokta.altyapi.elektrik-diregi",
         "symbolPlace": {"size": 2.5, "unit": "world", "angle": -90.0}, "p": {"x": 500021.25, "y": 4400002.5}},
    ]
    placed["uids"] = ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e10", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11",
                      "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e12"]
    out["symbol-places.json"] = json_text(placed).encode("utf-8")
    placed_data = document(placed)
    assert placed_data.count(b"\x6bsymbolPlace") == 3
    out["symbol-places.kcad"] = container(placed_data, extensions=("kentos.symbol-places",))
    out["broken/symbol-places-without-extension.kcad"] = container(placed_data)
    line_placed = copy.deepcopy(placed)
    line_placed["entities"][2] = {"kind": "line", "id": 3, "layerId": "0", "attrs": {}, "symbol": "genel.nokta.altyapi.elektrik-diregi",
                                  "symbolPlace": {"size": 2.5, "unit": "world"}, "a": {"x": 500021.25, "y": 4400002.5},
                                  "b": {"x": 500031.25, "y": 4400002.5}}
    for name, broken_placed in (
            ("on-a-line", line_placed),
            ("without-symbol", {**placed, "entities": [{k: v for k, v in e.items() if k != "symbol" or e["id"] != 2}
                                                       for e in placed["entities"]]}),
            ("size-zero", {**placed, "entities": [{**e, "symbolPlace": {**e["symbolPlace"], "size": 0.0}} if e["id"] == 1 else e
                                                  for e in placed["entities"]]}),
            ("unknown-unit", {**placed, "entities": [{**e, "symbolPlace": {**e["symbolPlace"], "unit": "inch"}} if e["id"] == 1 else e
                                                     for e in placed["entities"]]}),
            ("angle-zero", {**placed, "entities": [{**e, "symbolPlace": {**e["symbolPlace"], "angle": 0.0}} if e["id"] == 2 else e
                                                   for e in placed["entities"]]})):
        data = document_unchecked(broken_placed)
        out[f"broken/symbol-places-{name}.kcad"] = container(data, extensions=("kentos.symbol-places",))
    # The extension `kentos.symbol-of` (ADR 9378): a decision area and a zoning sign that reads it, the header naming
    # `kentos.symbol-of`; without the name `symbolOf` is an unknown field; on an area, on a point without a symbol and
    # a nil id are refused.
    bound = copy.deepcopy(minimal)
    bound["name"] = "İmar sembolü"
    area = {"kind": "polygon", "id": 1, "layerId": "0", "attrs": {"TAKS": "0.30"},
            "pts": [{"x": 500000.0, "y": 4400000.0}, {"x": 500100.0, "y": 4400000.0}, {"x": 500100.0, "y": 4400100.0},
                    {"x": 500000.0, "y": 4400100.0}]}
    of = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e20"
    taks = {"kind": "point", "id": 2, "layerId": "0", "attrs": {"TAKS": "0.30"},
            "symbol": "mpyy.uip.yapi-duzeni.taban-alani-kat-sayisi-taks", "symbolOf": of,
            "p": {"x": 500050.0, "y": 4400050.0}}
    bound["entities"] = [area, taks]
    bound["uids"] = [of, "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e21"]
    out["symbol-of.json"] = json_text(bound).encode("utf-8")
    bound_data = document(bound)
    out["symbol-of.kcad"] = container(bound_data, extensions=("kentos.symbol-of",))
    out["broken/symbol-of-without-extension.kcad"] = container(bound_data)
    for name, change in (
            ("on-an-area", lambda es: es[0].update({"symbolOf": of})),
            ("without-symbol", lambda es: es[1].pop("symbol")),
            ("nil", lambda es: es[1].update({"symbolOf": "00000000-0000-0000-0000-000000000000"}))):
        broken_bound = copy.deepcopy(bound)
        change(broken_bound["entities"])
        data = document_unchecked(broken_bound)
        out[f"broken/symbol-of-{name}.kcad"] = container(data, extensions=("kentos.symbol-of",))
    # The extension `kentos.hatch-backgrounds` (ADR 9382): a hatch filled under its lines, the header naming
    # `kentos.hatch-backgrounds`; without the name `background` is an unknown field; on a polygon and a colour in small
    # letters are refused.
    filled = copy.deepcopy(minimal)
    filled["name"] = "Arka planlı tarama"
    filled["entities"] = [
        {"kind": "hatch", "id": 1, "layerId": "0", "attrs": {}, "background": "#A8D08D",
         "ring": [{"x": 500000.0, "y": 4400000.0}, {"x": 500100.0, "y": 4400000.0}, {"x": 500100.0, "y": 4400100.0},
                  {"x": 500000.0, "y": 4400100.0}],
         "pattern": {"type": "lines", "angle": 45.0, "spacing": 3.0}},
        {"kind": "polygon", "id": 2, "layerId": "0", "attrs": {},
         "pts": [{"x": 500200.0, "y": 4400000.0}, {"x": 500300.0, "y": 4400000.0}, {"x": 500300.0, "y": 4400100.0}]}]
    filled["uids"] = ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e30", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e31"]
    out["hatch-backgrounds.json"] = json_text(filled).encode("utf-8")
    filled_data = document(filled)
    out["hatch-backgrounds.kcad"] = container(filled_data, extensions=("kentos.hatch-backgrounds",))
    out["broken/hatch-backgrounds-without-extension.kcad"] = container(filled_data)
    for name, change in (
            ("on-a-polygon", lambda es: es[1].update({"background": "#A8D08D"})),
            ("small-letters", lambda es: es[0].update({"background": "#a8d08d"}))):
        broken_filled = copy.deepcopy(filled)
        change(broken_filled["entities"])
        data = document_unchecked(broken_filled)
        out[f"broken/hatch-backgrounds-{name}.kcad"] = container(data, extensions=("kentos.hatch-backgrounds",))
    # The extension `kentos.hatch-tiles` (ADR 9388): a project tile pattern and a hatch drawn with it; without the name
    # `tile` is an unknown field (the settings' first); a tile with families and a raster tile with a spacing refused.
    tiled = copy.deepcopy(minimal)
    tiled["name"] = "Karolu tarama"
    trees = {"kind": "svg", "asset": "genel.svg.agac", "size": 4.0, "spacing": [8.0, 7.0], "stagger": True}
    tiled["settings"]["hatchPatterns"] = [{"name": "AGACLIK", "unit": "mm", "tile": trees}]
    tiled["entities"] = [
        {"kind": "hatch", "id": 1, "layerId": "0", "attrs": {},
         "ring": [{"x": 500000.0, "y": 4400000.0}, {"x": 500100.0, "y": 4400000.0}, {"x": 500100.0, "y": 4400100.0},
                  {"x": 500000.0, "y": 4400100.0}],
         "pattern": {"type": "pattern", "angle": 15.0, "spacing": 1.0, "name": "AGACLIK", "scale": 1.0, "tile": trees}}]
    tiled["uids"] = ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e50"]
    out["hatch-tiles.json"] = json_text(tiled).encode("utf-8")
    tiled_data = document(tiled)
    out["hatch-tiles.kcad"] = container(tiled_data, extensions=("kentos.hatch-tiles",))
    out["broken/hatch-tiles-without-extension.kcad"] = container(tiled_data)
    for name, change in (
            ("with-lines", lambda p: p.update({"lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 1.0]}]})),
            ("raster-spacing", lambda p: p["tile"].update({"kind": "raster"}))):
        broken_tiled = copy.deepcopy(tiled)
        broken_tiled["settings"].pop("hatchPatterns")
        change(broken_tiled["entities"][0]["pattern"])
        data = document_unchecked(broken_tiled)
        out[f"broken/hatch-tiles-{name}.kcad"] = container(data, extensions=("kentos.hatch-tiles",))
    # The extension `kentos.hatch-pattern-categories` (ADR 9389): two project patterns, one in a category of two parts;
    # without the name `category` is an unknown field; an empty part is refused.
    sorted_ = copy.deepcopy(minimal)
    sorted_["name"] = "Kategorili desenler"
    sorted_["settings"]["hatchPatterns"] = [
        {"name": "SAZLIK", "unit": "mm", "category": "Arazi/Sulak alan",
         "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 3.0], "dashes": [2.0, -1.0]}]},
        {"name": "DUZ", "unit": "mm", "lines": [{"angle": 45.0, "origin": [0.0, 0.0], "offset": [0.0, 2.0]}]}]
    out["hatch-pattern-categories.json"] = json_text(sorted_).encode("utf-8")
    sorted_data = document(sorted_)
    out["hatch-pattern-categories.kcad"] = container(sorted_data, extensions=("kentos.hatch-pattern-categories",))
    out["broken/hatch-pattern-categories-without-extension.kcad"] = container(sorted_data)
    broken_sorted = copy.deepcopy(sorted_)
    broken_sorted["settings"]["hatchPatterns"][0]["category"] = "Arazi//Sulak alan"
    out["broken/hatch-pattern-categories-empty-part.kcad"] = container(document_unchecked(broken_sorted),
                                                                       extensions=("kentos.hatch-pattern-categories",))
    # The extension `kentos.annotative-inserts` (ADR 9385): a block insert sized on paper at 1:1000, drawn at 1:500 too
    # with a point of its own there; without the name `annotative` is an unknown field.
    scaled = copy.deepcopy(minimal)
    scaled["name"] = "Ölçekli blok"
    scaled["blocks"] = [{"id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e40", "name": "DIREK", "base": {"x": 0.0, "y": 0.0},
                         "entities": [{"kind": "circle", "id": 1, "layerId": "", "attrs": {},
                                       "c": {"x": 0.0, "y": 0.0}, "r": 0.5}]}]
    scaled["entities"] = [{"kind": "insert", "id": 1, "layerId": "0", "attrs": {},
                           "block": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e40", "p": {"x": 500000.0, "y": 4400000.0},
                           "scale": 4.0, "rotation": 0.0,
                           "annotative": {"at": 1000.0, "scales": [{"scale": 500.0,
                                                                     "point": {"x": 500001.0, "y": 4400000.0}}]}}]
    scaled["uids"] = ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e41"]
    out["annotative-inserts.json"] = json_text(scaled).encode("utf-8")
    scaled_data = document(scaled)
    out["annotative-inserts.kcad"] = container(scaled_data, extensions=("kentos.annotative-inserts",))
    out["broken/annotative-inserts-without-extension.kcad"] = container(scaled_data)
    # Schema 257 (docs/adr/9314): a point's name, a text linked to it without a scale; schema 256 refuses it, and a scale
    # without its object is refused.
    named = load("linked-texts.json")
    named["name"] = "Nokta adları"
    point = next(e for e in named["entities"] if e["kind"] == "point")
    of = named["uids"][named["entities"].index(point)]
    named_text = next(e for e in named["entities"] if e["kind"] == "text" and "labelOf" in e)
    named_text.pop("labelScale")
    named_text["labelOf"] = of
    named_text["text"] = point["label"]
    out["name-links.json"] = json_text(named).encode("utf-8")
    named_data = document(named)
    assert named_data.count(b"\x67version\x19\x01\x01") == 1, "a point's name is schema 257"
    out["name-links.kcad"] = container(named_data)
    out["broken/name-links-in-schema-256.kcad"] = container(
        named_data.replace(b"\x67version\x19\x01\x01", b"\x67version\x19\x01\x00"))
    # Schema 208 (docs/adr/2580): a parcel's front edge kept 5 m from the road's edge, a map bond; schema 207 refuses
    # it, and a boundary edge in a parallel and a bond from a boundary to a segment are refused.
    kept = load("map-bond.json")
    kept_data = document(kept)
    assert kept_data.count(b"\x67version\x18\xd0") == 1, "a map bond is schema 208"
    out["map-bond.kcad"] = container(kept_data)
    out["broken/map-bond-in-schema-207.kcad"] = container(
        kept_data.replace(b"\x67version\x18\xd0", b"\x67version\x18\xcf"))

    def parallel(d):
        rule = d["constraints"]["constraints"][0]["rule"]
        rule.update(kind="parallel")
        rule.pop("left")
        rule.pop("parameter")

    def turned(d):
        rule = d["constraints"]["constraints"][0]["rule"]
        rule["a"], rule["b"] = rule["b"], rule["a"]

    for name, change in (("parallel", parallel), ("boundary-first", turned)):
        broken_kept = copy.deepcopy(kept)
        change(broken_kept)
        out[f"broken/map-bond-{name}.kcad"] = container(document(broken_kept))

    # Schema 186 (docs/adr/1023): a dimension style naming its value's text style (an SHX one) beside one without;
    # schema 185 refuses the field; an empty name and one with spaces at its ends are refused.
    dimmed = load("dimension-text-style.json")
    dimmed_data = document(dimmed)
    assert dimmed_data.count(b"\x67version\x18\xba") == 1, "a dimension style's text style is schema 186"
    out["dimension-text-style.kcad"] = container(dimmed_data)
    out["broken/dimension-text-style-in-schema-185.kcad"] = container(
        dimmed_data.replace(b"\x67version\x18\xba", b"\x67version\x18\xb9"))
    for name, value in (("empty", ""), ("spaces", " A-OLCU")):
        bad = copy.deepcopy(dimmed)
        bad["settings"]["dimensionStyles"][0]["textStyle"] = value
        out[f"broken/dimension-text-style-{name}.kcad"] = container(document(bad))
    # Schema 185 (docs/adr/1126 §2–§3): two table styles (one with every cell field, one with a data cell only) and a
    # table that follows the first; schema 184 refuses the settings' field, an unknown cell field, a repeated name
    # (case aside), a zero text height and a bad colour are refused, as is an empty tableStyle.
    tabled = load("table-styles.json")
    tabled_data = document(tabled)
    assert tabled_data.count(b"\x67version\x18\xb9") == 1, "table styles are schema 185"
    out["table-styles.kcad"] = container(tabled_data)
    out["broken/table-styles-in-schema-184.kcad"] = container(
        tabled_data.replace(b"\x67version\x18\xb9", b"\x67version\x18\xb8"))
    for name, change in (
            ("unknown-field", lambda t: t["settings"]["tableStyles"][0]["data"].update({"flow": "up"})),
            ("duplicate", lambda t: t["settings"]["tableStyles"][1].update({"name": "a-tablo"})),
            ("height", lambda t: t["settings"]["tableStyles"][0]["title"].update({"height": 0.0})),
            ("colour", lambda t: t["settings"]["tableStyles"][0]["header"].update({"fill": "#eee"})),
            ("empty-ref", lambda t: t["entities"][0].update({"tableStyle": ""}))):
        broken_styles = copy.deepcopy(tabled)
        change(broken_styles)
        out[f"broken/table-styles-{name}.kcad"] = container(document(broken_styles))
    # Schema 190 (docs/adr/1129): two accepted standards findings (a layer's colour against a package's revision, who and
    # when given; a text style's height against a built-in standard); schema 189 refuses the field, an unknown field,
    # a reason of white space and the same finding against the same standard twice are refused.
    accepted = load("standard-exceptions.json")
    accepted_data = document(accepted)
    assert accepted_data.count(b"\x67version\x18\xbe") == 1, "accepted findings are schema 190"
    out["standard-exceptions.kcad"] = container(accepted_data)
    out["broken/standard-exceptions-in-schema-189.kcad"] = container(
        accepted_data.replace(b"\x67version\x18\xbe", b"\x67version\x18\xbd"))
    for name, change in (
            ("unknown-field", lambda t: t["settings"]["standardExceptions"][0].update({"note": "?"})),
            ("reason", lambda t: t["settings"]["standardExceptions"][1].update({"reason": "  "})),
            ("duplicate", lambda t: t["settings"]["standardExceptions"][1].update(
                {"kind": "layerColor", "subject": "A-DUVAR", "layer": "0", "standard": "ofis-a"}))):
        broken_accepted = copy.deepcopy(accepted)
        change(broken_accepted)
        out[f"broken/standard-exceptions-{name}.kcad"] = container(document(broken_accepted))
    # Schema 183 (docs/adr/1100 §3): two approved sheet template revisions, each with the standard that approved it;
    # schema 182 refuses the field, a repeated template id (case aside) and a revision 0 are bad values.
    approved = load("approved-sheet-templates.json")
    approved_data = document(approved)
    assert approved_data.count(b"\x67version\x18\xb7") == 1, "approved sheet templates are schema 183"
    out["approved-sheet-templates.kcad"] = container(approved_data)
    out["broken/approved-sheet-templates-in-schema-182.kcad"] = container(
        approved_data.replace(b"\x67version\x18\xb7", b"\x67version\x18\xb6"))
    again = copy.deepcopy(approved)
    again["settings"]["approvedSheetTemplates"][1]["templateId"] = "SYS:CAD-MIMARI"
    out["broken/approved-sheet-templates-duplicate.kcad"] = container(document(again))
    zero = copy.deepcopy(approved)
    zero["settings"]["approvedSheetTemplates"][0]["revision"] = 0
    out["broken/approved-sheet-templates-revision.kcad"] = container(document(zero))
    # Schema 165: ordered, portable standard documents. Schema 164 must refuse the new field.
    standard_docs = load("standard-docs.json")
    standard_data = document(standard_docs)
    assert standard_data.count(b"\x67version\x18\xa5") == 1
    out["standard-docs.kcad"] = container(standard_data)
    out["broken/standard-docs-in-schema-164.kcad"] = container(
        standard_data.replace(b"\x67version\x18\xa5", b"\x67version\x18\xa4"))
    duplicate = copy.deepcopy(standard_docs)
    duplicate["settings"]["standardDocs"][1] = duplicate["settings"]["standardDocs"][0].copy()
    out["broken/standard-docs-duplicate.kcad"] = container(document(duplicate))
    # A refers without its table (the writer would not write one): the valid file's map with the pair taken out.
    whole = cmap({"table": text("kbs.ilceler"), "column": text("id")})
    # Schema 135: a CAD project drawn for a building; schema 134 refuses its work, a work KentOS does
    # not know, a CBS project's and a project's without a type are refused too.
    worked = load("cad-work.json")
    cw = document(worked)
    assert cw.count(b"\x67version\x18\x87") == 1, "the work is schema 135"
    out["cad-work.kcad"] = container(cw)
    out["broken/cad-work-in-schema-134.kcad"] = container(cw.replace(b"\x67version\x18\x87", b"\x67version\x18\x86"))
    work = cmap({"cadWork": text("architecture")})[1:]
    assert cw.count(work) == 1
    out["broken/cad-work-unknown.kcad"] = container(cw.replace(work, cmap({"cadWork": text("survey")})[1:]))
    gis = cmap({"workspace": text("cad")})[1:]
    assert cw.count(gis) == 1
    out["broken/cad-work-on-gis.kcad"] = container(cw.replace(gis, cmap({"workspace": text("gis")})[1:]))
    untyped = copy.deepcopy(worked)
    del untyped["settings"]["workspace"]
    out["broken/cad-work-no-type.kcad"] = container(document(untyped))
    # Schema 217 (docs/adr/8012): the project's plan cut height; schema 216 refuses it as unknown.
    cut = document(load("plan-cut.json"))
    assert cut.count(b"\x67version\x18\xd9") == 1, "a plan cut height is schema 217"
    out["plan-cut.kcad"] = container(cut)
    out["broken/plan-cut-in-schema-216.kcad"] = container(cut.replace(b"\x67version\x18\xd9", b"\x67version\x18\xd8"))
    # A height outside 0,3–3 m is refused (a typo of centimetres for metres, 120 for 1,2).
    far = copy.deepcopy(load("plan-cut.json"))
    far["settings"]["arch"]["cutHeight"] = 120.0
    out["broken/plan-cut-out-of-range.kcad"] = container(document(far))
    # Schema 218 (docs/adr/8013): how the project's plan lines are weighted; schema 217 refuses it as unknown.
    groups = document(load("line-groups.json"))
    assert groups.count(b"\x67version\x18\xda") == 1, "line groups are schema 218"
    out["line-groups.kcad"] = container(groups)
    out["broken/line-groups-in-schema-217.kcad"] = container(groups.replace(b"\x67version\x18\xda", b"\x67version\x18\xd9"))
    # Only own and byScale are line groups.
    odd = copy.deepcopy(load("line-groups.json"))
    odd["settings"]["arch"]["lineGroups"] = "thick"
    out["broken/line-groups-unknown.kcad"] = container(document(odd))
    # Schema 219 (docs/adr/8027): a tag framed by an ellipse; schema 218 refuses it as unknown.
    ellipse = document(load("ellipse-tags.json"))
    assert ellipse.count(b"\x67version\x18\xdb") == 1, "an ellipse tag is schema 219"
    out["ellipse-tags.kcad"] = container(ellipse)
    out["broken/ellipse-tags-in-schema-218.kcad"] = container(ellipse.replace(b"\x67version\x18\xdb", b"\x67version\x18\xda"))
    # Schema 220 (docs/adr/8028): a door type K01 and a window type P01 with their joinery codes and a tag writing the
    # door's code and size; schema 219 refuses them as unknown, two types of one code and a code not starting with a
    # letter too.
    coded = document(load("opening-codes.json"))
    assert coded.count(b"\x67version\x18\xdc") == 1, "joinery codes are schema 220"
    out["opening-codes.kcad"] = container(coded)
    out["broken/opening-codes-in-schema-219.kcad"] = container(coded.replace(b"\x67version\x18\xdc", b"\x67version\x18\xdb"))

    def code_bad(name, change):
        d = load("opening-codes.json")
        change(d)
        out["broken/opening-codes-" + name + ".kcad"] = container(document(d))
    code_bad("twice", lambda d: d["settings"]["arch"]["openingTypes"][1].update(code="k01"))
    code_bad("digit-first", lambda d: d["settings"]["arch"]["openingTypes"][0].update(code="1K"))
    # Schema 221 (docs/adr/8029): a units schedule with the regulation's areas; schema 220 refuses it as unknown.
    paiy = document(load("paiy-areas.json"))
    assert paiy.count(b"\x67version\x18\xdd") == 1, "the regulation's areas are schema 221"
    out["paiy-areas.kcad"] = container(paiy)
    out["broken/paiy-areas-in-schema-220.kcad"] = container(paiy.replace(b"\x67version\x18\xdd", b"\x67version\x18\xdc"))
    # Schema 222 (docs/adr/8030): the parcel's zoning; schema 221 refuses it as unknown, a parcel of no area too.
    zoned = document(load("zoning.json"))
    assert zoned.count(b"\x67version\x18\xde") == 1, "the zoning is schema 222"
    out["zoning.kcad"] = container(zoned)
    out["broken/zoning-in-schema-221.kcad"] = container(zoned.replace(b"\x67version\x18\xde", b"\x67version\x18\xdd"))
    flat = load("zoning.json")
    flat["settings"]["arch"]["zoning"]["parcelArea"] = 0.0
    out["broken/zoning-no-parcel.kcad"] = container(document(flat))
    # Emsal ve TAKS tablosu is schema 222 on its own, the project without a zoning.
    bare = load("zoning.json")
    del bare["settings"]["arch"]["zoning"]
    bare = document(bare)
    assert bare.count(b"\x67version\x18\xde") == 1, "the zoning table is schema 222"
    out["broken/zoning-table-in-schema-221.kcad"] = container(bare.replace(b"\x67version\x18\xde", b"\x67version\x18\xdd"))
    # Schema 223 (docs/adr/8031): kat irtifakı; schema 222 refuses it as unknown, an annex without its unit too.
    land = document(load("land-shares.json"))
    assert land.count(b"\x67version\x18\xdf") == 1, "kat irtifakı is schema 223"
    out["land-shares.kcad"] = container(land)
    out["broken/land-shares-in-schema-222.kcad"] = container(land.replace(b"\x67version\x18\xdf", b"\x67version\x18\xde"))
    loose = load("land-shares.json")
    del loose["settings"]["arch"]["program"]["units"][-1]["annexOf"]
    out["broken/land-shares-annex-without-unit.kcad"] = container(document(loose))
    # Schema 224 (docs/adr/8032): the site plan; schema 223 refuses it as unknown, a negative setback too.
    site = document(load("site-plan.json"))
    assert site.count(b"\x67version\x18\xe0") == 1, "the site plan is schema 224"
    out["site-plan.kcad"] = container(site)
    out["broken/site-plan-in-schema-223.kcad"] = container(site.replace(b"\x67version\x18\xe0", b"\x67version\x18\xdf"))
    short = load("site-plan.json")
    short["settings"]["arch"]["site"]["edges"][2]["setback"] = -1.0
    out["broken/site-plan-negative-setback.kcad"] = container(document(short))
    # Schema 225 (docs/adr/8034): the municipality's regulation; schema 224 refuses it as unknown.
    local = document(load("local-rules.json"))
    assert local.count(b"\x67version\x18\xe1") == 1, "the local regulation is schema 225"
    out["local-rules.kcad"] = container(local)
    out["broken/local-rules-in-schema-224.kcad"] = container(local.replace(b"\x67version\x18\xe1", b"\x67version\x18\xe0"))
    # Schema 226 (docs/adr/8035): the building's sprinkler system; schema 225 refuses it as unknown.
    sprinklers = document(load("sprinklers.json"))
    assert sprinklers.count(b"\x67version\x18\xe2") == 1, "the sprinkler system is schema 226"
    out["sprinklers.kcad"] = container(sprinklers)
    out["broken/sprinklers-in-schema-225.kcad"] = container(sprinklers.replace(b"\x67version\x18\xe2", b"\x67version\x18\xe1"))
    # Schema 227 (docs/adr/8036): Otopark and Sığınak hesabı; schema 226 refuses them as unknown.
    provision = document(load("provision-tables.json"))
    assert provision.count(b"\x67version\x18\xe3") == 1, "the parking and shelter tables are schema 227"
    out["provision-tables.kcad"] = container(provision)
    out["broken/provision-tables-in-schema-226.kcad"] = container(provision.replace(b"\x67version\x18\xe3", b"\x67version\x18\xe2"))
    # Schema 228 (docs/adr/8038): Mahal listesi; schema 227 refuses its finishes and columns as unknown.
    room_list = document(load("room-list.json"))
    assert room_list.count(b"\x67version\x18\xe4") == 1, "the room list is schema 228"
    out["room-list.kcad"] = container(room_list)
    out["broken/room-list-in-schema-227.kcad"] = container(room_list.replace(b"\x67version\x18\xe4", b"\x67version\x18\xe3"))
    # Schema 229 (docs/adr/8038): a type's frame and leaves and its U value; schema 228 refuses them as unknown.
    specs = document(load("opening-specs.json"))
    assert specs.count(b"\x67version\x18\xe5") == 1, "a type's frame and U value are schema 229"
    out["opening-specs.kcad"] = container(specs)
    out["broken/opening-specs-in-schema-228.kcad"] = container(specs.replace(b"\x67version\x18\xe5", b"\x67version\x18\xe4"))
    # Schema 230 (docs/adr/8039): a door's or window's own phase; schema 229 refuses it as unknown.
    phases = document(load("opening-phases.json"))
    assert phases.count(b"\x67version\x18\xe6") == 1, "an opening's own phase is schema 230"
    out["opening-phases.kcad"] = container(phases)
    out["broken/opening-phases-in-schema-229.kcad"] = container(phases.replace(b"\x67version\x18\xe6", b"\x67version\x18\xe5"))
    # Schema 231 (docs/adr/8039 §5): the Tadilat projesi view; schema 230 refuses the value.
    renovation = document(load("renovation-view.json"))
    assert renovation.count(b"\x67version\x18\xe7") == 1, "the Tadilat projesi view is schema 231"
    out["renovation-view.kcad"] = container(renovation)
    out["broken/renovation-view-in-schema-230.kcad"] = container(renovation.replace(b"\x67version\x18\xe7", b"\x67version\x18\xe6"))
    # Schema 232 (docs/adr/8040 §2): a slab's layers; schema 231 refuses them.
    layered = document(load("slab-layers.json"))
    assert layered.count(b"\x67version\x18\xe8") == 1, "a slab's layers are schema 232"
    out["slab-layers.kcad"] = container(layered)
    out["broken/slab-layers-in-schema-231.kcad"] = container(layered.replace(b"\x67version\x18\xe8", b"\x67version\x18\xe7"))
    # Schema 233 (docs/adr/8040 §3): a room's floor offset and asma tavan; schema 232 refuses them.
    heights = document(load("room-heights.json"))
    assert heights.count(b"\x67version\x18\xe9") == 1, "a room's floor offset and asma tavan are schema 233"
    out["room-heights.kcad"] = container(heights)
    out["broken/room-heights-in-schema-232.kcad"] = container(heights.replace(b"\x67version\x18\xe9", b"\x67version\x18\xe8"))
    # Schema 234 (docs/adr/8041 §1): beams; schema 233 does not know the kind.
    beams = document(load("beams.json"))
    assert beams.count(b"\x67version\x18\xea") == 1, "beams are schema 234"
    out["beams.kcad"] = container(beams)
    out["broken/beams-in-schema-233.kcad"] = container(beams.replace(b"\x67version\x18\xea", b"\x67version\x18\xe9"))
    # Schema 237 (docs/adr/8044 §1): roofs; schema 236 does not know the kind.
    roofs = document(load("roofs.json"))
    assert roofs.count(b"\x67version\x18\xed") == 1, "roofs are schema 237"
    out["roofs.kcad"] = container(roofs)
    out["broken/roofs-in-schema-236.kcad"] = container(roofs.replace(b"\x67version\x18\xed", b"\x67version\x18\xec"))
    # Schema 238 (docs/adr/8044 §6): a roof's chimneys, vents and windows; schema 237 refuses them.
    roof_parts = document(load("roof-parts.json"))
    assert roof_parts.count(b"\x67version\x18\xee") == 1, "a roof's parts are schema 238"
    out["roof-parts.kcad"] = container(roof_parts)
    out["broken/roof-parts-in-schema-237.kcad"] = container(roof_parts.replace(b"\x67version\x18\xee", b"\x67version\x18\xed"))
    # Schema 239 (docs/adr/8044 §8): a roof's gutter and snow guard; schema 238 refuses them.
    roof_edges = document(load("roof-edges.json"))
    assert roof_edges.count(b"\x67version\x18\xef") == 1, "a roof's gutter and snow guard are schema 239"
    out["roof-edges.kcad"] = container(roof_edges)
    out["broken/roof-edges-in-schema-238.kcad"] = container(roof_edges.replace(b"\x67version\x18\xef", b"\x67version\x18\xee"))
    # Schema 240 (docs/adr/8044 §8): a roof's downpipes; schema 239 refuses them.
    roof_downpipes = document(load("roof-downpipes.json"))
    assert roof_downpipes.count(b"\x67version\x18\xf0") == 1, "a roof's downpipes are schema 240"
    out["roof-downpipes.kcad"] = container(roof_downpipes)
    out["broken/roof-downpipes-in-schema-239.kcad"] = container(roof_downpipes.replace(b"\x67version\x18\xf0", b"\x67version\x18\xef"))
    # Schema 241 (docs/adr/8045 §1): a balanced stair's winders; schema 240 refuses them.
    stair_winders = document(load("stair-winders.json"))
    assert stair_winders.count(b"\x67version\x18\xf1") == 1, "a balanced stair's winders are schema 241"
    out["stair-winders.kcad"] = container(stair_winders)
    out["broken/stair-winders-in-schema-240.kcad"] = container(stair_winders.replace(b"\x67version\x18\xf1", b"\x67version\x18\xf0"))
    # Schema 242 (docs/adr/8045 §3): free-standing railings; schema 241 does not know the kind.
    railing_objects = document(load("railing-objects.json"))
    assert railing_objects.count(b"\x67version\x18\xf2") == 1, "free-standing railings are schema 242"
    out["railing-objects.kcad"] = container(railing_objects)
    out["broken/railing-objects-in-schema-241.kcad"] = container(railing_objects.replace(b"\x67version\x18\xf2", b"\x67version\x18\xf1"))
    # Schema 235 (docs/adr/8041 §2): a column's material; schema 234 refuses it.
    material = document(load("column-material.json"))
    assert material.count(b"\x67version\x18\xeb") == 1, "a column's material is schema 235"
    out["column-material.kcad"] = container(material)
    out["broken/column-material-in-schema-234.kcad"] = container(material.replace(b"\x67version\x18\xeb", b"\x67version\x18\xea"))
    # Schema 236 (docs/adr/8041 §3): a beam's role and base; schema 235 refuses them.
    roles = document(load("beam-roles.json"))
    assert roles.count(b"\x67version\x18\xec") == 1, "a beam's role and base are schema 236"
    out["beam-roles.kcad"] = container(roles)
    out["broken/beam-roles-in-schema-235.kcad"] = container(roles.replace(b"\x67version\x18\xec", b"\x67version\x18\xeb"))
    # Schema 182 (docs/adr/1030): a table's parts, a cell of several lines and a data extraction table; schema 181
    # refuses each of them.
    extracted = load("table-extraction.json")
    xd = document(extracted)
    assert xd.count(b"\x67version\x18\xb6") == 1, "a table's parts and an extraction table are schema 182"
    out["table-extraction.kcad"] = container(xd)

    def in_181(change):
        doc = copy.deepcopy(extracted)
        change(doc)
        body = document(doc)
        assert body.count(b"\x67version\x18\xb6") == 1, "schema 182"
        return container(body.replace(b"\x67version\x18\xb6", b"\x67version\x18\xb5"))

    def only(keep):
        def change(doc):
            t = doc["entities"][0]
            if keep != "breaks":
                t.pop("breaks")
            if keep != "lines":
                t["cells"][1][2] = "Toplantı odası"
                doc["entities"] = doc["entities"][:1]
                doc["uids"] = doc["uids"][:1]
            if keep != "extraction":
                t.pop("source")
        return change

    out["broken/table-breaks-in-schema-181.kcad"] = in_181(only("breaks"))
    out["broken/table-lines-in-schema-181.kcad"] = in_181(only("lines"))
    out["broken/table-extraction-in-schema-181.kcad"] = in_181(only("extraction"))
    # Schema 136: a layer's indexes, a key over two fields, a plain one and a key taking empty values as
    # the same; schema 135 refuses them, an empty list, a group's, one over a field the layer lacks, empty values the
    # same on a plain index and a default written are refused too.
    # Schema 137 (docs/adr/0770): the architectural bonds, a face to face distance, two axes parallel, a jamb to a
    # crossing wall's face and a fixed axis; schema 136 refuses them, a wall line in a coincident and a jamb with a
    # point are refused too.
    bonded = load("arch-bonds.json")
    ab = document(bonded)
    assert ab.count(b"\x67version\x18\x89") == 1, "the bonds are schema 137"
    out["arch-bonds.kcad"] = container(ab)
    out["broken/arch-bonds-in-schema-136.kcad"] = container(ab.replace(b"\x67version\x18\x89", b"\x67version\x18\x88"))

    def bond_bad(name, change):
        d = copy.deepcopy(bonded)
        change(d)
        out["broken/arch-bonds-" + name + ".kcad"] = container(document(d))
    bond_bad("coincident", lambda d: d["constraints"]["constraints"][1]["rule"].update(kind="coincident"))
    bond_bad("mixed", lambda d: d["constraints"]["constraints"][2]["rule"].update(b={"uid": d["uids"][0], "element": {"kind": "point", "place": {"kind": "start"}}}))
    # Schema 243 (docs/adr/8049 §2): a wall's axis kept 1.5 m from a grid and another wall parallel to it; schema 242
    # refuses the grid's line, a grid in a coincident and a grid with a boundary edge are refused too.
    gridded = load("arch-grid-bond.json")
    gb = document(gridded)
    assert gb.count(b"\x67version\x18\xf3") == 1, "a grid's bond is schema 243"
    out["arch-grid-bond.kcad"] = container(gb)
    out["broken/arch-grid-bond-in-schema-242.kcad"] = container(gb.replace(b"\x67version\x18\xf3", b"\x67version\x18\xf2"))

    def grid_bad(name, change):
        d = copy.deepcopy(gridded)
        change(d)
        out["broken/arch-grid-bond-" + name + ".kcad"] = container(document(d))
    grid_bad("coincident", lambda d: d["constraints"]["constraints"][1]["rule"].update(kind="coincident"))
    grid_bad("boundary", lambda d: d["constraints"]["constraints"][1]["rule"].update(b={"uid": d["uids"][0], "element": {"kind": "boundary", "part": 0, "ring": 0, "index": 0}}))
    # Schema 244 (docs/adr/8049 §3): a wall's face kept flush with a column's side and another wall parallel to the
    # column's next side; schema 243 refuses the column's side, a side past 3 and a column's side in a coincident are
    # refused too.
    sided = load("arch-column-bond.json")
    cb = document(sided)
    assert cb.count(b"\x67version\x18\xf4") == 1, "a column side's bond is schema 244"
    out["arch-column-bond.kcad"] = container(cb)
    out["broken/arch-column-bond-in-schema-243.kcad"] = container(cb.replace(b"\x67version\x18\xf4", b"\x67version\x18\xf3"))

    def side_bad(name, change):
        d = copy.deepcopy(sided)
        change(d)
        out["broken/arch-column-bond-" + name + ".kcad"] = container(document(d))
    side_bad("side-4", lambda d: d["constraints"]["constraints"][0]["rule"]["b"]["element"].update(side=4))
    side_bad("coincident", lambda d: d["constraints"]["constraints"][1]["rule"].update(kind="coincident"))

    # Schema 139 (docs/adr/0772): a door type K01, a door following it with its own frame and a construction; schema 138
    # refuses them, a type without a version, an exception on an opening following nothing and a KentOS id too.
    typed = load("opening-types.json")
    ot = document(typed)
    assert ot.count(b"\x67version\x18\x8b") == 1, "the types are schema 139"
    out["opening-types.kcad"] = container(ot)
    out["broken/opening-types-in-schema-138.kcad"] = container(ot.replace(b"\x67version\x18\x8b", b"\x67version\x18\x8a"))

    def type_bad(name, change):
        d = load("opening-types.json")
        change(d)
        out["broken/opening-types-" + name + ".kcad"] = container(document(d))
    type_bad("kentos-id", lambda d: d["settings"]["arch"]["openingTypes"][0].update(id="kentos-k01"))
    type_bad("version-zero", lambda d: d["settings"]["arch"]["openingTypes"][0].update(version=0))
    type_bad("overrides-untyped", lambda d: d["entities"][1].pop("typeVersion"))
    type_bad("build-empty", lambda d: d["entities"][1].update(build={}))
    # Schema 142 (docs/adr/0775): the bathroom as a module and a removed one; schema 141 refuses them, a module of
    # version 0, an object in two instances and a removed module keeping its members too.
    md = document(load("modules.json"))
    assert md.count(b"\x67version\x18\x8e") == 1, "the modules are schema 142"
    out["modules.kcad"] = container(md)
    out["broken/modules-in-schema-141.kcad"] = container(md.replace(b"\x67version\x18\x8e", b"\x67version\x18\x8d"))

    def module_bad(name, change):
        d = load("modules.json")
        change(d)
        out["broken/modules-" + name + ".kcad"] = container(document(d))
    module_bad("version-zero", lambda d: d["settings"]["arch"]["modules"][0].update(version=0))
    module_bad("object-twice", lambda d: d["settings"]["arch"]["modules"][1]["instances"][0]["members"][0].update(
        uid="0192f5a1-7750-7000-8000-000000000001"))
    module_bad("removed-members", lambda d: d["settings"]["arch"]["modules"][1].update(
        members=d["settings"]["arch"]["modules"][0]["members"][:1]))
    # Schema 145 (docs/adr/0779): the flat as a module, its first instance in the program's flat d1; schema 144 refuses
    # the instance's group, and an empty group is a bad value.
    mu = document(load("module-units.json"))
    assert mu.count(b"\x67version\x18\x91") == 1, "the module's group is schema 145"
    out["module-units.kcad"] = container(mu)
    out["broken/module-units-in-schema-144.kcad"] = container(mu.replace(b"\x67version\x18\x91", b"\x67version\x18\x90"))
    bad_unit = load("module-units.json")
    bad_unit["settings"]["arch"]["modules"][0]["instances"][0]["unit"] = " "
    out["broken/module-units-empty.kcad"] = container(document(bad_unit))
    # Schema 149 (docs/adr/0788): a kitchen's options A, B and an empty one, a view showing B; the schema
    # before refuses them, an object in two options and a primary that is not the set's are bad values.
    op = document(load("options.json"))
    assert op.count(b"\x67version\x18\x95") == 1, "the options are schema 149"
    out["options.kcad"] = container(op)
    out["broken/options-in-schema-148.kcad"] = container(op.replace(b"\x67version\x18\x95", b"\x67version\x18\x94"))

    def option_bad(name, change):
        d = load("options.json")
        change(d["settings"]["arch"]["options"][0])
        out["broken/options-" + name + ".kcad"] = container(document(d))
    option_bad("object-twice", lambda s: s["options"][1].update(members=list(s["options"][0]["members"])))
    option_bad("primary-unknown", lambda s: s.update(primary="z"))
    # Schema 152 (docs/adr/0796): a duplex, its first floor's walls, room and bed on the storey above the
    # base; the schema before refuses it, a storey on a door is a bad value.
    ms = document(load("module-storeys.json"))
    assert ms.count(b"\x67version\x18\x98") == 1, "the storeys are schema 152"
    out["module-storeys.kcad"] = container(ms)
    out["broken/module-storeys-in-schema-151.kcad"] = container(ms.replace(b"\x67version\x18\x98", b"\x67version\x18\x97"))
    bad_storey = load("module-storeys.json")
    door = next(m for m in bad_storey["settings"]["arch"]["modules"][0]["members"] if m["entity"]["kind"] == "opening")
    door["storey"] = 1
    out["broken/module-storeys-on-a-door.kcad"] = container(document(bad_storey))
    # Schema 155 (docs/adr/0811): the duplex's upper storey placed alone on the 2nd floor (an instance holding storey
    # 1 only); the schema before refuses it, a storey past 15 is a bad value.
    st = document(load("instance-storeys.json"))
    assert st.count(b"\x67version\x18\x9b") == 1, "a single-storey instance is schema 155"
    out["instance-storeys.kcad"] = container(st)
    out["broken/instance-storeys-in-schema-154.kcad"] = container(st.replace(b"\x67version\x18\x9b", b"\x67version\x18\x9a"))
    bad_inst = load("instance-storeys.json")
    bad_inst["settings"]["arch"]["modules"][0]["instances"][1]["storey"] = 16
    out["broken/instance-storeys-past-15.kcad"] = container(document(bad_inst))
    # Schema 126 (docs/adr/0725): a gapped grid, a gapped arc, a column anchored at its lower left on two grids, an L
    # column anchored at its top, beside a plain grid and a plain column.
    gc = document(load("grid-column-forms.json"))
    assert gc.count(b"\x67version\x18\x7e") == 1
    out["grid-column-forms.kcad"] = container(gc)
    out["broken/grid-column-forms-in-schema-125.kcad"] = container(gc.replace(b"\x67version\x18\x7e", b"\x67version\x18\x7d"))
    def form_bad(name, index, change):
        d = load("grid-column-forms.json")
        change(d["entities"][index])
        out["broken/grid-column-form-" + name + ".kcad"] = container(document(d))
    form_bad("ends-zero", 0, lambda e: e.update(ends=0.0))
    form_bad("ends-far", 0, lambda e: e.update(ends=1000.5))
    form_bad("legs-not-l", 3, lambda e: e.update(legs=[0.1, 0.1]))
    form_bad("l-without-legs", 4, lambda e: e.pop("legs"))
    form_bad("legs-thick", 4, lambda e: e.update(legs=[0.5, 0.3]))
    form_bad("anchor-default", 3, lambda e: e.update(anchor="center"))
    form_bad("anchor-unknown", 3, lambda e: e.update(anchor="middle"))
    # Schema 125 (docs/adr/0724): stairs whose rise is their level's height, one curved with a centre post, beside one
    # of its own height.
    sl2 = document(load("stair-levels.json"))
    assert sl2.count(b"\x67version\x18\x7d") == 1
    out["stair-levels.kcad"] = container(sl2)
    out["broken/stair-levels-in-schema-124.kcad"] = container(sl2.replace(b"\x67version\x18\x7d", b"\x67version\x18\x7c"))
    def stair_level_bad(name, index, change):
        d = load("stair-levels.json")
        change(d["entities"][index])
        out["broken/stair-level-" + name + ".kcad"] = container(document(d))
    stair_level_bad("without-level", 0, lambda e: e.pop("arch"))
    stair_level_bad("false", 0, lambda e: e.update(heightFromLevel=False))
    stair_level_bad("post-straight", 0, lambda e: e.update(post=0.2))
    stair_level_bad("post-wide", 1, lambda e: e.update(post=5.0))
    # Schema 124 (docs/adr/0723 §2): ramps bound to their level (one at the level, one below it going down) beside one
    # with a base of its own, which alone would stay in the schema before.
    rl = document(load("ramp-levels.json"))
    assert rl.count(b"\x67version\x18\x7c") == 1
    out["ramp-levels.kcad"] = container(rl)
    out["broken/ramp-levels-in-schema-123.kcad"] = container(rl.replace(b"\x67version\x18\x7c", b"\x67version\x18\x7b"))
    def ramp_level_bad(name, index, change):
        d = load("ramp-levels.json")
        change(d["entities"][index])
        out["broken/ramp-level-" + name + ".kcad"] = container(document(d))
    ramp_level_bad("without-level", 0, lambda e: e.pop("arch"))
    ramp_level_bad("far-offset", 1, lambda e: e.update(baseOffset=1000.5))
    # Schema 138 (docs/adr/0771): a wall style's and a wall's plasters that turn at the ends, a wall end's node decision,
    # a slab bound to its walls, one bound to a space that is gone; schema 137 refuses them, and a turning layer written
    # false, an empty decision, a default face written, a walls' bound without its seed are refused too.
    bp_doc = load("building-parts.json")
    bp = document(bp_doc)
    assert bp.count(b"\x67version\x18\x8a") == 1, "the building parts are schema 138"
    out["building-parts.kcad"] = container(bp)
    out["broken/building-parts-in-schema-137.kcad"] = container(bp.replace(b"\x67version\x18\x8a", b"\x67version\x18\x89"))

    def parts_bad(name, change):
        d = copy.deepcopy(bp_doc)
        change(d)
        out["broken/building-parts-" + name + ".kcad"] = container(document(d))
    parts_bad("wrap-false", lambda d: d["entities"][0]["components"][1].update(wrap=False))
    parts_bad("pass-empty", lambda d: d["entities"][1]["joins"].update(endPass=[]))
    parts_bad("bound-face-default", lambda d: d["entities"][3]["bound"].update(face="outline"))
    parts_bad("bound-without-seed", lambda d: d["entities"][3]["bound"].pop("seed"))
    parts_bad("bound-unknown-field", lambda d: d["entities"][3]["bound"].update(bogus=1.0))
    # Schema 140 (docs/adr/0773): a building program (a building and its wing, a unit, a common area, a brief, a
    # fixture's clearance) and spaces in its groups; schema 139 refuses them, and an upside-down range, a number given
    # twice, a wing not of its building, an empty program and an outdoor flag written false are refused too.
    bg_doc = load("building-program.json")
    bg = document(bg_doc)
    assert bg.count(b"\x67version\x18\x8c") == 1, "the building program is schema 140"
    out["building-program.kcad"] = container(bg)
    out["broken/building-program-in-schema-139.kcad"] = container(bg.replace(b"\x67version\x18\x8c", b"\x67version\x18\x8b"))

    def program_bad(name, change):
        d = copy.deepcopy(bg_doc)
        change(d)
        out["broken/building-program-" + name + ".kcad"] = container(document(d))
    program_bad("range-upside-down", lambda d: d["settings"]["arch"]["program"]["briefs"][0].update(areaMin=20.0))
    program_bad("number-twice", lambda d: d["settings"]["arch"]["program"]["units"][1].update(number="1"))
    program_bad("wing-elsewhere", lambda d: d["settings"]["arch"]["program"]["units"][0].update(wing="yok"))
    program_bad("empty", lambda d: d["settings"]["arch"].update(program={}))
    program_bad("outdoor-false", lambda d: d["settings"]["arch"]["program"]["briefs"][1].update(outdoor=False))
    # Schema 147 (docs/adr/0784): the program's shares (a weight rule, two units' weights) and a building's and a
    # wing's levels; schema 146 refuses them (the field), and a weight written with a comma, a wing's level not its
    # building's and a level written twice are refused.
    ps_doc = load("program-shares.json")
    ps = document(ps_doc)
    assert ps.count(b"\x67version\x18\x93") == 1, "the program's shares are schema 147"
    out["program-shares.kcad"] = container(ps)
    out["broken/program-shares-in-schema-146.kcad"] = container(ps.replace(b"\x67version\x18\x93", b"\x67version\x18\x92"))

    def shares_bad(name, change):
        d = copy.deepcopy(ps_doc)
        change(d["settings"]["arch"]["program"])
        out["broken/program-shares-" + name + ".kcad"] = container(document(d))
    shares_bad("weight-comma", lambda p: p["units"][0].update(shareWeight="120,5"))
    shares_bad("wing-level-elsewhere", lambda p: p["buildings"][0]["wings"][0].update(levels=["cati"]))
    shares_bad("level-twice", lambda p: p["buildings"][0].update(levels=["zemin", "zemin"]))
    # Schema 141 (docs/adr/0774): named views with recipes (a level, a level with the one below, a phase, a layer
    # state, categories left out, a scale) beside one without; schema 140 refuses them, and an empty recipe, a version
    # 0, a category twice, an unknown category, a scale above 1:100 000, `below` written false are refused too.
    vr_doc = load("view-recipes.json")
    vr = document(vr_doc)
    assert vr.count(b"\x67version\x18\x8d") == 1, "the view recipes are schema 141"
    out["view-recipes.kcad"] = container(vr)
    out["broken/view-recipes-in-schema-140.kcad"] = container(vr.replace(b"\x67version\x18\x8d", b"\x67version\x18\x8c"))

    def recipe_bad(name, change):
        d = copy.deepcopy(vr_doc)
        change(d["settings"]["namedViews"][1]["recipe"])
        body = d["settings"]["namedViews"][1]["recipe"]
        enc = cmap({k: (uint(v) if type(v) is int else text(v) if isinstance(v, str)
                        else array([text(x) for x in v]) if isinstance(v, list)
                        else cmap({kk: (text(vv) if isinstance(vv, str) else (b"\xf5" if vv else b"\xf4")) for kk, vv in v.items()}))
                    for k, v in body.items()})
        d["settings"]["namedViews"][1]["recipe"] = {"version": 7, "scale": 77}
        payload = document(d)
        good = cmap({"version": uint(7), "scale": uint(77)})
        assert payload.count(good) == 1
        out["broken/view-recipe-" + name + ".kcad"] = container(payload.replace(good, enc))
    recipe_bad("empty", lambda r: [r.pop(k) for k in list(r) if k != "version"])
    recipe_bad("version-zero", lambda r: r.update(version=0))
    recipe_bad("category-twice", lambda r: r.update(hidden=["tags", "tags"]))
    recipe_bad("unknown-category", lambda r: r.update(hidden=["furniture"]))
    recipe_bad("scale-too-large", lambda r: r.update(scale=100_001))
    recipe_bad("below-false", lambda r: r.update(level={"id": "zemin", "below": False}))
    recipe_bad("unknown-field", lambda r: r.update(note="x"))
    # Schema 143 (docs/adr/0781): recipes with the walls' detail and the crop; schema 142 refuses them, an unknown
    # detail is an unknown field, a crop written false is refused.
    vd_doc = load("view-recipe-details.json")
    vd = document(vd_doc)
    assert vd.count(b"\x67version\x18\x8f") == 1, "the recipes' detail and crop are schema 143"
    out["view-recipe-details.kcad"] = container(vd)
    out["broken/view-recipe-details-in-schema-142.kcad"] = container(vd.replace(b"\x67version\x18\x8f", b"\x67version\x18\x8e"))
    good = cmap({"version": uint(2), "detail": text("detailed"), "crop": b"\xf5"})
    assert vd.count(good) == 1, "the detailed, cropped recipe"
    out["broken/view-recipe-detail-unknown.kcad"] = container(
        vd.replace(good, cmap({"version": uint(2), "detail": text("fine"), "crop": b"\xf5"})))
    out["broken/view-recipe-crop-false.kcad"] = container(
        vd.replace(good, cmap({"version": uint(2), "detail": text("detailed"), "crop": b"\xf4"})))
    # Schema 146 (docs/adr/0783): two view templates (pens, a scale; black and white), a view following one with its own
    # level and crop, another with its own pens in black and white; schema 145 refuses them, and a pen twice, a pen with
    # neither weight nor colour, a template with a level, a view following a template it lacks, and a view following a
    # template with its own scale are refused too.
    vt = document(load("view-templates.json"))
    assert vt.count(b"\x67version\x18\x92") == 1, "the view templates are schema 146"
    out["view-templates.kcad"] = container(vt)
    out["broken/view-templates-in-schema-145.kcad"] = container(vt.replace(b"\x67version\x18\x92", b"\x67version\x18\x91"))

    def template_bad(name, change):
        d = load("view-templates.json")
        change(d["settings"])
        out["broken/view-templates-" + name + ".kcad"] = raw_document(d)

    template_bad("pen-twice", lambda st: st["viewTemplates"][0]["recipe"]["pens"].append({"of": "walls", "weight": 0.25}))
    template_bad("pen-empty", lambda st: st["viewTemplates"][0]["recipe"]["pens"].append({"of": "tags"}))
    template_bad("with-level", lambda st: st["viewTemplates"][1]["recipe"].update(level={"id": "zemin"}))
    template_bad("missing", lambda st: st["namedViews"][0]["recipe"].update(template="t-yok"))
    template_bad("own-scale", lambda st: st["namedViews"][0]["recipe"].update(scale=20))
    # Schema 144 (docs/adr/0777): a revolving door with its drum, a pocket door, a folding door folding to both jambs
    # with that its own exception, a two-leaf sliding door on its track with its overlap; schema 143 and
    # schema 140 refuse them, and two wings on a revolving door, a folding window, a drum on
    # a swinging door, a track written false and an odd number of panels folding both ways are refused too.
    sd_doc = load("special-doors.json")
    sd = document(sd_doc)
    assert sd.count(b"\x67version\x18\x90") == 1, "the special doors are schema 144"
    out["special-doors.kcad"] = container(sd)
    out["broken/special-doors-in-schema-143.kcad"] = container(sd.replace(b"\x67version\x18\x90", b"\x67version\x18\x8f"))
    out["broken/special-doors-in-schema-140.kcad"] = container(sd.replace(b"\x67version\x18\x90", b"\x67version\x18\x8c"))

    def door_bad(name, change):
        d = copy.deepcopy(sd_doc)
        change(d)
        out["broken/special-doors-" + name + ".kcad"] = container(document(d))
    door_bad("revolving-two-wings", lambda d: d["entities"][1].update(leaves=2))
    door_bad("folding-window", lambda d: d["entities"][3].update(form="window"))
    door_bad("drum-on-swing", lambda d: (d["entities"][1].pop("operation"), d["entities"][1].pop("leaves")))
    door_bad("track-false", lambda d: d["entities"][4]["build"].update(track=False))
    door_bad("both-sides-odd", lambda d: d["entities"][3].update(leaves=3))
    # Schema 150 (docs/adr/0792): a three-leaf sliding door on three tracks following its type, a four-leaf one parting
    # to both jambs on its rails with its overlap, a three-leaf sliding window on two tracks; schema 148 and 144 refuse
    # them, and five leaves, tracks on two leaves, four tracks, three tracks parting both ways and three leaves parting
    # both ways are refused too.
    ms_doc = load("multi-slide.json")
    ms = document(ms_doc)
    assert ms.count(b"\x67version\x18\x96") == 1, "the multi-leaf sliding doors are schema 150"
    out["multi-slide.kcad"] = container(ms)
    out["broken/multi-slide-in-schema-149.kcad"] = container(ms.replace(b"\x67version\x18\x96", b"\x67version\x18\x95"))
    out["broken/multi-slide-in-schema-148.kcad"] = container(ms.replace(b"\x67version\x18\x96", b"\x67version\x18\x94"))
    out["broken/multi-slide-in-schema-144.kcad"] = container(ms.replace(b"\x67version\x18\x96", b"\x67version\x18\x90"))

    def slide_bad(name, change):
        d = copy.deepcopy(ms_doc)
        change(d)
        out["broken/multi-slide-" + name + ".kcad"] = container(document(d))
    slide_bad("five-leaves", lambda d: d["entities"][2].update(leaves=5))
    slide_bad("tracks-on-two", lambda d: d["entities"][2].update(leaves=2, build={"tracks": 2}))
    slide_bad("four-tracks", lambda d: d["entities"][3]["build"].update(tracks=4))
    slide_bad("both-ways-three-tracks", lambda d: d["entities"][2]["build"].update(tracks=3))
    slide_bad("both-ways-two-leaves", lambda d: d["entities"][2].update(leaves=2))
    # Schema 153 (docs/adr/0807): an XOX door and window and two unequal sliding leaves; schema 152 refuses the XOX
    # (three sliding leaves did not part to both sides).
    sm_doc = load("slide-more.json")
    sm = document(sm_doc)
    assert sm.count(b"\x67version\x18\x99") == 1, "the XOX slide is schema 153"
    out["slide-more.kcad"] = container(sm)
    out["broken/slide-more-in-schema-152.kcad"] = container(sm.replace(b"\x67version\x18\x99", b"\x67version\x18\x98"))
    # Schema 154 (docs/adr/0808): two kitchens' and a bath's options, two proposals combining them, a view showing
    # one; schema 153 refuses them, a combination naming an option its set lacks and a set twice are bad values.
    oc = document(load("option-combos.json"))
    assert oc.count(b"\x67version\x18\x9a") == 1, "the combinations are schema 154"
    out["option-combos.kcad"] = container(oc)
    out["broken/option-combos-in-schema-153.kcad"] = container(oc.replace(b"\x67version\x18\x9a", b"\x67version\x18\x99"))

    def combo_bad(name, change):
        d = load("option-combos.json")
        change(d["settings"]["arch"]["optionCombos"][0])
        out["broken/option-combos-" + name + ".kcad"] = container(document(d))
    combo_bad("option-unknown", lambda c: c["choices"][0].update(option="z"))
    combo_bad("set-twice", lambda c: c["choices"].append(dict(c["choices"][0])))

    # Schema 148 (docs/adr/0785): three materials, a style's and a wall's core and insulation bound, a slab
    # bound; the schema before refuses them, as does schema 143, a material without a name, two of
    # one id, an id with capitals, a default category written.
    mt = document(load("materials.json"))
    assert mt.count(b"\x67version\x18\x94") == 1, "the materials are schema 148"
    out["materials.kcad"] = container(mt)
    out["broken/materials-in-schema-147.kcad"] = container(mt.replace(b"\x67version\x18\x94", b"\x67version\x18\x93"))
    out["broken/materials-in-schema-143.kcad"] = container(mt.replace(b"\x67version\x18\x94", b"\x67version\x18\x8f"))

    def material_bad(name, change):
        d = load("materials.json")
        change(d)
        out["broken/materials-" + name + ".kcad"] = container(document(d))
    material_bad("name-blank", lambda d: d["settings"]["arch"]["materials"][0].update(name=" "))
    material_bad("id-twice", lambda d: d["settings"]["arch"]["materials"][1].update(id="tugla"))
    material_bad("id-capitals", lambda d: d["entities"][1].update(materialId="Betonarme"))
    material_bad("default-category", lambda d: d["settings"]["arch"]["materials"][2].update(category="other"))
    # Schema 151 (docs/adr/0795): a units schedule with its fields, its filter's
    # buildings and kinds and its rows' units; the schemas before refuse it , as do its rows'
    # units on a spaces schedule, units not one a row, a phase filter on it.
    us = document(load("unit-schedules.json"))
    assert us.count(b"\x67version\x18\x97") == 1, "the units schedule is schema 151"
    out["unit-schedules.kcad"] = container(us)
    out["broken/unit-schedules-in-schema-150.kcad"] = container(us.replace(b"\x67version\x18\x97", b"\x67version\x18\x96"))
    out["broken/unit-schedules-in-schema-148.kcad"] = container(us.replace(b"\x67version\x18\x97", b"\x67version\x18\x94"))

    def units_bad(name, change):
        d = load("unit-schedules.json")
        change(d)
        out["broken/unit-schedules-" + name + ".kcad"] = container(document(d))
    units_bad("on-spaces", lambda d: d["entities"][3]["source"].update(
        of="spaces", columns=[{"field": "number"}], filter={"levels": ["zemin"]}))
    units_bad("units-short", lambda d: d["entities"][3]["source"]["units"].pop())
    units_bad("phase-filter", lambda d: d["entities"][3]["source"]["filter"].update(phases=["new"]))
    # Schema 123 (docs/adr/0722): slabs: a floor with a hole, a balcony with its railing's run, a terrace with a parapet
    # all round, left out of the totals, a curved two-part slab.
    sl = document(load("slabs.json"))
    assert sl.count(b"\x67version\x18\x7b") == 1
    out["slabs.kcad"] = container(sl)
    out["broken/slabs-in-schema-122.kcad"] = container(sl.replace(b"\x67version\x18\x7b", b"\x67version\x18\x7a"))
    def slab_bad(name, index, change):
        d = load("slabs.json")
        change(d["entities"][index])
        out["broken/slab-" + name + ".kcad"] = container(document(d))
    slab_bad("thin", 0, lambda e: e.update(thickness=0.0))
    slab_bad("default-role", 0, lambda e: e.update(role="floor"))
    slab_bad("zero-offset", 1, lambda e: e.update(offset=0.0))
    slab_bad("unknown-field", 0, lambda e: e.update(bogus=1.0))
    slab_bad("wide-edge", 1, lambda e: e["edge"].update(width=3.0))
    slab_bad("run-bulges", 1, lambda e: e["edge"]["runs"][0].update(bulges=[0.0]))
    slab_bad("blank-material", 0, lambda e: e.update(material=" "))
    slab_bad("two-point-ring", 3, lambda e: e["parts"][1]["outer"].update(pts=e["parts"][1]["outer"]["pts"][:2]))
    slab_bad("false-excluded", 1, lambda e: e.update(excluded=False))

    # Schema 112: independent project dictionaries; no existing room values change.
    choice = load("space-choices.json")
    out["space-choices.kcad"] = container(document(choice))
    for name in ["space-names-only", "space-choice-limits"]:
        out[name + ".kcad"] = container(document(load(name + ".json")))
    choice_payload = document(choice)
    assert choice_payload.count(b"\x67version\x18\x70") == 1
    out["broken/space-choices-in-schema-111.kcad"] = container(choice_payload.replace(b"\x67version\x18\x70", b"\x67version\x18\x6f"))
    def choice_bad(name, key, value):
        d = copy.deepcopy(choice)
        d["settings"]["arch"][key] = value
        out["broken/space-choice-" + name + ".kcad"] = container(document(d))
    for key in ["spaceNames", "spaceUsages"]:
        for suffix, value in [("duplicate",["A","A"]),("blank",[""]),("leading",[" A"]),
                              ("trailing",["A "]),("control",["A\nB"]),("long",["ç"*257]),
                              ("many",[f"N{i}"for i in range(257)]),("type",True),("value-type",[True]),("empty",[])]:
            choice_bad(key + "-" + suffix, key, value)
    for suffix, value in [("unknown-level",{"absent":"Z-"}),("blank",{"zemin":""}),
                          ("trailing",{"zemin":"Z- "}),("control",{"zemin":"Z\t"}),
                          ("long",{"zemin":"ç"*254}),("value-type",{"zemin":3}),
                          ("type",[]),("empty",{})]:
        choice_bad("prefix-" + suffix, "spaceNumberPrefixes", value)
    choice_bad("unknown-field", "spaceBogus", True)
    # Schema 111: a typed zero-thickness path role; old files never gain it.
    out["space-separators.kcad"] = container(document(load("space-separators.json")))
    sep_payload=document(load("space-separators.json"))
    assert sep_payload.count(b"\x67version\x18\x6f")==1
    out["broken/space-separator-in-schema-110.kcad"]=container(sep_payload.replace(b"\x67version\x18\x6f",b"\x67version\x18\x6e"))
    out["broken/space-separator-on-polygon.kcad"]=container(sep_payload.replace(text("polyline"),text("polygon"),1))
    def separator_bad(name,change):
        d=copy.deepcopy(load("space-separators.json"));change(d["entities"][1]);out["broken/space-separator-"+name+".kcad"]=container(document(d))
    separator_bad("unknown-role",lambda e:e.update(spaceSeparator={"bogus":True}))
    separator_bad("role-type",lambda e:e.update(spaceSeparator=[]))
    separator_bad("widths",lambda e:e.update(widths=[[.1,.1],[0.,0.]]))
    separator_bad("elevations",lambda e:e.update(zs=[0.,0.]))
    separator_bad("measures",lambda e:e.update(ms=[0.,1.]))
    separator_bad("one-point",lambda e:e.update(pts=e["pts"][:1]))
    separator_bad("coincident",lambda e:e.update(pts=[e["pts"][0],e["pts"][0]]))

    # Schema 110: explicit wall/column identities, independent writer and bad cases.
    source_payload=document(load("space-sources.json"))
    out["space-sources.kcad"]=container(source_payload)
    assert source_payload.count(b"\x67version\x18\x6e")==1
    out["broken/space-sources-in-schema-109.kcad"]=container(source_payload.replace(b"\x67version\x18\x6e",b"\x67version\x18\x6d"))
    def source_broken(change):
        d=copy.deepcopy(load("space-sources.json"));change(d["entities"][1]);return container(document(d))
    out["broken/space-sources-empty.kcad"]=source_broken(lambda e:e.update(sources=[]))
    out["broken/space-sources-duplicate.kcad"]=source_broken(lambda e:e.update(sources=e["sources"]*2))
    out["broken/space-sources-no-seed.kcad"]=source_broken(lambda e:e.pop("seed"))
    out["broken/space-sources-invalid-id.kcad"]=source_broken(lambda e:e.update(sources=["not-a-uuid"]))
    out["broken/space-sources-nil-id.kcad"]=source_broken(lambda e:e.update(sources=["00000000-0000-0000-0000-000000000000"]))
    # Schema 109: explicit unassigned source scope, independent byte fixtures.
    scope_payload=document(load("space-scope.json"))
    out["space-scope.kcad"]=container(scope_payload)
    assert scope_payload.count(b"\x67version\x18\x6d")==1
    out["broken/space-scope-in-schema-108.kcad"]=container(scope_payload.replace(b"\x67version\x18\x6d",b"\x67version\x18\x6c"))
    def scope_broken(change):
        d=copy.deepcopy(load("space-scope.json"));change(d["entities"][1]);return container(document(d))
    out["broken/space-scope-unknown.kcad"]=scope_broken(lambda e:e.update(scope="bad"))
    out["broken/space-scope-not-text.kcad"]=scope_broken(lambda e:e.update(scope=True))
    out["broken/space-scope-no-seed.kcad"]=scope_broken(lambda e:e.pop("seed"))
    out["broken/space-scope-with-level.kcad"]=scope_broken(lambda e:e["arch"].update(level="zemin"))
    assert scope_payload.count(text("scope")+text("unassigned"))==1
    out["broken/space-scope-default.kcad"]=container(scope_payload.replace(text("scope")+text("unassigned"),text("scope")+text("project")))
    # Schema 108 (ADR 0672): persistent column deduction. The writer and
    # expected sizes below are independent of the Rust/native implementation.
    out["space-columns.kcad"] = container(document(load("space-columns.json")))
    column_payload = document(load("space-columns.json"))
    assert column_payload.count(b"\x67version\x18\x6c") == 1
    out["broken/space-columns-in-schema-107.kcad"] = container(column_payload.replace(b"\x67version\x18\x6c",b"\x67version\x18\x6b"))
    def column_broken(change):
        d=copy.deepcopy(load("space-columns.json")); change(d["entities"][1]); return container(document(d))
    out["broken/space-columns-unknown.kcad"] = column_broken(lambda e:e.update(columns="bad"))
    out["broken/space-columns-no-seed.kcad"] = column_broken(lambda e:e.pop("seed"))
    out["broken/space-columns-not-text.kcad"] = column_broken(lambda e:e.update(columns=True))
    assert column_payload.count(text("columns")+text("net")) == 1
    out["broken/space-columns-default.kcad"] = container(column_payload.replace(text("columns")+text("net"),text("columns")+text("ignore"),1))
    out["broken/space-columns-break-unknown.kcad"] = column_broken(lambda e:e.update(broken="bad"))
    d=copy.deepcopy(load("space-columns.json"));d["entities"][1].pop("columns");d["entities"][1]["broken"]="noFreeArea"
    old_break=document(d)
    out["broken/space-columns-break-in-schema-107.kcad"] = container(old_break.replace(b"\x67version\x18\x6c",b"\x67version\x18\x6b"))
    # Layer types and Otomatik seçim (docs/adr/0622 §5): schema 102's; in schema 101 unknown fields; a group's type, a
    # type not known, Otomatik seçim not a boolean.
    out["layer-geometry.kcad"] = container(document(load("layer-geometry.json")))
    typed_payload = document(load("layer-geometry.json"))
    assert typed_payload.count(b"\x67version\x18\x66") == 1, "the layer types are schema 102"
    out["broken/layer-geometry-in-schema-101.kcad"] = container(typed_payload.replace(b"\x67version\x18\x66", b"\x67version\x18\x65"))

    def typed_broken(change):
        d = copy.deepcopy(load("layer-geometry.json"))
        change(d)
        return container(document(d))

    def group(d):
        return next(n for n in d["layers"] if n["type"] == "group")

    out["broken/layer-geometry-on-group.kcad"] = typed_broken(lambda d: group(d).update(geometry="area"))
    # A raster showing a GeoPackage tile table: schema 103's; in schema 102 an unknown field; on an
    # embedded raster, of three bands, from a negative column, with a field not known, with an empty table's name.
    out["raster-tiles.kcad"] = container(document(load("raster-tiles.json")))
    tiles_payload = document(load("raster-tiles.json"))
    assert tiles_payload.count(b"\x67version\x18\x67") == 1, "the tile tables are schema 103"
    out["broken/raster-tiles-in-schema-102.kcad"] = container(tiles_payload.replace(b"\x67version\x18\x67", b"\x67version\x18\x66"))

    def tiles_broken(change):
        d = copy.deepcopy(load("raster-tiles.json"))
        change(d)
        return container(document(d))

    def embedded(d):
        r = d["entities"][0]
        r.pop("file")
        r["asset"] = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d51a0"

    out["broken/raster-tiles-embedded.kcad"] = tiles_broken(embedded)
    out["broken/raster-tiles-bands.kcad"] = tiles_broken(lambda d: d["entities"][0].update(bands=3, style={"render": "rgb", "bands": [1, 2, 3]}))
    out["broken/raster-tiles-negative.kcad"] = tiles_broken(lambda d: d["entities"][1]["tiles"].update(x=-256))
    out["broken/raster-tiles-unknown-field.kcad"] = tiles_broken(lambda d: d["entities"][1]["tiles"].update(format="png"))
    out["broken/raster-tiles-empty-table.kcad"] = tiles_broken(lambda d: d["entities"][0]["tiles"].update(table=" "))
    # The kinds of docs/adr/0629 §2: schema 104's; in schema 103 a kind not known.
    out["field-kinds.kcad"] = container(document(load("field-kinds.json")))
    kinds_payload = document(load("field-kinds.json"))
    assert kinds_payload.count(b"\x67version\x18\x68") == 1, "the field kinds are schema 104"
    out["broken/field-kinds-in-schema-103.kcad"] = container(kinds_payload.replace(b"\x67version\x18\x68", b"\x67version\x18\x67"))
    # The writer writes only the kinds: one not known, of the same length, put in its bytes.
    assert kinds_payload.count(text("kind") + text("uuid")) == 1
    out["broken/field-kind-unknown.kcad"] = container(
        kinds_payload.replace(text("kind") + text("uuid"), text("kind") + text("guid"), 1))
    # The writer writes only the four types: a fifth one, of the same length, put in its bytes.
    assert typed_payload.count(text("geometry") + text("line")) == 1
    out["broken/layer-geometry-unknown.kcad"] = container(
        typed_payload.replace(text("geometry") + text("line"), text("geometry") + text("road"), 1))
    assert typed_payload.count(text("autoSelect") + b"\xf4") == 1
    out["broken/auto-select-not-boolean.kcad"] = container(
        typed_payload.replace(text("autoSelect") + b"\xf4", text("autoSelect") + b"\x00", 1))

    def recorded(d):
        return next(n for n in d["layers"] if "sourceCrs" in n)["sourceCrs"]

    def rec_time(d):
        return next(n for n in d["layers"] if n["id"] == "parsel")["time"]

    def sb_rows(b, f):
        raw = base64.b64decode(b["rows"])
        b["rows"] = base64.b64encode(f(raw)).decode()

    # The curtain walls (architecture data 3, docs/adr/8070 §7): a grid with its materials and one with its frame; the
    # same file as architecture data 2 has an unknown field; a frame wider than half a bay, a spacing below 0.3 m, a
    # blank material, an arc and components on a curtain wall refused.
    out["arch-curtain.kcad"] = container(document(load("arch-curtain.json")))
    curtain_payload = document(load("arch-curtain.json"))
    assert curtain_payload.count(b"\x64arch\x03") == 1, "the curtain walls are architecture data 3"
    out["broken/arch-curtain-in-arch-2.kcad"] = container(curtain_payload.replace(b"\x64arch\x03", b"\x64arch\x02"))

    def curtain_broken(change):
        d = copy.deepcopy(load("arch-curtain.json"))
        change(d)
        return container(document(d))

    out["broken/curtain-frame-wide.kcad"] = curtain_broken(lambda d: d["entities"][0]["curtain"].update(frame=0.8))
    out["broken/curtain-spacing-small.kcad"] = curtain_broken(lambda d: d["entities"][1]["curtain"].update(spacing=0.2))
    out["broken/curtain-panel-blank.kcad"] = curtain_broken(lambda d: d["entities"][0]["curtain"].update(panel=" "))
    out["broken/curtain-arc.kcad"] = curtain_broken(lambda d: d["entities"][0].update(bulges=[0.0, 0.4, 0.0]))
    out["broken/curtain-components.kcad"] = curtain_broken(
        lambda d: d["entities"][1].update(components=[{"name": "Tuğla", "material": "Tuğla", "detail": "standard"}]))
    out["arch-elements.kcad"] = container(document(load("arch-elements.json")))
    arch_payload = document(load("arch-elements.json"))
    assert arch_payload.count(b"\x67version\x18\x4f") == 1, "the grids are schema 79"
    out["broken/arch-elements-in-schema-78.kcad"] = container(arch_payload.replace(b"\x67version\x18\x4f", b"\x67version\x18\x4e"))

    def arch_broken(change):
        d = copy.deepcopy(load("arch-elements.json"))
        change(d)
        return container(document(d))

    out["broken/grid-name-blank.kcad"] = arch_broken(lambda d: d["entities"][0].update(name=" "))
    out["broken/grid-one-point.kcad"] = arch_broken(lambda d: d["entities"][0]["pts"].pop())
    out["broken/column-width-zero.kcad"] = arch_broken(lambda d: d["entities"][3].update(width=0.0))
    out["broken/column-default-shape.kcad"] = arch_broken(lambda d: d["entities"][3].update(shape="rect"))
    out["broken/stair-no-risers.kcad"] = arch_broken(lambda d: d["entities"][4].update(risers=0))
    out["broken/stair-cut-past.kcad"] = arch_broken(lambda d: d["entities"][4].update(cut=19))
    out["broken/ramp-five-points.kcad"] = arch_broken(lambda d: d["entities"][5]["pts"].extend([{"x": 41.0, "y": 0.0}, {"x": 42.0, "y": 1.0}, {"x": 43.0, "y": 1.0}]))
    # The spaces (docs/adr/0342 §1): schema 78's; in schema 77 an unknown kind; a default method written, two vertices,
    # a height of 0, a blank name and the project's space method in schema 77 refused.
    out["spaces.kcad"] = container(document(load("spaces.json")))
    spaces_payload = document(load("spaces.json"))
    assert spaces_payload.count(b"\x67version\x18\x4e") == 1, "the spaces are schema 78"
    out["broken/spaces-in-schema-77.kcad"] = container(spaces_payload.replace(b"\x67version\x18\x4e", b"\x67version\x18\x4d"))

    def spaces_broken(change):
        d = copy.deepcopy(load("spaces.json"))
        change(d)
        return container(document(d))

    out["broken/space-two-vertices.kcad"] = spaces_broken(lambda d: d["entities"][1]["parts"][0]["outer"].update(pts=d["entities"][1]["parts"][0]["outer"]["pts"][:2]))
    out["broken/space-height-zero.kcad"] = spaces_broken(lambda d: d["entities"][1].update(height=0.0))
    out["broken/space-name-blank.kcad"] = spaces_broken(lambda d: d["entities"][1].update(name=" "))
    out["broken/space-unknown-method.kcad"] = spaces_broken(lambda d: d["entities"][2].update(method="outer"))
    method_77 = copy.deepcopy(load("openings.json"))
    method_77["settings"]["arch"] = {"spaceMethod": "gross"}
    out["broken/space-method-in-schema-77.kcad"] = container(document(method_77).replace(b"\x67version\x18\x4e", b"\x67version\x18\x4d"))
    # The openings (docs/adr/0341 §1): schema 77's; in schema 76 an unknown kind; a default written, a width of 0, three
    # leaves, a head under the sill, a blank number and three jambs refused.
    out["openings.kcad"] = container(document(load("openings.json")))
    openings_payload = document(load("openings.json"))
    assert openings_payload.count(b"\x67version\x18\x4d") == 1, "the openings are schema 77"
    out["broken/openings-in-schema-76.kcad"] = container(openings_payload.replace(b"\x67version\x18\x4d", b"\x67version\x18\x4c"))

    def openings_broken(change):
        d = copy.deepcopy(load("openings.json"))
        change(d)
        return container(document(d))

    out["broken/opening-width-zero.kcad"] = openings_broken(lambda d: d["entities"][1].update(width=0.0))
    out["broken/opening-leaves-three.kcad"] = openings_broken(lambda d: d["entities"][1].update(leaves=3))
    out["broken/opening-head-under-sill.kcad"] = openings_broken(lambda d: d["entities"][2].update(head=0.5))
    out["broken/opening-number-blank.kcad"] = openings_broken(lambda d: d["entities"][1].update(number=" "))
    out["broken/opening-three-jambs.kcad"] = openings_broken(lambda d: d["entities"][1]["place"].pop())

    # A layer field's stable id, unit, left-out ends, several values, days and times, and a value's description and
    # retirement are schema 72's: each alone is an unknown field or kind in schema 71; an id twice, several values on a
    # number and a unit on a text are refused.
    ruled = load("field-keys.json")
    out["field-keys.kcad"] = container(document(ruled))

    def ruled_alone(field):
        d = copy.deepcopy(ruled)
        d["layers"][0]["fields"] = [field]
        d["entities"], d["uids"] = [], []
        payload = document(d)
        assert payload.count(b"\x67version\x18\x48") == 1, f"{field} is schema 72"
        return container(payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))

    listed = {"name": "Durum", "kind": "text"}
    out["broken/field-id-in-schema-71.kcad"] = ruled_alone({"id": "durum", "name": "Durum", "kind": "text"})
    out["broken/field-datetime-in-schema-71.kcad"] = ruled_alone({"name": "Tespit", "kind": "datetime"})
    out["broken/field-unit-in-schema-71.kcad"] = ruled_alone({"name": "Alan", "kind": "decimal", "unit": "m²"})
    out["broken/value-retired-in-schema-71.kcad"] = ruled_alone(
        {**listed, "values": [{"code": "eski", "label": "Eski", "retired": True}]})
    out["broken/value-description-in-schema-71.kcad"] = ruled_alone(
        {**listed, "values": [{"code": "iyi", "label": "İyi", "description": "Kusursuz."}]})

    def ruled_broken(change):
        d = copy.deepcopy(ruled)
        change(d["layers"][0]["fields"])
        return container(document(d))

    out["broken/field-id-twice.kcad"] = ruled_broken(lambda fs: fs[1].update(id="durum"))
    out["broken/field-multiple-number.kcad"] = ruled_broken(lambda fs: fs[1].update(multiple=True))
    out["broken/field-unit-on-text.kcad"] = ruled_broken(lambda fs: fs[0].update(unit="m"))
    # A range's left-out upper end alone picks schema 72 (docs/adr/0265 §2): in schema 71 it is an unknown field.
    alone = document(load("field-max-exclusive.json"))
    assert alone.count(b"\x67version\x18\x48") == 1, "a range's left-out end is schema 72"
    out["field-max-exclusive.kcad"] = container(alone)
    out["broken/field-max-exclusive-in-schema-71.kcad"] = container(
        alone.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    out["block-cards.kcad"] = container(document(load("block-cards.json")))
    payload = document(load("block-cards.json"))
    assert payload.count(b"\x67version\x18\x3a") == 1
    out["broken/block-cards-in-schema-57.kcad"] = container(payload.replace(b"\x67version\x18\x3a", b"\x67version\x18\x39"))
    out["block-extras.kcad"] = container(document(load("block-extras.json")))
    payload = document(load("block-extras.json"))
    assert payload.count(b"\x67version\x18\x39") == 1
    out["broken/block-extras-in-schema-56.kcad"] = container(payload.replace(b"\x67version\x18\x39", b"\x67version\x18\x38"))
    out["patterns.kcad"] = container(document(load("patterns.json")))
    payload = document(load("patterns.json"))
    assert payload.count(b"\x67version\x18\x38") == 1
    out["broken/patterns-in-schema-55.kcad"] = container(payload.replace(b"\x67version\x18\x38", b"\x67version\x18\x37"))
    out["frozen.kcad"] = container(document(load("frozen.json")))
    payload = document(load("frozen.json"))
    assert payload.count(b"\x67version\x18\x37") == 1
    out["broken/frozen-in-schema-54.kcad"] = container(payload.replace(b"\x67version\x18\x37", b"\x67version\x18\x36"))
    # A newer writer that used no newer feature: 2.0 readers read it.
    out["readable-minor.kcad"] = container(document(minimal), minor=7, min_reader=0)
    for name, data in broken(minimal, out["minimal.kcad"]).items():
        out[f"broken/{name}"] = data
    return out


def bits(v):
    """A value compared bit for bit: floats by their binary64 bytes, so -0.0 ≠ 0.0."""
    if type(v) is float:
        return ("f", struct.pack(">d", v))
    if type(v) is list:
        return [bits(x) for x in v]
    if type(v) is dict:
        return {k: bits(x) for k, x in v.items()}
    return v


def extensions_of(content):
    """The required extensions a drawing's header names (spec §3.6.1): `kentos.pens` when it names a pen (ADR 9369),
    `kentos.symbol-places` when a point has its own symbol size (ADR 9377), `kentos.symbol-of` when a drawing's point
    reads another object (ADR 9378), `kentos.hatch-backgrounds` when a hatch has a background (ADR 9382),
    `kentos.working-elevation` when the project names its working elevation (ADR 9407 §4), `kentos.xyz` when an object
    of the drawing or a block has a plane's Z or a curve's Zs (ADR 9407 decision 18)."""
    objects = list(content["entities"]) + [e for b in content.get("blocks", []) for e in b.get("entities", [])]
    # The file's own fields: a curve's Zs beside its points.
    flat = [xyz_wire.unwire(e) for e in objects]
    return ((("kentos.pens",) if content["settings"].get("pens") else ())
            + (("kentos.symbol-places",) if any("symbolPlace" in e for e in objects) else ())
            + (("kentos.symbol-of",) if any("symbolOf" in e for e in content["entities"]) else ())
            + (("kentos.hatch-backgrounds",) if any("background" in e for e in objects) else ())
            + (("kentos.hatch-tiles",) if any(e["kind"] == "hatch" and "tile" in e["pattern"] for e in objects)
               or any("tile" in d for d in content["settings"].get("hatchPatterns", [])) else ())
            + (("kentos.hatch-pattern-categories",)
               if any("category" in d for d in content["settings"].get("hatchPatterns", [])) else ())
            + (("kentos.annotative-inserts",) if any(e["kind"] == "insert" and "annotative" in e for e in objects)
               else ())
            + (("kentos.working-elevation",) if "workingElevation" in content["settings"] else ())
            + (("kentos.xyz",) if any((e["kind"] in PLANE_Z_KINDS and "z" in e)
                                      or any(zs in e for _, zs in CURVE_ZS.get(e["kind"], ())) for e in flat) else ()))


def normalized(content):
    """A drawing given by hand, with its typed float fields made floats (as the contract reads them)."""
    return kcad.read(container(document(content), extensions=extensions_of(content)))[1]


def check(files):
    problems = []
    for rel, data in files.items():
        path = DIR / rel
        if not path.exists() or path.read_bytes() != data:
            problems.append(f"{rel}: diskteki dosya yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)")
    expected = json.loads((DIR / "expected.json").read_text("utf-8"))
    for case in expected["files"]:
        name = case["file"]
        data = (DIR / name).read_bytes()
        got = kcad.sniff(data)
        if got != case["sniff"]:
            problems.append(f"{name}: koklama {got}, beklenen {case['sniff']}")
        try:
            _, doc = kcad.read(data)
        except kcad.KcadError as e:
            if case.get("error") != e.code:
                problems.append(f"{name}: {e.code} ({e.message}), beklenen {case.get('error') or 'geçerli'}")
            continue
        if "error" in case:
            problems.append(f"{name}: okundu, beklenen hata {case['error']}")
            continue
        if "content" in case:
            want = normalized(load(case["content"]))
            if bits(doc) != bits(want):
                problems.append(f"{name}: okunan çizim {case['content']} ile bit bit aynı değil")
        elif len(doc["entities"]) != case["entities"]:
            problems.append(f"{name}: {len(doc['entities'])} nesne, beklenen {case['entities']}")
        # A 2.0 writer writes the same drawing to the same bytes; `rewrite: false` marks a file another writer version wrote.
        if case.get("rewrite", True) and container(document(doc), extensions=extensions_of(doc)) != data:
            problems.append(f"{name}: yeniden yazınca aynı baytlar çıkmıyor")
    listed = {c["file"] for c in expected["files"]}
    for rel in files:
        if rel.endswith(".kcad") and rel not in listed:
            problems.append(f"{rel}: expected.json'da yok")
    return problems


def main():
    files = build()
    if "--check" in sys.argv[1:]:
        problems = check(files)
        for p in problems:
            print(p, file=sys.stderr)
        if problems:
            return 1
        print(f"KCAD v2 fixture'ları tutarlı: {len(files)} dosya, expected.json'daki her dosya okuyucuyla aynı sonucu veriyor.")
        return 0
    for rel, data in files.items():
        path = DIR / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    print(f"{len(files)} dosya yazıldı: {DIR.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
