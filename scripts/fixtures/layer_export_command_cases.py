"""Writes fixtures/commands/v1/cad.layers.export.json: the shared cases of `cad.layers.export` v1 (docs/adr/9106).

Every expectation is worked out here from the contract's rules (crates/shared/commands/src/gis/cad_layers_export.rs):
which objects or rows are written (the selection, the box, the condition), the fields chosen, renamed and given their
labels, the geometry made one kind (an area's outline for a line), multi-part, with Z (docs/adr/9407 decision 28: the
layer's own without `z`, each object its own when some have Zs, asked of a Shapefile and a PostGIS table, a line missing
a Z left out of a table with Z); the table read back through
`cad.layers.rows` once the written table is added to the map; a CSV's and a GeoJSON's text read back whole; a
Shapefile's `.cpg` and `.prj`; the refusals and their order. No KentOS code is used.

The data layer reads fixtures/data/v1/satirlar.gpkg, which scripts/fixtures/layer_rows_command_cases.py writes; its rows
are that script's own definition. The `.prj` text is fixtures/crs/v1/esri-prj.json's. The desktop
(crates/native/application/tests/all/fixtures) and Python (python/tests/test_command_cases.py) run them.

    python3 scripts/fixtures/layer_export_command_cases.py           # writes the file
    python3 scripts/fixtures/layer_export_command_cases.py --check   # compares the cases with the ones on disk
"""
import copy
import importlib.util
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1/cad.layers.export.json"
ADDRESS = "$fixture:data/v1/satirlar.gpkg"
PRJ_5256 = json.loads((ROOT / "fixtures/crs/v1/esri-prj.json").read_text("utf-8"))["prj"]["5256"]


