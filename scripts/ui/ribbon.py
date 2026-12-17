#!/usr/bin/env python3
"""The desktop's ribbon (docs/adr/0622 §3–§4): each project type's tabs and the
tabs a selection opens by its objects' kinds, written to catalog/v1/ribbon.json.

The ribbon is kept here as a short Python table and written as JSON for the
desktop to embed (apps/desktop/src/shell/catalog.rs). A split button by key
({"split": "circle"}) takes the interface catalog's split with that key
(catalog/v1/desktop.json, layout.splits), its methods too. Commands are the catalog's ids; İşlemler's tools appear only in the
contextual tabs, the toolbox has every one.

    python3 scripts/ui/ribbon.py          # writes catalog/v1/ribbon.json
    python3 scripts/ui/ribbon.py --check  # fails when the file is not current
"""
import json, sys
from pathlib import Path

def C(i, size='small', works=(), modes=()):
    c = {"command": i, "size": size}
    if works: c["works"] = list(works)
    if modes: c["modes"] = list(modes)
    return c
def L(i, works=(), modes=()): return C(i, 'large', works, modes)
def S(i, works=(), modes=()): return C(i, 'small', works, modes)
# A seldom used command of a panel's ▾ only some CAD works (or one project type) have (docs/adr/0802).
def W(i, works=(), modes=()):
    w = {"command": i}
    if works: w["works"] = list(works)
    if modes: w["modes"] = list(modes)
    return w
def SP(key, size='small', entries=None):
    # `entries`: the split's entries only some CAD works show, by their labels (docs/adr/0802): {"Semt": MAP}.
    s = {"split": key, "size": size}
    if entries: s["entryWorks"] = {label: list(w) for label, w in entries.items()}
    return s
# The interface catalog's shared splits: a family names one by its key and takes its entries (docs/adr/0622 §3).
DESKTOP = json.loads((Path(__file__).resolve().parents[2] / "catalog" / "v1" / "desktop.json").read_text(encoding="utf-8"))
SPLITS = DESKTOP["layout"]["splits"]
def tool_methods(tool, groups):
    """A tool's methods (desktop.json `methods`) as a family's entries, each under its section (`groups`, by option;
    usage review G30-45)."""
    return [dict({k: m[k] for k in ("command", "label", "option", "description", "aliases", "icon") if m.get(k)},
                 group=groups[m["option"]]) for m in DESKTOP["methods"] if m["command"] == tool]
# A section of a group's corner panel (usage review G30-45, docs/adr/9390): the commands after it read under its title.
def H(title): return {"header": title}
def FAM(key, title, size, entries, works=(), modes=()):
    """A family of tools under one button (usage review G30-44, docs/adr/9390): its name on the button, its tools in its
    list by their own words. An entry is (command, label), (command, label, works), (command, label, works, group), a
    dict (an entry one project type alone shows, `modes`) or a shared split's key, whose entries (a tool's methods) come
    under the tool's name; a tool with methods (desktop.json `methods`) takes them after its entry, under its name too
    (`group`). A family a program shows with one tool is that tool's plain button (catalog/reading.rs)."""
    split = []
    for e in entries:
        # A shared split's key, or its key and the works some of its entries show for, by their labels
        # ({"Semt": MAP}, docs/adr/0802).
        if isinstance(e, str) or (isinstance(e, tuple) and isinstance(e[1], dict)):
            key, works_of = (e, {}) if isinstance(e, str) else e
            shared = SPLITS[key]["split"]
            for x in shared:
                x = dict(x, title=title, group=x.get("group") or shared[0]["title"])
                if x["label"] in works_of:
                    x["works"] = list(works_of[x["label"]])
                split.append(x)
            continue
        # A dict: an entry one project type alone shows ({"modes": IN_CAD}), or one of its own title.
        if isinstance(e, dict):
            split.append(dict({"title": title}, **e))
            continue
        x = {"command": e[0], "title": title, "label": e[1]}
        if len(e) > 2 and e[2]: x["works"] = list(e[2])
        if len(e) > 3 and e[3]: x["group"] = e[3]
        split.append(x)
    f = {"key": key, "size": size, "split": split}
    if works: f["works"] = list(works)
    if modes: f["modes"] = list(modes)
    return f
# Boşluk, Niş, Baca: the openings that are no door or window (docs/adr/0719).
OPENINGS = {"key": "archOpenings", "size": "small", "split": [
    {"command": "tool.opening", "title": "Boşluk", "label": "Boşluk"},
    {"command": "tool.niche", "title": "Boşluk", "label": "Niş"},
    {"command": "tool.flue", "title": "Boşluk", "label": "Baca"},
    # A wall's profiles (docs/adr/8173): what a wall carries along it, beside what is cut in it; the tab has its 30
    # buttons (DESIGN.md §7.3.1).
    {"command": "tool.moulding", "title": "Boşluk", "label": "Cephe silmesi"},
    {"command": "tool.coping", "title": "Boşluk", "label": "Duvar harpuştası"},
]}
def M(label, blocks, size='small', checklist=False, works=(), modes=()):
    # A block is (title, ids), (title, ids, works) or (title, ids, works, modes): a block only some CAD works, or one
    # project type, have (docs/adr/0802). A menu that is no checklist shows its blocks' commands as one list.
    def block(b):
        out = {"label": b[0], "items": b[1]}
        if len(b) > 2 and b[2]: out["works"] = list(b[2])
        if len(b) > 3 and b[3]: out["modes"] = list(b[3])
        return out
    m = {"menu": label, "size": size, "blocks": [block(b) for b in blocks]}
    if checklist: m["checklist"] = True
    if works: m["works"] = list(works)
    if modes: m["modes"] = list(modes)
    return m
def B(name): return {"builtin": name}
def P(label, icon, items, overflow=(), launcher=None, keep=False, works=(), modes=(), labels=None, roles=(),
      steady=False):
    # `labels`: the panel's name in a CAD work that holds other things (docs/adr/0802), by the work.
    # `steady`: a panel used all the time keeps its place with every button off (Pano); another folds into its named
    # button while none of its buttons can do anything (usage review G30-47, docs/adr/9393).
    # `roles`: a contextual panel offered only when the selected objects play that role in the project (a zoning plan,
    # a surface's points, a network's lines; MAP-01, docs/adr/2480).
    p = {"label": label, "icon": icon, "items": items}
    if overflow: p["overflow"] = list(overflow)
    if launcher: p["launcher"] = launcher
    if keep: p["keep"] = True
    if steady: p["steady"] = True
    if works: p["works"] = list(works)
    if modes: p["modes"] = list(modes)
    if labels: p["workLabels"] = dict(labels)
    if roles: p["roles"] = list(roles)
    return p
# A CAD tab, panel, button, menu block or ▾ command only some works show (docs/adr/0801, 0802): `works` names them
# (architecture, map); none: every work, and a CAD project not asked its work shows them all. A module's program
# offers only what its works show, and what MODULES gives it (docs/adr/0802): Komut ara, the command line, the
# shortcuts and the ribbon's own run find nothing else.
def T(i, label, panels, works=()):
    t = {"id": i, "label": label, "panels": panels}
    if works: t["works"] = list(works)
    return t
MAP = ["map"]
ARCHITECTURE = ["architecture"]
# A road (plan/road.md, KentOS Yol): a map's survey, basemaps, rasters and terrain are a road's too; its parcels, zoning,
# addresses, topology and overlap are not.
ROAD = ["road"]
MAP_ROAD = ["map", "road"]
# A contextual tab's panel, button, menu block or ▾ command one project type alone shows (docs/adr/0802), as `modes`
# names a contextual tab's types: CAD's drafting (Koordinat yaz, Km yaz, ölçekli açıklama) a CBS selection does not
# offer, and CBS's analysis (mekânsal istatistik, uygunluk, uzaktan algılama) no CAD work offers.
IN_CAD = ["cad"]
IN_GIS = ["gis"]
# Mesafe ölç, Alan hesapla, Koordinat oku, Açı ölç and Bilgi: any drawing's queries. A map's Ölçme starts with them.
# A building has no surveying (docs/adr/0802): KentOS Mimari keeps them in Görünüm › Sorgu as one button, the last
# used on it. Giriş is full: at
# 1440 px even one more panel leaves buttons without their names (ADR 0622 §3), Görünüm has room for one button.
QUERY = [S("tool.measure"), S("tool.area"), S("crs.query"), S("tool.measureAngle"), S("tool.identify")]
QUERY_SPLIT = {"key": "archQuery", "size": "large", "split": [
    {"command": "tool.measure", "title": "Mesafe ölç", "label": "Mesafe ölç"},
    {"command": "tool.area", "title": "Alan hesapla", "label": "Alan hesapla"},
    {"command": "crs.query", "title": "Koordinat oku", "label": "Koordinat oku"},
    {"command": "tool.measureAngle", "title": "Açı ölç", "label": "Açı ölç"},
    {"command": "tool.identify", "title": "Bilgi", "label": "Bilgi"},
]}
# Ölçülendirme ▾: its Semt, a bearing (a survey measure, docs/adr/0147), is a map's (docs/adr/0802).
def DIMENSION(size): return SP("dimension", size, entries={"Semt": MAP})
def toTab(tab, title): return {"tab": tab, "title": title}
def toCmd(cmd, title): return {"command": cmd, "title": title}

# The kinds a selection may take, by what they are (usage review G30-45: a list of 17 reads by its sections).
SELECT_KINDS = [
    ("Nokta, çizgi ve alan", ["edit.selectFilter.point", "edit.selectFilter.line", "edit.selectFilter.polyline",
        "edit.selectFilter.polygon", "edit.selectFilter.circle", "edit.selectFilter.arc", "edit.selectFilter.ellipse",
        "edit.selectFilter.spline", "edit.selectFilter.xline", "edit.selectFilter.ray"]),
    ("Açıklama", ["edit.selectFilter.text", "edit.selectFilter.dimension", "edit.selectFilter.leader",
        "edit.selectFilter.table", "edit.selectFilter.hatch"]),
    ("Blok ve resim", ["edit.selectFilter.insert", "edit.selectFilter.image"])]
ARCH_KINDS = ["edit.selectFilter.wall", "edit.selectFilter.opening", "edit.selectFilter.space",
    "edit.selectFilter.grid", "edit.selectFilter.column", "edit.selectFilter.beam", "edit.selectFilter.stair",
    "edit.selectFilter.ramp", "edit.selectFilter.tag", "edit.selectFilter.viewmark", "edit.selectFilter.slab",
    "edit.selectFilter.roof", "edit.selectFilter.railing"]
def select_filter(cad):
    # The status bar's Süzgeç lists the kinds; the drop-down is the same list. The architectural kinds are a building's
    # (docs/adr/0802): KentOS Mimari's, never KentOS Harita's or a CBS project's.
    arch = [("Mimari nesneler", ARCH_KINDS, ARCHITECTURE)] if cad else []
    return M("Seçim süzgeci", [("", ["edit.selectFilter"])] + SELECT_KINDS + arch
        + [("", ["edit.selectFilterAll", "edit.selectFilterNone"])], checklist=True)

BASEMAPS = M("Altlık", [
    ("OpenStreetMap", ["basemap.osmStandard", "basemap.osmTopo", "basemap.osmHot", "basemap.cyclosm"]),
    ("Vektör altlıklar", ["basemap.ofmLiberty", "basemap.ofmBright", "basemap.ofmPositron"]),
    ("Uydu ve hava fotoğrafı", ["basemap.esriImagery"]),
    ("Türkiye", ["basemap.hgmHarita", "basemap.hgmOrtofoto"]),
    ("Google Haritalar", ["basemap.googleRoadmap", "basemap.googleSatellite", "basemap.googleTerrain", "basemap.googleHybrid"]),
    ("Anahtarlı servisler", ["basemap.maptilerStreets", "basemap.maptilerSatellite"]),
    ("", ["basemap.remove"])], size='large')

# Geographic data and survey points come and go with a map (docs/adr/0802); a building's exchange is drawings.
IMPORT_CAD = M("İçe aktar", [
    ("Çizim", ["file.import.dwg", "file.import.dxf", "file.import.ncz", "file.import.pdf"]),
    ("Coğrafi veri", ["file.import.shp", "file.import.geojson", "file.import.kml", "file.import.gpkg", "file.import.csv"],
     MAP),
    ("Noktalar", ["file.import.ncn", "file.import.gnss", "file.import.photos"], MAP),
    # An IFC model opened in the program's own viewer (docs/adr/8073).
    ("Bina modeli", ["ifc.view"])], size='large')
