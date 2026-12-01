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
def P(label, icon, items, overflow=(), launcher=None, keep=False, works=(), modes=(), labels=None, roles=()):
    # `labels`: the panel's name in a CAD work that holds other things (docs/adr/0802), by the work.
    # `roles`: a contextual panel offered only when the selected objects play that role in the project (a zoning plan,
    # a surface's points, a network's lines; MAP-01, docs/adr/2480).
    p = {"label": label, "icon": icon, "items": items}
    if overflow: p["overflow"] = list(overflow)
    if launcher: p["launcher"] = launcher
    if keep: p["keep"] = True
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

SELECT_KINDS = ["edit.selectFilter.point", "edit.selectFilter.line", "edit.selectFilter.polyline",
    "edit.selectFilter.polygon", "edit.selectFilter.circle", "edit.selectFilter.arc", "edit.selectFilter.ellipse",
    "edit.selectFilter.spline", "edit.selectFilter.xline", "edit.selectFilter.ray", "edit.selectFilter.text",
    "edit.selectFilter.dimension", "edit.selectFilter.hatch", "edit.selectFilter.insert", "edit.selectFilter.leader",
    "edit.selectFilter.table", "edit.selectFilter.image"]
ARCH_KINDS = ["edit.selectFilter.wall", "edit.selectFilter.opening", "edit.selectFilter.space",
    "edit.selectFilter.grid", "edit.selectFilter.column", "edit.selectFilter.beam", "edit.selectFilter.stair",
    "edit.selectFilter.ramp", "edit.selectFilter.tag", "edit.selectFilter.viewmark", "edit.selectFilter.slab",
    "edit.selectFilter.roof", "edit.selectFilter.railing"]