def _rows_of_the_table():
    spec = importlib.util.spec_from_file_location("rows_cases", ROOT / "scripts/fixtures/layer_rows_command_cases.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.ROWS


TABLE = _rows_of_the_table()


def _kot_tables():
    spec = importlib.util.spec_from_file_location("session_cases", ROOT / "scripts/fixtures/layer_session_command_cases.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.KOT_TABLES


# The Z GeoPackage scripts/fixtures/layer_session_command_cases.py writes: `serbest`'s column takes Z as each row has
# it (z = 2), its first row with Zs and its second without (docs/adr/9407 decision 28).
KOT_ADDRESS = "$fixture:data/v1/oturum-kot.gpkg"
SERBEST = _kot_tables()["serbest"][1]
STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}

# The point layer's objects: use, area, state code.
POINTS = [("Konut", "120", "1"), ("Park", "480.5", "2"), ("Konut", "900", "1"), ("Ticaret", "1500", None),
          ("Eğitim", "60", "2")]
DURUM = [{"code": "1", "label": "Sağlam"}, {"code": "2", "label": "Bakımda"}]


def xy(i):
    return 600000.0 + 10 * i, 4410000.0 + 5 * i


def entities():
    out = []
    for i, (use, area, state) in enumerate(POINTS):
        attrs = {"kullanim": use, "alan": area}
        if state is not None:
            attrs["durum"] = state
        x, y = xy(i)
        out.append({"kind": "point", "id": i + 1, "layerId": "noktalar", "attrs": attrs, "p": {"x": x, "y": y}})
    out.append({"kind": "point", "id": 20, "layerId": "karisik", "attrs": {"ad": "A"}, "p": {"x": 600100.0, "y": 4410100.0}})
    out.append({"kind": "text", "id": 21, "layerId": "karisik", "attrs": {"ad": "B"}, "p": {"x": 600110.0, "y": 4410100.0},
                "text": "Yazı", "height": 2.5, "rotation": 0})
    # Zs (docs/adr/9407 decision 28): points all with Zs, points with and without, lines one of which misses a Z.
    for lid, oid, ad, x, y, z in KOT_POINTS:
        p = {"x": x, "y": y}
        if z is not None:
            p["z"] = z
        out.append({"kind": "point", "id": oid, "layerId": lid, "attrs": {"ad": ad}, "p": p})
    for oid, ad, points in KOT_LINES:
        if all(z is None for _, _, z in points):
            pts = [{"x": x, "y": y} for x, y, _ in points]
        else:
            pts = [{"x": x, "y": y, "z": z} for x, y, z in points]
        out.append({"kind": "polyline", "id": oid, "layerId": "eksik", "attrs": {"ad": ad}, "pts": pts})
    # Measures (docs/adr/0224): calibrated routes, and a layer of one measured line and one without.
    for lid, oid, ad, points in ROUTES:
        line = {"kind": "polyline", "id": oid, "layerId": lid, "attrs": {"ad": ad},
                "pts": [{"x": x, "y": y} for x, y, _ in points]}
        if any(m is not None for _, _, m in points):
            line["ms"] = [m for _, _, m in points]
        out.append(line)
    # A point of two parts and one of one (plan/geometri.md GM-38): the first is no row of a single point's column.
    out.append({"kind": "point", "id": 70, "layerId": "cok", "attrs": {"ad": "Çift"}, "p": {"x": 600700.0, "y": 4410700.0},
                "parts": [{"p": {"x": 600710.0, "y": 4410700.0}}]})
    out.append({"kind": "point", "id": 71, "layerId": "cok", "attrs": {"ad": "Tek"}, "p": {"x": 600720.0, "y": 4410700.0}})
    return out


# Points with Zs: their layer, id, name, x, y, Z (none: without).
KOT_POINTS = [
    ("kotlu", 30, "K1", 600200.0, 4410200.0, 1043.25),
    ("kotlu", 31, "K2", 600210.0, 4410200.0, 1043.5),
    ("karma", 40, "Z1", 600300.0, 4410300.0, 1044.0),
    ("karma", 41, "D1", 600310.0, 4410300.0, None),
]
# Lines: id, name, vertices (x, y, Z); the first misses its middle Z (eksik kot).
KOT_LINES = [
    (50, "Eksik", [(600400.0, 4410400.0, 1043.0), (600410.0, 4410400.0, None), (600420.0, 4410400.0, 1045.0)]),
    (51, "Düz", [(600400.0, 4410410.0, None), (600420.0, 4410410.0, None)]),
    (52, "Kotlu", [(600400.0, 4410420.0, 1043.0), (600420.0, 4410420.0, 1044.0)]),
]
# Lines with measures: their layer, id, name, vertices (x, y, M; none: without).
ROUTES = [
    ("rotalar", 60, "R1", [(600500.0, 4410500.0, 0.0), (600530.0, 4410500.0, 30.0), (600530.0, 4410540.0, 70.0)]),
    ("rotalar", 61, "R2", [(600500.0, 4410550.0, 100.0), (600520.0, 4410550.0, 120.0)]),
    ("yari-rota", 62, "Ölçülü", [(600600.0, 4410600.0, 0.0), (600620.0, 4410600.0, 20.0)]),
    ("yari-rota", 63, "Ölçüsüz", [(600600.0, 4410610.0, None), (600620.0, 4410610.0, None)]),
]


TABLE_FIELDS = [{"name": "ada", "kind": "integer"}, {"name": "parsel", "kind": "integer"},
                {"name": "mahalle", "kind": "text"}, {"name": "alan", "kind": "decimal"},
                {"name": "kullanim", "kind": "text"}]


def layer(lid, name, **more):
    node = {"id": lid, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": STYLE, "children": []}
    node.update(more)
    return node


SETUP = {
    "format": "kentos.document",
    "version": 1,
    "name": "Katmanı dışa aktar",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                 "plotScale": 1000, "workspace": "gis", "drawingFont": "barlow"},
    "origin": {"x": 600000, "y": 4410000},
    "layers": [
        layer("noktalar", "Noktalar", geometry="point",
              fields=[{"name": "kullanim", "kind": "text"}, {"name": "alan", "kind": "decimal"},
                      {"name": "durum", "kind": "text", "values": DURUM}]),
        layer("karisik", "Karışık", fields=[{"name": "ad", "kind": "text"}]),
        layer("parseller", "Parseller", geometry="area",
              data={"driver": "gpkg", "address": ADDRESS, "table": "parseller", "key": "fid",
                    "geometry": {"column": "geom", "typeName": "POLYGON", "srid": 5256}},
              fields=TABLE_FIELDS),
        {"id": "grup", "name": "Grup", "type": "group", "visible": True, "locked": False, "expanded": True,
         "style": STYLE, "children": []},
        layer("altlik", "OpenStreetMap", service={"kind": "xyz", "url": "https://tile.openstreetmap.org/{z}/{x}/{y}.png", "maxZoom": 19}),
        layer("kotlu", "Kotlu", geometry="point", fields=[{"name": "ad", "kind": "text"}]),
        layer("karma", "Karma", geometry="point", fields=[{"name": "ad", "kind": "text"}]),
        layer("eksik", "Eksik", geometry="line", fields=[{"name": "ad", "kind": "text"}]),
        layer("rotalar", "Rotalar", geometry="line", fields=[{"name": "ad", "kind": "text"}]),
        layer("yari-rota", "Yarı rota", geometry="line", fields=[{"name": "ad", "kind": "text"}]),
        layer("cok", "Çok parçalı", geometry="point", fields=[{"name": "ad", "kind": "text"}]),
        layer("serbest", "Serbest", geometry="area",
              data={"driver": "gpkg", "address": KOT_ADDRESS, "table": "serbest", "key": "fid",
                    "geometry": {"column": "geom", "typeName": "POLYGON", "srid": 5256, "z": True}},
              fields=[{"name": "ad", "kind": "text"}]),
    ],
    "activeLayer": "noktalar",
    "entities": entities(),
    "styles": {"items": [], "categories": []},
}


# ── What is written, worked out here ────────────────────────────────────────────────────────────────────────

def num(v):
    """A number as WKT and a table read it back: an integral one bare, else its shortest form."""
    v = float(v)
    return str(int(v)) if v.is_integer() else repr(v)


def ring(r):
    s = r["side"]
    return [(r["x"], r["y"]), (r["x"] + s, r["y"]), (r["x"] + s, r["y"] + s), (r["x"], r["y"] + s), (r["x"], r["y"])]


def coords(pts, z=False):
    return ", ".join(f"{num(x)} {num(y)}" + (" 0" if z else "") for x, y in pts)


def polygon_wkt(r, kind="POLYGON", z=False):
    dims = " Z" if z else ""
    body = f"(({coords(ring(r), z)}))"
    if kind == "MULTIPOLYGON":
        return f"MULTIPOLYGON{dims} ({body})"
    if kind == "LINESTRING":
        return f"LINESTRING{dims} ({coords(ring(r), z)})"
    return f"POLYGON{dims} {body}"


def table_attrs(r, fields):
    out = {}
    for name, to in fields:
        v = r[name]
        if v is None:
            continue
        out[to] = v if isinstance(v, str) else num(v)
    return out


def completed(output, warnings=None):
    return {"status": "completed", "output": output, "warnings": warnings or []}


def refused(code, message, path):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


def exported(fmt, files, table, written, fields, geometry, srid, layer=None, warnings=None):
    out = {"format": fmt, "files": files}
    if table is not None:
        out["table"] = table
    out["written"] = written
    out["fields"] = fields
    if geometry is not None:
        out["geometry"] = geometry
    if srid is not None:
        out["srid"] = srid
    if layer is not None:
        out["layer"] = layer
    out["revision"] = "$current"
    return completed(out, warnings)


def export(inp, result, op="execute"):
    return {"op": op, "input": inp, "result": result}


def rows_step(layer, fields, rows, geometry=False):
    inp = {"layer": layer, "count": True, "limit": 1000}
    if geometry:
        inp["geometry"] = True
    out = {"fields": fields, "rows": rows, "offset": 0, "total": len(rows), "checked": "source"}
    return {"op": "execute", "command": "cad.layers.rows", "input": inp, "result": completed(out)}


def read_file(path, returns, kind="text"):
    return {"op": "readFile", "from": path, "as": kind, "returns": returns}


def case(name, steps, setup=None):
    out = {"name": name, "steps": steps}
    if setup is not None:
        out["setup"] = setup
    return out


def table_rows(rows, fields, geometry=None, kind="POLYGON", z=False):
    out = []
    for i, r in enumerate(rows):
        row = {"key": i + 1, "attrs": table_attrs(r, fields)}
        if geometry:
            row["wkt"] = polygon_wkt(r, kind, z)
        out.append(row)
    return out


def needs_input(code, message, path):
    return {"status": "needs_input", "error": {"code": code, "message": message, "path": path}}


ALL = [(f, f) for f in ["ada", "parsel", "mahalle", "alan", "kullanim"]]
SKIPPED_TEXT = [{"code": "export_skipped", "message": "1 nesne yazılamadı; ilki: yazı ya da ölçü bir geometri sütununa yazılmaz."}]


def cases():
    out = []
    konut = [r for r in TABLE if r["kullanim"] == "Konut"]
    tmp = lambda name: f"$tmp:disa/{name}"

    # GeoPackage: the data layer's rows a condition keeps, the table added to the map and read back.
    out.append(case("GeoPackage: süzgecin tuttuğu satırlar yeni tabloya, haritaya eklenip geri okunur", [
        export({"layer": "parseller", "format": "gpkg", "path": tmp("konut.gpkg"), "name": "konut",
                "filter": "kullanim = 'Konut'", "addToMap": True},
               exported("gpkg", [tmp("konut.gpkg")], "konut", len(konut), [f for f, _ in ALL], "POLYGON", 5256,
                        "layer-1")),
        rows_step("layer-1", [f for f, _ in ALL], table_rows(konut, ALL, True), geometry=True),
    ]))
    # Fields chosen, renamed, in their order.
    chosen = [("kullanim", "kullanim"), ("ada", "ada_no")]
    out.append(case("GeoPackage: alanlar seçilir, sırası ve adı verilir", [
        export({"layer": "parseller", "format": "gpkg", "path": tmp("alanlar.gpkg"), "name": "secilen",
                "fields": [{"name": "kullanim"}, {"name": "ada", "to": "ada_no"}], "keys": [1, 2, 3], "addToMap": True},
               exported("gpkg", [tmp("alanlar.gpkg")], "secilen", 3, ["kullanim", "ada_no"], "POLYGON", 5256, "layer-1")),
        rows_step("layer-1", ["kullanim", "ada_no"], table_rows(TABLE[:3], chosen)),
    ]))
    # The geometry made one kind: an area's outline as a line; multi-part; with Z.
    for title, extra, kind, z in [
        ("alanın çevresi çizgi olarak yazılır", {"geometry": "line"}, "LINESTRING", False),
        ("çok parçalıya zorlanır", {"multi": True}, "MULTIPOLYGON", False),
        ("Z boyutu eklenir (kotsuz nesne 0)", {"z": True}, "POLYGON", True),
    ]:
        inp = {"layer": "parseller", "format": "gpkg", "path": tmp(f"geo-{kind}-{z}.gpkg"), "name": "geo",
               "keys": [4, 5], "fields": [{"name": "parsel"}], "addToMap": True, **extra}
        type_name = kind + (" Z" if z else "")
        out.append(case(f"GeoPackage: {title}", [
            export(inp, exported("gpkg", [inp["path"]], "geo", 2, ["parsel"], type_name, 5256, "layer-1")),
            rows_step("layer-1", ["parsel"], table_rows(TABLE[3:5], [("parsel", "parsel")], True, kind, z),
                      geometry=True),
        ]))
    # The selection, the box.
    box = [600040.0, 4410040.0, 600160.0, 4410110.0]
    meets = [r for r in TABLE if r["x"] <= box[2] and r["x"] + r["side"] >= box[0] and r["y"] <= box[3]
             and r["y"] + r["side"] >= box[1]]
    out.append(case("GeoPackage: kutuya değen satırlar", [
        export({"layer": "parseller", "format": "gpkg", "path": tmp("kutu.gpkg"), "name": "kutu", "bbox": box,
                "fields": [{"name": "ada"}, {"name": "parsel"}], "addToMap": True},
               exported("gpkg", [tmp("kutu.gpkg")], "kutu", len(meets), ["ada", "parsel"], "POLYGON", 5256, "layer-1")),
        rows_step("layer-1", ["ada", "parsel"], table_rows(meets, [("ada", "ada"), ("parsel", "parsel")])),
    ]))
    # The target there: refused; written over the table; added to.
    def first_in(file):
        return {"layer": "parseller", "format": "gpkg", "path": tmp(file), "name": "var", "keys": [1, 2],
                "fields": [{"name": "ada"}]}

    first = first_in("var1.gpkg")
    out.append(case("Var olan tablo: verilmezse yazılmaz (target_exists)", [
        export(first, exported("gpkg", [tmp("var1.gpkg")], "var", 2, ["ada"], "POLYGON", 5256)),
        export(first, refused("target_exists", "“var” tablosu GeoPackage kaynağında var. Üstüne yazmayı, katmanı "
                              "değiştirmeyi ya da eklemeyi seçin (existing).", "existing")),
    ]))
    first = first_in("var2.gpkg")
    out.append(case("Var olan tablo: katmanı değiştir (tablo yeniden yapılır)", [
        export(first, exported("gpkg", [tmp("var2.gpkg")], "var", 2, ["ada"], "POLYGON", 5256)),
        export({**first, "keys": [7], "existing": "replaceLayer", "addToMap": True},
               exported("gpkg", [tmp("var2.gpkg")], "var", 1, ["ada"], "POLYGON", 5256, "layer-1")),
        rows_step("layer-1", ["ada"], table_rows([TABLE[6]], [("ada", "ada")])),
    ]))
    first = first_in("var3.gpkg")
    out.append(case("Var olan tablo: ekle; tabloda olmayan alan bırakılır (field_left_out)", [
        export(first, exported("gpkg", [tmp("var3.gpkg")], "var", 2, ["ada"], "POLYGON", 5256)),
        export({**first, "keys": [9], "fields": [{"name": "ada"}, {"name": "mahalle"}], "existing": "append",
                "addToMap": True},
               exported("gpkg", [tmp("var3.gpkg")], "var", 1, ["ada", "mahalle"], "POLYGON", 5256, "layer-1",
                        [{"code": "field_left_out", "message": "Eklenen tabloda “mahalle” alanı yok; değerleri yazılmadı.",
                          "path": "fields"}])),
        # The layer added has the table's fields: the one left out is not among them.
        rows_step("layer-1", ["ada"], [
            {"key": i + 1, "attrs": {"ada": num(r["ada"])}} for i, r in enumerate([TABLE[0], TABLE[1], TABLE[8]])
        ]),
    ]))
    first = first_in("var4.gpkg")
    out.append(case("Var olan dosya: üstüne yaz (dosyanın öbür tabloları gider)", [
        export(first, exported("gpkg", [tmp("var4.gpkg")], "var", 2, ["ada"], "POLYGON", 5256)),
        export({**first, "name": "yeni", "keys": [3], "existing": "overwriteFile", "addToMap": True},
               exported("gpkg", [tmp("var4.gpkg")], "yeni", 1, ["ada"], "POLYGON", 5256, "layer-1")),
        rows_step("layer-1", ["ada"], table_rows([TABLE[2]], [("ada", "ada")])),
    ]))
    # A drawing layer: its points; a text left out of a table with geometry, said.
    pts = [{"key": i + 1, "attrs": {k: v for k, v in [("kullanim", u), ("alan", num(a)), ("durum", s)] if v is not None}}
           for i, (u, a, s) in enumerate(POINTS)]
    out.append(case("Çizim katmanı: noktaları GeoPackage'a", [
        export({"layer": "noktalar", "format": "gpkg", "path": tmp("noktalar.gpkg"), "addToMap": True},
               exported("gpkg", [tmp("noktalar.gpkg")], "noktalar", 5, ["kullanim", "alan", "durum"], "POINT", 5256,
                        "layer-1")),
        rows_step("layer-1", ["kullanim", "alan", "durum"], pts),
    ]))
    out.append(case("Çizim katmanı: yazı geometri sütununa yazılmaz, sayılıp söylenir", [
        export({"layer": "karisik", "format": "gpkg", "path": tmp("karisik.gpkg"), "geometry": "point"},
               exported("gpkg", [tmp("karisik.gpkg")], "karisik", 1, ["ad"], "POINT", 5256, None, SKIPPED_TEXT)),
    ]))
    # GeoJSON: the project's coordinates, typed values, the labels of a listed field.
    features = []
    for i, (u, a, s) in enumerate(POINTS):
        x, y = xy(i)
        props = {"kullanim": u, "alan": float(a)}
        if s is not None:
            props["durum"] = next(d["label"] for d in DURUM if d["code"] == s)
        features.append({"type": "Feature", "properties": props,
                         "geometry": {"type": "Point", "coordinates": [x, y]}, "kentos": {"layer": "Noktalar"}})
    out.append(case("GeoJSON: proje koordinatları, sayılar sayı, listeli alan etiketiyle", [
        export({"layer": "noktalar", "format": "geojson", "path": tmp("noktalar.geojson"),
                "fields": [{"name": "kullanim"}, {"name": "alan"}, {"name": "durum", "labels": True}],
                "options": {"projectCoordinates": True}},
               exported("geojson", [tmp("noktalar.geojson")], None, 5, ["kullanim", "alan", "durum"], "POINT", 5256)),
        read_file(tmp("noktalar.geojson"), {"type": "FeatureCollection", "name": "Noktalar", "crs": "$any",
                                            "features": features}, "json"),
    ]))
    # CSV: WKT, comma; X and Y, a semicolon; Windows-1254.
    head = "kullanim,alan,durum,wkt\r\n"
    lines = "".join(f"{u},{num(a)},{s or ''},POINT ({num(xy(i)[0])} {num(xy(i)[1])})\r\n"
                    for i, (u, a, s) in enumerate(POINTS))
    out.append(case("CSV: alanlar ve WKT, virgülle", [
        export({"layer": "noktalar", "format": "csv", "path": tmp("noktalar.csv")},
               exported("csv", [tmp("noktalar.csv")], None, 5, ["kullanim", "alan", "durum"], "POINT", None)),
        read_file(tmp("noktalar.csv"), head + lines),
    ]))
    head_xy = "kullanim;x;y\r\n"
    lines_xy = "".join(f"{u};{num(xy(i)[0])};{num(xy(i)[1])}\r\n" for i, (u, _, _) in enumerate(POINTS))
    out.append(case("CSV: X ve Y sütunları, noktalı virgül, Windows-1254", [
        export({"layer": "noktalar", "format": "csv", "path": tmp("xy.csv"), "fields": [{"name": "kullanim"}],
                "encoding": "windows1254", "options": {"separator": ";", "xy": True}},
               exported("csv", [tmp("xy.csv")], None, 5, ["kullanim"], "POINT", None)),
        read_file(tmp("xy.csv"), head_xy + lines_xy, "windows1254"),
    ]))
    out.append(case("CSV: değeri ayırıcı ya da tırnak taşıyan hücre tırnağa alınır", [
        export({"layer": "noktalar", "format": "csv", "path": tmp("geometrisiz.csv"), "geometry": "none",
                "fields": [{"name": "kullanim", "to": "kullanım, tür"}], "keys": None},
               exported("csv", [tmp("geometrisiz.csv")], None, 5, ["kullanım, tür"], None, None)),
        read_file(tmp("geometrisiz.csv"), "\"kullanım, tür\"\r\n" + "".join(f"{u}\r\n" for u, _, _ in POINTS)),
    ]))
    # Shapefile: its files, the .cpg naming the encoding, the .prj the system.
    for enc, cpg in [("utf8", "UTF-8"), ("windows1254", "1254")]:
        files = [tmp(f"shp-{enc}/noktalar.{e}") for e in ("shp", "shx", "dbf", "prj", "cpg")]
        out.append(case(f"Shapefile ({cpg}): dosyaları, .cpg kodlamayı, .prj sistemi söyler", [
            export({"layer": "noktalar", "format": "shapefile", "path": tmp(f"shp-{enc}/noktalar.shp"), "encoding": enc},
                   exported("shapefile", files, None, 5, ["kullanim", "alan", "durum"], "POINT", 5256)),
            read_file(tmp(f"shp-{enc}/noktalar.cpg"), cpg),
            read_file(tmp(f"shp-{enc}/noktalar.prj"), PRJ_5256),
        ]))
    # KML: always WGS 84.
    out.append(case("KML: her zaman WGS 84", [
        export({"layer": "noktalar", "format": "kml", "path": tmp("noktalar.kml")},
               exported("kml", [tmp("noktalar.kml")], None, 5, ["kullanim", "alan", "durum"], "POINT", 4326)),
        read_file(tmp("noktalar.kml"), "$any"),
    ]))
    # KML's symbols (docs/adr/9112 §4): the layer's style, its colour, none.
    out += kml_symbol_cases(tmp)
    # Plan: the rows made, nothing written.
    out.append(case("Plan: yazılacak satırları sayar, hiçbir şey yazmaz", [
        export({"layer": "parseller", "format": "gpkg", "path": tmp("plan.gpkg"), "filter": "kullanim = 'Konut'"},
               exported("gpkg", [], "parseller", len(konut), [f for f, _ in ALL], "POLYGON", 5256), op="plan"),
    ]))
    # Refusals, in their order.
    out += [
        case("Ret: katman verilmedi", [export({"layer": " ", "format": "gpkg", "path": tmp("x.gpkg")},
                                              refused("no_layer", "Dışa aktarılacak katmanı (layer) verin.", "layer"))]),
        case("Ret: dosya yolu yok", [export({"layer": "noktalar", "format": "shapefile"},
                                            refused("no_target", "Yazılacak dosyanın yolunu verin (path).", "path"))]),
        case("Ret: PostGIS'in adresi yok", [export({"layer": "noktalar", "format": "postgis"}, refused(
            "no_target", "PostGIS'e yazmak için veritabanının adresini verin (address): "
            "postgresql://kullanıcı@sunucu:port/veritabanı.", "address"))]),
        case("Ret: biçimde olmayan seçenek", [export(
            {"layer": "noktalar", "format": "gpkg", "path": tmp("x.gpkg"), "options": {"separator": ";"}},
            refused("invalid_option", "Ayırıcı bu biçimde yoktur; GeoPackage için verilmez.", "options.separator"))]),
        case("Ret: Shapefile alan adı 10 karakteri geçer", [export(
            {"layer": "noktalar", "format": "shapefile", "path": tmp("x.shp"),
             "fields": [{"name": "kullanim", "to": "kullanim_turu"}]},
            refused("invalid_name", "Alanın yazılacak adı boş ya da 10 karakterden uzun olamaz.", "fields[0].to"))]),
        case("Ret: katman yok", [export({"layer": "yok", "format": "gpkg", "path": tmp("x.gpkg")},
                                        refused("layer_not_found", "“yok” kimlikli katman çizimde yok.", "layer"))]),
        case("Ret: grup", [export({"layer": "grup", "format": "gpkg", "path": tmp("x.gpkg")}, refused(
            "not_a_layer", "“Grup” bir katman grubu; dışa aktarılan bir katmandır. Grubun bir katmanını verin.",
            "layer"))]),
        case("Ret: alan yok", [export({"layer": "noktalar", "format": "gpkg", "path": tmp("x.gpkg"),
                                       "fields": [{"name": "kat"}]},
                                      refused("field_not_found", "“kat” alanı “Noktalar” katmanında yok.",
                                              "fields[0].name"))]),
        case("Ret: süzgeç derlenmiyor", [export({"layer": "noktalar", "format": "gpkg", "path": tmp("x.gpkg"),
                                                 "filter": "kullanim ="},
                                                refused("invalid_expression", "$any", "filter"))]),
        case("Ret: hiçbir şey kalmadı", [export({"layer": "parseller", "format": "gpkg", "path": tmp("bos.gpkg"),
                                                 "filter": "ada > 10000"}, refused(
            "nothing_to_export", "Yazılacak nesne kalmadı: seçim, kutu ve süzgeç hiçbir nesne bırakmadı.", "layer"))]),
    ]
    # A map service's layer (no object, no row), a system the project cannot write in, a target that cannot be made
    # (a path inside a file).
    out.extend([
        case("Ret: harita servisi katmanı", [export({"layer": "altlik", "format": "gpkg", "path": tmp("servis.gpkg")},
                                                    refused("service_layer", "“OpenStreetMap” bir harita servisinden "
                                                            "çizilir; nesnesi ya da satırı yoktur.", "layer"))]),
        case("Ret: bilinmeyen sistem", [export({"layer": "noktalar", "format": "gpkg", "path": tmp("sistem.gpkg"),
                                                "srid": 999999}, refused("unknown_srid", "$any", "srid"))]),
        case("Ret: hedef yapılamıyor (bir dosyanın içinde)", [
            export({"layer": "noktalar", "format": "gpkg", "path": "$fixture:geopackage/v1/qgis.gpkg/alt.gpkg"},
                   refused("source_unreachable", "$any", None))]),
    ])
    # A file there already: refused unless written over.
    out.append(case("Ret: dosya var (CSV)", [
        export({"layer": "noktalar", "format": "csv", "path": tmp("var.csv"), "fields": [{"name": "kullanim"}],
                "geometry": "none"},
               exported("csv", [tmp("var.csv")], None, 5, ["kullanim"], None, None)),
        export({"layer": "noktalar", "format": "csv", "path": tmp("var.csv"), "fields": [{"name": "kullanim"}],
                "geometry": "none"}, refused("target_exists", "$any", "existing")),
    ]))
    out += z_cases(tmp)
    # The CSV case without a key list passed `keys: None` to keep the input simple: drop it.
    for c in out:
        for s in c["steps"]:
            if isinstance(s.get("input"), dict) and s["input"].get("keys", 0) is None:
                del s["input"]["keys"]
    return out


# ── Z (docs/adr/9407 decision 28) ─────────────────────────────────────────────────────────────────────────

GAPS = ("bazı köşelerin kotu var, bazılarının yok (eksik kot); tabloya ya her köşe kotuyla ya hiçbiri kotsuz yazılır: "
        "eksik kotları doldurun (Kot ver › Yol boyunca doldur)")


def mixed(what, target):
    """The question of a target holding rows of one kind (a Shapefile, a PostGIS table)."""
    return (f"{what}; {target} ya hep Z'li ya hep Z'siz satır tutar. Z boyutunu seçin (z): yazılsın (Z'siz nesneler 0 "
            "alır) ya da yazılmasın.")


def zz(z, how):
    """A vertex's Z as written: `own` as it is, `zero` 0 where none, `None` none."""
    if how == "own":
        return z
    if how == "zero":
        return 0.0 if z is None else z
    return None


def point_wkt(x, y, z):
    return f"POINT ({num(x)} {num(y)})" if z is None else f"POINT Z ({num(x)} {num(y)} {num(z)})"


def line_wkt(points, how):
    zs = [zz(z, how) for _, _, z in points]
    if all(z is None for z in zs):
        return "LINESTRING (" + ", ".join(f"{num(x)} {num(y)}" for x, y, _ in points) + ")"
    return "LINESTRING Z (" + ", ".join(f"{num(x)} {num(y)} {num(z)}" for (x, y, _), z in zip(points, zs)) + ")"


def ring_wkt(ring, zs):
    closed = ring + [ring[0]]
    if zs is None:
        return "POLYGON ((" + ", ".join(f"{num(x)} {num(y)}" for x, y in closed) + "))"
    return "POLYGON Z ((" + ", ".join(f"{num(x)} {num(y)} {num(z)}" for (x, y), z in zip(closed, zs + [zs[0]])) + "))"


def z_cases(tmp):
    out = []
    kotlu = [p for p in KOT_POINTS if p[0] == "kotlu"]
    karma = [p for p in KOT_POINTS if p[0] == "karma"]

    def point_rows(points, how="own"):
        return [{"key": i + 1, "attrs": {"ad": ad}, "wkt": point_wkt(x, y, zz(z, how))}
                for i, (_, _, ad, x, y, z) in enumerate(points)]

    # `z` not given: the layer's own. Every object with Zs: written with them.
    out.append(case("Z: çizim katmanının kotlu noktaları Z'leriyle yazılır (z verilmeden)", [
        export({"layer": "kotlu", "format": "gpkg", "path": tmp("kotlu.gpkg"), "addToMap": True},
               exported("gpkg", [tmp("kotlu.gpkg")], "kotlu", 2, ["ad"], "POINT Z", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], point_rows(kotlu), geometry=True),
    ]))
    # Some with Zs and some without: each its own in a GeoPackage (its Z optional), the type naming no Z.
    out.append(case("Z: Z'li ve Z'siz noktalar GeoPackage'a her biri kendi Z'siyle (z verilmeden)", [
        export({"layer": "karma", "format": "gpkg", "path": tmp("karma.gpkg"), "addToMap": True},
               exported("gpkg", [tmp("karma.gpkg")], "karma", 2, ["ad"], "POINT", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], point_rows(karma), geometry=True),
    ]))
    # A Shapefile and a PostGIS table hold rows of one kind: asked before anything is written or reached.
    for fmt, target, where in [("shapefile", "Shapefile", {"path": tmp("karma.shp")}),
                               ("postgis", "PostGIS tablosu", {"address": "postgresql://kentos@127.0.0.1:1/yok"})]:
        out.append(case(f"Z: Z'li ve Z'siz noktalar {target} için sorulur, hiçbir şey yazılmaz (mixed_elevations)", [
            export({"layer": "karma", "format": fmt, **where},
                   needs_input("mixed_elevations", mixed("Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz", target), "z")),
        ]))
    # Answered.
    shp = lambda name: [tmp(f"{name}.{e}") for e in ("shp", "shx", "dbf", "prj", "cpg")]
    for z, type_name in [(True, "POINT Z"), (False, "POINT")]:
        name = f"karma-{str(z).lower()}"
        out.append(case(f"Z: Shapefile'a z: {str(z).lower()} ile yazılır", [
            export({"layer": "karma", "format": "shapefile", "path": tmp(f"{name}.shp"), "z": z},
                   exported("shapefile", shp(name), None, 2, ["ad"], type_name, 5256)),
        ]))
    # A file there is said first: the Zs are not asked of an export then refused (plan/geometri.md GM-52).
    out.append(case("Z: var olan Shapefile önce söylenir, Z sorulmaz (target_exists)", [
        export({"layer": "karma", "format": "shapefile", "path": tmp("karma-var.shp"), "z": True},
               exported("shapefile", shp("karma-var"), None, 2, ["ad"], "POINT Z", 5256)),
        export({"layer": "karma", "format": "shapefile", "path": tmp("karma-var.shp")},
               refused("target_exists", f"“{tmp('karma-var.shp')}” dosyası var. Üstüne yazmayı, katmanı "
                       "değiştirmeyi ya da eklemeyi seçin (existing).", "existing")),
    ]))
    # What each answer writes, read back from a CSV's WKT.
    for title, extra, how, type_name in [
        ("her nesne kendi Z'siyle (z verilmeden)", {}, "own", "POINT"),
        ("Z yazılır, Z'siz nesneye 0 (z: true)", {"z": True}, "zero", "POINT Z"),
        ("Z yazılmaz (z: false)", {"z": False}, None, "POINT"),
    ]:
        name = f"karma-{how}.csv"
        lines = "".join(f"{ad},{point_wkt(x, y, zz(z, how))}\r\n" for _, _, ad, x, y, z in karma)
        out.append(case(f"Z: CSV, Z'li ve Z'siz noktalar; {title}", [
            export({"layer": "karma", "format": "csv", "path": tmp(name), **extra},
                   exported("csv", [tmp(name)], None, 2, ["ad"], type_name, None)),
            read_file(tmp(name), "ad,wkt\r\n" + lines),
        ]))
    # X and Y columns: a `z` column beside them when Z is written, empty for a point without.
    lines = "".join(f"{ad},{num(x)},{num(y)},{'' if z is None else num(z)}\r\n" for _, _, ad, x, y, z in karma)
    out.append(case("Z: CSV'nin X ve Y sütunlarının yanında Z sütunu; Z'siz noktada boş", [
        export({"layer": "karma", "format": "csv", "path": tmp("karma-xy.csv"), "options": {"xy": True}},
               exported("csv", [tmp("karma-xy.csv")], None, 2, ["ad"], "POINT", None)),
        read_file(tmp("karma-xy.csv"), "ad,x,y,z\r\n" + lines),
    ]))
    # GeoJSON: a position of three numbers with Z, of two without.
    features = [{"type": "Feature", "properties": {"ad": ad},
                 "geometry": {"type": "Point", "coordinates": [x, y] + ([] if z is None else [z])},
                 "kentos": {"layer": "Karma"}} for _, _, ad, x, y, z in karma]
    out.append(case("Z: GeoJSON, her nokta kendi Z'siyle", [
        export({"layer": "karma", "format": "geojson", "path": tmp("karma.geojson"),
                "options": {"projectCoordinates": True}},
               exported("geojson", [tmp("karma.geojson")], None, 2, ["ad"], "POINT", 5256)),
        read_file(tmp("karma.geojson"), {"type": "FeatureCollection", "name": "Karma", "crs": "$any",
                                         "features": features}, "json"),
    ]))
    # A line missing a Z is not given made-up ones in a table with Z: left out, counted and said.
    said = [{"code": "export_skipped", "message": f"1 nesne yazılamadı; ilki: {GAPS}."}]
    kept = [(ad, points) for _, ad, points in KOT_LINES if ad != "Eksik"]
    for title, extra, how, type_name, name in [
        ("z: true; Z'siz çizgiye 0", {"z": True}, "zero", "LINESTRING Z", "eksik-z"),
        ("z verilmeden; öbürleri kendi Z'siyle", {}, "own", "LINESTRING", "eksik"),
    ]:
        out.append(case(f"Z: eksik kotlu çizgi Z'li tabloya yazılmaz, sayılıp söylenir ({title})", [
            export({"layer": "eksik", "format": "gpkg", "path": tmp(f"{name}.gpkg"), "addToMap": True, **extra},
                   exported("gpkg", [tmp(f"{name}.gpkg")], "eksik", 2, ["ad"], type_name, 5256, "layer-1", said)),
            rows_step("layer-1", ["ad"], [{"key": i + 1, "attrs": {"ad": ad}, "wkt": line_wkt(points, how)}
                                          for i, (ad, points) in enumerate(kept)], geometry=True),
        ]))
    # Without Z the line missing one is written as the others, without.
    out.append(case("Z: z: false ile eksik kotlu çizgi de Z'siz yazılır", [
        export({"layer": "eksik", "format": "gpkg", "path": tmp("eksik-yok.gpkg"), "z": False, "addToMap": True},
               exported("gpkg", [tmp("eksik-yok.gpkg")], "eksik", 3, ["ad"], "LINESTRING", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], [{"key": i + 1, "attrs": {"ad": ad}, "wkt": line_wkt(points, None)}
                                      for i, (_, ad, points) in enumerate(KOT_LINES)], geometry=True),
    ]))
    # A data layer whose column takes Z as each row has it: each row its own in a GeoPackage; asked of a Shapefile.
    out.append(case("Z: veri katmanının Z'si isteğe bağlı satırları GeoPackage'a her biri kendi Z'siyle", [
        export({"layer": "serbest", "format": "gpkg", "path": tmp("serbest.gpkg"), "addToMap": True},
               exported("gpkg", [tmp("serbest.gpkg")], "serbest", 2, ["ad"], "POLYGON", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], [{"key": fid, "attrs": {"ad": ad}, "wkt": ring_wkt(ring, zs)}
                                      for fid, ad, ring, zs in SERBEST], geometry=True),
    ]))
    out.append(case("Z: veri katmanının Z'si isteğe bağlı satırları Shapefile için sorulur (mixed_elevations)", [
        export({"layer": "serbest", "format": "shapefile", "path": tmp("serbest.shp")},
               needs_input("mixed_elevations",
                           mixed("“serbest” tablosunun satırları Z'li de Z'siz de olabilir", "Shapefile"), "z")),
    ]))
    # A table there added to (`append`, docs/adr/9339): its column's Z is the one written (docs/adr/9407 decision 28).
    # What does not fit it is asked about (unfit_elevations), nothing written; a `z` it cannot take is asked about too.
    def appended(layer, file, **more):
        return {"layer": layer, "format": "gpkg", "path": tmp(file), "name": "ekle", "existing": "append", **more}

    out.append(case("Z: Z'siz tabloya Z'li noktalar eklenirken sorulur (unfit_elevations); z: false ile Z'siz eklenir", [
        export({"layer": "kotlu", "format": "gpkg", "path": tmp("ekle-xy.gpkg"), "name": "ekle", "z": False},
               exported("gpkg", [tmp("ekle-xy.gpkg")], "ekle", 2, ["ad"], "POINT", 5256)),
        export(appended("kotlu", "ekle-xy.gpkg"),
               needs_input("unfit_elevations", "Katmanın 2 nesnesi Z'li; “ekle” tablosunun geometri sütunu Z almaz. "
                           "Z'leri yazmayın (z: false) ya da Z'li bir tabloya yazın.", "z")),
        export(appended("kotlu", "ekle-xy.gpkg", z=True),
               needs_input("unfit_elevations", "“ekle” tablosunun geometri sütunu Z almaz; Z'li (z: true) eklenemez. "
                           "Z'yi yazmayın (z: false) ya da Z'li bir tabloya yazın.", "z")),
        export(appended("kotlu", "ekle-xy.gpkg", z=False, addToMap=True),
               exported("gpkg", [tmp("ekle-xy.gpkg")], "ekle", 2, ["ad"], "POINT", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], point_rows(kotlu + kotlu, None), geometry=True),
    ]))
    out.append(case("Z: Z isteyen tabloya Z'siz nesne eklenirken sorulur; z: true ile 0 alır", [
        export({"layer": "kotlu", "format": "gpkg", "path": tmp("ekle-z.gpkg"), "name": "ekle"},
               exported("gpkg", [tmp("ekle-z.gpkg")], "ekle", 2, ["ad"], "POINT Z", 5256)),
        export(appended("karma", "ekle-z.gpkg"),
               needs_input("unfit_elevations", "Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz; “ekle” tablosunun geometri "
                           "sütunu her satırda Z ister. Z'yi yazın (z: true; Z'siz nesneler 0 alır) ya da Z'siz "
                           "nesnelere kot verin (Kot ver › Sabit).", "z")),
        export(appended("karma", "ekle-z.gpkg", z=False),
               needs_input("unfit_elevations", "“ekle” tablosunun geometri sütunu her satırda Z ister; Z'siz (z: false) "
                           "eklenemez. Z'yi yazın (z: true; Z'siz nesneler 0 alır) ya da Z'siz bir tabloya yazın.", "z")),
        export(appended("karma", "ekle-z.gpkg", z=True, addToMap=True),
               exported("gpkg", [tmp("ekle-z.gpkg")], "ekle", 2, ["ad"], "POINT Z", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], point_rows(kotlu) + [
            {**r, "key": r["key"] + len(kotlu)} for r in point_rows(karma, "zero")], geometry=True),
    ]))
    # The layer added reads the table's column, whose Z is optional: with Z, though the rows `z: false` added have none.
    serbest = {"driver": "gpkg", "address": "$any", "table": "ekle", "key": "fid",
               "geometry": {"column": "geom", "typeName": "POINT", "srid": 5256, "z": True}}
    out.append(case("Z: Z'si isteğe bağlı tabloya her nesne kendi Z'siyle eklenir; z: false ile Z'siz, katman tablonun "
                    "Z'sini okur", [
        export({"layer": "karma", "format": "gpkg", "path": tmp("ekle-serbest.gpkg"), "name": "ekle"},
               exported("gpkg", [tmp("ekle-serbest.gpkg")], "ekle", 2, ["ad"], "POINT", 5256)),
        export(appended("kotlu", "ekle-serbest.gpkg", addToMap=True),
               exported("gpkg", [tmp("ekle-serbest.gpkg")], "ekle", 2, ["ad"], "POINT Z", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], point_rows(karma) + [
            {**r, "key": r["key"] + len(karma)} for r in point_rows(kotlu)], geometry=True),
        {**export(appended("kotlu", "ekle-serbest.gpkg", z=False, addToMap=True),
                  exported("gpkg", [tmp("ekle-serbest.gpkg")], "ekle", 2, ["ad"], "POINT", 5256, "layer-2")),
         "expect": {"nodes": {"layer-2": {"data": serbest}}}},
        rows_step("layer-2", ["ad"], point_rows(karma) + [
            {**r, "key": r["key"] + len(karma) + n * len(kotlu)} for n, how in enumerate(["own", None])
            for r in point_rows(kotlu, how)], geometry=True),
    ]))
    # A data layer whose rows may lack Zs, added to a table that takes Z always: asked.
    out.append(case("Z: veri katmanının Z'si isteğe bağlı satırları Z isteyen tabloya eklenirken sorulur", [
        export({"layer": "serbest", "format": "gpkg", "path": tmp("ekle-alan.gpkg"), "name": "ekle", "z": True},
               exported("gpkg", [tmp("ekle-alan.gpkg")], "ekle", 2, ["ad"], "POLYGON Z", 5256)),
        export(appended("serbest", "ekle-alan.gpkg"),
               needs_input("unfit_elevations", "“serbest” tablosunun satırları Z'li de Z'siz de olabilir; “ekle” "
                           "tablosunun geometri sütunu her satırda Z ister. Z'yi yazın (z: true; Z'siz satırlar 0 "
                           "alır) ya da Z'siz bir tabloya yazın.", "z")),
    ]))
    # A table there added to is written as its column holds rows (plan/geometri.md GM-38): its type, its M (without `m`
    # neither made up nor dropped), its system and its column's name. What does not fit is left out with why; a
    # `geometry`, `m` or `srid` it does not hold is refused.
    no_m = "nesnenin ölçüleri (M) var, tablonun geometri sütunu M almaz; M'li bir tabloya yazın"
    out.append(case("Ekle: nokta tablosuna çizgi yazılmaz, nedeniyle söylenir; çizgi olarak eklenemez", [
        export({"layer": "kotlu", "format": "gpkg", "path": tmp("ekle-tur.gpkg"), "name": "ekle", "z": False},
               exported("gpkg", [tmp("ekle-tur.gpkg")], "ekle", 2, ["ad"], "POINT", 5256)),
        export(appended("rotalar", "ekle-tur.gpkg", m=False),
               refused("nothing_to_export", "Yazılacak nesne kalmadı: 2 nesne yazılamadı (LINESTRING geometrisi nokta "
                       "tutan bir sütuna yazılmaz).", "layer")),
        export(appended("rotalar", "ekle-tur.gpkg", geometry="line"),
               refused("geometry_mismatch", "“ekle” tablosunun geometri sütunu nokta tutar (POINT); çizgi olarak "
                       "eklenemez. Geometriyi sütunun türünde yazın ya da başka bir tabloya yazın.", "geometry")),
        export(appended("cok", "ekle-tur.gpkg", addToMap=True),
               exported("gpkg", [tmp("ekle-tur.gpkg")], "ekle", 1, ["ad"], "POINT", 5256, "layer-1", [
                   {"code": "export_skipped", "message": "1 nesne yazılamadı; ilki: çok parçalı geometri tek parçalı "
                    "POINT tutan bir sütuna yazılmaz; nesneyi parçalarına ayırın ya da çok parçalı bir tabloya yazın."}])),
        rows_step("layer-1", ["ad"], point_rows(kotlu, None) + [
            {"key": 3, "attrs": {"ad": "Tek"}, "wkt": point_wkt(600720.0, 4410700.0, None)}], geometry=True),
    ]))
    out.append(case("Ekle: ölçüsüz tabloya ölçülü rota yazılmaz (M düşürülmez); m: true reddedilir", [
        export({"layer": "yari-rota", "format": "gpkg", "path": tmp("ekle-m-yok.gpkg"), "name": "ekle"},
               exported("gpkg", [tmp("ekle-m-yok.gpkg")], "ekle", 2, ["ad"], "LINESTRING", 5256)),
        export(appended("rotalar", "ekle-m-yok.gpkg"),
               refused("nothing_to_export", f"Yazılacak nesne kalmadı: 2 nesne yazılamadı ({no_m}).", "layer")),
        export(appended("rotalar", "ekle-m-yok.gpkg", m=True),
               refused("geometry_mismatch", "“ekle” tablosunun geometri sütunu ölçü (M) almaz; ölçülü (m: true) "
                       "eklenemez. M'yi yazmayın (m: false) ya da M'li bir tabloya yazın.", "m")),
    ]))
    measured = [r for r in ROUTES if r[0] == "rotalar"] + [r for r in ROUTES if r[2] == "Ölçülü"]
    out.append(case("Ekle: ölçülü tabloya ölçüsüz rota yazılmaz (M uydurulmaz); m: false reddedilir", [
        export({"layer": "rotalar", "format": "gpkg", "path": tmp("ekle-m.gpkg"), "name": "ekle"},
               exported("gpkg", [tmp("ekle-m.gpkg")], "ekle", 2, ["ad"], "LINESTRING M", 5256)),
        export(appended("yari-rota", "ekle-m.gpkg", m=False),
               refused("geometry_mismatch", "“ekle” tablosunun geometri sütunu her satırda ölçü (M) ister; ölçüsüz "
                       "(m: false) eklenemez. M'yi yazın (m: true) ya da ölçüsüz bir tabloya yazın.", "m")),
        export(appended("yari-rota", "ekle-m.gpkg", addToMap=True),
               exported("gpkg", [tmp("ekle-m.gpkg")], "ekle", 1, ["ad"], "LINESTRING M", 5256, "layer-1", [
                   {"code": "export_skipped", "message": "1 nesne yazılamadı; ilki: nesnenin ölçüsü (M) yok, tablonun "
                    "geometri sütunu her köşede M ister; rotayı kalibre edin."}])),
        rows_step("layer-1", ["ad"], [{"key": i + 1, "attrs": {"ad": ad}, "wkt": line_m_wkt(points)}
                                      for i, (_, _, ad, points) in enumerate(measured)], geometry=True),
    ]))
    noktalar = ["kullanim", "alan", "durum"]
    out.append(case("Ekle: başka sistemdeki tabloya satırlar onun sistemine çevrilerek yazılır; başka srid reddedilir", [
        export({"layer": "noktalar", "format": "gpkg", "path": tmp("ekle-4326.gpkg"), "name": "ekle", "srid": 4326},
               exported("gpkg", [tmp("ekle-4326.gpkg")], "ekle", 5, noktalar, "POINT", 4326)),
        export({"layer": "noktalar", "format": "gpkg", "path": tmp("ekle-4326.gpkg"), "name": "ekle",
                "existing": "append"},
               exported("gpkg", [tmp("ekle-4326.gpkg")], "ekle", 5, noktalar, "POINT", 4326)),
        export({"layer": "noktalar", "format": "gpkg", "path": tmp("ekle-4326.gpkg"), "name": "ekle",
                "existing": "append", "srid": 5256},
               refused("geometry_mismatch", "“ekle” tablosunun koordinat sistemi EPSG:4326; EPSG:5256 olarak "
                       "eklenemez. Sistemi vermeyin (satırlar tablonunkine çevrilir) ya da başka bir tabloya yazın.",
                       "srid")),
    ]))
    sekil = {"driver": "gpkg", "address": "$any", "table": "ekle", "key": "fid",
             "geometry": {"column": "sekil", "typeName": "POINT", "srid": 5256}}
    out.append(case("Ekle: eklenen katman tablonun geometri sütununun adını okur", [
        export({"layer": "kotlu", "format": "gpkg", "path": tmp("ekle-sekil.gpkg"), "name": "ekle", "z": False,
                "options": {"geometryColumn": "sekil"}},
               exported("gpkg", [tmp("ekle-sekil.gpkg")], "ekle", 2, ["ad"], "POINT", 5256)),
        {**export(appended("kotlu", "ekle-sekil.gpkg", z=False, addToMap=True),
                  exported("gpkg", [tmp("ekle-sekil.gpkg")], "ekle", 2, ["ad"], "POINT", 5256, "layer-1")),
         "expect": {"nodes": {"layer-1": {"data": sekil}}}},
        rows_step("layer-1", ["ad"], point_rows(kotlu + kotlu, None), geometry=True),
    ]))
    # A drawing layer has no column to say its M (plan/geometri.md GM-37): `m` not given, a table that holds measures
    # takes them when every line has them on every vertex (calibrated routes); a layer of some only is written without.
    def route_rows(lid):
        return [{"key": i + 1, "attrs": {"ad": ad}, "wkt": line_m_wkt(points)}
                for i, (_, _, ad, points) in enumerate(r for r in ROUTES if r[0] == lid)]

    out.append(case("M: kalibre rotalar GeoPackage'a ölçüleriyle yazılır (m verilmeden)", [
        export({"layer": "rotalar", "format": "gpkg", "path": tmp("rotalar.gpkg"), "addToMap": True},
               exported("gpkg", [tmp("rotalar.gpkg")], "rotalar", 2, ["ad"], "LINESTRING M", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], route_rows("rotalar"), geometry=True),
    ]))
    out.append(case("M: ölçülü ve ölçüsüz çizgili katman m verilmeden ölçüsüz yazılır", [
        export({"layer": "yari-rota", "format": "gpkg", "path": tmp("yari-rota.gpkg"), "addToMap": True},
               exported("gpkg", [tmp("yari-rota.gpkg")], "yari_rota", 2, ["ad"], "LINESTRING", 5256, "layer-1")),
        rows_step("layer-1", ["ad"], [{"key": i + 1, "attrs": {"ad": ad},
                                       "wkt": line_m_wkt([(x, y, None) for x, y, _ in points])}
                                      for i, (_, _, ad, points) in enumerate(
                                          r for r in ROUTES if r[0] == "yari-rota")], geometry=True),
    ]))
    return out


def line_m_wkt(points):
    """A line's WKT with its measures (`LINESTRING M`), or without when it has none."""
    if all(m is None for _, _, m in points):
        return "LINESTRING (" + ", ".join(f"{num(x)} {num(y)}" for x, y, _ in points) + ")"
    return "LINESTRING M (" + ", ".join(f"{num(x)} {num(y)} {num(m)}" for x, y, m in points) + ")"


# ── KML's symbols (docs/adr/9112 §4) ──────────────────────────────────────────────────────────────────────

MM_PER_PIXEL = 25.4 / 96


def half_up(v):
    """Rounding as the writer rounds: halves away from zero (Rust's f64::round), not to even."""
    return math.floor(v + 0.5)


def kml_color(hex_color, opacity=1.0):
    """A `#rrggbb` colour as KML writes it, `aabbggrr`, its alpha the opacity."""
    a = half_up(max(0.0, min(1.0, opacity)) * 255)
    h = hex_color.lstrip("#").lower()
    return f"{a:02x}{h[4:6]}{h[2:4]}{h[0:2]}"


def two(v):
    """A number with two decimals at most, its trailing zeros left out."""
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


def pixels(mm):
    return half_up(mm / MM_PER_PIXEL * 100) / 100


def icon_scale(mm):
    """A marker's size against KML's 32-pixel icon."""
    return half_up(pixels(mm) / 32 * 100) / 100


def marker(color, size, opacity=None):
    layer = {"type": "shape", "shape": "circle", "fill": color, "size": size}
    if opacity is not None:
        layer["opacity"] = opacity
    return {"marker": {"type": "marker", "layers": [layer]}}


def area(fill, outline=None, width=None, opacity=None):
    layers = [{"type": "simpleFill", "color": fill}]
    if opacity is not None:
        layers[0]["opacity"] = opacity
    if outline is not None:
        layers.append({"type": "simpleLine", "color": outline, "width": width})
    return {"fill": {"type": "fill", "layers": layers}}


def kml_symbol_cases(tmp):
    out = []
    # The point layer by its use: Konut and Park each a style, Ticaret switched off, the rest Diğer değerler.
    renderer = {"type": "categorized", "expr": "kullanim", "categories": [
        {"value": "Konut", "label": "Konut", "symbols": marker("#e31a1c", 3)},
        {"value": "Park", "label": "Park", "symbols": marker("#33a02c", 4, 0.5)},
        {"value": "Ticaret", "label": "Ticaret", "symbols": marker("#1f78b4", 3), "enabled": False},
    ], "other": marker("#999999", 2.5)}
    setup = copy.deepcopy(SETUP)
    for node in setup["layers"]:
        if node["id"] == "noktalar":
            node["style"] = dict(STYLE, renderer=renderer)
    styles = {
        "s1": {"icon": {"color": kml_color("#e31a1c"), "scale": two(icon_scale(3))}},
        "s2": {"icon": {"color": kml_color("#33a02c", 0.5), "scale": two(icon_scale(4))}},
        "s3": {"icon": {"color": kml_color("#999999"), "scale": two(icon_scale(2.5))}},
    }
    by_use = {"Konut": "#s1", "Park": "#s2", "Ticaret": None}
    placemarks = [by_use.get(use, "#s3") for use, _, _ in POINTS]
    out.append(case("KML: katmanın stili; her sınıf kendi stili, kapalı sınıfın yer imi stilsiz", [
        export({"layer": "noktalar", "format": "kml", "path": tmp("stil.kml"), "options": {"symbols": "style"}},
               exported("kml", [tmp("stil.kml")], None, 5, ["kullanim", "alan", "durum"], "POINT", 4326)),
        read_file(tmp("stil.kml"), {"styles": styles, "placemarks": placemarks}, "kmlStyles"),
    ], setup))
    # The data layer's areas by their use, the use not written: its rows are read with it all the same.
    uses = []
    for r in TABLE:
        if r["kullanim"] is not None and r["kullanim"] not in uses:
            uses.append(r["kullanim"])
    first, second = uses[0], uses[1]
    renderer = {"type": "categorized", "expr": "kullanim", "categories": [
        {"value": first, "label": first, "symbols": area("#d9c27a", "#333333", 0.5)},
        {"value": second, "label": second, "symbols": area("#2b7a3d")},
    ], "other": area("#cccccc", "#888888", 0.25, 0.5)}
    setup = copy.deepcopy(SETUP)
    for node in setup["layers"]:
        if node["id"] == "parseller":
            node["style"] = dict(STYLE, renderer=renderer)
    styles = {
        "s1": {"line": {"color": kml_color("#333333"), "width": two(pixels(0.5))},
               "poly": {"color": kml_color("#d9c27a"), "fill": "1", "outline": "1"}},
        "s2": {"poly": {"color": kml_color("#2b7a3d"), "fill": "1", "outline": "0"}},
        "s3": {"line": {"color": kml_color("#888888"), "width": two(pixels(0.25))},
               "poly": {"color": kml_color("#cccccc", 0.5), "fill": "1", "outline": "1"}},
    }
    placemarks = ["#s1" if r["kullanim"] == first else "#s2" if r["kullanim"] == second else "#s3" for r in TABLE]
    out.append(case("KML: veri katmanının alanları sınıflarının stiliyle; sınıfın alanı yazılmasa da", [
        export({"layer": "parseller", "format": "kml", "path": tmp("alanlar.kml"), "fields": [{"name": "ada"}],
                "options": {"symbols": "style"}},
               exported("kml", [tmp("alanlar.kml")], None, len(TABLE), ["ada"], "POLYGON", 4326)),
        read_file(tmp("alanlar.kml"), {"styles": styles, "placemarks": placemarks}, "kmlStyles"),
    ], setup))
    # None: no style; the layer's colour (the default): one style, its theme colour black.
    out.append(case("KML: sembolsüz; yer imlerinin stili yok", [
        export({"layer": "noktalar", "format": "kml", "path": tmp("sembolsuz.kml"), "options": {"symbols": "none"}},
               exported("kml", [tmp("sembolsuz.kml")], None, 5, ["kullanim", "alan", "durum"], "POINT", 4326)),
        read_file(tmp("sembolsuz.kml"), {"styles": {}, "placemarks": [None] * len(POINTS)}, "kmlStyles"),
    ]))
    color = {"s1": {"icon": {"color": "ff000000", "scale": None},
                    "line": {"color": "ff000000", "width": two(half_up(0.25 / MM_PER_PIXEL * 100) / 100)}}}
    out.append(case("KML: katmanın rengi; tek stil, tema rengi siyah", [
        export({"layer": "noktalar", "format": "kml", "path": tmp("renk.kml"), "options": {"symbols": "color"}},
               exported("kml", [tmp("renk.kml")], None, 5, ["kullanim", "alan", "durum"], "POINT", 4326)),
        read_file(tmp("renk.kml"), {"styles": color, "placemarks": ["#s1"] * len(POINTS)}, "kmlStyles"),
    ]))
    out.append(case("Ret: semboller yalnız KML'de", [
        export({"layer": "noktalar", "format": "geojson", "path": tmp("semboller.geojson"), "options": {"symbols": "style"}},
               refused("invalid_option", "Semboller bu biçimde yoktur; GeoJSON için verilmez.", "options.symbols")),
    ]))
    return out


def document():
    return {
        "format": "kentos.command-cases",
        "version": 1,
        "command": "cad.layers.export",
        "commandVersion": 1,
        "title": "Katmanı dışa aktar: GeoPackage, GeoJSON, CSV, Shapefile, KML; seçim, kutu, süzgeç, alanlar, geometri, Z (ADR 9106, ADR 9407)",
        "note": "ADR 9106. Beklentiler sözleşmenin kurallarıyla burada hesaplanır; GeoPackage'a yazılan tablo haritaya "
                "eklenip cad.layers.rows ile, CSV ve GeoJSON dosyası metin olarak geri okunur. Veri katmanı satirlar.gpkg'ı "
                "okur (scripts/fixtures/layer_rows_command_cases.py yazar); Z'si isteğe bağlı tablo oturum-kot.gpkg'dadır "
                "(scripts/fixtures/layer_session_command_cases.py yazar). Z: ADR 9407 karar 28.",
        "setup": SETUP,
        "cases": cases(),
    }


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        same = OUT.exists() and OUT.read_text() == text
        print("aynı" if same else f"{OUT} farklı")
        sys.exit(0 if same else 1)
    OUT.write_text(text)
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(cases())} durum)")


if __name__ == "__main__":
    main()
