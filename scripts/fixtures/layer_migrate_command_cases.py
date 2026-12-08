"""Writes fixtures/commands/v1/cad.layers.migrate.json: the shared cases of `cad.layers.migrate` v1 (docs/adr/9107 §8,
docs/adr/9114 §2).

Every expectation is worked out here from the contract's rules (crates/shared/commands/src/gis/cad_layers_migrate.rs):
the rows a drawing layer's objects make (their attributes as text, their geometry as WKT in the project's system),
the table's name made from the layer's name when none is given, every object moved (those the layer filter hides
too), the layer kept under its own id reading the table afterwards (docs/adr/9321: a second migration of it is refused
as a data layer, a network naming it still names it, undo brings its objects back), the refusals and their order.
A layer's texts go into a table of their own beside its table (`<table>_yazilar`; a layer of texts only: its table):
a point and `metin`, `yukseklik` (metres), `aci` (degrees), `hiza` (Yazı's names) and `genislik`, read back as a text
data layer's rows; a text's details a table has no column for (here its mask) are said as `text_details_left`. The
objects keep their Zs (docs/adr/9407 decision 28): each its own, a line missing a Z refused.
No KentOS code is used. The desktop (crates/native/application/tests/all/fixtures) and Python
(python/tests/test_command_cases.py) run them.

    python3 scripts/fixtures/layer_migrate_command_cases.py           # writes the file
    python3 scripts/fixtures/layer_migrate_command_cases.py --check   # compares the cases with the ones on disk
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1/cad.layers.migrate.json"
STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}
X0, Y0 = 600000.0, 4410000.0

FIELDS = [{"name": "no", "kind": "integer"}, {"name": "durum", "kind": "text"}]
POLES = [(1, "Sağlam"), (2, "Bakımda"), (3, "Arızalı")]
LINES = [[(0, 0), (100, 0)], [(0, 50), (60, 80), (120, 50)]]
AREAS = [[(0, 0), (40, 0), (40, 30), (0, 30)], [(100, 0), (150, 0), (150, 25), (100, 25)]]


def p(x, y):
    return {"x": X0 + x, "y": Y0 + y}


def num(v):
    v = float(v)
    return str(int(v)) if v.is_integer() else repr(v)


def coords(pts):
    return ", ".join(f"{num(X0 + x)} {num(Y0 + y)}" for x, y in pts)


def layer(lid, name, **more):
    node = {"id": lid, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": STYLE, "children": []}
    node.update(more)
    return node


def entities():
    out, eid = [], 1
    for lid in ("direkler", "suzgecli", "gruptaki", "su_vanalari", "bagli"):
        for i, (no, durum) in enumerate(POLES):
            out.append({"kind": "point", "id": eid, "layerId": lid, "attrs": {"no": str(no), "durum": durum},
                        "p": p(10 * i, 5 * i)})
            eid += 1
    for i, pts in enumerate(LINES):
        out.append({"kind": "polyline", "id": eid, "layerId": "hatlar", "attrs": {"no": str(i + 1), "durum": "Açık"},
                    "pts": [p(x, y) for x, y in pts]})
        eid += 1
    for i, pts in enumerate(AREAS):
        out.append({"kind": "polygon", "id": eid, "layerId": "alanlar", "attrs": {"no": str(i + 1), "durum": "Konut"},
                    "pts": [p(x, y) for x, y in pts]})
        eid += 1
    out.append({"kind": "point", "id": eid, "layerId": "kilitli", "attrs": {}, "p": p(0, 0)})
    eid += 1
    out.append({"kind": "point", "id": eid, "layerId": "yazili", "attrs": {"no": "1"}, "p": p(0, 0)})
    eid += 1
    out.append({"kind": "text", "id": eid, "layerId": "yazili", "attrs": {}, "p": p(5, 5), "text": "Not", "height": 2.5,
                "rotation": 0})
    eid += 1
    out.append({"kind": "text", "id": eid, "layerId": "yazilar", "attrs": {}, "p": p(5, 5), "text": "Yalnız yazı",
                "height": 2.5, "rotation": 0})
    eid += 1
    # Turned, aligned and narrowed: every part a text table keeps.
    out.append({"kind": "text", "id": eid, "layerId": "yazilar", "attrs": {}, "p": p(20, 10), "text": "Ada 101",
                "height": 1.8, "rotation": 33.5, "align": "middleCenter", "widthFactor": 0.8})
    eid += 1
    out.append({"kind": "point", "id": eid, "layerId": "olculu", "attrs": {}, "p": p(0, 0)})
    eid += 1
    out.append({"kind": "dimension", "id": eid, "layerId": "olculu", "attrs": {}, "a": p(0, 0), "b": p(4, 0),
                "offset": 0.5, "height": 0.25})
    eid += 1
    out.append({"kind": "point", "id": eid, "layerId": "zeminli", "attrs": {}, "p": p(0, 0)})
    eid += 1
    out.append({"kind": "text", "id": eid, "layerId": "zeminli", "attrs": {}, "p": p(1, 1), "text": "Zeminli",
                "height": 2, "rotation": 0, "mask": True})
    eid += 1
    # Zs (docs/adr/9407 decision 28): points all with Zs, points with and without, a line missing a Z beside one
    # without.
    for lid, no, x, y, z in Z_POINTS:
        at = p(x, y)
        if z is not None:
            at["z"] = z
        out.append({"kind": "point", "id": eid, "layerId": lid, "attrs": {"no": str(no)}, "p": at})
        eid += 1
    for lid, words, x, y, z in Z_TEXTS:
        t = {"kind": "text", "id": eid, "layerId": lid, "attrs": {}, "p": p(x, y), "text": words, "height": 2.5,
             "rotation": 0}
        if z is not None:
            t["z"] = z
        out.append(t)
        eid += 1
    for no, points in Z_LINES:
        if all(z is None for _, _, z in points):
            pts = [p(x, y) for x, y, _ in points]
        else:
            pts = [dict(p(x, y), z=z) for x, y, z in points]
        out.append({"kind": "polyline", "id": eid, "layerId": "eksik_hatlar", "attrs": {"no": str(no)}, "pts": pts})
        eid += 1
    return out


# Points with Zs: their layer, number, x and y from the origin, Z (none: without).
Z_POINTS = [("kotlu_direkler", 1, 0, 0, 1043.25), ("kotlu_direkler", 2, 10, 5, 1043.5),
            ("karma_direkler", 1, 0, 0, 1044.0), ("karma_direkler", 2, 10, 5, None)]
# Texts with Zs: their layer, words, x and y from the origin, the plane's Z (none: without).
Z_TEXTS = [("kotlu_yazilar", "Kotlu 1", 5, 5, 1043.25), ("kotlu_yazilar", "Kotlu 2", 15, 5, 1043.5),
           ("karma_yazilar", "Karma 1", 5, 5, 1044.0), ("karma_yazilar", "Karma 2", 15, 5, None)]
# Lines: number, vertices (x, y, Z); the first misses its middle Z (eksik kot).
Z_LINES = [(1, [(0, 0, 1043.0), (10, 0, None), (20, 0, 1045.0)]), (2, [(0, 10, None), (20, 10, None)])]


# A network whose edges are Hatlar: its reference stays when the layer moves into a table (docs/adr/9321).
NETWORK = {"id": "hat-agi", "name": "Hat ağı", "kind": "road", "edges": [{"layer": "hatlar"}], "connect": "ends",
           "tolerance": 0.01, "direction": {"kind": "both"}}

# An older CBS project's bound layer (docs/adr/9196 §6): Bağlı is the working copy of a GeoPackage's table.
LINK = {"id": "kaynak-1", "kind": "geopackage", "path": "$fixture:data/v1/satirlar.gpkg", "table": "parseller",
        "layer": "bagli", "revision": "26d12a64f6f35fb6bf219124f8809af778fddf7abf60dd1a8fb987b0bca35824",
        "digest": "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "srid": 5256, "writable": True}

# Every object's id: what undo brings back.
ALL_IDS = list(range(1, len(entities()) + 1))

SETUP = {
    "format": "kentos.document",
    "version": 1,
    "name": "Katmanı kaynağa taşı",
    "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                 "plotScale": 1000, "workspace": "gis", "drawingFont": "barlow", "networks": [NETWORK],
                 "sources": [LINK]},
    "origin": {"x": X0, "y": Y0},
    "layers": [
        layer("0", "0"),
        layer("direkler", "Direkler", geometry="point", fields=FIELDS),
        layer("hatlar", "Hatlar", geometry="line", fields=FIELDS),
        layer("alanlar", "Alanlar", geometry="area", fields=FIELDS),
        layer("suzgecli", "Süzgeçli", geometry="point", fields=FIELDS, filter={"expression": "no > 1"}),
        layer("su_vanalari", "Su Vanaları", geometry="point", fields=FIELDS),
        layer("kilitli", "Kilitli", geometry="point", locked=True),
        layer("yazili", "Yazılı", fields=[{"name": "no", "kind": "integer"}]),
        layer("yazilar", "Yazılar"),
        layer("olculu", "Ölçülü", geometry="point"),
        layer("zeminli", "Zeminli", geometry="point"),
        layer("bos", "Boş", geometry="point"),
        layer("kotlu_direkler", "Kotlu direkler", geometry="point", fields=[{"name": "no", "kind": "integer"}]),
        layer("karma_direkler", "Karma direkler", geometry="point", fields=[{"name": "no", "kind": "integer"}]),
        layer("eksik_hatlar", "Eksik hatlar", geometry="line", fields=[{"name": "no", "kind": "integer"}]),
        layer("kotlu_yazilar", "Kotlu yazılar"),
        layer("karma_yazilar", "Karma yazılar"),
        layer("bagli", "Bağlı", geometry="point", fields=FIELDS),
        layer("veri", "Parseller", geometry="area",
              data={"driver": "gpkg", "address": "$fixture:data/v1/satirlar.gpkg", "table": "parseller", "key": "fid",
                    "geometry": {"column": "geom", "typeName": "POLYGON", "srid": 5256}},
              fields=[{"name": "ada", "kind": "integer"}]),
        {"id": "grup", "name": "Grup", "type": "group", "visible": True, "locked": False, "expanded": True,
         "style": STYLE, "children": [layer("gruptaki", "Gruptaki", geometry="point", fields=FIELDS)]},
        layer("altlik", "OpenStreetMap", service={"kind": "xyz", "url": "https://tile.openstreetmap.org/{z}/{x}/{y}.png", "maxZoom": 19}),
    ],
    "activeLayer": "0",
    "entities": entities(),
    "styles": {"items": [], "categories": []},
}


def tmp(name):
    return f"$tmp:tasi/{name}"


def completed(output, warnings=None):
    return {"status": "completed", "output": output, "warnings": warnings or []}


def refused(code, message, path):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


def migrated(table, address, written, geometry, layer, texts=None, warnings=None):
    out = {"layer": layer, "table": table, "address": address, "written": written, "geometry": geometry}
    if texts is not None:
        out["texts"] = texts
    out["revision"] = "$current"
    return completed(out, warnings)


# The columns a text table is written with, and a text's row as the table gives it back (docs/adr/9114 §2): its
# numbers as the source reads them, an integer without its point; its alignment as Yazı names it.
TEXT_FIELDS = ["metin", "yukseklik", "aci", "hiza", "genislik"]
ALIGN_WORDS = {None: "sol taban", "middleCenter": "orta"}


def text_row(key, text, at, height, rotation, align=None, width=1.0):
    attrs = {"metin": text, "yukseklik": num(height), "aci": num(rotation), "hiza": ALIGN_WORDS[align],
             "genislik": num(width)}
    return {"key": key, "attrs": attrs, "wkt": f"POINT ({coords([at])})"}


def z_text_rows(layer_id):
    """A layer's texts as their table gives them back: each at its own Z."""
    out = []
    for lid, words, x, y, z in Z_TEXTS:
        if lid != layer_id:
            continue
        row = text_row(len(out) + 1, words, (x, y), 2.5, 0)
        if z is not None:
            row["wkt"] = f"POINT Z ({num(X0 + x)} {num(Y0 + y)} {num(z)})"
        out.append(row)
    return out


