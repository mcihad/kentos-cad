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
                # Schema 135 (docs/adr/0801): what a CAD project is drawn for.
                "cadWork": (enum(("architecture", "map", "road")), False),
                # Schema 162 (plan/road.md Y2.2): a road project's terrain surfaces' definitions, as their JSON.
                "road": (opaque, False),
                "drawingFont": (enum(DRAWING_FONTS), False),
                # Schema 50 (docs/adr/0262 §1): inches and feet too, written only in schema 50.
                "drawingUnit": (enum(("mm", "cm", "m", "in", "ft")), False),
                "secondSrid": (uint, False),
                # Schema 98 (docs/adr/0583 §3): the map's system.
                "mapSrid": (uint, False),
                # Schema 102 (docs/adr/0622 §5): Otomatik seçim, written only when the project chose.
                "autoSelect": (boolean, False),
                # GIS data 3 (docs/adr/9104 §2): the data layers' edit grouping, written only when the project chose.
                "editGrouping": (text, False),
                "customCrs": (crs_definition, False),
                "secondCustomCrs": (crs_definition, False),
                "datumTransforms": (datum_transforms, False),
                "survey": (survey, False),
                "layerStates": (layer_states, False),
                "textStyles": (text_styles, False),
                "dimensionStyles": (dimension_styles, False),
                # Schema 67 (docs/adr/0326 §4): the leader styles, as their JSON.
                "leaderStyles": (opaque, False),
                "topology": (topology, False),
                "annotation": (annotation, False),
                # Schema 32 (docs/adr/0208 §2): the project's connections to map services, without their secrets.
                "connections": (connections, False),
                # Schema 33 (docs/adr/0209 §2): the project's networks.
                "networks": (networks, False),
                # Schema 37 (docs/adr/0214 §2.3): the project's variables.
                "variables": (variables, False),
                # Schema 42 (docs/adr/0229 §2): the project's address data.
                "addressLocators": (address_locators, False),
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
                # Schema 72 (docs/adr/0401 §3): the project's forms, as their JSON.
                "forms": (opaque, False),
                # Schema 74 (docs/adr/0503): the layers bound to their sources, as their JSON.
                "sources": (opaque, False),
                # Schema 91 (docs/adr/0538 §1): the bound layers' bases, as their JSON.
                "sourceBases": (opaque, False),
                # Schema 75 (docs/adr/0339 §2, §3): the wall styles and the architectural settings, as their JSON.
                "wallStyles": (opaque, False),
                "arch": (opaque, False),
                # Schema 72 (docs/adr/0405 §1): the project's relations, as their JSON.
                "relations": (opaque, False),
                # Schema 89 (docs/adr/0527): the project's join views, as their JSON.
                "joinViews": (opaque, False),
                # Schema 97 (docs/adr/0569): the project's links of event layers to their routes, as their JSON.
                "linearEvents": (opaque, False),
                # Schema 131 (docs/adr/0735): the profiles and mappings the project carries, as their JSON.
                "profileFiles": (opaque, False),
                "standardDocs": (opaque, False),
                # Schema 183 (docs/adr/1100 §3): the approved sheet template revisions, as their JSON.
                "approvedSheetTemplates": (opaque, False),
                # Schema 190 (docs/adr/1129): the accepted standards findings, as their JSON.
                "standardExceptions": (opaque, False),
                # Schema 185 (docs/adr/1126 §2): the table styles, as their JSON.
                "tableStyles": (opaque, False),
                # Schema 180 (docs/adr/1000 §2): the review notes, as their JSON.
                "reviewNotes": (opaque, False),
                # Schema 188 (docs/adr/1200 §2): a map project's work structure, as its JSON.
                "mapWork": (opaque, False),
                # Schema 194 (docs/adr/1340 §5): a map project's GNSS archive, as its JSON.
                "mapSurvey": (opaque, False),
                # Schema 216 (docs/adr/4220): the parcel register, as its JSON.
                "parcelRegister": (opaque, False),
                # Schema 250 (docs/adr/5040): a zoning plan's kept symbol choices and plan change drafts, as their JSON.
                "zoningPlan": (opaque, False),
                # Schema 252 (docs/adr/5200): the adjustments the project keeps, as their JSON.
                "surveyAdjustments": (opaque, False),
                # Schema 253 (docs/adr/5220): the monitoring reviews the project keeps, as their JSON.
                "monitoringReviews": (opaque, False),
                # Schema 255 (usage review UR-003): the layer each annotation tool draws on, as their JSON.
                "toolLayers": (opaque, False),
                # The extension `kentos.pens` (ADR 9369): the project's named pens, as their JSON; the header names it.
                "pens": (opaque, False),
                # The extension `kentos.working-elevation` (ADR 9407 §4): the project's working elevation; the header
                # names it.
                "workingElevation": (finite, False),
                # Schema 101 (docs/adr/0598 §1): what the split and merged objects came from, as their JSON.
                "lineage": (opaque, False),
                # Schema 72 (docs/adr/0430): the project's value lists, as their JSON.
                "domains": (opaque, False),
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


# A point cloud's formats and looks (schema 31, docs/adr/0207 §5): pixels and round points are the fields' absence.
CLOUD_FORMATS = ("las", "laz", "copc", "xyz")
CLOUD_RENDERS = ("rgb", "classification", "elevation", "intensity", "returns", "single")


def cloud_source(f):
    """A point cloud's file (schema 31, docs/adr/0207 §3): its one source, format, points and bounds."""
    table = {
        "asset": (text, False),
        "file": (text, False),
        "url": (text, False),
        "format": (enum(CLOUD_FORMATS), True),
        "count": (uint, True),
        "bounds": (floats, True),
        # Schema 251 (docs/adr/5100): the file's place in the drawing, 16 numbers row by row.
        "pose": (floats, False),
    }
    return cmap(fields(f, table, "nokta bulutunun dosyası"))


def cloud_style(st):
    """A point cloud's look (schema 31, docs/adr/0207 §5): `render` and `size`, the rest only when not their default."""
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
    """The contract's point cloud rule, as far as an example needs it held (docs/adr/0207 §3)."""
    assert 1 <= len(e["sources"]) <= 4096, "nokta bulutunun dosyaları"
    assert all(sum(k in f for k in ("asset", "file", "url")) == 1 for f in e["sources"]), "her dosyanın tek kaynağı olmalı"
    assert sum(f["count"] for f in e["sources"]) == e["count"], "nokta sayısı dosyalarınkinin toplamı"
    st = e["style"]
    assert 0.5 <= st["size"] <= 32.0, "noktanın boyu"
    assert st["render"] not in ("elevation", "intensity") or ("min" in st and "max" in st and st["min"] < st["max"]), "rampanın aralığı"
    assert 0.1 <= e.get("opacity", 1.0) <= 1.0, "donukluk 0,1 ile 1 arasında"


TOPOLOGY_KINDS = {
    "mustNotOverlap": (False, None),
    "mustNotHaveGaps": (False, None),
    "mustNotHaveSlivers": (False, "length"),
    "mustNotHaveDuplicates": (False, None),
    "mustNotHaveDangles": (False, None),
    "mustNotHaveShortEdges": (False, "length"),
    "mustNotHaveSmallAngles": (False, "angle"),
    "mustBeValid": (False, None),
    "mustNotHaveMissingVertices": (False, None),
    "mustNotOverlapWith": (True, None),
    "mustBeCoveredBy": (True, None),
    "boundaryMustBeCoveredBy": (True, None),
    "mustBeOnEndOf": (True, None),
}


def topology(t):
    """The project's topology settings (schema 27, spec §6.4.5, docs/adr/0202 §7): a tolerance within [1e-6, 1] m; rules
    with an id neither empty nor twice, a known kind, a layer, another layer only between two layers (neither empty nor
    the rule's own), a value only for a kind that takes one (above zero, an angle below a right angle); exceptions of a
    rule there is, with objects (16-byte ids) and a place; not all empty."""
    assert t.get("rules") or t.get("exceptions") or "tolerance" in t, "boş topoloji ayarı yazılmaz"
    assert "tolerance" not in t or 1e-6 <= t["tolerance"] <= 1, t
    ids = set()
    rules = []
    for r in t.get("rules", []):
        between, value = TOPOLOGY_KINDS[r["kind"]]
        assert r["id"] and r["id"] not in ids and r["layer"], r
        ids.add(r["id"])
        assert ("other" in r) == between and (not between or (r["other"] and r["other"] != r["layer"])), r
        assert "value" not in r or (value is not None and r["value"] > 0 and (value != "angle" or r["value"] < math.pi / 2)), r
        rules.append(cmap(fields(r, {"id": (text, True), "kind": (enum(tuple(TOPOLOGY_KINDS)), True), "layer": (text, True),
                                     "other": (text, False), "value": (finite, False)}, "topologyRule")))
    exceptions = []
    for x in t.get("exceptions", []):
        assert x["rule"] in ids and x["objects"], x
        assert set(x) <= {"at", "rule", "objects", "digest", "decision", "reason", "ruleDigest", "scope"}, x
        # Schema 99 (docs/adr/0589 §3): the objects' geometry when marked, 16 lowercase hexadecimal digits.
        hex16 = lambda d: len(d) == 16 and all(c in "0123456789abcdef" for c in d)  # noqa: E731
        assert "digest" not in x or hex16(x["digest"]), x
        # Schema 190 (docs/adr/1260 §1): what was decided, why, the rule's version, what it covers.
        assert "ruleDigest" not in x or hex16(x["ruleDigest"]), x
        assert "reason" not in x or (x["reason"].strip() and len(x["reason"]) <= 500), x
        assert x.get("decision", "exception") in ("exception", "error") and x.get("scope", "finding") in ("finding", "objects"), x
        exc = {"at": point(x["at"]), "rule": text(x["rule"]), "objects": array([blob(uid_bytes(u)) for u in x["objects"]])}
        for k in ("digest", "decision", "reason", "ruleDigest", "scope"):
            if k in x:
                exc[k] = text(x[k])
        exceptions.append(cmap(exc))
    out = {}
    if rules:
        out["rules"] = array(rules)
    if "tolerance" in t:
        out["tolerance"] = finite(t["tolerance"])
    if exceptions:
        out["exceptions"] = array(exceptions)
    if "profile" in t:
        # Schema 190 (docs/adr/1260 §2): a name, an edition, the storage precision within [1e-9, 0.5] m (the tolerance at
        # least twice it) and an acceptance threshold not below it.
        p = t["profile"]
        assert set(p) <= {"name", "edition", "precision", "acceptance"}, p
        assert p["name"].strip() and len(p["name"]) <= 200, p
        assert "edition" not in p or (p["edition"].strip() and len(p["edition"]) <= 50), p
        assert 1e-9 <= p["precision"] <= 0.5 and t.get("tolerance", 0.001) >= 2 * p["precision"], p
        assert p["acceptance"] >= p["precision"], p
        prof = {"name": text(p["name"]), "precision": finite(p["precision"]), "acceptance": finite(p["acceptance"])}
        if "edition" in p:
            prof["edition"] = text(p["edition"])
        out["profile"] = cmap(prof)
    assert set(t) <= {"rules", "tolerance", "exceptions", "profile"}, t
    return cmap(out)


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


def survey(s):
    """The project's survey settings (docs/adr/0169 §3): at least one, k within [−1, 1], tolerances above zero; the
    ground height within [−500, 9000] m and the reduction to the grid only with one (schema 16, docs/adr/0171)."""
    assert s, "ölçme ayarları boş olamaz"
    assert "refraction" not in s or -1.0 <= s["refraction"] <= 1.0, "k −1 ile 1 arasında olmalı"
    assert all(s[k] > 0.0 for k in ("faceHz", "index", "faceSlope", "twoWay", "traverseAngle", "traverseCoord") if k in s), "tolerans sıfırdan büyük olmalı"
    assert "groundHeight" not in s or -500.0 <= s["groundHeight"] <= 9000.0, "ortalama yükseklik −500 ile 9000 m arasında olmalı"
    assert s.get("reduceToGrid") is not True or "groundHeight" in s, "projeksiyona indirme yükseklik ister"
    assert all(s[k] > 0.0 for k in ("sigmaDirection", "sigmaDistance", "sigmaZenith", "sigmaLevelling") if k in s), "önsel doğruluk sıfırdan büyük olmalı"
    assert all(s[k] >= 0.0 for k in ("sigmaPpm", "sigmaCentering") if k in s), "ppm ve merkezleme sıfırdan küçük olamaz"
    return cmap(fields(s, {"index": (f64, False), "faceHz": (f64, False), "faceSlope": (f64, False), "refraction": (f64, False),
                           "twoWay": (f64, False), "traverseAngle": (f64, False), "traverseCoord": (f64, False),
                           "groundHeight": (f64, False), "reduceToGrid": (boolean, False),
                           **{k: (f64, False) for k in SIGMA_KEYS}}, "survey"))


# The survey settings' a priori standard deviations (schema 28, docs/adr/0203 §1).
SIGMA_KEYS = ("sigmaDirection", "sigmaDistance", "sigmaPpm", "sigmaCentering", "sigmaZenith", "sigmaLevelling")


# The label engine's fields of a label style (schema 36, docs/adr/0212 §2), each with its encoder.
LABEL_ENGINE = {
    "text": (text, False),
    "color": (text, False),
    "italic": (lambda b: boolean(b), False),
    "align": (enum(("left", "center", "right")), False),
    "point": (enum(("around", "center")), False),
    "line": (enum(("parallel", "curved", "horizontal", "contour")), False),
    "area": (enum(("horizontal", "free", "perimeter", "boundary", "parcel", "corner")), False),
    "position": (enum(("on", "above", "below", "sides")), False),
    "distance": (f64, False),
    "repeat": (f64, False),
    "maxAngle": (f64, False),
    "curved": (lambda b: boolean(b), False),
    "mergeLines": (lambda b: boolean(b), False),
    "inside": (lambda b: boolean(b), False),
    "outside": (lambda b: boolean(b), False),
    "halo": (lambda h: cmap(fields(h, {"width": (f64, True), "color": (text, False)}, "halo")), False),
    "background": (lambda b: cmap(fields(b, {"shape": (enum(("rect", "round", "ellipse")), True), "fill": (text, False),
                                               "stroke": (text, False), "padding": (f64, False)}, "background")), False),
    "shadow": (lambda h: cmap(fields(h, {"dx": (f64, True), "dy": (f64, True), "color": (text, False), "opacity": (f64, False)}, "shadow")), False),
    "callout": (lambda c: cmap(fields(c, {"kind": (enum(("straight", "manhattan")), True), "color": (text, False), "width": (f64, False),
                                            "minLength": (f64, False)}, "callout")), False),
    "stack": (lambda k: cmap(fields(k, {"mode": (enum(("ifNeeded", "always")), True), "chars": (uint, True), "at": (text, False)}, "stack")), False),
    "abbreviate": (lambda a: cmap(fields(a, {"always": (lambda b: boolean(b), False), "words": (
        lambda ws: array([cmap(fields(w, {"word": (text, True), "short": (text, True)}, "word")) for w in ws]), True)}, "abbreviate")), False),
    "shrink": (f64, False),
    "priority": (uint, False),
    "overlap": (enum(("never", "ifNeeded", "always")), False),
    "duplicates": (f64, False),
}


def label_style(s):
    """A label style: its first fields every schema writes; the label engine's (schema 36, docs/adr/0212 §2)."""
    return cmap(
        fields(
            s,
            {
                "placement": (enum(("center", "corner", "beside", "along")), True),
                "size": (f64, True),
                "grow": (f64, False),
                "maxSize": (f64, False),
                "weight": (uint, False),
                "template": (text, False),
                "minFeaturePx": (f64, False),
                "minScale": (f64, False),
                "maxScale": (f64, False),
                "ink": (enum(("fg", "fg-dim", "label")), False),
                **LABEL_ENGINE,
            },
            "label",
        )
    )


def layer_labels(l):
    """A layer style's labelling (schema 36, docs/adr/0212 §2): its mode, its rules' classes (an empty list not
    written) and its objects as obstacles."""
    assert l.get("classes", [None]), "boş sınıf listesi yazılmaz"
    cls = lambda c: cmap(fields(c, {"name": (text, True), "when": (text, False), "style": (label_style, True)}, "class"))
    return cmap(fields(l, {"mode": (enum(("single", "rules", "off")), True), "classes": (lambda cs: array([cls(c) for c in cs]), False),
                           "obstacle": (lambda o: cmap(fields(o, {"weight": (uint, True), "kind": (enum(("interior", "boundary")), False)}, "obstacle")), False)},
                       "labels"))


def label_pins(ps):
    """An object's labels pinned by hand (schema 36, docs/adr/0212 §2): an empty list not written, hidden only true."""
    assert ps, "boş iğne listesi yazılmaz"
    assert all(p.get("hidden", True) is True for p in ps), "hidden yalnız true yazılır"
    return array([cmap(fields(p, {"class": (text, False), "at": (point, False), "rotation": (f64, False), "hidden": (lambda b: boolean(b), False)}, "pin"))
                  for p in ps])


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


def layer_actions(xs):
    """A layer's actions (schema 40, docs/adr/0225 §4): an empty list not written; each its name and target."""
    assert xs, "boş eylem listesi yazılmaz"
    assert len({a["name"].lower() for a in xs}) == len(xs), "aynı adlı iki eylem"
    return array([cmap(fields(a, {"name": (text, True), "target": (text, True)}, "action")) for a in xs])


def info_card(c):
    """A layer's information card (schema 40, docs/adr/0225 §5): its title, fields and text when given, its switches only
    when off."""
    assert c.get("fields", [None]), "boş alan listesi yazılmaz"
    assert c.get("attachments", False) is False and c.get("actions", False) is False, "kartın düğmeleri yalnız kapalıyken yazılır"
    return cmap(fields(c, {"title": (text, False), "fields": (lambda fs: array([text(f) for f in fs]), False), "text": (text, False),
                           "attachments": (boolean, False), "actions": (boolean, False)}, "card"))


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
                "label": (label_style, False),
                # Schema 36 (docs/adr/0212 §2): the layer's labelling.
                "labels": (layer_labels, False),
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
# docs/adr/0629 §2: schema 104's field kinds.
WIDE_KINDS = ("bigint", "instant", "uuid", "json", "binary")


def field_column(c):
    """A layer field's bound column (schema 133, docs/adr/0753): `made`, `refers` or both; never empty."""
    assert c, "column boş yazılmaz"
    refers = {"table": (text, True), "column": (text, True), "label": (text, False)}
    table = {
        "made": (text, False),
        # Schema 134 (docs/adr/0755 §4): the CHECK its list comes from.
        "check": (text, False),
        "refers": (lambda r: cmap(fields(r, refers, "column.refers")), False),
    }
    return cmap(fields(c, table, "column"))


def layer_field(f):
    """A layer's field (schema 26, docs/adr/0199 §1): its name and kind, then what it has; `required` only when true."""
    assert f.get("required", True) is True, f"alan {f.get('name')}: required yalnız true yazılır"
    # Schema 72 (docs/adr/0418): a retired value.
    # Schema 72 (docs/adr/0438 §5): a value's description and days.
    choice = lambda c: cmap(fields(c, {"code": (text, True), "label": (text, True), "retired": (boolean, False),
                                       "description": (text, False), "from": (text, False), "until": (text, False)},
                                   "değer"))
    table = {
        # Schema 72 (docs/adr/0401 §2): the field's stable id, when it has one.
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
        # Schema 72 (docs/adr/0408 §1): several codes of the list.
        "multiple": (boolean, False),
        # Schema 72 (docs/adr/0419): the split and merge policies.
        "split": (enum(("copy", "clear", "default", "ratio")), False),
        "merge": (enum(("first", "clear", "sum", "min", "max")), False),
        # Schema 72 (docs/adr/0430): the value list it links.
        "domain": (text, False),
        # Schema 72 (docs/adr/0438 §3, §4): unique, the range's left-out ends and the unit; flags only when true.
        "unique": (boolean, False),
        "minExclusive": (boolean, False),
        "maxExclusive": (boolean, False),
        "unit": (text, False),
        # Schema 107 (docs/adr/0638 §5): its values do not leave the drawing; only `true` is written.
        "withheld": (boolean, False),
        # Schema 133 (docs/adr/0753): the bound table's column, what the table makes and what it refers to.
        "column": (field_column, False),
    }
    for flag in ("unique", "minExclusive", "maxExclusive"):
        assert f.get(flag, True) is True, f"alan {f.get('name')}: {flag} yalnız true yazılır"
    return cmap(fields(f, table, f"alan {f.get('name')}"))


# Schema 32 (docs/adr/0208 §2): a layer's map service, where its objects came from, and the project's connections.
SERVICE_KINDS = ("xyz", "wms", "wmts", "ogcTiles", "arcgis", "google", "vector")
FEED_KINDS = ("wfs", "ogcFeatures", "arcgis", "geojson")
AUTH_KINDS = ("none", "query", "header", "basic", "bearer", "arcgis", "oauth2", "google")


def only_true(b):
    """A flag of schema 32: written only when true."""
    assert b is True, "bayrak yalnız true iken yazılır"
    return b"\xf5"


def nonempty(encode):
    """A list of schema 32: written only when it is not empty."""

    def enc(list_):
        assert list_, "boş liste yazılmaz"
        return array([encode(x) for x in list_])

    return enc


def tile_matrix(m):
    return cmap(fields(m, {"id": (text, True), "x0": (f64, True), "y0": (f64, True), "resolution": (f64, True),
                           "tileWidth": (uint, True), "tileHeight": (uint, True), "matrixWidth": (uint, True),
                           "matrixHeight": (uint, True)}, f"matris {m.get('id')}"))


def tile_grid(g):
    return cmap(fields(g, {"srid": (uint, True), "matrices": (nonempty(tile_matrix), True)}, "karo ızgarası"))


def service(s):
    """A layer's map service (schema 32, docs/adr/0208 §2): its kind and address, then what it has; a Google layer has
    no address of its own (its tiles' address comes from its session) and its key is a connection's."""
    assert (s["url"] == "") == (s["kind"] == "google"), f"servis {s['kind']}: adres"
    assert s["kind"] != "google" or "connection" in s, "Google katmanının bağlantısı olmalı"
    param = lambda p: cmap(fields(p, {"name": (text, True), "value": (text, True)}, "parametre"))
    table = {
        "kind": (enum(SERVICE_KINDS), True),
        "url": (text, True),
        "layers": (nonempty(text), False),
        "style": (text, False),
        "format": (text, False),
        "srid": (uint, False),
        "grid": (tile_grid, False),
        "matrixSet": (text, False),
        "template": (text, False),
        "tileSize": (uint, False),
        "minZoom": (uint, False),
        "maxZoom": (uint, False),
        "subdomains": (nonempty(text), False),
        "yFlip": (only_true, False),
        "transparent": (only_true, False),
        "version": (text, False),
        "params": (nonempty(param), False),
        "dynamic": (only_true, False),
        "attribution": (text, False),
        "opacity": (f64, False),
        "connection": (text, False),
        "preset": (text, False),
        # The service's extent in WGS 84 degrees: west, south, east, north.
        "bbox": (floats, False),
    }
    if "bbox" in s:
        w, so, e, n = s["bbox"]
        assert -180 <= w <= e <= 180 and -90 <= so <= n <= 90, "servisin kapsamı WGS 84 derecesinde"
    return cmap(fields(s, table, f"servis {s['kind']}"))


def feed(f):
    """Where a layer's objects came from (schema 32, docs/adr/0208 §10): its kind and address, then what it has."""
    assert "bbox" not in f or len(f["bbox"]) == 4, "istenen alan dört sayı"
    table = {
        "kind": (enum(FEED_KINDS), True),
        "url": (text, True),
        "name": (text, False),
        "srid": (uint, False),
        "filter": (text, False),
        "bbox": (floats, False),
        "limit": (uint, False),
        "version": (text, False),
        "key": (text, False),
        "connection": (text, False),
        "fetched": (text, False),
    }
    return cmap(fields(f, table, f"kaynak {f['kind']}"))


def connection(c):
    """A project's connection (schema 32, docs/adr/0208 §2): where its secret is used and how, never the secret."""
    assert ("names" in c) == (c["auth"] in ("query", "header")), f"bağlantı {c['id']}: adlar"
    table = {
        "id": (text, True),
        "name": (text, True),
        "origin": (text, True),
        "auth": (enum(AUTH_KINDS), True),
        "names": (nonempty(text), False),
        "tokenUrl": (text, False),
        "scope": (text, False),
    }
    return cmap(fields(c, table, f"bağlantı {c['id']}"))


def connections(list_):
    ids = [c["id"] for c in list_]
    assert len(set(ids)) == len(ids), "bağlantının kimliği bir kez"
    return nonempty(connection)(list_)


# Schema 33 (docs/adr/0209 §2): the project's networks; a list only when it is not empty, the direction's field and
# values only with a field direction.
NETWORK_KINDS = ("road", "utility")
NETWORK_CONNECTS = ("ends", "vertices")
JUNCTION_ROLES = ("junction", "source", "valve")
NETWORK_COST_KINDS = ("speed", "field")
DIRECTION_KINDS = ("both", "digitized", "field")


def network_layer(e):
    return cmap(fields(e, {"layer": (text, True), "filter": (text, False)}, "kenar katmanı"))


def junction_layer(j):
    table = {"layer": (text, True), "role": (enum(JUNCTION_ROLES), True), "filter": (text, False), "closed": (text, False)}
    return cmap(fields(j, table, "düğüm katmanı"))


def network_direction(d):
    if d["kind"] != "field":
        assert set(d) == {"kind"}, "yönün alanı ve değerleri yalnız alanla yönde"
    lists = {k: v for k, v in d.items() if k in ("forward", "backward", "closed") and v}
    rest = {k: v for k, v in d.items() if k not in ("forward", "backward", "closed")}
    table = {"kind": (enum(DIRECTION_KINDS), True), "field": (text, d["kind"] == "field")}
    out = fields(rest, table, "yön")
    for k, v in lists.items():
        out[k] = nonempty(text)(v)
    return cmap(out)


def network_cost(c):
    assert c.get("unit", "x") != "", "boş birim yazılmaz"
    table = {"name": (text, True), "kind": (enum(NETWORK_COST_KINDS), True), "field": (text, True), "unit": (text, False), "speed": (finite, False),
             "periods": (nonempty(network_period), False)}
    return cmap(fields(c, table, f"maliyet {c.get('name')}"))


# Schema 87 (docs/adr/0521): a speed cost's periods, a network's turns (a delay only when not zero, the layers only
# when there are some) and level fields.
U_TURNS = ("allowed", "deadEnds", "never")


def network_period(p):
    table = {"from": (uint, True), "to": (uint, True), "factor": (finite, False), "field": (text, False)}
    return cmap(fields(p, table, "dönem"))


def turn_layer(l_):
    return cmap(fields(l_, {"layer": (text, True), "filter": (text, False), "field": (text, False)}, "dönüş katmanı"))


def network_turns(t):
    delays = {k: v for k, v in t.items() if k in ("straight", "right", "left", "back") and v != 0.0}
    rest = {k: v for k, v in t.items() if k not in ("straight", "right", "left", "back")}
    table = {"uTurns": (enum(U_TURNS), True), "layers": (nonempty(turn_layer), False),
             "straight": (finite, False), "right": (finite, False), "left": (finite, False), "back": (finite, False)}
    return cmap(fields({**rest, **delays}, table, "dönüşler"))


def network_levels(l_):
    return cmap(fields(l_, {"start": (text, True), "end": (text, True), "inside": (text, False)}, "seviyeler"))


# Schema 93 (docs/adr/0557): a network's terminals (the edge fields, the devices with their terminals and paths) and
# subnetworks (the name field, the attribute written, the way a controller reaches).
SUBNETWORK_REACHES = ("downstream", "connected")