def export_menu(cad):
    # A building's model for the digital permit (Dijital Proje Yönetmeliği EK-5: IFC 4.3; docs/adr/8047), whole or
    # cut by storeys; a CBS project holds no building.
    building = [("Bina modeli", ["arch.ifcExport", "arch.ifcExportCut"], ARCHITECTURE)] if cad else []
    return M("Dışa aktar", [("Çizim", ["file.export.dwg", "file.export.dxf"])] + building + [
        ("Coğrafi veri", ["file.export.shp", "file.export.geojson", "file.export.kml", "file.export.gpx",
                          "file.export.gpkg", "file.export.fgb", "file.export.parquet", "file.export.gml",
                          "file.export.csv"], MAP),
        ("Noktalar", ["file.export.ncn", "file.export.xyz"], MAP),
        ("Denetim", ["file.exchangeCheck"])], size='large')
# A CBS layer holds one kind of object (docs/adr/0622 §5): Yeni katman ▾ asks which; Karışık is any kind.
NEW_LAYER = M("Yeni katman", [("", ["layer.new"]),
    ("Türüyle", ["layer.newPoint", "layer.newLine", "layer.newArea", "layer.newAnnotation"])])

# Its blocks read under their headers (docs/adr/9342): the providers' kinds, a GeoPackage's tiles among the rasters.
ADD_DATA = M("Veri ekle", [
    ("Vektör", ["file.import.gpkg", "file.import.shp", "file.import.geojson", "file.import.kml",
                "file.import.csv", "file.import.fgb", "file.import.parquet", "file.import.gml"]),
    ("Raster ve karo", ["raster.add", "raster.gpkgRead"]),
    ("Nokta bulutu ve mesh", ["pointcloud.add", "mesh.add"]),
    ("Harita ve CAD", ["file.import.dwg", "file.import.dxf", "file.import.ncz", "file.import.pdf"]),
    ("Saha verileri", ["file.import.ncn", "file.import.gnss", "file.import.photos"])], size='large')

# A layer's tools in the corner of Katmanlar, by what they act on (usage review G30-45, docs/adr/9390): the layer of a
# clicked object, every layer, the saved states. Kullanılmayanları temizle is Yönet's in a CAD project.
def layer_corner(cad):
    return [H("Tıklanan nesnenin katmanı"), "tool.layerOff", "tool.layerIsolate", "tool.layerLock", "tool.layerFreeze",
        "tool.layerMakeActive", "tool.layerMatch", "tool.copyToLayer",
        H("Bütün katmanlar"), "layer.unisolate", "layer.thawAll", "layer.merge", "layer.translate", "layer.list"] \
        + ([] if cad else ["layer.purge"]) + [H("Katman durumları"), "layer.states", "layer.stateSave"]

# Publishing is Çıktı's (usage review G30-48, docs/adr/9390): Dosya opens, brings in and saves; what leaves the
# project (print, PDF, the export formats, the package, the sheets' publishing) is Çıktı's.
def file_tab(cad):
    return T("file", "Dosya", [
        P("Proje", "fileNew", [L("file.new"), L("file.open")] + ([IMPORT_CAD] if cad else [])
          + [S("file.start"), S("file.openReport"), S("file.takeFrom")]),
        P("Kaydet", "save", [L("file.save"), S("file.saveAs"), S("file.saveSelection"), S("file.recover")]),
        P("Çizimler", "docTabOpen", [S("file.openTab"), S("file.nextTab"), S("file.closeTab")]),
        P("Bulut", "cloud", [L("cloud.open"), L("cloud.upload"), L("cloud.portal"), S("cloud.share"), S("cloud.history"),
            S("cloud.conflicts")],
          overflow=["cloud.uploadFile", "cloud.openNewest", "cloud.rename", "cloud.delete", "server.check"]),
        P("Ayarlar", "folder", [L("file.settings"), L("tools.options")]),
    ])

def survey_tab(cad):
    if not cad:
        # The survey computations (karne, poligon, kutupsal alım, kestirme, ağ dengelemesi, aplikasyon) are KentOS
        # Harita's (docs/adr/0802): a CBS project keeps its points, its recorded measures and fitting.
        # Hızlı ölçüm (docs/adr/9328): Harita › Sorgu's measures, the same commands, first on a map's Ölçme.
        return T("survey", "Ölçme", [
            P("Hızlı ölçüm", "measure", [L("tool.measure"), S("tool.area"), S("tool.measureAngle"), S("crs.query")]),
            P("Noktalar", "point", [L("point.editor"), S("map.featuresCode"), S("crs.points"), S("file.import.gnss"),
                S("cogo.check"), S("cogo.update"), S("survey.baselines")], overflow=["asbuilt.check"]),
            P("Oturtma", "vectorFit", [S("transform.fit"), S("transform.edgematch"), S("crs.transform")]),
        ])
    # A CAD project's Ölçme is a map's (docs/adr/0801, 0802): KentOS Mimari has no tab of surveying, its queries are
    # Görünüm's. A route's station is a map's and a road's query; an address a map's (Ekle had it). Five groups, each
    # its work's whole (usage review G30-44): the queries, the field, the computations, the points, the fitting.
    return T("survey", "Ölçme", [
    P("Sorgu", "measure", [FAM("address", "Adres ara", "large", [("address.search", "Adres ara"),
            ("address.reverse", "Konumdan adres"), ("address.data", "Adres verisi"),
            ("address.compare", "Kayıtla karşılaştır"), ("address.providers", "Sağlayıcılar")], works=MAP)]
        + QUERY + [S("tool.stationOffset")]),
    # The field book and the GNSS archive's sessions (a map's), what is sent to and checked against the field.
    P("Saha ve GNSS", "fieldBook", [L("calc.fieldbook"), L("map.survey", MAP), S("file.import.gnss"),
        S("field.send"), S("asbuilt.check"), S("map.survey.import", MAP), S("map.survey.select", MAP),
        S("map.survey.adjustment", MAP)]),
    # The traverse, the polar survey and the stakeout, with the intersections and the networks adjusted: a map's GNSS
    # baselines among them (docs/adr/0802).
    P("Poligon ve hesap", "surveyTraverse", [L("calc.traverse"), L("calc.polar"), L("calc.stakeout"),
        S("calc.forward"), S("calc.resection"),
        FAM("surveyNetworks", "Ağ dengele", "small", [("calc.network", "Yatay ağ"), ("calc.levelNetwork", "Kot ağı"),
            ("survey.baselines", "GNSS ağı", MAP)])]),
    # The points, their recorded measures, and a map's feature codes: drawn by their codes, matched to the details,
    # carried to another catalog.
    P("Noktalar", "point", [L("point.editor"), S("crs.points"), S("cogo.check"), S("cogo.update"),
        S("map.featuresCode", MAP), S("map.featuresReconcile", MAP), S("map.catalogReport", MAP)]),
    P("Oturtma", "vectorFit", [S("transform.fit"), S("transform.edgematch"), S("crs.transform")]),
    ], works=MAP_ROAD)

# Yazıların boyu and Sembol boyutu, one list of two parts (usage review G30-46: a list of two is no list).
SIZES = M("Yazı ve sembol boyu", [("Yazılar", ["view.annotationSize.type", "view.annotationSize.legible",
    "view.annotationSize.true", "view.annotationSize.screen"]), ("Semboller", ["view.symbols.plot", "view.symbols.screen"])])

def view_tab(cad):
    panels = [
        P("Görünümler", "namedViews", [L("view.namedViews"), S("view.split"), S("view.splitAdd"), S("view.splitLink"), S("view.swipe"),
          S("tool.viewTwist"), S("view.northUp")]),
        P("Koordinatlar", "ucsWorld", [S("ucs.world"), S("ucs.previous"), S("tool.ucsObject")],
          overflow=["tool.ucsTwoPoints", "tool.ucsOrigin", "tool.ucsRotate", "tool.ucsNamed", "view.twistUcs"]),
        # Every value Uygulama ayarları offers, by its words there (docs/adr/9368); Çizgi kalınlığı in sight, its sizes
        # under it (docs/adr/9367); the launcher opens the settings at these rows. The theme is the settings' and the
        # bar's (the desktop never showed Tema here); Kat görünümü is Mimari › Proje › Kat's.
        P("Görünüş", "colorModeColor", [
            M("Renk kipi", [("", ["view.colorMode.color", "view.colorMode.mono", "view.colorMode.gray"])]),
            SIZES,
            M("Çizgi kalınlığı", [("", ["view.lineWeights"]),
                                  ("Boyu", ["view.lineWeightSize.paper", "view.lineWeightSize.true",
                                            "view.lineWeightSize.screen"]),
                                  # Ekrandaki kalınlık çarpanı (docs/adr/9369).
                                  ("Çarpan", ["view.lineWeightScale.half", "view.lineWeightScale.one",
                                              "view.lineWeightScale.oneHalf", "view.lineWeightScale.two",
                                              "view.lineWeightScale.three"])]),
            S("view.fills"), S("view.areaEdges"), S("view.transparency")],
          launcher=toCmd("view.engineSettings", "Görünüş ayarları…")),
        # Asistan (docs/adr/8056 §4): the user's own AI agent's panel. Tam ekran large: a full column of six beside
        # it (G30-44); Şerit harf ipuçları is Yönet › Otomasyon ve eklentiler'.
        P("Paneller", "panelRight", [L("view.fullscreen"), S("view.rightPanel"), S("view.bottomPanel"),
          S("view.assistant"), S("view.coords"), S("view.overview"), S("view.magnifier")]),
    ]
    if cad:
        # A building's queries (docs/adr/0802): KentOS Mimari has no Ölçme; its measures, one family, beside the
        # zooms.
        panels.insert(0, P("Gezinme", "zoomExtents", [L("view.zoomExtents"), dict(QUERY_SPLIT, works=ARCHITECTURE),
            S("tool.zoomWindow"), S("view.zoomSelection"), S("view.zoomLayer"), S("tool.pan"), S("view.previous"),
            S("view.next")],
            overflow=["view.zoomIn", "view.zoomOut", "view.extentCheck"],
            labels={"architecture": "Gezinme ve sorgu"}))
    else:
        # User coordinate systems are a drawing's; a CBS map's bar has no CAD terms (docs/adr/9185). A CBS map's
        # zooms are Harita's.
        panels = [p for p in panels if p["label"] != "Koordinatlar"]
    return T("view", "Görünüm", panels)

def output_tab(cad):
    # A level's plan sheets are a building's, an atlas a map's and a CBS project's (docs/adr/0802); a CBS project's
    # legend is its sheet's.
    sheets = [L("sheet.new"), L("sheet.drawingSet"), L("sheet.levels", ARCHITECTURE), S("sheet.fromTemplate"),
              S("sheet.details"), S("sheet.plotStyles")] if cad else \
             [L("sheet.new"), S("sheet.fromTemplate"), S("sheet.drawingSet"), S("style.legend")]
    return T("output", "Çıktı", [
        P("Pafta", "sheet", sheets),
        # What leaves the project, from Dosya too (usage review G30-48): the printer, the sheets' publishing, the
        # export formats and the atlas large; the package, the check before printing and a sheet's PDF small.
        P("Yayınla", "print", [L("file.print"), L("file.publish.sheets"), export_menu(cad),
            L("file.export.atlas", MAP if cad else ()), S("file.package"), S("file.preflight.sheets"),
            S("file.export.pdf")]),
    ])

# The drawing tools' families (usage review G30-44, docs/adr/9390): each button holds its kind's ways to draw, so the
# group shows every tool in its full grid and nothing waits in a corner list.
LINES = FAM("lines", "Çizgi", "large", [("tool.line", "Çizgi"), ("tool.parallel", "Paralel çizgi"),
    ("tool.perpIn", "Dik in"), ("tool.perpOut", "Dik çık"), ("tool.tangentLine", "İki daireye teğet"),
    ("tool.ray", "Işın"), ("tool.xline", "İki noktadan", (), "Yardımcı çizgi")])
POINTS = FAM("points", "Nokta", "large", [("tool.point", "Nokta"), ("tool.divide", "Böl"), "pointsBetween",
    "intersectPoint", ("tool.fourthCorner", "Dördüncü köşe")])
CIRCLES = FAM("circle", "Daire", "large", ["circle", ("tool.donut", "Halka"), ("tool.sector", "Daire dilimi"),
    ("tool.rangeRings", "Menzil halkaları", MAP)])
CURVES = FAM("curves", "Eğri", "small", [("tool.spline", "Eğri"), ("tool.nurbs", "NURBS eğrisi")])

# The blocks and the library's symbols, one group (usage review G30-44): each library by its own name (G30-46).
BLOCK_INSERT = FAM("blockInsert", "Blok ekle", "large", [("tool.blockInsert", "Blok ekle"),
    ("block.insertFile", "Dosyadan blok"), ("block.import", "Blokları al"),
    ("block.redefineFromFile", "Başka çizimden yeniden tanımla")])