def text_rows_step(layer, rows):
    out = {"fields": TEXT_FIELDS, "rows": rows, "offset": 0, "total": len(rows), "checked": "source"}
    return {"op": "execute", "command": "cad.layers.rows", "input": {"layer": layer, "count": True, "limit": 1000,
                                                                      "geometry": True}, "result": completed(out)}


def described_z(file, table, z):
    """The GeoPackage's one table as its source describes it: whether its geometry column takes Z (the flag 1 or 2;
    docs/adr/9407 decision 28). A row with a Z in a column whose flag says none would be read back all the same."""
    capabilities = {"read": True, "insert": True, "update": True, "delete": True, "transaction": True, "z": z,
                    "m": False, "curves": True}
    described = {"name": table, "data": "features", "rows": "$any", "geometry": "POINT", "srid": 5256,
                 "extent": "$any", "columns": "$any", "capabilities": capabilities}
    return {"op": "execute", "command": "cad.sources.describe", "input": {"path": tmp(file)},
            "result": completed({"tables": [described], "revision": "$current"})}


def step(inp, result, op="execute"):
    return {"op": op, "input": inp, "result": result}


def gpkg(layer_id, file, **more):
    inp = {"layer": layer_id, "target": "gpkg", "path": tmp(file)}
    inp.update(more)
    return inp


