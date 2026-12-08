"""Writes fixtures/data/v1/oturum.gpkg, fixtures/data/v1/oturum-kot.gpkg (tables with Zs, a table of texts among them,
docs/adr/9407 decision 28) and fixtures/commands/v1/cad.layers.session.json: the shared cases of
`cad.layers.session` v1 (docs/adr/9103 §3). The GeoPackage is written here with sqlite3 (OGC 12-128r19: its tables,
the `GP` blobs with little-endian WKB, the R*Tree index and its triggers of §F.3, edition 1.3), and every expectation
is worked out here from the contract's rules (crates/shared/commands/src/gis/cad_layers_session.rs): the refusals and
their order, what a layer would write, what a save writes to the table and takes out of the drawing, letting go,
closing, a row taken as an object of the layer, a table that refuses (a NOT NULL field, a CHECK) and the drawing kept
then. No KentOS code is used. The desktop (crates/native/application/tests/all/fixtures) runs them.

Every case writes to its own copy of the GeoPackage (`$tmp:oturum/N.gpkg`) and adds its data layer itself
(`cad.layers.data`), so no case sees another's writes.

    python3 scripts/fixtures/layer_session_command_cases.py           # writes both files
    python3 scripts/fixtures/layer_session_command_cases.py --check   # compares the cases with the ones on disk
"""
import json
import sqlite3
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GPKG = ROOT / "fixtures/data/v1/oturum.gpkg"
OUT = ROOT / "fixtures/commands/v1/cad.layers.session.json"
SOURCE = "$fixture:data/v1/oturum.gpkg"
COMMAND = "cad.layers.session"

MAHALLE = ["Çınar", "İnönü", "Işıklar", "Şehitler"]
KULLANIM = ["Konut", "Park", "Ticaret"]
X0, Y0, CELL = 600000.0, 4410000.0, 40.0
FIELDS = ["ada", "parsel", "mahalle", "kullanim", "alan"]
LAYER_FIELDS = [
    {"name": "ada", "kind": "integer"},
    {"name": "parsel", "kind": "integer"},
    {"name": "mahalle", "kind": "text"},
    {"name": "kullanim", "kind": "text"},
    {"name": "alan", "kind": "decimal"},
]