def device_terminal(t):
    return cmap(fields(t, {"id": (text, True), "name": (text, True)}, "terminal"))


def device_config(c):
    table = {"value": (text, True), "terminals": (nonempty(device_terminal), True), "paths": (nonempty(nonempty(text)), True)}
    return cmap(fields(c, table, "yapılandırma"))


def terminal_device(d):
    table = {"layer": (text, True), "terminals": (nonempty(device_terminal), True), "paths": (nonempty(nonempty(text)), True)}
    # Schema 94 (docs/adr/0562 §2): the attribute that names a point's configuration and the configurations.
    table.update({"by": (text, False), "configs": (nonempty(device_config), False)})
    return cmap(fields(d, table, "cihaz"))


def network_terminals(t):
    table = {"start": (text, True), "end": (text, True), "devices": (nonempty(terminal_device), True)}
    return cmap(fields(t, table, "terminaller"))


def network_subnetworks(s_):
    table = {"name": (text, False), "attribute": (text, True), "reach": (enum(SUBNETWORK_REACHES), True)}
    # Schema 94 (docs/adr/0562 §3): keep the attribute current, a flag only when on.
    table["keepCurrent"] = (lambda b: boolean(b) if b is True else None, False)
    assert s_.get("keepCurrent", True) is not False, "keepCurrent yalnız true yazılır"
    return cmap(fields(s_, table, "alt ağlar"))


def network_profile(p):
    table = {
        "name": (text, True),
        "limits": (nonempty(lambda l_: cmap(fields(l_, {"field": (text, True), "value": (finite, True)}, "sınır"))), False),
        "forbidden": (nonempty(lambda f: cmap(fields(f, {"field": (text, True), "values": (nonempty(text), True)}, "yasak"))), False),
        "topSpeed": (finite, False),
        "bothWays": (only_true, False),
    }
    return cmap(fields(p, table, "araç profili"))


def network(n):
    table = {
        "id": (text, True),
        "name": (text, True),
        "kind": (enum(NETWORK_KINDS), True),
        "edges": (nonempty(network_layer), True),
        "junctions": (nonempty(junction_layer), False),
        "connect": (enum(NETWORK_CONNECTS), True),
        "tolerance": (finite, True),
        "direction": (network_direction, True),
        "costs": (nonempty(network_cost), False),
        "closed": (text, False),
        "turns": (network_turns, False),
        "levels": (network_levels, False),
        "terminals": (network_terminals, False),
        "subnetworks": (network_subnetworks, False),
        # Schema 95 (docs/adr/0567): vehicle profiles and dated closures.
        "profiles": (nonempty(network_profile), False),
        # Schema 96 (docs/adr/0568): a closure's weekdays and hours.
        "closures": (lambda c: cmap(fields(c, {"from": (text, True), "to": (text, True), "days": (text, False),
                                               "hours": (text, False)}, "kapanmalar")), False),
    }
    return cmap(fields(n, table, f"ağ {n.get('id')}"))


def networks(list_):
    ids = [n["id"] for n in list_]
    assert len(set(ids)) == len(ids), "ağın kimliği bir kez"
    return nonempty(network)(list_)


# Schema 42 (docs/adr/0229 §2): the project's address data; an optional field only when it has a value, the areas only
# when there are some, a field's name never empty.
AREA_LEVELS = ("neighbourhood", "district", "province")


def field_name(t):
    assert t, "boş alan adı yazılmaz"
    return text(t)


def door_source(d):
    optional = ("neighbourhood", "district", "province", "postcode", "building", "code")
    table = {"layer": (text, True), "street": (field_name, True), "door": (field_name, True), **{k: (field_name, False) for k in optional}}
    return cmap(fields(d, table, "kapı noktaları"))


def street_source(s_):
    table = {"layer": (text, True), "name": (field_name, True), "neighbourhood": (field_name, False), "district": (field_name, False)}
    return cmap(fields(s_, table, "yollar"))


def area_source(a):
    table = {"layer": (text, True), "level": (enum(AREA_LEVELS), True), "name": (field_name, True), "district": (field_name, False)}
    return cmap(fields(a, table, "bölge"))


def address_locator(l_):
    table = {
        "id": (text, True),
        "name": (text, True),
        "doors": (door_source, False),
        "streets": (street_source, False),
        "areas": (nonempty(area_source), False),
        "minScore": (uint, True),
        "reach": (finite, True),
    }
    return cmap(fields(l_, table, f"adres verisi {l_.get('id')}"))


def address_locators(list_):
    ids = [l_["id"] for l_ in list_]
    assert len(set(ids)) == len(ids), "adres verisinin kimliği bir kez"
    return nonempty(address_locator)(list_)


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


# Schema 37 (docs/adr/0214 §2.3): the project's `@` variables; a label only when not empty, a value only when given.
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


def layer_time(t):
    """A layer's time setting (schema 34, docs/adr/0210 §2): the start's field, the end's and the key's when given,
    Birikimli only when true."""
    assert t.get("cumulative", True) is True, "cumulative yalnız true yazılır"
    return cmap(fields(t, {"start": (text, True), "end": (text, False), "key": (text, False), "cumulative": (only_true, False),
                           # Schema 90 (docs/adr/0537): the attributes of the versions' system time.
                           "recordedStart": (text, False), "recordedEnd": (text, False)}, "time"))


def scenario(s):
    """A group's scenario (schema 34, docs/adr/0210 §2): its note when given."""
    return cmap(fields(s, {"note": (text, False)}, "scenario"))


def layer_filter(f):
    """A layer's filter (schema 35, docs/adr/0211 §2): its objects' ids as 16-byte strings and its condition, each when
    given; at least one, an empty list not written."""
    assert "expression" in f or f.get("objects"), "süzgeçte ifade ya da liste olmalı"
    assert f.get("objects", [None]), "boş liste yazılmaz"
    return cmap(fields(f, {"objects": (lambda xs: array([blob(uid_bytes(x)) for x in xs]), False), "expression": (text, False)}, "filter"))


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
                # Schema 26 (docs/adr/0199 §1): the schema of its objects' attributes.
                "fields": (lambda fs: array([layer_field(f) for f in fs]), False),
                # Schema 32 (docs/adr/0208 §2, §10): drawn from a map service, or its objects from a source.
                "service": (service, False),
                "feed": (feed, False),
                # Schema 34 (docs/adr/0210 §2): a layer's time setting, a group's scenario, a scenario layer's base layer.
                "time": (layer_time, False),
                "scenario": (scenario, False),
                "replaces": (text, False),
                # Schema 35 (docs/adr/0211 §2): a layer's filter.
                "filter": (layer_filter, False),
                # Schema 40 (docs/adr/0225 §4, §5): a layer's actions and information card.
                "actions": (layer_actions, False),
                "card": (info_card, False),
                # Schema 41 (docs/adr/0226 §3, §4): a layer's opacity, blending mode and mask.
                "compose": (layer_compose, False),
                # Schema 48 (docs/adr/0260 §4): a layer or group not printed; only `false` is written.
                "plot": (lambda b: boolean(b) if b is False else None, False),
                # Schema 55 (docs/adr/0311 §1): a layer or group frozen; only `true` is written.
                "frozen": (lambda b: boolean(b) if b is True else None, False),
                # Schema 256 (docs/adr/9198): the node on the mobile clients; shown, the default, is never written.
                "mobile": (enum(("edit", "hide")), False),
                # Schema 72 (docs/adr/0413 §3): the attribute table's rules, as their JSON.
                "tableStyles": (opaque, False),
                # Schema 72 (docs/adr/0422 §4): the subtypes, as their JSON.
                "subtypes": (opaque, False),
                # Schema 72 (docs/adr/0423 §4): the value groups, as their JSON.
                "contingents": (opaque, False),
                # Schema 72 (docs/adr/0438 §1): the record rules, as their JSON.
                "rules": (opaque, False),
                # Schema 136 (docs/adr/0758): the indexes, as their JSON.
                "indexes": (opaque, False),
                # Schema 98 (docs/adr/0583 §1): the system its objects came from, as its JSON.
                "sourceCrs": (opaque, False),
                # Schema 106 (docs/adr/0633 §3): the layer as a dataset and what it was derived from, as their JSON.
                "dataset": (opaque, False),
                "derivation": (opaque, False),
                # GIS data 2 (docs/adr/9101 §3): a data layer's table, as its JSON.
                "data": (opaque, False),
                # GIS data 4 (docs/adr/9105 §4): Nesne sayısını göster; only `true` is written.
                "classCounts": (lambda b: boolean(b) if b is True else None, False),
                # GIS data 7 (docs/adr/9192): where the layer's objects were copied from, as its JSON.
                "origin": (opaque, False),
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
    # Schema 39 (docs/adr/0224): its measures, as its elevations.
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
        # Schema 39 (docs/adr/0224): a polyline's measures, a route's; an area has none.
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


# A raster's samples, looks, stretches and resamplings (schema 29, docs/adr/0204): no stretch and the bilinear are the
# fields' absence, no value.
RASTER_SAMPLES = ("u8", "i8", "u16", "i16", "u32", "i32", "f32", "f64")
RASTER_RENDERS = ("rgb", "gray", "palette", "ramp", "hillshade", "rampShade")
RASTER_STRETCHES = ("minMax", "percent", "manual")
RASTER_RAMPS = ("Gri", "Arazi", "Spektral", "Viridis", "Mavi-kırmızı", "Sıcaklık")


def raster_style(st):
    """A raster's look (schema 29, docs/adr/0204 §4): `render` and `bands`, the rest only when not their default."""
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
        # Schema 38 (docs/adr/0243 §5): a mesh's lines.
        "edges": (text, False),
    }
    out = fields(st, table, "rasterin görünüşü")
    assert out.get("invert", True) is not None, "invert yalnız true yazılır"
    return cmap(out)


