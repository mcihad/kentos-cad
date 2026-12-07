#!/usr/bin/env python3
"""The shared cases of cad.layers.export's Zs written into WGS 84 (docs/adr/9407 decision 33, plan/geometri.md GM-32).

    python3 scripts/fixtures/layer_export_wgs84_z_cases.py           # writes fixtures/commands/v1/cad.layers.export.wgs84.json
    python3 scripts/fixtures/layer_export_wgs84_z_cases.py --check   # compares

No KentOS code. The heights each format writes are the formats' own: GeoJSON's WGS 84 ellipsoidal heights (RFC 7946
§4), KML's EGM96 heights (OGC KML 2.2: the altitude is measured from the WGS 84 EGM96 geoid). The project (TUREF /
TM36) keeps Antalya heights through the synthetic TG geoid (geoid_cases.py's grid, fixtures/geoid/v1/tg.gtx). A Z passes
as it is only where its vertical datum stays: an ellipsoidal project whose datum WGS 84 does not shift (TUREF's null way),
EGM96 heights written to KML, heights not said and a datum that does not shift. Otherwise the export asks
(`vertical_datum`). Answered `geoid`, each position and its height go PROJ's way: geoid_cases.record's pipeline into
WGS 84 (`vgridshift` with the grid under its SHA-256 name), checked a second way (the script's own bilinear N, h = H + N,
on PROJ's horizontal move); an ED50 project's ellipsoidal heights ride PROJ's 3D Helmert (crs_vertical_cases.proj_3d,
"ED50 to WGS 84 (30)"); a WGS 84 project's positions stay and only their heights turn. KentOS has no geoid model for
EGM96: KML's `geoid` is refused. Answered `drop`, the positions are written without Zs. The GeoJSON file is read back,
its numbers within 1e-8 (a degree's: about a millimetre).
"""

import json
import shutil
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import crs_vertical_cases as cv  # noqa: E402
import geoid_cases as G  # noqa: E402
import pyproj  # noqa: E402
from pyproj import Transformer  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1/cad.layers.export.wgs84.json"
PROJECT = 5256
ED50 = 23036
TG = G.TG
ANTALYA = G.PROJECT_HEIGHTS
ELL = {"kind": "ellipsoidal"}
EGM96 = {"kind": "orthometric", "verticalSrid": 5773}
NOT_HERE = {"name": "EGM2008 (bu cihazda yok)", "sha256": "ab" * 32}
VERTICAL_NAMES = {5775: "Antalya height", 3855: "EGM2008 height", 5773: "EGM96 height"}
WITHIN = 1e-8
KOT_ADDRESS = "$fixture:data/v1/oturum-kot.gpkg"
STYLE = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}
AD = [{"name": "ad", "kind": "text"}]

# Points: name, x, y, Z (none: without).
KOTLU = [("K1", 600200.0, 4410200.0, 1043.25), ("K2", 600210.0, 4410200.0, 1043.5)]
KARMA = [("Z1", 600300.0, 4410300.0, 1044.0), ("D1", 600310.0, 4410300.0, None)]
DUZ = [("P1", 600400.0, 4410400.0, None)]
# A WGS 84 project's point (Sivas): longitude, latitude, Z.
SIVAS = [("S1", 37.0179, 39.7477, 1300.0)]


def ortho(v, g=None):
    h = {"kind": "orthometric", "verticalSrid": v}
    if g:
        h["geoid"] = g
    return h


def title(h, source=True):
    """A height reference as the export's words name it: an ellipsoidal one by its side."""
    if h["kind"] == "ellipsoidal":
        return "projenin datumunda elipsoit yüksekliği" if source else "WGS 84 elipsoit yüksekliği"
    t = f"ortometrik, {VERTICAL_NAMES[h['verticalSrid']]} (EPSG:{h['verticalSrid']})"
    if h.get("geoid"):
        t += f", geoit {h['geoid']['name']}"
    return t


# ── The drawings ───────────────────────────────────────────────────────────────────────────────────────────────────


def layer(lid, name, **more):
    node = {"id": lid, "name": name, "type": "layer", "visible": True, "locked": False, "expanded": True,
            "style": STYLE, "children": []}
    node.update(more)
    return node