BLOCK_MAKE = FAM("blockMake", "Blok oluştur", "small", [("tool.blockDefine", "Blok oluştur"),
    ("block.find", "Tekrarlanan bileşenleri bul"), ("array.find", "Dizi örüntülerini bul")])
SERVICES = FAM("services", "Harita servisi", "small", [("service.add", "Harita servisi"),
    ("service.feed", "Servisten veri al"), ("service.info", "Servis bilgisi"), ("service.connections", "Bağlantılar")])
TABLE_INSERT = FAM("tableInsert", "Tablo ekle", "large", [("table.insert", "Tablo ekle"),
    ("table.extract", "Veri çıkarımı"), ("table.blockSchedule", "Blok çizelgesi tablosu")])

# A file or an address attached to objects, a map's located photos too (docs/adr/0802).
ATTACHMENTS = FAM("attachments", "Dosya ekle", "small", [("attachment.add", "Dosya ekle"),
    ("attachment.addLink", "Adres ekle"), ("file.import.photos", "Konumlu fotoğraflar", MAP)])

def insert_tab():
    return T("insert", "Ekle", [
        # Sembol yerleştir (docs/adr/9377): the library's point symbols at a size and a turn of their own.
        P("Blok ve sembol", "blockInsert", [BLOCK_INSERT, S("tool.symbolPlace"), BLOCK_MAKE, S("block.library"),
            S("symbols.library"), S("block.panel"), S("block.edit")],
          overflow=[H("Öznitelikler"), "block.attributes", "block.sync", H("Bilgi"), "block.card", "block.schedule",
            H("Dosya"), "block.writeFile", "block.export", H("Temizlik"), "block.freeze", "block.purge"]),
        # A picture and a point cloud are attached as a drawing is (a building's scan, docs/adr/0802); a file or an
        # address attached to objects with them (G30-44: Ekler was a group of two in a building).
        P("Dış başvuru ve ekler", "xrefAttach", [L("xref.attach"), S("tool.imageInsert"), S("pointcloud.add"),
            S("xref.manager"), S("tool.xclip"), S("tool.imageClip"), ATTACHMENTS],
          overflow=[W("layer.info", MAP)]),
        # Rasters, basemaps, map services and a database's tables are a map's, as in CBS (docs/adr/0802). STAC's
        # satellite scenes are CBS's analysis.
        # Kaynağa bağla (a bound layer, docs/adr/0503) is a map's delivery; a CBS project adds a table as a data layer
        # (docs/adr/9196 §2). The basemaps, the services and the rasters one group.
        P("Harita ve raster", "basemap", [BASEMAPS, L("raster.add"), SERVICES, S("source.postgis"), S("source.link"),
            S("raster.georef"), S("raster.mosaic"), S("raster.gpkgRead")], works=MAP_ROAD),
        # Tablo (usage review G30-48): an inserted object, Açıklama is full.
        P("Tablo", "table", [TABLE_INSERT, S("table.edit"), S("table.update"), S("style.tableStyles")],
          overflow=["table.link", "table.export"]),
        # The templates' own list last: in a narrow window it folds first.
        P("Şablonlar", "templates", [B("templates")], launcher=toCmd("template.panel", "Şablonlar paneli")),
    ])

# The checks in one list, each saying what it checks (usage review G30-47, docs/adr/9390).
def audits(size):
    return M("Denetimler", [
        ("Çizim", ["tool.audit", "cad.inspect", "file.exchangeCheck"]),
        ("Ölçüler", ["cogo.check"], MAP_ROAD),
        ("Standart", ["standards.check", "standards.apply"], ARCHITECTURE),
        ("Mimari", ["arch.audit", "arch.tagsCheck", "arch.wallJoinCheck"], ARCHITECTURE)], size=size)

def manage_tab():
    return T("manage", "Yönet", [
        # A layer's look and what its change reaches (Etkisi) together.
        P("Stiller", "styles", [L("style.manager"), L("style.legend"), S("style.layerStyle"), S("lineTypes.manage"),
            S("hatchPatterns.manage")],
          overflow=["style.svgEditor", "style.assign", "style.clearSymbol", "layer.impact"]),
        P("Denetim ve temizlik", "cleanup", [audits("large"), L("tool.cleanup"), L("layer.purge")]),
        # A layer's typed fields, attribute table, statistics, forms and sources are a map's data (docs/adr/0802); a
        # building's data is its objects' own. Charts are CBS's (Veri › Tablo).
        P("Veri", "featureTable", [L("data.featureTable", MAP), L("data.compare"), L("data.search"),
            S("layer.fields", MAP), S("data.statistics", MAP), S("data.sources", MAP)],
          overflow=[H("Formlar"), W("data.forms", MAP), W("data.formOpen", MAP), W("data.formEdit", MAP),
            W("data.relations", MAP), W("data.joinViews", MAP), W("data.formAudit", MAP), H("Görünüm"), "data.unmark"]),
        # Eklentiler (usage review G30-44, G30-48): the extension manager and Paket yükle beside Python; the
        # extensions' own tabs and buttons are added at run time from the user's registry, never written here
        # (docs/adr/8057 §3). İşlemler's toolbox is a map's Arazi tab's.
        P("Otomasyon ve eklentiler", "terminal", [L("python.console"), L("extensions.manage"),
            S("commandline.focus"), S("extensions.install"), S("view.keyTips")]),
        # Kısıt's seventeen kinds by what they hold: a shape's relation or a measure (G30-45).
        P("Kısıtlar", "constraint", [FAM("constraint", "Kısıt", "large", [("tool.constraint", "Kısıt")]
                + tool_methods("tool.constraint", {o: "Geometrik" for o in
                    ("ÇK", "Y", "D", "P", "DK", "T", "EM", "DO", "E", "S", "SB")}
                    | {o: "Ölçülü" for o in ("U", "YU", "DU", "A", "R", "C")})),
            S("constraint.show"), S("constraint.parameters"), S("constraint.relaxNext")]),
        P("GIS", "exportGis", [L("file.export.gis"), L("gis.derivation")], works=MAP),
    ])