def select_filter(cad):
    # The status bar's Süzgeç lists the kinds; the drop-down is the same list. The architectural kinds are a building's
    # (docs/adr/0802): KentOS Mimari's, never KentOS Harita's or a CBS project's.
    arch = [("Mimari nesneler", ARCH_KINDS, ARCHITECTURE)] if cad else []
    return M("Seçim süzgeci", [("", ["edit.selectFilter"]), ("Seçilebilir türler", SELECT_KINDS)] + arch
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

LAYER_OVERFLOW = ["tool.layerOff", "tool.layerIsolate", "layer.unisolate", "tool.layerLock", "tool.layerFreeze",
    "layer.thawAll", "tool.layerMakeActive", "tool.layerMatch", "tool.copyToLayer", "layer.merge", "layer.states",
    "layer.stateSave", "layer.translate", "layer.purge", "layer.list"]

def file_tab(cad):
    exchange = [IMPORT_CAD, export_menu(True), S("file.takeFrom"), S("file.saveSelection")] if cad else \
               [export_menu(False), S("file.takeFrom"), S("file.saveSelection")]
    return T("file", "Dosya", [
        P("Proje", "fileNew", [L("file.new"), L("file.open"), S("file.start"), S("file.openReport")]),
        P("Kaydet", "save", [L("file.save"), S("file.saveAs"), S("file.package"), S("file.recover")]),
        P("Çizimler", "docTabOpen", [S("file.openTab"), S("file.nextTab"), S("file.closeTab")]),
        P("Bulut", "cloud", [L("cloud.open"), L("cloud.upload"), L("cloud.portal"), S("cloud.share"), S("cloud.history"),
            S("cloud.conflicts")],
          overflow=["cloud.uploadFile", "cloud.openNewest", "cloud.rename", "cloud.delete", "server.check"]),
        P("Alışveriş", "import", exchange),
        P("Ayarlar", "folder", [L("file.settings"), L("tools.options")]),
    ])

def survey_tab(cad):
    if not cad:
        # The survey computations (karne, poligon, kutupsal alım, kestirme, ağ dengelemesi, aplikasyon) are KentOS
        # Harita's (docs/adr/0802): a CBS project keeps its points, its recorded measures and fitting.
        # Hızlı ölçüm (docs/adr/9328): Harita › Sorgu's four measures, the same commands, first on a map's Ölçme.
        return T("survey", "Ölçme", [
            P("Hızlı ölçüm", "measure", [L("tool.measure"), S("tool.area"), S("tool.measureAngle"), S("crs.query")]),
            P("Noktalar", "point", [L("point.editor"), S("map.featuresCode"), S("crs.points"), S("file.import.gnss"),
                S("cogo.check"), S("cogo.update"), S("survey.baselines")], overflow=["asbuilt.check"]),
            P("Oturtma", "vectorFit", [S("transform.fit"), S("transform.edgematch"), S("crs.transform")]),
        ])
    # A CAD project's Ölçme is a map's (docs/adr/0801, 0802): KentOS Mimari has no tab of surveying, its queries are
    # Görünüm's Sorgu. A route's station is a map's and a road's query.
    return T("survey", "Ölçme", [
    P("Sorgu", "measure", QUERY + [S("tool.stationOffset")]),
    P("Saha", "fieldBook", [L("calc.fieldbook"), S("file.import.gnss"), S("field.send"), S("asbuilt.check")]),
    P("GNSS arşivi", "gnssArchive", [L("map.survey"), S("map.survey.import"), S("map.survey.select"),
        S("map.survey.adjustment")], works=MAP),
    P("Poligon ve alım", "surveyTraverse", [L("calc.traverse"), L("calc.polar"), L("calc.stakeout")]),
    P("Kestirme ve dengeleme", "surveyNetwork", [S("calc.forward"), S("calc.resection"), S("calc.network"), S("calc.levelNetwork"),
        S("survey.baselines", MAP)]),
    P("Noktalar", "point", [L("point.editor"), S("map.featuresCode", MAP), S("map.featuresReconcile", MAP),
        S("crs.points"), S("cogo.check"), S("cogo.update")], overflow=[W("map.catalogReport", MAP)]),
    P("Oturtma", "vectorFit", [S("transform.fit"), S("transform.edgematch"), S("crs.transform")]),
    ], works=MAP_ROAD)

def view_tab(cad):
    panels = [
        P("Görünümler", "namedViews", [L("view.namedViews"), S("view.split"), S("view.splitAdd"), S("view.splitLink"), S("view.swipe"),
          S("tool.viewTwist"), S("view.northUp")]),
        P("Koordinatlar", "ucsWorld", [S("ucs.world"), S("ucs.previous"), S("tool.ucsObject")],
          overflow=["tool.ucsTwoPoints", "tool.ucsOrigin", "tool.ucsRotate", "tool.ucsNamed", "view.twistUcs"]),
        # Every value Uygulama ayarları offers, by its words there (docs/adr/9368); Çizgi kalınlığı in sight, its sizes
        # under it (docs/adr/9367); the launcher opens the settings at these rows.
        P("Görünüş", "colorModeColor", [
            M("Tema", [("", ["view.theme.dark", "view.theme.light"])]),
            M("Renk kipi", [("", ["view.colorMode.color", "view.colorMode.mono", "view.colorMode.gray"])]),
            M("Yazıların boyu", [("", ["view.annotationSize.type", "view.annotationSize.legible", "view.annotationSize.true",
                                       "view.annotationSize.screen"])]),
            M("Sembol boyutu", [("", ["view.symbols.plot", "view.symbols.screen"])]),
            M("Çizgi kalınlığı", [("", ["view.lineWeights"]),
                                  ("Boyu", ["view.lineWeightSize.paper", "view.lineWeightSize.true",
                                            "view.lineWeightSize.screen"]),
                                  # Ekrandaki kalınlık çarpanı (docs/adr/9369).
                                  ("Çarpan", ["view.lineWeightScale.half", "view.lineWeightScale.one",
                                              "view.lineWeightScale.oneHalf", "view.lineWeightScale.two",
                                              "view.lineWeightScale.three"])]),
            S("view.fills"), S("view.areaEdges"), S("view.transparency")],
          launcher=toCmd("view.engineSettings", "Görünüş ayarları")),
        # Asistan (docs/adr/8056 §4): the user's own AI agent's panel.
        # Tam ekran is in the window's bar too: in the ▾, so the panel keeps two columns with Asistan and every CAD
        # tab keeps its words at 1440 px (docs/adr/8057 §3).
        # Tam ekran in sight (docs/adr/9368); Şerit harf ipuçları under Diğer.
        P("Paneller", "panelRight", [S("view.rightPanel"), S("view.bottomPanel"), S("view.assistant"), S("view.coords"),
          S("view.overview"), S("view.magnifier"), S("view.fullscreen")],
          overflow=["view.keyTips"]),
    ]
    if cad:
        # Kat görünümü (docs/adr/0715): which levels the plan shows, and Üst kat / Alt kat (docs/adr/0720 §5); the
        # status bar's Kat menu has them too.
        panels[2]["items"].insert(4, M("Kat görünümü", [("", ["view.levels.all", "view.levels.active", "view.levels.below"]),
                                                       ("Etkin kat", ["view.levels.up", "view.levels.down"])],
                                       works=ARCHITECTURE))
        panels.insert(0, P("Gezinme", "zoomExtents", [L("view.zoomExtents"), S("tool.zoomWindow"), S("view.zoomSelection"),
            S("tool.pan"), S("view.previous"), S("view.next")],
            overflow=["view.zoomLayer", "view.zoomIn", "view.zoomOut", "view.extentCheck"]))
        # A building's queries (docs/adr/0802): KentOS Mimari has no Ölçme.
        panels.append(P("Sorgu", "measure", [QUERY_SPLIT], works=ARCHITECTURE))
    else:
        # User coordinate systems are a drawing's; a CBS map's bar has no CAD terms (docs/adr/9185).
        panels = [p for p in panels if p["label"] != "Koordinatlar"]
        # Labels are a CBS's (docs/adr/9316): Nokta etiketleri labels every point with its name, Nokta kodları adds its
        # code, beside the other view preferences; a CAD drawing writes its points' names as texts (docs/adr/9314).
        items = next(p for p in panels if p["label"] == "Görünüş")["items"]
        at = next(i for i, it in enumerate(items) if it.get("command") == "view.transparency")
        items[at:at] = [S("view.pointLabels"), S("view.pointCodes")]
    return T("view", "Görünüm", panels)

def output_tab(cad):
    panels = [
        # A level's plan sheets are a building's, an atlas a map's (docs/adr/0802).
        P("Pafta", "sheet", [L("sheet.new"), S("sheet.fromTemplate"), S("sheet.drawingSet")]
          + ([S("sheet.details"), S("sheet.plotStyles"), S("sheet.levels", ARCHITECTURE)] if cad else [])),
        P("Yayınla", "print", [L("file.publish.sheets"), S("file.preflight.sheets"),
            S("file.export.atlas", MAP if cad else ())]),
    ]
    if not cad:
        panels.append(P("Lejant", "legend", [L("style.legend")]))
    return T("output", "Çıktı", panels)


# Eklentiler (docs/adr/8057 §3): the extension manager and Paket yükle; the extensions' own tabs and buttons are added at
# run time from the user's registry, never written here.
def extensions_tab():
    return T("extensions", "Eklentiler", [P("Eklentiler", "extensions", [L("extensions.manage"), S("extensions.install")])])

# ── CAD ──────────────────────────────────────────────────────────────────
CAD = [
    file_tab(True),
    T("home", "Giriş", [
        # Six large tools (the owner's word of 24 November 2026: “alan ve yay çizme de büyük ikon olsun”; docs/adr/9300 §3).
        P("Çizim", "line", [L("tool.line"), L("tool.polyline"), L("tool.point"), SP("circle", "large"), SP("arc", "large"),
            L("tool.polygon"), SP("rectangle"), S("tool.ellipse"), S("tool.spline")],
          overflow=["tool.nurbs", "tool.xline", "tool.ray", "tool.parallel", "tool.perpIn", "tool.perpOut", "tool.donut",
            "tool.revcloud", "tool.wipeout", "tool.sector", W("tool.rangeRings", MAP), "tool.tangentLine",
            "tool.fourthCorner", "tool.divide", "tool.pointsBetween", "tool.intersectPoint", W("tool.vertexPoints", MAP_ROAD),
            W("tool.adjoin", MAP), W("tool.boundary", ARCHITECTURE)], keep=True),
        P("Değiştir", "move", [S("tool.move"), S("tool.rotate"), SP("trim"), S("tool.copy"), S("tool.mirror"),
            SP("corner"), S("tool.offset"), S("tool.scale"), S("tool.erase")],
          overflow=["tool.extend", "tool.stretch", "tool.array", "tool.explode", "tool.break", "tool.join",
            "tool.lengthen", "tool.align", "tool.alignDistribute", "tool.reverse", "tool.matchProperties",
            "tool.vertex", "tool.reshape", "cad.flatten"],
          launcher=toTab("modify", "Tüm araçlar: Değiştir sekmesi"), keep=True),
        P("Açıklama", "text", [L("tool.text"), DIMENSION("lead"), S("tool.leader"), S("tool.hatch"), S("table.insert")],
          launcher=toTab("annotate", "Tüm araçlar: Açıklama sekmesi")),
        P("Katmanlar", "layers", [B("layers")], overflow=LAYER_OVERFLOW,
          launcher=toCmd("style.layerStyle", "Katman stili…")),
        P("Özellikler", "styles", [B("properties")],
          launcher=toCmd("file.settings", "Proje ayarları: birimler, hassasiyet ve çizim ölçeği")),
    ]),
    # KentOS Yol's terrain (plan/road.md §25.1 Y1.2): its processing toolbox and the terrain's queries; the surface
    # (Y2), its TIN, contours and slopes, comes with its own commands. İşlemler's tools stay in the contextual tabs.
    T("terrain", "Arazi", [
        # The terrain surfaces (plan/road.md Y2.4): their window and a new one.
        P("Yüzey", "terrainSurface", [L("terrain.surfaces"), L("terrain.new"), L("terrain.cloud"),
            L("terrain.sheetContours")]),
        # The surface's analysis, difference and survey quality (plan/road.md Y18, docs/adr/0916).
        P("Analiz", "terrainAnalysis", [L("terrain.analysis"), L("terrain.stockpile")]),
        # The graded pads (plan/road.md Y14, docs/adr/0927): the Platform window.
        P("Tesviye", "platformEditor", [L("platform.editor")], works=MAP_ROAD),
        # The surface's drainage (plan/road.md Y16, docs/adr/0929): the Drenaj window.
        P("Drenaj", "drainageEditor", [L("drainage.editor"), L("pipes.check")], works=MAP_ROAD),
        P("İşlemler", "processing", [L("processing.toolbox"), S("processing.newModel"), S("processing.history")]),
        # Kot noktası ekle and the read-only Kot oku side by side (docs/adr/9335).
        P("Arazi", "contours", [L("tool.spot"), S("tool.readElevation"), S("pointcloud.region"), S("pointcloud.overlap"),
            S("pointcloud.register"), S("pointcloud.network"), S("pointcloud.place"), S("pointcloud.profile")],
          overflow=["mesh.query"], works=ROAD),
    ], works=MAP_ROAD),
    # KentOS Yol's horizontal alignments (plan/road.md Y3, docs/adr/0901): the Güzergâh window and a new alignment.
    T("alignment", "Güzergâh", [
        P("Güzergâh", "alignmentEditor", [L("alignment.editor"), L("alignment.new"), L("alignment.fromLine"),
                                                   L("landxml.importAlignments"), L("alignment.check")]),
        # The preliminary route (plan/road.md Y12.1, docs/adr/0910 §1).
        P("Ön güzergâh", "routeFinder", [L("route.finder")]),
        # The junctions (plan/road.md Y12.2, docs/adr/0910 §2).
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
        # The earthwork volumes (plan/road.md Y8, docs/adr/0906): the Kübaj window, a new volume and its sheet.
        P("Kübaj", "volumeEditor", [L("volume.editor"), L("volume.new"), L("volume.export")]),
        # The mass haul diagrams (plan/road.md Y9, docs/adr/0907): the Brükner window and a new diagram.
        P("Brükner", "haulEditor", [L("haul.editor"), L("haul.new"), L("haul.plan")]),
        # The stakeout table (plan/road.md Y10, docs/adr/0908).
        P("Aplikasyon", "stakeoutTable", [L("stakeout.table"), L("landxml.export"), L("landxml.machine"), L("ifc.export")]),
        # The plan–profile sheets (plan/road.md Y10.5, docs/adr/0908 §10).
        P("Pafta", "roadSheets", [L("road.sheets")]),
        # The split plan, profile and section views at one km (plan/road.md Y13.4, docs/adr/0911 §5).
        P("Görünüş", "roadViews", [L("road.views")]),
        # The road's structures: guardrails and culverts (plan/road.md Y11, docs/adr/0909).
        P("Yapılar", "guardrailEditor", [L("guardrail.editor"), L("culvert.editor"), L("retainingWall.editor")]),
        # The pay item quantities (plan/road.md Y11.4, docs/adr/0909 §4).
        P("Metraj", "payItemsEditor", [L("payItems.editor")]),
        # The 3D scene (plan/road.md Y12.3, docs/adr/0910 §3): the terrain and the corridors to glTF.
        P("3B", "scene3dView", [L("scene3d.view"), L("gltf.export")]),
    ], works=ROAD),
    T("plan", "Plan", [
        P("Yol", "planRoad", [L("tool.planRoad"), S("tool.roadJunctions"), S("tool.medianClose"), S("tool.centerline")]),
        # Parsel alan çizelgesi beside Parsel alan denetimi: a parcel's corners, Y, X, edges and area as a table (ADR 9306).
        P("Ada ve parsel", "parcel", [L("tool.parcel"), L("tool.boundary"), S("tool.polygonize"), S("tool.adjoin"),
            S("parcels.check"), S("map.parcelReport"), S("readjustment.distribute"), S("tool.topology"),
            S("topology.cleanReport")]),
        P("İmar planı", "zoningCheck", [S("zoning.check"), S("tool.zoningSign"), S("zoning.bindSymbols"),
            S("scenario.create"), S("scenario.impact")]),
        P("Alan işlemleri", "areaUnion", [S("tool.areaUnion"), S("tool.areaSubtract"), S("tool.areaIntersect"),
            S("tool.areaSplit"), S("tool.partsJoin"), S("tool.partsSplit")],
          overflow=["tool.holeAdd", "tool.holeRemove", "tool.holeFill", "tool.toArea", "tool.toPolyline", "tool.edgeShift"]),
        # A parcel's edge lengths and its sheet of corner numbers, edges and area are a map's writing (docs/adr/0802).
        P("Plan yazıları", "coordinateLabel", [S("tool.coordinateLabel"), S("tool.coordinateVertices"),
            S("tool.stationLabels"), S("map.edgeLengths"), S("tool.spot"), S("tool.vertexPoints")],
          overflow=["tool.readElevation", "processing.model.builtin.parcelSheet"]),
        P("Topoloji", "topologyCheck", [S("topology.check"), S("topology.rules"), S("draft.topology")]),
    ], works=MAP),
    survey_tab(True),
    T("insert", "Ekle", [
        P("Blok", "blockInsert", [L("tool.blockInsert"), S("tool.blockDefine"), S("block.panel"), S("block.library"),
            S("block.edit")],
          overflow=["block.find", "array.find", "block.insertFile", "block.attributes", "block.sync", "block.freeze", "block.card", "block.schedule",
            "block.writeFile", "block.redefineFromFile", "block.import", "block.export", "block.purge"]),
        # Sembol yerleştir (docs/adr/9377): the library's point symbols at a size and a turn of their own.
        P("Sembol", "symbolPlace", [L("tool.symbolPlace"), S("symbols.library")]),
        P("Şablonlar", "templates", [B("templates")], launcher=toCmd("template.panel", "Şablonlar paneli")),
        P("Dış başvuru", "xrefAttach", [L("xref.attach"), S("xref.manager"), S("tool.xclip")]),
        # Rasters, basemaps, map services, a database's tables and addresses are a map's, as in CBS (docs/adr/0802); a
        # building keeps pictures and point clouds (a scan), named so. STAC's satellite scenes are CBS's analysis.
        P("Resim ve raster", "imageInsert", [S("tool.imageInsert"), S("raster.add", MAP_ROAD), S("pointcloud.add")],
          overflow=["tool.imageClip", W("raster.georef", MAP_ROAD), W("raster.mosaic", MAP_ROAD),
            W("raster.gpkgRead", MAP_ROAD)],
          labels={"architecture": "Resim ve nokta bulutu"}),
        # Kaynağa bağla (a bound layer, docs/adr/0503) is a map's delivery; a CBS project adds a table as a data layer
        # (docs/adr/9196 §2).
        P("Harita", "basemap", [BASEMAPS, S("service.add"), S("service.feed")],
          overflow=["service.info", "service.connections", "source.postgis", "source.link"], works=MAP_ROAD),
        # A layer's map tips and actions ({$enlem}) are a map's (docs/adr/0802); Bilgi keeps its plain card.
        P("Ekler", "attachment", [S("attachment.add"), S("attachment.addLink"), S("file.import.photos", MAP)],
          overflow=[W("layer.info", MAP)]),
        P("Adres", "addressSearch", [S("address.search"), S("address.reverse")],
          overflow=["address.data", "address.compare", "address.providers"], works=MAP),
    ]),
    T("annotate", "Açıklama", [
        P("Yazı", "text", [L("tool.text"), S("tool.mtext"), SP("textAlong"), S("tool.placeTextFile"),
            S("text.findReplace"), S("style.textStyles")],
          # Labels are a CBS's (docs/adr/9316): a CAD drawing has none to turn into texts.
          overflow=["text.fieldInsert", "text.fieldsUpdate", "text.number", "text.combine", "text.split", "text.check",
            "text.fonts", "tool.readable"]),
        P("Ölçü", "dimension", [DIMENSION("lead"), S("tool.dimContinue"), S("tool.dimBaseline"),
            S("tool.quickDimension"), S("style.dimensionStyles")],
          overflow=["tool.centerMark", "tool.dimCenterLine", "tool.dimElevation", "tool.dimensionReassociate",
            "dimension.space", "dimension.break", "dimension.unbreak"]),
        P("Kılavuz", "leader", [L("tool.leader"), S("leader.styles")],
          overflow=["leader.addArm", "leader.bindTip", "leader.removeArm", "leader.align", "leader.collect", "leader.blocks"]),
        P("Tablo", "table", [L("table.insert"), S("table.edit"), S("table.update"), S("style.tableStyles")],
          overflow=["table.link", "table.export", "table.extract", "table.blockSchedule"]),
        P("Tarama", "hatch", [L("tool.hatch"), S("tool.hatchSelected"), S("tool.hatchEdit")]),
        # A map sheet's north arrow (docs/adr/0802): KentOS Mimari has it in Belgele › İşaret.
        P("İşaretleme", "revcloud", [S("tool.revcloud"), S("tool.wipeout"), S("tool.northArrow", MAP_ROAD), S("review.notes")]),
        P("Ölçek", "annotationMake", [S("annotation.make"), S("tool.annotativePlace")],
          overflow=["annotation.reset", "annotation.unmake"]),
    ]),
    T("modify", "Değiştir", [
        P("Pano", "paste", [L("edit.paste"), S("edit.cut"), S("edit.copy")],
          overflow=["edit.pasteOriginal", "tool.copyBase", "edit.pasteBlock"]),
        P("Seçim", "select", [SP("select"), S("edit.selectAll"), select_filter(True)],
          overflow=["edit.deselect", "edit.invertSelection", "edit.previousSelection", "edit.cycleSelection",
            "edit.browseScene", "edit.autoSelect"]),
        P("Dönüştür", "move", [L("tool.move"), L("tool.copy"), L("tool.rotate"), S("tool.scale"), S("tool.mirror"),
            S("tool.stretch"), S("tool.align")], overflow=["tool.alignDistribute", "tool.copyBase"]),
        P("Dizi", "array", [SP("array", "large"), S("tool.arrayEdit")]),
        P("Kenar", "offset", [L("tool.offset"), SP("trim", "large"), SP("extend"), S("tool.break"), SP("split"),
            S("tool.lengthen")], overflow=["tool.edgeShift", "tool.continue", "tool.reshape"]),
        P("Köşe", "fillet", [SP("corner", "large"), S("tool.vertex"), S("tool.curveEdit")]),
        P("Nesne", "join", [S("tool.join"), S("tool.explode"), S("tool.reverse"), S("tool.readable"),
            S("tool.matchProperties"), S("tool.simplify")]),
        P("Kot ve sıra", "setElevation", [SP("setElevation"), S("edit.bringToFront"), S("edit.sendToBack")],
          overflow=["tool.drawOrderAbove", "tool.drawOrderUnder", "edit.textsToFront", "edit.hatchesToBack"]),
    ]),
    T("arch", "Mimari", [
        # M15 (docs/adr/8015): a plan's six main tools large, each family one button with its ways under ▾: Duvar ▾,
        # Oda (docs/adr/8021), Kapı, Pencere, Mahal ▾ and Donatı ▾. At most 30
        # buttons show (DESIGN.md §7.3.1); the seldom used wait under their panel's ▾.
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
            # Kiriş ▾ holds the footings too (docs/adr/8172): pad and strip a beam's role, the raft a slab's; the
            # foundations together, and the tab has its 30 buttons (DESIGN.md §7.3.1).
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
            # Rampa under Merdiven ▾ (docs/adr/8044 §4): the ways up together, one family in the code
            # too (FlightTool); its button went to Çatı, the tab's 30th.
            ]}, {"key": "archStairs", "size": "small", "split": [
                {"command": "tool.stair", "title": "Merdiven", "label": "Merdiven"},
                {"command": "tool.stairCurved", "title": "Merdiven", "label": "Döner merdiven"},
                {"command": "tool.ramp", "title": "Merdiven", "label": "Rampa"},
                {"command": "tool.railing", "title": "Merdiven", "label": "Korkuluk"},
            ]}]),
        # Döşeme (docs/adr/0722) beside the rooms it covers. Renk planı (docs/adr/8176) with the rooms it fills: each
        # scheme on, and off again when chosen again (Kapalı by its name), and the legend; the tab has its 30 buttons.
        P("Mahal", "space", [{"key": "archSpaces", "size": "large", "split": [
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
            ]}]),
        # What a plan furnishes: the kitchen's cabinets (Mutfak) and the blocks' library (Kitaplık).
        P("Donatı", "casework", [{"key": "archFixtures", "size": "large", "split": [
                {"command": "tool.casework", "title": "Donatı", "label": "Mutfak"},
                {"command": "block.library", "title": "Donatı", "label": "Kitaplık"},
            ]}]),
        # A panel's icon is its first command's (DESIGN.md §6): Düzenle had Duvar's (docs/adr/8016).
        P("Düzenle", "wallJoins", [S("tool.wallJoins"), S("tool.wallSplit"), S("tool.openingMove"),
            S("tool.spaceSplit"), S("tool.gridNumber"), S("tool.openingNumber")],
          overflow=["tool.spaceRebound", "tool.spaceSources", "tool.openingArray", "tool.wallShift", "tool.spaceNumber",
            "tool.wallJoin", "tool.wallExtend", "tool.wallTrim", "tool.wallFlip", "tool.wallRestyle",
            "tool.openingFlip", "arch.spaceMerge", "tool.spaceFloor", "tool.spaceCeiling", "tool.ceilingDevice"]),
        # Duvar ölçüleri and İç ölçü zinciri (docs/adr/0711) share one large split; Etiket ▾ holds Hepsini etiketle,
        # İşaret ▾ (docs/adr/0721) is a small split, Malzeme lejandı with the schedules.
        # Ölçü ▾ small since Oda took the sixth large place (docs/adr/8021; ADV-09's Duvar, Oda, Kapı, Pencere, Mahal,
        # Donatı).
        P("Belgele", "wallDimensions", [{"key": "archDimensions", "size": "small", "split": [
                # Planı ölçülendir first (docs/adr/8026): the whole plan in one command.
                {"command": "tool.planDimensions", "title": "Ölçü", "label": "Planı ölçülendir"},
                {"command": "tool.wallDimensions", "title": "Ölçü", "label": "Duvar ölçüleri"},
                {"command": "tool.interiorDimensions", "title": "Ölçü", "label": "İç ölçü zinciri"},
            ]}, {"key": "archTags", "size": "small", "split": [
                {"command": "tool.tag", "title": "Etiket", "label": "Etiket"},
                {"command": "tool.tagAll", "title": "Etiket", "label": "Hepsini etiketle"},
                # Doğrama kodları (docs/adr/8028): the openings' joinery codes and their tags, code over 90/210.
                {"command": "tool.openingCodes", "title": "Etiket", "label": "Doğrama kodları"},
                # Doğrama listesi (docs/adr/8038): the codes' list with the types' elevations.
                {"command": "tool.joineryList", "title": "Etiket", "label": "Doğrama listesi"},
            ]},
            # Metraj ▾ (docs/adr/8029): the quantities and the metrekare cetveli, the regulation's areas storey by
            # storey; Çizelge ▾ holds six already (DESIGN.md §7.3.1). Emsal ve TAKS tablosu (docs/adr/8030) beside
            # them: the areas against the parcel's zoning.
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
                # Mahal listesi (docs/adr/8038): PAİY 57(29)'s list, storey by storey, in the place of the finishes
                # schedule, whose columns it has (a menu holds six, DESIGN.md §7.3.1); Mahal kaplama çizelgesi stays the
                # Çizelge tool's Tür and the command search's.
                {"command": "tool.scheduleRoomList", "title": "Çizelge", "label": "Mahal listesi"},
                {"command": "tool.scheduleFixtures", "title": "Çizelge", "label": "Donatı çizelgesi"},
                {"command": "tool.scheduleUnits", "title": "Çizelge", "label": "Bölüm çizelgesi"},
                {"command": "tool.materialLegend", "title": "Çizelge", "label": "Malzeme lejandı"},
            ]}, {"key": "archMarks", "size": "small", "split": [
                {"command": "tool.viewSection", "title": "İşaret", "label": "Kesit"},
                # Kesit çıkar (docs/adr/8042) right under the mark it is drawn from: the section itself, not a mark;
                # the Mimari tab holds 30 buttons at most, so no family of its own.
                {"command": "tool.sectionDraw", "title": "İşaret", "label": "Kesit çıkar"},
                {"command": "tool.viewElevation", "title": "İşaret", "label": "Görünüş"},
                # Görünüş çıkar (docs/adr/8043) under the elevation mark, as Kesit çıkar under the section mark: six
                # entries, a menu's most (DESIGN.md §7.3.1).
                {"command": "tool.facadeDraw", "title": "İşaret", "label": "Görünüş çıkar"},
                {"command": "tool.viewDetail", "title": "İşaret", "label": "Detay"},
                {"command": "tool.northArrow", "title": "İşaret", "label": "Kuzey oku"},
            ]}],
          # Oda iç görünüşü (docs/adr/0799) beside Başvurular under ▾, not in İşaret ▾: a derived drawing is not a mark.
          # Revizyon işaretle and Revizyon listesi (docs/adr/0721) under ▾ too: a revision comes once a set is issued.
          overflow=["arch.tagsCheck", "arch.wallJoinCheck", "arch.viewRefs", "tool.roomElevation",
                    "tool.revisionMark", "arch.revisionList"]),
        # Kat ▾: the storey shown and how the others show (the status bar's Kat cell, docs/adr/8011); Mimari ayarları
        # beside it holds the storeys themselves.
        P("Proje", "archSettings", [M("Kat", [("", ["view.levels.up", "view.levels.down"]),
                ("Kat görünümü", ["view.levels.all", "view.levels.active", "view.levels.below"])]),
            M("Tadilat", [("", ["arch.phase.all", "arch.phase.existing", "arch.phase.demolition", "arch.phase.proposed",
                                  "arch.phase.renovation"]),
                             # Mimarlar Odası's legend (docs/adr/8039 §5).
                             ("", ["tool.renovationLegend"])]),
            S("arch.audit"), S("scene3d.view"), S("arch.settings"), S("arch.wallStyles")],
          # Program, Şablon, Kapı ve pencere tipleri (docs/adr/0772), Oda modülleri (docs/adr/0775), Malzemeler
          # (docs/adr/0785) and Tasarım seçenekleri (docs/adr/0788) under ▾. Kırpma çerçevesi (docs/adr/0789 §2) beside
          # the navigator: a view's area edited on the model.
          # Parsel ve bahçe mesafeleri (docs/adr/8032) beside Program: the site plan's parcel, the project's as the
          # program is. Arazi zemini and Zemin kotu (docs/adr/8174) after it: the site's grounds and their levels;
          # Gölge (docs/adr/8177) the building's shadow on them. Kütle (docs/adr/8178) beside the parcel: the design's
          # volume weighed against it before its walls are drawn.
          # Kaçış yolları (docs/adr/8035 §2) beside them: the fire rules' walks drawn on the storey.
          # Ruhsat takımı (docs/adr/8037) shown beside Denetim: the set the audit's drawing is delivered as.
          # Model kalite kontrol formu (docs/adr/8047 §10) beside Ruhsat takımı: the digital submission's form.
          # Dijital proje kuralları (docs/adr/8062) after it: the regulation's rules the form and the set are held to.
          # Ruhsat takımı and the IFC viewer lead the ▾ (3B görünüm took Ruhsat takımı's button); the deliveries,
          # underlays, model comparison, BCF issues and the review package (B16–B20) follow the quality form.
          overflow=["arch.permitSet", "ifc.view", "arch.program", "tool.siteParcel", "tool.mass", "tool.siteGround",
                    "tool.groundLevel", "tool.sunShadow", "tool.escapeRoutes", "tool.walkRoute", "arch.template", "arch.sheetSet", "arch.qualityForm",
                    "arch.deliveries",
                    "arch.underlays", "arch.ifcCompare", "arch.bcfIssues", "arch.reviewPackage", "arch.digitalRules",
                    "arch.navigator", "tool.viewCrop", "arch.openingTypes", "arch.elementTypes", "arch.materials",
                    "arch.modules", "tool.modulePlace", "arch.options"]),
    ], works=ARCHITECTURE),
    view_tab(True),
    T("manage", "Yönet", [
        P("Stiller", "styles", [L("style.manager"), S("style.layerStyle"), S("lineTypes.manage"),
            S("hatchPatterns.manage"), S("style.legend")],
          overflow=["style.svgEditor", "style.assign", "style.clearSymbol"]),
        # The drawing standard is an office's (Mimari ofis, A-DUVAR …; docs/adr/0312, 0802): KentOS Mimari's alone.
        P("Standart", "standardsCheck", [S("standards.check", ARCHITECTURE), S("standards.apply", ARCHITECTURE),
            S("layer.impact")]),
        P("Temizlik", "cleanup", [S("cad.inspect"), S("tool.cleanup"), S("tool.audit"), S("layer.purge")]),
        # A layer's typed fields, attribute table, statistics, forms and sources are a map's data (docs/adr/0802); a
        # building's data is its objects' own. Charts are CBS's (Veri › Tablo).
        P("Veri", "featureTable", [S("data.featureTable", MAP), S("layer.fields", MAP), S("data.statistics", MAP),
            S("data.compare"), S("data.search")],
          overflow=[W("data.forms", MAP), W("data.formOpen", MAP), W("data.formEdit", MAP), W("data.relations", MAP),
            W("data.joinViews", MAP),
            W("data.formAudit", MAP), "data.unmark", W("data.sources", MAP)]),
        # İşlemler's toolbox and models are a map's (docs/adr/0802): a building keeps İfadeyle seç and Konuma göre seç.
        P("Otomasyon", "terminal", [L("python.console"), S("commandline.focus"), S("processing.toolbox", MAP),
            S("processing.newModel", MAP)]),
        P("Kısıtlar", "constraint", [L("tool.constraint"), S("constraint.show"), S("constraint.parameters")],
          overflow=["constraint.relaxNext"]),
        P("GIS", "exportGis", [S("file.export.gis"), S("gis.derivation")], works=MAP),
    ]),
    extensions_tab(),
    output_tab(True),
]