def points(lid, rows, first):
    out = []
    for i, (ad, x, y, z) in enumerate(rows):
        p = {"x": x, "y": y}
        if z is not None:
            p["z"] = z
        out.append({"kind": "point", "id": first + i, "layerId": lid, "attrs": {"ad": ad}, "p": p})
    return out


def drawing(srid=PROJECT, heights=ANTALYA):
    """The project's layers: points all with Zs, with and without, without; a data layer whose rows take Z each as it
    has (layer_session_command_cases.py's `serbest`: its first row with Zs, its second without)."""
    settings = {"srid": srid, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                "plotScale": 1000, "workspace": "gis", "drawingFont": "barlow"}
    if heights is not None:
        settings["heights"] = heights
    return {
        "format": "kentos.document", "version": 1, "name": "Kotlar WGS 84'e", "settings": settings,
        "origin": {"x": 600000, "y": 4410000},
        "layers": [
            layer("kotlu", "Kotlu", geometry="point", fields=AD),
            layer("karma", "Karma", geometry="point", fields=AD),
            layer("duz", "Düz", geometry="point", fields=AD),
            layer("serbest", "Serbest", geometry="area",
                  data={"driver": "gpkg", "address": KOT_ADDRESS, "table": "serbest", "key": "fid",
                        "geometry": {"column": "geom", "typeName": "POLYGON", "srid": 5256, "z": True}},
                  fields=AD),
        ],
        "activeLayer": "kotlu",
        "entities": points("kotlu", KOTLU, 1) + points("karma", KARMA, 10) + points("duz", DUZ, 20),
        "styles": {"items": [], "categories": []},
    }


def wgs84_drawing():
    """A WGS 84 project in Antalya heights: its point in longitude and latitude."""
    d = drawing(4326)
    d["origin"] = {"x": 37, "y": 39}
    d["layers"] = [layer("kotlu", "Kotlu", geometry="point", fields=AD)]
    d["entities"] = points("kotlu", SIVAS, 1)
    return d


def with_heights(h, srid=PROJECT):
    return drawing(srid, h)


# ── The ways ───────────────────────────────────────────────────────────────────────────────────────────────────────


def through_geoid(srid, g):
    """An orthometric height into a WGS 84 ellipsoidal one through its geoid: PROJ's pipeline of the record, checked by
    the script's own N on PROJ's horizontal move (TUREF's way into WGS 84 is null)."""
    pipeline = Transformer.from_pipeline(G.record(srid, 4326, False, g, None, None)["pipeline"])
    plane = Transformer.from_crs(f"EPSG:{srid}", "EPSG:4326", always_xy=True)

    def move(x, y, z):
        lon, lat = plane.transform(x, y)
        if z is None:
            return lon, lat, None
        plon, plat, h = pipeline.transform(x, y, z)
        glon, glat = G.geographic(srid, x, y)
        own = z + G.own_n(G.file_of(g), glon, glat)
        assert abs(plon - lon) < 1e-12 and abs(plat - lat) < 1e-12 and abs(h - own) < 1e-9, (plon - lon, h - own)
        return plon, plat, h
    return move


def plane(srid, keep=True):
    """PROJ's horizontal move into WGS 84; the Z as it is (`keep`) or none."""
    t = Transformer.from_crs(f"EPSG:{srid}", "EPSG:4326", always_xy=True)

    def move(x, y, z):
        lon, lat = t.transform(x, y)
        return lon, lat, z if keep else None
    return move


def ellipsoidal(srid):
    """An ellipsoidal height riding the 3D Helmert into WGS 84's ellipsoid (PROJ's 3D operation)."""
    t3 = cv.proj_3d(srid, 4326)

    def move(x, y, z):
        assert z is not None
        return t3(x, y, z)
    return move


def only_heights(g):
    """A WGS 84 project's point: its place as it is, its orthometric height through its geoid (the script's own N,
    checked by PROJ's `vgridshift` on the place)."""
    pipeline = Transformer.from_pipeline(
        "+proj=pipeline +step +proj=unitconvert +xy_in=deg +xy_out=rad "
        f"+step +proj=vgridshift +grids={g['sha256']}.{G.ext(G.file_of(g))} +multiplier=1 "
        "+step +proj=unitconvert +xy_in=rad +xy_out=deg")

    def move(lon, lat, z):
        h = z + G.own_n(G.file_of(g), lon, lat)
        _, _, ph = pipeline.transform(lon, lat, z)
        assert abs(ph - h) < 1e-9, ph - h
        return lon, lat, h
    return move