# ── CAD ──────────────────────────────────────────────────────────────────
CAD = [
    file_tab(True),
    T("home", "Giriş", [
        # Six large tools (the owner's word of 24 November 2026: “alan ve yay çizme de büyük ikon olsun”; docs/adr/9300
        # §3), each its family's: the seldom drawn ways under their kind's button, not in a corner list (G30-44).
        P("Çizim", "line", [LINES, L("tool.polyline"), POINTS, CIRCLES, SP("arc", "large"), L("tool.polygon"),
            SP("rectangle"), S("tool.ellipse"), CURVES],
          overflow=[W("tool.boundary", ARCHITECTURE)], keep=True),
        # Every other change is the Değiştir tab's, which the corner opens (no list of its buttons again here).
        P("Değiştir", "move", [S("tool.move"), S("tool.rotate"), SP("trim"), S("tool.copy"), S("tool.mirror"),
            SP("corner"), S("tool.offset"), S("tool.scale"), S("tool.erase")],
          launcher=toTab("modify", "Tüm araçlar: Değiştir sekmesi"), keep=True),
        P("Açıklama", "text", [L("tool.text"), DIMENSION("lead"), S("tool.leader"), S("tool.hatch"), S("table.insert")],
          launcher=toTab("annotate", "Tüm araçlar: Açıklama sekmesi")),
        P("Katmanlar", "layers", [B("layers")], overflow=layer_corner(True),
          launcher=toCmd("style.layerStyle", "Katman stili…")),
        P("Özellikler", "styles", [B("properties")],
          launcher=toCmd("file.settings", "Proje ayarları…")),
    ]),
    # The architectural model (usage review G30-48, docs/adr/9390): right after Giriş, its drawing tools; the
    # documents and the deliveries are Belge ve teslim's.
    T("arch", "Mimari", [
        # M15 (docs/adr/8015): a plan's main tools large, each family one button with its ways under ▾.
        # Oda (docs/adr/8021) large beside Duvar ▾: the walls, the room and its tag in one step.
        P("Duvar", "wall", [{"key": "archWalls", "size": "large", "split": [
                {"command": "tool.wall", "title": "Duvar", "label": "Duvar"},
                {"command": "tool.wallRectangle", "title": "Duvar", "label": "Dikdörtgen duvar"},
                {"command": "tool.wallPartition", "title": "Duvar", "label": "Ölçülü bölme"},
                {"command": "tool.curtainWall", "title": "Duvar", "label": "Giydirme cephe"},
                {"command": "tool.wallFromLines", "title": "Duvar", "label": "Çizgiden duvar"},
                # Planı tanı (docs/adr/8048): an office's exploded plan read as walls and openings.
                {"command": "tool.planRecognize", "title": "Duvar", "label": "Planı tanı"},
            ]}, L("tool.room")]),
        # Boşluk, Niş and Baca (docs/adr/0719) share one small split.
        P("Yerleştir", "door", [L("tool.door"), L("tool.window"), OPENINGS,
            # Kolon ▾ and Kiriş ▾ hold their members, Dikme and Kayıt (docs/adr/8070 §8); Çatı ▾ its parts.
            # Kiriş ▾ holds the footings too (docs/adr/8172): pad and strip a beam's role, the raft a slab's.
            {"key": "archColumns", "size": "small", "split": [
                {"command": "tool.column", "title": "Kolon", "label": "Kolon"},
                {"command": "tool.post", "title": "Kolon", "label": "Dikme"},
            ]}, {"key": "archBeams", "size": "small", "split": [
                {"command": "tool.beam", "title": "Kiriş", "label": "Kiriş"},
                {"command": "tool.rail", "title": "Kiriş", "label": "Kayıt"},
                {"command": "tool.footingPad", "title": "Kiriş", "label": "Tekil temel"},
                {"command": "tool.footingStrip", "title": "Kiriş", "label": "Sürekli temel"},
                {"command": "tool.raft", "title": "Kiriş", "label": "Radye"},
            ]}, {"key": "archRoofs", "size": "small", "split": [
                {"command": "tool.roof", "title": "Çatı", "label": "Çatı"},
                {"command": "tool.roofChimney", "title": "Çatı", "label": "Çatı bacası"},
                {"command": "tool.roofWindow", "title": "Çatı", "label": "Çatı penceresi"},
                {"command": "tool.roofDownpipe", "title": "Çatı", "label": "İniş borusu"},
            ]},
            {"key": "archGrids", "size": "small", "split": [
                {"command": "tool.grid", "title": "Aks", "label": "Aks"},
                {"command": "tool.gridSystem", "title": "Aks", "label": "Aks ağı"},
            # Rampa under Merdiven ▾ (docs/adr/8044 §4): the ways up together, one family in the code too.
            ]}, {"key": "archStairs", "size": "small", "split": [
                {"command": "tool.stair", "title": "Merdiven", "label": "Merdiven"},
                {"command": "tool.stairCurved", "title": "Merdiven", "label": "Döner merdiven"},
                {"command": "tool.ramp", "title": "Merdiven", "label": "Rampa"},
                {"command": "tool.railing", "title": "Merdiven", "label": "Korkuluk"},
            ]}]),
        # Döşeme (docs/adr/0722) beside the rooms it covers. Renk planı (docs/adr/8176) with the rooms it fills. The
        # kitchen's cabinets (Mutfak) and a room's floor and ceiling finishes (G30-44: Mahal and Donatı one group).
        P("Mahal ve donatı", "space", [{"key": "archSpaces", "size": "large", "split": [
                {"command": "tool.space", "title": "Mahal", "label": "Mahal"},
                {"command": "tool.spaceDiscover", "title": "Mahal", "label": "Toplu mahal bul"},
                {"command": "tool.spaceSeparator", "title": "Mahal", "label": "Mahal ayırıcı"},
                {"command": "arch.colorPlan.usage", "title": "Mahal", "label": "Renk planı: Kullanım"},
                {"command": "arch.colorPlan.unit", "title": "Mahal", "label": "Renk planı: Bağımsız bölüm"},
                {"command": "tool.colorLegend", "title": "Mahal", "label": "Renk planı lejandı"},
            ]}, {"key": "archSlabs", "size": "small", "split": [
                {"command": "tool.slab", "title": "Döşeme", "label": "Döşeme"},
                {"command": "tool.covering", "title": "Döşeme", "label": "Kaplama"},
                {"command": "tool.slabEdgeBind", "title": "Döşeme", "label": "Kenar bağla"},
            ]}, FAM("archFinishes", "Döşeme ve tavan", "small", [("tool.spaceFloor", "Döşeme deseni"),
                ("tool.spaceCeiling", "Tavan ızgarası"), ("tool.ceilingDevice", "Tavan cihazı")]),
            S("tool.casework")]),
        # A model's edits by what they change (G30-44): each family one button, nothing in a corner list.
        P("Düzenle", "wallJoins", [
            FAM("archWallJoins", "Duvar birleşimi", "small", [("tool.wallJoins", "Duvar birleşimi"),
                ("tool.wallJoin", "Tek duvara çevir"), ("tool.wallExtend", "Duvarı uzat"), ("tool.wallTrim", "Duvarı buda")]),
            S("tool.wallShift"),
            FAM("archWallEdits", "Duvarı böl", "small", [("tool.wallSplit", "Duvarı böl"), ("tool.wallFlip", "Duvarı çevir"),
                ("tool.wallRestyle", "Stili değiştir")]),
            FAM("archOpeningEdits", "Açıklığı taşı", "small", [("tool.openingMove", "Açıklığı taşı"),
                ("tool.openingFlip", "Açıklığı çevir"), ("tool.openingArray", "Açıklık dağıt")]),
            FAM("archSpaceEdits", "Mahali böl", "small", [("tool.spaceSplit", "Mahali böl"),
                ("arch.spaceMerge", "Mahalleri birleştir"), ("tool.spaceRebound", "Yeniden sınırla"),
                ("tool.spaceSources", "Mahal kaynakları")]),
            FAM("archNumbers", "Numarala", "small", [("tool.gridNumber", "Aksları numarala"),
                ("tool.openingNumber", "Açıklıkları numarala"), ("tool.spaceNumber", "Mahalleri numarala")])]),
        # Kat ▾: the storey shown and how the others show (the status bar's Kat cell, docs/adr/8011); Mimari ayarları
        # beside it holds the storeys themselves. The model's types, materials, modules and options in the corner.
        P("Proje", "archSettings", [M("Kat", [("", ["view.levels.up", "view.levels.down"]),
                ("Kat görünümü", ["view.levels.all", "view.levels.active", "view.levels.below"])]),
            M("Tadilat", [("", ["arch.phase.all", "arch.phase.existing", "arch.phase.demolition", "arch.phase.proposed",
                                  "arch.phase.renovation"]),
                             # Mimarlar Odası's legend (docs/adr/8039 §5).
                             ("", ["tool.renovationLegend"])]),
            S("scene3d.view"), S("arch.settings"), S("arch.wallStyles"), S("arch.navigator")],
          overflow=[H("Program ve tipler"), "arch.program", "arch.openingTypes", "arch.elementTypes", "arch.materials",
                    H("Modüller ve seçenekler"), "arch.modules", "tool.modulePlace", "arch.options",
                    H("Görünüm"), "tool.viewCrop"]),
    ], works=ARCHITECTURE),
    # A building's documents, its permit and its deliveries (usage review G30-48, docs/adr/9390): the Mimari tab's
    # Belgele, and the Proje corner's 27 commands by their work.
    T("archDocs", "Belge ve teslim", [
        # Duvar ölçüleri and İç ölçü zinciri (docs/adr/0711) share one large split; Etiket ▾ holds Hepsini etiketle,
        # İşaret ▾ (docs/adr/0721) is a small split, Malzeme lejandı with the schedules.
        P("Belgele", "wallDimensions", [{"key": "archDimensions", "size": "large", "split": [
                # Planı ölçülendir first (docs/adr/8026): the whole plan in one command.
                {"command": "tool.planDimensions", "title": "Ölçü", "label": "Planı ölçülendir"},
                {"command": "tool.wallDimensions", "title": "Ölçü", "label": "Duvar ölçüleri"},
                {"command": "tool.interiorDimensions", "title": "Ölçü", "label": "İç ölçü zinciri"},
            ]}, {"key": "archTags", "size": "large", "split": [
                {"command": "tool.tag", "title": "Etiket", "label": "Etiket"},
                {"command": "tool.tagAll", "title": "Etiket", "label": "Hepsini etiketle"},
                # Doğrama kodları (docs/adr/8028): the openings' joinery codes and their tags, code over 90/210.
                {"command": "tool.openingCodes", "title": "Etiket", "label": "Doğrama kodları"},
                # Doğrama listesi (docs/adr/8038): the codes' list with the types' elevations.
                {"command": "tool.joineryList", "title": "Etiket", "label": "Doğrama listesi"},
            ]},
            # Metraj ▾ (docs/adr/8029): the quantities and the metrekare cetveli, the regulation's areas storey by
            # storey. Emsal ve TAKS tablosu (docs/adr/8030) beside them: the areas against the parcel's zoning.
            {"key": "archQuantities", "size": "small", "split": [
                {"command": "arch.quantities", "title": "Metraj", "label": "Metraj"},
                {"command": "tool.scheduleAreas", "title": "Metraj", "label": "Metrekare cetveli"},
                {"command": "arch.zoningTable", "title": "Metraj", "label": "Emsal ve TAKS tablosu"},
                # Kat irtifakı tablosu (docs/adr/8031): the deed's sharing table.
                {"command": "tool.scheduleLandShares", "title": "Metraj", "label": "Kat irtifakı tablosu"},
                # Otopark and Sığınak hesabı (docs/adr/8036): the regulations' needs against the drawing.
                {"command": "arch.parkingTable", "title": "Metraj", "label": "Otopark hesabı"},
                {"command": "arch.shelterTable", "title": "Metraj", "label": "Sığınak hesabı"},
            ]},
            {"key": "archSchedules", "size": "small", "split": [
                {"command": "tool.scheduleOpenings", "title": "Çizelge", "label": "Kapı ve pencere çizelgesi"},
                {"command": "tool.scheduleSpaces", "title": "Çizelge", "label": "Mahal çizelgesi"},
                # Mahal listesi (docs/adr/8038): PAİY 57(29)'s list, storey by storey.
                {"command": "tool.scheduleRoomList", "title": "Çizelge", "label": "Mahal listesi"},
                {"command": "tool.scheduleFixtures", "title": "Çizelge", "label": "Donatı çizelgesi"},
                {"command": "tool.scheduleUnits", "title": "Çizelge", "label": "Bölüm çizelgesi"},
                {"command": "tool.materialLegend", "title": "Çizelge", "label": "Malzeme lejandı"},
            ]}, {"key": "archMarks", "size": "small", "split": [
                {"command": "tool.viewSection", "title": "İşaret", "label": "Kesit"},
                # Kesit çıkar (docs/adr/8042) right under the mark it is drawn from: the section itself, not a mark.
                {"command": "tool.sectionDraw", "title": "İşaret", "label": "Kesit çıkar"},
                {"command": "tool.viewElevation", "title": "İşaret", "label": "Görünüş"},
                # Görünüş çıkar (docs/adr/8043) under the elevation mark, as Kesit çıkar under the section mark.
                {"command": "tool.facadeDraw", "title": "İşaret", "label": "Görünüş çıkar"},
                {"command": "tool.viewDetail", "title": "İşaret", "label": "Detay"},
                {"command": "tool.northArrow", "title": "İşaret", "label": "Kuzey oku"},
            ]}],
          # Oda iç görünüşü (docs/adr/0799) beside Başvurular, not in İşaret ▾: a derived drawing is not a mark.
          # Revizyon işaretle and Revizyon listesi (docs/adr/0721): a revision comes once a set is issued.
          overflow=[H("Görünüşler"), "tool.roomElevation", "arch.viewRefs", H("Revizyon"), "tool.revisionMark",
                    "arch.revisionList"]),
        # The permit set and the digital submission (docs/adr/8037, 8047 §10, 8062, B16–B20).
        P("Ruhsat ve teslim", "archPermit", [L("arch.permitSet"), L("arch.deliveries"), S("arch.qualityForm"),
            S("arch.reviewPackage"), S("arch.digitalRules")],
          overflow=["arch.template", "arch.sheetSet"]),
        # The building model's exchange: the viewer (docs/adr/8073), the underlays, the revisions and BCF.
        P("BIM ve IFC", "ifcView", [L("ifc.view"), S("arch.underlays"), S("arch.ifcCompare"), S("arch.bcfIssues")]),
        # Parsel ve bahçe mesafeleri (docs/adr/8032), Kütle (8178), Arazi zemini and Zemin kotu (8174), Gölge (8177).
        P("Vaziyet", "siteParcel", [L("tool.siteParcel"), L("tool.mass"), S("tool.siteGround"), S("tool.groundLevel"),
            S("tool.sunShadow")]),
        # The checks of a building and its fire rules' walks (docs/adr/8035 §2), together.
        P("Denetim ve güvenlik", "escapeRoutes", [audits("large"), L("tool.escapeRoutes"), L("tool.walkRoute")]),
    ], works=ARCHITECTURE),
    # KentOS Yol's terrain (plan/road.md §25.1 Y1.2): its processing toolbox and the terrain's queries; the surface
    # (Y2), its TIN, contours and slopes, comes with its own commands. İşlemler's tools stay in the contextual tabs.
    T("terrain", "Arazi", [
        # The terrain surfaces (plan/road.md Y2.4): their window and a new one.
        P("Yüzey", "terrainSurface", [L("terrain.surfaces"), L("terrain.new"), L("terrain.cloud"),
            L("terrain.sheetContours")]),
        # The surface's analysis, difference and survey quality (plan/road.md Y18, docs/adr/0916), and the graded
        # pads (Y14, docs/adr/0927) in one group (G30-44).
        P("Analiz ve tesviye", "terrainAnalysis", [L("terrain.analysis"), L("terrain.stockpile"),
            L("platform.editor")]),
        # The surface's drainage (plan/road.md Y16, docs/adr/0929): the Drenaj window.
        P("Drenaj", "drainageEditor", [L("drainage.editor"), L("pipes.check")]),
        P("İşlemler", "processing", [L("processing.toolbox"), L("processing.newModel"), L("processing.history")]),
        # Kot noktası ekle and the read-only Kot oku side by side (docs/adr/9335); a mesh's query.
        P("Arazi", "contours", [L("tool.spot"), L("tool.readElevation"), L("mesh.query")], works=ROAD),
        P("Nokta bulutu", "pointCloudAdd", [S("pointcloud.region"), S("pointcloud.overlap"), S("pointcloud.register"),
            S("pointcloud.network"), S("pointcloud.place"), S("pointcloud.profile")], works=ROAD),
    ], works=MAP_ROAD),
    # KentOS Yol's horizontal alignments (plan/road.md Y3, docs/adr/0901): the Güzergâh window and a new alignment; the
    # preliminary route (Y12.1, docs/adr/0910 §1) among them (G30-44).
    T("alignment", "Güzergâh", [
        P("Güzergâh", "alignmentEditor", [L("alignment.editor"), L("alignment.new"), L("alignment.fromLine"),
            L("landxml.importAlignments"), L("alignment.check"), L("route.finder")]),
        # The junctions (plan/road.md Y12.2, docs/adr/0910 §2) and a design vehicle's swept path (Y17, docs/adr/0915).
        P("Kavşak", "junctionEditor", [L("junction.editor"), L("swept.editor")]),
        # The vertical alignments (plan/road.md Y4, docs/adr/0902): the Boykesit window and a new profile.
        P("Boykesit", "profileEditor", [L("profile.editor"), L("profile.new"), L("profile.fromLine"), L("profile.sight"), L("profile.propose")]),
        # The cross sections (plan/road.md Y5, docs/adr/0903): the Enkesit window, a new set and a new template.
        P("Enkesit", "sectionEditor", [L("section.editor"), L("section.new"), L("section.template")]),
        # The superelevation (plan/road.md Y6, docs/adr/0904): the Dever window and a new schedule.
        P("Dever", "superelevationEditor", [L("superelevation.editor"), L("superelevation.new")]),
    ], works=ROAD),
    # KentOS Yol's corridors (plan/road.md Y7, docs/adr/0905): the Koridor window, a new corridor and the slope plan;
    # the earthwork volumes on it.
    T("corridor", "Koridor", [
        P("Koridor", "corridorEditor", [L("corridor.editor"), L("corridor.new"), L("corridor.slopePlan"), L("corridor.water")]),
        # The earthwork volumes (plan/road.md Y8, docs/adr/0906) and the pay item quantities (Y11.4, docs/adr/0909
        # §4): what the road moves and costs (G30-44).
        P("Kübaj ve metraj", "volumeEditor", [L("volume.editor"), L("volume.new"), L("volume.export"),
            L("payItems.editor")]),
        # The mass haul diagrams (plan/road.md Y9, docs/adr/0907): the Brükner window and a new diagram.
        P("Brükner", "haulEditor", [L("haul.editor"), L("haul.new"), L("haul.plan")]),
        # The stakeout table (plan/road.md Y10, docs/adr/0908).
        P("Aplikasyon", "stakeoutTable", [L("stakeout.table"), L("landxml.export"), L("landxml.machine"), L("ifc.export")]),
        # The plan–profile sheets (plan/road.md Y10.5, docs/adr/0908 §10) and the split plan, profile and section views
        # at one km (Y13.4, docs/adr/0911 §5).
        P("Pafta ve görünüş", "roadSheets", [L("road.sheets"), L("road.views")]),
        # The road's structures: guardrails and culverts (plan/road.md Y11, docs/adr/0909).
        P("Yapılar", "guardrailEditor", [L("guardrail.editor"), L("culvert.editor"), L("retainingWall.editor")]),
        # The 3D scene (plan/road.md Y12.3, docs/adr/0910 §3): the terrain and the corridors to glTF.
        P("3B", "scene3dView", [L("scene3d.view"), L("gltf.export")]),
    ], works=ROAD),
    T("plan", "Plan", [
        # The plan drawn from its roads (docs/adr/9255): a road is its axis and width, the blocks, the junctions and the
        # corners follow; an object drawn before is given its part (the boundary, a road, a dividing line, an area).
        # The blocks are then painted with their uses and building conditions (§12), a click or a stroke each.
        # Yol düzenle gives a drawn road another width, the blocks following (§22); Paralel yol draws one a block's
        # depth from a road (§23): one button, the road's changes.
        # Ada defines a block by a click inside the lines that close it (§29): beside Yol, large.
        P("İmar planı çiz", "planRoadAxis", [L("tool.planRoadAxis"), L("tool.planBlock"), L("tool.planRoadGrid"),
            FAM("planRoadChanges", "Yol düzenle", "large",
                [("tool.planRoadEdit", "Yol düzenle"), ("tool.planRoadParallel", "Paralel yol")]),
            L("tool.planPart"), L("tool.planUse"), L("tool.planConditions"), FAM("planParcelWork", "Parsel", "large",
                [("tool.planParcels", "Parsellere böl"), ("tool.planSetbacks", "Yapı yaklaşma sınırı")])]),
        # Plan yolu draws a road as its areas (docs/adr/0198): for drawings that keep their roads so. Yol alanları draws a
        # zoning plan's sidewalks and medians from its roads (docs/adr/9255 §47); Refüj kapat, for Plan yolu's, waits in
        # Diğer so the tab fits 1100 px.
        P("Yol alanı", "planRoad", [S("tool.planRoad"), S("tool.roadJunctions"), S("map.planRoadAreas")],
          overflow=["tool.medianClose", "tool.centerline"]),
        # Parsel alan çizelgesi beside Parsel alan denetimi: a parcel's corners, Y, X, edges and area as a table (ADR 9306).
        P("Ada ve parsel", "parcel", [L("tool.parcel"), S("tool.boundary"), S("tool.adjoin"), S("tool.polygonize")],
          overflow=["parcels.check", "map.parcelReport"]),
        # Dağıtım taslağı (a land readjustment's draft) with the plan it carries out.
        # İmar planı lejandı beside the check: the plan's uses under their groups (docs/adr/9255 §21).
        P("İmar planı", "zoningCheck", [L("zoning.check"), L("map.planAnalysis"), L("tool.planLegend"), S("tool.zoningSign"), S("zoning.bindSymbols"),
            FAM("scenarios", "Senaryo oluştur", "small",
                [("scenario.create", "Senaryo oluştur"), ("scenario.impact", "Senaryo ölçüleri")])],
          overflow=["readjustment.distribute"]),
        # The area operations are a selected area's own tab (Alan) in a drawing: the plan's blocks come from its roads
        # (docs/adr/9255), Plan keeps the plan's work.
        # A parcel's edge lengths and its sheet of corner numbers, edges and area are a map's writing (docs/adr/0802).
        P("Plan yazıları", "coordinateLabel", [S("tool.coordinateLabel"), S("tool.coordinateVertices"),
            S("tool.stationLabels"), S("map.edgeLengths"), S("tool.spot"), S("tool.vertexPoints")],
          overflow=["tool.readElevation", "processing.model.builtin.parcelSheet"]),
        P("Topoloji", "topologyCheck", [L("topology.check"), S("topology.rules"), S("draft.topology"),
            S("tool.topology")], overflow=["topology.cleanReport"]),
    ], works=MAP),
    survey_tab(True),
    insert_tab(),
    T("annotate", "Açıklama", [
        P("Yazı", "text", [L("tool.text"), L("tool.mtext"), SP("textAlong"), S("text.findReplace"), S("style.textStyles")],
          # Labels are a CBS's (docs/adr/9316): a CAD drawing has none to turn into texts.
          overflow=[H("Ekle"), "tool.placeTextFile", H("Alanlar"), "text.fieldInsert", "text.fieldsUpdate",
            H("Düzenle"), "text.number", "text.combine", "text.split", H("Denetim"), "text.check", "text.fonts"]),
        # Kot, Merkez and Eksen are kinds of dimension (G30-44): under Ölçülendirme ▾ with its kinds.
        P("Ölçü", "dimension", [FAM("dimension", "Ölçülendirme", "large", [("dimension", {"Semt": MAP}),
                ("tool.dimElevation", "Kot", (), "İşaretler"),
                ("tool.centerMark", "Merkez işareti", (), "İşaretler"), ("tool.dimCenterLine", "Eksen çizgisi", (), "İşaretler")]),
            S("tool.dimContinue"), S("tool.dimBaseline"), S("style.dimensionStyles")],
          overflow=["tool.dimensionReassociate", "dimension.space", "dimension.break", "dimension.unbreak"]),
        P("Kılavuz", "leader", [L("tool.leader"),
            FAM("leaderArms", "Kol ekle", "small", [("leader.addArm", "Kol ekle"), ("leader.removeArm", "Kol sil"),
                ("leader.bindTip", "Ucu bağla")]),
            FAM("leaderArrange", "Kılavuzları hizala", "small", [("leader.align", "Kılavuzları hizala"),
                ("leader.collect", "Kılavuzları topla")]),
            S("leader.styles")],
          overflow=["leader.blocks"]),
        P("Tarama", "hatch", [L("tool.hatch"), S("tool.hatchSelected"), S("tool.hatchEdit"), S("hatchPatterns.manage")]),
        # A map sheet's north arrow (docs/adr/0802): KentOS Mimari has it in Belge ve teslim › İşaret.
        P("İşaretleme", "revcloud", [L("tool.northArrow", MAP_ROAD), S("tool.revcloud"), S("tool.wipeout"),
            S("review.notes")]),
        P("Ölçek", "annotationMake", [S("annotation.make"), S("tool.annotativePlace"), S("annotation.unmake")],
          overflow=["annotation.reset"]),
    ]),
    T("modify", "Değiştir", [
        P("Pano", "paste", [FAM("paste", "Yapıştır", "large", [("edit.paste", "Yapıştır"),
                ("edit.pasteOriginal", "Yerine yapıştır"), ("edit.pasteBlock", "Blok olarak yapıştır")]),
            S("edit.cut"), S("edit.copy"), S("tool.copyBase")], steady=True),
        P("Seçim", "select", [SP("select"),
            FAM("selection", "Tümünü seç", "small", [("edit.selectAll", "Tümünü seç"),
                ("edit.invertSelection", "Seçimi ters çevir"), ("edit.deselect", "Seçimi kaldır"),
                ("edit.previousSelection", "Önceki seçim"), ("edit.cycleSelection", "Sıradakini seç")]),
            select_filter(True)],
          overflow=["edit.browseScene", "edit.autoSelect"]),
        P("Dönüştür", "move", [L("tool.move"), L("tool.copy"), L("tool.rotate"), SP("array", "large"), S("tool.scale"),
            S("tool.mirror"), S("tool.stretch"), S("tool.align"), S("tool.alignDistribute"), S("tool.arrayEdit")]),
        P("Kenar", "offset", [L("tool.offset"), SP("trim", "large"),
            FAM("extend", "Uzat", "large", ["extend", ("tool.lengthen", "Uzat-kısalt")]),
            S("tool.break"), SP("split"), S("tool.reshape")],
          overflow=["tool.edgeShift", "tool.continue"]),
        P("Köşe", "fillet", [SP("corner", "large"), S("tool.vertex"), S("tool.curveEdit"), S("tool.simplify")]),
        P("Nesne", "join", [S("tool.join"), S("tool.explode"), S("tool.reverse"), S("tool.readable"),
            S("tool.matchProperties"), S("cad.flatten")]),
        P("Kot ve sıra", "setElevation", [SP("setElevation"),
            FAM("toFront", "Öne getir", "small", [("edit.bringToFront", "Öne getir"),
                ("tool.drawOrderAbove", "Üstüne"), ("edit.textsToFront", "Yazılar öne")]),
            FAM("toBack", "Arkaya gönder", "small", [("edit.sendToBack", "Arkaya gönder"),
                ("tool.drawOrderUnder", "Altına"), ("edit.hatchesToBack", "Taramalar arkaya")])]),
    ]),
    view_tab(True),
    manage_tab(),
    output_tab(True),
]