# ── CBS ──────────────────────────────────────────────────────────────────
GIS = [
    file_tab(False),
    T("map", "Harita", [
        # Katmana sığdır first in Gezinme ▾ (docs/adr/9343): scattered data framed by its layer, the panels beside
        # kept open at 1440 px.
        P("Gezinme", "zoomExtents", [L("view.zoomExtents"), S("tool.pan"), S("tool.zoomWindow"),
            S("view.zoomSelection"), S("view.previous"), S("view.next")],
          overflow=["view.zoomLayer", "view.zoomIn", "view.zoomOut", "view.extentCheck"]),
        P("Katman ekle", "layerAdd", [ADD_DATA, BASEMAPS, S("service.add"), S("service.feed"), S("source.postgis")],
          overflow=["service.info", "service.connections", "raster.stac", "raster.mosaic", "raster.gpkgRead"]),
        P("Seçim", "select", [SP("select", "large"), S("processing.run.selection.byExpression"),
            S("processing.run.selection.byLocation"), S("edit.selectAll"), S("edit.deselect"), S("edit.autoSelect"),
            select_filter(False)],
          overflow=["edit.invertSelection", "edit.previousSelection", "edit.cycleSelection", "edit.browseScene"]),
        P("Sorgu", "identify", [L("tool.identify"), S("tool.measure"), S("tool.area"), S("crs.query"),
            S("tool.measureAngle"), S("address.search")], overflow=["tool.stationOffset"]),
        P("Etiket", "layerLabels", [L("layer.labels"), S("tool.labelMove"), S("tool.labelPin"), S("tool.labelHide")],
          overflow=["tool.labelRotate", "view.pinnedLabels", "view.unplacedLabels", "tool.labelsToText"]),
        P("Koordinat sistemi", "crs", [S("crs.set"), S("crs.transform"), S("view.mapCrs")],
          launcher=toCmd("crs.set", "Proje ayarları: koordinat sistemi")),
    ]),
    # Parsel oluştur and Plan yolu are KentOS Harita's drafting (docs/adr/0802): a CBS parcel is a Kapalı alan with
    # its layer's form. A layer's four kinds of object are drawn with four large tools (docs/adr/9300 §3).
    T("edit", "Düzenle", [
        # A data layer's edit session (docs/adr/9301): the active layer's opened and closed, every edited layer's changes
        # saved, let go or looked at; no more in the layer's right-click menu. Kept: in a narrow window (1100 px) Oluştur's
        # tools go small and named before the session's button folds, since nothing is drawn on a closed layer.
        P("Düzenleme", "edit", [L("layer.edit"), S("layer.editSave"), S("layer.editRollback"), S("layer.editReview")],
          keep=True),
        P("Oluştur", "line", [L("tool.point"), L("tool.line"), L("tool.polyline"), L("tool.polygon"), SP("circle"),
            SP("rectangle"), S("tool.adjoin"), S("tool.text")],
          overflow=["tool.arc", "tool.ellipse", "tool.spline", "tool.vertexPoints", "tool.divide", "tool.pointsBetween",
            "tool.intersectPoint", "tool.centerline", "tool.sector", "tool.rangeRings", "tool.fourthCorner"], keep=True),
        P("Değiştir", "move", [S("tool.move"), S("tool.rotate"), SP("trim"), S("tool.vertex"), S("tool.reshape"),
            S("tool.break"), S("tool.offset"), S("tool.join"), S("tool.erase")],
          # Kısıt is CAD's (docs/adr/0802): CBS shows neither the marks nor Parametreler.
          overflow=["tool.copy", "tool.scale", "tool.mirror", "tool.stretch", "tool.extend", "tool.explode",
            "tool.reverse", "tool.lengthen", "tool.continue", "tool.edgeShift", "tool.align", "tool.alignDistribute",
            "tool.simplify", "tool.matchProperties", "tool.setElevation", "tool.curveEdit",
            "edit.bringToFront", "edit.sendToBack", "edit.paste", "edit.cut", "edit.copy", "edit.pasteOriginal"],
          keep=True),
        P("Alan işlemleri", "areaUnion", [S("tool.areaUnion"), S("tool.areaSplit"), S("tool.areaSubtract")],
          overflow=["tool.areaIntersect", "tool.boundary", "tool.polygonize", "tool.partsJoin", "tool.partsSplit",
            "tool.holeAdd", "tool.holeRemove", "tool.holeFill", "tool.toArea", "tool.toPolyline"]),
        P("Şablonlar", "templates", [B("templates")], launcher=toCmd("template.panel", "Şablonlar paneli")),
        # Katmanlar last (the owner's word of 24 November 2026: “katmanları en sağa taşı”): the drawing tools stand right
        # after the session's; in a narrow window it is the first panel to fold into its named button.
        P("Katmanlar", "layers", [B("layers")], overflow=LAYER_OVERFLOW,
          launcher=toCmd("style.layerStyle", "Katman stili…")),
    ]),
    T("data", "Veri", [
        P("Katman", "layerAdd", [NEW_LAYER, S("layer.newGroup"), S("layer.fields"), S("style.layerStyle"),
            S("layer.filter"), S("layer.crs")],
          overflow=["layer.filterFromSelection", "layer.filterClear", "layer.reproject", "layer.showAll",
            "layer.info", "layer.dataset", "file.import.maplibre", "file.export.maplibre"]),
        P("Tablo", "featureTable", [L("data.featureTable"), S("data.statistics"), S("data.chart")],
          overflow=["readjustment.distribute", "chart.bar", "chart.pie", "chart.histogram", "chart.box", "chart.scatter", "chart.line"]),
        P("Form", "forms", [S("data.forms"), S("data.formOpen"), S("data.formEdit"), S("data.relations")],
          overflow=["data.joinViews", "data.formAudit", "data.tableStyles", "data.subtypes", "data.contingents",
            "data.layerRules", "data.layerIndexes", "data.domains", "data.duplicate"]),
        # A CBS project's data is its tables (docs/adr/9196 §2): a table is added as a data layer, never bound; the
        # bound layer's own commands stay for a bound layer a project already has.
        P("Kaynak", "sourceLinked", [S("data.sources"), S("source.write"), S("source.read"), S("source.status")],
          overflow=["source.reconcile", "source.relink", "source.unlink", "source.writeTogether", "raster.gpkgWrite"]),
        P("Topoloji", "topologyCheck", [S("draft.topology"), S("topology.check"), S("topology.rules"),
            M("Çakışma", [("", ["draft.overlap.allow", "draft.overlap.layer", "draft.overlap.layers"])])],
          overflow=["draft.topologyPoints", "tool.topology", "topology.cleanReport"]),
        P("Ekler", "attachment", [S("attachment.add"), S("attachment.addLink"), S("layer.info")]),
        # A project's hatch patterns serve CAD's hatch objects (docs/adr/0802); CBS fills areas by a layer's symbol. A
        # CBS project's standard is its data profile; the drawing standard (Mimari ofis) is KentOS Mimari's.
        # Denetim: the data standard and the plan's and parcels' checks; Parsel alan denetimi beside the zoning check
        # (the second round's T15, docs/adr/9348), a parcel tool rather than a check of a table's fields.
        P("Denetim", "standardsCheck", [S("profile.window"), S("map.catalogReport"), S("zoning.check"),
            S("parcels.check")],
          overflow=["lineTypes.manage", "layer.impact"]),
        P("Stil", "styles", [L("style.manager"), S("data.search"), S("data.unmark")],
          overflow=["style.svgEditor", "style.assign", "style.clearSymbol"]),
    ]),
    T("analysis", "Analiz", [
        P("İşlemler", "processing", [L("processing.toolbox"), S("processing.newModel"), S("processing.history")]),
        P("Ağ analizi", "networks", [S("network.manage"), S("tool.netRoute"), S("tool.netServiceArea"),
            S("tool.netTrace")], overflow=["pipes.check", "network.subnetworks", "linearRef.eventLinks"]),
        # A point cloud's own tools are its contextual tab's (ctx.pointcloud).
        P("Arazi", "contours", [S("tool.spot"), S("tool.readElevation"), S("mesh.query")]),
        P("Zaman ve senaryo", "timeSlider", [S("time.slider"), S("time.layer"), S("scenario.create"),
            S("scenario.compare"), S("scenario.impact"), S("data.compare")],
          overflow=["time.sensors", "tool.timeVersion", "tool.timeEnd", "time.compare", "scenario.show",
            "scenario.base", "scenario.apply"]),
        P("Adres", "addressSearch", [S("address.reverse"), S("address.data")],
          overflow=["address.compare", "address.providers"]),
        P("Otomasyon", "terminal", [L("python.console"), S("commandline.focus")]),
    ]),
    survey_tab(False),
    view_tab(False),
    extensions_tab(),
    output_tab(False),
]