# ── The answers ────────────────────────────────────────────────────────────────────────────────────────────────────


def tmp(name):
    return f"$tmp:wgs84/{name}"


def completed(output, warnings=None):
    return {"status": "completed", "output": output, "warnings": warnings or []}


def failed(code, message, path="zMove"):
    return {"status": "failed", "error": {"code": code, "message": message, "path": path}}


def asked(message):
    return {"status": "needs_input", "error": {"code": "vertical_datum", "message": message, "path": "zMove"}}


def exported(fmt, file, written, geometry, z=None, srid=4326):
    out = {"format": fmt, "files": [tmp(file)], "written": written, "fields": ["ad"], "geometry": geometry,
           "srid": srid, "revision": "$current"}
    if z is not None:
        out["z"] = {"how": z[0], "objects": z[1]}
    return out


def dropped(n):
    return [{"code": "z_dropped", "message": f"{n} nesnenin Z'leri bırakılır (zMove: drop); nesneler Z'siz yazılır.",
             "path": "zMove"}]


def export(layer_id, fmt, file, result, op="execute", **more):
    return {"op": op, "input": {"layer": layer_id, "format": fmt, "path": tmp(file), **more}, "result": result}


def collection(name, rows, move):
    feats = []
    for ad, x, y, z in rows:
        lon, lat, h = move(x, y, z)
        c = [lon, lat] + ([] if h is None else [h])
        feats.append({"type": "Feature", "properties": {"ad": ad}, "geometry": {"type": "Point", "coordinates": c},
                      "kentos": {"layer": name}})
    return {"type": "FeatureCollection", "name": name, "features": feats}


def read_back(file, name, rows, move):
    return {"op": "readFile", "from": tmp(file), "as": "json", "returns": collection(name, rows, move),
            "within": WITHIN}


def changes(what, fmt, words, source, target):
    return (f"{what}; {fmt} kotları {words} olarak yazar ve Z'lerin düşey datumu değişiyor: {source} → {target}. "
            "Z'ler sessizce yazılmaz: çevrilsin (zMove: geoid; ortometrik kot geoit modeliyle, elipsoit yüksekliği "
            "datum kaymasıyla) ya da bırakılsın (zMove: drop).")


GEOJSON_HEIGHTS = "WGS 84 elipsoit yüksekliği"
KML_HEIGHTS = "EGM96 kotu"
NOT_SAID = ("Katmanın 2 nesnesi Z'li; projenin datumu WGS 84'e kaydırılıyor ve kotlarının ne olduğu söylenmedi "
            "(GeoJSON kotları WGS 84 elipsoit yüksekliği olarak yazar). Projenin kotlarını Proje ayarları › Kotlar ve "
            "epok'ta söyleyin ya da Z'leri bırakın (zMove: drop). Z'ler bir varsayımla yazılmaz.")


def case(name, steps, setup=None):
    out = {"name": name, "steps": steps}
    if setup is not None:
        out["setup"] = setup
    return out