# ── CBS ──────────────────────────────────────────────────────────────────
# A CBS layer's drawing tools by kind (docs/adr/9300 §3): its point, line, polyline and area large.
GIS_POINTS = FAM("points", "Nokta", "large", [("tool.point", "Nokta"), ("tool.vertexPoints", "Köşelere nokta"),
    ("tool.divide", "Böl"), "pointsBetween", "intersectPoint", ("tool.fourthCorner", "Dördüncü köşe")])
GIS_LINES = FAM("lines", "Çizgi", "large", [("tool.line", "Çizgi"), ("tool.centerline", "Orta hat")])
GIS_AREAS = FAM("areas", "Kapalı alan", "large", [("tool.polygon", "Kapalı alan"), ("tool.adjoin", "Bitişik alan"),
    ("tool.boundary", "İçine tıklayarak alan")])
GIS_CIRCLES = FAM("circle", "Daire", "small", ["circle", ("tool.sector", "Daire dilimi"),
    ("tool.rangeRings", "Menzil halkaları")])
GIS = [
    file_tab(False),
    T("map", "Harita", [
        # Katmana sığdır in sight (docs/adr/9343): scattered data framed by its layer. The zooms one family.
        P("Gezinme", "zoomExtents", [L("view.zoomExtents"), S("tool.pan"),
            FAM("zooms", "Pencere yakınlaştır", "small", [("tool.zoomWindow", "Pencere yakınlaştır"),
                ("view.zoomIn", "Yakınlaştır"), ("view.zoomOut", "Uzaklaştır")]),
            S("view.zoomSelection"), S("view.zoomLayer"), S("view.previous"), S("view.next")],
          overflow=["view.extentCheck"]),
        P("Katman ekle", "layerAdd", [ADD_DATA, BASEMAPS, SERVICES, S("source.postgis"), S("raster.stac")],
          overflow=["raster.mosaic"]),
        P("Seçim", "select", [SP("select", "large"), S("processing.run.selection.byExpression"),
            S("processing.run.selection.byLocation"), select_filter(False),
            FAM("selection", "Tümünü seç", "small", [("edit.selectAll", "Tümünü seç"),
                ("edit.invertSelection", "Seçimi ters çevir"), ("edit.deselect", "Seçimi kaldır"),
                ("edit.previousSelection", "Önceki seçim")]),
            S("edit.autoSelect"), S("edit.cycleSelection")],
          overflow=["edit.browseScene"]),
        # The measures are Ölçme's (Hızlı ölçüm); Mesafe ölç stays at hand beside Bilgi.
        P("Sorgu", "identify", [L("tool.identify"), S("tool.measure"), S("address.search"), S("tool.stationOffset")],
          overflow=["data.unmark"]),
        # Nokta etiketleri labels every point with its name, Nokta kodları adds its code (docs/adr/9316).
        P("Etiket", "layerLabels", [L("layer.labels"), S("tool.labelMove"), S("tool.labelPin"), S("tool.labelHide"),
            S("view.pointLabels"), S("view.pointCodes"), S("tool.labelRotate")],
          overflow=["view.pinnedLabels", "view.unplacedLabels", "tool.labelsToText"]),
        P("Koordinat sistemi", "crs", [S("crs.set"), S("crs.transform"), S("view.mapCrs")],
          launcher=toCmd("crs.set", "Proje ayarları: koordinat sistemi")),
    ]),
    # Parsel oluştur and Plan yolu are KentOS Harita's drafting (docs/adr/0802): a CBS parcel is a Kapalı alan with
    # its layer's form. A layer's four kinds of object are drawn with four large tools (docs/adr/9300 §3).
    T("edit", "Düzenle", [
        # A data layer's edit session (docs/adr/9301): the active layer's opened and closed, every edited layer's changes
        # saved, let go or looked at. Kept: in a narrow window Oluştur's tools go small and named before the session's
        # button folds, since nothing is drawn on a closed layer.
        P("Düzenleme", "edit", [L("layer.edit"), S("layer.editSave"), S("layer.editRollback"), S("layer.editReview")],
          keep=True),
        P("Oluştur", "line", [GIS_POINTS, GIS_LINES, L("tool.polyline"), GIS_AREAS, GIS_CIRCLES, SP("rectangle"),
            SP("arc"), S("tool.ellipse"), S("tool.spline"), S("tool.text")], keep=True),
        P("Şablonlar", "templates", [B("templates")], launcher=toCmd("template.panel", "Şablonlar paneli")),
        # Katmanlar last (the owner's word of 24 November 2026: “katmanları en sağa taşı”).
        P("Katmanlar", "layers", [B("layers")], overflow=layer_corner(False),
          launcher=toCmd("style.layerStyle", "Katman stili…")),
    ]),
    # A CBS layer's changes, as a drawing's Değiştir (usage review G30-48: Düzenle held 84 commands). Kısıt is CAD's
    # (docs/adr/0802): CBS shows neither the marks nor Parametreler.
    T("modify", "Değiştir", [
        P("Pano", "paste", [L("edit.paste"), S("edit.cut"), S("edit.copy"), S("edit.pasteOriginal")], steady=True),
        P("Dönüştür", "move", [L("tool.move"), L("tool.copy"), L("tool.rotate"), L("tool.scale"), S("tool.mirror"),
            S("tool.stretch"), FAM("align", "Hizala", "small", [("tool.align", "Hizala"),
                ("tool.alignDistribute", "Hizala ve dağıt")])]),
        P("Kenar", "offset", [L("tool.offset"), SP("trim", "large"), SP("extend", "large"), S("tool.break"),
            S("tool.lengthen"), S("tool.continue"), S("tool.edgeShift"), S("tool.reshape"), S("tool.join")]),
        P("Köşe ve nesne", "fillet", [L("tool.erase"), S("tool.vertex"), S("tool.curveEdit"), S("tool.simplify"),
            S("tool.explode"), S("tool.reverse"), S("tool.matchProperties")]),
        P("Kot ve sıra", "setElevation", [SP("setElevation"), S("edit.bringToFront"), S("edit.sendToBack")]),
        P("Alan işlemleri", "areaUnion", [S("tool.areaUnion"), S("tool.areaSplit"), S("tool.areaSubtract"),
            S("tool.areaIntersect"), S("tool.polygonize"), S("tool.partsJoin"), S("tool.partsSplit"),
            FAM("holes", "Delik ekle", "small", [("tool.holeAdd", "Delik ekle"), ("tool.holeRemove", "Deliği sil"),
                ("tool.holeFill", "Deliği doldur")]),
            FAM("areaConvert", "Alana çevir", "small", [("tool.toArea", "Alana çevir"),
                ("tool.toPolyline", "Çizgiye çevir")])]),
    ]),
    T("data", "Veri", [
        P("Katman", "layerAdd", [NEW_LAYER, S("layer.newGroup"), S("layer.fields"), S("style.layerStyle"),
            FAM("layerFilter", "Katman süzgeci", "small", [("layer.filter", "Katman süzgeci"),
                ("layer.filterFromSelection", "Seçimden süzgeç"), ("layer.filterClear", "Süzgeci kaldır")]),
            FAM("layerCrs", "Sistemi tanımla", "small", [("layer.crs", "Sistemi tanımla"),
                ("layer.reproject", "Dönüştür")])],
          overflow=["layer.showAll", "layer.dataset", H("Stil dosyası"), "file.import.maplibre", "file.export.maplibre"]),
        P("Tablo", "featureTable", [L("data.featureTable"), S("data.statistics"),
            FAM("charts", "Grafik", "small", [("data.chart", "Grafik"), ("chart.bar", "Çubuk grafik"),
                ("chart.pie", "Pasta grafik"), ("chart.histogram", "Histogram"), ("chart.box", "Kutu grafiği"),
                ("chart.scatter", "Saçılım grafiği"), ("chart.line", "Çizgi grafik")]),
            S("data.search")]),
        P("Form", "forms", [L("data.forms"), S("data.formOpen"), S("data.formEdit"), S("data.relations")],
          overflow=["data.joinViews", "data.formAudit", "data.duplicate"]),
        # A table's design: its value lists, subtypes, combinations, rules, indexes and conditional looks.
        P("Veri yapısı", "dataDomains", [S("data.domains"), S("data.subtypes"), S("data.contingents"),
            S("data.layerRules"), S("data.layerIndexes"), S("data.tableStyles")]),
        P("Ekler", "attachment", [S("attachment.add"), S("attachment.addLink"), S("layer.info")]),
    ]),
    T("analysis", "Analiz", [
        P("İşlemler", "processing", [L("processing.toolbox"), L("processing.newModel"), L("processing.history")]),
        P("Ağ analizi", "networks", [L("network.manage"), S("tool.netRoute"), S("tool.netServiceArea"),
            S("tool.netTrace")], overflow=["pipes.check", "network.subnetworks", "linearRef.eventLinks"]),
        # A point cloud's own tools are its contextual tab's (ctx.pointcloud).
        P("Arazi", "contours", [S("tool.spot"), S("tool.readElevation"), S("mesh.query")]),
        P("Zaman", "timeSlider", [S("time.slider"), S("time.layer"), S("time.compare"), S("time.sensors"),
            S("tool.timeVersion"), S("tool.timeEnd")]),
        P("Senaryo", "scenarioCreate", [L("scenario.create"), S("scenario.compare"), S("scenario.impact"),
            S("data.compare")], overflow=["scenario.show", "scenario.base", "scenario.apply"]),
        P("Adres", "addressSearch", [L("address.reverse"), L("address.data")],
          overflow=["address.compare", "address.providers"]),
    ]),
    survey_tab(False),
    view_tab(False),
    # A CBS project's management (usage review G30-48): its bound sources, topology, data checks, styles and
    # automation, as a drawing's Yönet.
    T("manage", "Yönet", [
        # A CBS project's data is its tables (docs/adr/9196 §2): a table is added as a data layer, never bound; the
        # bound layer's own commands stay for a bound layer a project already has.
        P("Kaynak", "sourceLinked", [L("data.sources"),
            FAM("sourceWrite", "Kaynağa yaz", "small", [("source.write", "Kaynağa yaz"),
                ("source.writeTogether", "Kaynağa birlikte yaz")]),
            S("source.read"), S("source.status")],
          overflow=["source.reconcile", "source.relink", "source.unlink", "raster.gpkgWrite"]),
        P("Topoloji", "topologyCheck", [L("topology.check"), S("draft.topology"), S("topology.rules"),
            M("Çakışma", [("", ["draft.overlap.allow", "draft.overlap.layer", "draft.overlap.layers"])])],
          overflow=["draft.topologyPoints", "tool.topology", "topology.cleanReport"]),
        # The data standard and the plan's and parcels' checks (docs/adr/9348); a land readjustment's draft beside.
        P("Denetim", "standardsCheck", [L("profile.window"), S("map.catalogReport"), S("zoning.check"),
            S("parcels.check")], overflow=["readjustment.distribute"]),
        # A project's hatch patterns serve CAD's hatch objects (docs/adr/0802); CBS fills areas by a layer's symbol.
        P("Stil", "styles", [L("style.manager"), S("lineTypes.manage"), S("layer.impact"), S("style.svgEditor")],
          overflow=["style.assign", "style.clearSymbol"]),
        P("Otomasyon ve eklentiler", "terminal", [L("python.console"), L("extensions.manage"),
            S("commandline.focus"), S("extensions.install"), S("view.keyTips")]),
    ]),
    output_tab(False),
]