# ── Contextual tabs: the selection's family (docs/adr/0622 §4) ──────────
def pr(i): return "processing.run." + i
SEL = P("Seçim", "select", [S("view.zoomSelection"), S("edit.deselect"), S("edit.invertSelection")],
    overflow=["tool.selectSimilar", "edit.previousSelection", "file.saveSelection"])

def edit_panel(extra=()):
    return P("Düzenle", "move", [L("tool.move"), S("tool.copy"), S("tool.rotate"), S("tool.scale"), S("tool.mirror"),
        S("tool.erase")] + list(extra))

# Harita işi: a map's work taken from its source and released (a CAD map's selection).
MAP_WORK = P("Harita işi", "workSource", [S("map.workSource"), S("map.workRelease")], works=MAP, modes=IN_CAD)
# A selection's tools by its objects' role in the project (MAP-01, docs/adr/2480): a zoning plan's areas, a surface's
# points and lines, a network's points and lines.
def zoning(): return P("İmar", "zoningCheck", [L("zoning.check"), S("scenario.impact")], works=MAP, modes=IN_CAD,
    roles=["zoning"])
def surface(): return P("Yüzey", "terrainSurface", [L("terrain.surfaces"), S("terrain.sheetContours"),
    S("terrain.analysis")], works=MAP_ROAD, modes=IN_CAD, roles=["surface"])