def cases():
    antalya_to_ell = changes("Katmanın 2 nesnesi Z'li", "GeoJSON", GEOJSON_HEIGHTS, title(ANTALYA), title(ELL, False))
    antalya_to_egm96 = changes("Katmanın 2 nesnesi Z'li", "KML", KML_HEIGHTS, title(ANTALYA), title(EGM96, False))
    tg = through_geoid(PROJECT, TG)
    # Each write has its own file: the cases share one folder, and a file that is there is not written over.
    return [
        case("GeoJSON, proje Antalya kotunda: Z'li katman sorar, plan da", [
            export("kotlu", "geojson", "sorar.geojson", asked(antalya_to_ell)),
            export("kotlu", "geojson", "sorar.geojson", asked(antalya_to_ell), op="plan"),
        ]),
        case("GeoJSON, zMove: geoid: konum ve kot TG geoidiyle WGS 84 elipsoit yüksekliğine", [
            export("kotlu", "geojson", "geoid.geojson",
                   completed(exported("geojson", "geoid.geojson", 2, "POINT Z", ("geoid", 2))), zMove="geoid"),
            read_back("geoid.geojson", "Kotlu", KOTLU, tg),
        ]),
        case("GeoJSON, zMove: drop: konumlar Z'siz, söylenir", [
            export("kotlu", "geojson", "drop.geojson",
                   completed(exported("geojson", "drop.geojson", 2, "POINT", ("dropped", 2)), dropped(2)),
                   zMove="drop"),
            read_back("drop.geojson", "Kotlu", KOTLU, plane(PROJECT, keep=False)),
        ]),
        case("GeoJSON, Z'li ve Z'siz noktalar, zMove: geoid: yalnız Z'li olan çevrilir", [
            export("karma", "geojson", "karma.geojson",
                   asked(changes("Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz", "GeoJSON", GEOJSON_HEIGHTS,
                                 title(ANTALYA), title(ELL, False)))),
            export("karma", "geojson", "karma.geojson",
                   completed(exported("geojson", "karma.geojson", 2, "POINT", ("geoid", 1))), zMove="geoid"),
            read_back("karma.geojson", "Karma", KARMA, tg),
        ]),
        case("GeoJSON, veri katmanı Z'si isteğe bağlı satırlar: sütunu adıyla sorar; zMove: geoid, Z'li satır sayılır", [
            export("serbest", "geojson", "serbest.geojson",
                   asked(changes("“serbest” tablosunun satırları Z'li de Z'siz de olabilir", "GeoJSON",
                                 GEOJSON_HEIGHTS, title(ANTALYA), title(ELL, False)))),
            export("serbest", "geojson", "serbest.geojson",
                   completed(exported("geojson", "serbest.geojson", 2, "POLYGON", ("geoid", 1))), zMove="geoid"),
        ]),
        case("GeoJSON, proje TUREF'te elipsoit yüksekliğinde: datum kaymıyor, Z'ler olduğu gibi", [
            export("kotlu", "geojson", "elipsoit.geojson",
                   completed(exported("geojson", "elipsoit.geojson", 2, "POINT Z", ("kept", 2)))),
            read_back("elipsoit.geojson", "Kotlu", KOTLU, plane(PROJECT)),
        ], with_heights(ELL)),
        case("GeoJSON, projenin kotları söylenmemiş, TUREF: datum kaymıyor, Z'ler olduğu gibi", [
            export("kotlu", "geojson", "soylenmemis.geojson",
                   completed(exported("geojson", "soylenmemis.geojson", 2, "POINT Z", ("kept", 2)))),
            read_back("soylenmemis.geojson", "Kotlu", KOTLU, plane(PROJECT)),
        ], with_heights(None)),
        case("GeoJSON, ED50 / UTM 36N projesi elipsoit yüksekliğinde: datum kayıyor, sorar; zMove: geoid 3B Helmert'le", [
            export("kotlu", "geojson", "ed50.geojson",
                   asked(changes("Katmanın 2 nesnesi Z'li", "GeoJSON", GEOJSON_HEIGHTS, title(ELL),
                                 title(ELL, False)))),
            export("kotlu", "geojson", "ed50.geojson",
                   completed(exported("geojson", "ed50.geojson", 2, "POINT Z", ("geoid", 2))), zMove="geoid"),
            read_back("ed50.geojson", "Kotlu", KOTLU, ellipsoidal(ED50)),
        ], with_heights(ELL, ED50)),
        case("GeoJSON, ED50 projesinin kotları söylenmemiş: sorar; zMove: geoid reddedilir (heights_unknown)", [
            export("kotlu", "geojson", "ed50-soylenmemis.geojson", asked(NOT_SAID)),
            export("kotlu", "geojson", "ed50-soylenmemis.geojson",
                   failed("heights_unknown", "Z'ler çevrilemiyor: projenin kotlarının ne olduğu söylenmedi. Projenin "
                          "kotlarını Proje ayarları › Kotlar ve epok'ta söyleyin ya da Z'leri bırakın (zMove: drop)."),
                   zMove="geoid"),
        ], with_heights(None, ED50)),
        case("GeoJSON, WGS 84 projesi Antalya kotunda: zMove: geoid, konum aynı, yalnız kot geoitle", [
            export("kotlu", "geojson", "wgs84.geojson",
                   asked(changes("Katmanın 1 nesnesi Z'li", "GeoJSON", GEOJSON_HEIGHTS, title(ANTALYA),
                                 title(ELL, False)))),
            export("kotlu", "geojson", "wgs84.geojson",
                   completed(exported("geojson", "wgs84.geojson", 1, "POINT Z", ("geoid", 1))), zMove="geoid"),
            read_back("wgs84.geojson", "Kotlu", SIVAS, only_heights(TG)),
        ], wgs84_drawing()),
        case("ret: projenin ortometrik kotunun geoidi yok (geoid_required)", [
            export("kotlu", "geojson", "geoitsiz.geojson",
                   asked(changes("Katmanın 2 nesnesi Z'li", "GeoJSON", GEOJSON_HEIGHTS, title(ortho(5775)),
                                 title(ELL, False)))),
            export("kotlu", "geojson", "geoitsiz.geojson",
                   failed("geoid_required",
                          f"Z'ler çevrilemiyor ({title(ortho(5775))} → {title(ELL, False)}): projenin ortometrik "
                          "kotlarının geoit modeli SHA-256'sıyla söylenmedi. Geoit modelini Proje ayarları › Kotlar ve "
                          "epok'ta seçin ya da Z'leri bırakın (zMove: drop)."), zMove="geoid"),
        ], with_heights(ortho(5775))),
        case("ret: projenin geoit ızgarası bu cihazda yok (geoid_missing)", [
            export("kotlu", "geojson", "izgarasiz.geojson",
                   failed("geoid_missing",
                          f"“{NOT_HERE['name']}” geoit modelinin ızgarası ({NOT_HERE['sha256'][:12]}…) bu cihazın "
                          "ızgara kitaplığında yok. Izgarayı Proje ayarları › Izgaralar'a ekleyin; daha düşük "
                          "doğruluklu bir yola geçilmez."), zMove="geoid"),
        ], with_heights(ortho(3855, NOT_HERE))),
        case("KML, proje Antalya kotunda: sorar; zMove: geoid reddedilir (EGM96'ya geoit modeli yok); zMove: drop", [
            export("kotlu", "kml", "antalya.kml", asked(antalya_to_egm96)),
            export("kotlu", "kml", "antalya.kml",
                   failed("vertical_unsupported",
                          f"Z'ler çevrilemiyor ({title(ANTALYA)} → {title(EGM96, False)}): KML kotları EGM96 kotu "
                          "olarak yazar ve KentOS'ta bu düşey datuma çeviren bir geoit modeli yok; kotlar yaklaşık bir "
                          "yolla çevrilmez. Z'leri bırakın (zMove: drop) ya da kotları WGS 84 elipsoit yüksekliği "
                          "olarak yazan GeoJSON'a aktarın."), zMove="geoid"),
            export("kotlu", "kml", "antalya.kml",
                   completed(exported("kml", "antalya.kml", 2, "POINT", ("dropped", 2)), dropped(2)), zMove="drop"),
        ]),
        case("KML, proje EGM96 kotunda: KML'nin kotu, Z'ler olduğu gibi", [
            export("kotlu", "kml", "egm96.kml", completed(exported("kml", "egm96.kml", 2, "POINT Z", ("kept", 2)))),
        ], with_heights(EGM96)),
        case("KML, proje TUREF'te elipsoit yüksekliğinde: EGM96 kotuna çevrilmeli, sorar; zMove: geoid reddedilir", [
            export("kotlu", "kml", "elipsoit.kml",
                   asked(changes("Katmanın 2 nesnesi Z'li", "KML", KML_HEIGHTS, title(ELL), title(EGM96, False)))),
            export("kotlu", "kml", "elipsoit.kml",
                   failed("vertical_unsupported",
                          f"Z'ler çevrilemiyor ({title(ELL)} → {title(EGM96, False)}): KML kotları EGM96 kotu olarak "
                          "yazar ve KentOS'ta bu düşey datuma çeviren bir geoit modeli yok; kotlar yaklaşık bir yolla "
                          "çevrilmez. Z'leri bırakın (zMove: drop) ya da kotları WGS 84 elipsoit yüksekliği olarak "
                          "yazan GeoJSON'a aktarın."), zMove="geoid"),
        ], with_heights(ELL)),
        case("KML, Z'li ve Z'siz noktalar, zMove: drop: yalnız Z'li olan sayılıp söylenir", [
            export("karma", "kml", "karma.kml",
                   completed(exported("kml", "karma.kml", 2, "POINT", ("dropped", 1)), dropped(1)), zMove="drop"),
        ]),
        case("GeoJSON, projenin kotları söylenmemiş, TUREF, zMove: geoid: datum kaymıyor, çevrilecek bir şey yok", [
            export("kotlu", "geojson", "soylenmemis-geoid.geojson",
                   completed(exported("geojson", "soylenmemis-geoid.geojson", 2, "POINT Z", ("kept", 2))),
                   zMove="geoid"),
            read_back("soylenmemis-geoid.geojson", "Kotlu", KOTLU, plane(PROJECT)),
        ], with_heights(None)),
        case("GeoJSON, z: false: Z yazılmaz, sorulmaz", [
            export("kotlu", "geojson", "zsiz.geojson",
                   completed(exported("geojson", "zsiz.geojson", 2, "POINT")), z=False),
            read_back("zsiz.geojson", "Kotlu", KOTLU, plane(PROJECT, keep=False)),
        ]),
        case("Z'siz katman: sorulmaz, zMove verilse de bir şey söylemez", [
            export("duz", "geojson", "duz.geojson", completed(exported("geojson", "duz.geojson", 1, "POINT"))),
            export("duz", "geojson", "duz-drop.geojson",
                   completed(exported("geojson", "duz-drop.geojson", 1, "POINT")), zMove="drop"),
        ]),
        case("projenin koordinatlarıyla GeoJSON: kotlar projeninkiyle, sorulmaz; zMove reddedilir", [
            export("kotlu", "geojson", "proje.geojson",
                   completed(exported("geojson", "proje.geojson", 2, "POINT Z", srid=PROJECT)),
                   options={"projectCoordinates": True}),
            export("kotlu", "geojson", "proje-zmove.geojson",
                   failed("invalid_option", "Z'lerin sorusu (zMove) yalnız WGS 84'e yazılan GeoJSON'da ve KML'de "
                          "vardır; projenin koordinatlarıyla yazılan GeoJSON kotları projenin kotlarıyla yazar, zMove "
                          "verilmez."), options={"projectCoordinates": True}, zMove="geoid"),
        ]),
        case("Shapefile: zMove reddedilir", [
            export("kotlu", "shapefile", "kotlu.shp",
                   failed("invalid_option", "Z'lerin sorusu (zMove) yalnız WGS 84'e yazılan GeoJSON'da ve KML'de "
                          "vardır; Shapefile kotları projenin kotlarıyla yazar, zMove verilmez."), zMove="drop"),
        ]),
    ]