# ── Contextual tabs: the selection's family (docs/adr/0622 §4) ──────────
def pr(i): return "processing.run." + i
SEL = P("Seçim", "select", [S("view.zoomSelection"), S("edit.deselect"), S("edit.invertSelection")],
    overflow=["tool.selectSimilar", "edit.previousSelection", "file.saveSelection"])

# A selection's edits: Taşı large, six small (usage review G30-44: full columns), the six by the objects' kind;
# `overflow` the group's seldom used ones.
EDITS = ["tool.copy", "tool.rotate", "tool.scale", "tool.mirror", "tool.erase", "tool.matchProperties"]
def edit_panel(smalls=EDITS, overflow=()):
    return P("Düzenle", "move", [L("tool.move")] + [S(i) for i in smalls], overflow=overflow)
# A kind in a plane takes Kot ver at its plane (docs/adr/9407 decision 20): seldom, in its tab's Düzenle corner.
PLANE_EDITS = edit_panel(overflow=["tool.setElevation"])

# Harita işi: a map's work taken from its source and released (a CAD map's selection).
MAP_WORK = P("Harita işi", "workSource", [L("map.workSource"), L("map.workRelease")], works=MAP, modes=IN_CAD)
# A selection's tools by its objects' role in the project (MAP-01, docs/adr/2480): a zoning plan's areas, a surface's
# points and lines, a network's points and lines.
def zoning(): return P("İmar", "zoningCheck", [L("zoning.check"), L("scenario.impact")], works=MAP, modes=IN_CAD,
    roles=["zoning"])
def surface(): return P("Yüzey", "terrainSurface", [L("terrain.surfaces"), L("terrain.sheetContours"),
    L("terrain.analysis")], works=MAP_ROAD, modes=IN_CAD, roles=["surface"])
# A network's pipes checked, and the surface's drainage they carry (docs/adr/0929).
def utility(): return P("Altyapı", "pipesCheck", [L("pipes.check"), L("drainage.editor")], works=MAP_ROAD,
    modes=IN_CAD, roles=["network"])
# A project type and its values for columns, beams, slabs, roofs, railings and stairs (B21, docs/adr/8106).
def element_types(): return P("Tip", "elementTypes", [L("arch.elementTypes"), L("arch.elementTypeFrom"),
    L("arch.elementSameType")])
# A selection's height: given, raised, taken away; a map's and a road's line graded too (CAD drafting).
ELEVATION = FAM("elevation", "Kot ver", "small", ["setElevation",
    {"command": "tool.grade", "label": "Eğimle kot", "works": MAP_ROAD, "modes": IN_CAD}])