def rows():
    """The table's 10 rows: key, ada, parsel, mahalle, kullanim (some NULL), alan, the square's corner and side."""
    out = []
    for i in range(10):
        side = 20.0 + i
        out.append({
            "fid": i + 1,
            "ada": 200 + i // 5,
            "parsel": i % 5 + 1,
            "mahalle": MAHALLE[i % 4],
            "kullanim": KULLANIM[i % 3] if i % 4 != 3 else None,
            "alan": side * side,
            "x": X0 + (i % 5) * CELL,
            "y": Y0 + (i // 5) * CELL,
            "side": side,
        })
    return out


ROWS = rows()
BY_KEY = {r["fid"]: r for r in ROWS}


def corners(x, y, s):
    return [(x, y), (x + s, y), (x + s, y + s), (x, y + s)]


def gp_polygon(ring, zs=None):
    """A ring as a GeoPackage blob: `GP`, version 0, flags (little-endian, envelope [minx, maxx, miny, maxy]), SRS
    5256, then the little-endian WKB polygon, closed; with `zs` an ISO WKB Polygon Z (1003), a Z for each vertex."""
    if zs is None:
        closed = ring + [ring[0]]
        wkb = struct.pack("<BII", 1, 3, 1) + struct.pack("<I", len(closed)) + b"".join(struct.pack("<dd", *p) for p in closed)
    else:
        closed = [(x, y, z) for (x, y), z in zip(ring, zs)]
        closed.append(closed[0])
        wkb = struct.pack("<BII", 1, 1003, 1) + struct.pack("<I", len(closed)) + b"".join(struct.pack("<ddd", *p) for p in closed)
    xs, ys = [p[0] for p in ring], [p[1] for p in ring]
    header = b"GP" + bytes([0, 0b00000011]) + struct.pack("<i", 5256) + struct.pack("<dddd", min(xs), max(xs), min(ys), max(ys))
    return header + wkb


# §F.3's triggers, GeoPackage 1.3: the index follows every write of the geometry column.
TRIGGERS = """
CREATE TRIGGER rtree_parseller_geom_insert AFTER INSERT ON parseller
  WHEN (new.geom NOT NULL AND NOT ST_IsEmpty(NEW.geom))
BEGIN
  INSERT OR REPLACE INTO rtree_parseller_geom VALUES (NEW.fid, ST_MinX(NEW.geom), ST_MaxX(NEW.geom), ST_MinY(NEW.geom), ST_MaxY(NEW.geom));
END;
CREATE TRIGGER rtree_parseller_geom_update1 AFTER UPDATE OF geom ON parseller
  WHEN OLD.fid = NEW.fid AND (NEW.geom NOTNULL AND NOT ST_IsEmpty(NEW.geom))
BEGIN
  INSERT OR REPLACE INTO rtree_parseller_geom VALUES (NEW.fid, ST_MinX(NEW.geom), ST_MaxX(NEW.geom), ST_MinY(NEW.geom), ST_MaxY(NEW.geom));
END;
CREATE TRIGGER rtree_parseller_geom_update2 AFTER UPDATE OF geom ON parseller
  WHEN OLD.fid = NEW.fid AND (NEW.geom ISNULL OR ST_IsEmpty(NEW.geom))
BEGIN
  DELETE FROM rtree_parseller_geom WHERE id = OLD.fid;
END;
CREATE TRIGGER rtree_parseller_geom_update3 AFTER UPDATE ON parseller
  WHEN OLD.fid != NEW.fid AND (NEW.geom NOTNULL AND NOT ST_IsEmpty(NEW.geom))
BEGIN
  DELETE FROM rtree_parseller_geom WHERE id = OLD.fid;
  INSERT OR REPLACE INTO rtree_parseller_geom VALUES (NEW.fid, ST_MinX(NEW.geom), ST_MaxX(NEW.geom), ST_MinY(NEW.geom), ST_MaxY(NEW.geom));
END;
CREATE TRIGGER rtree_parseller_geom_update4 AFTER UPDATE ON parseller
  WHEN OLD.fid != NEW.fid AND (NEW.geom ISNULL OR ST_IsEmpty(NEW.geom))
BEGIN
  DELETE FROM rtree_parseller_geom WHERE id IN (OLD.fid, NEW.fid);
END;
CREATE TRIGGER rtree_parseller_geom_delete AFTER DELETE ON parseller
  WHEN old.geom NOT NULL
BEGIN
  DELETE FROM rtree_parseller_geom WHERE id = OLD.fid;
END;
"""


# A GeoPackage's own tables (OGC 12-128r19 §1.1), the systems it names first.
META = """
        PRAGMA application_id = 1196444487;
        PRAGMA user_version = 10300;
        CREATE TABLE gpkg_spatial_ref_sys (srs_name TEXT NOT NULL, srs_id INTEGER PRIMARY KEY, organization TEXT NOT NULL,
            organization_coordsys_id INTEGER NOT NULL, definition TEXT NOT NULL, description TEXT);
        INSERT INTO gpkg_spatial_ref_sys VALUES ('Undefined cartesian SRS', -1, 'NONE', -1, 'undefined', NULL),
            ('Undefined geographic SRS', 0, 'NONE', 0, 'undefined', NULL),
            ('WGS 84 geodetic', 4326, 'EPSG', 4326, 'GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563]],PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433]]', NULL),
            ('TUREF / TM36', 5256, 'EPSG', 5256, 'PROJCS["TUREF / TM36",GEOGCS["TUREF",DATUM["Turkish_National_Reference_Frame",SPHEROID["GRS 1980",6378137,298.257222101]],PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],PARAMETER["latitude_of_origin",0],PARAMETER["central_meridian",36],PARAMETER["scale_factor",1],PARAMETER["false_easting",500000],PARAMETER["false_northing",0],UNIT["metre",1]]', NULL);
        CREATE TABLE gpkg_contents (table_name TEXT NOT NULL PRIMARY KEY, data_type TEXT NOT NULL, identifier TEXT UNIQUE,
            description TEXT DEFAULT '', last_change DATETIME NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
            min_x DOUBLE, min_y DOUBLE, max_x DOUBLE, max_y DOUBLE, srs_id INTEGER);
        CREATE TABLE gpkg_geometry_columns (table_name TEXT NOT NULL, column_name TEXT NOT NULL,
            geometry_type_name TEXT NOT NULL, srs_id INTEGER NOT NULL, z TINYINT NOT NULL, m TINYINT NOT NULL,
            CONSTRAINT pk_geom_cols PRIMARY KEY (table_name, column_name));
        CREATE TABLE gpkg_extensions (table_name TEXT, column_name TEXT, extension_name TEXT NOT NULL,
            definition TEXT NOT NULL, scope TEXT NOT NULL);
"""


def write_gpkg():
    GPKG.parent.mkdir(parents=True, exist_ok=True)
    if GPKG.exists():
        GPKG.unlink()
    db = sqlite3.connect(GPKG)
    db.executescript(
        META + """        CREATE TABLE parseller (fid INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, geom POLYGON, ada INTEGER NOT NULL,
            parsel INTEGER, mahalle TEXT, kullanim TEXT, alan DOUBLE CHECK (alan IS NULL OR alan > 0));
        CREATE VIRTUAL TABLE rtree_parseller_geom USING rtree(id, minx, maxx, miny, maxy);
        """
    )
    for r in ROWS:
        ring = corners(r["x"], r["y"], r["side"])
        db.execute(
            "INSERT INTO parseller (fid, geom, ada, parsel, mahalle, kullanim, alan) VALUES (?, ?, ?, ?, ?, ?, ?)",
            (r["fid"], gp_polygon(ring), r["ada"], r["parsel"], r["mahalle"], r["kullanim"], r["alan"]),
        )
        db.execute("INSERT INTO rtree_parseller_geom VALUES (?, ?, ?, ?, ?)",
                   (r["fid"], r["x"], r["x"] + r["side"], r["y"], r["y"] + r["side"]))
    xs = [r["x"] for r in ROWS] + [r["x"] + r["side"] for r in ROWS]
    ys = [r["y"] for r in ROWS] + [r["y"] + r["side"] for r in ROWS]
    db.execute("INSERT INTO gpkg_contents (table_name, data_type, identifier, last_change, min_x, min_y, max_x, max_y, srs_id) "
               "VALUES ('parseller', 'features', 'parseller', '2026-11-21T00:00:00.000Z', ?, ?, ?, ?, 5256)",
               (min(xs), min(ys), max(xs), max(ys)))
    db.execute("INSERT INTO gpkg_geometry_columns VALUES ('parseller', 'geom', 'POLYGON', 5256, 0, 0)")
    db.execute("INSERT INTO gpkg_extensions VALUES ('parseller', 'geom', 'gpkg_rtree_index', "
               "'http://www.geopackage.org/spec120/#extension_rtree', 'write-only')")
    # The triggers after the rows: this script has no ST_ functions; the program that writes the file has them.
    db.executescript(TRIGGERS)
    db.commit()
    db.close()


# Areas with Zs (docs/adr/9407 decision 28, docs/adr/0584 §2): `kotlu`'s column takes Z always (z = 1), `serbest`'s
# as each row has it (z = 2), its first row with Zs and its second without. A table: its rows' key, name, ring, Zs.
KOT = ROOT / "fixtures/data/v1/oturum-kot.gpkg"
KOT_SOURCE = "$fixture:data/v1/oturum-kot.gpkg"
KOT_TABLES = {
    "kotlu": (1, [(1, "Birinci", corners(600000.0, 4410000.0, 20.0), [1040.25, 1040.5, 1041.0, 1040.75]),
                  (2, "İkinci", corners(600040.0, 4410000.0, 20.0), [1042.0, 1042.0, 1042.5, 1042.5])]),
    "serbest": (2, [(1, "Kotlu", corners(600000.0, 4410040.0, 20.0), [1043.25, 1043.5, 1044.0, 1043.75]),
                    (2, "Kotsuz", corners(600040.0, 4410040.0, 20.0), None)]),
}

# Texts with Zs (docs/adr/9407 decision 28, docs/adr/9114 §4): `yazilar`'s column takes Z always (z = 1); a row: its
# key, words, place, Z. Each is 2.5 m high, straight, on the left of its baseline, of width 1.
KOT_TEXTS = [(1, "Ada 101", (600000.0, 4410080.0), 1043.25), (2, "Ada 102", (600020.0, 4410080.0), 1043.5)]
TEXT_MAP = {"text": "metin", "height": "yukseklik", "angle": "aci", "align": "hiza", "width": "genislik"}
TEXT_FIELDS = [{"name": "metin", "kind": "text"}, {"name": "yukseklik", "kind": "decimal"},
               {"name": "aci", "kind": "decimal"}, {"name": "hiza", "kind": "text"},
               {"name": "genislik", "kind": "decimal"}]


# Lines with measures (docs/adr/0584 §2: Z's three rules hold for M; plan/geometri.md GM-37): `olculu`'s column takes M
# always (m = 1), `cizgiler`'s none (m = 0). A table: its rows' key, name, path, measures (none: without).
M_TABLES = {
    "olculu": (1, [(1, "Rota", [(600000.0, 4410120.0), (600030.0, 4410120.0), (600030.0, 4410150.0)],
                    [0.0, 30.0, 60.0])]),
    "cizgiler": (0, [(1, "Düz", [(600040.0, 4410120.0), (600070.0, 4410120.0)], None)]),
}


def gp_line(path, ms=None):
    """A path as a GeoPackage blob: `GP`, version 0, flags (little-endian, no envelope), SRS 5256, then the
    little-endian WKB line string; with `ms` an ISO WKB LineString M (2002), an M for each vertex."""
    if ms is None:
        wkb = struct.pack("<BII", 1, 2, len(path)) + b"".join(struct.pack("<dd", *p) for p in path)
    else:
        wkb = struct.pack("<BII", 1, 2002, len(path)) + b"".join(
            struct.pack("<ddd", x, y, m) for (x, y), m in zip(path, ms))
    return b"GP" + bytes([0, 0b00000001]) + struct.pack("<i", 5256) + wkb


def gp_point(x, y, z=None):
    """A point as a GeoPackage blob: `GP`, version 0, flags (little-endian, no envelope), SRS 5256, then the
    little-endian WKB point; with `z` an ISO WKB Point Z (1001)."""
    wkb = struct.pack("<BIdd", 1, 1, x, y) if z is None else struct.pack("<BIddd", 1, 1001, x, y, z)
    return b"GP" + bytes([0, 0b00000001]) + struct.pack("<i", 5256) + wkb


def write_kot_gpkg():
    """The tables of KOT_TABLES, each with its key, `geom` and `ad`; no spatial index (none is needed to read a row by
    its key)."""
    if KOT.exists():
        KOT.unlink()
    db = sqlite3.connect(KOT)
    db.executescript(META)
    for table, (z, rs) in KOT_TABLES.items():
        db.execute(f"CREATE TABLE {table} (fid INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, geom POLYGON, ad TEXT)")
        for fid, ad, ring, zs in rs:
            db.execute(f"INSERT INTO {table} (fid, geom, ad) VALUES (?, ?, ?)", (fid, gp_polygon(ring, zs), ad))
        xs = [p[0] for _, _, ring, _ in rs for p in ring]
        ys = [p[1] for _, _, ring, _ in rs for p in ring]
        db.execute("INSERT INTO gpkg_contents (table_name, data_type, identifier, last_change, min_x, min_y, max_x, "
                   "max_y, srs_id) VALUES (?, 'features', ?, '2026-12-04T00:00:00.000Z', ?, ?, ?, ?, 5256)",
                   (table, table, min(xs), min(ys), max(xs), max(ys)))
        db.execute("INSERT INTO gpkg_geometry_columns VALUES (?, 'geom', 'POLYGON', 5256, ?, 0)", (table, z))
    db.execute("CREATE TABLE yazilar (fid INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, geom POINT, metin TEXT, "
               "yukseklik REAL, aci REAL, hiza TEXT, genislik REAL)")
    for fid, words, (x, y), z in KOT_TEXTS:
        db.execute("INSERT INTO yazilar (fid, geom, metin, yukseklik, aci, hiza, genislik) "
                   "VALUES (?, ?, ?, 2.5, 0, 'sol taban', 1)", (fid, gp_point(x, y, z), words))
    xs = [x for _, _, (x, _), _ in KOT_TEXTS]
    ys = [y for _, _, (_, y), _ in KOT_TEXTS]
    db.execute("INSERT INTO gpkg_contents (table_name, data_type, identifier, last_change, min_x, min_y, max_x, "
               "max_y, srs_id) VALUES ('yazilar', 'features', 'yazilar', '2026-12-04T00:00:00.000Z', ?, ?, ?, ?, 5256)",
               (min(xs), min(ys), max(xs), max(ys)))
    db.execute("INSERT INTO gpkg_geometry_columns VALUES ('yazilar', 'geom', 'POINT', 5256, 1, 0)")
    for table, (m, rs) in M_TABLES.items():
        db.execute(f"CREATE TABLE {table} (fid INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, geom LINESTRING, ad TEXT)")
        for fid, ad, path, ms in rs:
            db.execute(f"INSERT INTO {table} (fid, geom, ad) VALUES (?, ?, ?)", (fid, gp_line(path, ms), ad))
        xs = [p[0] for _, _, path, _ in rs for p in path]
        ys = [p[1] for _, _, path, _ in rs for p in path]
        db.execute("INSERT INTO gpkg_contents (table_name, data_type, identifier, last_change, min_x, min_y, max_x, "
                   "max_y, srs_id) VALUES (?, 'features', ?, '2026-12-07T00:00:00.000Z', ?, ?, ?, ?, 5256)",
                   (table, table, min(xs), min(ys), max(xs), max(ys)))
        db.execute("INSERT INTO gpkg_geometry_columns VALUES (?, 'geom', 'LINESTRING', 5256, 0, ?)", (table, m))
    db.commit()
    db.close()


def number_text(v):
    """A number as the source's value reads: an integer as is, a double in its shortest form without `.0`."""
    if isinstance(v, int):
        return str(v)
    return str(int(v)) if float(v).is_integer() else repr(float(v))


def attrs_of(r):
    """A row's values as the drawing's attributes read them: an empty value left out."""
    out = {}
    for f in FIELDS:
        v = r[f]
        if v is not None:
            out[f] = v if isinstance(v, str) else number_text(v)
    return out


def pts(ring):
    return [{"x": x, "y": y} for x, y in ring]


def object_of(r, layer="layer-1", ring=None):
    """The fields of a taken row's object a case checks: a polygon of the layer, the ring without its closing vertex."""
    return {"kind": "polygon", "layerId": layer, "attrs": attrs_of(r),
            "pts": pts(ring or corners(r["x"], r["y"], r["side"]))}


# ── Steps ───────────────────────────────────────────────────────────────────────────────────────────────────────

def copy(n):
    return {"op": "copyFile", "from": SOURCE, "to": f"$tmp:oturum/{n}.gpkg"}


def add_layer(n, layer="layer-1", name="Parseller", read_only=False):
    data = {"driver": "gpkg", "address": f"$tmp:oturum/{n}.gpkg", "table": "parseller", "key": "fid",
            "geometry": {"column": "geom", "typeName": "POLYGON", "srid": 5256}}
    if read_only:
        data["readOnly"] = True
    return {"op": "execute", "command": "cad.layers.data",
            "input": {"operation": "add", "name": name, "data": data, "fields": LAYER_FIELDS},
            "result": completed({"layer": layer, "revision": "$current"})}


def completed(output, warnings=None):
    return {"status": "completed", "output": output, "warnings": warnings or []}


def failed(code, message, path=None, uids=None):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    if uids is not None:
        error["uids"] = uids
    return {"status": "failed", "error": error}


def layer_state(layer="layer-1", editing=True, added=0, changed=0, deleted=0, keys=None, failure=None):
    s = {"layer": layer, "editing": editing, "added": added, "changed": changed, "deleted": deleted}
    if keys:
        s["keys"] = keys
    if failure is not None:
        s["failed"] = failure
    return s


def done(layers, objects=None):
    out = {"layers": layers, "revision": "$current"}
    if objects:
        out["objects"] = objects
    return out


def session(inp, result, expect=None, op="execute"):
    step = {"op": op, "input": inp, "result": result}
    if expect is not None:
        step["expect"] = expect
    return step


def start(layers=("layer-1",)):
    return session({"action": "start", "layers": list(layers)},
                   completed(done([layer_state(l) for l in layers])))


def draw(ring, attrs, slot, layer="layer-1", zs=None):
    """A polygon drawn on the layer by `cad.entities.create`: a new row; with `zs` its vertices' Zs."""
    return {"op": "execute", "command": "cad.entities.create",
            "input": {"layerId": layer,
                      "objects": [{"geometry": {"kind": "polygon", "pts": pts_z(ring, zs)}, "attrs": attrs}]},
            "result": completed({"created": [f"$uidOf:{slot}"], "ids": [slot], "revision": "$current"})}


def pts_z(ring, zs):
    """A ring's points with their Zs (docs/adr/9407 §5: a `z` on each, null for one without); without Zs: `pts`."""
    if zs is None:
        return pts(ring)
    return [{"x": x, "y": y, "z": z} for (x, y), z in zip(ring, zs)]


def copy_kot(n):
    return {"op": "copyFile", "from": KOT_SOURCE, "to": f"$tmp:oturum/kot-{n}.gpkg"}


def add_kot_layer(n, table, name):
    """A data layer of a table of KOT_TABLES, its `ad` its one field."""
    data = {"driver": "gpkg", "address": f"$tmp:oturum/kot-{n}.gpkg", "table": table, "key": "fid",
            "geometry": {"column": "geom", "typeName": "POLYGON", "srid": 5256, "z": True}}
    return {"op": "execute", "command": "cad.layers.data",
            "input": {"operation": "add", "name": name, "data": data, "fields": [{"name": "ad", "kind": "text"}]},
            "result": completed({"layer": "layer-1", "revision": "$current"})}


def add_kot_texts(n):
    """A data layer of the texts' table with Zs, its rows drawn as texts (docs/adr/9114 §1)."""
    data = {"driver": "gpkg", "address": f"$tmp:oturum/kot-{n}.gpkg", "table": "yazilar", "key": "fid",
            "geometry": {"column": "geom", "typeName": "POINT", "srid": 5256, "z": True}, "text": TEXT_MAP}
    return {"op": "execute", "command": "cad.layers.data",
            "input": {"operation": "add", "name": "Kotlu yazılar", "data": data, "fields": TEXT_FIELDS},
            "result": completed({"layer": "layer-1", "revision": "$current"})}


def kot_text(words, at, z):
    """The fields of a row of the texts' table taken as a text a case checks: its words, place and plane's Z."""
    out = {"kind": "text", "layerId": "layer-1", "text": words, "p": {"x": at[0], "y": at[1]}, "height": 2.5}
    if z is not None:
        out["z"] = z
    return out


def write_text(words, at, slot, z=None):
    """A text written on the layer by `cad.entities.create`: a new row; with `z` at that plane."""
    geometry = {"kind": "text", "p": {"x": at[0], "y": at[1]}, "text": words, "height": 2.5, "rotation": 0}
    if z is not None:
        geometry["z"] = z
    return {"op": "execute", "command": "cad.entities.create",
            "input": {"layerId": "layer-1", "objects": [{"geometry": geometry}]},
            "result": completed({"created": [f"$uidOf:{slot}"], "ids": [slot], "revision": "$current"})}


def set_text_z(slot, words, at, z):
    """Kot ver on a written text (`cad.entities.edit`, `elevation`): its plane given this Z."""
    geometry = {"kind": "text", "p": {"x": at[0], "y": at[1]}, "text": words, "height": 2.5, "rotation": 0, "z": z}
    return {"op": "execute", "command": "cad.entities.edit",
            "input": {"operation": "elevation",
                      "changes": [{"kind": "update", "uid": f"$uidOf:{slot}", "geometry": geometry}]},
            "result": any_result()}


def kot_object(ad, ring, zs):
    """The fields of a KOT table's row taken as an object a case checks: its name, its ring and the ring's Zs."""
    return {"kind": "polygon", "layerId": "layer-1", "attrs": {"ad": ad}, "pts": pts_z(ring, zs)}


def kot_rows(keys, names):
    """`cad.layers.rows` of these keys of a KOT table: what it holds, as (key, name)."""
    return {"op": "execute", "command": "cad.layers.rows", "input": {"layer": "layer-1", "keys": keys},
            "result": completed({"fields": ["ad"], "rows": [{"key": k, "attrs": {"ad": ad}} for k, ad in names],
                                 "offset": 0, "checked": "source"})}


def moved(ring):
    """A ring moved as the cases move a row: 5 m east, 2 m south."""
    return [(x + 5.0, y - 2.0) for x, y in ring]


def move(uids):
    return {"op": "execute", "command": "cad.entities.transform",
            "input": {"uids": uids, "transform": {"kind": "move", "dx": 5, "dy": -2}}, "result": any_result()}


def set_zs(slot, ring, zs):
    """Kot ver on a drawn polygon (`cad.entities.edit`, `elevation`): its vertices given these Zs, none: taken away."""
    return {"op": "execute", "command": "cad.entities.edit",
            "input": {"operation": "elevation",
                      "changes": [{"kind": "update", "uid": f"$uidOf:{slot}",
                                   "geometry": {"kind": "polygon", "pts": pts_z(ring, zs)}}]},
            "result": any_result()}


def add_m_layer(n, table, name):
    """A data layer of a table of M_TABLES, its `ad` its one field; its geometry says the column's M."""
    data = {"driver": "gpkg", "address": f"$tmp:oturum/kot-{n}.gpkg", "table": table, "key": "fid",
            "geometry": {"column": "geom", "typeName": "LINESTRING", "srid": 5256, "m": M_TABLES[table][0] == 1}}
    return {"op": "execute", "command": "cad.layers.data",
            "input": {"operation": "add", "name": name, "data": data, "fields": [{"name": "ad", "kind": "text"}]},
            "result": completed({"layer": "layer-1", "revision": "$current"})}


def line_geometry(path, ms):
    """A polyline's geometry: its path, with `ms` a measure on each vertex (null for one without)."""
    g = {"kind": "polyline", "pts": pts(path)}
    if ms is not None:
        g["ms"] = ms
    return g


def draw_line(path, ad, slot, ms=None):
    """A polyline drawn on the layer by `cad.entities.create`: a new row; with `ms` its vertices' measures."""
    return {"op": "execute", "command": "cad.entities.create",
            "input": {"layerId": "layer-1", "objects": [{"geometry": line_geometry(path, ms), "attrs": {"ad": ad}}]},
            "result": completed({"created": [f"$uidOf:{slot}"], "ids": [slot], "revision": "$current"})}


def set_ms(slot, path, ms):
    """A drawn polyline's measures given (`cad.entities.edit`, `elevation`, as the calibration writes them)."""
    return {"op": "execute", "command": "cad.entities.edit",
            "input": {"operation": "elevation",
                      "changes": [{"kind": "update", "uid": f"$uidOf:{slot}", "geometry": line_geometry(path, ms)}]},
            "result": any_result()}


def m_object(ad, path, ms):
    """The fields of an M table's row taken as an object a case checks: its name, its path and the path's measures."""
    out = {"kind": "polyline", "layerId": "layer-1", "attrs": {"ad": ad}, "pts": pts(path)}
    if ms is not None:
        out["ms"] = ms
    return out


def rows_of(keys, count=None):
    """`cad.layers.rows` of these keys: what the table holds after a save."""
    inp = {"layer": "layer-1", "keys": keys}
    return {"op": "execute", "command": "cad.layers.rows", "input": inp, "result": completed(count)}


def rows_answer(rs):
    return {"fields": FIELDS, "rows": [{"key": r["fid"], "attrs": attrs_of(r)} for r in rs], "offset": 0,
            "checked": "source"}


def any_result():
    return {"status": "completed", "output": "$any", "warnings": "$any"}


NEW_RING = corners(600300.0, 4410200.0, 12.0)
NEW_ATTRS = {"ada": "300", "parsel": "1", "mahalle": "Yeni", "kullanim": "Park"}
NEW_ROW = {"fid": 11, "ada": 300, "parsel": 1, "mahalle": "Yeni", "kullanim": "Park", "alan": None}


def cases():
    out = []

    def case(name, steps):
        out.append({"name": name, "steps": steps})

    n = iter(range(1, 100))

    case("Durum: düzenlenen katman yokken boş", [
        session({"action": "status"}, completed(done([]))),
    ])
    case("start katmansız: no_layer", [
        session({"action": "start"}, failed("no_layer", "Düzenleme oturumunun katmanını (layers) verin.", "layers")),
    ])
    case("take katmansız: no_layer", [
        session({"action": "take", "keys": [1]},
                failed("no_layer", "Düzenleme oturumunun katmanını (layers) verin.", "layers")),
    ])
    case("take iki katmanla: one_layer", [
        session({"action": "take", "layers": ["a", "b"], "keys": [1]},
                failed("one_layer", "Satır alma ve silme tek bir katmanla çalışır; 2 katman verildi.", "layers")),
    ])
    case("delete anahtarsız: no_keys", [
        session({"action": "delete", "layers": ["layer-1"]},
                failed("no_keys", "Satırların anahtarlarını (keys) verin.", "keys")),
    ])
    case("delete 10 001 anahtarla: invalid_count", [
        session({"action": "delete", "layers": ["layer-1"], "keys": list(range(1, 10002))},
                failed("invalid_count",
                       "Bir seferde en çok 10000 satır alınır ya da silinir; 10001 anahtar verildi.", "keys")),
    ])
    case("start bilinmeyen katman: layer_not_found", [
        session({"action": "start", "layers": ["yok"]},
                failed("layer_not_found", "“yok” kimlikli katman çizimde yok.", "layers[0]")),
    ])
    case("start çizim katmanı: not_a_data_layer", [
        session({"action": "start", "layers": ["cizim"]},
                failed("not_a_data_layer",
                       "“Çizim” bir veri katmanı değil; düzenleme oturumu yalnız bir tablodan gelen katmanın olur.",
                       "layers[0]")),
    ])
    k = next(n)
    case("start salt okunur katman: data_layer_read_only", [
        copy(k), add_layer(k, read_only=True),
        session({"action": "start", "layers": ["layer-1"]},
                failed("data_layer_read_only", "“Parseller” salt okunur bir veri katmanı; düzenlenemez.", "layers[0]")),
    ])
    k = next(n)
    case("save düzenlenmeyen katman: data_layer_not_editing", [
        copy(k), add_layer(k),
        session({"action": "save", "layers": ["layer-1"]},
                failed("data_layer_not_editing",
                       "“Parseller” düzenlemeye açık değil; önce düzenlemesini başlatın (action: start).", "layers[0]")),
    ])
    k = next(n)
    case("start düzenlemeye açar; durum katmanı söyler", [
        copy(k), add_layer(k),
        start(),
        session({"action": "status"}, completed(done([layer_state()]))),
        session({"action": "start", "layers": ["layer-1"]}, completed(done([layer_state()]))),
    ])
    k = next(n)
    case("Düzenlemeye açık olmayan veri katmanına nesne çizilmez", [
        copy(k), add_layer(k),
        {"op": "execute", "command": "cad.entities.create",
         "input": {"layerId": "layer-1", "objects": [{"geometry": {"kind": "polygon", "pts": pts(NEW_RING)},
                                                       "attrs": NEW_ATTRS}]},
         "result": failed("data_layer_not_editing", "$any", None, "$any"), "expect": {"ids": []}},
    ])
    k = next(n)
    case("Yeni satır çizilir, kaydedilir, çizimden çıkar ve tabloda okunur", [
        copy(k), add_layer(k), start(),
        draw(NEW_RING, NEW_ATTRS, 1),
        session({"action": "status"}, completed(done([layer_state(added=1)]))),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[11])])), {"ids": [], "canUndo": True}),
        rows_of([11], rows_answer([NEW_ROW])),
        session({"action": "take", "layers": ["layer-1"], "keys": [11]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": object_of(NEW_ROW, ring=NEW_RING)}}),
    ])
    k = next(n)
    case("Satır alınır: düzenleme değildir; tabloda olmayan anahtar boş döner", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [3, 99]},
                completed(done([layer_state()], ["$uidOf:1", None])),
                {"ids": [1], "fields": {"1": object_of(BY_KEY[3])}}),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:1"])), {"ids": [1]}),
    ])
    k = next(n)
    changed3 = dict(BY_KEY[3], kullanim="Okul")
    case("Alınan satırın değeri değişir, kaydedilir; tabloda yeni değer okunur", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        {"op": "execute", "command": "cad.fields.write",
         "input": {"layer": "layer-1", "write": {"kind": "calculate", "field": "kullanim", "expression": "'Okul'"}},
         "result": any_result()},
        session({"action": "status"}, completed(done([layer_state(changed=1)]))),
        session({"action": "save"}, completed(done([layer_state(changed=1)])), {"ids": []}),
        rows_of([3], rows_answer([changed3])),
    ])
    k = next(n)
    r4 = BY_KEY[4]
    moved4 = [(x + 5.0, y - 2.0) for x, y in corners(r4["x"], r4["y"], r4["side"])]
    case("Alınan satır taşınır, kaydedilir; yeniden alınınca yeni yerinde", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [4]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        {"op": "execute", "command": "cad.entities.transform",
         "input": {"uids": ["$uidOf:1"], "transform": {"kind": "move", "dx": 5, "dy": -2}}, "result": any_result()},
        session({"action": "save"}, completed(done([layer_state(changed=1)])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [4]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": object_of(r4, ring=moved4)}}),
    ])
    k = next(n)
    remaining = [r for r in ROWS if r["fid"] not in (5, 6)]
    case("Satırlar anahtarla silinir; geri alınır, yinelenir, kaydedilir", [
        copy(k), add_layer(k), start(),
        session({"action": "delete", "layers": ["layer-1"], "keys": [5, 6, 6]},
                completed(done([layer_state(deleted=2)])), {"canUndo": True}),
        {"op": "undo", "returns": "Satırları sil"},
        session({"action": "status"}, completed(done([layer_state()]))),
        {"op": "redo", "returns": "Satırları sil"},
        session({"action": "status"}, completed(done([layer_state(deleted=2)]))),
        session({"action": "save"}, completed(done([layer_state(deleted=2)])), {"canRedo": False}),
        rows_of(list(range(1, 11)), rows_answer(remaining)),
    ])
    k = next(n)
    case("Alınan satır silinir, kaydedilir; tabloda yok", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [7]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        {"op": "execute", "command": "cad.entities.delete", "input": {"uids": ["$uidOf:1"]}, "result": any_result()},
        session({"action": "status"}, completed(done([layer_state(deleted=1)]))),
        session({"action": "save"}, completed(done([layer_state(deleted=1)]))),
        rows_of([7], rows_answer([])),
    ])
    k = next(n)
    case("Geri al: değişiklikler bırakılır, katman açık kalır, tablo aynı", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        draw(NEW_RING, NEW_ATTRS, 2),
        session({"action": "delete", "layers": ["layer-1"], "keys": [8]}, completed(done([layer_state(added=1, deleted=1)]))),
        session({"action": "rollback"}, completed(done([layer_state()])), {"ids": [], "canRedo": False}),
        rows_of([3, 8], rows_answer([BY_KEY[3], BY_KEY[8]])),
    ])
    k = next(n)
    case("Vazgeç: değişiklikleri bırakır ve katmanı kapatır", [
        copy(k), add_layer(k), start(),
        draw(NEW_RING, NEW_ATTRS, 1),
        session({"action": "cancel", "layers": ["layer-1"]}, completed(done([layer_state(editing=False)])),
                {"ids": []}),
        session({"action": "status"}, completed(done([]))),
    ])
    k = next(n)
    case("Bitir: değişiklik varken reddedilir, yokken kapatır", [
        copy(k), add_layer(k), start(),
        draw(NEW_RING, NEW_ATTRS, 1),
        session({"action": "stop"},
                failed("data_edits_unsaved",
                       "“Parseller” katmanında kaydedilmemiş değişiklik var; düzenlemeyi bitirmeden önce kaydedin (save) ya da bırakın (rollback, cancel).",
                       "layers[0]")),
        session({"action": "rollback"}, completed(done([layer_state()]))),
        session({"action": "stop"}, completed(done([layer_state(editing=False)]))),
    ])
    k = next(n)
    no_ada = {"parsel": "2", "mahalle": "Yeni"}
    case("Boş geçilemeyen alan: hiçbir şey yazılmaz, satır çizimde bekler", [
        copy(k), add_layer(k), start(),
        draw(NEW_RING, no_ada, 1),
        session({"action": "save"},
                failed("data_save_failed",
                       "“Parseller” katmanının değişiklikleri tablosuna yazılamadı: “ada” alanı boş geçilemez.",
                       "layers[0]", ["$uidOf:1"]),
                {"ids": [1]}),
        session({"action": "status"}, completed(done([layer_state(added=1)]))),
        rows_of([11], rows_answer([])),
    ])
    k = next(n)
    case("Tablonun kısıtı reddeder: hiçbir şey yazılmaz, değişiklik bekler", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [2]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        draw(NEW_RING, NEW_ATTRS, 2),
        {"op": "execute", "command": "cad.fields.write",
         "input": {"layer": "layer-1", "write": {"kind": "calculate", "field": "alan", "expression": "0 - 5"}},
         "result": any_result()},
        session({"action": "save"}, failed("data_save_failed", "$any", "layers[0]"), {"ids": [1, 2]}),
        session({"action": "status"}, completed(done([layer_state(added=1, changed=1)]))),
        rows_of([2, 11], rows_answer([BY_KEY[2]])),
    ])
    a, b = next(n), next(n)
    failure = "“Parseller B” katmanının değişiklikleri tablosuna yazılamadı: “ada” alanı boş geçilemez."
    case("İki katman: yazılamayan uyarıyla söylenir, öteki yazılır", [
        copy(a), add_layer(a), copy(b), add_layer(b, "layer-2", "Parseller B"),
        start(("layer-1", "layer-2")),
        draw(NEW_RING, NEW_ATTRS, 1),
        draw(NEW_RING, no_ada, 2, "layer-2"),
        session({"action": "save"},
                completed(done([layer_state(added=1, keys=[11]),
                                layer_state("layer-2", added=1, failure=failure)]),
                          [{"code": "data_save_failed", "message": failure, "path": "layers[1]"}]),
                {"ids": [2]}),
    ])
    k = next(n)
    case("Proje yeniden açılınca yeni satır bekler, alınan satır tablosunda kalır", [
        copy(k), add_layer(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        draw(NEW_RING, NEW_ATTRS, 2),
        # The file numbers its objects in their order: the new row is its first.
        {"op": "reopen", "expect": {"ids": [1], "fields": {"1": {"layerId": "layer-1", "attrs": NEW_ATTRS}}}},
        session({"action": "status"}, completed(done([layer_state(added=1)]))),
    ])
    k = next(n)
    case("Kaydedilecek bir şey yokken kaydetmek boş geçer", [
        copy(k), add_layer(k), start(),
        session({"action": "save", "layers": ["layer-1"]}, completed(done([layer_state()]))),
    ])
    k = next(n)
    case("Silinen satır alınmaz", [
        copy(k), add_layer(k), start(),
        session({"action": "delete", "layers": ["layer-1"], "keys": [5]}, completed(done([layer_state(deleted=1)]))),
        session({"action": "take", "layers": ["layer-1"], "keys": [5, 6]},
                completed(done([layer_state(deleted=1)], [None, "$uidOf:1"])), {"ids": [1]}),
    ])
    k = next(n)
    case("Açılamayan tablodan satır alınmaz: source_unreachable", [
        # No copy: the layer names a file that is not there. Opening reads nothing; taking reads the table.
        add_layer(f"yok-{k}"), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                failed("source_unreachable", "$any", "layers"), {"ids": []}),
    ])
    # ── Düzenleme grupları ve çakışma (docs/adr/9104) ────────────────────────────────────────────────────────────
    def grouping(name):
        return {"op": "execute", "command": "cad.settings.set", "input": {"editGrouping": name},
                "result": completed({"changed": ["editGrouping"], "followed": 0, "locked": 0, "revision": "$current"})}

    k = next(n)
    case("Aynı kaynaktakiler birlikte: biri açılınca öteki de açılır, ikisi tek işlemle yazılır", [
        copy(k), add_layer(k), add_layer(k, "layer-2", "Parseller B"), grouping("source"),
        session({"action": "start", "layers": ["layer-1"]},
                completed(done([layer_state(), layer_state("layer-2")]))),
        draw(NEW_RING, NEW_ATTRS, 1),
        draw(NEW_RING, NEW_ATTRS, 2, "layer-2"),
        session({"action": "save", "layers": ["layer-1"]},
                completed(done([layer_state(added=1, keys=[11]), layer_state("layer-2", added=1, keys=[12])])),
                {"ids": []}),
        rows_of([11, 12], rows_answer([NEW_ROW, dict(NEW_ROW, fid=12)])),
    ])
    k = next(n)
    case("Aynı kaynaktakiler birlikte: biri yazılamazsa hiçbiri yazılmaz", [
        copy(k), add_layer(k), add_layer(k, "layer-2", "Parseller B"), grouping("source"),
        session({"action": "start", "layers": ["layer-1"]},
                completed(done([layer_state(), layer_state("layer-2")]))),
        draw(NEW_RING, NEW_ATTRS, 1),
        draw(NEW_RING, no_ada, 2, "layer-2"),
        session({"action": "save"},
                failed("data_save_failed",
                       "“Parseller B” katmanının değişiklikleri tablosuna yazılamadı: “ada” alanı boş geçilemez.",
                       "layers[0]", ["$uidOf:2"]),
                {"ids": [1, 2]}),
        rows_of([11], rows_answer([])),
    ])
    a, b = next(n), next(n)
    case("Bütün katmanlar birlikte: ayrı dosyalardaki katmanlar birlikte açılır ve kapanır", [
        copy(a), add_layer(a), copy(b), add_layer(b, "layer-2", "Parseller B"), grouping("all"),
        session({"action": "start", "layers": ["layer-1"]},
                completed(done([layer_state(), layer_state("layer-2")]))),
        session({"action": "stop", "layers": ["layer-1"]},
                completed(done([layer_state(editing=False), layer_state("layer-2", editing=False)]))),
    ])
    k = next(n)
    AGAIN = "Değişikliği bırakıp satırları yeniden alın (action: rollback, sonra take) ya da üstüne yazın (force: true)."
    # Both sides changed row 3's kullanim to different values: a clash said with its three values (docs/adr/9148).
    first3 = BY_KEY[3]["kullanim"]
    first3 = f"“{first3}”" if first3 else "boş"
    changed3 = ("Başkası aynı satırların aynı alanlarını siz aldıktan sonra değiştirmiş ya da satırı silmiş "
                f"(satır 3: kullanim (ilk {first3}, sizinki “Pazar”, tablodaki “Okul”)); hiçbir şey yazılmadı. " + AGAIN)
    case("Başkasının değiştirdiği satır: çakışma söylenir; üstüne yazmak yalnız değiştirileni yazar", [
        copy(k), add_layer(k), add_layer(k, "layer-2", "Parseller B"),
        start(("layer-1", "layer-2")),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        session({"action": "take", "layers": ["layer-2"], "keys": [3]},
                completed(done([layer_state("layer-2")], ["$uidOf:2"]))),
        {"op": "execute", "command": "cad.fields.write",
         "input": {"layer": "layer-2", "write": {"kind": "calculate", "field": "kullanim", "expression": "'Okul'"}},
         "result": any_result()},
        {"op": "execute", "command": "cad.fields.write",
         "input": {"layer": "layer-2", "write": {"kind": "calculate", "field": "mahalle", "expression": "'Yeni'"}},
         "result": any_result()},
        session({"action": "save", "layers": ["layer-2"]}, completed(done([layer_state("layer-2", changed=1)]))),
        {"op": "execute", "command": "cad.fields.write",
         "input": {"layer": "layer-1", "write": {"kind": "calculate", "field": "kullanim", "expression": "'Pazar'"}},
         "result": any_result()},
        session({"action": "save", "layers": ["layer-1"]},
                {"status": "conflict", "error": {"code": "rows_changed", "message": changed3, "path": "layers[0]",
                                                 "uids": ["$uidOf:1"], "retryable": True}},
                {"ids": [1]}),
        rows_of([3], rows_answer([dict(BY_KEY[3], kullanim="Okul", mahalle="Yeni")])),
        session({"action": "save", "layers": ["layer-1"], "force": True},
                completed(done([layer_state(changed=1)])), {"ids": []}),
        rows_of([3], rows_answer([dict(BY_KEY[3], kullanim="Pazar", mahalle="Yeni")])),
    ])
    # The same clash read field by field and settled as chosen (docs/adr/9193): conflicts writes nothing; mine
    # writes Pazar and keeps the table's other change (mahalle Yeni); theirs leaves nothing to write.
    def clash_setup(k):
        return [
            copy(k), add_layer(k), add_layer(k, "layer-2", "Parseller B"),
            start(("layer-1", "layer-2")),
            session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                    completed(done([layer_state()], ["$uidOf:1"]))),
            session({"action": "take", "layers": ["layer-2"], "keys": [3]},
                    completed(done([layer_state("layer-2")], ["$uidOf:2"]))),
            {"op": "execute", "command": "cad.fields.write",
             "input": {"layer": "layer-2", "write": {"kind": "calculate", "field": "kullanim", "expression": "'Okul'"}},
             "result": any_result()},
            {"op": "execute", "command": "cad.fields.write",
             "input": {"layer": "layer-2", "write": {"kind": "calculate", "field": "mahalle", "expression": "'Yeni'"}},
             "result": any_result()},
            session({"action": "save", "layers": ["layer-2"]}, completed(done([layer_state("layer-2", changed=1)]))),
            {"op": "execute", "command": "cad.fields.write",
             "input": {"layer": "layer-1", "write": {"kind": "calculate", "field": "kullanim", "expression": "'Pazar'"}},
             "result": any_result()},
        ]

    clash3 = {"field": "kullanim", "mine": "Pazar", "theirs": "Okul"}
    if BY_KEY[3]["kullanim"]:
        clash3["first"] = BY_KEY[3]["kullanim"]
    row3 = {"layer": "layer-1", "key": 3, "uid": "$uidOf:1", "fields": [clash3]}

    def with_conflicts(layers, conflicts):
        out = done(layers)
        out["conflicts"] = conflicts
        return out

    k = next(n)
    case("Çakışmalar alan alan okunur, hiçbir şey yazılmaz; benimkini seçip kaydetmek tablonun öbür değişikliğini korur",
         clash_setup(k) + [
             session({"action": "conflicts", "layers": ["layer-1"]},
                     completed(with_conflicts([layer_state(changed=1)], [row3])), {"ids": [1]}),
             rows_of([3], rows_answer([dict(BY_KEY[3], kullanim="Okul", mahalle="Yeni")])),
             # Written, the object leaves the drawing: its id is the clash's, said as it was.
             session({"action": "save", "layers": ["layer-1"],
                      "choices": [{"layer": "layer-1", "key": 3, "fields": {"kullanim": "mine"}}]},
                     completed(with_conflicts([layer_state(changed=1)], [dict(row3, uid="$any")])), {"ids": []}),
             rows_of([3], rows_answer([dict(BY_KEY[3], kullanim="Pazar", mahalle="Yeni")])),
         ])
    k = next(n)
    case("Tablodakini seçmek: satır tablodaki gibi kalır, yazılacak bir şey kalmaz",
         clash_setup(k) + [
             session({"action": "save", "layers": ["layer-1"],
                      "choices": [{"layer": "layer-1", "key": 3, "fields": {"kullanim": "theirs"}}]},
                     completed(with_conflicts([layer_state()], [row3])), {"ids": [1]}),
             rows_of([3], rows_answer([dict(BY_KEY[3], kullanim="Okul", mahalle="Yeni")])),
         ])
    k = next(n)
    first3_words = f"“{BY_KEY[3]['kullanim']}”" if BY_KEY[3]["kullanim"] else "boş"
    clash3_words = ("Başkası aynı satırların aynı alanlarını siz aldıktan sonra değiştirmiş ya da satırı silmiş "
                    f"(satır 3: kullanim (ilk {first3_words}, sizinki “Pazar”, tablodaki “Okul”)); hiçbir şey yazılmadı.")
    unchosen3 = clash3_words + (" Seçilmeyen: satır 3 kullanim. Çakışmaları okuyun (action: conflicts) ve her birini "
                                "choices'ta seçin.")
    case("Seçilmeyen çakışma kaydı durdurur; çakışmayan alan ya da satır seçilemez",
         clash_setup(k) + [
             session({"action": "save", "layers": ["layer-1"], "choices": []},
                     {"status": "conflict", "error": {"code": "rows_changed", "message": unchosen3, "path": "choices",
                                                      "uids": ["$uidOf:1"], "retryable": True}},
                     {"ids": [1]}),
             session({"action": "save", "layers": ["layer-1"],
                      "choices": [{"layer": "layer-1", "key": 3, "fields": {"mahalle": "mine"}}]},
                     failed("clash_choice",
                            "“Parseller” katmanının 3 anahtarlı satırının “mahalle” alanı çakışmıyor; çakışmaları "
                            "okuyun (action: conflicts) ve yalnız onları seçin.",
                            "choices[0]"),
                     {"ids": [1]}),
             session({"action": "save", "layers": ["layer-1"],
                      "choices": [{"layer": "layer-1", "key": 5, "fields": {"kullanim": "mine"}}]},
                     failed("clash_choice",
                            "“Parseller” katmanının 5 anahtarlı satırı çakışmıyor; çakışmaları okuyun "
                            "(action: conflicts) ve yalnız onları seçin.",
                            "choices[0]"),
                     {"ids": [1]}),
             rows_of([3], rows_answer([dict(BY_KEY[3], kullanim="Okul", mahalle="Yeni")])),
         ])
    k = next(n)
    case("Başkasının sildiği satır yeni satır olarak yazılır (row: mine)", [
        copy(k), add_layer(k), add_layer(k, "layer-2", "Parseller B"),
        start(("layer-1", "layer-2")),
        session({"action": "take", "layers": ["layer-1"], "keys": [4]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        session({"action": "delete", "layers": ["layer-2"], "keys": [4]},
                completed(done([layer_state("layer-2", deleted=1)]))),
        session({"action": "save", "layers": ["layer-2"]}, completed(done([layer_state("layer-2", deleted=1)]))),
        {"op": "execute", "command": "cad.fields.write",
         "input": {"layer": "layer-1", "write": {"kind": "calculate", "field": "mahalle", "expression": "'Geri'"}},
         "result": any_result()},
        session({"action": "conflicts", "layers": ["layer-1"]},
                completed(with_conflicts([layer_state(changed=1)], [
                    {"layer": "layer-1", "key": 4, "uid": "$uidOf:1", "deleted": "theirs", "mayAdd": True}])),
                {"ids": [1]}),
        session({"action": "save", "layers": ["layer-1"], "choices": [{"layer": "layer-1", "key": 4, "row": "mine"}]},
                completed(with_conflicts([layer_state(added=1, keys=[11])], [
                    {"layer": "layer-1", "key": 4, "uid": "$any", "deleted": "theirs", "mayAdd": True}])),
                {"ids": []}),
        rows_of([4, 11], rows_answer([dict(BY_KEY[4], fid=11, mahalle="Geri")])),
    ])
    k = next(n)
    gone4 = ("Başkası aynı satırların aynı alanlarını siz aldıktan sonra değiştirmiş ya da satırı silmiş "
             "(satır 4: tabloda silinmiş, sizde değişmiş); hiçbir şey yazılmadı. " + AGAIN)
    case("Başkasının sildiği satır: çakışma söylenir, hiçbir şey yazılmaz", [
        copy(k), add_layer(k), add_layer(k, "layer-2", "Parseller B"),
        start(("layer-1", "layer-2")),
        session({"action": "take", "layers": ["layer-1"], "keys": [4]},
                completed(done([layer_state()], ["$uidOf:1"]))),
        session({"action": "delete", "layers": ["layer-2"], "keys": [4]},
                completed(done([layer_state("layer-2", deleted=1)]))),
        session({"action": "save", "layers": ["layer-2"]}, completed(done([layer_state("layer-2", deleted=1)]))),
        {"op": "execute", "command": "cad.entities.transform",
         "input": {"uids": ["$uidOf:1"], "transform": {"kind": "move", "dx": 5, "dy": -2}}, "result": any_result()},
        session({"action": "save", "layers": ["layer-1"]},
                {"status": "conflict", "error": {"code": "rows_changed", "message": gone4, "path": "layers[0]",
                                                 "uids": ["$uidOf:1"], "retryable": True}},
                {"ids": [1]}),
    ])
    k = next(n)
    case("plan oturumu söyler, hiçbir şey yazmaz", [
        copy(k), add_layer(k), start(),
        draw(NEW_RING, NEW_ATTRS, 1),
        session({"action": "save"}, completed(done([layer_state(added=1)])), {"ids": [1]}, op="plan"),
        session({"action": "save"}, {"status": "completed", "output": None, "warnings": []}, op="validate"),
    ])
    # ── Z (docs/adr/9407 decision 28, docs/adr/0584 §2) ──────────────────────────────────────────────────────────
    # A row is written with its Zs as the column takes them: a column that takes Z always (z = 1) refuses an object
    # without, one that takes none (z = 0) an object with, any refuses one with missing Zs; one that takes it as each
    # row has it (z = 2) keeps each row's. Nothing is made up, nothing dropped: a refused object waits in the drawing
    # and Kot ver mends it.
    unsaved = "katmanının değişiklikleri tablosuna yazılamadı: "
    no_z = ("nesnenin kotu yok, tablonun geometri sütunu her köşede Z ister; köşelere kot verin (Kot ver › Sabit).")
    # A text is written as a point: it has no vertex (docs/adr/9407 decision 54).
    no_z_point = "nesnenin kotu yok, tablonun geometri sütunu Z ister; noktaya kot verin (Kot ver › Sabit)."
    has_z = ("nesnenin kotları var, tablonun geometri sütunu Z almaz; kotları kaldırın (Kot ver › Kotu kaldır) ya da "
             "Z'li bir tabloya yazın.")
    gaps = ("bazı köşelerin kotu var, bazılarının yok (eksik kot); tabloya ya her köşe kotuyla ya hiçbiri kotsuz "
            "yazılır: eksik kotları doldurun (Kot ver › Yol boyunca doldur).")
    _, kotlu = KOT_TABLES["kotlu"]
    _, serbest = KOT_TABLES["serbest"]
    ring = corners(600080.0, 4410000.0, 12.0)
    flat = corners(600100.0, 4410000.0, 12.0)
    zs = [1045.0, 1045.5, 1046.0, 1045.5]
    k = next(n)
    _, ad1, r1, z1 = kotlu[0]
    case("Z isteyen tablonun (z = 1) satırı Z'leriyle alınır; taşınıp kaydedilince Z'leri değişmez", [
        copy_kot(k), add_kot_layer(k, "kotlu", "Kotlu"), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                completed(done([layer_state()], ["$uidOf:1"])),
                {"ids": [1], "fields": {"1": kot_object(ad1, r1, z1)}}),
        move(["$uidOf:1"]),
        session({"action": "save"}, completed(done([layer_state(changed=1)])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": kot_object(ad1, moved(r1), z1)}}),
    ])
    k = next(n)
    (_, s1, q1, w1), (_, s2, q2, w2) = serbest
    case("Z'si isteğe bağlı tablonun (z = 2) satırları taşınıp kaydedilir: Z'li olan Z'leriyle, Z'siz olan Z'siz", [
        copy_kot(k), add_kot_layer(k, "serbest", "Serbest"), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [1, 2]},
                completed(done([layer_state()], ["$uidOf:1", "$uidOf:2"])),
                {"ids": [1, 2], "fields": {"1": kot_object(s1, q1, w1), "2": kot_object(s2, q2, w2)}}),
        move(["$uidOf:1", "$uidOf:2"]),
        session({"action": "save"}, completed(done([layer_state(changed=2)])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [1, 2]},
                completed(done([layer_state()], ["$uidOf:3", "$uidOf:4"])),
                {"ids": [3, 4], "fields": {"3": kot_object(s1, moved(q1), w1), "4": kot_object(s2, moved(q2), w2)}}),
    ])
    k = next(n)
    case("Z'si isteğe bağlı tabloya yeni alanlar: Z'li olan Z'leriyle, Z'siz olan Z'siz yazılır", [
        copy_kot(k), add_kot_layer(k, "serbest", "Serbest"), start(),
        draw(ring, {"ad": "Yeni kotlu"}, 1, zs=zs),
        draw(flat, {"ad": "Yeni kotsuz"}, 2),
        session({"action": "save"}, completed(done([layer_state(added=2, keys=[3, 4])])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [3, 4]},
                completed(done([layer_state()], ["$uidOf:3", "$uidOf:4"])),
                {"ids": [3, 4], "fields": {"3": kot_object("Yeni kotlu", ring, zs),
                                           "4": kot_object("Yeni kotsuz", flat, None)}}),
    ])
    k = next(n)
    case("Z isteyen tabloya Z'siz alan yazılmaz: kayıt reddeder, alan bekler; Kot ver'le Z'leri verilince yazılır", [
        copy_kot(k), add_kot_layer(k, "kotlu", "Kotlu"), start(),
        draw(ring, {"ad": "Yeni"}, 1),
        session({"action": "save"},
                failed("data_save_failed", "“Kotlu” " + unsaved + no_z, "layers[0]", ["$uidOf:1"]), {"ids": [1]}),
        session({"action": "status"}, completed(done([layer_state(added=1)]))),
        kot_rows([3], []),
        set_zs(1, ring, zs),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[3])])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": kot_object("Yeni", ring, zs)}}),
    ])
    k = next(n)
    case("Z almayan tabloya Z'li alan yazılmaz: kayıt reddeder, alan bekler; Kot ver'le Z'leri kaldırılınca yazılır", [
        copy(k), add_layer(k), start(),
        draw(NEW_RING, NEW_ATTRS, 1, zs=zs),
        session({"action": "save"},
                failed("data_save_failed", "“Parseller” " + unsaved + has_z, "layers[0]", ["$uidOf:1"]),
                {"ids": [1]}),
        rows_of([11], rows_answer([])),
        set_zs(1, NEW_RING, None),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[11])])), {"ids": []}),
        rows_of([11], rows_answer([NEW_ROW])),
    ])
    k = next(n)
    # The missing Z between two along the path: halfway, as its two edges are as long (Yol boyunca doldur).
    case("Eksik kotlu alan hiçbir tabloya yazılmaz: kayıt reddeder; kotları doldurulunca yazılır", [
        copy_kot(k), add_kot_layer(k, "serbest", "Serbest"), start(),
        draw(ring, {"ad": "Eksik"}, 1, zs=[1045.0, None, 1046.0, 1045.5]),
        session({"action": "save"},
                failed("data_save_failed", "“Serbest” " + unsaved + gaps, "layers[0]", ["$uidOf:1"]), {"ids": [1]}),
        kot_rows([3], []),
        set_zs(1, ring, zs),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[3])])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": kot_object("Eksik", ring, zs)}}),
    ])
    # A table of texts (docs/adr/9114 §4): a text stands at its row's Z and is written back at its own, the same rule.
    k = next(n)
    (_, w1, at1, tz1), _ = KOT_TEXTS
    case("Z isteyen yazı tablosunun satırı Z'siyle yazı olarak alınır; taşınıp kaydedilince Z'si değişmez", [
        copy_kot(k), add_kot_texts(k), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                completed(done([layer_state()], ["$uidOf:1"])),
                {"ids": [1], "fields": {"1": kot_text(w1, at1, tz1)}}),
        move(["$uidOf:1"]),
        session({"action": "save"}, completed(done([layer_state(changed=1)])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": kot_text(w1, moved([at1])[0], tz1)}}),
    ])
    k = next(n)
    at = (600040.0, 4410080.0)
    case("Z isteyen yazı tablosuna Z'siz yazı yazılmaz: kayıt reddeder, yazı bekler; Kot ver'le Z'si verilince yazılır", [
        copy_kot(k), add_kot_texts(k), start(),
        write_text("Yeni", at, 1),
        session({"action": "save"},
                failed("data_save_failed", "“Kotlu yazılar” " + unsaved + no_z_point, "layers[0]", ["$uidOf:1"]),
                {"ids": [1]}),
        set_text_z(1, "Yeni", at, 1044.0),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[3])])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [3]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": kot_text("Yeni", at, 1044.0)}}),
    ])
    # Measures as Zs (docs/adr/0584 §2, plan/geometri.md GM-37): a save neither makes one up (0) nor drops one.
    no_m = "nesnenin ölçüsü (M) yok, tablonun geometri sütunu her köşede M ister; rotayı kalibre edin."
    has_m = "nesnenin ölçüleri (M) var, tablonun geometri sütunu M almaz; M'li bir tabloya yazın."
    some_m = "bazı köşelerin ölçüsü (M) var, bazılarının yok; rotayı kalibre edin."
    path = [(600100.0, 4410120.0), (600130.0, 4410120.0), (600130.0, 4410160.0)]
    ms = [0.0, 30.0, 70.0]
    (_, rota, rota_path, rota_ms), = M_TABLES["olculu"][1]
    k = next(n)
    case("M isteyen tablonun satırı ölçüleriyle alınır; taşınıp kaydedilince ölçüleri değişmez", [
        copy_kot(k), add_m_layer(k, "olculu", "Rotalar"), start(),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                completed(done([layer_state()], ["$uidOf:1"])),
                {"ids": [1], "fields": {"1": m_object(rota, rota_path, rota_ms)}}),
        move(["$uidOf:1"]),
        session({"action": "save"}, completed(done([layer_state(changed=1)])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [1]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": m_object(rota, moved(rota_path), rota_ms)}}),
    ])
    k = next(n)
    case("M isteyen tabloya ölçüsüz çizgi yazılmaz (0 uydurulmaz): kayıt reddeder; ölçüleri verilince yazılır", [
        copy_kot(k), add_m_layer(k, "olculu", "Rotalar"), start(),
        draw_line(path, "Yeni", 1),
        session({"action": "save"},
                failed("data_save_failed", "“Rotalar” " + unsaved + no_m, "layers[0]", ["$uidOf:1"]), {"ids": [1]}),
        kot_rows([2], []),
        set_ms(1, path, ms),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[2])])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [2]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": m_object("Yeni", path, ms)}}),
    ])
    k = next(n)
    case("M isteyen tabloya kısmen ölçülü çizgi yazılmaz: kayıt reddeder", [
        copy_kot(k), add_m_layer(k, "olculu", "Rotalar"), start(),
        draw_line(path, "Eksik", 1, ms=[0.0, None, 70.0]),
        session({"action": "save"},
                failed("data_save_failed", "“Rotalar” " + unsaved + some_m, "layers[0]", ["$uidOf:1"]),
                {"ids": [1]}),
        kot_rows([2], []),
    ])
    k = next(n)
    case("M almayan tabloya ölçülü çizgi yazılmaz (ölçüler düşürülmez): kayıt reddeder; ölçüleri kaldırılınca yazılır", [
        copy_kot(k), add_m_layer(k, "cizgiler", "Çizgiler"), start(),
        draw_line(path, "Ölçülü", 1, ms=ms),
        session({"action": "save"},
                failed("data_save_failed", "“Çizgiler” " + unsaved + has_m, "layers[0]", ["$uidOf:1"]),
                {"ids": [1]}),
        kot_rows([2], []),
        set_ms(1, path, [None] * len(path)),
        session({"action": "save"}, completed(done([layer_state(added=1, keys=[2])])), {"ids": []}),
        session({"action": "take", "layers": ["layer-1"], "keys": [2]},
                completed(done([layer_state()], ["$uidOf:2"])),
                {"ids": [2], "fields": {"2": m_object("Ölçülü", path, None)}}),
    ])
    return out