def rows_step(layer, rows, fields=("no", "durum")):
    out = {"fields": list(fields), "rows": rows, "offset": 0, "total": len(rows), "checked": "source"}
    return {"op": "execute", "command": "cad.layers.rows", "input": {"layer": layer, "count": True, "limit": 1000,
                                                                      "geometry": True}, "result": completed(out)}


def pole_rows():
    return [{"key": i + 1, "attrs": {"no": str(no), "durum": durum}, "wkt": f"POINT ({coords([(10 * i, 5 * i)])})"}
            for i, (no, durum) in enumerate(POLES)]


def line_rows():
    return [{"key": i + 1, "attrs": {"no": str(i + 1), "durum": "Açık"}, "wkt": f"LINESTRING ({coords(pts)})"}
            for i, pts in enumerate(LINES)]


def area_rows():
    return [{"key": i + 1, "attrs": {"no": str(i + 1), "durum": "Konut"}, "wkt": f"POLYGON (({coords(pts + [pts[0]])}))"}
            for i, pts in enumerate(AREAS)]


def z_rows(layer_id):
    """A layer's points as their table gives them back: each with its own Z."""
    out = []
    for lid, no, x, y, z in Z_POINTS:
        if lid != layer_id:
            continue
        at = f"{num(X0 + x)} {num(Y0 + y)}"
        wkt = f"POINT ({at})" if z is None else f"POINT Z ({at} {num(z)})"
        out.append({"key": len(out) + 1, "attrs": {"no": str(no)}, "wkt": wkt})
    return out