CONTEXTUAL = [
    {"id": "selection", "label": "Seçim", "kinds": ["*"], "panels": [
        P("Seçim", "select", [B("selection")]),
        P("Dönüştür", "move", [L("tool.move"), L("tool.copy"), L("tool.rotate"), L("tool.scale"), S("tool.mirror"),
            S("tool.stretch"), FAM("align", "Hizala", "small", [("tool.align", "Hizala"),
                ("tool.alignDistribute", "Hizala ve dağıt")])]),
        P("Nesne", "join", [S("tool.erase"), S("tool.explode"), S("tool.join"), S("tool.matchProperties"),
            S("tool.copyToLayer"), S("tool.setElevation")]),
        P("Sembol ve sıra", "symbolAssign", [L("style.assign"), S("style.clearSymbol"), S("edit.bringToFront"),
            S("edit.sendToBack")]),
        # A layer's filter is a map's (docs/adr/0802).
        P("Seçilenler", "select", [L("tool.selectSimilar"), L("file.saveSelection"),
            L("layer.filterFromSelection", MAP)]),
        zoning(),
        MAP_WORK,
    ]},
    {"id": "ctx.point", "label": "Nokta", "kinds": ["point"], "panels": [
        SEL,
        edit_panel(),
        # Koordinat yaz and Cihaza gönder are KentOS Harita's drafting and survey (docs/adr/0802), not a CBS selection's;
        # a CAD map's processing tools of points, one list (a CBS point's analysis is İşlemler's).
        P("Nokta", "point", [L("point.editor"),
            M("Üret", [("", [pr("generate.delaunay"), pr("generate.bounding"), pr("convert.pointsToPath")]),
                ("İnterpolasyon", [pr("interpolation.idw"), pr("interpolation.tin")]),
                ("Öznitelik", [pr("attributes.fromEnclosing")])], size='large', modes=IN_CAD),
            S("tool.copyToLayer"), ELEVATION,
            FAM("pointOut", "Koordinat yaz", "small", [
                {"command": "tool.coordinateLabel", "label": "Koordinat yaz", "modes": IN_CAD},
                {"command": "field.send", "label": "Cihaza gönder", "modes": IN_CAD},
                {"command": "crs.points", "title": "Nokta listesi", "label": "Nokta listesi"}])]),
        # Kernel density, spatial statistics, the proximity tools, Voronoi, the concave hull and the geostatistical
        # surfaces (Kriging, Spline, Doğal komşu) are CBS analysis (docs/adr/0802); a map keeps Delaunay, the bounding
        # geometry, TIN and IDW for its terrain (Nokta › Üret above).
        P("İşlemler", "processing", [
            M("Üret", [("", [pr("generate.delaunay"), pr("generate.voronoi"), pr("generate.bounding"),
                pr("generate.concaveHull"), pr("convert.pointsToPath")])], size='large'),
            M("İnterpolasyon", [("", [pr("interpolation.idw"), pr("interpolation.naturalNeighbor"),
                pr("interpolation.spline"), pr("interpolation.kriging"), pr("interpolation.tin"),
                pr("density.kernel")])], size='large'),
            M("İstatistik", [("Merkez ve dağılım", [pr("stats.meanCenter"), pr("stats.medianCenter"),
                pr("stats.standardDistance"), pr("stats.directionalDistribution")]),
                ("Desen ve küme", [pr("stats.nearestNeighbor"), pr("stats.moransI"), pr("stats.hotSpot"),
                pr("stats.localMoran"), pr("stats.dbscan"), pr("stats.dbscanSweep"), pr("stats.kMeans")])],
              size='large'),
            M("Yakınlık", [("", [pr("proximity.nearest"), pr("proximity.matrix"), pr("proximity.hub"),
                pr("proximity.shortestLine"), pr("attributes.fromEnclosing")])], size='large'),
        ], modes=IN_GIS),
        surface(),
        utility(),
        MAP_WORK,
    ]},
    {"id": "ctx.line", "label": "Çizgi", "kinds": ["line", "polyline", "arc", "spline", "nurbs", "xline", "ray"],
     "panels": [
        SEL,
        edit_panel(EDITS[:5] + ["tool.stretch"]),
        P("Kenar", "offset", [L("tool.offset"), SP("trim", "large"), SP("extend", "large"), S("tool.break"), SP("split"),
            S("tool.lengthen"), S("tool.join"), S("tool.reverse"), S("tool.continue")],
          overflow=["tool.edgeShift"]),
        P("Köşe", "fillet", [SP("corner"), S("tool.vertex"), S("tool.curveEdit"), S("tool.simplify"),
            S("tool.reshape"), ELEVATION]),
        # Survey points at the corners and a route's chainage (Km yaz) are a map's (docs/adr/0802); Km yaz is CAD
        # drafting, a CBS route has Doğrusal referans.
        P("Dönüştür", "conversion", [S("tool.toArea"),
            FAM("linePoints", "Böl", "small", [("tool.divide", "Böl"), ("tool.vertexPoints", "Köşelere nokta", MAP_ROAD)]),
            FAM("lineTexts", "Eğri boyunca yazı", "small", ["textAlong",
                {"command": "tool.stationLabels", "label": "Km yaz", "works": MAP_ROAD, "modes": IN_CAD,
                 "group": "Km yaz"}])]),
        P("İşlemler", "processing", [
            M("Geometri", [("", [pr("geometry.buffer"), pr("geometry.simplify"), pr("geometry.clip"),
                pr("geometry.intersection"), pr("geometry.difference"), pr("geometry.union"),
                pr("geometry.validity"), pr("geometry.repair")])], size='large'),
            # Generalization (Yumuşat) and line density are CBS analysis (docs/adr/0802).
            M("Dönüştür", [("", [pr("convert.linesToPolygons"), pr("convert.substring"), pr("convert.densify"),
                pr("convert.vertices"), pr("convert.toPoints"), pr("sample.alongLines")]),
                ("", [pr("generalize.smooth"), pr("density.line")], (), IN_GIS)], size='large'),
            M("Doğrusal referans", [("", [pr("linearRef.createRoutes"), pr("linearRef.calibrateRoutes"),
                pr("linearRef.routeEvents"), pr("linearRef.locateAlong"), pr("linearRef.overlayEvents"),
                pr("linearRef.extractMeasures"), pr("linearRef.eventDrift")])], size='large'),
        ]),
        surface(),
        utility(),
        MAP_WORK,
    ]},
    {"id": "ctx.area", "label": "Alan", "kinds": ["polygon", "circle", "ellipse"], "panels": [
        SEL,
        edit_panel(EDITS[:5] + ["tool.stretch"]),
        P("Kenar ve köşe", "offset", [S("tool.offset"), S("tool.edgeShift"), S("tool.reshape"), S("tool.vertex"),
            SP("corner"), ELEVATION]),
        P("Alan", "areaUnion", [L("tool.areaUnion"), L("tool.areaSplit"), S("tool.areaSubtract"),
            S("tool.areaIntersect"), S("tool.partsJoin"), S("tool.partsSplit"),
            FAM("holes", "Delik ekle", "small", [("tool.holeAdd", "Delik ekle"), ("tool.holeRemove", "Deliği sil"),
                ("tool.holeFill", "Deliği doldur")]),
            S("tool.toPolyline")]),
        # A parcel's corner coordinates, edge lengths and sheet are a map's (docs/adr/0802); Köşelere koordinat yaz and
        # Çoklu tara are CAD drafting, a CBS area is filled by its layer's symbol: the panel is a CAD map's (Çoklu
        # tara is Açıklama › Tarama's in every drawing).
        P("Yaz ve tara", "coordinateLabel", [L("tool.coordinateVertices"), L("map.edgeLengths"),
            L("tool.hatchSelected")], overflow=["processing.model.builtin.parcelSheet"], works=MAP, modes=IN_CAD),
        # Random points, ST_Subdivide's pieces, the pole of inaccessibility, generalization, neighbours, the nearest,
        # zonal statistics and rasterizing are CBS analysis (docs/adr/0802), not a map's drafting.
        P("İşlemler", "processing", [
            M("Geometri", [("", [pr("geometry.buffer"), pr("geometry.clip"), pr("geometry.intersection"),
                pr("geometry.difference"), pr("geometry.union"), pr("geometry.symDifference"),
                pr("geometry.dissolve"), pr("geometry.simplify"), pr("geometry.validity"), pr("geometry.repair")])],
              size='large'),
            M("Üret", [("", [pr("generate.bounding")]), ("", [pr("generate.pole")], (), IN_GIS),
                ("", [pr("sample.grid"), pr("sample.regular")]),
                ("", [pr("sample.random"), pr("sample.subdivide")], (), IN_GIS),
                ("", [pr("convert.toPoints"), pr("convert.vertices"), pr("convert.polygonsToLines")])], size='large'),
            M("Genelleştir", [("", [pr("generalize.smooth"), pr("generalize.orthogonalize"),
                pr("generalize.building"), pr("generalize.aggregate"), pr("generalize.dropParts"),
                pr("generalize.eliminate"), pr("generalize.coverageSimplify")])], size='large', modes=IN_GIS),
            M("Sorgu", [("", [pr("attributes.fromInside"), pr("attributes.fromEnclosing")]),
                ("", [pr("proximity.neighbors"), pr("proximity.nearest")], (), IN_GIS),
                ("", [pr("statistics.summary")]), ("", [pr("raster.zonalStatistics")], (), IN_GIS),
                ("", [pr("raster.clipByMask")]), ("", [pr("raster.rasterize")], (), IN_GIS)], size='large'),
        ]),
        zoning(),
        MAP_WORK,
    ]},
    {"id": "ctx.text", "label": "Yazı", "kinds": ["text"], "panels": [
        SEL,
        PLANE_EDITS,
        # The project's text styles are CAD's (docs/adr/0183, 0802): a CBS text takes its layer's look, and keeps the
        # fonts' list. Eğri boyunca among the text's own tools (G30-44: no group of one button).
        P("Yazı", "text", [L("text.findReplace"), S("tool.readable"), S("text.combine"), S("text.split"),
            S("text.number"), SP("textAlong"),
            FAM("textLooks", "Yazı stilleri", "small", [
                {"command": "style.textStyles", "label": "Yazı stilleri", "modes": IN_CAD},
                {"command": "text.fonts", "title": "Yazı tipleri", "label": "Yazı tipleri"}])],
          overflow=["text.fieldInsert", "text.fieldsUpdate", "text.check"]),
        # Ölçekli açıklama is a sheet's paper scale (docs/adr/0323): CAD's; CBS sizes labels by the view's scale.
        P("Ölçek", "annotationMake", [S("annotation.make"), S("annotation.unmake"), S("tool.annotativePlace")],
          modes=IN_CAD),
    ]},
    # Dimensions, leaders, hatches, tables and pictures are CAD's objects (docs/adr/0802): a CBS selection of them (an
    # imported DXF's) takes Seçim, as blocks do.
    {"id": "ctx.dimension", "label": "Ölçü", "kinds": ["dimension"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Ölçü", "dimension", [S("dimension.space"), S("dimension.break"), S("dimension.unbreak"),
            S("tool.dimensionReassociate"), S("tool.dimContinue"), S("style.dimensionStyles")]),
        P("Ölçek", "annotationMake", [S("annotation.make"), S("annotation.unmake"), S("tool.annotativePlace")]),
    ]},
    {"id": "ctx.leader", "label": "Kılavuz", "kinds": ["leader"], "modes": ["cad"], "panels": [
        SEL,
        PLANE_EDITS,
        P("Kılavuz", "leader", [S("leader.addArm"), S("leader.removeArm"), S("leader.align"), S("leader.collect"),
            S("leader.blocks"), S("leader.styles")]),
        P("Ölçek", "annotationMake", [S("annotation.make"), S("annotation.unmake"), S("tool.annotativePlace")]),
    ]},
    {"id": "ctx.hatch", "label": "Tarama", "kinds": ["hatch"], "modes": ["cad"], "panels": [
        SEL,
        PLANE_EDITS,
        P("Tarama", "hatch", [L("tool.hatchEdit"), S("cad.inspect"), S("edit.hatchesToBack"), S("hatchPatterns.manage")]),
    ]},
    # Blocks are CAD's (docs/adr/0802: “blok GIS içinde olmasa da olur”): a CBS selection of inserts takes Seçim.
    {"id": "ctx.block", "label": "Blok", "kinds": ["insert"], "modes": ["cad"], "panels": [
        SEL,
        PLANE_EDITS,
        P("Blok", "blockInsert", [L("block.edit"), L("block.panel"), S("tool.explode"), S("block.attributes"),
            S("block.sync"), S("block.freeze"), S("block.card"), S("tool.xclip")]),
        P("Çizim sırası", "bringToFront", [L("edit.bringToFront"), L("edit.sendToBack")]),
    ]},
    {"id": "ctx.table", "label": "Tablo", "kinds": ["table"], "modes": ["cad"], "panels": [
        SEL,
        PLANE_EDITS,
        P("Tablo", "table", [L("table.edit"), S("table.update"), S("table.link"), S("table.export"),
            S("table.extract"), S("table.blockSchedule"), S("style.tableStyles")]),
    ]},
    {"id": "ctx.image", "label": "Resim", "kinds": ["image"], "modes": ["cad"], "panels": [
        SEL,
        PLANE_EDITS,
        P("Resim", "imageInsert", [L("tool.imageClip"), L("edit.sendToBack"), L("edit.bringToFront")]),
    ]},
    # A raster's look, its fitting and analysis are a map's (docs/adr/0802): KentOS Mimari adds no raster. A map keeps
    # its terrain (eğim, bakı, gölgeli ve renkli kabartma, eş yükselti), a mosaic, a clip and a resampling, and its
    # scanned sheet's tools; the other surface analyses, hydrology, distance and cost, map algebra, raster statistics,
    # suitability, remote sensing and the multidimensional tools are CBS analysis. A map keeps Bant birleştir for its
    # scenes' bands.
    {"id": "ctx.raster", "label": "Raster", "kinds": ["raster"], "panels": [
        SEL,
        # A map's surface analysis beside its raster's own tools (G30-44: a road's and a CBS raster's Yüzey holds it
        # with hydrology and distance).
        P("Raster", "rasterAdd", [L("raster.style"), L("raster.georef"),
            M("Yüzey analizi", [("", [pr("surface.slope"), pr("surface.aspect"), pr("surface.hillshade"),
                pr("surface.colorRelief"), pr("surface.contours")])], size='large', works=MAP, modes=IN_CAD),
            S("raster.accuracy"), S("raster.compare"), S("raster.seamlines"), S(pr("raster.cog")),
            S("raster.gpkgWrite"), S("raster.mosaic")], works=MAP_ROAD),
        P("Yüzey", "aspect", [
            M("Yüzey analizi", [("", [pr("surface.slope"), pr("surface.aspect"), pr("surface.hillshade"),
                pr("surface.colorRelief"), pr("surface.contours")]),
                ("", [pr("surface.curvature"), pr("surface.ruggedness"), pr("surface.insolation")], (), IN_GIS)],
              size='large'),
            M("Hidroloji", [("", [pr("hydrology.fill"), pr("hydrology.flowDirection"), pr("hydrology.flowAccumulation"),
                pr("hydrology.wetness"), pr("hydrology.pourPoint"), pr("hydrology.watershed"), pr("hydrology.basins"),
                pr("hydrology.streams")])], size='large'),
            # A road's drainage and its route's first study (plan/road.md ROAD-ALIGN-13): CBS's and KentOS Yol's, not a
            # map's.
            M("Uzaklık ve maliyet", [("", [pr("distance.euclidean"), pr("distance.cost"), pr("distance.path"),
                pr("distance.corridor")])], size='large'),
        ], works=ROAD),
        P("Raster işlemleri", "clipRaster", [
            M("Hesap", [("", [pr("raster.calculator"), pr("raster.reclassify")], (), IN_GIS),
                ("", [pr("raster.clipByMask"), pr("raster.mosaic"), pr("raster.resample")]),
                # A map's scenes' bands (CBS's are Uzaktan algılama's).
                ("", [pr("remote.composite")], MAP, IN_CAD)], size='large'),
            M("İstatistik", [("", [pr("raster.zonalStatistics"), pr("raster.histogram"), pr("raster.cellStatistics"),
                pr("raster.focalStatistics")])], size='large', modes=IN_GIS),
            M("Vektöre", [("", [pr("raster.toPolygons")]), ("", [pr("raster.toLines"), pr("raster.toPoints")], (), IN_GIS),
                ("", [pr("scan.captureLine"), pr("scan.closeArea"), pr("scan.contourElevations")])], size='large'),
        ], works=MAP_ROAD),
        P("Uygulamalar", "weightedOverlay", [
            M("Uygunluk", [("", [pr("suitability.weightedOverlay"), pr("suitability.weightedSum"),
                pr("suitability.fuzzyMembership"), pr("suitability.fuzzyOverlay"), pr("suitability.pairwise"),
                pr("suitability.roc")])], size='large'),
            M("Uzaktan algılama", [("", [pr("remote.index"), pr("remote.supervised"), pr("remote.unsupervised"),
                pr("remote.accuracy"), pr("remote.change"), pr("remote.qaMask"), pr("remote.pansharpen"),
                pr("remote.composite"), pr("remote.split")])], size='large'),
            M("Çok boyutlu", [("", [pr("multidim.profile"), pr("multidim.series"), pr("multidim.meshCalculator"),
                "mesh.query"])], size='large'),
        ], modes=IN_GIS),
        MAP_WORK,
    ]},
    {"id": "ctx.pointcloud", "label": "Nokta bulutu", "kinds": ["pointcloud"], "panels": [
        SEL,
        P("Nokta bulutu", "pointCloudAdd", [L("pointcloud.style"), L("pointcloud.query"), L("pointcloud.profile"),
            S("pointcloud.region"), S("pointcloud.overlap"), S("pointcloud.register"), S("pointcloud.network"),
            S("pointcloud.place"), S("pointcloud.vpcSave")]),
        P("İşlemler", "processing", [L(pr("pointcloud.ground")), S(pr("pointcloud.thin")), S(pr("pointcloud.classify")),
            S(pr("pointcloud.clip")), S(pr("pointcloud.merge")), S(pr("pointcloud.transform")), S(pr("pointcloud.tile")), S(pr("pointcloud.rasterize")),
            S(pr("pointcloud.boundary")), S(pr("pointcloud.areaStats"))]),
    ]},
    # A CBS network layer's own tab, opened from the active layer (docs/adr/9185): its analysis and its layer.
    {"id": "ctx.network", "label": "Ağ", "kinds": ["network"], "modes": ["gis"], "panels": [
        P("Ağ analizi", "networks", [L("network.manage"), S("tool.netRoute"), S("tool.netServiceArea"),
            S("tool.netTrace")], overflow=["pipes.check", "network.subnetworks", "linearRef.eventLinks"]),
        P("Katman", "layers", [S("data.featureTable"), S("style.layerStyle"), S("layer.filter")]),
    ]},
    {"id": "ctx.wall", "label": "Duvar", "kinds": ["wall"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        # A wall's own work first (docs/adr/8017): Duvarı kaydır large, the wall's edits, Özellikler; the right click's
        # first section is this panel. Its style and materials, its bonds (the architectural bonds are constraints,
        # docs/adr/0770: shown, or relaxed for the next edit), what it hosts and how it is documented after.
        P("Duvar", "wallShift", [L("tool.wallShift"), L("view.properties"), S("tool.wallJoins"), S("tool.wallSplit"),
            S("tool.wallJoin"), S("tool.wallExtend"), S("tool.wallTrim"), S("tool.wallFlip")]),
        P("Stil", "wallRestyle", [S("tool.wallRestyle"), S("arch.wallStyles"), S("arch.materials")]),
        P("Bağ", "constraintShow", [L("constraint.show"), L("constraint.relaxNext")]),
        P("Açıklık", "door", [S("tool.door"), S("tool.window"), OPENINGS]),
        P("Belgele", "wallDimensions", [L("tool.wallDimensions"), L("tool.tag"), L("arch.wallJoinCheck")]),
    ]},
    {"id": "ctx.opening", "label": "Açıklık", "kinds": ["opening"], "modes": ["cad"], "panels": [
        SEL,
        P("Düzenle", "move", [S("tool.copy"), S("tool.erase"), S("tool.matchProperties")]),
        P("Açıklık", "door", [L("view.properties"), S("tool.openingMove"), S("tool.openingFlip"), S("tool.openingNumber"),
            S("tool.openingArray"), S("tool.tag"), S("tool.scheduleOpenings")]),
        # Its type (docs/adr/0772 §1, §4): the types' window, the same type selected, the type left, given, taken back.
        P("Tip", "openingTypes", [L("arch.openingTypes"), L("arch.openingSameType"), S("arch.openingDetach"),
            S("arch.openingPush"), S("arch.openingReset")]),
    ]},
    {"id": "ctx.space", "label": "Mahal", "kinds": ["space"], "modes": ["cad"], "panels": [
        SEL,
        P("Düzenle", "move", [S("tool.move"), S("tool.erase"), S("tool.matchProperties")]),
        # The room's own edits (the right click's first section, docs/adr/8017), its finishes, its documents.
        P("Mahal", "space", [L("view.properties"), S("tool.spaceSplit"), S("tool.spaceRebound"), S("tool.spaceSources"),
            S("tool.spaceNumber"), S("arch.spaceMerge"), S("tool.spaceSeparator")]),
        P("Kaplama", "spaceFloor", [S("tool.spaceFloor"), S("tool.spaceCeiling"), S("tool.ceilingDevice")]),
        P("Belgele", "quantities", [S("arch.quantities"), S("tool.tag"), S("tool.scheduleSpaces")]),
    ]},
    # Döşeme (docs/adr/0722 §6): its own fields in Öznitelikler, a hole cut with the tool's Delik, Metraj.
    {"id": "ctx.slab", "label": "Döşeme", "kinds": ["slab"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Döşeme", "slab", [L("view.properties"), L("tool.slab"), S("tool.slabEdgeBind"), S("arch.quantities"),
            S("tool.space")]),
        element_types(),
    ]},
    {"id": "ctx.arch", "label": "Mimari nesne", "kinds": ["grid", "column", "stair", "ramp", "tag", "viewmark"],
     "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        # Özellikler too, as on the other building tabs (docs/adr/8017).
        P("Mimari", "archGrid", [L("view.properties"), S("tool.gridNumber"), S("arch.tagsCheck"), S("arch.viewRefs")]),
        element_types(),
    ]},
]