def raster_dataset(d):
    """A raster's NetCDF variable and slice (schema 38, docs/adr/0243 §6): `variable`; `vector`, `mesh`, `dims` and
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
    """The contract's raster rule, as far as an example needs it held (docs/adr/0204 §2)."""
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
    # Schema 39 (docs/adr/0224): its ends' measures, as its elevations.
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
    # Schema 29 (docs/adr/0204 §2): a raster's affine, size, bands and samples, one source, its file's system, its look
    # and opacity; only in the drawing.
    "raster": {
        "affine": (floats, True),
        "width": (uint, True),
        "height": (uint, True),
        "bands": (uint, True),
        "sample": (enum(RASTER_SAMPLES), True),
        "asset": (text, False),
        "file": (text, False),
        # Schema 31 (docs/adr/0207 §1): an address read by ranges.
        "url": (text, False),
        "srid": (uint, True),
        "style": (raster_style, True),
        "opacity": (f64, False),
        # Schema 38 (docs/adr/0243 §6): a NetCDF variable and its slice.
        "dataset": (raster_dataset, False),
        # Schema 88 (docs/adr/0518 §1): its georeference record, the contract's JSON.
        "georef": (opaque, False),
        # Schema 103 (docs/adr/0627 §3): the GeoPackage tile table it shows from its file, the contract's JSON.
        "tiles": (opaque, False),
    },
    # Schema 31 (docs/adr/0207 §3): a point cloud's files, their bounds and points together, the files' system, its look
    # and opacity; only in the drawing.
    "pointcloud": {
        "sources": (lambda fs: array([cloud_source(f) for f in fs]), True),
        "bounds": (floats, True),
        "count": (uint, True),
        "srid": (uint, True),
        "style": (cloud_style, True),
        "opacity": (f64, False),
    },
    # Schema 72 (docs/adr/0410 §2): a record without a geometry, only in the drawing; no fields of its own.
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
# The extension `kentos.plan-parts` (ADR 9255 §2): a zoning plan's parts and the kinds that can be each.
PLAN_PART_KINDS = {"boundary": ("polygon", "polyline", "circle"), "road": ("line", "polyline", "arc", "circle"),
                   "divider": ("line", "polyline", "arc"), "block": ("polygon",), "area": ("polygon",),
                   "edge": ("polygon",)}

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
    # The extension `kentos.plan-parts` (ADR 9255): a drawing's object of a kind that can be the part.
    assert not SYMBOL_PLACE_RULES[0] or "planPart" not in e or (
        not in_block and e["kind"] in PLAN_PART_KINDS[e["planPart"]]), "imar planındaki yer yalnız çizimin uygun türde nesnesinde"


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
        # Schema 36 (docs/adr/0212 §2): its labels pinned by hand; the drawing's objects only.
        "labelPins": (label_pins, False),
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
        # The extension `kentos.plan-parts` (ADR 9255): what the object is in the zoning plan.
        "planPart": (text, False),
        "symbolPlace": (lambda s: cmap({"size": f64(s["size"]), "unit": text(s["unit"]),
                                        **({"angle": f64(s["angle"])} if "angle" in s else {})}), False),
        **KINDS[kind],
        # A broken fixture's `z` on a kind whose file has none (ADR 9407 decision 18).
        **({"z": (f64, False)} if not XYZ_RULES[0] else {}),
    }
    look_rule(e, uid is None)
    assert "labelPins" not in e or uid is not None, "blok tanımının nesnesinde etiket iğnesi olmaz"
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
    if kind == "record":
        assert uid is not None, "blok tanımında geometrisiz kayıt olamaz"
    if kind == "opening":
        assert uid is not None, "blok tanımında açıklık olamaz"
        e = opening_parts(e)
    if kind in ("grid", "column", "stair", "ramp", "tag", "viewmark", "slab", "beam", "roof", "railing"):
        assert uid is not None, "blok tanımında aks, kolon, merdiven, rampa, etiket, görünüm işareti ya da döşeme olamaz"
        keep = ("kind", "id", "layerId", "color", "attrs", "label", "symbol", "lineWeight", "labelPins", "attachments",
                "lineType", "lineTypeScale", "transparency", "order", "linePattern")
        own = {k: v for k, v in e.items() if k not in keep}
        e = {**{k: v for k, v in e.items() if k in keep}, kind: own}
    if kind == "space":
        assert uid is not None, "blok tanımında mahal olamaz"
        keep = ("kind", "id", "layerId", "color", "attrs", "label", "symbol", "lineWeight", "labelPins", "attachments",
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
    keep = ("kind", "id", "layerId", "color", "attrs", "label", "symbol", "lineWeight", "labelPins", "attachments",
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


def road_percent(d):
    """A drawing whose road grades are written back in percent, as a file before schema 191 held them (docs/adr/0977):
    each grade's shortest decimal times 100, checked to read back to the very grade when divided by 100."""
    from decimal import Decimal
    d = copy.deepcopy(d)
    road = d["settings"]["road"]

    def up(o, k):
        if isinstance(o, dict) and k in o:
            g = o[k]
            p = float(Decimal(repr(g)) * 100)
            assert p / 100 == g, (k, g, p)
            o[k] = p

    for t in road.get("templates", []):
        for side in (t["left"], t.get("right") or {}):
            for c in side.get("components", []):
                up(c, "slope")
            for b in ("bench", "fillBench"):
                up(side.get(b), "fall")
    for x in road.get("superelevations", []):
        up(x, "normalLeft")
        up(x, "normalRight")
        for c in x["method"].get("curves", []):
            up(c, "rate")
        for r in x["method"].get("rows", []):
            up(r, "left")
            up(r, "right")
    for c in road.get("culverts", []):
        up(c, "slope")
    for p in road.get("platforms", []):
        up(p, "grade")
    for v in road.get("volumes", []):
        up(v.get("bench"), "slope")
    return d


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
    topo = d["settings"].get("topology", {})
    if "profile" in topo or any(k in x for x in topo.get("exceptions", []) for k in ("decision", "reason", "ruleDigest", "scope")):
        # The topology quality profile, an exception's review fields (docs/adr/1260).
        schema = max(schema, 189)
    if "mapWork" in d["settings"]:
        # A map project's work structure (docs/adr/1200 §2).
        schema = max(schema, 188)
    if any("relative" in (i.get("file") or {}) for i in d["settings"].get("mapWork", {}).get("items", [])):
        # A map work item's file with its path from the project file's folder (docs/adr/1201 §1).
        schema = max(schema, 193)
    worked = d["settings"].get("mapWork", {})
    fileless = {i["id"] for i in worked.get("items", []) if "file" not in i}
    if any("approved" in i for i in worked.get("items", [])) or any(
            x["source"] in fileless for x in worked.get("derivations", [])):
        # A map work item's approval stamp, a derivation from an item without a file (docs/adr/2080).
        schema = max(schema, 206)
    if "mapSurvey" in d["settings"]:
        # A map project's GNSS archive (docs/adr/1340 §5).
        schema = max(schema, 194)
    if "road" in d["settings"] and d["settings"].get("cadWork") == "map":
        # A map project's terrain surfaces (docs/adr/1520).
        schema = max(schema, 195)
    if any(s.get("edits") for s in d["settings"].get("road", {}).get("surfaces", [])):
        # A terrain surface's edits (docs/adr/1560).
        schema = max(schema, 196)
    if d["settings"].get("cadWork") == "map" and d["settings"].get("road", {}).get("platforms"):
        # A map project's graded pads (docs/adr/1580).
        schema = max(schema, 197)
    if any(x.get("command") == "road.terrains.zeroline" for x in d["settings"].get("road", {}).get("drawings", [])) or (
            d["settings"].get("cadWork") == "map" and (d["settings"].get("road", {}).get("drawings")
                                                       or d["settings"].get("road", {}).get("autoRebuild"))):
        # A map project's drawings kept with their sources' stamps, and its drawing them again (docs/adr/1720).
        schema = max(schema, 198)
    if any(x.get("command") == "road.terrains.cutfill" for x in d["settings"].get("road", {}).get("drawings", [])):
        # Two surfaces' cut and fill zones kept as a drawing (docs/adr/1840).
        schema = max(schema, 205)
    surveyed = d["settings"].get("mapSurvey", {})
    if any(surveyed.get(k) for k in ("baselines", "known", "adjustments")) or any(
            r.get("method") == "network" or "adjustment" in r
            for p in surveyed.get("points", []) for r in [p["result"], *p.get("history", [])]):
        # A GNSS archive's baselines, known points and network adjustments, its points made by a network
        # (docs/adr/1740).
        schema = max(schema, 199)
    if any("velocity" in k for k in surveyed.get("known", [])):
        # A known point's own velocity (docs/adr/2520).
        schema = max(schema, 207)
    if surveyed.get("baselineSessions") or "tolerance" in surveyed or any(
            a.get("sessions") for a in surveyed.get("adjustments", [])) or any(
            "velocity" in r for p in surveyed.get("points", []) for r in [p["result"], *p.get("history", [])]):
        # A GNSS archive's baseline sessions, an adjustment's sessions, the kept place limits, a point's velocity
        # (docs/adr/4920).
        schema = max(schema, 248)
    if any("textStyle" in st for st in d["settings"].get("leaderStyles", [])):
        # A leader style that names the text style of its note (docs/adr/1025).
        schema = max(schema, 187)
    if d["settings"].get("standardExceptions"):
        # Standards findings the project accepts with a reason (docs/adr/1129).
        schema = max(schema, 190)
    if "profileFiles" in d["settings"]:
        # The profiles and mappings the project carries inside its file (docs/adr/0735).
        schema = max(schema, 132)

    def bound_columns(nodes):
        return any(any("column" in f for f in n.get("fields", [])) or bound_columns(n.get("children", [])) for n in nodes)

    if bound_columns(d.get("layers", [])):
        # A layer field's bound column (docs/adr/0753).
        schema = max(schema, 133)

    def checked_columns(nodes):
        return any(any("check" in f.get("column", {}) for f in n.get("fields", [])) or checked_columns(n.get("children", []))
                   for n in nodes)

    if checked_columns(d.get("layers", [])) or any(
            "checks" in s or "uniques" in s for s in d["settings"].get("sources", [])):
        # A bound table's constraints, a field's list from one of them (docs/adr/0755).
        schema = max(schema, 134)
    if "cadWork" in d["settings"]:
        # What a CAD project is drawn for (docs/adr/0801).
        schema = max(schema, 135)
    if d["settings"].get("cadWork") == "road":
        # A road project's work (plan/road.md Y1.1).
        schema = max(schema, 162)
    road = d["settings"].get("road") or {}
    if any("pavement" in t for t in road.get("templates", [])) or any("rule" in v for v in road.get("volumes", [])):
        # A road template's pavement or a volume's rule (docs/adr/0975 §2).
        schema = max(schema, 166)
    if any("pivot" in s for s in road.get("superelevations", [])):
        # A superelevation's axis of rotation (docs/adr/0931 §2).
        schema = max(schema, 167)
    if any(s.get("clip") or s["stations"]["method"] == "breaks" or "curve" in s["stations"]
           for s in road.get("sections", [])):
        # A sample line set's clip, breaks method or curve step (docs/adr/0933 §3).
        schema = max(schema, 168)
    if any(v.get("curve") for v in road.get("volumes", [])):
        # An earthwork volume's curve correction (docs/adr/0934 §2).
        schema = max(schema, 169)
    if any("verticalSag" in c or "refine" in c for c in road.get("corridors", [])):
        # A corridor's vertical chord height or sampling check (docs/adr/0939).
        schema = max(schema, 170)
    if any(h.get("unsuitable") or h.get("barriers") for h in road.get("hauls", [])):
        # A mass haul diagram's unsuitable cut or barriers (docs/adr/0944).
        schema = max(schema, 171)
    if any(p.get("crossings") for p in road.get("profiles", [])):
        # A profile's crossings (docs/adr/0946).
        schema = max(schema, 172)
    if any(v.get("history") or "number" in v.get("approved", {}) or "ended" in v.get("approved", {})
           for v in road.get("volumes", [])):
        # A volume's numbered approvals and their history (docs/adr/0950).
        schema = max(schema, 173)
    if any("approved" in h or h.get("history") for h in road.get("hauls", [])):
        # A mass haul diagram's approved plan and its history (docs/adr/0954).
        schema = max(schema, 174)
    if any("network" in h or any("at" in s for s in h.get("sites", [])) for h in road.get("hauls", [])):
        # A mass haul diagram's haul road network and its sites off the road (docs/adr/0955).
        schema = max(schema, 175)
    if any("densities" in f or "source" in f for v in road.get("volumes", []) for f in v.get("factors", [])):
        # A volume factor row's soil densities and source (docs/adr/0957).
        schema = max(schema, 176)
    if any(k in s for t in road.get("templates", []) for s in (t["left"], t.get("right") or {}) for k in ("bench", "fillBench")):
        # A template side's cut or fill slope benches (docs/adr/0958).
        schema = max(schema, 177)
    if any("transition" in g for c in road.get("corridors", []) for g in c.get("regions", [])):
        # A corridor region's slope transition (docs/adr/0960).
        schema = max(schema, 178)
    if any(v.get("method") == "grid" or "cell" in v for v in road.get("volumes", [])):
        # An earthwork volume on a grid and its cell (docs/adr/0974).
        schema = max(schema, 179)
    if any(road.get(k) for k in ("templates", "superelevations", "culverts", "platforms")) \
            or any("bench" in v for v in road.get("volumes", [])):
        # A road project's grades as rise over run (docs/adr/0977); an older reader would take them for percent.
        schema = max(schema, 191)
    if any(p.get("ove") for a in road.get("alignments", []) for p in a.get("pis", [])):
        # An alignment PI's ove (docs/adr/0979).
        schema = max(schema, 192)
    if any("designSpeed" in a or any("speed" in p for p in a.get("pis", [])) for a in road.get("alignments", [])):
        # An alignment's design speed or a PI's own (docs/adr/0985).
        schema = max(schema, 200)
    if any("startPlace" in a or "endPlace" in a for a in road.get("alignments", [])):
        # An alignment's places beyond its ends (docs/adr/1028).
        schema = max(schema, 201)
    if any("vertical" in c for s in road.get("surfaces", []) for c in s.get("clouds", [])):
        # A cloud record's vertical system (docs/adr/1029).
        schema = max(schema, 202)
    if any("heights" in c for s in road.get("surfaces", []) for c in s.get("clouds", [])):
        # A cloud record's heights as the call said them (docs/adr/1032).
        schema = max(schema, 203)
    if any("sources" in a or "algorithm" in a for v in road.get("volumes", [])
           for a in ([v["approved"]] if "approved" in v else []) + v.get("history", [])):
        # A volume approval's sources and algorithm (docs/adr/1041).
        schema = max(schema, 204)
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
    kept = d["settings"].get("road", {})
    if kept.get("rebuildWhole") or any(
            x.get("command") == "road.terrains.sheetcontours" or any(s.get("kind") == "layer" for s in x.get("sources", []))
            for x in kept.get("drawings", [])):
        # A sheet's contour lines kept as a drawing, a layer as a drawing's source, drawing again whole (docs/adr/4740).
        schema = max(schema, 246)
    if any("profile" in i for i in d["settings"].get("mapWork", {}).get("items", [])):
        # A map work item's typed layers' profile (docs/adr/4880).
        schema = max(schema, 247)
    if any(e["kind"] == "pointcloud" and any("pose" in s for s in e["sources"]) for e in d["entities"]):
        # A point cloud file's place in the drawing (docs/adr/5100); 241 and 242 are other work's.
        schema = max(schema, 251)
    tables = [e for e in d["entities"] + [x for b in d.get("blocks", []) for x in b["entities"]] if e["kind"] == "table"]
    if any("breaks" in t or (t.get("source") or {}).get("kind") == "extraction"
           or any("\n" in w for r in t["cells"] for w in r) for t in tables):
        # A table's parts, a cell of several lines or a data extraction table (docs/adr/1030).
        schema = max(schema, 182)

    def indexed(nodes):
        return any(n.get("indexes") or indexed(n.get("children", [])) for n in nodes)

    if indexed(d.get("layers", [])):
        # A layer's indexes (docs/adr/0758).
        schema = max(schema, 136)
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
    if any("version" in x or "revision" in x for x in d["settings"].get("road", {}).get("drawings", [])):
        # A road drawing's record with the version that drew it and the revision its write made (docs/adr/2840).
        schema = max(schema, 209)
    if any("approvedObjects" in i for i in d["settings"].get("mapWork", {}).get("items", [])):
        # A map work item's approval with its objects' digests (docs/adr/2880).
        schema = max(schema, 210)
    if any("approvedParts" in i for i in d["settings"].get("mapWork", {}).get("items", [])):
        # And its objects' parts' digests (docs/adr/3280).
        schema = max(schema, 211)
    if any(x.get("command") == "cad.pipes.profile" or any(s.get("kind") == "network" for s in x.get("sources", []))
           for x in d["settings"].get("road", {}).get("drawings", [])):
        # A pipe run profile kept as a drawing, a network its source (docs/adr/3560).
        schema = max(schema, 212)
    if any("approvedValues" in i for i in d["settings"].get("mapWork", {}).get("items", [])):
        # A map work item's approval with its objects' values (docs/adr/3680).
        schema = max(schema, 213)
    if any(e.get("op") == "paste" for s in d["settings"].get("road", {}).get("surfaces", []) for e in s.get("edits", [])):
        # A terrain surface's edit that pastes another surface (docs/adr/3920).
        schema = max(schema, 214)
    if any("decision" in n for n in d["settings"].get("reviewNotes", [])):
        # A review note recording a decision (docs/adr/4140).
        schema = max(schema, 215)
    if "parcelRegister" in d["settings"]:
        # The parcel register (docs/adr/4220).
        schema = max(schema, 216)
        register = d["settings"]["parcelRegister"]
        if register.get("lengths") or register.get("drafts") or any("approval" in x for x in register["documents"]):
            # Its stated lengths, drafts, a document's approval (docs/adr/5020).
            schema = max(schema, 249)
    if "zoningPlan" in d["settings"]:
        # A zoning plan's kept symbol choices and plan change drafts (docs/adr/5040).
        schema = max(schema, 250)
    if d["settings"].get("surveyAdjustments"):
        # The adjustments the project keeps (docs/adr/5200).
        schema = max(schema, 252)
    if d["settings"].get("monitoringReviews"):
        # The monitoring reviews the project keeps (docs/adr/5220).
        schema = max(schema, 253)
    if d["settings"].get("toolLayers"):
        # The layer each annotation tool draws on (usage review UR-003).
        schema = max(schema, 255)

    def on_phone(nodes):
        return any("mobile" in n or on_phone(n["children"]) for n in nodes)

    if on_phone(d["layers"]):
        # A node's place on the mobile clients (docs/adr/9198).
        schema = max(schema, 256)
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
    # GIS data 1 (docs/adr/8057 §15): a derivation that names an extension or where its code ran raises the GIS
    # module's version in the root's `modules`, not the document schema (schema 254's module versions).
    def extended(nodes):
        return any("extension" in n.get("derivation", {}) or "environment" in n.get("derivation", {})
                   or extended(n.get("children", [])) for n in nodes)
    # GIS data 2 (docs/adr/9101 §3): a data layer.
    def data_layers(nodes):
        return any("data" in n or data_layers(n.get("children", [])) for n in nodes)
    # GIS data 4 (docs/adr/9105 §4): a layer's class counts shown.
    def counted(nodes):
        return any(n.get("classCounts") is not None or counted(n.get("children", [])) for n in nodes)
    # GIS data 5 (docs/adr/9114 §1): a data layer whose rows are texts.
    def text_tables(nodes):
        return any("text" in n.get("data", {}) or text_tables(n.get("children", [])) for n in nodes)
    # GIS data 6 (docs/adr/9135): a relation by a parent key.
    def keyed_relations(settings):
        return any("parentKey" in r for r in (settings or {}).get("relations", []))
    # GIS data 7 (docs/adr/9192): where a layer's objects were copied from.
    def origins(nodes):
        return any("origin" in n or origins(n.get("children", [])) for n in nodes)
    # GIS data 3 (docs/adr/9104 §2): the data layers' edit grouping.
    gis = (7 if origins(d["layers"]) else 6 if keyed_relations(d.get("settings")) else 5 if text_tables(d["layers"])
           else 4 if counted(d["layers"])
           else 3 if "editGrouping" in d.get("settings", {})
           else 2 if data_layers(d["layers"]) else 1 if extended(d["layers"]) else 0)
    # Architecture data 1–45 (schema 254's module versions): the newest the drawing holds, as each version's data is
    # described (docs/adr/8068 … 8178); a reader refuses a version's data in an older version.
    arch = arch_data_version(d)
    modules = {k: uint(v) for k, v in (("arch", arch), ("gis", gis)) if v}
    if modules:
        schema = max(schema, 254)
        return (head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap(modules)
                + text("version") + uint(schema) + text("document") + cmap(body))
    return root(cmap(body), version=uint(schema))


def schema_of(entities, blocks=None, layers=(), settings=None, has_sheets=False, has_requests=False, has_arrays=False, has_constraints=False, has_dimension_sets=False):
    """The oldest schema that holds the drawing: 53 with associative arrays (docs/adr/0300), 44 with the project's sheet book (docs/adr/0251), 43 with a dimension's references (docs/adr/0249 §4), 42 with the project's address data (docs/adr/0229 §2), 41 with a layer's composition (docs/adr/0226 §3, §4), 40 with an object's
    attachments or a layer's actions or card (docs/adr/0225), 39 with vertex measures (docs/adr/0224), 38 with a raster's
    dataset or its look's edges (docs/adr/0243 §6), 37 with the settings' variables (docs/adr/0214 §2.3), 36 with the
    label engine's fields, a layer's labelling or an object's
    labels pinned by hand (docs/adr/0212 §2), 35 with a layer's filter (docs/adr/0211 §2), 34 with a layer's time
    setting, a scenario or a scenario layer's base
    layer (docs/adr/0210 §2), 33 with the project's networks (docs/adr/0209 §2), 32 with a layer drawn
    from a map service or one whose objects came from
    a source, or the project's connections (docs/adr/0208 §2), 31 with a point cloud or a raster read from an address, only in the
    drawing (docs/adr/0207), 30 with the project's annotation heights, a dimension style's or a
    dimension's lines, a leader's arrowhead's size or one of the DXF arrowheads, in the drawing or a block definition
    (docs/adr/0205), 29 with a raster, only in the drawing (docs/adr/0204 §2), 28 with the
    survey settings' a priori standard deviations (docs/adr/0203 §1), 27 with the project's topology settings (docs/adr/0202 §7), 26 with a
    layer's fields (docs/adr/0199 §1), 25 with a text along a
    curve, in the drawing or a block definition
    (docs/adr/0196), 24 with a picture, only in the drawing (docs/adr/0192), 23 with a hatch's pattern of families or gradient (a field of theirs) or
    its tie, in the drawing or a block definition (docs/adr/0186), 22 with a table, only in the drawing (docs/adr/0184), 21 with a text or a dimension style or a text's face or a dimension's look,
    in the drawing or a block definition (docs/adr/0183), 20 with a multi-line text's box, line spacing or letter formats, in the
    drawing or a block definition (docs/adr/0182 §1), 19 with layer states (docs/adr/0177 §4), 18 with a text that writes an
    object's label (docs/adr/0175 §4), 17
    with a multi-part polyline or a multi-point object, in the drawing or
    a block definition (docs/adr/0174), 16 with the survey settings' ground height or reduction to the grid
    (docs/adr/0171), 15 with their traverse tolerances, 14 with survey settings (docs/adr/0169 §3), 13 with the project's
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
    # Schema 107 (docs/adr/0638 §5): a layer field whose values do not leave the drawing.
    def withheld(nodes):
        return any(any("withheld" in f for f in n.get("fields", [])) or withheld(n.get("children", [])) for n in nodes)
    if withheld(layers):
        return 107
    # Schema 106 (docs/adr/0633 §3): a layer's dataset description or derivation record.
    def described(nodes):
        return any("dataset" in n or "derivation" in n or described(n.get("children", [])) for n in nodes)
    if described(layers):
        return 106
    # Schema 105 (docs/adr/0632 §4): a join view reading a source's table or summing its joined records.
    if any("source" in v or "aggregates" in v for v in (settings or {}).get("joinViews", [])):
        return 105
    # Schema 104 (docs/adr/0629 §5): a layer field of a kind of its own.
    def wide(nodes):
        return any(any(f["kind"] in WIDE_KINDS for f in n.get("fields", [])) or wide(n.get("children", []))
                   for n in nodes)
    if wide(layers):
        return 104
    # Schema 103 (docs/adr/0627 §3): a raster showing a GeoPackage tile table.
    if any(e["kind"] == "raster" and "tiles" in e for e in entities):
        return 103
    # Schema 102 (docs/adr/0622 §5): a layer's type, the project's Otomatik seçim.
    def typed(nodes):
        return any("geometry" in n or typed(n.get("children", [])) for n in nodes)
    if "autoSelect" in (settings or {}) or typed(layers):
        return 102
    # Schema 101 (docs/adr/0598 §1): what the split and merged objects came from.
    if "lineage" in (settings or {}):
        return 101
    # Schema 100 (docs/adr/0594 §1): a georeference record's targets' system as a definition.
    if any(e["kind"] == "raster" and "crs" in e.get("georef", {}) for e in entities):
        return 100
    # Schema 99 (docs/adr/0589): a topology exception's geometry digest.
    if any("digest" in x for x in (settings or {}).get("topology", {}).get("exceptions", [])):
        return 99
    # Schema 98 (docs/adr/0583): a layer's source system, the map's system.
    def source_crs(nodes):
        return any("sourceCrs" in n or source_crs(n.get("children", [])) for n in nodes)
    if "mapSrid" in (settings or {}) or source_crs(layers):
        return 98
    # Schema 97 (docs/adr/0569): the project's links of event layers to their routes.
    if "linearEvents" in (settings or {}):
        return 97
    # Schema 96 (docs/adr/0568): a closure's weekdays or hours.
    if any("days" in n.get("closures", {}) or "hours" in n.get("closures", {}) for n in (settings or {}).get("networks", [])):
        return 96
    # Schema 95 (docs/adr/0567): a network's vehicle profiles or dated closures.
    if any("profiles" in n or "closures" in n for n in (settings or {}).get("networks", [])):
        return 95
    # Schema 94 (docs/adr/0562): a device's configurations, the subnetworks' keepCurrent.
    if any(any("by" in d or "configs" in d for d in n.get("terminals", {}).get("devices", []))
           or n.get("subnetworks", {}).get("keepCurrent") for n in (settings or {}).get("networks", [])):
        return 94
    # Schema 93 (docs/adr/0557): a network's terminals or subnetworks.
    if any("terminals" in n or "subnetworks" in n for n in (settings or {}).get("networks", [])):
        return 93
    # Schema 92 (docs/adr/0553 §1): a base's field records.
    if any("fields" in b for b in (settings or {}).get("sourceBases", [])):
        return 92
    # Schema 91 (docs/adr/0538 §1): the bound layers' bases.
    if "sourceBases" in (settings or {}):
        return 91
    # Schema 90 (docs/adr/0537): a layer time's system time attributes.
    def recorded(nodes):
        return any(any(k in n.get("time", {}) for k in ("recordedStart", "recordedEnd")) or recorded(n["children"]) for n in nodes)
    if recorded(layers):
        return 90
    # Schema 89 (docs/adr/0527): the project's join views.
    if "joinViews" in (settings or {}):
        return 89
    # Schema 88 (docs/adr/0518 §1): a raster's georeference record.
    if any(e["kind"] == "raster" and "georef" in e for e in entities):
        return 88
    # Schema 87 (docs/adr/0521): a network's turns or levels, a speed cost's time profile.
    if any("turns" in n or "levels" in n or any(c.get("periods") for c in n.get("costs", []))
           for n in (settings or {}).get("networks", [])):
        return 87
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
    # Schema 74 (docs/adr/0503): a layer bound to its source.
    if "sources" in (settings or {}):
        return 74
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

    def served(nodes):
        return any("service" in n or "feed" in n or served(n["children"]) for n in nodes)

    def temporal(nodes):
        return any("time" in n or "scenario" in n or "replaces" in n or temporal(n["children"]) for n in nodes)

    def filtered(nodes):
        return any("filter" in n or filtered(n["children"]) for n in nodes)

    def engine(style):
        return "labels" in style or any(k in LABEL_ENGINE for k in style.get("label", {}))

    def labelled(nodes):
        return any(engine(n["style"]) or labelled(n["children"]) for n in nodes)

    def measured(es):
        return any(any(k in e for k in ("ma", "mb", "ms")) or any("ms" in pt for pt in e.get("parts", []) if e["kind"] == "polyline") for e in es)

    def informed(nodes):
        return any("actions" in n or "card" in n or informed(n["children"]) for n in nodes)

    def composed(nodes):
        return any("compose" in n or composed(n["children"]) for n in nodes)

    # Schema 56 (docs/adr/0313): a line type with a pattern, a line type scale, a pattern named by a layer, a state's
    # style or an object.
    def line_patterned(nodes):
        return any("linePattern" in n.get("style", {}) or line_patterned(n.get("children", [])) for n in nodes)

    # Schema 72 (docs/adr/0401): a form of the project, or a layer field's stable id.
    def keyed(nodes):
        return any(any("id" in f or f.get("multiple") or f["kind"] in ("datetime", "time")
                       or any(c.get("retired") for c in f.get("values", [])) or "split" in f or "merge" in f
                       or "domain" in f
                       or any(k in f for k in ("unique", "minExclusive", "maxExclusive", "unit"))
                       or any(k in c for c in f.get("values", []) for k in ("description", "from", "until"))
                       for f in n.get("fields", []))
                   or keyed(n.get("children", [])) for n in nodes)

    # A record without a geometry is schema 72's too (docs/adr/0410 §2).
    def styled(nodes):
        return any(n.get("tableStyles") or n.get("subtypes") or n.get("contingents") or n.get("rules")
                   or styled(n.get("children", []))
                   for n in nodes)

    if (settings or {}).get("forms") or (settings or {}).get("relations") or (settings or {}).get("domains") or keyed(layers) or styled(layers) or any(
        e["kind"] == "record" for e in entities
    ):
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
    if settings and "addressLocators" in settings:
        return 42
    if composed(layers):
        return 41
    if any("attachments" in e for e in entities) or informed(layers):
        return 40
    if measured(entities) or any(measured(b["entities"]) for b in blocks or []):
        return 39
    if any(e["kind"] == "raster" and ("dataset" in e or "edges" in e["style"]) for e in entities):
        return 38
    if settings and "variables" in settings:
        return 37
    if (labelled(layers) or any("labelPins" in e for e in entities)
            or any("style" in n and engine(n["style"]) for st in (settings or {}).get("layerStates", []) for n in st["nodes"])):
        return 36
    if filtered(layers):
        return 35
    if temporal(layers):
        return 34
    if settings and "networks" in settings:
        return 33
    if served(layers) or (settings and "connections" in settings):
        return 32
    if any(e["kind"] == "pointcloud" or (e["kind"] == "raster" and "url" in e) for e in entities):
        return 31
    if settings and ("annotation" in settings or any(k in st for st in settings.get("dimensionStyles", []) for k in DIMENSION_LINES)):
        return 30
    if annotated(entities) or any(annotated(b["entities"]) for b in blocks or []):
        return 30
    if any(e["kind"] == "raster" for e in entities):
        return 29
    if settings and any(k in settings.get("survey", {}) for k in SIGMA_KEYS):
        return 28
    if settings and "topology" in settings:
        return 27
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
    if settings and any(k in settings.get("survey", {}) for k in ("groundHeight", "reduceToGrid")):
        return 16
    if settings and any(k in settings.get("survey", {}) for k in ("twoWay", "traverseAngle", "traverseCoord")):
        return 15
    if settings and "survey" in settings:
        return 14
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
        if "label" in style:
            style["label"] = typed(style["label"], {"size", "grow", "maxSize", "minFeaturePx", "minScale", "maxScale"})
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
    files["modules-in-schema-253.kcad"] = container(with_modules(cmap({"road": uint(1)}), uint(253)))
    files["modules-road-newer.kcad"] = container(with_modules(cmap({"road": uint(1)}), uint(254)))
    files["modules-unknown-module.kcad"] = container(with_modules(cmap({"rail": uint(1)}), uint(254)))
    files["modules-extension.kcad"] = container(with_modules(cmap({"ext": cmap({"mezarlik-bs": uint(1)})}), uint(254)))
    files["modules-empty.kcad"] = container(with_modules(cmap({}), uint(254)))
    files["modules-zero.kcad"] = container(with_modules(cmap({"road": uint(0)}), uint(254)))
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
    # Vertex measures are schema 39's (docs/adr/0224): in schema 38 unknown fields; an area has none (an unknown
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
    # Nor is a definition's object's label pinned (docs/adr/0212 §2): its objects have no persistent ids.
    block_pinned = cmap({"circle": cmap({"attrs": cmap({}), "layerId": text("0"), "c": point({"x": 0.0, "y": 0.0}), "r": f64(0.5),
                                         "labelPins": array([cmap({"hidden": boolean(True)})])})})
    files["label-pins-in-block.kcad"] = with_blocks([block(1, "Rögar", [block_pinned])], version=36)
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
    # A raster is schema 29's (docs/adr/0204 §2): in schema 28 an unknown kind; only in the drawing; an affine that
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
    # Schema 31 (docs/adr/0207): a raster's address beside its file is two sources; an address that is not HTTP; in
    # schema 30 an unknown field.
    files["raster-url-in-schema-30.kcad"] = in_schema(30, raster_of(file=None, url=text("https://ornek.org/orto.tif")))
    files["raster-url-and-file.kcad"] = in_schema(31, raster_of(url=text("https://ornek.org/orto.tif")))
    files["raster-url-ftp.kcad"] = in_schema(31, raster_of(file=None, url=text("ftp://ornek.org/orto.tif")))
    # A raster's NetCDF variable and its look's mesh lines are schema 38's (docs/adr/0243 §6): in schema 37 unknown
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
    # A point cloud is schema 31's (docs/adr/0207 §3): in schema 30 an unknown kind; only in the drawing; files each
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

    # A record without a geometry (docs/adr/0410 §2): not in a block, no field of its own.
    # Nor a slab: its walls are the drawing's (docs/adr/0722 §1).
    files["slab-in-block.kcad"] = with_blocks([block(1, "Döşeme", [cmap({"slab": cmap({"attrs": cmap({}), "layerId": text("0"),
        "slab": opaque({"parts": [{"outer": {"pts": [{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}, {"x": 1.0, "y": 1.0}]}}],
                        "thickness": 0.15})})})])], version=123)
    files["record-in-block.kcad"] = with_blocks([block(1, "Kayıt", [cmap({"record": cmap({"attrs": cmap({}), "layerId": text("0")})})])], version=72)
    files["record-with-point.kcad"] = in_schema(72, cmap({"record": cmap({**common, "p": point(one["p"])})}))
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
    # A layer's fields are schema 26's (docs/adr/0199 §1): in schema 25 an unknown field; on a group, an empty list, a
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

    # A layer's map service, where its objects came from and the project's connections are schema 32's
    # (docs/adr/0208 §2, §10): in schema 31 unknown fields; a service or a source on a group, both on one layer, an
    # object on a service layer, a connection named that the project has not, and every rule of the contract's
    # `problem`s broken one at a time; flags written false and empty lists refused as such.
    osm = {"kind": text("xyz"), "url": text("https://tile.openstreetmap.org/{z}/{x}/{y}.png")}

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

    def served(schema=32, node_type="layer", entities=None, **fields_):
        return on_layer({"service": cmap({**osm, **fields_})}, node_type=node_type, schema=schema, entities=entities)

    def fed(schema=32, node_type="layer", **fields_):
        return on_layer({"feed": cmap({"kind": text("wfs"), "url": text("https://cbs.example.com/wfs"), "name": text("tkgm:parsel"), **fields_})}, node_type=node_type, schema=schema)

    def connected(conns, schema=32, **service_fields):
        extra = {"service": cmap({**osm, **service_fields})} if service_fields else {}
        return on_layer(extra, schema=schema, settings_extra={"connections": array(conns)})

    def conn(cid="hgm", auth="query", **extra):
        if auth in ("query", "header") and "names" not in extra:
            extra["names"] = array([text("apikey")])
        return cmap({"id": text(cid), "name": text("HGM ATLAS"), "origin": text("https://atlas.harita.gov.tr"), "auth": text(auth), **extra})

    grid = lambda **m_: cmap({"srid": uint(5256), "matrices": array([cmap({"id": text("0"), "resolution": f64(128.0), "x0": f64(200000.0), "y0": f64(4700000.0), "tileWidth": uint(256), "tileHeight": uint(256), "matrixWidth": uint(20), "matrixHeight": uint(12), **m_})])})
    files["service-in-schema-31.kcad"] = served(schema=31)
    files["feed-in-schema-31.kcad"] = fed(schema=31)
    files["connections-in-schema-31.kcad"] = connected([conn()], schema=31)
    files["service-on-group.kcad"] = served(node_type="group")
    files["feed-on-group.kcad"] = fed(node_type="group")
    files["service-and-feed.kcad"] = on_layer({"service": cmap(osm), "feed": cmap({"kind": text("geojson"), "url": text("https://data.example.com/a.geojson")})})
    point_on = cmap({"point": cmap({"uid": blob(uid_bytes(m["uids"][0])), "attrs": cmap({}), "layerId": text(top["id"]), "p": point(m["entities"][0]["p"])})})
    files["service-holds-object.kcad"] = served(entities=array([point_on]))
    files["service-unknown-connection.kcad"] = served(connection=text("hgm"))
    files["service-unknown-kind.kcad"] = served(kind=text("tms"))
    files["service-unknown-field.kcad"] = served(apiKey=text("gizli"))
    files["service-without-url.kcad"] = on_layer({"service": cmap({"kind": text("xyz")})})
    files["service-url-ftp.kcad"] = served(url=text("ftp://tile.example.com/{z}/{x}/{y}.png"))
    files["service-xyz-no-y.kcad"] = served(url=text("https://tile.example.com/{z}/{x}.png"))
    files["service-xyz-subdomains-missing.kcad"] = served(url=text("https://{s}.tile.example.com/{z}/{x}/{y}.png"))
    files["service-wms-no-layers.kcad"] = served(kind=text("wms"), url=text("https://cbs.example.com/wms"), srid=uint(5256))
    files["service-wms-no-srid.kcad"] = served(kind=text("wms"), url=text("https://cbs.example.com/wms"), layers=array([text("imar")]))
    files["service-wms-version.kcad"] = served(kind=text("wms"), url=text("https://cbs.example.com/wms"), layers=array([text("imar")]), srid=uint(5256), version=text("1.2.0"))
    files["service-wmts-no-grid.kcad"] = served(kind=text("wmts"), url=text("https://cbs.example.com/wmts"), layers=array([text("orto")]), matrixSet=text("TM33"))
    files["service-wmts-two-layers.kcad"] = served(kind=text("wmts"), url=text("https://cbs.example.com/wmts"), layers=array([text("orto"), text("yol")]), matrixSet=text("TM33"), grid=grid())
    files["service-grid-empty.kcad"] = served(kind=text("wmts"), url=text("https://cbs.example.com/wmts"), layers=array([text("orto")]), matrixSet=text("TM33"), grid=cmap({"srid": uint(5256), "matrices": array([])}))
    files["service-grid-zero-resolution.kcad"] = served(kind=text("wmts"), url=text("https://cbs.example.com/wmts"), layers=array([text("orto")]), matrixSet=text("TM33"), grid=grid(resolution=f64(0.0)))
    files["service-grid-big-tile.kcad"] = served(kind=text("wmts"), url=text("https://cbs.example.com/wmts"), layers=array([text("orto")]), matrixSet=text("TM33"), grid=grid(tileWidth=uint(8192)))
    files["service-google-url.kcad"] = served(kind=text("google"), style=text("satellite"), connection=text("google"))
    files["service-google-map-type.kcad"] = served(kind=text("google"), url=text(""), style=text("streets"))
    files["service-layers-empty.kcad"] = served(layers=array([]))
    files["service-params-empty.kcad"] = served(params=array([]))
    files["service-param-name.kcad"] = served(params=array([cmap({"name": text("a b"), "value": text("1")})]))
    files["service-yflip-false.kcad"] = served(yFlip=boolean(False))
    files["service-zoom-order.kcad"] = served(minZoom=uint(18), maxZoom=uint(12))
    files["service-zoom-big.kcad"] = served(maxZoom=uint(31))
    files["service-tile-size-small.kcad"] = served(tileSize=uint(32))
    files["service-opacity-zero.kcad"] = served(opacity=f64(0.0))
    # The extent's west east of its east, and three numbers.
    files["service-bbox-order.kcad"] = served(bbox=array([f64(v) for v in (44.9, 35.8, 25.6, 42.2)]))
    files["service-bbox-three.kcad"] = served(bbox=array([f64(v) for v in (25.6, 35.8, 44.9)]))
    files["service-style-empty.kcad"] = served(style=text(""))
    files["feed-no-name.kcad"] = on_layer({"feed": cmap({"kind": text("wfs"), "url": text("https://cbs.example.com/wfs")})})
    files["feed-bbox-three.kcad"] = fed(bbox=floats([1.0, 2.0, 3.0]))
    files["feed-bbox-order.kcad"] = fed(bbox=floats([10.0, 0.0, 0.0, 10.0]))
    files["feed-version-geojson.kcad"] = on_layer({"feed": cmap({"kind": text("geojson"), "url": text("https://data.example.com/a.geojson"), "version": text("2.0.0")})})
    files["feed-limit-zero.kcad"] = fed(limit=uint(0))
    files["feed-unknown-connection.kcad"] = fed(connection=text("kurum"))
    files["connections-empty.kcad"] = connected([])
    files["connection-origin-path.kcad"] = connected([conn(origin=text("https://atlas.harita.gov.tr/wms"))])
    files["connection-origin-upper.kcad"] = connected([conn(origin=text("https://Atlas.harita.gov.tr"))])
    files["connection-duplicate.kcad"] = connected([conn(), conn()])
    files["connection-query-no-names.kcad"] = connected([conn(names=array([]))])
    files["connection-basic-names.kcad"] = connected([conn(auth="basic", names=array([text("user")]))])
    files["connection-oauth2-no-token-url.kcad"] = connected([conn(auth="oauth2")])
    files["connection-scope-not-oauth2.kcad"] = connected([conn(auth="bearer", scope=text("read"))])
    files["connection-secret.kcad"] = connected([conn(auth="basic", password=text("gizli"))])

    # The project's variables are schema 37's (docs/adr/0214 §2.3): in schema 36 an unknown field; every rule of the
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

    # The project's networks are schema 33's (docs/adr/0209 §2): in schema 32 an unknown field; every rule of the
    # contract's `networks_problem` broken one at a time; an empty list and a direction's field or values with another
    # kind than a field refused as such.
    def net(**fields_):
        base = {"id": text("ag-1"), "name": text("Yollar"), "kind": text("road"), "edges": array([cmap({"layer": text(top["id"])})]),
                "connect": text("ends"), "tolerance": f64(0.01), "direction": cmap({"kind": text("both")})}
        base.update(fields_)
        return cmap(base)

    def networked(nets, schema=33):
        return on_layer({}, schema=schema, settings_extra={"networks": array(nets)})

    def by_field(**lists):
        return cmap({"kind": text("field"), "field": text("yon"), **lists})

    def cost(name="Süre", kind="speed", **extra):
        if kind == "speed" and "speed" not in extra:
            extra["speed"] = f64(50.0)
        return cmap({"name": text(name), "kind": text(kind), "field": text("hiz"), **extra})

    files["networks-in-schema-32.kcad"] = networked([net()], schema=32)
    files["networks-empty.kcad"] = networked([])
    files["network-duplicate-id.kcad"] = networked([net(), net(name=text("Yollar 2"))])
    files["network-duplicate-name.kcad"] = networked([net(), net(id=text("ag-2"), name=text("YOLLAR"))])
    files["network-bad-id.kcad"] = networked([net(id=text("Ağ 1"))])
    files["network-name-untrimmed.kcad"] = networked([net(name=text(" Yollar"))])
    files["network-no-edges.kcad"] = networked([net(edges=array([]))])
    files["network-edge-twice.kcad"] = networked([net(edges=array([cmap({"layer": text("yol")}), cmap({"layer": text("yol")})]))])
    files["network-tolerance.kcad"] = networked([net(tolerance=f64(20.0))])
    files["network-unknown-kind.kcad"] = networked([net(kind=text("rail"))])
    files["network-unknown-field.kcad"] = networked([net(speed=f64(50.0))])
    files["network-junctions-empty.kcad"] = networked([net(junctions=array([]))])
    files["network-junction-role.kcad"] = networked([net(junctions=array([cmap({"layer": text("vana"), "role": text("pump")})]))])
    files["network-direction-no-values.kcad"] = networked([net(direction=by_field())])
    files["network-direction-value-twice.kcad"] = networked([net(direction=by_field(forward=array([text("FT")]), closed=array([text("ft")])))])
    files["network-direction-list-empty.kcad"] = networked([net(direction=by_field(forward=array([text("FT")]), backward=array([])))])
    files["network-direction-field-on-both.kcad"] = networked([net(direction=cmap({"kind": text("both"), "field": text("yon")}))])
    files["network-cost-length-name.kcad"] = networked([net(costs=array([cost(name="uzunluk")]))])
    files["network-cost-twice.kcad"] = networked([net(costs=array([cost(), cost(name="SÜRE")]))])
    files["network-cost-speed-unit.kcad"] = networked([net(costs=array([cost(unit=text("dk"))]))])
    files["network-cost-speed-zero.kcad"] = networked([net(costs=array([cost(speed=f64(0.0))]))])
    files["network-cost-field-speed.kcad"] = networked([net(costs=array([cost(name="Ücret", kind="field", speed=f64(5.0))]))])
    files["network-costs-empty.kcad"] = networked([net(costs=array([]))])
    files["network-closed-blank.kcad"] = networked([net(closed=text("  "))])
    # A network's turns, levels and a speed cost's periods are schema 87's (docs/adr/0521): in schema 86 unknown
    # fields; an empty list, a zero delay and every rule of the contract's broken one at a time.
    turning = lambda **t: cmap({"uTurns": text("deadEnds"), **t})  # noqa: E731
    period = lambda a, b, **x: cmap({"from": uint(a), "to": uint(b), **x})  # noqa: E731
    timed = lambda *ps: cost(periods=array(list(ps)))  # noqa: E731
    files["network-turns-in-schema-86.kcad"] = networked([net(turns=turning())], schema=86)
    files["network-periods-in-schema-86.kcad"] = networked([net(costs=array([timed(period(420, 570, factor=f64(0.5)))]))], schema=86)
    files["network-turns-unknown-u-turn.kcad"] = networked([net(turns=cmap({"uTurns": text("sometimes")}))], schema=87)
    files["network-turns-zero-delay.kcad"] = networked([net(turns=turning(left=f64(0.0)))], schema=87)
    files["network-turns-delay-long.kcad"] = networked([net(turns=turning(left=f64(4000.0)))], schema=87)
    files["network-turns-layers-empty.kcad"] = networked([net(turns=turning(layers=array([])))], schema=87)
    files["network-turns-unknown-field.kcad"] = networked([net(turns=turning(slow=f64(5.0)))], schema=87)
    files["network-levels-untrimmed.kcad"] = networked([net(levels=cmap({"start": text("z_bas"), "end": text(" z_son")}))], schema=87)
    files["network-periods-empty.kcad"] = networked([net(costs=array([timed()]))], schema=87)
    files["network-periods-overlap.kcad"] = networked(
        [net(costs=array([timed(period(420, 570, factor=f64(0.5)), period(500, 600, factor=f64(0.7)))]))], schema=87)
    files["network-periods-past-day.kcad"] = networked([net(costs=array([timed(period(1400, 1500, factor=f64(0.5)))]))], schema=87)
    files["network-periods-both.kcad"] = networked(
        [net(costs=array([timed(period(420, 570, factor=f64(0.5), field=text("hiz_sabah")))]))], schema=87)
    files["network-periods-closed-day.kcad"] = networked([net(costs=array([timed(period(0, 1440, factor=f64(0.0)))]))], schema=87)
    files["network-periods-on-field-cost.kcad"] = networked(
        [net(costs=array([cost(name="Ücret", kind="field", periods=array([period(420, 570, factor=f64(0.5))]))]))], schema=87)

    # A network's terminals and subnetworks are schema 93's (docs/adr/0557): in schema 92 unknown fields; every rule of
    # the contract's broken one at a time.
    device = lambda **d: cmap({"layer": text("vana"), "terminals": array([cmap({"id": text("giris"), "name": text("Giriş")}), cmap({"id": text("cikis"), "name": text("Çıkış")})]),  # noqa: E731
                               "paths": array([array([text("giris"), text("cikis")])]), **d})
    terminalled = lambda dev=None, **t: cmap({"start": text("uc_bas"), "end": text("uc_son"), "devices": array([dev or device()]), **t})  # noqa: E731
    on_valve = lambda **extra: net(kind=text("utility"), junctions=array([cmap({"layer": text("vana"), "role": text("valve")}), cmap({"layer": text("depo"), "role": text("source")})]), **extra)  # noqa: E731
    subnet = lambda **x: cmap({"attribute": text("Alt ağ"), "reach": text("downstream"), **x})  # noqa: E731
    files["network-terminals-in-schema-92.kcad"] = networked([on_valve(terminals=terminalled())], schema=92)
    files["network-subnetworks-in-schema-92.kcad"] = networked([on_valve(subnetworks=subnet())], schema=92)
    files["network-terminals-same-field.kcad"] = networked([on_valve(terminals=terminalled(end=text("uc_bas")))], schema=93)
    files["network-terminals-no-devices.kcad"] = networked([on_valve(terminals=cmap({"start": text("uc_bas"), "end": text("uc_son"), "devices": array([])}))], schema=93)
    files["network-terminals-layer-not-junction.kcad"] = networked([on_valve(terminals=terminalled(device(layer=text("yok"))))], schema=93)
    files["network-terminals-one-terminal.kcad"] = networked([on_valve(terminals=terminalled(device(terminals=array([cmap({"id": text("giris"), "name": text("Giriş")})]))))], schema=93)
    files["network-terminals-bad-id.kcad"] = networked([on_valve(terminals=terminalled(device(terminals=array([cmap({"id": text("Giriş"), "name": text("Giriş")}), cmap({"id": text("cikis"), "name": text("Çıkış")})]))))], schema=93)
    files["network-terminals-twice.kcad"] = networked([on_valve(terminals=terminalled(device(terminals=array([cmap({"id": text("giris"), "name": text("Giriş")}), cmap({"id": text("cikis"), "name": text("GİRİŞ")})]))))], schema=93)
    files["network-terminals-no-paths.kcad"] = networked([on_valve(terminals=terminalled(device(paths=array([]))))], schema=93)
    files["network-terminals-path-short.kcad"] = networked([on_valve(terminals=terminalled(device(paths=array([array([text("giris")])]))))], schema=93)
    files["network-terminals-path-unknown.kcad"] = networked([on_valve(terminals=terminalled(device(paths=array([array([text("giris"), text("yok")])]))))], schema=93)
    files["network-terminals-unknown-field.kcad"] = networked([on_valve(terminals=terminalled(slow=text("?")))], schema=93)
    files["network-subnetworks-no-source.kcad"] = networked([net(kind=text("utility"), junctions=array([cmap({"layer": text("vana"), "role": text("valve")})]), subnetworks=subnet())], schema=93)
    files["network-subnetworks-attribute-blank.kcad"] = networked([on_valve(subnetworks=subnet(attribute=text(" ")))], schema=93)
    files["network-subnetworks-unknown-reach.kcad"] = networked([on_valve(subnetworks=subnet(reach=text("upstream")))], schema=93)
    files["network-subnetworks-over-a-read-field.kcad"] = networked([on_valve(subnetworks=subnet(name=text("Ad"), attribute=text("Ad")))], schema=93)

    # A device's configurations and the subnetworks' keepCurrent are schema 94's (docs/adr/0562): in schema 93 unknown
    # fields; every rule of the contract's `configs_problem` broken one at a time.
    config = lambda value="üç-yollu", **c: cmap({"value": text(value), "terminals": array([cmap({"id": text("a"), "name": text("A")}), cmap({"id": text("b"), "name": text("B")}), cmap({"id": text("c"), "name": text("C")})]),  # noqa: E731
                                                  "paths": array([array([text("a"), text("b"), text("c")])]), **c})
    configured = lambda *configs, **d: terminalled(device(by=text("tip"), configs=array(list(configs) or [config()]), **d))  # noqa: E731
    files["network-configs-in-schema-93.kcad"] = networked([on_valve(terminals=configured())], schema=93)
    files["network-keep-current-in-schema-93.kcad"] = networked([on_valve(subnetworks=subnet(keepCurrent=boolean(True)))], schema=93)
    files["network-configs-without-by.kcad"] = networked([on_valve(terminals=terminalled(device(configs=array([config()]))))], schema=94)
    files["network-configs-by-without-configs.kcad"] = networked([on_valve(terminals=terminalled(device(by=text("tip"))))], schema=94)
    files["network-configs-by-blank.kcad"] = networked([on_valve(terminals=terminalled(device(by=text(" "), configs=array([config()]))))], schema=94)
    files["network-configs-value-twice.kcad"] = networked([on_valve(terminals=configured(config(), config(value="ÜÇ-YOLLU")))], schema=94)
    files["network-configs-value-blank.kcad"] = networked([on_valve(terminals=configured(config(value=" ")))], schema=94)
    files["network-configs-path-unknown.kcad"] = networked([on_valve(terminals=configured(config(paths=array([array([text("a"), text("z")])]))))], schema=94)
    files["network-configs-one-terminal.kcad"] = networked([on_valve(terminals=configured(config(terminals=array([cmap({"id": text("a"), "name": text("A")})]))))], schema=94)
    files["network-configs-unknown-field.kcad"] = networked([on_valve(terminals=configured(config(slow=text("?"))))], schema=94)
    files["network-configs-by-over-subnetworks.kcad"] = networked([on_valve(terminals=configured(), subnetworks=subnet(attribute=text("tip")))], schema=94)
    files["network-keep-current-false.kcad"] = networked([on_valve(subnetworks=subnet(keepCurrent=boolean(False)))], schema=94)

    # A network's vehicle profiles and dated closures are schema 95's (docs/adr/0567): in schema 94 unknown fields;
    # every rule of the contract's `profiles_problem` and the closures' broken one at a time.
    limit = lambda field="agirlik", value=7.5: cmap({"field": text(field), "value": f64(value)})  # noqa: E731
    forbid = lambda field="tur", *values: cmap({"field": text(field), "values": array([text(v) for v in (values or ("yaya",))])})  # noqa: E731
    profile = lambda name="Kamyon", **x: cmap({"name": text(name), **x})  # noqa: E731
    profiled = lambda *ps, **x: net(profiles=array(list(ps) or [profile(limits=array([limit()]))]), **x)  # noqa: E731
    dated = lambda frm="kapanis_bas", to="kapanis_son": net(closures=cmap({"from": text(frm), "to": text(to)}))  # noqa: E731
    files["network-profiles-in-schema-94.kcad"] = networked([profiled()], schema=94)
    files["network-closures-in-schema-94.kcad"] = networked([dated()], schema=94)
    files["network-profiles-empty.kcad"] = networked([net(profiles=array([]))], schema=95)
    files["network-profiles-twice.kcad"] = networked([profiled(profile(), profile(name="KAMYON"))], schema=95)
    files["network-profiles-name-blank.kcad"] = networked([profiled(profile(name=" "))], schema=95)
    files["network-profiles-too-many.kcad"] = networked([profiled(*[profile(name=f"P{i}") for i in range(9)])], schema=95)
    files["network-profiles-limit-zero.kcad"] = networked([profiled(profile(limits=array([limit(value=0.0)])))], schema=95)
    files["network-profiles-limits-empty.kcad"] = networked([profiled(profile(limits=array([])))], schema=95)
    files["network-profiles-forbid-no-values.kcad"] = networked([profiled(profile(forbidden=array([cmap({"field": text("tur"), "values": array([])})])))], schema=95)
    files["network-profiles-forbid-untrimmed.kcad"] = networked([profiled(profile(forbidden=array([forbid("tur", " yaya")])))], schema=95)
    files["network-profiles-top-speed.kcad"] = networked([profiled(profile(topSpeed=f64(400.0)))], schema=95)
    files["network-profiles-both-ways-false.kcad"] = networked([profiled(profile(bothWays=boolean(False)))], schema=95)
    files["network-profiles-unknown-field.kcad"] = networked([profiled(profile(slow=text("?")))], schema=95)
    files["network-closures-same-field.kcad"] = networked([dated("kapanis", "kapanis")], schema=95)
    files["network-closures-blank.kcad"] = networked([dated(" ", "kapanis_son")], schema=95)

    # A closure's weekdays and hours are schema 96's (docs/adr/0568): in schema 95 unknown fields; a blank field and
    # two fields alike refused.
    timed = lambda **x: net(closures=cmap({"from": text("kapanis_bas"), "to": text("kapanis_son"), **x}))  # noqa: E731
    files["network-closure-days-in-schema-95.kcad"] = networked([timed(days=text("gunler"))], schema=95)
    files["network-closure-hours-in-schema-95.kcad"] = networked([timed(hours=text("saatler"))], schema=95)
    files["network-closure-days-blank.kcad"] = networked([timed(days=text(""))], schema=96)
    files["network-closure-hours-untrimmed.kcad"] = networked([timed(hours=text("saatler "))], schema=96)
    files["network-closure-hours-same-as-day.kcad"] = networked([timed(days=text("gunler"), hours=text("kapanis_bas"))], schema=96)

    # The project's address data is schema 42's (docs/adr/0229 §2): in schema 41 an unknown field; every rule of the
    # contract's `address_locators_problem` broken one at a time; an empty list, an empty area list and a field's empty
    # name refused as such.
    def locator(**fields_):
        base = {"id": text("adres-1"), "name": text("Numarataj"), "minScore": uint(85), "reach": f64(100.0),
                "doors": cmap({"layer": text(top["id"]), "street": text("YOL"), "door": text("KAPI")})}
        base.update({k: v for k, v in fields_.items() if v is not None})
        for k in [k for k, v in fields_.items() if v is None]:
            base.pop(k)
        return cmap(base)

    def addressed(list_, schema=42):
        return on_layer({}, schema=schema, settings_extra={"addressLocators": array(list_)})

    def area_(level="neighbourhood", **extra):
        return cmap({"layer": text("mahalle"), "level": text(level), "name": text("AD"), **extra})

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
    files["addresses-in-schema-41.kcad"] = addressed([locator()], schema=41)
    files["addresses-empty.kcad"] = addressed([])
    files["address-duplicate-id.kcad"] = addressed([locator(), locator(name=text("Numarataj 2"))])
    files["address-duplicate-name.kcad"] = addressed([locator(), locator(id=text("adres-2"), name=text("NUMARATAJ"))])
    files["address-bad-id.kcad"] = addressed([locator(id=text("Adres 1"))])
    files["address-name-untrimmed.kcad"] = addressed([locator(name=text("Numarataj "))])
    files["address-no-source.kcad"] = addressed([locator(doors=None)])
    files["address-door-field-empty.kcad"] = addressed([locator(doors=cmap({"layer": text(top["id"]), "street": text("YOL"), "door": text("")}))])
    files["address-door-field-untrimmed.kcad"] = addressed([locator(doors=cmap({"layer": text(top["id"]), "street": text(" YOL"), "door": text("KAPI")}))])
    files["address-door-without-street.kcad"] = addressed([locator(doors=cmap({"layer": text(top["id"]), "door": text("KAPI")}))])
    files["address-areas-empty.kcad"] = addressed([locator(areas=array([]))])
    files["address-area-level-twice.kcad"] = addressed([locator(areas=array([area_(), area_()]))])
    files["address-area-unknown-level.kcad"] = addressed([locator(areas=array([area_(level="village")]))])
    files["address-district-area-district.kcad"] = addressed([locator(areas=array([area_(level="district", district=text("ILCE"))]))])
    files["address-min-score.kcad"] = addressed([locator(minScore=uint(40))])
    files["address-reach-zero.kcad"] = addressed([locator(reach=f64(0.0))])
    files["address-reach-far.kcad"] = addressed([locator(reach=f64(20000.0))])
    files["address-unknown-field.kcad"] = addressed([locator(note=text("x"))])
    files["address-no-min-score.kcad"] = addressed([locator(minScore=None)])

    # A layer's time setting, a group's scenario and a scenario layer's base layer are schema 34's (docs/adr/0210 §2):
    # in schema 33 unknown fields; every rule of the contract's `LayerTime::problem`, `ScenarioInfo::problem` and
    # `scenarios_problem` broken one at a time.
    def timed(**f):
        base = {"start": text("baslangic"), "end": text("bitis"), **f}
        return cmap({k: v for k, v in base.items() if v is not None})

    files["time-in-schema-33.kcad"] = on_layer({"time": timed()}, schema=33)
    files["time-on-group.kcad"] = on_layer({"time": timed()}, node_type="group", schema=34)
    files["time-start-blank.kcad"] = on_layer({"time": timed(start=text(" baslangic"))}, schema=34)
    files["time-start-missing.kcad"] = on_layer({"time": cmap({"end": text("bitis")})}, schema=34)
    files["time-same-fields.kcad"] = on_layer({"time": timed(end=text("baslangic"))}, schema=34)
    files["time-cumulative-false.kcad"] = on_layer({"time": timed(cumulative=boolean(False))}, schema=34)
    files["time-unknown-field.kcad"] = on_layer({"time": timed(format=text("ISO"))}, schema=34)
    files["time-field-long.kcad"] = on_layer({"time": timed(key=text("k" * 65))}, schema=34)
    files["time-on-service-layer.kcad"] = on_layer({"time": timed(), "service": cmap(osm)}, schema=34)
    files["scenario-on-layer.kcad"] = on_layer({"scenario": cmap({})}, schema=34)
    files["scenario-note-blank.kcad"] = on_layer({"scenario": cmap({"note": text("")})}, node_type="group", schema=34)
    files["replaces-outside-scenario.kcad"] = on_layer({"replaces": text("yol")}, schema=34)

    # A layer's filter is schema 35's (docs/adr/0211 §2): in schema 34 an unknown field; every rule of the contract's
    # `LayerFilter::problem` and `filters_problem` broken one at a time.
    one_id = blob(uid_bytes("0192f5a1-7777-7000-8000-000000000601"))

    def filtered_(**f):
        base = {"expression": text("Nitelik = 'Arsa'"), **f}
        return cmap({k: v for k, v in base.items() if v is not None})

    files["filter-in-schema-34.kcad"] = on_layer({"filter": filtered_()}, schema=34)
    # A layer's actions and card are schema 40's (docs/adr/0225 §4, §5): in schema 39 unknown fields; on a layer that
    # holds objects only; an empty list is not written, a card's switch only off; the contract's rules one at a time.
    act = lambda name="Parsel sorgu", target="https://parselsorgu.example/{Ada}/{Parsel}": cmap({"name": text(name), "target": text(target)})
    files["actions-in-schema-39.kcad"] = on_layer({"actions": array([act()])}, schema=39)
    files["actions-on-group.kcad"] = on_layer({"actions": array([act()])}, node_type="group", schema=40)
    files["actions-on-service-layer.kcad"] = on_layer({"actions": array([act()]), "service": cmap(osm)}, schema=40)
    files["actions-empty.kcad"] = on_layer({"actions": array([])}, schema=40)
    files["action-name-twice.kcad"] = on_layer({"actions": array([act(), act(name="PARSEL SORGU")])}, schema=40)
    files["action-target-blank.kcad"] = on_layer({"actions": array([act(target=" ")])}, schema=40)
    files["action-without-target.kcad"] = on_layer({"actions": array([cmap({"name": text("A")})])}, schema=40)
    files["card-in-schema-39.kcad"] = on_layer({"card": cmap({"title": text("Parsel {Ada}")})}, schema=39)
    files["card-on-group.kcad"] = on_layer({"card": cmap({"title": text("Parsel {Ada}")})}, node_type="group", schema=40)
    files["card-switch-on.kcad"] = on_layer({"card": cmap({"attachments": boolean(True)})}, schema=40)
    files["card-fields-empty.kcad"] = on_layer({"card": cmap({"fields": array([])})}, schema=40)
    files["card-fields-twice.kcad"] = on_layer({"card": cmap({"fields": array([text("Malik"), text("Malik")])})}, schema=40)
    files["card-title-line-break.kcad"] = on_layer({"card": cmap({"title": text("Parsel\n{Ada}")})}, schema=40)
    files["card-unknown-field.kcad"] = on_layer({"card": cmap({"color": text("#E5484D")})}, schema=40)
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
    files["filter-on-group.kcad"] = on_layer({"filter": filtered_()}, node_type="group", schema=35)
    files["filter-on-service-layer.kcad"] = on_layer({"filter": filtered_(), "service": cmap(osm)}, schema=35)
    files["filter-empty.kcad"] = on_layer({"filter": cmap({})}, schema=35)
    files["filter-expression-blank.kcad"] = on_layer({"filter": filtered_(expression=text(" Nitelik = 'Arsa'"))}, schema=35)
    files["filter-expression-long.kcad"] = on_layer({"filter": filtered_(expression=text("a" * 10_001))}, schema=35)
    files["filter-objects-empty.kcad"] = on_layer({"filter": filtered_(objects=array([]))}, schema=35)
    files["filter-objects-twice.kcad"] = on_layer({"filter": filtered_(objects=array([one_id, one_id]))}, schema=35)
    files["filter-object-short.kcad"] = on_layer({"filter": filtered_(objects=array([blob(bytes(range(1, 16)))]))}, schema=35)
    files["filter-object-nil.kcad"] = on_layer({"filter": filtered_(objects=array([blob(bytes(16))]))}, schema=35)
    files["filter-unknown-field.kcad"] = on_layer({"filter": filtered_(scope=text("view"))}, schema=35)

    # The label engine is schema 36's (docs/adr/0212 §2): in schema 35 a layer style's `labels`, a label style's engine
    # fields and an object's `labelPins` are unknown fields; every rule of the contract's `style_problem`,
    # `layer_labels_problem`, `pins_problem` and `labels_problem` broken one at a time.
    def labelled_(labels=None, label=None, node_type="layer", schema=36, entities=None):
        style = {**layer_style_parts(top["style"])}
        if labels is not None:
            style["labels"] = labels
        if label is not None:
            style["label"] = label
        node = {
            "id": text(top["id"]),
            "name": text(top["name"]),
            "type": text(node_type),
            "visible": boolean(top["visible"]),
            "locked": boolean(top["locked"]),
            "expanded": boolean(top["expanded"]),
            "style": cmap(style),
            "children": array([]),
        }
        body = {**parts, "layers": array([cmap(node)])}
        body["entities"] = array([]) if entities is None else entities
        return container(root(cmap(body), version=uint(schema)))

    def rules_(*classes, **more):
        return cmap({"mode": text("rules"), "classes": array(list(classes)), **more})

    def class_(name="Ada", **style):
        st = {"placement": text("center"), "size": f64(10.0), **style}
        return cmap({"name": text(name), "style": cmap(st)})

    def style_(**engine):
        return cmap({"placement": text("center"), "size": f64(10.0), **engine})

    files["labels-in-schema-35.kcad"] = labelled_(cmap({"mode": text("off")}), schema=35)
    files["label-engine-in-schema-35.kcad"] = labelled_(label=style_(text=text("Ada")), schema=35)
    files["labels-on-group.kcad"] = labelled_(cmap({"mode": text("off")}), node_type="group")
    files["labels-rules-empty.kcad"] = labelled_(rules_())
    files["labels-rules-without-classes.kcad"] = labelled_(cmap({"mode": text("rules")}))
    files["labels-classes-in-single.kcad"] = labelled_(cmap({"mode": text("single"), "classes": array([class_()])}))
    files["labels-class-twice.kcad"] = labelled_(rules_(class_(), class_()))
    files["labels-class-name-blank.kcad"] = labelled_(rules_(class_(" Ada")))
    files["labels-class-when-blank.kcad"] = labelled_(rules_(cmap({"name": text("Ada"), "when": text(""), "style": style_()})))
    files["labels-mode-unknown.kcad"] = labelled_(cmap({"mode": text("blocking")}))
    files["labels-unknown-field.kcad"] = labelled_(cmap({"mode": text("off"), "z": uint(1)}))
    files["labels-obstacle-weight.kcad"] = labelled_(cmap({"mode": text("off"), "obstacle": cmap({"weight": uint(0)})}))
    files["label-size-out.kcad"] = labelled_(label=cmap({"placement": text("center"), "size": f64(0.5), "text": text("Ada")}))
    files["label-color-bad.kcad"] = labelled_(label=style_(color=text("kırmızı")))
    files["label-text-blank.kcad"] = labelled_(label=style_(text=text(" Ada")))
    files["label-priority-high.kcad"] = labelled_(label=style_(priority=uint(11)))
    files["label-shrink-out.kcad"] = labelled_(label=style_(shrink=f64(0.3)))
    files["label-stack-chars.kcad"] = labelled_(label=style_(stack=cmap({"mode": text("always"), "chars": uint(1)})))
    files["label-abbreviate-empty.kcad"] = labelled_(label=style_(abbreviate=cmap({"words": array([])})))
    files["label-abbreviate-twice.kcad"] = labelled_(label=style_(abbreviate=cmap({"words": array(
        [cmap({"word": text("Sokak"), "short": text("Sk.")}), cmap({"word": text("Sokak"), "short": text("S.")})])})))
    files["label-halo-wide.kcad"] = labelled_(label=style_(halo=cmap({"width": f64(12.0)})))
    files["label-unknown-engine-field.kcad"] = labelled_(label=style_(glow=f64(1.0)))
    pinned_ = lambda pins, schema=36: labelled_(cmap({"mode": text("off")}), schema=schema, entities=array([cmap({"point": cmap({
        "uid": blob(uid_bytes(m["uids"][0])), "attrs": cmap({}), "layerId": text(top["id"]), "p": point(m["entities"][0]["p"]),
        "labelPins": pins})})]))
    files["label-pins-in-schema-35.kcad"] = labelled_(None, schema=35, entities=array([cmap({"point": cmap({
        "uid": blob(uid_bytes(m["uids"][0])), "attrs": cmap({}), "layerId": text(top["id"]), "p": point(m["entities"][0]["p"]),
        "labelPins": array([cmap({"hidden": boolean(True)})])})})]))
    files["label-pins-empty.kcad"] = pinned_(array([]))
    files["label-pin-rotation-alone.kcad"] = pinned_(array([cmap({"rotation": f64(10.0), "hidden": boolean(True)})]))
    files["label-pin-hidden-false.kcad"] = pinned_(array([cmap({"at": point({"x": 1.0, "y": 2.0}), "hidden": boolean(False)})]))
    files["label-pin-nothing.kcad"] = pinned_(array([cmap({"class": text("Ada")})]))
    files["label-pin-class-twice.kcad"] = pinned_(array([cmap({"hidden": boolean(True)}), cmap({"hidden": boolean(True)})]))
    files["label-pin-far.kcad"] = pinned_(array([cmap({"at": point({"x": 2e7, "y": 0.0})})]))
    files["label-pin-unknown-field.kcad"] = pinned_(array([cmap({"hidden": boolean(True), "size": f64(2.0)})]))

    def node_(nid, node_type="layer", children=(), **extra):
        return cmap({"id": text(nid), "name": text(nid), **extra, "type": text(node_type), "visible": boolean(True),
                     "locked": boolean(False), "expanded": boolean(True), "style": cmap(layer_style_parts(top["style"])),
                     "children": array(list(children))})

    def treed(nodes):
        return container(root(cmap({**parts, "layers": array(nodes), "entities": array([]), "activeLayer": text("yol")}), version=uint(34)))

    def alternative(children, nid="alt-a"):
        return node_(nid, "group", children, scenario=cmap({}))

    files["scenario-nested.kcad"] = treed([alternative([alternative([], "alt-b")]), node_("yol")])
    files["replaces-on-group.kcad"] = treed([alternative([node_("grup", "group", replaces=text("yol"))]), node_("yol")])
    files["replaces-self.kcad"] = treed([alternative([node_("yol-a", replaces=text("yol-a"))]), node_("yol")])
    files["replaces-empty.kcad"] = treed([alternative([node_("yol-a", replaces=text(""))]), node_("yol")])
    files["replaces-scenario-layer.kcad"] = treed([alternative([node_("yol-a", replaces=text("yol-b")), node_("yol-b")]), node_("yol")])
    files["replaces-twice.kcad"] = treed([alternative([node_("yol-a", replaces=text("yol")), node_("yol-b", replaces=text("yol"))]), node_("yol")])
    files["replaces-group-target.kcad"] = treed([alternative([node_("yol-a", replaces=text("grup"))]), node_("grup", "group", [node_("yol")])])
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
    # The survey settings are schema 14's (docs/adr/0169 §3): an unknown field in schema 13; at least one, k within
    # [−1, 1], tolerances above zero, no other key.
    files["survey-in-schema-13.kcad"] = with_settings(13, survey=cmap({"refraction": f64(0.14)}))
    files["survey-empty.kcad"] = with_settings(14, survey=cmap({}))
    files["survey-refraction-range.kcad"] = with_settings(14, survey=cmap({"refraction": f64(1.5)}))
    files["survey-tolerance-zero.kcad"] = with_settings(14, survey=cmap({"faceHz": f64(0.0)}))
    files["survey-unknown-key.kcad"] = with_settings(14, survey=cmap({"closure": f64(0.01)}))
    # The traverse tolerances are schema 15's: unknown fields in schema 14, above zero.
    files["survey-traverse-in-schema-14.kcad"] = with_settings(14, survey=cmap({"twoWay": f64(0.01)}))
    files["survey-two-way-zero.kcad"] = with_settings(15, survey=cmap({"twoWay": f64(0.0)}))
    # The ground is schema 16's (docs/adr/0171): unknown fields in schema 15; a height within [−500, 9000] m, the
    # reduction to the grid only with one, a bool.
    files["survey-ground-in-schema-15.kcad"] = with_settings(15, survey=cmap({"groundHeight": f64(850.0)}))
    files["survey-ground-range.kcad"] = with_settings(16, survey=cmap({"groundHeight": f64(9500.0)}))
    files["survey-reduce-without-height.kcad"] = with_settings(16, survey=cmap({"reduceToGrid": b"\xf5"}))
    files["survey-reduce-not-bool.kcad"] = with_settings(16, survey=cmap({"groundHeight": f64(850.0), "reduceToGrid": uint(1)}))
    # The a priori standard deviations are schema 28's (docs/adr/0203 §1): unknown fields in schema 27; a deviation
    # above zero, the parts per million not below.
    files["survey-sigma-in-schema-27.kcad"] = with_settings(27, survey=cmap({"sigmaDirection": f64(1.5e-5)}))
    files["survey-sigma-zero.kcad"] = with_settings(28, survey=cmap({"sigmaDistance": f64(0.0)}))
    files["survey-sigma-ppm-negative.kcad"] = with_settings(28, survey=cmap({"sigmaPpm": f64(-1.0)}))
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
    # The topology settings are schema 27's (docs/adr/0202 §7): an unknown field in schema 26; not empty, a tolerance in
    # range, a rule's id neither empty nor twice, a known kind, another layer only and always between two layers and
    # never the rule's own, a value only where a kind takes one, an angle below a right angle, an exception's rule there.
    trule = lambda i="r1", kind="mustNotOverlap", **more: cmap({"id": text(i), "kind": text(kind), "layer": text("0"), **more})
    files["topology-in-schema-26.kcad"] = with_settings(26, topology=cmap({"rules": array([trule()])}))
    files["topology-empty.kcad"] = with_settings(27, topology=cmap({}))
    files["topology-tolerance-range.kcad"] = with_settings(27, topology=cmap({"tolerance": f64(2.0)}))
    files["topology-rule-same-id.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(), trule()])}))
    files["topology-rule-unknown-kind.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(kind="mustBeNice")])}))
    files["topology-rule-without-other.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(kind="mustBeCoveredBy")])}))
    files["topology-rule-other-itself.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(kind="mustBeCoveredBy", other=text("0"))])}))
    files["topology-rule-other-on-one-layer.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(other=text("1"))])}))
    files["topology-rule-value-not-taken.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(value=f64(1.0))])}))
    files["topology-rule-angle-too-large.kcad"] = with_settings(27, topology=cmap({"rules": array([trule(kind="mustNotHaveSmallAngles", value=f64(2.0))])}))
    files["topology-exception-unknown-rule.kcad"] = with_settings(27, topology=cmap({"rules": array([trule()]), "exceptions": array([cmap({
        "at": array([f64(500000.0), f64(4400000.0)]), "rule": text("r9"), "objects": array([blob(uid_bytes(m["uids"][0]))])})])}))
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
    out["survey.kcad"] = container(document(load("survey.json")))
    out["survey-traverse.kcad"] = container(document(load("survey-traverse.json")))
    out["survey-ground.kcad"] = container(document(load("survey-ground.json")))
    out["survey-sigmas.kcad"] = container(document(load("survey-sigmas.json")))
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
    out["topology.kcad"] = container(document(load("topology.json")))
    out["rasters.kcad"] = container(document(load("rasters.json")))
    out["annotation.kcad"] = container(document(load("annotation.json")))
    out["pointclouds.kcad"] = container(document(load("pointclouds.json")))
    out["services.kcad"] = container(document(load("services.json")))
    out["networks.kcad"] = container(document(load("networks.json")))
    out["network-turns.kcad"] = container(document(load("network-turns.json")))
    out["network-terminals.kcad"] = container(document(load("network-terminals.json")))
    out["network-configs.kcad"] = container(document(load("network-configs.json")))
    out["network-profiles.kcad"] = container(document(load("network-profiles.json")))
    out["network-timed-closures.kcad"] = container(document(load("network-timed-closures.json")))
    out["scenarios.kcad"] = container(document(load("scenarios.json")))
    out["filters.kcad"] = container(document(load("filters.json")))
    out["labels.kcad"] = container(document(load("labels.json")))
    out["variables.kcad"] = container(document(load("variables.json")))
    out["multidim.kcad"] = container(document(load("multidim.json")))
    out["measures.kcad"] = container(document(load("measures.json")))
    out["attachments.kcad"] = container(document(load("attachments.json")))
    out["compose.kcad"] = container(document(load("compose.json")))
    out["addresses.kcad"] = container(document(load("addresses.json")))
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
    out["forms.kcad"] = container(document(load("forms.json")))
    # The layers bound to their sources (docs/adr/0503): schema 74's; in schema 73 an unknown field; an empty list, an id
    # twice, a short revision and a relative path refused.
    out["sources.kcad"] = container(document(load("sources.json")))
    src_payload = document(load("sources.json"))
    assert src_payload.count(b"\x67version\x18\x4a") == 1, "the sources alone are schema 74"
    out["broken/sources-in-schema-73.kcad"] = container(src_payload.replace(b"\x67version\x18\x4a", b"\x67version\x18\x49"))

    def sources_broken(change):
        d = copy.deepcopy(load("sources.json"))
        change(d["settings"]["sources"])
        return container(document(d))

    out["broken/sources-empty.kcad"] = sources_broken(lambda s: s.clear())
    out["broken/sources-id-twice.kcad"] = sources_broken(lambda s: s[1].update(id="kaynak-1"))
    out["broken/sources-revision-short.kcad"] = sources_broken(lambda s: s[0].update(revision="9f2c"))
    out["broken/sources-relative-path.kcad"] = sources_broken(lambda s: s[0].update(path="veri/kadastro.gpkg"))
    out["broken/sources-relative-absolute.kcad"] = sources_broken(lambda s: s[0].update(relative="/veri/kadastro.gpkg"))
    out["broken/sources-relative-climbs.kcad"] = sources_broken(lambda s: s[0].update(relative="veri/../../kadastro.gpkg"))
    out["broken/sources-database-relative.kcad"] = sources_broken(lambda s: s[2].update(relative="veri/kent"))
    # A part's area (docs/adr/0510): its minimum below its maximum; a database's table has none yet.
    out["broken/sources-extent-reversed.kcad"] = sources_broken(lambda s: s[0].update(extent=[487100.0, 4420000.0, 487000.0, 4420100.0]))
    out["broken/sources-database-extent.kcad"] = sources_broken(lambda s: s[2].update(extent=[0.0, 0.0, 1.0, 1.0]))
    # Pins parked for the rows outside a part (docs/adr/0578 §3): each object once, with pins and a key value.
    out["broken/sources-parked-twice.kcad"] = sources_broken(
        lambda s: s[0]["parked"].append(dict(s[0]["parked"][0])))
    out["broken/sources-parked-no-pins.kcad"] = sources_broken(lambda s: s[0]["parked"][1].update(pins=[]))
    out["broken/sources-parked-empty-key.kcad"] = sources_broken(lambda s: s[0]["parked"][0].update(key=""))
    out["broken/sources-password.kcad"] = sources_broken(
        lambda s: s[2].update(path="postgresql://cbs:gizli@veri.belediye.local:5432/kent"))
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
    # Georeference records (docs/adr/0518 §1): schema 88's; in schema 87 an unknown field; an unknown field of the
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
    # Join views (docs/adr/0527): schema 89's; in schema 88 an unknown field; an unknown field of a view, a default
    # written, an empty list, an empty field list, two views of one id.
    out["join-views.kcad"] = container(document(load("join-views.json")))
    join_payload = document(load("join-views.json"))
    assert join_payload.count(b"\x67version\x18\x59") == 1, "the join views are schema 89"
    out["broken/join-views-in-schema-88.kcad"] = container(join_payload.replace(b"\x67version\x18\x59", b"\x67version\x18\x58"))

    def join_broken(change):
        d = copy.deepcopy(load("join-views.json"))
        change(d)
        return container(document(d))

    out["broken/join-views-unknown-field.kcad"] = join_broken(lambda d: d["settings"]["joinViews"][0].update(sql="select 1"))
    out["broken/join-views-default-written.kcad"] = join_broken(lambda d: d["settings"]["joinViews"][0].update(keep="all"))
    out["broken/join-views-empty.kcad"] = join_broken(lambda d: d["settings"].update(joinViews=[]))
    out["broken/join-views-empty-fields.kcad"] = join_broken(lambda d: d["settings"]["joinViews"][0].update(fields=[]))
    out["broken/join-views-same-id.kcad"] = join_broken(lambda d: d["settings"]["joinViews"].append(dict(d["settings"]["joinViews"][0])))
    # Withheld fields (docs/adr/0638 §5): schema 107's; in schema 106 an unknown field; `withheld: false` refused.
    out["withheld-fields.kcad"] = container(document(load("withheld-fields.json")))
    wh_payload = document(load("withheld-fields.json"))
    assert wh_payload.count(b"\x67version\x18\x6b") == 1, "the withheld fields are schema 107"
    out["broken/withheld-fields-in-schema-106.kcad"] = container(
        wh_payload.replace(b"\x67version\x18\x6b", b"\x67version\x18\x6a"))
    wh_false = copy.deepcopy(load("withheld-fields.json"))
    wh_false["layers"][0]["fields"][0]["withheld"] = False
    out["broken/withheld-false.kcad"] = container(document(wh_false))
    # Datasets (docs/adr/0633 §3): schema 106's; in schema 105 unknown fields; a group's description, an empty one,
    # a written empty part, a day not a day, a zero scale, an e-mail not one, a derivation with a short digest, a layer
    # read twice.
    out["datasets.kcad"] = container(document(load("datasets.json")))
    ds_payload = document(load("datasets.json"))
    assert ds_payload.count(b"\x67version\x18\x6a") == 1, "the datasets are schema 106"
    out["broken/datasets-in-schema-105.kcad"] = container(ds_payload.replace(b"\x67version\x18\x6a", b"\x67version\x18\x69"))

    def ds_broken(change):
        d = copy.deepcopy(load("datasets.json"))
        change(d)
        return container(document(d))

    def described_layer(d):
        return next(n for n in d["layers"] if "dataset" in n)

    def derived_layer(d):
        return next(n for n in d["layers"] if "derivation" in n)

    out["broken/dataset-on-group.kcad"] = ds_broken(lambda d: d["layers"].append(
        {"id": "grup", "name": "Grup", "type": "group", "visible": True, "locked": False, "expanded": True,
         "style": {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}, "children": [],
         "dataset": {"title": "Grup"}}))
    out["broken/dataset-empty.kcad"] = ds_broken(lambda d: described_layer(d).update(dataset={}))
    out["broken/dataset-empty-title.kcad"] = ds_broken(lambda d: described_layer(d)["dataset"].update(title=" "))
    out["broken/dataset-not-a-day.kcad"] = ds_broken(lambda d: described_layer(d)["dataset"].update(updated="2026-02-30"))
    out["broken/dataset-zero-scale.kcad"] = ds_broken(lambda d: described_layer(d)["dataset"].update(scale=0))
    out["broken/dataset-email.kcad"] = ds_broken(lambda d: described_layer(d)["dataset"]["responsible"].update(email="harita"))
    out["broken/dataset-unknown-field.kcad"] = ds_broken(lambda d: described_layer(d)["dataset"].update(owner="x"))
    out["broken/derivation-short-digest.kcad"] = ds_broken(lambda d: derived_layer(d)["derivation"]["inputs"][0].update(digest="ab"))
    out["broken/derivation-twice.kcad"] = ds_broken(lambda d: derived_layer(d)["derivation"]["inputs"].append(
        dict(derived_layer(d)["derivation"]["inputs"][0])))
    # An extension's tool's derivation (docs/adr/8057 §15): GIS data 1; without `modules` an unknown field, a pin of
    # another extension than its tool's a bad value.
    out["extension-derivation.kcad"] = container(document(load("extension-derivation.json")))
    ext_payload = document(load("extension-derivation.json"))
    with_gis = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(1)})
    assert ext_payload.startswith(with_gis), "an extension's derivation raises the GIS data's version"
    out["broken/derivation-extension-without-gis.kcad"] = container(
        head(5, 3) + text("format") + text("kentos.document") + ext_payload[len(with_gis):])
    ext_other = copy.deepcopy(load("extension-derivation.json"))
    derived_layer(ext_other)["derivation"]["extension"]["extension"] = "tr.ornek.baska"
    out["broken/derivation-extension-other-tool.kcad"] = container(document(ext_other))
    # Data layers (docs/adr/9101 §3): GIS data 2; without `modules` an unknown field; a group's table, a password in its
    # address, a `false` written, a data layer that is also a service's, an unknown geometry type, a box turned inside out
    # are bad values.
    out["data-layers.kcad"] = container(document(load("data-layers.json")))
    data_payload = document(load("data-layers.json"))
    with_gis2 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(2)})
    assert data_payload.startswith(with_gis2), "a data layer raises the GIS data's version to 2"
    out["broken/data-layer-without-gis.kcad"] = container(
        head(5, 3) + text("format") + text("kentos.document") + data_payload[len(with_gis2):])

    def data_broken(change):
        d = copy.deepcopy(load("data-layers.json"))
        change(d)
        return container(document(d))

    def parcels(d):
        return next(n for n in d["layers"] if n["id"] == "parseller")

    out["broken/data-layer-on-group.kcad"] = data_broken(lambda d: d["layers"][2].update(data=dict(parcels(d)["data"])))
    out["broken/data-layer-password.kcad"] = data_broken(
        lambda d: parcels(d)["data"].update(address="postgresql://kbs:gizli@db.ornek.bel.tr:5432/kent"))
    out["broken/data-layer-false-written.kcad"] = data_broken(lambda d: parcels(d)["data"].update(readOnly=False))
    out["broken/data-layer-and-service.kcad"] = data_broken(lambda d: parcels(d).update(
        service={"kind": "xyz", "url": "https://tile.openstreetmap.org/{z}/{x}/{y}.png"}))
    out["broken/data-layer-type.kcad"] = data_broken(lambda d: parcels(d)["data"]["geometry"].update(typeName="Polygon"))
    out["broken/data-layer-extent.kcad"] = data_broken(
        lambda d: parcels(d)["data"].update(extent=[617000.0, 4400000.0, 587000.0, 4430000.0]))
    # The data layers' edit grouping (docs/adr/9104 §2): GIS data 3; under GIS data 2 an unknown field; a grouping of no
    # name a bad value.
    grouping = copy.deepcopy(load("data-layers.json"))
    grouping["settings"]["editGrouping"] = "source"
    out["edit-grouping.kcad"] = container(document(grouping))
    grouping_payload = document(grouping)
    with_gis3 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(3)})
    assert grouping_payload.startswith(with_gis3), "an edit grouping raises the GIS data's version to 3"
    with_gis2 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(2)})
    out["broken/edit-grouping-in-gis-2.kcad"] = container(with_gis2 + grouping_payload[len(with_gis3):])
    grouping["settings"]["editGrouping"] = "katman"
    out["broken/edit-grouping-unknown.kcad"] = container(document(grouping))
    # Nesne sayısını göster (docs/adr/9105 §4): GIS data 4; under GIS data 3 an unknown field; false written, or on a
    # group, a bad value.
    counts = copy.deepcopy(load("data-layers.json"))
    parcels(counts)["classCounts"] = True
    out["class-counts.kcad"] = container(document(counts))
    counts_payload = document(counts)
    with_gis4 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(4)})
    assert counts_payload.startswith(with_gis4), "a layer's class counts raise the GIS data's version to 4"
    out["broken/class-counts-in-gis-3.kcad"] = container(with_gis3 + counts_payload[len(with_gis4):])
    false_written = document(counts).replace(text("classCounts") + b"\xf5", text("classCounts") + b"\xf4")
    assert false_written != counts_payload, "the flag is in the payload once"
    out["broken/class-counts-false.kcad"] = container(false_written)
    on_group = copy.deepcopy(load("data-layers.json"))
    on_group["layers"][2]["classCounts"] = True
    out["broken/class-counts-on-group.kcad"] = container(document(on_group))
    # Text tables (docs/adr/9114 §1): GIS data 5; under GIS data 4 an unknown field; a mapping on a table of areas, or
    # one column for two parts, a bad value.
    out["text-tables.kcad"] = container(document(load("text-tables.json")))
    texts_payload = document(load("text-tables.json"))
    with_gis5 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(5)})
    assert texts_payload.startswith(with_gis5), "a table of texts raises the GIS data's version to 5"
    out["broken/text-table-in-gis-4.kcad"] = container(with_gis4 + texts_payload[len(with_gis5):])

    def texts_broken(change):
        d = copy.deepcopy(load("text-tables.json"))
        change(next(n for n in d["layers"] if n["id"] == "yazilar")["data"])
        return container(document(d))

    out["broken/text-table-of-areas.kcad"] = texts_broken(
        lambda data: data["geometry"].update(typeName="MULTIPOLYGON"))
    out["broken/text-table-column-twice.kcad"] = texts_broken(lambda data: data["text"].update(angle="metin"))
    # Relations by a parent key (docs/adr/9135): GIS data 6; under GIS data 5 an unknown field; a blank key a bad value.
    out["relation-keys.kcad"] = container(document(load("relation-keys.json")))
    keys_payload = document(load("relation-keys.json"))
    with_gis6 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(6)})
    with_gis5 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(5)})
    assert keys_payload.startswith(with_gis6), "a relation by a parent key raises the GIS data's version to 6"
    out["broken/relation-key-in-gis-5.kcad"] = container(with_gis5 + keys_payload[len(with_gis6):])
    blank_key = copy.deepcopy(load("relation-keys.json"))
    blank_key["settings"]["relations"][0]["parentKey"] = " "
    out["broken/relation-key-blank.kcad"] = container(document(blank_key))
    # A copied layer's origin (docs/adr/9192): GIS data 7; under GIS data 6 an unknown field; on a group, with a password
    # in its address or a digest of another form, a bad value.
    out["layer-origins.kcad"] = container(document(load("layer-origins.json")))
    origins_payload = document(load("layer-origins.json"))
    with_gis7 = head(5, 4) + text("format") + text("kentos.document") + text("modules") + cmap({"gis": uint(7)})
    assert origins_payload.startswith(with_gis7), "a layer's origin raises the GIS data's version to 7"
    out["broken/layer-origin-in-gis-6.kcad"] = container(with_gis6 + origins_payload[len(with_gis7):])

    def origins_broken(change):
        d = copy.deepcopy(load("layer-origins.json"))
        change(d)
        return container(document(d))

    out["broken/layer-origin-on-group.kcad"] = origins_broken(
        lambda d: d["layers"][2].update(origin=dict(d["layers"][0]["origin"])))
    out["broken/layer-origin-password.kcad"] = origins_broken(lambda d: d["layers"][0]["origin"].update(
        driver="postgis", address="postgresql://kbs:gizli@db.ornek.bel.tr:5432/kent"))
    out["broken/layer-origin-digest.kcad"] = origins_broken(lambda d: d["layers"][0]["origin"].update(sha256="9F2B"))
    # Join views' source tables and summing columns (docs/adr/0632 §4): schema 105's; in schema 104 an unknown field;
    # a view with both a layer and a source, a source without a table, a password in its address, a sum without a field,
    # two columns of one name, an unknown way, an empty list of columns.
    out["join-sources.kcad"] = container(document(load("join-sources.json")))
    sources_payload = document(load("join-sources.json"))
    assert sources_payload.count(b"\x67version\x18\x69") == 1, "the join views' sources are schema 105"
    out["broken/join-sources-in-schema-104.kcad"] = container(sources_payload.replace(b"\x67version\x18\x69", b"\x67version\x18\x68"))

    def sources_broken(change):
        d = copy.deepcopy(load("join-sources.json"))
        change(d)
        return container(document(d))

    out["broken/join-sources-both.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][2].update({"with": "malik"}))
    out["broken/join-sources-no-table.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][2]["source"].update(table=" "))
    out["broken/join-sources-password.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][2]["source"].update(
        path="postgresql://kentos:gizli@localhost/kent"))
    out["broken/join-sources-sum-no-field.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][0]["aggregates"][1].pop("field"))
    out["broken/join-sources-same-name.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][0]["aggregates"][1].update(name="Malik sayısı"))
    out["broken/join-sources-unknown-how.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][0]["aggregates"][0].update(how="median"))
    out["broken/join-sources-empty-aggregates.kcad"] = sources_broken(lambda d: d["settings"]["joinViews"][0].update(aggregates=[]))
    # Linear events (docs/adr/0569): schema 97's; in schema 96 an unknown field; an unknown field of a link, a default
    # written (`side` right), an empty list, a point link with a from, a line link without a to, a route layer that is the
    # event layer, two links of one id, one event layer in two links, an event layer another link routes over, a
    # negative tolerance.
    out["linear-events.kcad"] = container(document(load("linear-events.json")))
    events_payload = document(load("linear-events.json"))
    assert events_payload.count(b"\x67version\x18\x61") == 1, "the linear events are schema 97"
    out["broken/linear-events-in-schema-96.kcad"] = container(events_payload.replace(b"\x67version\x18\x61", b"\x67version\x18\x60"))

    def events_broken(change):
        d = copy.deepcopy(load("linear-events.json"))
        change(d)
        return container(document(d))

    out["broken/linear-events-unknown-field.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][0].update(sql="select 1"))
    out["broken/linear-events-default-written.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][0].update(side="right"))
    out["broken/linear-events-empty.kcad"] = events_broken(lambda d: d["settings"].update(linearEvents=[]))
    out["broken/linear-events-point-with-from.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][0].update({"from": "bas"}))
    out["broken/linear-events-line-without-to.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][1].pop("to"))
    out["broken/linear-events-route-is-event.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][0].update(routes=["kaza"]))
    out["broken/linear-events-same-id.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][1].update(id="kazalar"))
    out["broken/linear-events-same-layer.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][1].update(events="kaza"))
    out["broken/linear-events-feeds-another.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][1].update(routes=["yol", "kaza"]))
    out["broken/linear-events-negative-tolerance.kcad"] = events_broken(lambda d: d["settings"]["linearEvents"][0].update(tolerance=-1.0))
    # Source systems (docs/adr/0583): schema 98's; in schema 97 an unknown field; an unknown field of the record, a
    # group's record, an axis order or a unit not known, the local system's code, an empty name; a map system that is
    # the project's own, a map system of a local project.
    out["source-crs.kcad"] = container(document(load("source-crs.json")))
    # Exception digests (docs/adr/0589 §3): schema 99's; in schema 98 an unknown field; a digest not 16 lowercase
    # hexadecimal digits.
    out["topology-digests.kcad"] = container(document(load("topology-digests.json")))
    digest_payload = document(load("topology-digests.json"))
    assert digest_payload.count(b"\x67version\x18\x63") == 1, "the exception digests are schema 99"
    out["broken/topology-digest-in-schema-98.kcad"] = container(digest_payload.replace(b"\x67version\x18\x63", b"\x67version\x18\x62"))

    good = load("topology-digests.json")["settings"]["topology"]["exceptions"][0]["digest"]
    assert digest_payload.count(text(good)) == 1
    for name, value in (("upper", "00FF00FF00FF00FF"), ("short", "00ff00ff")):
        out[f"broken/topology-digest-{name}.kcad"] = container(digest_payload.replace(text(good), text(value)))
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
    # Lineage (docs/adr/0598 §1): schema 101's; in schema 100 an unknown field; an unknown field of a record, an empty
    # list, an object its own parent, a parent twice, no parents, a record twice, an operation not known, a step with
    # a space at its end.
    out["lineage.kcad"] = container(document(load("lineage.json")))
    lineage_payload = document(load("lineage.json"))
    assert lineage_payload.count(b"\x67version\x18\x65") == 1, "the lineage is schema 101"
    out["broken/lineage-in-schema-100.kcad"] = container(lineage_payload.replace(b"\x67version\x18\x65", b"\x67version\x18\x64"))

    def lineage_broken(change):
        d = copy.deepcopy(load("lineage.json"))
        change(d)
        return container(document(d))

    def records(d):
        return d["settings"]["lineage"]

    out["broken/lineage-unknown-field.kcad"] = lineage_broken(lambda d: records(d)[0].update(at="2026-10-23"))
    out["broken/lineage-empty.kcad"] = lineage_broken(lambda d: d["settings"].update(lineage=[]))
    out["broken/lineage-own-parent.kcad"] = lineage_broken(lambda d: records(d)[0].update(parents=[records(d)[0]["child"]]))
    out["broken/lineage-parent-twice.kcad"] = lineage_broken(lambda d: records(d)[2].update(parents=records(d)[2]["parents"][:1] * 2))
    out["broken/lineage-no-parents.kcad"] = lineage_broken(lambda d: records(d)[0].update(parents=[]))
    out["broken/lineage-twice.kcad"] = lineage_broken(lambda d: records(d).append(dict(records(d)[0])))
    out["broken/lineage-operation.kcad"] = lineage_broken(lambda d: records(d)[0].update(operation="copy"))
    out["broken/lineage-step-space.kcad"] = lineage_broken(lambda d: records(d)[0].update(step="Kır "))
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
    # Schema 215 (docs/adr/4140): a note recording Detay eşleştirme's acceptance of a candidate, bound to it and to the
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
    # Schema 216 (docs/adr/4220): a parcel register. Kadastro 1985 made 101/7, a 20 × 10 m rectangle; 2026/145 ifraz
    # closed it and made 101/8 and 101/9, two squares sharing the boundary 7; the east and west boundaries (2, 4) go on,
    # the long south and north ones (1, 3) close with the document. Schema 215 refuses the field; a ring whose
    # boundaries do not meet and two current parcels on one area are refused.
    def corner(x, y):
        return {"x": 500000.0 + x, "y": 4400000.0 + y}

    def boundary(number, a, b, by, closed=None):
        out_b = {"number": number, "from": corner(*a), "to": corner(*b), "createdBy": by}
        if closed:
            out_b["closedBy"] = closed
        return out_b

    registered = copy.deepcopy(minimal)
    registered["name"] = "Parsel kayıtları"
    registered["settings"]["parcelRegister"] = {
        "documents": [
            {"number": 1, "name": "Kadastro 1985", "kind": "Tapu planı", "date": "1985-06-12"},
            {"number": 2, "name": "2026/145 ifraz", "kind": "Değişiklik", "date": "2026-03-14",
             "note": "Ölçü krokisi 2026/145."},
        ],
        "boundaries": [
            boundary(1, (0, 0), (20, 0), 1, 2), boundary(2, (20, 0), (20, 10), 1),
            boundary(3, (0, 10), (20, 10), 1, 2), boundary(4, (0, 0), (0, 10), 1),
            boundary(5, (0, 0), (10, 0), 2), boundary(6, (10, 0), (20, 0), 2), boundary(7, (10, 0), (10, 10), 2),
            boundary(8, (0, 10), (10, 10), 2), boundary(9, (10, 10), (20, 10), 2),
        ],
        "parcels": [
            {"number": 1, "il": "Ankara", "ilce": "Çankaya", "mahalle": "Kızılay", "ada": "101", "parsel": "7",
             "createdBy": 1, "closedBy": 2, "statedArea": "200.00", "rings": [{"edges": [1, 2, -3, -4]}]},
            {"number": 2, "il": "Ankara", "ilce": "Çankaya", "mahalle": "Kızılay", "ada": "101", "parsel": "8",
             "createdBy": 2, "statedArea": "100,02", "uid": "0192f5c0-4220-7000-8000-000000000101",
             "rings": [{"edges": [5, 7, -8, -4]}]},
            {"number": 3, "il": "Ankara", "ilce": "Çankaya", "mahalle": "Kızılay", "ada": "101", "parsel": "9",
             "createdBy": 2, "uid": "0192f5c0-4220-7000-8000-000000000102", "rings": [{"edges": [6, 2, -9, -7]}]},
        ],
    }
    out["parcel-register.json"] = json_text(registered).encode("utf-8")
    registered_data = document(registered)
    assert registered_data.count(b"\x67version\x18\xd8") == 1, "a parcel register is schema 216"
    out["parcel-register.kcad"] = container(registered_data)
    out["broken/parcel-register-in-schema-215.kcad"] = container(
        registered_data.replace(b"\x67version\x18\xd8", b"\x67version\x18\xd7"))
    open_ring = copy.deepcopy(registered)
    open_ring["settings"]["parcelRegister"]["parcels"][1]["rings"][0]["edges"] = [5, 7, 8, -4]
    out["broken/parcel-register-open-ring.kcad"] = container(document(open_ring))
    one_area = copy.deepcopy(registered)
    one_area["settings"]["parcelRegister"]["parcels"][2]["uid"] = "0192f5c0-4220-7000-8000-000000000101"
    out["broken/parcel-register-one-area.kcad"] = container(document(one_area))
    # Schema 249 (docs/adr/5020): the same register with the lengths 2026/145 ifraz states for its boundaries 5–9, its
    # approval as written outside, and a draft (2026/160 tevhit) that would close 101/8 and 101/9 and make 101/10 from
    # one 20 × 10 m area, stating its south edge. Schema 248 refuses them; a length of 0 and a draft named as a document
    # are refused.
    drafted = copy.deepcopy(registered)
    drafted["name"] = "Parsel taslakları"
    reg_ = drafted["settings"]["parcelRegister"]
    reg_["documents"][1]["approval"] = {"reference": "2026/145-K", "date": "2026-03-20", "by": "Kadastro Müdürlüğü"}
    reg_["lengths"] = [{"boundary": b, "document": 2, "length": text_}
                       for b, text_ in ((5, "10,00"), (6, "10.00"), (7, "10,01"), (8, "10,00"), (9, "9,99"))]
    reg_["drafts"] = [{
        "number": 1, "name": "2026/160 tevhit", "kind": "Değişiklik", "close": [2, 3],
        "create": [{"uid": "0192f5c0-4220-7000-8000-000000000103", "il": "Ankara", "ilce": "Çankaya",
                    "mahalle": "Kızılay", "ada": "101", "parsel": "10", "statedArea": "200,01",
                    "rings": [{"pts": [corner(0, 0), corner(20, 0), corner(20, 10), corner(0, 10)]}],
                    "lengths": [{"edge": 0, "length": "20,00"}]}]}]
    out["parcel-drafts.json"] = json_text(drafted).encode("utf-8")
    drafted_data = document(drafted)
    assert drafted_data.count(b"\x67version\x18\xf9") == 1, "a parcel draft is schema 249"
    out["parcel-drafts.kcad"] = container(drafted_data)
    out["broken/parcel-drafts-in-schema-248.kcad"] = container(
        drafted_data.replace(b"\x67version\x18\xf9", b"\x67version\x18\xf8"))
    zero = copy.deepcopy(drafted)
    zero["settings"]["parcelRegister"]["lengths"][0]["length"] = "0,00"
    out["broken/parcel-drafts-length-zero.kcad"] = container(document(zero))
    named_ = copy.deepcopy(drafted)
    named_["settings"]["parcelRegister"]["drafts"][0]["name"] = "Kadastro 1985"
    out["broken/parcel-drafts-name-taken.kcad"] = container(document(named_))
    # Schema 189 (docs/adr/1260): a quality profile, an error mark with its reason and the rule's version, an exception
    # covering its objects wherever; the schema before refuses them, a tolerance below twice the precision, a blank
    # reason and an unknown decision are refused.
    reviewed = load("topology-reviews.json")
    reviewed_data = document(reviewed)
    assert reviewed_data.count(b"\x67version\x18\xbd") == 1, "the topology reviews are schema 189"
    out["topology-reviews.kcad"] = container(reviewed_data)
    out["broken/topology-reviews-in-schema-188.kcad"] = container(
        reviewed_data.replace(b"\x67version\x18\xbd", b"\x67version\x18\xbc"))
    assert reviewed_data.count(text("precision") + finite(0.0001)) == 1
    narrow_data = reviewed_data.replace(text("precision") + finite(0.0001), text("precision") + finite(0.002))
    out["broken/topology-profile-tolerance-below-precision.kcad"] = container(narrow_data)
    why = reviewed["settings"]["topology"]["exceptions"][0]["reason"]
    assert reviewed_data.count(text(why)) == 1
    out["broken/topology-review-reason-blank.kcad"] = container(reviewed_data.replace(text(why), text("   ")))
    assert reviewed_data.count(text("error")) == 1
    out["broken/topology-review-decision-unknown.kcad"] = container(reviewed_data.replace(text("error"), text("maybe")))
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
    # Schema 194 (docs/adr/1340 §5): a map project's GNSS archive: an arazi ölçümü of two RINEX sessions and an NMEA
    # one with its positions, four solutions (one excluded), an accepted point and a use; schema 192 refuses the field
    # (193 is another branch's), and an architecture project's archive, a mark accepted twice, a covariance that is not
    # positive definite and an accepted point whose revisions skip are refused.
    # Schema 195 (docs/adr/1520): a map project's terrain surfaces, written in `road` with nothing else of a road;
    # schema 194 refuses them in a map project, and a map project's alignment is refused.
    mapped = load("map-surfaces.json")
    mapped_data = document(mapped)
    assert mapped_data.count(b"\x67version\x18\xc3") == 1, "a map's terrain surfaces are schema 195"
    out["map-surfaces.kcad"] = container(mapped_data)
    out["broken/map-surfaces-in-schema-194.kcad"] = container(
        mapped_data.replace(b"\x67version\x18\xc3", b"\x67version\x18\xc2"))
    aligned = copy.deepcopy(mapped)
    aligned["settings"]["road"]["alignments"] = load("road-work.json")["settings"]["road"]["alignments"]
    out["broken/map-surfaces-alignment.kcad"] = container(document(aligned))
    # Schema 197 (docs/adr/1580): a map project's graded pads beside its surfaces; schema 196 refuses them there.
    padded = document(load("map-platforms.json"))
    assert padded.count(b"\x67version\x18\xc5") == 1, "a map's pads are schema 197"
    out["map-platforms.kcad"] = container(padded)
    out["broken/map-platforms-in-schema-196.kcad"] = container(
        padded.replace(b"\x67version\x18\xc5", b"\x67version\x18\xc4"))
    # Schema 198 (docs/adr/1720): what a map project's commands drew from its surfaces and pads, kept with their
    # sources' stamps; schema 197 refuses them there.
    drawn = document(load("map-drawings.json"))
    assert drawn.count(b"\x67version\x18\xc6") == 1, "a map's drawings are schema 198"
    out["map-drawings.kcad"] = container(drawn)
    out["broken/map-drawings-in-schema-197.kcad"] = container(
        drawn.replace(b"\x67version\x18\xc6", b"\x67version\x18\xc5"))
    # A zero line's drawing in a road project is schema 198's too; 197 does not know its command.
    zeroed = load("road-work.json")
    zeroed["settings"]["road"]["drawings"].append(copy.deepcopy(load("map-drawings.json")["settings"]["road"]["drawings"][1]))
    zeroed_data = document(zeroed)
    assert zeroed_data.count(b"\x67version\x18\xc6") == 1, "a zero line's drawing is schema 198"
    out["broken/zeroline-drawing-in-schema-197.kcad"] = container(
        zeroed_data.replace(b"\x67version\x18\xc6", b"\x67version\x18\xc5"))
    # Schema 205 (docs/adr/1840): two surfaces' cut and fill zones kept as a drawing; 204 does not know its command.
    zoned = document(load("map-cutfill.json"))
    assert zoned.count(b"\x67version\x18\xcd") == 1, "cut and fill zones' drawing is schema 205"
    out["map-cutfill.kcad"] = container(zoned)
    out["broken/cutfill-drawing-in-schema-204.kcad"] = container(
        zoned.replace(b"\x67version\x18\xcd", b"\x67version\x18\xcc"))
    # Schema 196 (docs/adr/1560): a surface's edits (a point added, a height set, an edge put in, a triangle taken
    # out); schema 195 refuses them, and an edge with both ends at one place is refused.
    edited = load("surface-edits.json")
    edited_data = document(edited)
    assert edited_data.count(b"\x67version\x18\xc4") == 1, "a surface's edits are schema 196"
    out["surface-edits.kcad"] = container(edited_data)
    out["broken/surface-edits-in-schema-195.kcad"] = container(
        edited_data.replace(b"\x67version\x18\xc4", b"\x67version\x18\xc3"))
    pointless = copy.deepcopy(edited)
    pointless["settings"]["road"]["surfaces"][0]["edits"][2].update({"bx": 0.0, "by": 0.0})
    out["broken/surface-edits-edge-of-no-length.kcad"] = container(document(pointless))
    # Schema 214 (docs/adr/3920): a second surface pastes the first (then a point is added on it); schema 213 refuses
    # the paste, a surface pasting itself and a paste naming no surface are refused.
    pasted = copy.deepcopy(edited)
    pasted["settings"]["road"]["surfaces"].append(
        {"id": "t-son", "name": "Son zemin", "points": {"layers": ["zemin"]},
         "edits": [{"op": "paste", "terrain": "t-zemin"}, {"op": "addPoint", "x": 25.0, "y": 5.0, "z": 100.75}]})
    out["surface-pastes.json"] = json_text(pasted).encode("utf-8")
    pasted_data = document(pasted)
    assert pasted_data.count(b"\x67version\x18\xd6") == 1, "a surface's paste is schema 214"
    out["surface-pastes.kcad"] = container(pasted_data)
    out["broken/surface-pastes-in-schema-213.kcad"] = container(
        pasted_data.replace(b"\x67version\x18\xd6", b"\x67version\x18\xd5"))
    for name, terrain in (("itself", "t-son"), ("no-id", " ")):
        wrong = copy.deepcopy(pasted)
        wrong["settings"]["road"]["surfaces"][1]["edits"][0]["terrain"] = terrain
        out[f"broken/surface-pastes-{name}.kcad"] = container(document(wrong))
    surveyed = load("map-survey.json")
    surveyed_data = document(surveyed)
    assert surveyed_data.count(b"\x67version\x18\xc2") == 1, "a map's GNSS archive is schema 194"
    out["map-survey.kcad"] = container(surveyed_data)
    out["broken/map-survey-in-schema-193.kcad"] = container(
        surveyed_data.replace(b"\x67version\x18\xc2", b"\x67version\x18\xc1"))
    for name, change in (
            ("not-map", lambda d: (d["settings"].update({"cadWork": "architecture"}), d["settings"].pop("mapWork"))),
            ("mark-twice", lambda d: d["settings"]["mapSurvey"]["points"].append(
                {**d["settings"]["mapSurvey"]["points"][0], "id": "kn-2", "uid": "0192f5c0-1340-7000-8000-000000000003"})),
            ("covariance", lambda d: d["settings"]["mapSurvey"]["solutions"][0].update(
                {"covariance": [0.0001, 0.0002, 0.0, 0.0001, 0.0, 0.0004]})),
            ("revision-gap", lambda d: d["settings"]["mapSurvey"]["points"][0]["result"].update({"revision": 2}))):
        broken_survey = copy.deepcopy(surveyed)
        change(broken_survey)
        out[f"broken/map-survey-{name}.kcad"] = container(document(broken_survey))
    # Schema 199 (docs/adr/1740): the archive's baselines (from a GVX file, typed in, one excluded), known points (one
    # held, one excluded), a network adjustment and the point it made; schema 198 refuses them, and a baseline with one
    # mark at both ends, a non positive definite baseline covariance, a second known point not excluded on one mark, an
    # adjustment naming a baseline not in the archive and a network point with a solution are refused.
    networked = load("map-survey-network.json")
    networked_data = document(networked)
    assert networked_data.count(b"\x67version\x18\xc7") == 1, "a GNSS archive's network is schema 199"
    out["map-survey-network.kcad"] = container(networked_data)
    out["broken/map-survey-network-in-schema-198.kcad"] = container(
        networked_data.replace(b"\x67version\x18\xc7", b"\x67version\x18\xc6"))
    for name, change in (
            ("baseline-one-mark", lambda d: d["settings"]["mapSurvey"]["baselines"][0].update({"to": "ANKR"})),
            ("baseline-covariance", lambda d: d["settings"]["mapSurvey"]["baselines"][1].update(
                {"covariance": [1e-05, 2e-05, 0.0, 1e-05, 0.0, 4e-05]})),
            ("known-twice", lambda d: (d["settings"]["mapSurvey"]["known"][1].pop("excluded"),
                                       d["settings"]["mapSurvey"]["known"][1].update({"mark": "ANKR"}))),
            ("adjustment-unknown-baseline", lambda d: d["settings"]["mapSurvey"]["adjustments"][0]["baselines"].append("bz-9")),
            ("network-point-solution", lambda d: d["settings"]["mapSurvey"]["points"][1]["result"].update(
                {"solutions": ["cz-1"]}))):
        broken_network = copy.deepcopy(networked)
        change(broken_network)
        out[f"broken/map-survey-{name}.kcad"] = container(document(broken_network))
    # Schema 207 (docs/adr/2520): the network's held known point at 2005.0 with its own velocity; schema 206 refuses
    # it, and a velocity without an epoch and one above 1 m/yr are refused.
    moving = load("map-survey-velocity.json")
    moving_data = document(moving)
    assert moving_data.count(b"\x67version\x18\xcf") == 1, "a known point's velocity is schema 207"
    out["map-survey-velocity.kcad"] = container(moving_data)
    out["broken/map-survey-velocity-in-schema-206.kcad"] = container(
        moving_data.replace(b"\x67version\x18\xcf", b"\x67version\x18\xce"))
    for name, change in (
            ("velocity-no-epoch", lambda d: d["settings"]["mapSurvey"]["known"][0].pop("epoch")),
            ("velocity-too-fast", lambda d: d["settings"]["mapSurvey"]["known"][0].update({"velocity": [12.0, 0.0, 0.0]}))):
        broken_moving = copy.deepcopy(moving)
        change(broken_moving)
        out[f"broken/map-survey-{name}.kcad"] = container(document(broken_moving))
    # Schema 248 (docs/adr/4920): the velocity archive with a baseline session of its first two baselines (one block,
    # row by row), the adjustment made with it, the known points' place limits kept with their source and the network
    # point's velocity read from the campaign's grid; schema 247 refuses them, and a session of one baseline, a
    # correlation above 1 and a limit of 0 are refused.
    sessioned = copy.deepcopy(moving)
    ms_ = sessioned["settings"]["mapSurvey"]
    ms_["baselineSessions"] = [{
        "id": "bo-1", "campaign": "kp-1", "name": "O1", "start": "2026-11-03T08:00:00.00Z",
        "end": "2026-11-03T10:00:00.00Z", "baselines": ["bz-1", "bz-2"],
        "blocks": [{"row": "bz-1", "col": "bz-2", "r": [0.12, -0.03, 0.01, 0.02, 0.15, -0.04, 0.0, 0.05, 0.18]}],
        "file": {"path": "/veri/gnss/ag-2026-11.gvx",
                 "revision": "5e0b3c2a8f1d4e6b7a9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a", "format": "gvx"}}]
    ms_["adjustments"][0]["sessions"] = ["bo-1"]
    ms_["tolerance"] = {"horizontal": 0.02, "vertical": 0.03,
                        "source": "İdarenin şartnamesi (örnek), BÖHHBÜY m. 103(1)(c)"}
    network_point = next(x for x in ms_["points"] if x["result"].get("method") == "network")
    network_point["result"]["velocity"] = {"enu": [0.0213, 0.0105, -0.0012],
                                          "grid": {"name": "tr-hiz-ornek.tif", "sha256": "1" * 64}}
    # Schema 251 (docs/adr/5100): a virtual cloud's two files placed in the drawing without writing them — a quarter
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
    out["map-survey-sessions.json"] = json_text(sessioned).encode("utf-8")
    sessioned_data = document(sessioned)
    assert sessioned_data.count(b"\x67version\x18\xf8") == 1, "a baseline session is schema 248"
    out["map-survey-sessions.kcad"] = container(sessioned_data)
    out["broken/map-survey-sessions-in-schema-247.kcad"] = container(
        sessioned_data.replace(b"\x67version\x18\xf8", b"\x67version\x18\xf7"))
    for name, change in (
            ("session-one-baseline", lambda m: (m["baselineSessions"][0].update({"baselines": ["bz-1"], "blocks": []}))),
            ("correlation-above-one", lambda m: m["baselineSessions"][0]["blocks"][0]["r"].__setitem__(4, 1.25)),
            ("tolerance-zero", lambda m: m["tolerance"].update({"horizontal": 0.0}))):
        broken_sessioned = copy.deepcopy(sessioned)
        change(broken_sessioned["settings"]["mapSurvey"])
        out[f"broken/map-survey-{name}.kcad"] = container(document(broken_sessioned))
    # Schema 250 (docs/adr/5040): a zoning plan's kept symbol choice and a plan change draft (a use and a KAKS change);
    # schema 249 refuses them, and a draft without a reason, a change to a field a draft does not change and the same
    # use and level chosen twice are refused.
    zoned = copy.deepcopy(minimal)
    zoned["name"] = "İmar planı verisi"
    zoned["settings"]["zoningPlan"] = {
        "symbols": [{"level": "uip", "use": "konut", "symbol": "mpyy.uip.konut.gelisme-konut-alani"}],
        "drafts": [{"id": "T-1", "plan": "UİP-1", "revision": "12",
                    "reason": "Parkın yerinin değişmesi (plan raporunun gerekçesi).",
                    "changes": [{"area": "0192f5c0-5040-7000-8000-000000000005", "field": "Kullanim",
                                 "before": "park", "after": "ticaret"},
                                {"area": "0192f5c0-5040-7000-8000-000000000006", "field": "KAKS", "before": "",
                                 "after": "1.50"}]}]}
    out["zoning-plan.json"] = json_text(zoned).encode("utf-8")
    zoned_data = document(zoned)
    assert zoned_data.count(b"\x67version\x18\xfa") == 1, "a zoning plan's data is schema 250"
    out["zoning-plan.kcad"] = container(zoned_data)
    out["broken/zoning-plan-in-schema-249.kcad"] = container(
        zoned_data.replace(b"\x67version\x18\xfa", b"\x67version\x18\xf9"))
    for name, change in (
            ("draft-no-reason", lambda z: z["drafts"][0].update({"reason": ""})),
            ("draft-field-plan", lambda z: z["drafts"][0]["changes"][0].update({"field": "Plan"})),
            ("symbol-twice", lambda z: z["symbols"].append(dict(z["symbols"][0])))):
        broken_zoned = copy.deepcopy(zoned)
        change(broken_zoned["settings"]["zoningPlan"])
        out[f"broken/zoning-plan-{name}.kcad"] = container(document(broken_zoned))
    # Schema 252 (docs/adr/5200): a horizontal and a height adjustment kept in the project; schema 251 refuses them, a
    # height point with a place, a negative σ and two of one name are refused.
    kept = copy.deepcopy(minimal)
    kept["name"] = "Dengeleme kayıtları"
    kept["settings"]["surveyAdjustments"] = [
        {"name": "Poligon 2026/1", "kind": "horizontal", "revision": "7",
         "points": [{"name": "Y1", "at": {"x": 487029.9984, "y": 4420350.0007}, "sigma": 0.00197},
                    {"name": "Y2", "at": {"x": 487419.9988, "y": 4420380.0005}, "sigma": 0.00241}],
         "f": 10, "m0": 0.4868, "passed": True},
        {"name": "Nivelman A", "kind": "height", "revision": "9",
         "points": [{"name": "N1", "h": 1012.3456, "sigma": 0.0012}], "f": 2, "m0": 1.1, "passed": True}]
    out["kept-adjustments.json"] = json_text(kept).encode("utf-8")
    kept_data = document(kept)
    assert kept_data.count(b"\x67version\x18\xfc") == 1, "kept adjustments are schema 252"
    out["kept-adjustments.kcad"] = container(kept_data)
    out["broken/kept-adjustments-in-schema-251.kcad"] = container(
        kept_data.replace(b"\x67version\x18\xfc", b"\x67version\x18\xfb"))
    for name, change in (
            ("height-with-place", lambda k: k[1]["points"][0].update({"at": {"x": 1.0, "y": 2.0}})),
            ("negative-sigma", lambda k: k[0]["points"][0].update({"sigma": -0.001})),
            ("name-twice", lambda k: k[1].update({"name": "Poligon 2026/1"}))):
        broken_kept = copy.deepcopy(kept)
        change(broken_kept["settings"]["surveyAdjustments"])
        out[f"broken/kept-adjustments-{name}.kcad"] = container(document(broken_kept))
    # Schema 253 (docs/adr/5220): two monitoring reviews kept in the project; schema 252 refuses them, a digest not
    # 64 lowercase hex, a day not on the calendar, a threshold without a source and two of one name are refused.
    reviewed = copy.deepcopy(minimal)
    reviewed["name"] = "İzleme incelemeleri"
    reviewed["settings"]["monitoringReviews"] = [
        {"name": "Temmuz incelemesi",
         "job": {"measured": "donem3", "design": "donem2",
                 "epochs": [{"layer": "donem1", "date": "2026-01-15"}, {"layer": "donem2", "date": "2026-04-15"}],
                 "date": "2026-07-15", "control": ["K1", "K2"], "horizontal": 0.008, "vertical": 0.01, "confidence": 0.95,
                 "thresholds": {"warning": {"horizontal": 0.0075, "vertical": 0.012},
                                "alarm": {"horizontal": 0.03, "vertical": 0.04},
                                "source": "İdarenin izleme şartnamesi (2026/14), madde 7"}},
         "digest": "6afa7635116f1df0a50c02eba7406a42989499ea796d3614d038eb1fb3ac6d78",
         "marks": [{"name": "M1", "horizontal": 0.01, "vertical": -0.005, "speed": 0.0258, "state": "warning",
                    "exceeded": ["horizontal"]},
                   {"name": "K1", "horizontal": 0.0, "vertical": 0.0, "speed": 0.0, "state": "normal"}],
         "reviewer": {"role": "control", "title": "Harita Mühendisi", "name": "A. Yılmaz", "date": "2026-10-20",
                      "phrase": "checked", "signature": "wet"}},
        {"name": "Nisan incelemesi", "job": {"measured": "donem2", "design": "donem1"},
         "digest": "0" * 64, "marks": [{"name": "M1", "horizontal": 0.005, "vertical": -0.002}],
         "reviewer": {"role": "approver", "title": "Müdür", "name": "B. Kaya", "date": "2026-04-20", "phrase": "seen",
                      "signature": "electronic", "note": "Ek ölçü istendi.\nİkinci satır."}}]
    out["monitoring-reviews.json"] = json_text(reviewed).encode("utf-8")
    reviewed_data = document(reviewed)
    assert reviewed_data.count(b"\x67version\x18\xfd") == 1, "monitoring reviews are schema 253"
    out["monitoring-reviews.kcad"] = container(reviewed_data)
    out["broken/monitoring-reviews-in-schema-252.kcad"] = container(
        reviewed_data.replace(b"\x67version\x18\xfd", b"\x67version\x18\xfc"))
    for name, change in (
            ("digest-upper", lambda r: r[0].update({"digest": "A" * 64})),
            ("day-not-on-calendar", lambda r: r[1]["reviewer"].update({"date": "2026-02-30"})),
            ("threshold-without-source", lambda r: r[0]["job"]["thresholds"].update({"source": ""})),
            ("name-twice", lambda r: r[1].update({"name": "Temmuz incelemesi"}))):
        broken_reviewed = copy.deepcopy(reviewed)
        change(broken_reviewed["settings"]["monitoringReviews"])
        out[f"broken/monitoring-reviews-{name}.kcad"] = container(document(broken_reviewed))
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
    # The extension `kentos.plan-parts` (ADR 9255): a small zoning plan, each of its parts once, the header naming
    # `kentos.plan-parts`; without the name `planPart` is an unknown field, as on a block definition's object; a road
    # that is an area, a block that is a line and an unknown part are refused.
    planned = copy.deepcopy(minimal)
    planned["name"] = "İmar planı"
    at = lambda *ps: [{"x": 500000.0 + x, "y": 4400000.0 + y} for x, y in ps]
    planned["entities"] = [
        {"kind": "polygon", "id": 1, "layerId": "0", "attrs": {"PlanKimlik": "P1"}, "planPart": "boundary",
         "pts": at((0, 0), (200, 0), (200, 120), (0, 120))},
        {"kind": "polyline", "id": 2, "layerId": "0", "attrs": {"Genislik": "10"}, "planPart": "road",
         "pts": at((0, 60), (200, 60))},
        {"kind": "line", "id": 3, "layerId": "0", "attrs": {}, "planPart": "divider", **dict(zip("ab", at((120, 0), (120, 55))))},
        {"kind": "polygon", "id": 4, "layerId": "0", "attrs": {"Kullanim": "konut"}, "planPart": "block",
         "pts": at((0, 0), (120, 0), (120, 55), (0, 55))},
        {"kind": "polygon", "id": 5, "layerId": "0", "attrs": {"Kullanim": "park"}, "planPart": "area",
         "pts": at((0, 65), (80, 65), (80, 120), (0, 120))},
        {"kind": "polygon", "id": 6, "layerId": "0", "attrs": {}, "planPart": "edge",
         "pts": at((300, 0), (400, 0), (400, 60), (300, 60))}]
    planned["uids"] = [f"0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e{n}" for n in range(60, 66)]
    out["plan-parts.json"] = json_text(planned).encode("utf-8")
    planned_data = document(planned)
    out["plan-parts.kcad"] = container(planned_data, extensions=("kentos.plan-parts",))
    out["broken/plan-parts-without-extension.kcad"] = container(planned_data)
    for name, change in (
            ("road-on-an-area", lambda es: es[0].update({"planPart": "road"})),
            ("block-on-a-line", lambda es: es[2].update({"planPart": "block"})),
            ("unknown-part", lambda es: es[1].update({"planPart": "street"}))):
        broken_planned = copy.deepcopy(planned)
        change(broken_planned["entities"])
        data = document_unchecked(broken_planned)
        out[f"broken/plan-parts-{name}.kcad"] = container(data, extensions=("kentos.plan-parts",))
    broken_planned = copy.deepcopy(planned)
    broken_planned["blocks"] = [{"id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e66", "name": "YOL", "base": {"x": 0.0, "y": 0.0},
                                 "entities": [{"kind": "line", "id": 1, "layerId": "", "attrs": {}, "planPart": "road",
                                               "a": {"x": 0.0, "y": 0.0}, "b": {"x": 1.0, "y": 0.0}}]}]
    out["broken/plan-parts-in-a-block.kcad"] = container(document_unchecked(broken_planned),
                                                         extensions=("kentos.plan-parts",))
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
    # Schema 256 (docs/adr/9198): a node left out of the mobile clients; schema 255 refuses it, and `show` (the default,
    # never written) and an unknown word are refused.
    phone = copy.deepcopy(minimal)
    phone["name"] = "Mobilde"
    phone["layers"][0]["mobile"] = "hide"
    out["layer-mobile.json"] = json_text(phone).encode("utf-8")
    phone_data = document(phone)
    assert phone_data.count(b"\x67version\x19\x01\x00") == 1, "a node on the phone is schema 256"
    out["layer-mobile.kcad"] = container(phone_data)
    out["broken/layer-mobile-in-schema-255.kcad"] = container(
        phone_data.replace(b"\x67version\x19\x01\x00", b"\x67version\x18\xff"))
    assert phone_data.count(b"\x66mobile\x64hide") == 1
    for name, word in (("show", b"show"), ("unknown", b"nope")):
        out[f"broken/layer-mobile-{name}.kcad"] = container(
            phone_data.replace(b"\x66mobile\x64hide", b"\x66mobile\x64" + word))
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
    # Schema 209 (docs/adr/2840): the map's drawings' records with the version that drew each and the revision its
    # write made; schema 208 refuses them, a version 0 and a revision that is no whole number are refused.
    proven = load("map-drawing-provenance.json")
    proven_data = document(proven)
    assert proven_data.count(b"\x67version\x18\xd1") == 1, "a drawing's version and revision are schema 209"
    out["map-drawing-provenance.kcad"] = container(proven_data)
    out["broken/drawing-provenance-in-schema-208.kcad"] = container(
        proven_data.replace(b"\x67version\x18\xd1", b"\x67version\x18\xd0"))
    for name, change in (
            ("version-zero", lambda d: d["settings"]["road"]["drawings"][0].update({"version": 0})),
            ("revision-not-digits", lambda d: d["settings"]["road"]["drawings"][0].update({"revision": "7a"}))):
        broken_proven = copy.deepcopy(proven)
        change(broken_proven)
        out[f"broken/drawing-{name}.kcad"] = container(document(broken_proven))
    # Schema 188 (docs/adr/1200 §2): a map project's work structure: a GNSS campaign and an orthophoto with their
    # files, an approved design, a delivery package and a derivation of the GNSS point; schema 187 refuses the field, an architecture project's work structure, a layer in two items, a derivation from an
    # item without a file, an object in two derivations and a draft status written are refused.
    mapped = load("map-work.json")
    mapped_data = document(mapped)
    assert mapped_data.count(b"\x67version\x18\xbc") == 1, "a map's work structure is schema 188"
    out["map-work.kcad"] = container(mapped_data)
    out["broken/map-work-in-schema-187.kcad"] = container(
        mapped_data.replace(b"\x67version\x18\xbc", b"\x67version\x18\xbb"))
    for name, change in (
            ("not-map", lambda d: d["settings"].update({"cadWork": "architecture"})),
            ("shared-layer", lambda d: d["settings"]["mapWork"]["items"][2].update({"layers": ["gnss"]})),
            ("no-file-source", lambda d: d["settings"]["mapWork"]["derivations"][0].update({"source": "is-3"})),
            ("object-twice", lambda d: d["settings"]["mapWork"]["derivations"].append(
                {**d["settings"]["mapWork"]["derivations"][0], "id": "tr-2"})),
            ("draft-written", lambda d: d["settings"]["mapWork"]["items"][0].update({"status": "draft"}))):
        broken_work = copy.deepcopy(mapped)
        change(broken_work)
        data = document(broken_work)
        if name == "no-file-source":
            # A derivation from an item without a file is schema 206's (docs/adr/2080 §2): written in 205, refused.
            assert data.count(b"\x67version\x18\xce") == 1, "a derivation from an item without a file is schema 206"
            data = data.replace(b"\x67version\x18\xce", b"\x67version\x18\xcd")
        out[f"broken/map-work-{name}.kcad"] = container(data)
    # Schema 206 (docs/adr/2080): an approved design and an approved delivery with their stamps, a line derived from
    # the design (an item without a file); schema 205 refuses the stamp, and a stamp on an item not approved and one
    # that is no SHA-256 are refused.
    stamped = load("map-work-stamps.json")
    stamped_data = document(stamped)
    assert stamped_data.count(b"\x67version\x18\xce") == 1, "a map work's stamps are schema 206"
    out["map-work-stamps.kcad"] = container(stamped_data)
    out["broken/map-work-stamps-in-schema-205.kcad"] = container(
        stamped_data.replace(b"\x67version\x18\xce", b"\x67version\x18\xcd"))
    for name, change in (
            ("stamp-not-approved", lambda d: d["settings"]["mapWork"]["items"][3].update({"status": "review"})),
            ("stamp-not-sha", lambda d: d["settings"]["mapWork"]["items"][2].update({"approved": "A" * 64}))):
        broken_stamp = copy.deepcopy(stamped)
        change(broken_stamp)
        out[f"broken/map-work-{name}.kcad"] = container(document(broken_stamp))
    # Schema 210 (docs/adr/2880): the approved design keeps its object's digest, the list its stamp is the SHA-256 of;
    # schema 209 refuses the field, a list that does not give the stamp, one on an item with a file and one out of order
    # are refused.
    kept_objects = load("map-work-approved-objects.json")
    kept_objects_data = document(kept_objects)
    assert kept_objects_data.count(b"\x67version\x18\xd2") == 1, "an approval's objects are schema 210"
    out["map-work-approved-objects.kcad"] = container(kept_objects_data)
    out["broken/map-work-approved-objects-in-schema-209.kcad"] = container(
        kept_objects_data.replace(b"\x67version\x18\xd2", b"\x67version\x18\xd1"))

    def not_the_stamp(d):
        d["settings"]["mapWork"]["items"][2]["approvedObjects"][0][1] = "0" * 64

    def on_a_file(d):
        d["settings"]["mapWork"]["items"][2]["file"] = {"path": "/veri/tasarim.dxf", "revision": "1" * 64}

    def out_of_order(d):
        pairs = d["settings"]["mapWork"]["items"][2]["approvedObjects"]
        pairs.append([pairs[0][0], pairs[0][1]])

    for name, change in (("not-the-stamp", not_the_stamp), ("on-a-file", on_a_file), ("twice", out_of_order)):
        broken_objects = copy.deepcopy(kept_objects)
        change(broken_objects)
        out[f"broken/map-work-approved-objects-{name}.kcad"] = container(document(broken_objects))
    # Schema 211 (docs/adr/3280): the approval's objects' parts beside its list; schema 210 refuses the field, parts not
    # one to one with the list and a digest of 15 digits are refused.
    kept_parts = load("map-work-approved-parts.json")
    kept_parts_data = document(kept_parts)
    assert kept_parts_data.count(b"\x67version\x18\xd3") == 1, "an approval's parts are schema 211"
    out["map-work-approved-parts.kcad"] = container(kept_parts_data)
    out["broken/map-work-approved-parts-in-schema-210.kcad"] = container(
        kept_parts_data.replace(b"\x67version\x18\xd3", b"\x67version\x18\xd2"))

    def not_one_to_one(d):
        parts = d["settings"]["mapWork"]["items"][2]["approvedParts"]
        parts.append(list(parts[0]))

    def short_digest(d):
        d["settings"]["mapWork"]["items"][2]["approvedParts"][0][0] = "0" * 15

    for name, change in (("not-one-to-one", not_one_to_one), ("short-digest", short_digest)):
        broken_parts = copy.deepcopy(kept_parts)
        change(broken_parts)
        out[f"broken/map-work-approved-parts-{name}.kcad"] = container(document(broken_parts))
    # Schema 213 (docs/adr/3680): the approval's objects' values beside its list, each the text its digest is the
    # SHA-256 of (the drawing's own object, its JSON with sorted keys and no slot id); schema 212 refuses the field,
    # values not one to one with the list and a value whose SHA-256 is not the object's digest are refused.
    kept_values = copy.deepcopy(kept_parts)
    item = kept_values["settings"]["mapWork"]["items"][2]
    by_uid = dict(zip(kept_values["uids"], kept_values["entities"]))
    item["approvedValues"] = [json.dumps({k: v for k, v in by_uid[u].items() if k != "id"}, sort_keys=True,
                                         separators=(",", ":"), ensure_ascii=False) for u, _ in item["approvedObjects"]]
    assert all(hashlib.sha256(v.encode("utf-8")).hexdigest() == d for v, (_, d) in zip(item["approvedValues"],
                                                                                     item["approvedObjects"]))
    out["map-work-approved-values.json"] = json_text(kept_values).encode("utf-8")
    kept_values_data = document(kept_values)
    assert kept_values_data.count(b"\x67version\x18\xd5") == 1, "an approval's values are schema 213"
    out["map-work-approved-values.kcad"] = container(kept_values_data)
    out["broken/map-work-approved-values-in-schema-212.kcad"] = container(
        kept_values_data.replace(b"\x67version\x18\xd5", b"\x67version\x18\xd4"))

    def values_not_one_to_one(d):
        values = d["settings"]["mapWork"]["items"][2]["approvedValues"]
        values.append(values[0])

    def not_the_digest(d):
        values = d["settings"]["mapWork"]["items"][2]["approvedValues"]
        values[0] = values[0].replace("500010.0", "500011.0")

    for name, change in (("not-one-to-one", values_not_one_to_one), ("not-the-digest", not_the_digest)):
        broken_values = copy.deepcopy(kept_values)
        change(broken_values)
        out[f"broken/map-work-approved-values-{name}.kcad"] = container(document(broken_values))
    # Schema 247 (docs/adr/4880): a map work item's typed layers' profile (a data profile's name and its classes);
    # schema 246 refuses the field, an empty class list, a class given twice and a name with a space at its end too.
    profiled = copy.deepcopy(mapped)
    profiled["settings"]["mapWork"]["items"][0]["profile"] = {"name": "harita-varliklari",
                                                              "classes": ["kontrol-noktasi", "rogar"]}
    profiled["settings"]["mapWork"]["items"][2]["profile"] = {"name": "imar-plani"}
    out["map-work-profile.json"] = json_text(profiled).encode("utf-8")
    profiled_data = document(profiled)
    assert profiled_data.count(b"\x67version\x18\xf7") == 1, "an item's profile is schema 247"
    out["map-work-profile.kcad"] = container(profiled_data)
    out["broken/map-work-profile-in-schema-246.kcad"] = container(
        profiled_data.replace(b"\x67version\x18\xf7", b"\x67version\x18\xf6"))
    for name, change in (
            ("classes-empty", lambda p: p.update({"classes": []})),
            ("class-twice", lambda p: p.update({"classes": ["kontrol-noktasi", "kontrol-noktasi"]})),
            ("name-spaced", lambda p: p.update({"name": "harita-varliklari "}))):
        broken_profile = copy.deepcopy(profiled)
        change(broken_profile["settings"]["mapWork"]["items"][0]["profile"])
        out[f"broken/map-work-profile-{name}.kcad"] = container(document(broken_profile))
    # Schema 212 (docs/adr/3560): a pipe run profile kept as a drawing, its network a source; 211 knows neither.
    piped = document(load("map-pipe-profile.json"))
    assert piped.count(b"\x67version\x18\xd4") == 1, "a pipe run profile's drawing is schema 212"
    out["map-pipe-profile.kcad"] = container(piped)
    out["broken/pipe-profile-drawing-in-schema-211.kcad"] = container(
        piped.replace(b"\x67version\x18\xd4", b"\x67version\x18\xd3"))
    # Schema 193 (docs/adr/1201 §1): the items' files with their paths from the project file's folder (one inside it,
    # one beside it); schema 192 refuses the field, an absolute, a climbing and an empty relative path are refused.
    rel = load("map-work-relative.json")
    rel_data = document(rel)
    assert rel_data.count(b"\x67version\x18\xc1") == 1, "a map work file's relative path is schema 193"
    out["map-work-relative.kcad"] = container(rel_data)
    out["broken/map-work-relative-in-schema-192.kcad"] = container(
        rel_data.replace(b"\x67version\x18\xc1", b"\x67version\x18\xc0"))
    for name, value in (("absolute", "/veri/kampanya.nmea"), ("climbs", "veri/../../kampanya.nmea"), ("empty", "")):
        broken_rel = copy.deepcopy(rel)
        broken_rel["settings"]["mapWork"]["items"][0]["file"]["relative"] = value
        out[f"broken/map-work-relative-{name}.kcad"] = container(document(broken_rel))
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
    # Schema 132 (docs/adr/0735): a profile, a mapping of the same name after it and another mapping, their documents
    # as the folder's files hold them; schema 131 refuses them.
    carried = load("profile-files.json")
    pf = document(carried)
    assert pf.count(b"\x67version\x18\x84") == 1
    out["profile-files.kcad"] = container(pf)
    out["broken/profile-files-in-schema-131.kcad"] = container(pf.replace(b"\x67version\x18\x84", b"\x67version\x18\x83"))
    def carried_bad(name, change):
        d = copy.deepcopy(carried)
        change(d["settings"])
        out["broken/profile-files-" + name + ".kcad"] = container(document(d))
    carried_bad("empty", lambda s: s.update(profileFiles=[]))
    carried_bad("unknown-field", lambda s: s["profileFiles"][0].update(path="/kurum/peyzaj.profil.json"))
    carried_bad("kind", lambda s: s["profileFiles"][0].update(kind="Profil"))
    carried_bad("name", lambda s: s["profileFiles"][0].update(name="Peyzaj"))
    carried_bad("long-name", lambda s: s["profileFiles"][2].update(name="p" * 65))
    carried_bad("blank-text", lambda s: s["profileFiles"][1].update(text=" \n\u00a0"))
    carried_bad("twice", lambda s: s["profileFiles"].insert(1, dict(s["profileFiles"][0])))
    carried_bad("unsorted", lambda s: s["profileFiles"].reverse())
    carried_bad("mapping-first", lambda s: s["profileFiles"].insert(0, s["profileFiles"].pop(1)))
    # Schema 133 (docs/adr/0753): a bound layer's fields with what the table makes (a UUID, a time) and what they refer
    # to (a province by its name, the layer's own table without a label); schema 132 refuses them.
    columns = load("field-columns.json")
    fc = document(columns)
    assert fc.count(b"\x67version\x18\x85") == 1, "the bound columns are schema 133"
    out["field-columns.kcad"] = container(fc)
    out["broken/field-columns-in-schema-132.kcad"] = container(fc.replace(b"\x67version\x18\x85", b"\x67version\x18\x84"))
    def column_bad(name, index, change):
        d = copy.deepcopy(columns)
        change(d["layers"][0]["fields"][index])
        out["broken/field-columns-" + name + ".kcad"] = container(document(d))
    column_bad("made-blank", 0, lambda f: f["column"].update(made=" "))
    # A refers without its table (the writer would not write one): the valid file's map with the pair taken out.
    whole = cmap({"table": text("kbs.ilceler"), "column": text("id")})
    assert fc.count(whole) == 1
    out["broken/field-columns-refers-no-table.kcad"] = container(fc.replace(whole, cmap({"column": text("id")})))
    column_bad("refers-blank-label", 2, lambda f: f["column"]["refers"].update(label=""))
    # Schema 134 (docs/adr/0755): a database table's CHECKs (one left to the table) and unique constraints (one taking
    # NULLs as the same), a field whose list one of them gives, a GeoPackage's unnamed CHECK; schema 133 refuses them.
    held = load("table-constraints.json")
    tc = document(held)
    assert tc.count(b"\x67version\x18\x86") == 1, "the constraints are schema 134"
    out["table-constraints.kcad"] = container(tc)
    out["broken/table-constraints-in-schema-133.kcad"] = container(tc.replace(b"\x67version\x18\x86", b"\x67version\x18\x85"))
    def held_bad(name, change):
        d = copy.deepcopy(held)
        change(d)
        out["broken/table-constraints-" + name + ".kcad"] = container(document(d))
    held_bad("check-blank", lambda d: d["settings"]["sources"][0]["checks"][0].update(sql=" "))
    held_bad("unique-no-columns", lambda d: d["settings"]["sources"][0]["uniques"][1].update(columns=[]))
    held_bad("unique-column-twice", lambda d: d["settings"]["sources"][0]["uniques"][0].update(columns=["kod", "kod"]))
    held_bad("column-check-blank", lambda d: d["layers"][0]["fields"][3]["column"].update(check=""))
    # Schema 135 (docs/adr/0801): a CAD project drawn for a building; schema 134 refuses its work, a work KentOS does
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
    # Schema 162 (plan/road.md Y1.1): a road project, KentOS Yol's; schema 161 refuses the work.
    rd = document(load("road-work.json"))
    assert rd.count(b"\x67version\x18\xbf") == 1, "the road work is schema 162; the grades make it 191 (docs/adr/0977)"
    out["road-work.kcad"] = container(rd)
    # The work alone: the surfaces would be refused first (their key sorts before `cadWork`).
    bare = load("road-work.json")
    del bare["settings"]["road"]
    out["broken/road-work-in-schema-161.kcad"] = container(
        document(bare).replace(b"\x67version\x18\xa2", b"\x67version\x18\xa1"))
    # Schema 166 (docs/adr/0975 §2): a template's pavement and a volume's rule; schema 165 refuses them as unknown.
    pv = document(load("road-pavement.json"))
    assert pv.count(b"\x67version\x18\xbf") == 1, "the pavement is schema 166; the grades make it 191 (docs/adr/0977)"
    out["road-pavement.kcad"] = container(pv)
    out["broken/road-pavement-in-schema-165.kcad"] = container(pv.replace(b"\x67version\x18\xbf", b"\x67version\x18\xa5"))
    ruled = load("road-work.json")
    ruled["settings"]["road"]["volumes"][0]["rule"] = "roadGround"
    rd2 = document(ruled)
    assert rd2.count(b"\x67version\x18\xbf") == 1, "a volume's rule is schema 166; the grades make it 191 (docs/adr/0977)"
    out["broken/road-volume-rule-in-schema-165.kcad"] = container(rd2.replace(b"\x67version\x18\xbf", b"\x67version\x18\xa5"))
    # Schema 167 (docs/adr/0931 §2): a superelevation's axis of rotation; schema 166 refuses it as unknown.
    pivoted = load("road-work.json")
    pivoted["settings"]["road"]["superelevations"][0]["pivot"] = "insideEdge"
    pd = document(pivoted)
    assert pd.count(b"\x67version\x18\xbf") == 1, "the pivot is schema 167; the grades make it 191 (docs/adr/0977)"
    out["road-pivot.kcad"] = container(pd)
    out["broken/road-pivot-in-schema-166.kcad"] = container(pd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xa6"))
    # Schema 168 (docs/adr/0933 §3): a sample line set at the terrain's breaks, clipped, and a range with a curve
    # step; schema 167 refuses them as unknown.
    broke = load("road-work.json")
    sets = broke["settings"]["road"]["sections"]
    sets[0]["stations"] = {"method": "breaks", "from": 0.0, "to": 1000.0, "tolerance": 0.1, "most": 20.0, "geometry": True}
    sets[0]["clip"] = True
    sets[1]["stations"] = {"method": "range", "from": 0.0, "to": 500.0, "every": 20.0, "curve": 10.0}
    bd = document(broke)
    assert bd.count(b"\x67version\x18\xbf") == 1, "the breaks are schema 168; the grades make it 191 (docs/adr/0977)"
    out["road-section-breaks.kcad"] = container(bd)
    out["broken/road-section-breaks-in-schema-167.kcad"] = container(bd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xa7"))
    # Schema 169 (docs/adr/0934 §2): an earthwork volume corrected on a curve; schema 168 refuses it as unknown.
    curved = load("road-volume-curve.json")
    cd = document(curved)
    assert cd.count(b"\x67version\x18\xbf") == 1, "the curve correction is schema 169; the grades make it 191 (docs/adr/0977)"
    out["road-volume-curve.kcad"] = container(cd)
    out["broken/road-volume-curve-in-schema-168.kcad"] = container(cd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xa8"))
    # Schema 170 (docs/adr/0939): a corridor's vertical chord height and sampling check; schema 169 refuses them.
    sampled = load("road-corridor-sampling.json")
    sd = document(sampled)
    assert sd.count(b"\x67version\x18\xbf") == 1, "the corridor's sampling check is schema 170; the grades make it 191 (docs/adr/0977)"
    out["road-corridor-sampling.kcad"] = container(sd)
    out["broken/road-corridor-sampling-in-schema-169.kcad"] = container(sd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xa9"))
    # Schema 171 (docs/adr/0944): a mass haul diagram's unsuitable cut and barriers; schema 170 refuses them.
    sorting = load("road-haul-sorting.json")
    hd = document(sorting)
    assert hd.count(b"\x67version\x18\xbf") == 1, "the haul's unsuitable cut and barriers are schema 171; the grades make it 191 (docs/adr/0977)"
    out["road-haul-sorting.kcad"] = container(hd)
    out["broken/road-haul-sorting-in-schema-170.kcad"] = container(hd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xaa"))
    # Schema 172 (docs/adr/0946): a profile's crossings; schema 171 refuses them.
    crossed = load("road-profile-crossings.json")
    cd = document(crossed)
    assert cd.count(b"\x67version\x18\xbf") == 1, "a profile's crossings are schema 172; the grades make it 191 (docs/adr/0977)"
    out["road-profile-crossings.kcad"] = container(cd)
    out["broken/road-profile-crossings-in-schema-171.kcad"] = container(cd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xab"))
    # Schema 173 (docs/adr/0950): a volume's numbered approvals and their history; schema 172 refuses them.
    kept = load("road-volume-history.json")
    hd = document(kept)
    assert hd.count(b"\x67version\x18\xbf") == 1, "a volume's approval history is schema 173; the grades make it 191 (docs/adr/0977)"
    out["road-volume-history.kcad"] = container(hd)
    out["broken/road-volume-history-in-schema-172.kcad"] = container(hd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xac"))
    # Schema 174 (docs/adr/0954): a mass haul diagram's approved plan and its history; schema 173 refuses them.
    signed = load("road-haul-approval.json")
    sd = document(signed)
    assert sd.count(b"\x67version\x18\xbf") == 1, "a haul plan's approval is schema 174; the grades make it 191 (docs/adr/0977)"
    out["road-haul-approval.kcad"] = container(sd)
    out["broken/road-haul-approval-in-schema-173.kcad"] = container(sd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xad"))
    # Schema 175 (docs/adr/0955): a mass haul diagram's haul road network and its sites off the road; 174 refuses them.
    netted = load("road-haul-network.json")
    nd = document(netted)
    assert nd.count(b"\x67version\x18\xbf") == 1, "a haul road network is schema 175; the grades make it 191 (docs/adr/0977)"
    out["road-haul-network.kcad"] = container(nd)
    out["broken/road-haul-network-in-schema-174.kcad"] = container(nd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xae"))
    # Schema 176 (docs/adr/0957): a volume factor row's soil densities and source; schema 175 refuses them.
    dense = load("road-volume-states.json")
    dd = document(dense)
    assert dd.count(b"\x67version\x18\xbf") == 1, "a factor row's densities are schema 176; the grades make it 191 (docs/adr/0977)"
    out["road-volume-states.kcad"] = container(dd)
    out["broken/road-volume-states-in-schema-175.kcad"] = container(dd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xaf"))
    # Schema 177 (docs/adr/0958): a template side's cut and fill slope benches; schema 176 refuses them.
    benched = load("road-cut-benches.json")
    bd = document(benched)
    assert bd.count(b"\x67version\x18\xbf") == 1, "a template's slope benches are schema 177; the grades make it 191 (docs/adr/0977)"
    out["road-cut-benches.kcad"] = container(bd)
    out["broken/road-cut-benches-in-schema-176.kcad"] = container(bd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xb0"))
    # Schema 178 (docs/adr/0960): a corridor region's slope transition; schema 177 refuses it.
    eased = load("road-slope-transitions.json")
    ed = document(eased)
    assert ed.count(b"\x67version\x18\xbf") == 1, "a region's slope transition is schema 178; the grades make it 191 (docs/adr/0977)"
    out["road-slope-transitions.kcad"] = container(ed)
    out["broken/road-slope-transitions-in-schema-177.kcad"] = container(ed.replace(b"\x67version\x18\xbf", b"\x67version\x18\xb1"))
    # Schema 179 (docs/adr/0974): an earthwork volume on a grid and its cell; schema 178 refuses it.
    gridded = load("road-volume-grid.json")
    gd = document(gridded)
    assert gd.count(b"\x67version\x18\xbf") == 1, "a volume on a grid is schema 179; the grades make it 191 (docs/adr/0977)"
    out["road-volume-grid.kcad"] = container(gd)
    out["broken/road-volume-grid-in-schema-178.kcad"] = container(gd.replace(b"\x67version\x18\xbf", b"\x67version\x18\xb2"))
    # Schema 192 (docs/adr/0979): an alignment PI's ove; schema 191 refuses it as unknown.
    oved = load("road-ove.json")
    od = document(oved)
    assert od.count(b"\x67version\x18\xc0") == 1, "an ove is schema 192"
    out["road-ove.kcad"] = container(od)
    out["broken/road-ove-in-schema-191.kcad"] = container(od.replace(b"\x67version\x18\xc0", b"\x67version\x18\xbf"))
    # Schema 200 (docs/adr/0985): an alignment's design speed and a PI's own; schema 199 refuses them as unknown.
    sped = load("road-speed.json")
    sd = document(sped)
    assert sd.count(b"\x67version\x18\xc8") == 1, "a design speed is schema 200"
    out["road-speed.kcad"] = container(sd)
    out["broken/road-speed-in-schema-199.kcad"] = container(sd.replace(b"\x67version\x18\xc8", b"\x67version\x18\xc7"))
    # Schema 201 (docs/adr/1028): an alignment's places beyond its ends; schema 200 refuses them as unknown.
    placed = load("road-places.json")
    pd = document(placed)
    assert pd.count(b"\x67version\x18\xc9") == 1, "a place is schema 201"
    out["road-places.kcad"] = container(pd)
    out["broken/road-places-in-schema-200.kcad"] = container(pd.replace(b"\x67version\x18\xc9", b"\x67version\x18\xc8"))
    # Schema 202 (docs/adr/1029): a cloud record's vertical system; schema 201 refuses it as unknown.
    heighted = load("road-cloud-heights.json")
    hd = document(heighted)
    assert hd.count(b"\x67version\x18\xca") == 1, "a cloud's vertical system is schema 202"
    out["road-cloud-heights.kcad"] = container(hd)
    out["broken/road-cloud-heights-in-schema-201.kcad"] = container(hd.replace(b"\x67version\x18\xca", b"\x67version\x18\xc9"))
    # Schema 203 (docs/adr/1032): a cloud record's heights as the call said them; schema 202 refuses them as unknown.
    turned = load("road-cloud-turned.json")
    td = document(turned)
    assert td.count(b"\x67version\x18\xcb") == 1, "a cloud's turned heights are schema 203"
    out["road-cloud-turned.kcad"] = container(td)
    out["broken/road-cloud-turned-in-schema-202.kcad"] = container(td.replace(b"\x67version\x18\xcb", b"\x67version\x18\xca"))
    # Schema 204 (docs/adr/1041): a volume approval's sources and algorithm; schema 203 refuses them as unknown.
    sourced = load("road-approval-sources.json")
    ad = document(sourced)
    assert ad.count(b"\x67version\x18\xcc") == 1, "an approval's sources are schema 204"
    out["road-approval-sources.kcad"] = container(ad)
    out["broken/road-approval-sources-in-schema-203.kcad"] = container(ad.replace(b"\x67version\x18\xcc", b"\x67version\x18\xcb"))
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
    # Schema 246 (docs/adr/4740): a sheet's contour lines kept as a drawing with a layer among its sources, and drawing
    # again whole; schema 245 knows neither.
    sheeted = document(load("map-sheet-contours.json"))
    assert sheeted.count(b"\x67version\x18\xf6") == 1, "a sheet's contour drawing is schema 246"
    out["map-sheet-contours.kcad"] = container(sheeted)
    out["broken/sheet-contour-drawing-in-schema-245.kcad"] = container(
        sheeted.replace(b"\x67version\x18\xf6", b"\x67version\x18\xf5"))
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
    # Schema 191 (docs/adr/0977): a road project's grades as rise over run. A file of an older schema held them in
    # percent and its reader divides each by 100: each sample above, as the writer of its own schema wrote it, reads
    # as the drawing of today (`rewrite: false`); these are the samples of schemas 162 and 166–179.
    for name, version in (("road-work", b"\xa2"), ("road-pavement", b"\xa6"), ("road-pivot", b"\xa7"),
                          ("road-section-breaks", b"\xa8"), ("road-volume-curve", b"\xa9"),
                          ("road-corridor-sampling", b"\xaa"), ("road-haul-sorting", b"\xab"),
                          ("road-profile-crossings", b"\xac"), ("road-volume-history", b"\xad"),
                          ("road-haul-approval", b"\xae"), ("road-haul-network", b"\xaf"),
                          ("road-volume-states", b"\xb0"), ("road-cut-benches", b"\xb1"),
                          ("road-slope-transitions", b"\xb2"), ("road-volume-grid", b"\xb3")):
        ld = document(road_percent(load(f"{name}.json")))
        assert ld.count(b"\x67version\x18\xbf") == 1, f"{name} in percent is written as 191 before it is aged"
        out[f"{name}-percent.kcad"] = container(ld.replace(b"\x67version\x18\xbf", b"\x67version\x18" + version))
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
    # Schema 162 (plan/road.md Y2.2): the terrain surfaces were a road project's only; a map project's are refused
    # there (since schema 195 a map project's surfaces are written, nothing else of a road, docs/adr/1520).
    mp = load("road-work.json")
    mp["settings"]["cadWork"] = "map"
    mpd = document(mp)
    assert mpd.count(b"\x67version\x18\xc6") == 1, "a map project with a road's drawings is written as 198 (docs/adr/1720)"
    out["broken/road-settings-of-a-map-project.kcad"] = container(mpd.replace(b"\x67version\x18\xc6", b"\x67version\x18\xa2"))
    # Schema 162 (plan/road.md Y4, docs/adr/0902): a profile lies on an alignment of its own PIs, not a parallel axis.
    onp = load("road-work.json")
    onp["settings"]["road"]["profiles"][0]["alignment"] = "g-2"
    out["broken/road-profile-on-parallel-axis.kcad"] = container(document(onp))
    # Schema 162 (plan/road.md Y5, docs/adr/0903): a sample line set lies on an alignment of its own PIs and names a
    # template of the project.
    snp = load("road-work.json")
    snp["settings"]["road"]["sections"][1]["alignment"] = "g-2"
    out["broken/road-section-on-parallel-axis.kcad"] = container(document(snp))
    sut = load("road-work.json")
    sut["settings"]["road"]["sections"][0]["template"] = "tk-yok"
    out["broken/road-section-unknown-template.kcad"] = container(document(sut))
    # Schema 162 (plan/road.md Y6, docs/adr/0904): a superelevation schedule lies on an alignment of its own PIs.
    sup = load("road-work.json")
    sup["settings"]["road"]["superelevations"][1]["alignment"] = "g-2"
    out["broken/road-superelevation-on-parallel-axis.kcad"] = container(document(sup))
    # Schema 162 (plan/road.md Y7, docs/adr/0905): a corridor lies on an alignment of its own PIs.
    cor = load("road-work.json")
    cor["settings"]["road"]["corridors"][0]["alignment"] = "g-2"
    out["broken/road-corridor-on-parallel-axis.kcad"] = container(document(cor))
    # Schema 162 (plan/road.md Y8, docs/adr/0906): an earthwork volume names a corridor of the project.
    vol = load("road-work.json")
    vol["settings"]["road"]["volumes"][0]["corridor"] = "c-yok"
    out["broken/road-volume-unknown-corridor.kcad"] = container(document(vol))
    # Schema 162 (plan/road.md Y8, docs/adr/0906 §5): an approval's day is YYYY-MM-DD.
    apv = load("road-work.json")
    apv["settings"]["road"]["volumes"][1]["approved"]["at"] = "3 Kasım 2026"
    out["broken/road-volume-bad-approval-day.kcad"] = container(document(apv))
    # Schema 162 (plan/road.md Y13, docs/adr/0911 §1): a road drawing's stamps are 16 hex digits.
    drw = load("road-work.json")
    drw["settings"]["road"]["drawings"][0]["sources"][0]["digest"] = "0F1E2D3C4B5A6978"
    out["broken/road-drawing-bad-stamp.kcad"] = container(document(drw))
    # Schema 162 (plan/road.md Y9, docs/adr/0907): a mass haul diagram names an earthwork volume of the project.
    hau = load("road-work.json")
    hau["settings"]["road"]["hauls"][0]["volume"] = "v-yok"
    out["broken/road-haul-unknown-volume.kcad"] = container(document(hau))
    # Schema 162 (plan/road.md Y10.5, docs/adr/0908 §10): a sheet set lies on an alignment built from its PIs.
    sst = load("road-work.json")
    sst["settings"]["road"]["sheetSets"][0]["alignment"] = "g-2"
    sst["settings"]["road"]["sheetSets"][0].pop("profile")
    sst["settings"]["road"]["sheetSets"][0].pop("profileRevision")
    out["broken/road-sheet-set-on-parallel-axis.kcad"] = container(document(sst))
    # Schema 162 (plan/road.md Y11.1, docs/adr/0909 §1): a guardrail names a corridor of the project.
    grd = load("road-work.json")
    grd["settings"]["road"]["guardrails"][0]["corridor"] = "c-yok"
    out["broken/road-guardrail-unknown-corridor.kcad"] = container(document(grd))
    # Schema 162 (plan/road.md Y11.2, docs/adr/0909 §2): a culvert's skew is within ±90°.
    clv = load("road-work.json")
    clv["settings"]["road"]["culverts"][0]["skew"] = 90.0
    out["broken/road-culvert-right-angle.kcad"] = container(document(clv))
    # Schema 162 (plan/road.md Y11.3, docs/adr/0909 §3): a retaining wall's toe and stem fit its footing.
    wal = load("road-work.json")
    wal["settings"]["road"]["walls"][0]["shape"]["toe"] = 3.0
    out["broken/road-wall-toe-past-footing.kcad"] = container(document(wal))
    # Schema 162 (plan/road.md Y14, docs/adr/0927): a graded pad is graded to a terrain surface of the project.
    plt = load("road-work.json")
    plt["settings"]["road"]["platforms"][0]["surface"] = "t-yok"
    out["broken/road-platform-unknown-surface.kcad"] = container(document(plt))
    # Schema 162 (plan/road.md Y15, docs/adr/0928 §2): a surface's cloud record keeps no more points than it read.
    pcl = load("road-work.json")
    pcl["settings"]["road"]["surfaces"][0]["clouds"][0]["kept"] = 182401
    out["broken/road-surface-cloud-kept-past-read.kcad"] = container(document(pcl))
    # Schema 162 (plan/road.md Y18.6, docs/adr/0916 §6): a surface leaves a place out once.
    exc = load("road-work.json")
    exc["settings"]["road"]["surfaces"][0]["excluded"].append(dict(exc["settings"]["road"]["surfaces"][0]["excluded"][0]))
    out["broken/road-surface-excluded-twice.kcad"] = container(document(exc))
    # Schema 162 (plan/road.md Y11.4, docs/adr/0909 §4): a pay rule names an item of the book.
    pay = load("road-work.json")
    pay["settings"]["road"]["pay"]["rules"][0]["item"] = "Z-9"
    out["broken/road-pay-rule-unknown-item.kcad"] = container(document(pay))
    # Schema 162 (plan/road.md Y12.2, docs/adr/0910 §2): a junction's legs are alignments of their PIs.
    jun = load("road-work.json")
    jun["settings"]["road"]["junctions"][0]["legs"][1]["alignment"] = "g-2"
    out["broken/road-junction-on-parallel-axis.kcad"] = container(document(jun))
    # Schema 136 (docs/adr/0758): a layer's indexes, a key over two fields, a plain one and a key taking empty values as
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
    keyed_layer = load("layer-indexes.json")
    li = document(keyed_layer)
    assert li.count(b"\x67version\x18\x88") == 1, "the indexes are schema 136"
    out["layer-indexes.kcad"] = container(li)
    out["broken/layer-indexes-in-schema-135.kcad"] = container(li.replace(b"\x67version\x18\x88", b"\x67version\x18\x87"))

    def index_bad(name, change):
        d = copy.deepcopy(keyed_layer)
        change(d)
        out["broken/layer-indexes-" + name + ".kcad"] = container(document(d))
    written = opaque(keyed_layer["layers"][0]["indexes"])
    assert li.count(written) == 1
    out["broken/layer-indexes-empty.kcad"] = container(li.replace(written, opaque([])))
    index_bad("on-group", lambda d: d["layers"][1].update(indexes=[{"name": "Ad", "fields": ["Ad"]}]))
    index_bad("unknown-field", lambda d: d["layers"][0]["indexes"][1].update(fields=["Renk"]))
    index_bad("nulls-equal-plain", lambda d: d["layers"][0]["indexes"][1].update(nullsEqual=True))
    index_bad("default-written", lambda d: d["layers"][0]["indexes"][1].update(unique=False))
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
    # A raster showing a GeoPackage tile table (docs/adr/0627 §3): schema 103's; in schema 102 an unknown field; on an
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
    crs_payload = document(load("source-crs.json"))
    assert crs_payload.count(b"\x67version\x18\x62") == 1, "the source systems are schema 98"
    out["broken/source-crs-in-schema-97.kcad"] = container(crs_payload.replace(b"\x67version\x18\x62", b"\x67version\x18\x61"))

    def crs_broken(change):
        d = copy.deepcopy(load("source-crs.json"))
        change(d)
        return container(document(d))

    def recorded(d):
        return next(n for n in d["layers"] if "sourceCrs" in n)["sourceCrs"]

    out["broken/source-crs-unknown-field.kcad"] = crs_broken(lambda d: recorded(d).update(epoch=2005.0))
    out["broken/source-crs-on-group.kcad"] = crs_broken(lambda d: d["layers"].append(
        {"id": "grup", "name": "Grup", "type": "group", "visible": True, "locked": False, "expanded": True,
         "style": {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}, "children": [],
         "sourceCrs": dict(recorded(d))}))
    out["broken/source-crs-axis.kcad"] = crs_broken(lambda d: recorded(d).update(axisOrder="yx"))
    out["broken/source-crs-unit.kcad"] = crs_broken(lambda d: recorded(d).update(unit="foot"))
    out["broken/source-crs-local-srid.kcad"] = crs_broken(lambda d: recorded(d).update(srid=0))
    out["broken/source-crs-empty-name.kcad"] = crs_broken(lambda d: recorded(d).update(name=" "))
    out["broken/map-srid-own.kcad"] = crs_broken(lambda d: d["settings"].update(mapSrid=d["settings"]["srid"]))
    out["broken/map-srid-local.kcad"] = crs_broken(lambda d: d["settings"].update(srid=0))
    # Recorded time (docs/adr/0537): schema 90's; in schema 89 an unknown field; an end without a start, a field the
    # valid time holds.
    out["recorded-time.kcad"] = container(document(load("recorded-time.json")))
    rec_payload = document(load("recorded-time.json"))
    assert rec_payload.count(b"\x67version\x18\x5a") == 1, "the recorded time is schema 90"
    out["broken/recorded-time-in-schema-89.kcad"] = container(rec_payload.replace(b"\x67version\x18\x5a", b"\x67version\x18\x59"))

    def rec_broken(change):
        d = copy.deepcopy(load("recorded-time.json"))
        change(d)
        return container(document(d))

    def rec_time(d):
        return next(n for n in d["layers"] if n["id"] == "parsel")["time"]

    out["broken/recorded-time-end-only.kcad"] = rec_broken(lambda d: rec_time(d).pop("recordedStart"))
    out["broken/recorded-time-valid-field.kcad"] = rec_broken(lambda d: rec_time(d).update(recordedStart="gecerlilik_baslangic"))
    # The bound layers' bases (docs/adr/0538 §1): schema 91's; in schema 90 an unknown field; a base of no link, rows
    # out of order and rows not whole refused.
    out["source-bases.kcad"] = container(document(load("source-bases.json")))
    sb_payload = document(load("source-bases.json"))
    assert sb_payload.count(b"\x67version\x18\x5b") == 1, "the bases are schema 91"
    out["broken/source-bases-in-schema-90.kcad"] = container(sb_payload.replace(b"\x67version\x18\x5b", b"\x67version\x18\x5a"))

    def sb_broken(change):
        d = copy.deepcopy(load("source-bases.json"))
        change(d["settings"]["sourceBases"][0])
        return container(document(d))

    def sb_rows(b, f):
        raw = base64.b64decode(b["rows"])
        b["rows"] = base64.b64encode(f(raw)).decode()

    out["broken/source-bases-no-link.kcad"] = sb_broken(lambda b: b.update(source="kaynak-9"))
    out["broken/source-bases-out-of-order.kcad"] = sb_broken(lambda b: sb_rows(b, lambda r: r[32:64] + r[:32] + r[64:]))
    out["broken/source-bases-part-row.kcad"] = sb_broken(lambda b: sb_rows(b, lambda r: r[:-4]))
    # The bases' field records (docs/adr/0553 §1): schema 92's; in schema 91 an unknown field; a record cut short and a
    # record too many refused.
    out["source-field-bases.kcad"] = container(document(load("source-field-bases.json")))
    fb_payload = document(load("source-field-bases.json"))
    assert fb_payload.count(b"\x67version\x18\x5c") == 1, "the field records are schema 92"
    out["broken/source-field-bases-in-schema-91.kcad"] = container(fb_payload.replace(b"\x67version\x18\x5c", b"\x67version\x18\x5b"))

    def fb_broken(f):
        d = copy.deepcopy(load("source-field-bases.json"))
        b = d["settings"]["sourceBases"][0]
        b["fields"] = base64.b64encode(f(base64.b64decode(b["fields"]))).decode()
        return container(document(d))

    out["broken/source-field-bases-part-record.kcad"] = fb_broken(lambda r: r[:-3])
    out["broken/source-field-bases-extra-record.kcad"] = fb_broken(lambda r: r + r[:19])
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
    # A record without a geometry (docs/adr/0410 §2): schema 72's; in schema 71 an unknown kind.
    out["records.kcad"] = container(document(load("records.json")))
    records_payload = document(load("records.json"))
    assert records_payload.count(b"\x67version\x18\x48") == 1, "a record alone is schema 72"
    out["broken/record-in-schema-71.kcad"] = container(records_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))

    # The forms and a field's id are schema 72's (docs/adr/0401): in schema 71 an unknown field; an empty list, a
    # release whose body was changed after its digest, enforcing without a release, an unknown key, a tab in a group,
    # two fields with one key refused.
    payload = document(load("forms.json"))
    assert payload.count(b"\x67version\x18\x48") == 1
    out["broken/forms-in-schema-71.kcad"] = container(payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))

    def forms_broken(change):
        d = copy.deepcopy(load("forms.json"))
        change(d)
        return container(document(d))

    def keyed_only(d):
        d["settings"].pop("forms")

    keyed = copy.deepcopy(load("forms.json"))
    keyed_only(keyed)
    keyed_payload = document(keyed)
    assert keyed_payload.count(b"\x67version\x18\x48") == 1, "a field's id alone is schema 72"
    out["broken/field-id-in-schema-71.kcad"] = container(keyed_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    # A date and time field alone is schema 72's (docs/adr/0412 §4).
    def unretired(d):
        """The sample without its retired value and its policies: another rule of schema 72 alone."""
        d["layers"][0]["fields"] = [f for f in d["layers"][0]["fields"] if "split" not in f and "merge" not in f]
        for f in d["layers"][0]["fields"]:
            if "values" in f:
                f["values"] = [c for c in f["values"] if not c.get("retired")]

    timed = copy.deepcopy(load("forms.json"))
    timed["settings"].pop("forms")
    timed["layers"][0]["fields"] = [f for f in timed["layers"][0]["fields"] if f["kind"] == "datetime"]
    timed["layers"][0].pop("tableStyles")
    timed["layers"][0].pop("subtypes")
    timed["layers"][0].pop("contingents")
    unretired(timed)
    timed_payload = document(timed)
    assert timed_payload.count(b"\x67version\x18\x48") == 1, "a date and time field alone is schema 72"
    out["broken/field-datetime-in-schema-71.kcad"] = container(timed_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    # A retired value alone is schema 72's (docs/adr/0418).
    aged = copy.deepcopy(load("forms.json"))
    aged["settings"].pop("forms")
    aged["layers"][0].pop("tableStyles")
    aged["layers"][0].pop("subtypes")
    aged["layers"][0].pop("contingents")
    aged["layers"][0]["fields"] = [{k: v for k, v in f.items() if k != "id"} for f in aged["layers"][0]["fields"]
                                   if f["kind"] not in ("datetime", "time") and not f.get("multiple")]
    aged["layers"][0]["fields"] = [f for f in aged["layers"][0]["fields"] if "split" not in f and "merge" not in f]
    aged_payload = document(aged)
    assert aged_payload.count(b"\x67version\x18\x48") == 1, "a retired value alone is schema 72"
    out["broken/value-retired-in-schema-71.kcad"] = container(aged_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    # A field's split and merge policies alone are schema 72's (docs/adr/0419).
    shared = copy.deepcopy(load("forms.json"))
    shared["settings"].pop("forms")
    shared["layers"][0].pop("tableStyles")
    shared["layers"][0].pop("subtypes")
    shared["layers"][0].pop("contingents")
    shared["layers"][0]["fields"] = [{k: v for k, v in f.items() if k != "id"} for f in shared["layers"][0]["fields"]
                                     if f["kind"] not in ("datetime", "time") and not f.get("multiple")]
    for f in shared["layers"][0]["fields"]:
        if "values" in f:
            f["values"] = [c for c in f["values"] if not c.get("retired")]
    shared_payload = document(shared)
    assert shared_payload.count(b"\x67version\x18\x48") == 1, "the policies alone are schema 72"
    out["broken/field-split-in-schema-71.kcad"] = container(shared_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))

    # A layer's table rules alone are schema 72's (docs/adr/0413 §3).
    styled = copy.deepcopy(load("forms.json"))
    styled["settings"].pop("forms")
    styled["layers"][0]["fields"] = [{k: v for k, v in f.items() if k != "id"} for f in styled["layers"][0]["fields"]
                                     if f["kind"] not in ("datetime", "time") and not f.get("multiple")]
    unretired(styled)
    styled["layers"][0].pop("subtypes")
    styled["layers"][0].pop("contingents")
    styled_payload = document(styled)
    assert styled_payload.count(b"\x67version\x18\x48") == 1, "a table's rules alone are schema 72"
    out["broken/table-styles-in-schema-71.kcad"] = container(styled_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    # A layer's subtypes alone are schema 72's (docs/adr/0422 §4).
    kinds = copy.deepcopy(load("forms.json"))
    kinds["settings"].pop("forms")
    kinds["layers"][0].pop("tableStyles")
    kinds["layers"][0].pop("contingents")
    kinds["layers"][0]["fields"] = [{k: v for k, v in f.items() if k != "id"} for f in kinds["layers"][0]["fields"]
                                    if f["kind"] not in ("datetime", "time") and "split" not in f]
    for f in kinds["layers"][0]["fields"]:
        if "values" in f:
            f["values"] = [c for c in f["values"] if not c.get("retired")]
        f.pop("multiple", None)
        if f["name"] == "Kullanım":
            f["default"] = "konut"
    kinds_payload = document(kinds)
    assert kinds_payload.count(b"\x67version\x18\x48") == 1, "the subtypes alone are schema 72"
    out["broken/subtypes-in-schema-71.kcad"] = container(kinds_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    # A layer's value groups alone are schema 72's (docs/adr/0423 §4).
    grouped = copy.deepcopy(kinds)
    grouped["layers"][0].pop("subtypes")
    grouped["layers"][0]["contingents"] = [{"name": "Durum ve sınıf", "fields": ["Durum", "Sınıf"],
                                            "rows": [{"cells": [{"kind": "code", "code": "iyi"}, {"kind": "any"}]}]}]
    grouped_payload = document(grouped)
    assert grouped_payload.count(b"\x67version\x18\x48") == 1, "the value groups alone are schema 72"
    out["broken/contingents-in-schema-71.kcad"] = container(
        grouped_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    out["broken/contingents-unfit.kcad"] = forms_broken(
        lambda d: d["layers"][0]["contingents"][0]["rows"].append({"cells": [{"kind": "code", "code": "yok"}, {"kind": "any"}]}))
    out["broken/contingents-empty-row-list.kcad"] = forms_broken(lambda d: d["layers"][0]["contingents"][0].update(rows=[]))
    out["broken/subtypes-unfit.kcad"] = forms_broken(lambda d: d["layers"][0]["subtypes"]["types"].append({"code": "yok"}))
    out["broken/subtypes-sorter-many.kcad"] = forms_broken(lambda d: d["layers"][0]["subtypes"].update(field="Kullanım"))
    form = lambda d: d["settings"]["forms"][0]  # noqa: E731
    out["broken/forms-empty.kcad"] = forms_broken(lambda d: d["settings"].update(forms=[]))
    out["broken/forms-digest.kcad"] = forms_broken(lambda d: form(d)["releases"][0]["body"].update(revision=9))
    out["broken/forms-enforce-unreleased.kcad"] = forms_broken(lambda d: form(d).pop("releases"))
    out["broken/forms-unknown-field.kcad"] = forms_broken(lambda d: form(d).update(color="#FF0000"))
    out["broken/forms-tab-in-group.kcad"] = forms_broken(
        lambda d: form(d)["draft"]["items"][1]["items"][0]["items"].append({"type": "tab", "id": "ic", "label": "İç", "items": []}))
    out["broken/field-id-twice.kcad"] = forms_broken(lambda d: d["layers"][0]["fields"][2].update(id="kat-sayisi"))
    # docs/adr/0408 §1, 0409 §1: several values only on a text field.
    out["broken/field-multiple-number.kcad"] = forms_broken(lambda d: d["layers"][0]["fields"][1].update(multiple=True))
    # The project's value lists and a field's link are schema 72's (docs/adr/0430): in schema 71 an unknown field; an
    # empty list, a list both coded and ranged, two lists of one id refused.
    out["domains.kcad"] = container(document(load("domains.json")))
    listed = copy.deepcopy(load("domains.json"))
    listed["layers"][0]["fields"] = [{k: v for k, v in f.items() if k not in ("id", "domain")}
                                     for f in listed["layers"][0]["fields"]]
    for f in listed["layers"][0]["fields"]:
        if "values" in f:
            f["values"] = [c for c in f["values"] if not c.get("retired")]
    listed_payload = document(listed)
    assert listed_payload.count(b"\x67version\x18\x48") == 1, "the value lists alone are schema 72"
    out["broken/domains-in-schema-71.kcad"] = container(listed_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))

    def domains_broken(change):
        d = copy.deepcopy(load("domains.json"))
        change(d)
        return container(document(d))

    out["broken/domains-empty.kcad"] = domains_broken(lambda d: d["settings"].update(domains=[]))
    out["broken/domains-coded-and-ranged.kcad"] = domains_broken(lambda d: d["settings"]["domains"][0].update(min="1"))
    out["broken/domains-id-twice.kcad"] = domains_broken(lambda d: d["settings"]["domains"][1].update(id="durum"))
    out["broken/domains-unknown-key.kcad"] = domains_broken(lambda d: d["settings"]["domains"][0].update(color="#FF0000"))
    # Each of schema 72's keys alone picks schema 72 (docs/adr/0430, 0405, 0438; the ek of docs/adr/0265 §2 in docs/adr/0558's
    # 21 Ekim fix): the project's value lists, a field's link to a list, the project's relations and a range's left-out upper
    # end, none beside a form, a field id or another of its kind. The Rust writer once chose an older schema for them and the
    # drawing could not be read back; each file is the sample the carriage test (kentos-kcad `carriage`) writes alone, and
    # in schema 71 each is an unknown field.
    for alone in ("domains-alone", "field-domain-alone", "relations-alone", "field-max-exclusive"):
        out[f"{alone}.kcad"] = container(document(load(f"{alone}.json")))
        alone_payload = document(load(f"{alone}.json"))
        assert alone_payload.count(b"\x67version\x18\x48") == 1, f"{alone} alone is schema 72"
        out[f"broken/{alone}-in-schema-71.kcad"] = container(alone_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    # A layer's record rules and its fields' unique, left-out ends, unit and values' descriptions and days are schema
    # 72's (docs/adr/0438): in schema 71 unknown; an empty rule list, a rule on a field the layer lacks, a rule twice,
    # `unique: false` and a day that is no date refused.
    out["layer-rules.kcad"] = container(document(load("layer-rules.json")))

    def rules_broken(change):
        d = copy.deepcopy(load("layer-rules.json"))
        change(d)
        return container(document(d))

    plain_rules = copy.deepcopy(load("layer-rules.json"))
    plain_rules["layers"][0]["fields"] = [{k: v for k, v in f.items()
                                           if k not in ("unique", "minExclusive", "maxExclusive", "unit")}
                                          for f in plain_rules["layers"][0]["fields"]]
    for f in plain_rules["layers"][0]["fields"]:
        for c in f.get("values", []):
            for k in ("description", "from", "until"):
                c.pop(k, None)
    rules_payload = document(plain_rules)
    assert rules_payload.count(b"\x67version\x18\x48") == 1, "the rules alone are schema 72"
    out["broken/layer-rules-in-schema-71.kcad"] = container(
        rules_payload.replace(b"\x67version\x18\x48", b"\x67version\x18\x47"))
    out["broken/layer-rules-empty.kcad"] = rules_broken(lambda d: d["layers"][0].update(rules=[]))
    out["broken/layer-rules-unknown-field.kcad"] = rules_broken(
        lambda d: d["layers"][0]["rules"][0].update(fields=["Yok"]))
    out["broken/layer-rules-id-twice.kcad"] = rules_broken(
        lambda d: d["layers"][0]["rules"][1].update(id=d["layers"][0]["rules"][0]["id"]))
    out["broken/layer-rules-unknown-key.kcad"] = rules_broken(
        lambda d: d["layers"][0]["rules"][0].update(severity="hard"))
    out["broken/field-unit-on-text.kcad"] = rules_broken(lambda d: d["layers"][0]["fields"][0].update(unit="m"))
    out["broken/field-value-day.kcad"] = rules_broken(
        lambda d: d["layers"][0]["fields"][0]["values"][0].update(until="2026-02-30"))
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
    of the drawing or a block has a plane's Z or a curve's Zs (ADR 9407 decision 18), `kentos.plan-parts` when an object
    of the drawing is a part of its zoning plan or the project says how its plan is worked out (ADR 9255)."""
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
                                      or any(zs in e for _, zs in CURVE_ZS.get(e["kind"], ())) for e in flat) else ())
            + (("kentos.plan-parts",) if any("planPart" in e for e in content["entities"])
               or (content["settings"].get("zoningPlan") or {}).get("design") else ()))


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
