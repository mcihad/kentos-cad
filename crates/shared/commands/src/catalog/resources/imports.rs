//! The catalog's descriptors of data sources and what is made from them: sources, derivations, processing,
//! imports, topology and addresses.

use super::*;
use serde_json::json;

// A PDF page into the drawing (docs/adr/0352), held together by fixtures/commands/v1/file.import.pdf.json.
pub(super) fn file_import_pdf() -> CommandDescriptor {
    CommandDescriptor {
        title: "PDF içe aktar".into(),
        summary: "path'teki PDF'in bir sayfasının (page, varsayılan 1) çizgilerini, dolgularını ve yazılarını açık çizimin kendi nesneleri olarak alır: çizgi çizgi ya da çoklu çizgi (renk, kâğıttaki kalınlık, kesik), dolgu alan (beyaz dolgu kâğıt sayılır, alınmaz), yazı yazı (yer, yükseklik, dönüş, renk). strokes, fills, texts hangilerinin alınacağını seçer. \
                  Kâğıt ölçüsü scale ile çizime büyür (1:scale; kâğıdın bir metresi çizimin scale metresi), sayfanın sol alt köşesi at'e gelir. region (sayfanın sol alt köşesinden milimetre) yalnız bütün noktaları içinde kalan parçaları ve başı içinde kalan yazıları alır. \
                  Eğriler curves polyline ile tolerance (kâğıtta mm, varsayılan 0,01) içinde çoklu çizgi, nurbs ile kesin üçüncü dereceden NURBS eğrisi olur (aradaki düz kenarlar çizgi). Sayfanın isteğe bağlı içerik grupları katmandır (hiçbirinde olmayan “PDF”); skipLayers onları dışarıda bırakır, layers var olan katmana yönlendirir, yoksa aynı adlı katmana, o da yoksa dosyanın adındaki gruba yeni katman. \
                  PDF yazdırılanı taşır, çizimi değil: ölçü, kılavuz ve tablo çizgileri ve yazılarıyla gelir; resimler, gölgelemeler ve okunamayan harfler alınmaz (import_losses). Bütün alınanlar tek geri alma adımıdır (“PDF: ad.pdf”); plan dosyayı okur, kutuyu, katmanları ve kayıpları verir, hiçbir şey yazmaz."
            .into(),
        aliases: vec!["pdfin".into(), "pdfimport".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Mimarın 1:50 basılmış planı".into(),
                input: json!({ "path": "/proje/kat-plani.pdf", "scale": 50, "curves": "nurbs" }),
                output: None,
            },
            CommandExample {
                title: "İkinci sayfanın yalnız sol yarısı, yazılar olmadan".into(),
                input: json!({ "path": "/proje/paftalar.pdf", "page": 2, "texts": false,
                               "region": { "a": { "x": 0, "y": 0 }, "b": { "x": 210, "y": 297 } } }),
                output: None,
            },
        ],
        ..types::of(crate::FILE_IMPORT_PDF)
    }
}