# In a CAD project the contextual tabs' processing tools (İşlemler) and a point's survey panel are a map's
# (docs/adr/0802): a building's selection offers editing, not CBS analysis. CBS has no works and shows them all.
# The architectural objects' own panels are a building's (docs/adr/0802): KentOS Harita hands such a drawing to KentOS
# Mimari, and its search finds no wall or space tool.
ARCH_TABS = ("ctx.wall", "ctx.opening", "ctx.space", "ctx.slab", "ctx.arch")
for tab in CONTEXTUAL:
    for panel in tab["panels"]:
        if panel["label"] == "İşlemler" or (tab["id"] == "ctx.point" and panel["label"] == "Nokta"):
            panel["works"] = list(MAP_ROAD)
        elif tab["id"] in ARCH_TABS and panel["label"] not in ("Seçim", "Düzenle"):
            panel["works"] = list(ARCHITECTURE)

# A module's program offers what its ribbon holds and nothing a ribbon of another module alone holds (docs/adr/0802):
# Komut ara, the command line, the shortcuts and `App::run` find nothing else. These commands only CBS's ribbon holds
# (or only the architectural tabs) belong to a CAD module's program too: every module's (`everywhere`: a layer made,
# the project's coordinate system, Nesne özellikleri, İfadeyle seç and Konuma göre seç), and Harita's and Yol's (`map`:
# a layer's coordinate system, filter and typed kinds, its value lists and rules, bound sources, CBS's data file
# formats, the map's system, the processing history, a dataset's record). Labels and the style files other programs
# read are a CBS's alone (docs/adr/9316).
# `only`: commands no ribbon holds that only these modules' programs offer (an empty list: kentos-cad's alone, as the
# project type's switch: a module's projects keep their type). A processing tool or model no ribbon holds or names is
# offered where İşlem araç kutusu is (catalog.rs); every other command no ribbon holds is the shell's, every module's.
MODULES = {
    "everywhere": ["layer.new", "layer.newGroup", "layer.showAll", "crs.set", "view.properties",
        "processing.run.selection.byExpression", "processing.run.selection.byLocation"],
    "map": ["layer.crs", "layer.reproject", "view.mapCrs", "file.import.fgb", "file.import.gml", "file.import.parquet",
        "source.read", "source.write",
        "source.writeTogether", "source.status", "source.reconcile", "source.relink", "source.unlink", "profile.window",
        "linearRef.eventLinks", "layer.newPoint", "layer.newLine", "layer.newArea", "layer.newAnnotation",
        "layer.filter", "layer.filterClear", "draft.overlap.allow", "draft.overlap.layer",
        "draft.overlap.layers", "draft.topologyPoints", "data.domains", "data.subtypes", "data.layerRules",
        "data.layerIndexes", "data.tableStyles", "data.duplicate", "data.contingents", "processing.history", "layer.dataset"],
    "only": {
        # A map's terrain, sheets and parcels (some still to come); İfraz and Aplikasyon are Harita's (the parcel table is
        # on Harita's ribbon, Plan › Ada ve parsel).
        "analysis.slope": ["harita", "cbs"], "analysis.volume": ["harita", "cbs"], "map.contours": ["harita", "cbs"],
        "map.profile": ["harita", "cbs"], "map.sheet": ["harita", "cbs"],
        "tool.subdivide": ["harita"], "tool.stakeout": ["harita"],
        # Çakışma's lamp (a parcel's neighbours) and the sheet's atlas (a page for each feature).
        "draft.overlap": ["harita", "cbs"], "sheet.atlas": ["harita", "cbs"],
        # Network analysis needs Ağlar…, which only KentOS GIS has.
        "processing.run.network.closestFacility": ["cbs"], "processing.run.network.odMatrix": ["cbs"],
        "processing.run.network.serviceAreas": ["cbs"],
        # The project type's switch: a module's projects keep their module's type.
        "workspace.cad": [], "workspace.gis": [], "workspace.plan3d": [], "workspace.disaster": [],
        # Mahal kaplama çizelgesi (docs/adr/0733 §3) left Çizelge ▾ to the room list (docs/adr/8038), whose columns it
        # has; it stays Mimari's (the Çizelge tool's Tür, Komut ara), not every module's.
        "tool.scheduleFinishes": ["mimari"],
        # The GNSS archive's sessions and the feature codes' reconciling are KentOS Harita's.
        "map.survey": ["harita"], "map.survey.import": ["harita"], "map.survey.select": ["harita", "cbs"],
        "map.survey.adjustment": ["harita"], "map.featuresReconcile": ["harita"],
        # The feature code catalog's report: Harita's Ölçme ▾ and CBS's Veri › Standart.
        "map.catalogReport": ["harita", "cbs"],
    },
}

doc = {
    "format": "kentos.ribbon",
    "version": 1,
    "note": "Masaüstünün şeridi (ADR 0622 §3–§4): her proje türünün sekmeleri ve seçimin türüne göre açılan bağlamsal sekmeler. Bölünmüş düğme {\"split\": \"anahtar\"} envanterdeki aynı anahtarlı düğmeyi yöntemleriyle alır.",
    "tabs": {"cad": CAD, "gis": GIS},
    "contextual": CONTEXTUAL,
    "modules": MODULES,
}
OUT = Path(__file__).resolve().parents[2] / "catalog" / "v1" / "ribbon.json"
text = json.dumps(doc, ensure_ascii=False, indent=1) + "\n"
if "--check" in sys.argv[1:]:
    if OUT.read_text(encoding="utf-8") != text:
        sys.exit("catalog/v1/ribbon.json is not current: python3 scripts/ui/ribbon.py")
    print("catalog/v1/ribbon.json is current")
else:
    OUT.write_text(text, encoding="utf-8")
    print("written", OUT)