GAPS = ("bazı köşelerin kotu var, bazılarının yok (eksik kot); tabloya ya her köşe kotuyla ya hiçbiri kotsuz yazılır: "
        "eksik kotları doldurun (Kot ver › Yol boyunca doldur)")


def reads(layer_id, name, table, file):
    """A second migration of a moved layer: it is there under its id, reading its table (docs/adr/9321)."""
    return step(gpkg(layer_id, file), refused("data_layer", f"“{name}” zaten “{table}” tablosunu okuyor; nesneleri "
                                                            "kaynağında.", "layer"))


def case(name, steps):
    return {"name": name, "steps": steps}


def cases():
    return [
        case("Nokta katmanı GeoPackage'a taşınır; satırları okunur, katman kimliğiyle tabloyu okur", [
            step(gpkg("direkler", "direk.gpkg"), migrated("direkler", tmp("direk.gpkg"), 3, "POINT", "direkler")),
            rows_step("direkler", pole_rows()),
            reads("direkler", "Direkler", "direkler", "direk2.gpkg")]),
        case("Geri al: katman ve nesneleri çizime döner, tablo kaynağında kalır", [
            step(gpkg("direkler", "geri.gpkg"), migrated("direkler", tmp("geri.gpkg"), 3, "POINT", "direkler")),
            {"op": "undo", "returns": "Katmanı kaynağa taşı", "expect": {"ids": ALL_IDS, "revision": "changed"}},
            step(gpkg("direkler", "geri.gpkg", table="direkler_2"),
                 migrated("direkler_2", tmp("geri.gpkg"), 3, "POINT", "direkler"))]),
        case("Çizgi katmanı; onu kenar alan ağ onu anmayı sürdürür", [
            step(gpkg("hatlar", "hat.gpkg"), migrated("hatlar", tmp("hat.gpkg"), 2, "LINESTRING", "hatlar"),),
            {"op": "execute", "command": "cad.layers.rows",
             "input": {"layer": "hatlar", "count": True, "limit": 1000, "geometry": True},
             "result": completed({"fields": ["no", "durum"], "rows": line_rows(), "offset": 0, "total": 2,
                                  "checked": "source"}),
             "expect": {"networks": [NETWORK]}}]),
        case("Bağlı katman taşınır; dosya tablosuyla bağı aynı adımda kalkar, geri alınca döner", [
            {**step(gpkg("bagli", "bagli.gpkg"),
                    migrated("bagli", tmp("bagli.gpkg"), 3, "POINT", "bagli", warnings=[{
                        "code": "bound_link_dropped",
                        "message": "“Bağlı” katmanının “satirlar.gpkg” dosyasındaki “parseller” tablosuyla bağı "
                                   "kaldırıldı: katman artık yeni tablosunu okur, o tabloya yazılmaz.",
                        "path": "layer"}])),
             "expect": {"settings": {"sources": None}}},
            rows_step("bagli", pole_rows()),
            {"op": "undo", "returns": "Katmanı kaynağa taşı",
             "expect": {"ids": ALL_IDS, "settings": {"sources": [LINK]}}}]),
        case("Alan katmanı", [step(gpkg("alanlar", "alan.gpkg"), migrated("alanlar", tmp("alan.gpkg"), 2, "POLYGON", "alanlar")),
                              rows_step("alanlar", area_rows())]),
        case("Verilen tablo adı", [step(gpkg("direkler", "ad.gpkg", table="direk_2026"),
                                        migrated("direk_2026", tmp("ad.gpkg"), 3, "POINT", "direkler"))]),
        case("Türkçe adlı katmanın tablo adı", [step(gpkg("su_vanalari", "vana.gpkg"),
                                                     migrated("su_vanalari", tmp("vana.gpkg"), 3, "POINT", "su_vanalari"))]),
        case("Süzgecin gizlediği nesneler de taşınır", [
            step(gpkg("suzgecli", "suzgec.gpkg"), migrated("suzgecli", tmp("suzgec.gpkg"), 3, "POINT", "suzgecli")),
            rows_step("suzgecli", pole_rows())]),
        case("Grubun içindeki katman", [step(gpkg("gruptaki", "grup.gpkg"),
                                             migrated("gruptaki", tmp("grup.gpkg"), 3, "POINT", "gruptaki"))]),
        case("Yeni bir klasördeki dosya yapılır", [step(gpkg("alanlar", "yeni/klasor/alan.gpkg"),
                                                        migrated("alanlar", tmp("yeni/klasor/alan.gpkg"), 2, "POLYGON",
                                                                 "alanlar"))]),
        case("Aynı dosyaya iki katman", [
            step(gpkg("direkler", "ortak.gpkg"), migrated("direkler", tmp("ortak.gpkg"), 3, "POINT", "direkler")),
            step(gpkg("hatlar", "ortak.gpkg"), migrated("hatlar", tmp("ortak.gpkg"), 2, "LINESTRING", "hatlar"))]),
        case("plan sayar, yazmaz: aynı taşıma sonra yapılır", [
            step(gpkg("direkler", "plan.gpkg"), migrated("direkler", tmp("plan.gpkg"), 3, "POINT", ""), op="plan"),
            step(gpkg("direkler", "plan.gpkg"), migrated("direkler", tmp("plan.gpkg"), 3, "POINT", "direkler"))]),
        case("Ret: katman verilmedi", [step(gpkg("  ", "x.gpkg"), refused("no_layer", "Taşınacak katman verilmedi (layer).",
                                                                          "layer"))]),
        case("Ret: GeoPackage dosyası yok", [step({"layer": "direkler", "target": "gpkg"}, refused(
            "no_target", "Tablonun yapılacağı GeoPackage dosyası verilmedi (path).", "path"))]),
        case("Ret: veritabanı yok", [step({"layer": "direkler", "target": "postgis"}, refused(
            "no_target", "Tablonun yapılacağı veritabanı verilmedi (address).", "address"))]),
        case("Ret: katman yok", [step(gpkg("yok", "x.gpkg"), refused("layer_not_found", "“yok” kimlikli katman çizimde yok.",
                                                                     "layer"))]),
        case("Ret: grup", [step(gpkg("grup", "x.gpkg"), refused(
            "not_a_layer", "“Grup” bir katman grubu; kaynağa taşınan bir katmandır. Grubun bir katmanını verin.", "layer"))]),
        case("Ret: zaten veri katmanı", [step(gpkg("veri", "x.gpkg"), refused(
            "data_layer", "“Parseller” zaten “parseller” tablosunu okuyor; nesneleri kaynağında.", "layer"))]),
        case("Ret: harita servisi katmanı", [step(gpkg("altlik", "x.gpkg"), refused(
            "service_layer", "“OpenStreetMap” bir harita servisinden çizilir; taşınacak nesnesi yoktur.", "layer"))]),
        case("Ret: tablonun adı 63 karakterden uzun", [step(gpkg("direkler", "uzun.gpkg", table="a" * 64), refused(
            "invalid_name", "Tablonun adı boş ya da 63 karakterden uzun olamaz.", "table"))]),
        case("Ret: hedef yapılamıyor (bir dosyanın içinde)", [
            step({"layer": "direkler", "target": "gpkg", "path": "$fixture:geopackage/v1/qgis.gpkg/alt.gpkg"}, refused("source_unreachable", "$any", None))]),
        case("Ret: kilitli katman", [step(gpkg("kilitli", "x.gpkg"), refused(
            "layer_locked", "“Kilitli” kilitli; nesneleri taşınmaz. Kilidi açıp yeniden deneyin.", "layer"))]),
        case("Ret: tablo var", [
            step(gpkg("direkler", "var.gpkg", table="ortak"), migrated("ortak", tmp("var.gpkg"), 3, "POINT", "direkler")),
            step(gpkg("hatlar", "var.gpkg", table="ortak"), refused(
                "target_exists", "“ortak” tablosu kaynakta var; başka bir tablo adı verin (table).", "table"))]),
        # docs/adr/9339: a table there already, made again or added to; the layer reads the whole table.
        case("Var olan tabloya eklenir (append): satırlar tablonunkilerin ardından, katman bütün tabloyu okur", [
            step(gpkg("direkler", "ekle.gpkg", table="ortak"), migrated("ortak", tmp("ekle.gpkg"), 3, "POINT", "direkler")),
            step(gpkg("su_vanalari", "ekle.gpkg", table="ortak", existing="append"),
                 migrated("ortak", tmp("ekle.gpkg"), 3, "POINT", "su_vanalari")),
            rows_step("su_vanalari", pole_rows() + [dict(r, key=r["key"] + 3) for r in pole_rows()])]),
        case("Var olan tablo yeniden yapılır (replaceLayer): yalnız taşınan satırlar", [
            step(gpkg("direkler", "yerine.gpkg", table="ortak"), migrated("ortak", tmp("yerine.gpkg"), 3, "POINT", "direkler")),
            step(gpkg("su_vanalari", "yerine.gpkg", table="ortak", existing="replaceLayer"),
                 migrated("ortak", tmp("yerine.gpkg"), 3, "POINT", "su_vanalari")),
            rows_step("su_vanalari", pole_rows())]),
        case("existing: refuse var olan tabloyu reddeder", [
            step(gpkg("direkler", "ret.gpkg", table="ortak"), migrated("ortak", tmp("ret.gpkg"), 3, "POINT", "direkler")),
            step(gpkg("su_vanalari", "ret.gpkg", table="ortak", existing="refuse"), refused(
                "target_exists", "“ortak” tablosu kaynakta var; başka bir tablo adı verin (table).", "table"))]),
        case("Ret: taşımada dosyanın üstüne yazılmaz (overwriteFile)", [step(gpkg("direkler", "x.gpkg", existing="overwriteFile"), refused(
            "invalid_option", "Taşımada dosyanın üstüne yazılmaz (existing: overwriteFile): kaynağın öbür tabloları silinirdi. "
                              "Var olan tablo için replaceLayer ya da append verin.", "existing"))]),
        case("Ret: boş katman", [step(gpkg("bos", "bos.gpkg"), refused(
            "nothing_to_export", "Yazılacak nesne kalmadı: seçim, kutu ve süzgeç hiçbir nesne bırakmadı.", "layer"))]),
        # docs/adr/9114 §2: a layer's texts in a table of their own.
        case("Yalnız yazı tutan katman yazı tablosu olur, yerinde, adıyla ve kimliğiyle", [
            step(gpkg("yazilar", "yazi.gpkg"), migrated("yazilar", tmp("yazi.gpkg"), 2, "POINT", "yazilar")),
            text_rows_step("yazilar", [text_row(1, "Yalnız yazı", (5, 5), 2.5, 0),
                                       text_row(2, "Ada 101", (20, 10), 1.8, 33.5, "middleCenter", 0.8)]),
            described_z("yazi.gpkg", "yazilar", False),
            reads("yazilar", "Yazılar", "yazilar", "yazi2.gpkg")]),
        # A layer without a declared geometry writes a column of any geometry, as the export does.
        case("Nokta ve yazı: yazılar yanındaki tabloya, katmanı onun üstünde", [
            step(gpkg("yazili", "yazili.gpkg"), migrated(
                "yazili", tmp("yazili.gpkg"), 1, "GEOMETRY", "yazili",
                texts={"layer": "layer-1", "table": "yazili_yazilar", "written": 1})),
            rows_step("yazili", [{"key": 1, "attrs": {"no": "1"}, "wkt": f"POINT ({coords([(0, 0)])})"}], ("no",)),
            text_rows_step("layer-1", [text_row(1, "Not", (5, 5), 2.5, 0)])]),
        case("plan yazıları da sayar", [
            step(gpkg("yazili", "yazili-plan.gpkg"), migrated(
                "yazili", tmp("yazili-plan.gpkg"), 1, "GEOMETRY", "",
                texts={"layer": "", "table": "yazili_yazilar", "written": 1}), op="plan")]),
        case("Yazının tablonun tutmadığı ayrıntısı söylenir (zemin)", [
            step(gpkg("zeminli", "zeminli.gpkg"), migrated(
                "zeminli", tmp("zeminli.gpkg"), 1, "POINT", "zeminli",
                texts={"layer": "layer-1", "table": "zeminli_yazilar", "written": 1},
                warnings=[{"code": "text_details_left",
                           "message": "1 yazının stili, zemini, eğrisi, ölçekleri, nesne bağı ya da paragraf biçimi yazı "
                                      "tablosuna yazılmadı; metni, noktası, yüksekliği, açısı, hizası ve genişlik çarpanı "
                                      "yazıldı.",
                           "path": "layer"}]))]),
        case("Ret: yazıların tablosu var", [
            step(gpkg("yazilar", "yazivar.gpkg", table="yazili_yazilar"),
                 migrated("yazili_yazilar", tmp("yazivar.gpkg"), 2, "POINT", "yazilar")),
            step(gpkg("yazili", "yazivar.gpkg"), refused(
                "target_exists", "“yazili_yazilar” tablosu kaynakta var; başka bir tablo adı verin (table).", "table"))]),
        case("Ret: tabloya yazılamayan nesne kaybolurdu (ölçü)", [step(gpkg("olculu", "olculu.gpkg"), refused(
            "unwritable_objects",
            "Katmanın 1 nesnesi bir tabloya yazılamaz (ölçü bir geometri sütununa yazılmaz); katman taşınırsa "
            "kaybolurdu, hiçbir şey yazılmadı. Onları başka bir katmana alıp yeniden deneyin.", "layer"))]),
        # docs/adr/9407 decision 28: the objects keep their Zs.
        case("Z: kotlu noktalar Z'leriyle taşınır", [
            step(gpkg("kotlu_direkler", "kotlu.gpkg"),
                 migrated("kotlu_direkler", tmp("kotlu.gpkg"), 2, "POINT Z", "kotlu_direkler")),
            rows_step("kotlu_direkler", z_rows("kotlu_direkler"), ("no",)),
            described_z("kotlu.gpkg", "kotlu_direkler", True)]),
        case("Z: Z'li ve Z'siz noktalar GeoPackage'a her biri kendi Z'siyle taşınır", [
            step(gpkg("karma_direkler", "karma.gpkg"),
                 migrated("karma_direkler", tmp("karma.gpkg"), 2, "POINT", "karma_direkler")),
            rows_step("karma_direkler", z_rows("karma_direkler"), ("no",)),
            described_z("karma.gpkg", "karma_direkler", True)]),
        case("Z: Z'li yazılar yazı tablosuna Z'leriyle taşınır", [
            step(gpkg("kotlu_yazilar", "kotlu-yazi.gpkg"),
                 migrated("kotlu_yazilar", tmp("kotlu-yazi.gpkg"), 2, "POINT Z", "kotlu_yazilar")),
            text_rows_step("kotlu_yazilar", z_text_rows("kotlu_yazilar")),
            described_z("kotlu-yazi.gpkg", "kotlu_yazilar", True)]),
        case("Z: Z'li ve Z'siz yazılar GeoPackage'a her biri kendi Z'siyle taşınır", [
            step(gpkg("karma_yazilar", "karma-yazi.gpkg"),
                 migrated("karma_yazilar", tmp("karma-yazi.gpkg"), 2, "POINT", "karma_yazilar")),
            text_rows_step("karma_yazilar", z_text_rows("karma_yazilar")),
            described_z("karma-yazi.gpkg", "karma_yazilar", True)]),
        case("Ret: eksik kotlu çizgiye kot uydurulmaz, taşınırsa kaybolurdu", [step(gpkg("eksik_hatlar", "eksik.gpkg"), refused(
            "unwritable_objects",
            "Katmanın 1 nesnesi bir tabloya yazılamaz; katman taşınırsa kaybolurdu, hiçbir şey yazılmadı. "
            f"İlkinin nedeni: {GAPS}. Onları onarın ya da başka bir katmana alıp yeniden deneyin.", "layer"))]),
        # Added to a table there (`append`): its column's Z is the one written; a move makes up no Z and drops none
        # (docs/adr/9407 decision 28), refused before anything is written.
        case("Ret: Z'li noktalar Z'siz tabloya eklenerek taşınmaz, kotları kaybolurdu", [
            step(gpkg("direkler", "ekle-xy.gpkg", table="hedef"),
                 migrated("hedef", tmp("ekle-xy.gpkg"), 3, "POINT", "direkler")),
            step(gpkg("kotlu_direkler", "ekle-xy.gpkg", table="hedef", existing="append"), refused(
                "unwritable_objects", "Katmanın 2 nesnesi Z'li; “hedef” tablosunun geometri sütunu Z almaz, taşınırsa "
                "kotları kaybolurdu; hiçbir şey yazılmadı. Kotları kaldırın (Kot ver › Kotu kaldır) ya da Z'li bir "
                "tabloya taşıyın.", "layer")),
            rows_step("direkler", pole_rows())]),
        case("Ret: Z'siz noktalar Z isteyen tabloya eklenerek taşınmaz, Z uydurulmaz", [
            step(gpkg("kotlu_direkler", "ekle-z.gpkg", table="hedef"),
                 migrated("hedef", tmp("ekle-z.gpkg"), 2, "POINT Z", "kotlu_direkler")),
            step(gpkg("direkler", "ekle-z.gpkg", table="hedef", existing="append"), refused(
                "unwritable_objects", "Katmanın 3 nesnesi Z'siz; “hedef” tablosunun geometri sütunu her satırda Z "
                "ister, hiçbir şey yazılmadı. Z'siz nesnelere kot verin (Kot ver › Sabit) ya da Z'siz bir tabloya "
                "taşıyın.", "layer")),
            rows_step("kotlu_direkler", z_rows("kotlu_direkler"), ("no",))]),
        case("Z: Z'si isteğe bağlı tabloya her nesne kendi Z'siyle eklenerek taşınır", [
            step(gpkg("karma_direkler", "ekle-serbest.gpkg", table="hedef"),
                 migrated("hedef", tmp("ekle-serbest.gpkg"), 2, "POINT", "karma_direkler")),
            step(gpkg("kotlu_direkler", "ekle-serbest.gpkg", table="hedef", existing="append"),
                 migrated("hedef", tmp("ekle-serbest.gpkg"), 2, "POINT Z", "kotlu_direkler")),
            rows_step("kotlu_direkler", z_rows("karma_direkler") + [dict(r, key=r["key"] + 2)
                                                                   for r in z_rows("kotlu_direkler")], ("no",))]),
        case("Ret: Z'li yazılar Z'siz yazı tablosuna eklenerek taşınmaz", [
            step(gpkg("yazilar", "ekle-yazi.gpkg", table="hedef"),
                 migrated("hedef", tmp("ekle-yazi.gpkg"), 2, "POINT", "yazilar")),
            step(gpkg("kotlu_yazilar", "ekle-yazi.gpkg", table="hedef", existing="append"), refused(
                "unwritable_objects", "Katmanın 2 yazısı Z'li; “hedef” tablosunun geometri sütunu Z almaz, taşınırsa "
                "kotları kaybolurdu; hiçbir şey yazılmadı. Kotları kaldırın (Kot ver › Kotu kaldır) ya da Z'li bir "
                "tabloya taşıyın.", "layer")),
            text_rows_step("yazilar", [text_row(1, "Yalnız yazı", (5, 5), 2.5, 0),
                                       text_row(2, "Ada 101", (20, 10), 1.8, 33.5, "middleCenter", 0.8)])]),
        case("Z: Z'li yazılar Z'si isteğe bağlı yazı tablosuna Z'leriyle eklenerek taşınır", [
            step(gpkg("karma_yazilar", "ekle-yazi-serbest.gpkg", table="hedef"),
                 migrated("hedef", tmp("ekle-yazi-serbest.gpkg"), 2, "POINT", "karma_yazilar")),
            step(gpkg("kotlu_yazilar", "ekle-yazi-serbest.gpkg", table="hedef", existing="append"),
                 migrated("hedef", tmp("ekle-yazi-serbest.gpkg"), 2, "POINT", "kotlu_yazilar")),
            text_rows_step("kotlu_yazilar", z_text_rows("karma_yazilar") + [dict(r, key=r["key"] + 2)
                                                                           for r in z_text_rows("kotlu_yazilar")])]),
    ]


def document():
    return {
        "format": "kentos.command-cases",
        "version": 1,
        "command": "cad.layers.migrate",
        "commandVersion": 1,
        "title": "Katmanı kaynağa taşı: nokta, çizgi, alan katmanı bir GeoPackage tablosuna; süzgeçli katman; yazılar "
                 "kendi tablolarına; Z'ler; var olan tabloya ekleme; retler (ADR 9107 §8, ADR 9114 §2, ADR 9339, "
                 "ADR 9407)",
        "note": "ADR 9107 §8, ADR 9321. Beklentiler sözleşmenin kurallarıyla burada hesaplanır; taşınan katmanın tablosu "
                "cad.layers.rows ile okunur; katmanın kimliğiyle yerinde kaldığı ikinci bir taşımanın reddiyle, onu "
                "anan ağın değişmemesiyle ve geri almayla görülür.",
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
