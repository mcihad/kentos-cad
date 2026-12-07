//! The catalog's descriptors of the files a drawing is written to and read from (docs/adr/0253 §10): exports,
//! imports, packages, publishing. In the catalog's order.

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        file_package(),
        file_export_gpkg(),
        file_export_shp(),
        file_export_csv(),
        file_export_fgb(),
        file_import_fgb(),
        file_export_parquet(),
        file_import_parquet(),
        file_export_gml(),
        file_import_gml(),
        file_import_shp(),
        file_import_geojson(),
        file_import_kml(),
        file_export_xyz(),
        file_export_table(),
        file_export_atlas(),
        file_import_csv(),
        file_export_gis(),
        file_export_sld(),
        file_import_sld(),
        file_export_qml(),
        file_import_qml(),
        file_export_maplibre(),
        file_import_maplibre(),
        file_export_dxf(),
        file_export_dwg(),
        file_exchange_check(),
        file_exchange_matrix(),
        file_recover(),
        file_export_block(),
        file_export_pdf(),
        file_preflight_sheets(),
        file_publish_sheets(),
        file_publish_status(),
        file_review_package(),
    ]
}

// The project with the files it uses, in one folder (docs/adr/0506).
fn file_package() -> CommandDescriptor {
    CommandDescriptor {
        title: "Paketle".into(),
        summary: "Projeyi kullandığı dosyalarla path klasörüne toplar, başka bilgisayarda açılsın diye: klasörde proje dosyası (name, yoksa çizimin adı) ve veri/ altında bağlı katmanların GeoPackage'larının, bağlı resim ve rasterlerin (dünya dosyalarıyla), nokta bulutu dosyalarının, bağlı tabloların ve eklerin kopyaları; her dosya bir kez, aynı adlılar numaralanarak. \
                  Projedeki bağlar kopyalara yazılır: bağlı dosyalar klasöre göre göreli (veri/…), bağlı katmanın kaynağı kopyası (göreli yolu veri/…, klasör nereye giderse açılışta bulunur). Göreli bağlar from klasöründen okunur. Projenin kendi veri profilleri ve eşlemeleri de (from klasöründeki profiller/<ad>.profil.json ve <ad>.eslem.json) paketteki profiller/ altına bayt bayt kopyalanır, proje dosyasının yanında durduğundan komutlar onları orada bulur; okunamayan dosya kopyalanmaz ve package_left söyler. \
                  Adres ve yerinde olmayan dosya kopyalanmaz; bağları olduğu gibi kalır, package_left her birini söyler. Parola ve belirteç projede olmadığından pakete girmez. \
                  Bağlı kaynakların yolu seçilir: geopackages (varsayılan copy) ve databases (varsayılan keep) her biri copy, keep ya da embed. copy kaynağı pakete kopyalar: GeoPackage bayt bayt, veritabanı tablosu bağın okuduğu satırlarla (alanla bağlıda yalnız alanınkiler) projenin sisteminde, kalıcı kimlikleriyle bir GeoPackage olarak (veri/<şema>-<tablo>.gpkg; tablo katmanın son eşleşmesinden beri değiştiyse source_changed, ulaşılamazsa source_unreachable); bağ kopyayı gösterir, uzlaştırma tabanı düşer. keep bağı olduğu gibi bırakır (package_left: kept ya da database). embed paketin projesinde bağı kaldırır, katman nesneleriyle projenin kendi katmanı olur (cevabın embedded'ı). \
                  leaveOut pakete girmeyecekleri söyler: bir bağ (kaynak-N; katmanın nesneleri paketten çıkar), bir nesnenin kalıcı kimliği (dosyaları kopyalanmaz) ya da xref:<ad> (dış başvurunun kaynağı kopyalanmaz); package_left excluded der, var olmayanı gösteren öğe invalid_input. validate veritabanını okumaz. \
                  Klasör bütün yapılır ya da hiç: geçici adla yazılır, her kopya geri okunup SHA-256'sı karşılaştırılır, proje dosyası doğrulanır, sonra tek adımla yerine konur; path var olan ve boş olmayan bir klasörse reddedilir (file_exists). Cevabın resources'ı çizimin ve dış başvurularının kullandığı her yazı stili yüzünü, SHX şekil dosyasını, çizgi tipini, tarama desenini ve baskı profilini nasıl taşıdığıyla söyler: builtIn (KentOS'la gelir), embedded (proje dosyasında), carried (yalnız pakete kopyalanan dış başvuru kaynağında; bu çizimde yok), substituted (yerine başka yüzle çizilir) ya da missing; kimin kullandığı (users) ve nesne sayısıyla; eksik ve yalnız kaynakta olanlar package_resources uyarısıdır, paket.json'a da yazılır. exchange istenince paketin nesneleri açık biçimlerde de devir/ altına yazılır (biçimler boşsa altısı): her dosya teslim edildiği hâliyle KentOS'un okuyucusuyla geri okunur, destek matrisi ve her biçimin denetimi cevabın ve paket.json'un exchange'ine, matrisin Türkçesi devir/devir-raporu.csv'ye yazılır; korunmayan özellikler export_losses uyarısıdır. Proje dosyası kaynaktır. plan yazmadan yazılacak olanı söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["paketle".into(), "package".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Teslim klasörü".into(),
            input: json!({ "path": "/teslim/kadastro-paket", "name": "kadastro", "from": "/is/kadastro" }),
            output: None,
        }, CommandExample {
            title: "Veritabanı tabloları kopyalanır, bir katman dışarıda kalır".into(),
            input: json!({ "path": "/teslim/saha-paket", "from": "/is/kadastro", "databases": "copy", "leaveOut": ["kaynak-3"] }),
            output: None,
        }],
        ..types::of(crate::FILE_PACKAGE)
    }
}