def setup():
    return {
        "format": "kentos.document", "version": 1, "name": "Veri katmanının düzenleme oturumu",
        "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                     "plotScale": 1000, "workspace": "gis", "drawingFont": "barlow"},
        "origin": {"x": 600000, "y": 4410000},
        "layers": [{"id": "cizim", "name": "Çizim", "type": "layer", "visible": True, "locked": False,
                    "expanded": True, "style": {"color": "ink", "lineType": "continuous", "lineWeight": 0.25},
                    "children": []}],
        "activeLayer": "cizim", "entities": [], "styles": {"items": [], "categories": []},
    }


def document():
    return {
        "format": "kentos.command-cases", "version": 1, "command": COMMAND, "commandVersion": 1,
        "title": "Veri katmanının düzenleme oturumu",
        "note": "ADR 9103. GeoPackage'ı bu betik sqlite3 ile yazar (fixtures/data/v1/oturum.gpkg; R*Tree dizini ve "
                "§F.3 tetikleyicileri); her durum kendi kopyasına yazar ve veri katmanını kendisi ekler. Beklentiler "
                "sözleşmenin kurallarıyla burada hesaplanır: retler ve sırası, katmanın yazacakları, kaydetmenin tabloya "
                "yazdığı ve çizimden çıkardığı, geri alma, bitirme, satır alma, tablonun reddi; Z'li tablolar "
                "(fixtures/data/v1/oturum-kot.gpkg: Z isteyen ve Z'si isteğe bağlı alan tabloları, Z isteyen yazı "
                "tablosu; ADR 9407 karar 28) ve aynı dosyada M isteyen ve M almayan çizgi tabloları (ADR 0584 §2: "
                "kayıt M'yi uydurmaz ve düşürmez; plan/geometri.md GM-37).",
        "setup": setup(),
        "cases": cases(),
    }


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        if OUT.read_text() != text:
            print("cad.layers.session.json differs from what the script writes", file=sys.stderr)
            sys.exit(1)
        print(f"{len(document()['cases'])} cases as on disk")
        return
    write_gpkg()
    write_kot_gpkg()
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(document()['cases'])} cases; {GPKG.relative_to(ROOT)}, {KOT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