// A DXF into the drawing, its unit decided by one rule (docs/adr/0257), held together by
// fixtures/commands/v1/file.import.dxf.json. The web is paused (docs/adr/0228).
pub(super) fn file_import_dxf() -> CommandDescriptor {
    CommandDescriptor {
        title: "DXF içe aktar".into(),
        summary: "path'teki DXF dosyasını açık çizime alır, masaüstünün DXF içe aktar penceresi gibi: her kaynak katmanın nesneleri çizimde aynı adlı katmana (büyük küçük harf ve Türkçe işaretler bir), yoksa dosyanın görünüşüyle yeni bir katmana gider; \
                  yeni katmanlar dosyanın adındaki gruba girer (group ile başka bir grup, boş metinle ağacın üstü). layers bir kaynak katmanı var olan bir katmana yönlendirir, skipLayers kaynak katmanları dışarıda bırakır. \
                  Bloklar tanım olarak (çizimde aynı adlı blok varsa yeni adla, renamed söyler), explodeBlocks ile patlatılarak gelir; dosyanın yazı ve ölçü stilleri projeye eklenir. \
                  Birim (unit): fileUnit verilmişse değerler o birimdedir; verilmemişse koordinat sistemli projede de dosyanın $INSUNITS birimi korunur. scaleReference ile ham bir uzunluk gerçek metre uzunluğuna kalibre edilebilir; fileUnit ile birlikte verilemez. \
                  Birim bildirmeyen ya da tanınmayan kod bildiren dosyanın sayıları ölçeklenmez: projenin biriminde (sistemli projede metre) sayılır ve unit_assumed söyler; birimi başka bloklar block_units_differ ile söylenir. \
                  Telde geometri metredir. Bütün alınanlar tek geri alma adımıdır (“DXF: ad.dxf”); plan dosyayı okur, hiçbir şey yazmaz ve aynısını söyler. Çıktıdaki sha256 okunan dosyanındır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur. Çoklu çizginin genişlik/yay/kot kaybı varsayılan olarak polyline_geometry_loss ile reddedilir; yalnız allowPolylineLoss=true kayıp raporuyla yaklaşık dönüşümü kabul eder."
            .into(),
        aliases: vec!["dxfin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Milimetrelik plan metrelik projeye".into(),
                input: json!({ "path": "/plan/kat-plani.dxf" }),
                output: Some(json!({
                    "file": "kat-plani.dxf", "bytes": 48213, "sha256": "9f2c4c0e1b7a3d5e8f6a2b4c6d8e0f1a3b5c7d9e1f2a4b6c8d0e2f4a6b8c0d2e",
                    "unit": { "declared": 4, "used": 4, "name": "milimetre", "source": "declared", "factor": 0.001, "assumed": false },
                    "closedPolylines": "line",
                    "objects": 312, "targets": { "DUVAR": "import-duvar", "0": "cizim" },
                    "layers": [{ "id": "import-duvar", "name": "DUVAR" }], "group": "import-kat-plani-dxf",
                    "blocks": 2, "textStyles": 1, "dimensionStyles": 0, "report": {}, "revision": "12"
                })),
            },
            CommandExample {
                title: "Birim bildirmeyen dosya, santimetre olduğu bilinerek, ağacın üstüne".into(),
                input: json!({ "path": "/plan/eski.dxf", "fileUnit": "cm", "group": "", "skipLayers": ["DEFPOINTS"] }),
                output: None,
            },
        ],
        ..types::of(crate::FILE_IMPORT_DXF)
    }
}

pub(super) fn file_import_dwg() -> CommandDescriptor {
    CommandDescriptor {
        title: "DWG içe aktar".into(),
        summary: "path'teki DWG dosyasını açık çizime alır, masaüstünün DWG içe aktar penceresi gibi, acadrust kodeğiyle (MPL-2.0; sürümü raporun Kodek bilgisinde), ağ veya uzak dönüştürücü olmadan: her kaynak katmanın nesneleri çizimde aynı adlı katmana (büyük küçük harf ve Türkçe işaretler bir), yoksa dosyanın görünüşüyle yeni bir katmana gider; \
                  yeni katmanlar dosyanın adındaki gruba girer (group ile başka bir grup, boş metinle ağacın üstü). layers bir kaynak katmanı var olan bir katmana yönlendirir, skipLayers kaynak katmanları dışarıda bırakır. \
                  Bloklar tanım olarak (çizimde aynı adlı blok varsa yeni adla, renamed söyler), explodeBlocks ile patlatılarak gelir; dosyanın yazı ve ölçü stilleri projeye eklenir. \
                  Birim (unit): fileUnit verilmişse değerler o birimdedir; verilmemişse koordinat sistemli projede de dosyanın $INSUNITS birimi korunur. scaleReference ile ham bir uzunluk gerçek metre uzunluğuna kalibre edilebilir; fileUnit ile birlikte verilemez. \
                  Birim bildirmeyen ya da tanınmayan kod bildiren dosyanın sayıları ölçeklenmez: projenin biriminde (sistemli projede metre) sayılır ve unit_assumed söyler; birimi başka bloklar block_units_differ ile söylenir. \
                  Kaynak DWG sürümü ve bellek içi DXF aktarma biçimi report.source içinde ayrı söylenir. R14–2018 biçim imzaları desteklenir; korunmayan içerik report.skipped/notes içindedir. Telde geometri metredir. Bütün alınanlar tek geri alma adımıdır (“DWG: ad.dwg”); plan dosyayı okur, hiçbir şey yazmaz ve aynısını söyler. Çıktıdaki sha256 okunan dosyanındır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur. Çoklu çizginin genişlik/yay/kot kaybı varsayılan olarak polyline_geometry_loss ile reddedilir; yalnız allowPolylineLoss=true kayıp raporuyla yaklaşık dönüşümü kabul eder."
            .into(),
        aliases: vec!["dwgin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Milimetrelik plan metrelik projeye".into(),
                input: json!({ "path": "/plan/kat-plani.dwg" }),
                output: Some(json!({
                    "file": "kat-plani.dwg", "bytes": 48213, "sha256": "9f2c4c0e1b7a3d5e8f6a2b4c6d8e0f1a3b5c7d9e1f2a4b6c8d0e2f4a6b8c0d2e",
                    "unit": { "declared": 4, "used": 4, "name": "milimetre", "source": "declared", "factor": 0.001, "assumed": false },
                    "closedPolylines": "line",
                    "objects": 312, "targets": { "DUVAR": "import-duvar", "0": "cizim" },
                    "layers": [{ "id": "import-duvar", "name": "DUVAR" }], "group": "import-kat-plani-dxf",
                    "blocks": 2, "textStyles": 1, "dimensionStyles": 0, "report": {}, "revision": "12"
                })),
            },
            CommandExample {
                title: "Birim bildirmeyen dosya, santimetre olduğu bilinerek, ağacın üstüne".into(),
                input: json!({ "path": "/plan/eski.dwg", "fileUnit": "cm", "group": "", "skipLayers": ["DEFPOINTS"] }),
                output: None,
            },
        ],
        ..types::of(crate::FILE_IMPORT_DWG)
    }
}