def utility(): return P("Altyapı", "pipesCheck", [L("pipes.check")], works=MAP_ROAD, modes=IN_CAD, roles=["network"])
# A project type and its values for columns, beams, slabs, roofs, railings and stairs (B21, docs/adr/8106).
def element_types(): return P("Tip", "elementTypes", [L("arch.elementTypes"), S("arch.elementTypeFrom"),
    S("arch.elementSameType")])
CONTEXTUAL = [
    {"id": "selection", "label": "Seçim", "kinds": ["*"], "panels": [
        P("Seçim", "select", [B("selection")]),
        P("Dönüştür", "move", [L("tool.move"), L("tool.copy"), L("tool.rotate"), S("tool.scale"), S("tool.mirror"),
            S("tool.stretch"), S("tool.align")], overflow=["tool.alignDistribute"]),
        P("Nesne", "join", [S("tool.erase"), S("tool.explode"), S("tool.join"), S("tool.matchProperties"),
            S("tool.copyToLayer"), S("tool.setElevation")]),
        P("Çizim sırası", "bringToFront", [S("edit.bringToFront"), S("edit.sendToBack")]),
        P("Sembol", "symbolAssign", [S("style.assign"), S("style.clearSymbol")]),
        # A layer's filter is a map's (docs/adr/0802).
        P("Seçilenler", "select", [S("tool.selectSimilar"), S("file.saveSelection"),
            S("layer.filterFromSelection", MAP)]),
        zoning(),
        MAP_WORK,
    ]},
    {"id": "ctx.point", "label": "Nokta", "kinds": ["point"], "panels": [
        SEL,
        edit_panel([S("tool.setElevation"), S("tool.matchProperties")]),
        # Koordinat yaz and Cihaza gönder are KentOS Harita's drafting and survey (docs/adr/0802), not a CBS selection's.
        P("Nokta", "point", [L("point.editor"), S("tool.coordinateLabel", modes=IN_CAD), S("field.send", modes=IN_CAD),
            S("tool.copyToLayer")]),
        # Kernel density, spatial statistics, the proximity tools, Voronoi, the concave hull and the geostatistical
        # surfaces (Kriging, Spline, Doğal komşu) are CBS analysis (docs/adr/0802); a map keeps Delaunay, the bounding
        # geometry, TIN and IDW for its terrain.
        P("İşlemler", "processing", [
            M("Üret", [("", [pr("generate.delaunay")]), ("", [pr("generate.voronoi")], (), IN_GIS),
                ("", [pr("generate.bounding")]), ("", [pr("generate.concaveHull")], (), IN_GIS),
                ("", [pr("convert.pointsToPath")])], size='large'),
            M("İnterpolasyon", [("", [pr("interpolation.idw")]),
                ("", [pr("interpolation.naturalNeighbor"), pr("interpolation.spline"), pr("interpolation.kriging")], (),
                 IN_GIS),
                ("", [pr("interpolation.tin")]), ("", [pr("density.kernel")], (), IN_GIS)], size='large'),
            M("İstatistik", [("Merkez ve dağılım", [pr("stats.meanCenter"), pr("stats.medianCenter"),
                pr("stats.standardDistance"), pr("stats.directionalDistribution")]),
                ("Desen ve küme", [pr("stats.nearestNeighbor"), pr("stats.moransI"), pr("stats.hotSpot"),
                pr("stats.localMoran"), pr("stats.dbscan"), pr("stats.dbscanSweep"), pr("stats.kMeans")])],
              size='large', modes=IN_GIS),
            M("Yakınlık", [("", [pr("proximity.nearest"), pr("proximity.matrix"), pr("proximity.hub"),
                pr("proximity.shortestLine")], (), IN_GIS), ("", [pr("attributes.fromEnclosing")])], size='large'),
        ]),
        surface(),
        utility(),
        MAP_WORK,
    ]},
    {"id": "ctx.line", "label": "Çizgi", "kinds": ["line", "polyline", "arc", "spline", "nurbs", "xline", "ray"],
     "panels": [
        SEL,
        edit_panel([S("tool.stretch")]),
        P("Kenar", "offset", [L("tool.offset"), SP("trim"), SP("extend"), S("tool.break"), SP("split"),
            S("tool.lengthen"), S("tool.join"), S("tool.reverse")],
          overflow=["tool.continue", "tool.reshape", "tool.edgeShift"]),
        P("Köşe", "fillet", [SP("corner"), S("tool.vertex"), S("tool.curveEdit"), S("tool.simplify"),
            S("tool.setElevation"), S("tool.grade", MAP_ROAD, IN_CAD)]),
        # Survey points at the corners and a route's chainage (Km yaz) are a map's (docs/adr/0802); Km yaz is CAD
        # drafting, a CBS route has Doğrusal referans.
        P("Dönüştür", "conversion", [S("tool.toArea"), S("tool.vertexPoints", MAP_ROAD), S("tool.divide"),
            S("tool.stationLabels", MAP_ROAD, IN_CAD), SP("textAlong")]),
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
        edit_panel([S("tool.stretch")]),
        P("Kenar ve köşe", "offset", [S("tool.offset"), S("tool.edgeShift"), S("tool.reshape"), S("tool.vertex"),
            SP("corner"), S("tool.setElevation"), S("tool.grade", MAP_ROAD, IN_CAD)]),
        P("Alan", "areaUnion", [L("tool.areaUnion"), S("tool.areaSubtract"), S("tool.areaIntersect"),
            S("tool.areaSplit"), S("tool.partsJoin"), S("tool.partsSplit")],
          overflow=["tool.holeAdd", "tool.holeRemove", "tool.holeFill", "tool.toPolyline"]),
        # A parcel's corner coordinates, edge lengths and sheet are a map's (docs/adr/0802); Köşelere koordinat yaz and
        # Çoklu tara are CAD drafting, a CBS area is filled by its layer's symbol: the panel is CAD's.
        P("Yaz ve tara", "coordinateLabel", [S("tool.coordinateVertices", MAP), S("map.edgeLengths", MAP),
            S("tool.hatchSelected")], overflow=[W("processing.model.builtin.parcelSheet", MAP)], modes=IN_CAD),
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
        edit_panel(),
        # The project's text styles are CAD's (docs/adr/0183, 0802): a CBS text takes its layer's look.
        P("Yazı", "text", [S("text.findReplace"), S("tool.readable"), S("text.combine"), S("text.split"),
            S("text.number"), S("style.textStyles", modes=IN_CAD)],
          overflow=["text.fieldInsert", "text.fieldsUpdate", "text.check", "text.fonts"]),
        P("Eğri boyunca", "textAlong", [SP("textAlong")]),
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
            S("tool.dimensionReassociate"), S("style.dimensionStyles")]),
        P("Ölçek", "annotationMake", [S("annotation.make"), S("annotation.unmake"), S("tool.annotativePlace")]),
    ]},
    {"id": "ctx.leader", "label": "Kılavuz", "kinds": ["leader"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Kılavuz", "leader", [S("leader.addArm"), S("leader.removeArm"), S("leader.align"), S("leader.collect"),
            S("leader.blocks"), S("leader.styles")]),
        P("Ölçek", "annotationMake", [S("annotation.make"), S("annotation.unmake"), S("tool.annotativePlace")]),
    ]},
    {"id": "ctx.hatch", "label": "Tarama", "kinds": ["hatch"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Tarama", "hatch", [L("tool.hatchEdit"), S("cad.inspect"), S("edit.hatchesToBack"), S("hatchPatterns.manage")]),
    ]},
    # Blocks are CAD's (docs/adr/0802: “blok GIS içinde olmasa da olur”): a CBS selection of inserts takes Seçim.
    {"id": "ctx.block", "label": "Blok", "kinds": ["insert"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Blok", "blockInsert", [L("block.edit"), S("tool.explode"), S("block.attributes"), S("block.sync"),
            S("block.freeze"), S("block.card"), S("tool.xclip"), S("block.panel")]),
        P("Çizim sırası", "bringToFront", [S("edit.bringToFront"), S("edit.sendToBack")]),
    ]},
    {"id": "ctx.table", "label": "Tablo", "kinds": ["table"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Tablo", "table", [L("table.edit"), S("table.update"), S("table.link"), S("table.export"), S("table.blockSchedule"), S("style.tableStyles")]),
    ]},
    {"id": "ctx.image", "label": "Resim", "kinds": ["image"], "modes": ["cad"], "panels": [
        SEL,
        edit_panel(),
        P("Resim", "imageInsert", [L("tool.imageClip"), S("edit.sendToBack"), S("edit.bringToFront")]),
    ]},
    # A raster's look, its fitting and analysis are a map's (docs/adr/0802): KentOS Mimari adds no raster. A map keeps
    # its terrain (eğim, bakı, gölgeli ve renkli kabartma, eş yükselti), a mosaic, a clip and a resampling, and its
    # scanned sheet's tools; the other surface analyses, hydrology, distance and cost, map algebra, raster statistics,
    # suitability, remote sensing and the multidimensional tools are CBS analysis. A map keeps Bant birleştir for its
    # scenes' bands.
    {"id": "ctx.raster", "label": "Raster", "kinds": ["raster"], "panels": [
        SEL,
        P("Raster", "rasterAdd", [L("raster.style"), S("raster.georef"), S("raster.accuracy"), S("raster.compare"),
            S("raster.seamlines"), S(pr("raster.cog")), S("raster.gpkgWrite"),
            S("raster.mosaic")], works=MAP_ROAD),
        P("Yüzey", "aspect", [
            M("Yüzey analizi", [("", [pr("surface.slope"), pr("surface.aspect"), pr("surface.hillshade"),
                pr("surface.colorRelief"), pr("surface.contours")]),
                ("", [pr("surface.curvature"), pr("surface.ruggedness"), pr("surface.insolation")], (), IN_GIS)],
              size='large'),
            M("Hidroloji", [("", [pr("hydrology.fill"), pr("hydrology.flowDirection"), pr("hydrology.flowAccumulation"),
                pr("hydrology.wetness"), pr("hydrology.pourPoint"), pr("hydrology.watershed"), pr("hydrology.basins"),
                pr("hydrology.streams")])], size='large', works=ROAD),
            # A road's drainage and its route's first study (Netpro's Koridor analizi, plan/road.md ROAD-ALIGN-13):
            # CBS's and KentOS Yol's, not a map's.
            M("Uzaklık ve maliyet", [("", [pr("distance.euclidean"), pr("distance.cost"), pr("distance.path"),
                pr("distance.corridor")])], size='large', works=ROAD),
        ], works=MAP_ROAD),
        P("Raster işlemleri", "clipRaster", [
            M("Hesap", [("", [pr("raster.calculator"), pr("raster.reclassify")], (), IN_GIS),
                ("", [pr("raster.clipByMask"), pr("raster.mosaic"), pr("raster.resample")])], size='large'),
            M("İstatistik", [("", [pr("raster.zonalStatistics"), pr("raster.histogram"), pr("raster.cellStatistics"),
                pr("raster.focalStatistics")])], size='large', modes=IN_GIS),
            M("Vektöre", [("", [pr("raster.toPolygons")]), ("", [pr("raster.toLines"), pr("raster.toPoints")], (), IN_GIS),
                ("", [pr("scan.captureLine"), pr("scan.closeArea"), pr("scan.contourElevations")])], size='large'),
        ], works=MAP_ROAD),
        P("Uygulamalar", "weightedOverlay", [
            M("Uygunluk", [("", [pr("suitability.weightedOverlay"), pr("suitability.weightedSum"),
                pr("suitability.fuzzyMembership"), pr("suitability.fuzzyOverlay"), pr("suitability.pairwise"),
                pr("suitability.roc")])], size='large', modes=IN_GIS),
            M("Uzaktan algılama", [("", [pr("remote.index"), pr("remote.supervised"), pr("remote.unsupervised"),
                pr("remote.accuracy"), pr("remote.change"), pr("remote.qaMask"), pr("remote.pansharpen")], (), IN_GIS),
                ("", [pr("remote.composite")]), ("", [pr("remote.split")], (), IN_GIS)], size='large'),
            M("Çok boyutlu", [("", [pr("multidim.profile"), pr("multidim.series"), pr("multidim.meshCalculator"),
                "mesh.query"])], size='large', modes=IN_GIS),
        ], works=MAP),
        MAP_WORK,
    ]},
    {"id": "ctx.pointcloud", "label": "Nokta bulutu", "kinds": ["pointcloud"], "panels": [
        SEL,
        P("Nokta bulutu", "pointCloudAdd", [L("pointcloud.style"), S("pointcloud.query"), S("pointcloud.profile"),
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
        P("Duvar", "wallShift", [L("tool.wallShift"), S("tool.wallJoins"), S("tool.wallSplit"), S("tool.wallJoin"),
            S("tool.wallExtend"), S("tool.wallTrim"), S("tool.wallFlip"), S("view.properties")]),
        P("Stil", "wallRestyle", [S("tool.wallRestyle"), S("arch.wallStyles"), S("arch.materials")]),
        P("Bağ", "constraintShow", [S("constraint.show"), S("constraint.relaxNext")]),
        P("Açıklık", "door", [S("tool.door"), S("tool.window"), OPENINGS]),
        P("Belgele", "wallDimensions", [L("tool.wallDimensions"), S("tool.tag"), S("arch.wallJoinCheck")]),
    ]},
    {"id": "ctx.opening", "label": "Açıklık", "kinds": ["opening"], "modes": ["cad"], "panels": [
        SEL,
        P("Düzenle", "move", [S("tool.copy"), S("tool.erase")]),
        P("Açıklık", "door", [L("view.properties"), S("tool.openingMove"), S("tool.openingFlip"), S("tool.openingNumber"), S("tool.openingArray"), S("tool.tag"),
            S("tool.scheduleOpenings")]),
        # Its type (docs/adr/0772 §1, §4): the types' window, the same type selected, the type left, given, taken back.
        P("Tip", "openingTypes", [L("arch.openingTypes"), S("arch.openingSameType"), S("arch.openingDetach"),
            S("arch.openingPush"), S("arch.openingReset")]),
    ]},
    {"id": "ctx.space", "label": "Mahal", "kinds": ["space"], "modes": ["cad"], "panels": [
        SEL,
        P("Düzenle", "move", [S("tool.move"), S("tool.erase")]),
        # The room's own edits (the right click's first section, docs/adr/8017), its finishes, its documents: eleven
        # buttons in one panel read "Döşeme" for the floor pattern and "Mahal" for the room schedule.
        P("Mahal", "space", [L("view.properties"), S("tool.spaceSplit"), S("tool.spaceRebound"), S("tool.spaceSources"),
            S("tool.spaceNumber"), S("arch.spaceMerge")]),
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