// The drawing's layers as a GeoPackage (docs/adr/0502).
fn file_export_gpkg() -> CommandDescriptor {
    CommandDescriptor {
        title: "GeoPackage dışa aktar".into(),
        summary: "Katmanları (layers boşsa nesnesi olan bütün katmanları; grup katmanlarını verir) path'e yeni bir GeoPackage olarak yazar: her katman bir tablo, her nesne bir satır; katmanın alanları türleriyle, öbür öznitelikler metin sütunu olarak; nesnenin kalıcı kimliği kentos_uids uzantısında (geri alınınca aynı kimlikle gelir). \
                  Nokta ve çok nokta, çizgi ve çoklu çizgi (yaylar dairesel eğri olarak kesin), alan delikleri ve parçalarıyla, daire eğri alan, yay dairesel eğri olarak yazılır; Z ve M taşınır; elips, eğri ve NURBS 0,1 mm'lik kirişlerle yazılır, geometrisiz kayıt geometrisiz satırdır. \
                  Yazı, ölçü, blok, tarama, tablo, resim ve rasterin GeoPackage'da geometrisi yoktur: yazılmaz, export_losses türlerine göre sayar. Tabloların sistemi projeninkidir (EPSG kodu ve WKT'si; yerel proje tanımsız kartezyen). \
                  Dosya bütün yazılır ya da hiç: geçici adla yazılır, geri okunur, tek adımla yerine konur; var olan dosyanın üzerine yalnız overwrite ile yazılır. \
                  Var olan dosyaya write söyler: file (varsayılan) yerine yeni dosya yazar, öbür tabloları gider; tables yalnız yazılan tabloları yeniden yazar, öbür tablolar, stilleri ve ilişkileri kalır; append satırları dosyanın aynı adlı tablolarına ekler (tablonun sütunları, stili ve ilişkileri kalır; sütunu olmayan alan yazılmaz, tablonun kalıcı kimliğini tuttuğu nesne yeniden eklenmez; geometri ailesi, çok parça, yay, Z, M ya da sistem uymayan ve boş geçilemez sütunu doldurulmayan tablo reddedilir). \
                  plan dosyayı yazmadan yazılacak olanı söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["gpkg".into(), "gpkgout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel ve yol katmanları".into(),
            input: json!({ "path": "/veri/teslim.gpkg", "layers": ["parsel", "yol"], "overwrite": true }),
            output: None,
        }, CommandExample {
            title: "Yeni duraklar teslim dosyasındaki tabloya eklenir, öbür tablolar kalır".into(),
            input: json!({ "path": "/veri/teslim.gpkg", "layers": ["durak"], "overwrite": true, "write": "append" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_GPKG)
    }
}

// The drawing's layers as Shapefiles (docs/adr/0514).
fn file_export_shp() -> CommandDescriptor {
    CommandDescriptor {
        title: "Shapefile dışa aktar".into(),
        summary: "Katmanları (layers boşsa nesnesi olan bütün katmanları; grup katmanlarını verir) ESRI Shapefile olarak yazar: path .zip ise hepsi tek arşivde, .shp ise dışa aktarmanın yaptığı tek Shapefile o adla, başka bir yol ise yeni ya da boş bir klasöre katmanların adlarıyla. \
                  Bir Shapefile tek geometri türü taşır: noktası, çizgisi ve alanı olan katman _nokta, _cizgi, _alan ekli ayrı Shapefile'lar olur; geometrisiz kayıt boş şekilli satırdır (yalnız kayıtlı katman yalnız .dbf). Alan halkaları Shapefile'ın yönüyle, delikleri ve parçalarıyla; Z ve çizginin M'si taşınır, kotsuz köşe 0 kotlu yazılır. \
                  Daire, yay, elips ve yaylı yollar eğriden en çok 0,1 mm sapan kirişlerle yazılır ve sayılır; blok açılır; yazı, ölçü, tablo, resim, raster ve nokta bulutu yazılmaz, türlerine göre sayılır. \
                  .dbf'te sütun adları en çok 10 bayttır ve büyük küçük harf ayırmaz: kısaltılan ya da numaralanan adlar söylenir. Alan türleri dBASE'inkine çevrilir (metin C en çok 254 bayt, tam sayı N en çok 18 hane, ondalık N en çok 15 anlamlı basamak, tarih D, evet/hayır L); sığmayan ya da kuralına uymayan alan metin sütunu olur ve söylenir; boş metin ile değerin yokluğu ayrılamaz. Kod sayfası .cpg'de (UTF-8 ya da Windows-1254); .prj projenin sistemini WKT olarak adlandırır. \
                  Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["shp".into(), "shpout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel katmanı tek arşivde, Windows-1254".into(),
            input: json!({ "path": "/veri/parsel.zip", "layers": ["parsel"], "encoding": "windows-1254", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_SHP)
    }
}

// A CSV table of objects, out and in (docs/adr/0522).
fn file_export_csv() -> CommandDescriptor {
    CommandDescriptor {
        title: "CSV dışa aktar".into(),
        summary: "Katmanların (layers boşsa nesnesi olan bütün katmanların) nesnelerini tek bir CSV'ye yazar: UTF-8, CRLF satırlar, RFC 4180 tırnaklama; virgül, noktalı virgül ya da sekme. \
                  geometry wkt (varsayılan) geometriyi ilk sütunda ISO WKT olarak yazar (yaylar CIRCULARSTRING ve COMPOUNDCURVE, kesin; Z ve M; elips, eğri ve NURBS kirişlerle, söylenir); xy noktaları X (doğu), Y (kuzey) ve kotu olanda Z sütunlarıyla yazar, nokta olmayanları sayar; none yalnız öznitelikleri. \
                  Birden çok katmanda katman sütunu satırın katmanını adlandırır. Alanlar katmanların alanlarından (sırasıyla), alan olmayan öznitelikler adlarıyla metin sütunu; yanına .csvt dosyası sütunların türlerini (WKT, CoordX, CoordY, String, Integer64, Real, Date, DateTime, Time, Integer(Boolean)), .prj projenin sistemini (Shapefile'ınki gibi ESRI WKT) yazar. \
                  Yazı, ölçü, tablo, resim, raster ve nokta bulutu yazılmaz, türlerine göre sayılır (export_losses). Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["csvout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parseller WKT'li CSV olarak".into(),
            input: json!({ "path": "/veri/parsel.csv", "layers": ["parsel"], "geometry": "wkt", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_CSV)
    }
}

// FlatGeobuf, out and in (docs/adr/0544).
fn file_export_fgb() -> CommandDescriptor {
    CommandDescriptor {
        title: "FlatGeobuf dışa aktar".into(),
        summary: "Katmanların (layers boşsa nesnesi olan bütün katmanların) nesnelerini tek bir FlatGeobuf dosyasına yazar (v3; CBS yazılımları ve biçimin kendi kitaplıkları okur). \
                  Geometri biçimin türleriyle: nokta, çok nokta, çizgi, alan ve delikleri, çok parçalı; yaylar CircularString, CompoundCurve, CurvePolygon, MultiCurve ve MultiSurface olarak kesin; Z ve M köşelerde; elips, eğri ve NURBS kirişlerle (söylenir). \
                  Katmanın alanları sütun olur (metin String, tam sayı Long, ondalık Double, evet/hayır Bool, tarih ve tarih-saat DateTime); alan olmayan öznitelikler adlarıyla metin sütunu; birden çok katmanda katman sütunu nesnenin katmanını adlandırır. Projenin sistemi EPSG koduyla yazılır. \
                  Nesneler kutularının Hilbert sırasıyla, önlerinde paketli R-ağacı dizini (16'lık düğümler) yazılır; konumsuz kayıt varsa dizin yazılmaz (dizin her kaydın kutusunu ister). Yazı, ölçü, tablo, resim, raster ve nokta bulutu yazılmaz, türlerine göre sayılır (export_losses). Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["fgbout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parseller tek FlatGeobuf'ta".into(),
            input: json!({ "path": "/veri/parsel.fgb", "layers": ["parsel"], "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_FGB)
    }
}

fn file_import_fgb() -> CommandDescriptor {
    CommandDescriptor {
        title: "FlatGeobuf içe aktar".into(),
        summary: "path'teki FlatGeobuf'un nesnelerini açık çizime alır, tek geri alma adımı (“FlatGeobuf: ad.fgb”): her nesne çizimin nesnesi ya da geometrisiz kayıt, özellikleri öznitelikleri. \
                  Bütün geometri türleri (yaylı olanlar kesin; çokyüzlü yüzey, TIN ve üçgen okunmaz, söylenir), Z ve M; sütunlar türleriyle alan olur (bütün değerleri gün olan tarih-saat sütunu tarih). Sistem dosyanın EPSG kodundan, yoksa srid'den; projeninkinden başkaysa reproject ile çevrilir, yoksa crs_mismatch. \
                  Nesneler layer'a, yoksa dosyanın katman adındaki katmana, yoksa sütunları alan olarak taşıyan yeni katmana gider (GeoPackage içe aktarmanın kuralı); kalıcı kimlik dosyanın adı ve nesnenin sırasından. Dizin okunmaz, atlanır; bozuk dosya (sınırların, uzunlukların ya da başvuruların dışı) reddedilir. plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla ya da kalıcı kimlikle birleştirir (eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır, yinelenen anahtar durdurur ya da reddedilir), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["fgbin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Başka bir yazılımın yazdığı parseller".into(),
            input: json!({ "path": "/veri/parsel.fgb" }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_FGB)
    }
}

// GeoParquet, out and in (docs/adr/0628).
fn file_export_parquet() -> CommandDescriptor {
    CommandDescriptor {
        title: "GeoParquet dışa aktar".into(),
        summary: "Katmanların (layers boşsa nesnesi olan bütün katmanların) nesnelerini tek bir GeoParquet 1.1 dosyasına yazar (KentOS'un kendi Parquet yazıcısıyla; CBS ve veri çözümleme yazılımları okur). \
                  geometry sütunu ISO WKB: yaylar 0,1 mm'lik kirişlerle, elips, eğri ve NURBS kirişlerle (söylenir), Z köşelerde, M yazılmaz (söylenir); dış halkalar saat yönü tersine, delikler saat yönünde (orientation: counterclockwise). \
                  Katmanın alanları türleriyle sütun olur (metin STRING, tam sayı INT64, ondalık DOUBLE, evet/hayır BOOLEAN, tarih DATE, tarih-saat TIMESTAMP(MICROS), saat TIME(MICROS)); alan olmayan öznitelikler metin sütunu; kentos_uid nesnelerin kalıcı kimliği; birden çok katmanda katman sütunu. \
                  covering açıkken (varsayılan) bbox yapısı (xmin, ymin, xmax, ymax) satır kutularını taşır. geo anahtarı geometry_types, bbox ve projenin sisteminin PROJJSON'unu (kimliğiyle) yazar; yerel projede crs null. Sayfalar Snappy ile (compression: none sıkıştırmasız), 65 536 satırlık satır grupları, sütun istatistikleri. \
                  Yazı, ölçü, tablo, resim, raster ve nokta bulutu yazılmaz, türlerine göre sayılır (export_losses). Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["parquetout".into(), "geoparquetout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parseller tek GeoParquet'te".into(),
            input: json!({ "path": "/veri/parsel.parquet", "layers": ["parsel"], "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_PARQUET)
    }
}

fn file_import_parquet() -> CommandDescriptor {
    CommandDescriptor {
        title: "GeoParquet içe aktar".into(),
        summary: "path'teki GeoParquet'in (ya da düz Parquet'in) satırlarını açık çizime alır, tek geri alma adımı (“GeoParquet: ad.parquet”): her satır çizimin nesnesi ya da geometrisiz kayıt, sütunları öznitelikleri. \
                  KentOS'un kendi Parquet okuyucusu: veri sayfası v1 ve v2, sözlük, PLAIN, RLE, DELTA_BINARY_PACKED, DELTA_LENGTH_BYTE_ARRAY, DELTA_BYTE_ARRAY, BYTE_STREAM_SPLIT; sıkıştırmasız, Snappy, GZIP, ZSTD, LZ4_RAW ve LZ4 (Brotli ve LZO reddedilir). \
                  geo anahtarının birincil sütunu WKB (Z kot, M ölçü) ya da GeoArrow (point … multipolygon) olarak, anahtar yoksa Parquet'in GEOMETRY türü okunur; başka geometri sütunu WKT metni olur (söylenir), covering kutu sütunu alınmaz. Sistem sütunun PROJJSON'unun kimliğinden (crs yoksa OGC:CRS84, null ise srid'den); projeninkinden başkaysa reproject ile çevrilir, yoksa crs_mismatch. \
                  Sütunlar türleriyle alan olur: tam sayılar (2⁵³'ü aşan metin), ondalık sayılar ve yarım duyarlılık, evet/hayır, metin, UUID, tarih, saat, zaman damgası ve INT96 (tarih-saat; saat dilimi ve saniyenin kesri söylenir), ondalık türü (15 basamağa kadar sayı, üstü kesin metin), tek düzeyli liste JSON metni; ikili, yapı, eşleme ve iç içe liste alınmaz (söylenir). \
                  Satırlar layer'a, yoksa dosyanın adındaki katmana, yoksa sütunları alan olarak taşıyan yeni katmana gider; kalıcı kimlik kentos_uid sütunundan, yoksa dosyanın adı ve satırın sırasından. merge var olan katmanın nesneleriyle anahtar sütunuyla ya da kalıcı kimlikle birleştirir; rejects reddedilen satırları CSV'ye yazar. plan dosyayı okur, hiçbir şey yazmaz."
            .into(),
        aliases: vec!["parquetin".into(), "geoparquetin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "geopandas'ın yazdığı parseller".into(),
                input: json!({ "path": "/veri/parsel.parquet" }),
                output: None,
            },
            CommandExample {
                title: "Dönem verisini parsel numarasıyla birleştir, reddedilenleri yaz".into(),
                input: json!({ "path": "/veri/parsel-2026.parquet", "merge": { "key": "parsel_no", "duplicates": "first" }, "rejects": "/veri/reddedilenler.csv" }),
                output: None,
            },
        ],
        ..types::of(crate::FILE_IMPORT_PARQUET)
    }
}

// GML 3.2 and XYZ, out and in (docs/adr/0545).
fn file_export_gml() -> CommandDescriptor {
    CommandDescriptor {
        title: "GML dışa aktar".into(),
        summary: "Katmanların (layers boşsa nesnesi olan bütün katmanların) nesnelerini tek bir GML 3.2 dosyasına yazar (OGC basit nesneler; CBS yazılımları okur). \
                  Her katman bir nesne türüdür (adı katmanın adından, XML adına çevrilir); katmanın alanları özellik olur, boş değer xsi:nil, geometri geometryProperty'de. \
                  Geometri: Point, LineString, Polygon (exterior ve interior), MultiPoint, MultiCurve, MultiSurface, MultiGeometry; yaylar ve bileşik eğriler Curve'ün ArcString kesimi, Ring ve CompositeCurve olarak kesin; Z posList'in srsDimension'ıyla (Z'si olmayan köşe 0 yazılır, söylenir); M GML'de yok. Elips, eğri ve NURBS kirişlerle (söylenir). \
                  Projenin sistemi urn:ogc:def:crs:EPSG::kod olarak srsName'e yazılır ve koordinatlar sistemin EPSG eksen sırasında gider (TUREF TM dilimleri ve coğrafi sistemler kuzey ya da enlem önce). Dosyanın yanına alanların türlerini veren <ad>.xsd uygulama şeması yazılır (schema false ise yazılmaz). \
                  Yazı, ölçü, tablo, resim, raster ve nokta bulutu yazılmaz, türlerine göre sayılır (export_losses). Bütün yazılır ya da hiç (önce şema, sonra GML); plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["gmlout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parseller GML 3.2 olarak".into(),
            input: json!({ "path": "/veri/parsel.gml", "layers": ["parsel"], "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_GML)
    }
}

fn file_import_gml() -> CommandDescriptor {
    CommandDescriptor {
        title: "GML içe aktar".into(),
        summary: "path'teki GML'in nesnelerini açık çizime alır, tek geri alma adımı (“GML: ad.gml”): her nesne çizimin nesnesi ya da geometrisiz kayıt, özellikleri öznitelikleri. \
                  GML 2, 3.1 ve 3.2 okunur (featureMember, featureMembers ve member; Point, LineString, LinearRing, Polygon, MultiPoint, MultiCurve, MultiLineString, MultiSurface, MultiPolygon, MultiGeometry, Curve'ün LineStringSegment, ArcString ve Arc kesimleri, CompositeCurve, Ring, Surface; pos, posList ve coordinates). Yaylar kesin; Z posList'in srsDimension'ından ya da pos'un sayısından. \
                  Sistem geometrinin srsName'inden (urn ve http adları EPSG'nin eksen sırasıyla, EPSG:kod doğu önce), yoksa koleksiyonun boundedBy'ından, yoksa srid'den; projeninkinden başkaysa reproject ile çevrilir, yoksa crs_mismatch. \
                  Her nesne türü (tables, boşsa hepsi) bir tablodur: layers'ın adladığı katmana, yoksa türün adındaki katmana, yoksa özellikleri alan olan yeni katmana gider (GeoPackage içe aktarmanın kuralı). Özelliklerin türleri dosyanın yanındaki .xsd'den, yoksa .gfs'den, yoksa değerlerden; xsi:nil boş değer, boş öğe boş metin. Kalıcı kimlik dosyanın adı, nesne türü ve sırasından. plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla ya da kalıcı kimlikle birleştirir (eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır, yinelenen anahtar durdurur ya da reddedilir), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["gmlin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Başka bir yazılımın yazdığı parseller".into(),
            input: json!({ "path": "/veri/parsel.gml" }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_GML)
    }
}

fn file_import_shp() -> CommandDescriptor {
    CommandDescriptor {
        title: "Shapefile içe aktar".into(),
        summary: "path'teki Shapefile'ı (.shp; yanındaki .shx, .dbf, .prj ve .cpg adından, büyük küçük harfe bakmadan bulunur, eksik olan söylenir) ya da .zip arşivini (her .shp bir katman; entry biri seçer) açık çizime alır, tek geri alma adımı (“Shapefile: ad.shp”). \
                  Nokta, çok nokta, çizgi, çok parçalı çizgi, alan (delikleriyle, çok parçalı) ve Z ile M ölçüleri okunur; DBF alanları türleriyle katmanın alanları ve nesnelerin öznitelikleri olur (kod sayfası .cpg'den ya da DBF'in dil sürücüsünden). \
                  Okuyucunun reddi türüyle söylenir: dosya bu biçimde değilse import_wrong_format, bu biçimde ama okunmayan bir kodlamada ya da yapıdaysa import_unsupported, bozuk ya da yarımsa import_unreadable. \
                  Sistem önce srid'den, yoksa dosyanın bildirdiğinden (.prj dosyası), hiçbiri yoksa projeninkinden alınır (crs_undeclared); okunamayan ya da KentOS'ta tanımlı olmayan bildirim crs_unknown verir. \
                  Projeninkinden başka bir sistemdeki dosya yalnız reproject ile projenin sistemine çevrilir (köşeler sistemden sisteme; Z'ler kotların kuralıyla: düşey datum aynı kalırsa olduğu gibi, değişirse fromHeights ve z ile çevrilir ya da bırakılır, yanıtsız sorulur), yoksa crs_mismatch; cevabın moved'ı çevirmenin yolunu ve doğruluğunu söyler (datum işlemleri, ±metre, resmî mi), çevrilemeyen nesneler alınmaz ve raporda yazılır. Yerel projede (sistemsiz) koordinatlar olduğu gibi alınır. \
                  Her kaynak katman layers'ın adladığı katmana, yoksa layer'a, yoksa çizimdeki aynı adlı katmana, yoksa dosyanın alanlarını taşıyan yeni katmana (group'ta) gider; kilitli ya da grup olan hedef reddedilir. Alınamayanlar (okunamayan nesneler, tanınmayan türler, kısaltılan değerler) uyarıda ve cevabın raporunda söylenir. plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla birleştirir (bu dosyaların satırlarının kalıcı kimliği yok; eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["shpin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "TM dilimindeki parseller, var olan katmana".into(),
            input: json!({ "path": "/veri/parseller.shp", "layer": "parsel" }),
            output: None,
        }, CommandExample {
            title: "WGS 84'teki arşiv projenin sistemine çevrilerek".into(),
            input: json!({ "path": "/veri/portal.zip", "entry": "binalar", "reproject": true }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_SHP)
    }
}

fn file_import_geojson() -> CommandDescriptor {
    CommandDescriptor {
        title: "GeoJSON içe aktar".into(),
        summary: "path'teki GeoJSON dosyasını (FeatureCollection, Feature ya da çıplak geometri; RFC 7946 ve 2008'in crs üyesi) açık çizime alır, tek geri alma adımı (“GeoJSON: ad.geojson”). \
                  Point, MultiPoint, LineString, MultiLineString, Polygon (delikleriyle), MultiPolygon ve GeometryCollection okunur, üçüncü sayı kottur; KentOS'un yazdığı kentos üyesi katmanı ve etiketi geri verir, ötekiler dosyanın name'indeki ya da dosya adındaki katmana gider; özellikler öznitelik olur, alanların türleri değerlerinden çıkar. \
                  Okuyucunun reddi türüyle söylenir: dosya bu biçimde değilse import_wrong_format, bu biçimde ama okunmayan bir kodlamada ya da yapıdaysa import_unsupported, bozuk ya da yarımsa import_unreadable. \
                  Sistem önce srid'den, yoksa dosyanın bildirdiğinden (crs üyesi, yoksa RFC 7946'nın WGS 84 boylam, enlemi), hiçbiri yoksa projeninkinden alınır (crs_undeclared); okunamayan ya da KentOS'ta tanımlı olmayan bildirim crs_unknown verir. \
                  Projeninkinden başka bir sistemdeki dosya yalnız reproject ile projenin sistemine çevrilir (köşeler sistemden sisteme; Z'ler kotların kuralıyla: düşey datum aynı kalırsa olduğu gibi, değişirse fromHeights ve z ile çevrilir ya da bırakılır, yanıtsız sorulur), yoksa crs_mismatch; cevabın moved'ı çevirmenin yolunu ve doğruluğunu söyler (datum işlemleri, ±metre, resmî mi), çevrilemeyen nesneler alınmaz ve raporda yazılır. Yerel projede (sistemsiz) koordinatlar olduğu gibi alınır. \
                  Her kaynak katman layers'ın adladığı katmana, yoksa layer'a, yoksa çizimdeki aynı adlı katmana, yoksa dosyanın alanlarını taşıyan yeni katmana (group'ta) gider; kilitli ya da grup olan hedef reddedilir. Alınamayanlar (okunamayan nesneler, tanınmayan türler, kısaltılan değerler) uyarıda ve cevabın raporunda söylenir. plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla birleştirir (bu dosyaların satırlarının kalıcı kimliği yok; eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["geojsonin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "WGS 84'teki noktalar projenin sistemine çevrilerek".into(),
            input: json!({ "path": "/veri/noktalar.geojson", "reproject": true }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_GEOJSON)
    }
}

fn file_import_kml() -> CommandDescriptor {
    CommandDescriptor {
        title: "KML/KMZ içe aktar".into(),
        summary: "path'teki KML dosyasını ya da KMZ arşivini (ana .kml'i) açık çizime alır, tek geri alma adımı (“KML: ad.kml”). \
                  Klasörler katman, yer imleri nesne olur (Point, LineString, LinearRing, Polygon delikleriyle, MultiGeometry, gx:Track); biçemin rengi ve kalınlığı, adı etiket, açıklaması, zamanı ve verileri öznitelik olur; resim kaplamaları, modeller ve bağlantılar alınmaz, söylenir. \
                  Okuyucunun reddi türüyle söylenir: dosya bu biçimde değilse import_wrong_format, bu biçimde ama okunmayan bir kodlamada ya da yapıdaysa import_unsupported, bozuk ya da yarımsa import_unreadable. \
                  Sistem önce srid'den, yoksa dosyanın bildirdiğinden (KML 2.2'nin WGS 84 boylam, enlemi), hiçbiri yoksa projeninkinden alınır (crs_undeclared); okunamayan ya da KentOS'ta tanımlı olmayan bildirim crs_unknown verir. \
                  Projeninkinden başka bir sistemdeki dosya yalnız reproject ile projenin sistemine çevrilir (köşeler sistemden sisteme; Z'ler kotların kuralıyla: düşey datum aynı kalırsa olduğu gibi, değişirse fromHeights ve z ile çevrilir ya da bırakılır, yanıtsız sorulur), yoksa crs_mismatch; cevabın moved'ı çevirmenin yolunu ve doğruluğunu söyler (datum işlemleri, ±metre, resmî mi), çevrilemeyen nesneler alınmaz ve raporda yazılır. Yerel projede (sistemsiz) koordinatlar olduğu gibi alınır. \
                  Her kaynak katman layers'ın adladığı katmana, yoksa layer'a, yoksa çizimdeki aynı adlı katmana, yoksa dosyanın alanlarını taşıyan yeni katmana (group'ta) gider; kilitli ya da grup olan hedef reddedilir. Alınamayanlar (okunamayan nesneler, tanınmayan türler, kısaltılan değerler) uyarıda ve cevabın raporunda söylenir. plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla birleştirir (bu dosyaların satırlarının kalıcı kimliği yok; eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["kmlin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "KMZ'nin yer imleri projenin sistemine çevrilerek".into(),
            input: json!({ "path": "/veri/yerler.kmz", "reproject": true }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_KML)
    }
}

fn file_export_xyz() -> CommandDescriptor {
    CommandDescriptor {
        title: "XYZ dışa aktar".into(),
        summary: "Katmanların (layers boşsa nesnesi olan bütün katmanların) konumlarını X Y Z satırları olarak metin dosyasına yazar (UTF-8, LF; X doğu, Y kuzey, projenin sisteminde; CBS ve nokta bulutu yazılımları okur). \
                  vertices points (varsayılan): nokta nesnelerinin ve çok noktanın parçalarının konumu, öbür nesneler yazılmaz ve türlerine göre sayılır; all: her nesnenin her köşesi (çizgi, alanın dış ve delik halkaları; kapalı halkanın tekrarlanan son köşesi bir kez; yayın uç noktaları, orta noktası değil). \
                  Ayırıcı boşluk, virgül, noktalı virgül ya da sekme; sayılar double'a geri okunan en kısa metin, decimals verilirse o kadar basamak (0 – 15); header ilk satıra sütun adlarını yazar. Kotu olmayan konum withoutZ'ye göre 0 kotla yazılır (zero; çizimdeki konum kotsuz kalır, söylenir) ya da yazılmaz (skip). \
                  Dosya koordinat sistemi taşımaz; projenin EPSG kodu uyarıda ve cevapta söylenir. Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["xyzout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ölçü noktaları, üç basamakla".into(),
            input: json!({ "path": "/veri/noktalar.xyz", "layers": ["nokta"], "decimals": 3, "header": true, "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_XYZ)
    }
}

// A table's cells as a workbook (docs/adr/0733 §7).
fn file_export_table() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tabloyu dosyaya yaz".into(),
        summary: "Bir tablonun (uid: mimari çizelge, blok çizelgesi, dosyadan ya da elle yazılmış tablo) hücrelerini yolun uzantısına göre CSV, XLSX ya da ODS olarak yazar; ilk satır sütunların adları. \
                  Çizelge belgenin şimdi yazdığı gibidir: groups (varsayılan true) grup başlıklarını, ara toplamları ve genel toplamı da yazar, false yalnız veri satırlarını. \
                  numbers shown (varsayılan) sayıları çizelgede görüldüğü gibi projenin basamağıyla, exact hesaplanan sayıları çizimden yeniden okuyup 15 anlamlı basamağa yuvarlayarak yazar; nesnelere yazılan sütunlar (numara, ad, tür, kaplama, öznitelik) iki kipte de yazıldığı gibidir, yuvarlanmaz. \
                  Cevabın notes'u kipi ve yazıcının dediklerini (15 basamağı aşan değer metin yazıldı gibi) söyler. Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["tabloyaz".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kapı çizelgesini Excel'e, ara toplamlarıyla".into(),
            input: json!({ "path": "/veri/kapilar.xlsx", "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e70", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_TABLE)
    }
}

// The atlas of a sheet as a PDF with a page for each object (docs/adr/0534).
fn file_export_atlas() -> CommandDescriptor {
    CommandDescriptor {
        title: "Atlası PDF yap".into(),
        summary: "Atlası olan bir paftayı (sheet), kapsam katmanının her nesnesi için bir sayfayla tek PDF'e yazar. Sayfaları paftanın atlas kuralları seçer: süzgeç, sıralama, sayfa adı, ölçek ilkesi. \
                  Çıktı sabitlenmiş bir durumdan yapılır: çizimin parçalarının damgaları, her kullanılan katmanın özeti ve bağlı katmanın kaynak dosyasının SHA-256'sı (pin). plan'ın verdiği pin'i execute'a vermek, plan'dan sonra çizim ya da kaynak değiştiyse pin_mismatch (çatışma) ile reddedilir; sayfalar yapılırken bağlı bir dosya değişirse hiçbir şey yazılmaz (source_changed) ve çıktının yenilenmesi istenir. Çıktının Keywords'ünde kentos.atlas/1, pin'in özeti, tema, zaman ve sistem yazılıdır. \
                  Bağlar açıktır: theme (projenin bir katman durumu, atlas haritaları onunla çizilir), time (zamanlı katmanların gösterildiği an: kapsam nesneleri ve harita onunla kesilir), crs (yalnız projenin sistemi; başka sistem crs_unsupported). \
                  Sayfaların taşıdığı öznitelikler izinlidir: fields (yoksa kapsam katmanının tanımlı alanları; alanı olmayan katmanda hepsi); bir formda redact işaretli alan hiçbir zaman taşınmaz. Katmanın süzgecinden ya da zamandan geçmeyen nesne ne sayfa olur ne haritada, tabloda, lejantta görünür. GeoPDF'te (TM sistem) her harita çerçevesi coğrafi görüntü penceresi taşır. \
                  Her sayfanın kaynak dökümü: sayfanın kendi nesnesi önce, sonra o sayfada çizilen haritaların (atlas haritası sayfanın yerinde, genel bakış onu izleyerek, duran haritalar kendi yerinde) zeminine değen ve haritanın bastığı nesneler, tabloların okuduğu nesneler, kalıcı kimlikleriyle çizim sırasında (pages[].sources); listelenen her nesnenin içerik özeti (objects, kentos.object-digest/1). \
                  Kaynak kaydı: execute PDF'in yanına <ad>.kaynaklar.json yazar (kentos.atlas-sources/1: PDF'in adı ve SHA-256'sı, pafta, gün, pin, sayfalar ve kaynakları, nesnelerin özetleri; record). previous önceki atlasın kaydının mutlak yoludur; verilince changes her sayfayı ona göre söyler: same, changed (listelediği nesnelerden özeti değişen changed, yeni listelenen added, artık listelenmeyen removed; projenin settings, layers, styles ya da sheets parçası değiştiyse parts ve her sayfa changed), new; nesnesi artık sayfa olmayan önceki sayfalar gone. Kayıt değilse ya da başka paftanınsa no_previous. \
                  Sayfanın görünüşü: sayfalar yapılınca her sayfanın look'u (SHA-256): paftanın görüntü listesi yayının kendi damgaları dışarıda (gün, kullanıcı, boş kaynak notuna yazılan çizim durumu), haritalarının yolları ve yazıları, tabloları, koordinat listeleri, lejantları, kalite notları ve her sayfada duran haritalar; kayıtta da. Önceki kayıt görünüşleri biliyorsa değişen her sayfanın changes[].look'u same (yalnız çizmediği değişti) ya da changed. \
                  plan dosyayı yazmaz, sayfaları ve pin'i söyler; çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["atlaspdf".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel atlası, bugünün durumundan".into(),
            input: json!({ "path": "/veri/parsel-atlasi.pdf", "sheet": "atlas-paftasi", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_ATLAS)
    }
}

fn file_import_csv() -> CommandDescriptor {
    CommandDescriptor {
        title: "CSV içe aktar".into(),
        summary: "path'teki CSV'nin satırlarını açık çizime alır, tek geri alma adımı (“CSV: ad.csv”): her satır bir nesne ya da geometrisiz kayıt, öbür sütunları öznitelikleri. \
                  Geometri (geometry): auto WKT adlı sütunu (WKT, geom, geometry, the_geom, wkt_geom), yoksa X ve Y çiftini (x/y, lon/lat, longitude/latitude, easting/northing, doğu/kuzey; Z ya da kot kotu) bulur; wkt ve xy sütunları adıyla verir; none her satırı kayıt yapar. \
                  Ayırıcı ve kodlama dosyadan bulunur. Sütunların türleri yanındaki .csvt'den, yoksa değerlerden: hepsi tam sayıysa tam sayı, sayıysa ondalık, tarihse tarih (başı sıfırlı kodlar metin kalır). Sistem .prj'den (ESRI ya da EPSG yetkisi), yoksa srid'den; projeninkinden başkaysa reproject ile çevrilir, yoksa crs_mismatch. \
                  Satırlar layer'a, yoksa dosyanın adındaki katmana, yoksa sütunları alan olarak taşıyan yeni katmana gider (GeoPackage içe aktarmanın kuralı); kalıcı kimlik dosyanın adı ve satırından. Okunamayan geometrili satır alınmaz, satır numarasıyla söylenir (import_losses). plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla ya da kalıcı kimlikle birleştirir (eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır, yinelenen anahtar durdurur ya da reddedilir), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["csvin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Başka bir yazılımın yazdığı WKT'li CSV".into(),
            input: json!({ "path": "/veri/parsel.csv", "geometry": { "kind": "auto" } }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_CSV)
    }
}

// The drawing as a traceable GIS dataset (docs/adr/0530).
fn file_export_gis() -> CommandDescriptor {
    CommandDescriptor {
        title: "GIS türevi dışa aktar".into(),
        summary: "Katmanları (layers boşsa nesnesi olan bütün katmanları) GeoPackage'a türev olarak yazar: çizim kaynak kalır, dosyadaki geometri onun bir türevidir. \
                  Her katman bir özellik tablosudur; her satır kaynak nesnenin kalıcı kimliğini (kentos_uid sütunu ve kentos_uids uzantısı) ve türünü (kentos_kind), türev sapmasını metrede (kentos_deviation) ve kaynağın özetini (kentos_digest) taşır, katmanın alanları ve öteki öznitelikler sütun olur; Z ve M köşelerde taşınır. \
                  Yaylar, daireler, çoklu çizgilerin yaylı kenarları ve elipsler, eğriler, NURBS düz kirişlerdir (GeoPackage'ın düz geometri türleri; eğri uzantısı yok): kirişler kaynağın eğrisinden en çok tolerance (metre, varsayılan 0,0001) uzakta kalır. Yay, daire ve yaylı kenarlarda algoritma kentos.chords/1'dir (eşit açılı kirişler, uçlar yayın üzerinde, sapma 2·r·sin²(φ/4) ile kesin); elips ve eğride sapma algoritmanın tuttuğu sınırdır, NURBS'ta örnek noktalarında denenen toleranstır. \
                  Her tablonun türetim kaydı (https://kentos.app/derivation/1: algoritma, tolerans, kaynak proje, ad ve sürüm, en büyük sapma, kaynak türlerine göre sapmanın nasıl bilindiği, zaman) GeoPackage'ın metadata uzantısındadır. \
                  Yazı ve bloklar tolerance'ın yanında annotations'a bağlıdır: table (varsayılan) onları katman tablolarına katmaz, ayrı tablolara yazar (her blok tanımının yerleştirmeleri blok adıyla nokta olarak, bloğun öznitelikleri sütun; yazılar kentos_annotations'ta nokta olarak, sözleri sütunda), skip onları sayar. Ölçü, tarama, kılavuz, tablo, resim, raster, nokta bulutu, yardımcı çizgi ve mimari nesneler yazılmaz; türlerine göre nedeniyle left'te ve export_losses uyarısındadır. \
                  Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir. Türevi çizime bağlamak ya da geri yazmak olmaz (derived_dataset); gerçeği cad.gis.derivation sınar."
            .into(),
        aliases: vec!["gisturev".into(), "gisexport".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parseller 1 mm toleransla".into(),
            input: json!({ "path": "/veri/parsel-turev.gpkg", "layers": ["parsel"], "tolerance": 0.001, "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_GIS)
    }
}

// A layer's look as OGC SLD 1.1 / SE 1.1, out and in (docs/adr/0516).
fn file_export_sld() -> CommandDescriptor {
    CommandDescriptor {
        title: "Görünüşü SLD olarak dışa aktar".into(),
        summary: "Katmanın görünüşünü (işleyicisini, yoksa katmanın renk, çizgi tipi, kalınlık, dolgu ve nokta simgesini) OGC SLD 1.1 ve SE 1.1 olarak path'e (.sld) yazar; CBS yazılımları ve harita sunucuları okur. \
                  Tek simge tek kural, kategorili görünüşün her sınıfı alanın değerine eşit süzgeçli kural, aralıklı görünüşün sınıfları alt ≤ değer < üst (sonuncusu ≤ üst), kurallı görünüş süzgeçleriyle ve ölçek aralıklarıyla (iç içe kurallar üstlerinin süzgeciyle birleşir, Diğerleri ElseFilter). \
                  Süzgeç alanın sayı ya da metinle karşılaştırması, arasında, boş, gibi, ve, veya ve değil ile söylenebilen ifadedir; başkası yazılmaz ve söylenir. Simgeler: basit dolgu, basit çizgi (renk, saydamlık, kalınlık, kesikler, uç ve köşe), şekil işaretleri (daire, kare, üçgen, yıldız, artı, çarpı); kâğıt mm SE'nin 0,28 mm'lik pikseliyle, metre SE'nin metre birimiyle. \
                  Tarama, degrade, desen ve resim dolgusu, işaretli çizgi, SVG ve yazı işareti, veriye göre değer, efektler ve tematik işleyiciler yazılmaz, export_losses ile söylenir. Simgeleyiciler katmanın nesnelerinin geometrisi için yazılır. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["sldout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel katmanının görünüşü".into(),
            input: json!({ "path": "/veri/parsel.sld", "layer": "parsel", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_SLD)
    }
}

fn file_import_sld() -> CommandDescriptor {
    CommandDescriptor {
        title: "SLD'den görünüş al".into(),
        summary: "path'teki (ya da text'teki) SLD'nin görünüşünü katmanın işleyicisi yapar, tek geri alma adımı (Katman stili): bir alanın değerlerine eşit kurallar kategorili görünüş, bir alanın aralıkları aralıklı görünüş, süzgeçsiz tek kural tek simge, ötekiler KentOS'un ifadesine çevrilen süzgeçleriyle kurallı görünüş olur; ölçek aralıkları ve ElseFilter korunur. \
                  SE'nin dolgusu, çizgisi (kesikler, uç, köşe, kaydırma), iyi bilinen işaretleri, saydamlıkları ve birimleri (piksel 0,28 mm kâğıt, metre) alınır; dış resim, işaretli çizgi ve desenli dolgu, etiket ve raster simgeleyicisi, çevrilemeyen süzgeç alınmaz, import_losses ile söylenir. \
                  CBS yazılımlarının, harita sunucularının ve KentOS'un yazdığı SLD 1.0 ve 1.1 okunur; birden çok görünüşten ilki alınır. Katman aynı görünüşteyse adım yazılmaz (changed false). plan dosyayı okur, hiçbir şey yazmaz."
            .into(),
        aliases: vec!["sldin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Başka bir yazılımın yazdığı parsel görünüşü".into(),
            input: json!({ "layer": "parsel", "path": "/veri/parsel.sld" }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_SLD)
    }
}

// A layer's look as a QML layer style file, out and in (docs/adr/0555).
fn file_export_qml() -> CommandDescriptor {
    CommandDescriptor {
        title: "Görünüşü QML olarak dışa aktar".into(),
        summary: "Katmanın görünüşünü (işleyicisini, yoksa katmanın renk, çizgi tipi, kalınlık, dolgu ve nokta simgesini) QML stil dosyası olarak path'e (.qml) yazar; QML okuyan CBS yazılımları açar. \
                  Tek simge, kategorili (Diğerleri: NULL sınıfı), aralıklı ve kurallı görünüş (iç içe kurallar, ölçek aralıkları, ELSE, kapalı kural) QML'in aynı türüyle; kuralların süzgeci QML'in ifadesiyle (\"Ad\" = 'x'): alanın sayı ya da metinle karşılaştırması, arasında, boş, gibi, ve, veya ve değil. \
                  Simgeler: basit dolgu, basit çizgi (renk, kalınlık, kesikler, uç, köşe, halkalar), şekil işaretleri (on beş şekil; döndürme saat yönüyle), merkez işareti; birimler mm, piksel ve haritada metre olarak kalır, simgenin saydamlığı ve kapalı katman korunur. \
                  QML tek geometri türü içindir: alanlar, sonra çizgiler, sonra noktalar; öbürleri, tarama, degrade, desen ve resim dolgusu, işaretli çizgi, SVG ve yazı işareti, veriye göre değer ve efektler yazılmaz, export_losses ile söylenir. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["qmlout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel katmanının görünüşü".into(),
            input: json!({ "path": "/veri/parsel.qml", "layer": "parsel", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_QML)
    }
}

fn file_import_qml() -> CommandDescriptor {
    CommandDescriptor {
        title: "QML'den görünüş al".into(),
        summary: "path'teki (ya da text'teki) QML stil dosyasının görünüşünü katmanın işleyicisi yapar, tek geri alma adımı (Katman stili): QML'in tek simge, kategorili, aralıklı ve kurallı görünüşü KentOS'un aynı türü olur; birden çok değerli sınıf her değer için bir sınıf, NULL sınıfı Diğerleri, kuralların süzgeci KentOS'un ifadesine çevrilir (IN de). \
                  Basit dolgu (kenarı ayrı çizgi), basit çizgi (Qt'nin kesik desenleri ya da özel kesikler), basit işaret ve merkez dolgusu, simgenin saydamlığı, kapalı katman, mm, nokta, inç, piksel ve harita birimi alınır. \
                  Başka simge katmanları, fırça desenleri, veriye bağlı değerler, etiketler, katmanın saydamlığı ve çevrilemeyen süzgeç alınmaz, import_losses ile söylenir; aralıkların sınır kuralı farkı da söylenir. QML'in 3.x ve 4.x sürümlerinin yazdığı dosyalar okunur. Katman aynı görünüşteyse adım yazılmaz (changed false). plan dosyayı okur, hiçbir şey yazmaz."
            .into(),
        aliases: vec!["qmlin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Başka bir yazılımın yazdığı parsel görünüşü".into(),
            input: json!({ "layer": "parsel", "path": "/veri/parsel.qml" }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_QML)
    }
}

// The layers' looks as a MapLibre GL style, out and in (docs/adr/0560).
fn file_export_maplibre() -> CommandDescriptor {
    CommandDescriptor {
        title: "Görünüşü MapLibre stili olarak dışa aktar".into(),
        summary: "Bir katmanın (layer) ya da görünen bütün katmanların görünüşünü MapLibre GL stili (sürüm 8) olarak path'e (.json) yazar; MapLibre okuyucuları ve CBS yazılımlarının vektör karo stili açar. \
                  Her katmanın nesneleri sourceUrl verilmezse WGS 84 GeoJSON olarak stilin yanına yazılır (tek katmanda <ad>.geojson, birden çokta <ad>.<katman kimliği>.geojson) ve stilin kaynağı o dosyadır; sourceUrl verilirse kaynak o adrestir (vektör karo ya da GeoJSON adresi), katman adı source-layer olur. \
                  Nesnelerin Z'leri GeoJSON'a yazılmaz: MapLibre GeoJSON kaynağını iki boyutlu karolara çevirir ve kotu çizmez; Z'si bırakılan nesneler export_losses ile sayılır. \
                  Katmanlar alan, çizgi ve daire (circle) katmanlarına yazılır: tek simge sabit değerlerle, kategorili görünüş `match` ile, aralıklı görünüş `step` ile (sınıflar aynı yapıdaysa her simge katmanı için tek stil katmanı, değilse sınıf başına katman ve süzgeç), kurallar MapLibre'nin ifade süzgeciyle (iç içe kurallar üst kuralın süzgeciyle, ELSE öncekilerin değili, ölçek aralıkları yakınlaştırma düzeyi olarak); etiketler yazı (symbol) katmanı olarak, metin şablonu `concat` ile. \
                  Birimler: mm 96 dpi'de CSS pikseline çevrilir (1 mm = 96/25,4 px), piksel kalır, metre ekvatordaki ölçüyle yakınlaştırmayla büyüyen piksel olur; simgenin ve katmanın saydamlığı katılır, katman görünürlüğü yalnız görünen katmanları seçer. \
                  Daire dışındaki işaret şekilleri, tarama, degrade, desen ve resim dolgusu, işaretli çizgi, SVG ve yazı işareti, veriye göre değer, efektler ve etiketin çağrı çizgisi, zemini, gölgesi gibi ayarları MapLibre'de yoktur; export_losses ile söylenir. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["maplibreout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsel katmanı, GeoJSON'u yanında".into(),
                input: json!({ "path": "/veri/parsel.json", "layer": "parsel", "overwrite": true }),
                output: None,
            },
            CommandExample {
                title: "Görünen katmanlar, kendi vektör karolarına".into(),
                input: json!({ "path": "/veri/harita.json", "sourceUrl": "https://karo.example.org/{z}/{x}/{y}.pbf" }),
                output: None,
            },
        ],
        ..types::of(crate::FILE_EXPORT_MAPLIBRE)
    }
}

fn file_import_maplibre() -> CommandDescriptor {
    CommandDescriptor {
        title: "MapLibre stilinden görünüş al".into(),
        summary: "path'teki (ya da text'teki) MapLibre GL stilinin (sürüm 8) fill, line ve circle katmanlarının görünüşünü katmanların işleyicisi yapar, hepsi tek geri alma adımı (Katman stili). Stil katmanı KentOS katmanınındır: metadata kentos:layer katmanın kimliğiyse (KentOS'un yazdığı stil), yoksa source-layer ya da id katmanın kimliği ya da adıysa, from verilmişse source-layer ya da id from ise. layer verilirse o katmanın, verilmezse stilin katmanı olduğu her katmanın. \
                  Bir alanın `match`i kategorili, `step`i aralıklı, süzgeçli katmanlar kurallı işleyici, hiçbiri yoksa tek simge olur; süzgeç (ifade ve eski biçim: ==, !=, <, in, has, all, any, !, match) KentOS'un ifadesine çevrilir; geometri türü süzgeci hangi simgenin olduğunu söyler; pikseller piksel, yakınlaştırmayla büyüyen metre genişlikleri metre olur; yakınlaştırma düzeyleri ölçek aralığı olur. \
                  Etiket (symbol) katmanları, başka katman türleri, yakınlaştırmaya göre eğriler, case ve başka ifadeler, çevrilemeyen süzgeç, desen ve kaydırma gibi özellikler alınmaz, import_losses ile söylenir. Katman aynı görünüşteyse adım yazılmaz (changed false). plan dosyayı okur, hiçbir şey yazmaz."
            .into(),
        aliases: vec!["maplibrein".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "KentOS'un yazdığı stil, bütün katmanlar".into(),
            input: json!({ "path": "/veri/harita.json" }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_MAPLIBRE)
    }
}

fn file_export_dxf() -> CommandDescriptor {
    CommandDescriptor {
        title: "DXF dışa aktar".into(),
        summary: "Çizimi DXF R2007 dosyası olarak yazar: bütün nesneler ya da layers'ın katmanlarındakiler, katmanlarıyla; DXF'in tutamadıkları KentOS verisiyle. \
                  Dosya yarım kalmaz: geçici adla yazılır, diske indirilir, geri okunup denetlenir, sonra tek adımda yerine konur; eski dosya ancak yenisi tamsa gider. overwrite verilmezse var olan dosya reddedilir (file_exists). \
                  plan dosyayı yazmadan yazılacak olanı söyler (nesneler, katmanlar, baytlar, yazıcının raporu). Çizimi değiştirmez ve geri alma adımı değildir: çizimin geri alması dosyayı geri almaz. Çoklu çizginin genişlik/yay/kot kaybı varsayılan olarak polyline_geometry_loss ile reddedilir; yalnız allowPolylineLoss=true kayıp raporuyla yaklaşık dönüşümü kabul eder."
            .into(),
        aliases: vec!["dxf".into(), "dxfout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün çizim".into(),
            input: json!({ "path": "/tmp/kat-plani.dxf", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_DXF)
    }
}

fn file_export_dwg() -> CommandDescriptor {
    CommandDescriptor {
        title: "DWG dışa aktar".into(),
        summary: "Çizimi seçilen binary DWG biçiminde yazar (version: AC1014, AC1015, AC1018, AC1021, AC1024, AC1027 veya varsayılan AC1032). Ürün yılı binary biçim yılı değildir. acadrust kodeğiyle (MPL-2.0) bellekte dönüştürür, kullanılan sürüm raporun codec bilgisindedir; dosya dışarı gönderilmez: bütün nesneler, uids ile seçilenler ya da layers'ın katmanlarındakiler, katmanlarıyla; DWG'in tutamadıkları KentOS verisiyle. \
                  Dosya yarım kalmaz: geçici adla yazılır, diske indirilir, geri okunup denetlenir, sonra tek adımda yerine konur; eski dosya ancak yenisi tamsa gider. overwrite verilmezse var olan dosya reddedilir (file_exists). \
                  plan dosyayı yazmadan yazılacak olanı söyler (nesneler, katmanlar, baytlar, yazıcının raporu). Çizimi değiştirmez ve geri alma adımı değildir: çizimin geri alması dosyayı geri almaz. Çoklu çizginin genişlik/yay/kot kaybı varsayılan olarak polyline_geometry_loss ile reddedilir; yalnız allowPolylineLoss=true kayıp raporuyla yaklaşık dönüşümü kabul eder."
            .into(),
        aliases: vec!["dwg".into(), "dwgout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün çizim".into(),
            input: json!({ "path": "/tmp/kat-plani.dwg", "overwrite": true, "version": "AC1032" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_DWG)
    }
}

// Dışa aktarma kaybı denetimi (plan/map-cad.md MAP-17, docs/adr/1660).
fn file_exchange_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dışa aktarma kaybı denetimi".into(),
        summary: "Çizimi (layers boşsa biçimin yazıcısının varsayılan katmanlarını) seçilen değişim biçimine (gpkg, parquet, fgb, gml, shp, dxf) KentOS'un yazıcısıyla geçici bir dosyaya yazar, KentOS'un aynı biçim okuyucusuyla çizimin boş bir kopyasına (ayarlar ve katmanlar; nesne, blok tanımı ve ilişki olmadan: geri okunanlar okuyucunundur) geri okur ve nesne nesne karşılaştırır; dosya silinir, açık çizim değişmez. \
                  Eşleme: kalıcı kimliği aynı olan, yoksa sınıfı (nokta, çizgi, alan) aynı ve kutu merkezi en yakın nesne. \
                  Sayısal (numeric): geri okunan her köşenin özgün geometriye uzaklığı (çizgi, yay, daire kesin; elips, eğri, NURBS 1024 parçalık çevreyle), köşe sayısı aynıysa kot ve ölçü farkı, uzunluk ve alan farkı; en büyükleri, en büyük kaymanın nesnesi ve toleransı (metre, varsayılan 0,001) aşanların sayısı. \
                  Anlamsal (losses): notWritten (türüne göre), kindChanged (circle → polygon gibi), chorded (eğri kirişe döndü), zLost, zAdded, mLost, attrLost, attrChanged, attrAdded (öznitelik adıyla), styleLost (color, lineWeight, symbol), identityLost (kalıcı kimlik korunmadı), extra (eşleşmeyen geri okunan), blockChanged (blok başka tanımla geri okundu: ad, taban, nesnelerin türü ve yeri, ekin ölçeği, dönüklüğü, aynası; blok adıyla), tableChanged (tablonun cells, sizes ya da merges'i değişti), relationLost (yazılan katmanlar arasındaki proje ilişkisi geri okunmadı ya da anahtarı ana nesneye ulaşmıyor; ilişkinin adıyla); her biri sayısı ve özgün nesnelerin kimlikleriyle (en çok 100). Yazıcının ve okuyucunun uyarıları writer ve reader'da. \
                  Sonuç KentOS'un yazıcısıyla okuyucusunun birlikte yaptığıdır; başka bir programın okuduğu kendisinindir. \
                  Retler: invalid_tolerance, layer_not_found (layers[i]), yazıcının kendi reddi (export.<alan>), exchange_unreadable, file_unwritable."
            .into(),
        aliases: vec!["aktarmakaybi".into(), "kayipraporu".into(), "roundtrip".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Çizimin GeoPackage gidiş-dönüşü".into(),
            input: json!({ "format": "gpkg" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXCHANGE_CHECK)
    }
}

// Destek matrisi (plan/map-cad.md MAP-17, docs/adr/1880).
fn file_exchange_matrix() -> CommandDescriptor {
    CommandDescriptor {
        title: "Destek matrisi".into(),
        summary: "Çizimi istenen biçimlerin (formats; boşsa altısı: gpkg, parquet, fgb, gml, shp, dxf) her biriyle file.exchange.check'in gidiş-dönüşünden geçirir (layers ve tolerance onunki gibi) ve her biçimin neyi koruduğunu, yaklaşıklaştırdığını, dönüştürdüğünü, eklediğini ya da kaybettiğini satır satır verir: objects (yazılmayan nesneler, türleriyle), kinds (circle → polygon), curves (kirişe dönen eğriler), z (kaybolan, yoksa eklenen kot), m, attributes (kaybolan, yoksa değişen, yoksa eklenen; adlarıyla), style, identity (kalıcı kimlik), position (toleransı aşan köşeler; en büyük kayma), extra (eşleşmeyen geri okunan), blocks ve tables (yazılmayan ekler ya da tablolar kaybolur, başka türe dönen ya da değişen dönüşür), relations (geri okunmayan proje ilişkileri, adlarıyla). Hücre: format, state (kept, approximated, converted, added, lost), count, detail. Her biçimin denetim cevabı da checks'te. Açık çizim değişmez. \
                  Retler: file.exchange.check'inkiler (invalid_tolerance, layer_not_found, yazıcının kendi reddi, exchange_unreadable, file_unwritable), biçimin yolu formats[i] altında."
            .into(),
        aliases: vec!["destekmatrisi".into(), "bicimmatrisi".into(), "exchangematrix".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Çizimin altı biçimle destek matrisi".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::FILE_EXCHANGE_MATRIX)
    }
}

// Kurtar (docs/adr/1013), held by fixtures/commands/v1/file.recover.json.
fn file_recover() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bozuk çizimi kurtar".into(),
        summary: "Normal okuyucunun açmadığı bir .kcad dosyasından (path) okunabilen her şeyi ayrı bir kopyaya yazar (target; verilmezse kaynağın yanında <ad>-kurtarilan.kcad). Kaynak yalnız okunur, üzerine hiçbir zaman yazılmaz; kopya var olan bir dosyanın üzerine yazılmaz (file_exists). \
                  Özeti tutmayan, kesik ya da sonunda fazla baytı olan dosya da okunur; yük kesildiği yere kadar okunur. Kurtarılan her parça normal okuyucunun bütün kurallarından geçer: okunmasını engelleyen çizim bölümü (document.<anahtar>) ve tek başına okunmayan nesne (entities[i], kalıcı kimliğiyle) çıkarılır, okuyucunun kendi koduyla ve sözüyle lost'ta listelenir. Kesik dosyada kaybolan zorunlu bölümler (ayarlar, etkin katman) boş çizimin değeriyle konur ve söylenir: koordinat sistemi bilinmez, yeniden atanmalıdır. \
                  Sağlam okunan dosya whole: true ile söylenir, kopya yazılmaz. plan yazmadan söyler. Açık çizimi değiştirmez, geri alma adımı değildir. \
                  Retler: invalid_file_path, file_not_found, file_exists, kcad_unrecoverable, file_unwritable."
            .into(),
        aliases: vec!["kurtar".into(), "recover".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bozuk çizimin kurtarılan kopyası".into(),
            input: json!({ "path": "/tmp/pafta.kcad" }),
            output: None,
        }],
        ..types::of(crate::FILE_RECOVER)
    }
}

// WBLOCK (docs/adr/0316 §3).
fn file_export_block() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bloğu dosyaya yaz".into(),
        summary: "Bir bloğu (block) ya da kalıcı kimlikleriyle verilen nesneleri (uids) yeni bir .kcad çizimi olarak yazar: kullandıkları katmanlar, iç içe bloklar, stiller, kitaplık öğeleri ve proje ayarlarıyla. \
                  base çizimin başlangıcına (0, 0) gelir; blokta verilmezse bloğun taban noktasıdır, nesnelerde verilmezse nesneler yerinde kalır. Bloğun kendi katmanındaki nesneler 0 katmanına yazılır. \
                  Dosya yarım kalmaz: geçici adla yazılır, geri okunup denetlenir, tek adımda yerine konur; overwrite verilmezse var olan dosya reddedilir (file_exists). \
                  plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir. Dosyadan blok almak file.import.block'tur."
            .into(),
        aliases: vec!["wblock".into(), "blokyaz".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kapı bloğu kendi dosyasına".into(),
            input: json!({ "path": "/tmp/kapi-90.kcad", "block": "01925f3e-7c1c-7b22-8d33-4c5e6f708192" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_BLOCK)
    }
}

fn file_export_pdf() -> CommandDescriptor {
    CommandDescriptor {
        title: "PDF olarak yazdır".into(),
        summary: "Projenin pafta kitabını PDF olarak yazar: sheets'teki paftalar (yoksa hepsi, kitabın sırasıyla), her biri bir sayfa; projenin sistemi transverse Mercator ise GeoPDF. \
                  Vektör haritaların yazıları aranabilir kalır; zengin stiller seçili dpi ile resme çevrilir, notes nedeni ve çözünürlük sınırını söyler. Pafta çekirdeğinin bulguları findings içindedir. Dosya DXF'teki gibi yarım kalmadan yazılır; overwrite verilmezse var olan dosya reddedilir. \
                  plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir: çizimin geri alması dosyayı geri almaz."
            .into(),
        aliases: vec!["pdf".into(), "yazdir".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Job,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kitabın bütün paftaları".into(),
            input: json!({ "path": "/tmp/paftalar.pdf" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_PDF)
    }
}

fn file_preflight_sheets() -> CommandDescriptor {
    CommandDescriptor {
        title:"Baskı öncesi tam denetim".into(),summary:"Dosya yazmadan pafta yerleşimini, fontları, kaynakları, açıklama ilişkilerini, görünüm kilidini ve nihai fiziksel resim çözünürlüğünü denetler. Yerel kaynaklar gerçek PDF hattında okunur; desteklenmeyen görünür içerik açık hata olarak bildirilir. Plan/execute aynı salt okuma raporudur; iptal edilebilir.".into(),aliases:vec!["PAFTADENETLE".into()],effect:CommandEffect::Query,headless:true,requires:vec![CommandRequirement::Document],permissions:vec![],undo:CommandUndo::None,cost:CommandCost::Job,capabilities:None,examples:vec![CommandExample{title:"Kitabın tamamını denetle".into(),input:json!({}),output:None}],
        ..types::of(crate::FILE_PREFLIGHT_SHEETS)
    }
}

fn file_publish_sheets() -> CommandDescriptor {
    CommandDescriptor {
        title:"Paftaları toplu yayınla".into(),
        summary:"Seçilen paftaları açık sırasıyla tek veya ayrı PDF olarak yeni/boş bir teslim klasörüne yayınlar. Ayrı dosyalarda {index}, {sheet}, {id} ad şablonu; çakışan adlara sabit sayısal ek. Her pafta kendi dpi ayarını korur; açık dpi bütün yayın için geçerlidir. plan dosya yazmadan çıktı adlarını, kaynak pinini ve pafta bazlı kaynak/ön denetim raporunu verir; hatalı set yayınlanmaz. Bütün klasör tek seferde görünür olur; iptalde kısmi teslim bırakılmaz. İş ilerlemesi sayfa sınırlarında güncellenir. yayin.json çıktı özetlerini, kaynak sürümünü ve her sayfanın kaynak nesnelerini içerik özetleriyle taşır; çizimin geri alması teslim dosyalarını kaldırmaz. previous ile önceki bir teslimin güncellemesi yeni klasöre yayınlanır: sayfası aynı çizen ve PDF'i teslim edilen baytları taşıyan pafta baytı baytına ve kendi tarihiyle kopyalanır (carried), öbürleri bugünün tarihiyle yeniden üretilir; önceki teslim olduğu gibi kalır. Değişip revizyonu ilerletilmeyen paftaya revision_unchanged uyarısı. Yalnız ayrı PDF'lerle, devam ettirilebilir yayın olmadan; geo, layers, dpi ya da bağlı resimler önceki teslimdekinden başkaysa hiçbir sayfa kopyalanmaz. bim ile BIM ruhsat paketi (Dijital Proje Yön. Md. 9/1, 15): aynı sabitlenmiş çizimden binanın IFC modeli (EK-2 adıyla) ve model kalite kontrol formunun kaydı (kalite-kontrol-formu.json) paftaların yanına yazılır; model klasörden geri okunur, standart kural paketi (dijital-proje) paftaları, paketi, formun 21 sorusunu ve müellifin answers ile verdiği cevapları denetler; kalan her bulgu (cevapsız ya da Hayır cevaplı soru dahil) hatadır ve hiçbir şey yayımlanmaz. Rapor beş sonucu (okunuyor, şema, Türkiye profili, model ile pafta uyumu, idare kabulü) ve formun satırlarını ayrı verir; teslim listesi modeli ve formu da sayar. PDF/A ve ayrı PDF'ler ister; Python yoksa bim_rule_unavailable.".into(),
        aliases:vec!["PAFTAYAYINLA".into()],effect:CommandEffect::Query,
        headless:true,requires:vec![CommandRequirement::Document],permissions:vec![],undo:CommandUndo::None,cost:CommandCost::Job,
        capabilities:None,
        examples:vec![CommandExample{title:"Paftaların tamamı, ayrı PDF dosyaları".into(),input:json!({"path":"/tmp/pafta-teslimi","mode":"separate","naming":"{index}-{sheet}"}),output:None},CommandExample{title:"Önceki teslimin güncellemesi: yalnız değişen paftalar yeniden üretilir".into(),input:json!({"path":"/tmp/pafta-teslimi-2","mode":"separate","previous":"/tmp/pafta-teslimi"}),output:None}],
        ..types::of(crate::FILE_PUBLISH_SHEETS)
    }
}

// Yayın durumu (docs/adr/1090 §6): a delivery against the drawing now, page by page.
fn file_publish_status() -> CommandDescriptor {
    CommandDescriptor {
        title:"Yayın durumu".into(),
        summary:"Bir teslim klasörünün son yayınını çizimin şimdiki hâliyle sayfa sayfa karşılaştırır; dosya yazmaz. Her paftanın sayfası başlık bağlamı (kullanıcı, tarih) olmadan yeniden çizilir ve içerik özeti yayındakiyle karşılaştırılır: current (aynı), stale (değişti; yeniden yayınlayın), failed (şimdi üretilemiyor), fileChanged (teslim edilen PDF eksik ya da değişmiş), removed (kitapta yok), unpublished (yayında yok), unknown (özetsiz eski yayın). Çizimin şimdiki kaynak pini (current) ile yayının kaynağı (published) ayrı verilir; stale yeniden üretilecek paftaları yayın sırasıyla listeler ve file.publish.sheets'in sheets girdisine olduğu gibi verilir. Durdurulan ya da başarısız devam edilebilir bir yayın (resumable) için stopped: neden, bitmiş ve kalan sayfalar, bulgular ve resume ile devam edilip edilemeyeceği. Her sayfanın teslim tarihi (date) ve kaynaklarının teslimden beri değişimi (changes): içeriği değişen, sayfaya giren ve sayfadan çıkan nesneler kalıcı kimlikleriyle, paftanın kendi kaydının değişip değişmediği ve değişen proje parçaları (settings, layers, styles, blocks, book, resources).".into(),
        aliases:vec!["YAYINDURUMU".into()],effect:CommandEffect::Query,
        headless:true,requires:vec![CommandRequirement::Document],permissions:vec![],undo:CommandUndo::None,cost:CommandCost::Job,
        capabilities:None,
        examples:vec![CommandExample{title:"Teslim klasörünün güncelliği".into(),input:json!({"path":"/tmp/pafta-teslimi"}),output:None}],
        ..types::of(crate::FILE_PUBLISH_STATUS)
    }
}

// Gelen paketi incele (docs/adr/8104): the administration's review of a package as it came.
fn file_review_package() -> CommandDescriptor {
    CommandDescriptor {
        title: "Gelen paketi incele".into(),
        summary: "İdarenin inceleyeni için: gelen paketi (yayın klasörü: yayin.json, PDF/A paftalar, IFC modeli, model \
                  kalite kontrol formu; ya da başka bir programın yazdığı tek bir .ifc) müellifin çizimi olmadan okur \
                  ve katman katman denetler; hiçbir şey yazmaz. Olgular dosyaların kendisinden ölçülür, kararı \
                  dijital-proje paketinin kuralı (dijital_proje.inceleme) verir. Katmanlar: paket (listedeki her dosya \
                  var mı, baytı ve SHA-256'sı listedeki mi, listede olmayan dosya, model, pafta ve form var mı), pafta \
                  (PDF/A-2 kimliği ve ISO 19005-2 kuralları, yalnız görüntüden oluşan taranmış sayfa, paftanın içindeki \
                  kaynağın çizim revizyonu paketinkiyle aynı mı), model (okunuyor mu, şema, EK-9 formunun dosyadan \
                  cevapladığı sorular ve zorunlu alanlar; bulgu nesneleri GlobalId'leriyle), konum (modelin koordinat \
                  sistemi system ile verilen idarenin sistemi ve dilimi mi; system verilmezse değerlendirilmez), form \
                  (müellifin cevabı dosyadan ölçülenle aynı mı, form teslim edilen modelin mi). Çıktı: dosyalar (ad, \
                  tür, listede mi), modelin adı, katmanlar (tutuyor mu, söz), bulgular (katman, kod, hata mı, ileti, \
                  onarım, dayanak, dosya, nesneler) ve formun 21 satırı (müellifin cevabı, KentOS'un, uyuşuyor mu). \
                  Retler: invalid_file_path, review_rule_unavailable (Python yok)."
            .into(),
        aliases: vec!["PAKETINCELE".into(), "GELENPAKET".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Job,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Gelen ruhsat paketi, idarenin sistemi TUREF / TM33".into(),
            input: json!({"path": "/gelen/260123", "system": 5255}),
            output: None,
        }],
        ..types::of(crate::FILE_REVIEW_PACKAGE)
    }
}