def build():
    # PROJ reads the grid by the name the record gives it: its SHA-256.
    tmp_dir = Path(tempfile.mkdtemp(prefix="kentos-export-z-"))
    shutil.copy(G.GRIDS / "tg.gtx", tmp_dir / f"{G.sha(G.GRIDS / 'tg.gtx')}.{G.ext('tg.gtx')}")
    pyproj.datadir.append_data_dir(str(tmp_dir))
    try:
        return {"format": "kentos.command-cases", "version": 1, "command": "cad.layers.export",
                "commandVersion": 1, "title": "Katmanı dışa aktar: WGS 84'e yazılan Z'ler ve biçimin düşey datumu",
                "note": "ADR 9407 karar 33. GeoJSON'un kotları WGS 84 elipsoit yüksekliği (RFC 7946 §4), KML'ninkiler "
                        "EGM96 kotu (OGC KML 2.2). Proje TUREF / TM36, Antalya kotu (sentetik TG geoidi, "
                        "fixtures/geoid/v1). Z düşey datum aynı kalıyorsa olduğu gibi yazılır, değişiyorsa komut "
                        "sorar: geoid yanıtında konum ve kot PROJ'un yoluyla (vgridshift, ızgara SHA-256 adıyla; ED50'de "
                        "3B Helmert) ve ikinci yoldan (betiğin kendi N'i), drop yanıtında Z'siz. GeoJSON geri okunur, "
                        "sayılar 1e-8 içinde. Bağımsız başvuru: scripts/fixtures/layer_export_wgs84_z_cases.py.",
                "grids": {"tg.gtx": TG["sha256"]},
                "setup": drawing(), "cases": cases()}
    finally:
        shutil.rmtree(tmp_dir, ignore_errors=True)


def main():
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT.relative_to(ROOT)} güncel değil", file=sys.stderr)
            return 1
        print(f"{OUT.name}: tutarlı")
        return 0
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(json.loads(text)['cases'])} durum yazıldı")
    return 0


if __name__ == "__main__":
    sys.exit(main())