pub(super) fn file_import_ncz() -> CommandDescriptor {
    CommandDescriptor {
        title: "NCZ içe aktar".into(),
        summary: "path'teki NCZ çizimini açık çizime alır, masaüstünün NCZ içe aktar penceresi gibi: her kaynak katmanın nesneleri çizimde aynı adlı katmana (büyük küçük harf ve Türkçe işaretler bir), yoksa dosyanın görünüşüyle yeni bir katmana gider; \
                  yeni katmanlar dosyanın adındaki gruba girer (group ile başka bir grup, boş metinle ağacın üstü). layers bir kaynak katmanı var olan bir katmana yönlendirir, skipLayers kaynak katmanları dışarıda bırakır. \
                  NCZ'nin birimi metredir, blokları yerleştirme, kapalı çizgileri alan olarak gelir: fileUnit, scaleReference, explodeBlocks ve closedPolylines verilmez (import_option_unsupported). \
                  Dosya bir koordinat sistemi bildiriyorsa ve proje başka bir sistemdeyse reproject ile projenin sistemine çevrilir (srid verilmezse dosyanın bildirdiği); çevrilmeden alınmaz (crs_mismatch). Kotlar çevrilirken datum değişiyorsa fromHeights ya da z ile ne olacakları söylenir. \
                  Okuyucunun alamadığı kayıtlar report.skipped'te, import_losses ile söylenir. Bütün alınanlar tek geri alma adımıdır (“NCZ: ad.ncz”); plan dosyayı okur, hiçbir şey yazmaz ve aynısını söyler. Çıktıdaki sha256 okunan dosyanındır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["nczin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Pafta çizimi çizime".into(),
                input: json!({ "path": "/ncz/ada-101.ncz" }),
                output: Some(json!({
                    "file": "ada-101.ncz", "bytes": 18240, "sha256": "4d1a0c3e5b7f9a2c4e6d8b0f1a3c5e7d9b1f3a5c7e9d1b3f5a7c9e1d3b5f7a9c",
                    "unit": { "used": 6, "name": "metre", "source": "metres", "factor": 1.0, "assumed": false },
                    "closedPolylines": "area",
                    "objects": 86, "targets": { "PARSEL": "import-parsel", "YAZI": "import-yazi" },
                    "layers": [{ "id": "import-parsel", "name": "PARSEL" }, { "id": "import-yazi", "name": "YAZI" }],
                    "group": "import-ada-101-ncz",
                    "blocks": 0, "textStyles": 0, "dimensionStyles": 0, "report": {}, "revision": "7"
                })),
            },
            CommandExample {
                title: "Bildirdiği sistemden projenin sistemine, yalnız PARSEL katmanı".into(),
                input: json!({ "path": "/ncz/eski.ncz", "reproject": true, "skipLayers": ["YAZI"] }),
                output: None,
            },
        ],
        ..types::of(crate::FILE_IMPORT_NCZ)
    }
}
