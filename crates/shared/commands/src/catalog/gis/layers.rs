//! The catalog's descriptors of GIS layers: their data, fields, labels, rules, states and scenarios.

use super::*;
use serde_json::json;

// Zaman ayarları (docs/adr/0210 §11), held together by fixtures/commands/v1/cad.layers.time.json.
pub(super) fn cad_layers_time() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanın zamanı".into(),
        summary: "Katmanın zaman ayarını yazar ya da kaldırır (time verilmezse ya da null ise): nesnelerin başlangıcı (anlık katmanda anı) ve bitişi hangi özniteliklerdedir, kimlik alanı (iki zamanı karşılaştırmanın anahtarı) ve Birikimli (nesne başlangıcından sonra hep görünür). \
                  Değerler öznitelik metnidir: YYYY-AA-GG ya da GG.AA.YYYY, isteğe bağlı saat (T ya da boşlukla SS:DD[:ss[.kesir]]) ve saat dilimi (Z, +SS:DD …); boş başlangıç ya da bitiş açık uçtur. \
                  Zaman sürgüsü, Yeni sürüm oluştur ve Sona erdir bu ayarı kullanır; sürgü bir görünümdür, çizimi değiştirmez. \
                  Katman ağacının değişikliğidir: tek geri alma adımı “Zaman ayarları”; ayar aynıysa hiçbir şey yazılmaz. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsellerin geçerlilik aralığı, parsel numarası anahtar".into(),
                input: json!({
                    "layer": "parsel",
                    "time": { "start": "gecerlilik_baslangic", "end": "gecerlilik_bitis", "key": "parsel_no" }
                }),
                output: Some(json!({ "layer": "parsel", "changed": true, "revision": "27" })),
            },
            CommandExample {
                title: "Olaylar: yalnız tarih, birikimli".into(),
                input: json!({ "layer": "ariza", "time": { "start": "tarih", "cumulative": true } }),
                output: None,
            },
            CommandExample {
                title: "Zamanı kaldır".into(),
                input: json!({ "layer": "parsel" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_TIME)
    }
}

// Senaryo oluştur and Senaryoyu uygula (docs/adr/0210 §9, §11), held together by
// fixtures/commands/v1/cad.scenarios.edit.json.
pub(super) fn cad_scenarios_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Senaryo".into(),
        summary: "Bir senaryo oluşturur (create) ya da birini mevcut duruma uygular (apply); tek geri alma adımı, adı işlemin. \
                  Senaryo ağacın en üstünde, senaryo olarak işaretli bir gruptur: verilen ana katmanların (senaryo dışındaki katmanların) her biri için aynı adlı, aynı stil, alanlar, zaman ayarı ve kenetle bir katman açılır, kaynağının yerine geçer (replaces); copyObjects açıksa (varsayılan) nesneleri yeni kimliklerle kopyalanır. Kilitli kaynağın nesneleri kopyalanmaz (layer_locked). \
                  apply: senaryonun bir ana katmanın yerine geçen her katmanı, o katmanın nesnelerini kendi nesneleriyle değiştirir (nesneler kimliklerini korur) ve silinir; grup senaryo olmaktan çıkar, öbür katmanlarıyla sıradan bir grup olarak kalır (katmanı kalmazsa silinir). \
                  Bir senaryoyu göstermek (grubunu görünür, yerine geçtiği ana katmanları gizli yapmak) bir görünümdür, komut değildir. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Yol genişletme önerisi: yollar ve parseller kopyalanır".into(),
                input: json!({
                    "operation": "create",
                    "name": "Yol genişletme A",
                    "layers": ["yol", "parsel"],
                    "note": "12 m'lik yol önerisi"
                }),
                output: Some(json!({
                    "scenario": "layer-21",
                    "layers": [{ "base": "yol", "layer": "layer-22" }, { "base": "parsel", "layer": "layer-23" }],
                    "kept": [],
                    "objects": 48,
                    "removed": 0,
                    "revision": "31"
                })),
            },
            CommandExample {
                title: "Seçilen öneriyi mevcut duruma uygula".into(),
                input: json!({ "operation": "apply", "scenario": "layer-21" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SCENARIOS_EDIT)
    }
}

// Katman süzgeci (docs/adr/0211 §5), held together by fixtures/commands/v1/cad.layers.filter.json.
pub(super) fn cad_layers_filter() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katman süzgeci".into(),
        summary: "Katmanın süzgecini yazar ya da kaldırır (filter verilmezse ya da null ise): yalnız süzgeçten geçen nesneler çizilir, seçilir, kenetlenir, Öznitelik tablosunda, İşlemler'de ve Veride ara'da görünür. \
                  Süzgeç bir ifadedir (İfadeyle seç'in dili: Nitelik = 'Arsa' ve $alan > 500; doğru olan geçer, yanlış, boş ya da hatalı olan geçmez; $sıra ve $ölçek kullanılamaz) ya da nesnelerin kalıcı kimlik listesidir (Seçimden süzgeç) ya da ikisi birden (ikisinden de geçmeli). \
                  Süzgeç görünümdür: nesneler silinmez, dosya alışverişi ve komutlar bütün nesnelerle çalışır. \
                  Sonuç süzgeçten geçen ve katmanın bütün nesne sayısıdır. Katman ağacının değişikliğidir: tek geri alma adımı “Katman süzgeci”; süzgeç aynıysa hiçbir şey yazılmaz. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Yalnız büyük arsalar".into(),
                input: json!({ "layer": "parsel", "filter": { "expression": "Nitelik = 'Arsa' ve $alan > 500" } }),
                output: Some(json!({ "layer": "parsel", "changed": true, "passed": 12, "total": 68, "revision": "28" })),
            },
            CommandExample {
                title: "Yalnız bu iki nesne (seçimden)".into(),
                input: json!({
                    "layer": "parsel",
                    "filter": { "objects": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2001", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2002"] }
                }),
                output: None,
            },
            CommandExample {
                title: "Süzgeci kaldır".into(),
                input: json!({ "layer": "parsel" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_FILTER)
    }
}

// Veri katmanının düzenleme oturumu (docs/adr/9103 §3), held together by
// fixtures/commands/v1/cad.layers.session.json.
pub(super) fn cad_layers_session() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri katmanının düzenleme oturumu".into(),
        summary: "Bir veri katmanını düzenlemeye açar, değişikliklerini tablosuna yazar, geri alır ya da düzenlemeyi bitirir. \
                  Değişiklikler kaydedilene kadar çizimde bekler: katmana çizilen nesne yeni satırdır; take ile anahtarından alınan satır, nesne komutlarıyla değiştirilen, taşınan ya da silinen bir nesne olur; delete satırları anahtarlarıyla, almadan siler (bir geri alma adımı). \
                  action: start (düzenlemeye aç; düzenleme değildir), save (her katmanın değişikliklerini tablosuna tek işlemle yazar, katman açık kalır), rollback (değişiklikleri bırakır, katman açık kalır), cancel (bırakır ve kapatır), stop (değişikliği olmayan katmanı kapatır), take, delete, status (oturumu söyler, hiçbir şey yazmaz). \
                  layers verilmezse düzenlenen bütün katmanlar (save, rollback, cancel, stop, status); start en az bir, take ve delete tek bir katman ister; keys 1–10 000 anahtar. \
                  Tablonun reddettiği kayıtta o katmana hiçbir şey yazılmaz, değişiklikleri bekler; birkaç katman kaydedilirken yazılamayanlar uyarıyla söylenir. Kaydedilen satır buradan geri alınmaz. \
                  Başkasının aldığınızdan sonra değiştirdiği ya da sildiği satır kaydı durdurur (rows_changed): conflicts kaydetmenin karşılaşacağı çakışmaları alan alan ilk, sizin ve tablodaki değerleriyle söyler, hiçbir şey yazmaz; save'in choices'ı her çakışmayı seçer (alan ve şekil için mine ya da theirs, bir yanda silinmiş satır için row), satırlar seçildiği gibi kurulur (bir geri alma adımı, Çakışmayı çöz) ve yazılır, tablo bir kez daha denetlenir. Seçilmeyen çakışma rows_changed, çakışmayan seçim clash_choice; force hepsinin üstüne yazar."
            .into(),
        aliases: vec!["duzenlemeoturumu".into(), "verikaydet".into(), "duzenlemeyibaslat".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselleri düzenlemeye aç".into(),
                input: json!({ "action": "start", "layers": ["parseller"] }),
                output: None,
            },
            CommandExample {
                title: "İki parseli değiştirmek için çizime al".into(),
                input: json!({ "action": "take", "layers": ["parseller"], "keys": [492776, 492777] }),
                output: None,
            },
            CommandExample {
                title: "Düzenlenen bütün katmanları kaydet".into(),
                input: json!({ "action": "save" }),
                output: None,
            },
            CommandExample {
                title: "Kaydetmenin karşılaşacağı çakışmaları alan alan oku".into(),
                input: json!({ "action": "conflicts", "layers": ["parseller"] }),
                output: None,
            },
            CommandExample {
                title: "Kullanım benim değerim, alan tablodaki kalsın; sonra kaydet".into(),
                input: json!({ "action": "save", "layers": ["parseller"], "choices": [
                    { "layer": "parseller", "key": 492776, "fields": { "kullanim": "mine", "alan": "theirs" } }
                ] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_SESSION)
    }
}

// Veri katmanının satırları (docs/adr/9102 §4), held together by fixtures/commands/v1/cad.layers.rows.json.
pub(super) fn cad_layers_rows() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri katmanının satırları".into(),
        summary: "Bir veri katmanının satırlarını kaynağından okur (GeoPackage dosyası ya da PostGIS tablosu); Öznitelik tablosu sayfalarını bununla okur. Hiçbir şey yazmaz. \
                  bbox (projenin sisteminde batı, güney, doğu, kuzey) kutusu ona değen satırları, keys o anahtarlı satırları, search alanlarından birinde o sözcükleri (büyük-küçük harf Türkçe kurallarla ayırt edilmeden) geçen satırları, filter İfadeyle seç'in dilindeki koşulu sağlayan satırları tutar; hepsi birlikte uygulanır. \
                  order alan alan sıralar (metin Türk alfabesinin sırasıyla, boş değerler sonda), sonra anahtarla; offset kaç satırın atlanacağı, limit sayfanın satır sayısı (0–1 000; verilmezse 100). \
                  count bütün tutulan satırları sayar (total), allKeys hepsinin anahtarını sırasıyla verir (keys). fields dönen alanlar (verilmezse tablonun sırasıyla hepsi), geometry satırın geometrisini projenin sisteminde WKT olarak verir. \
                  Süzgeç yoksa her şey kaynakta yapılır (checked: source); süzgeç varsa kaynağın tuttuğu her satır okunup koşul burada sorulur (checked: here)."
            .into(),
        aliases: vec!["satirlar".into(), "oznitelik".into(), "verioku".into(), "tablo".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsellerin Türk alfabesiyle mahalleye göre ilk sayfası, sayısıyla".into(),
                input: json!({ "layer": "parseller", "order": [{ "field": "mahalle" }], "limit": 50, "count": true }),
                output: None,
            },
            CommandExample {
                title: "Görünümdeki konut parselleri".into(),
                input: json!({
                    "layer": "parseller",
                    "bbox": [600000.0, 4410000.0, 601000.0, 4411000.0],
                    "filter": "kullanim = 'Konut'"
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_ROWS)
    }
}

// Katmanın sınıfları (docs/adr/9105 §2), held together by fixtures/commands/v1/cad.layers.classes.json.
pub(super) fn cad_layers_classes() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanın sınıfları".into(),
        summary: "Bir katmanın stilindeki sınıfları, katman ağacının katmanın altında listelediği gibi verir: kategorili stilde her kategori ve Diğer değerler, aralıklı stilde her aralık, kurallı stilde her kural (alt kuralları ondan sonra, depth derinliğiyle). Kendi görünüşüyle, tek sembolle ya da tematik bir işleyiciyle çizilen katmanın sınıfı yoktur. Hiçbir şey yazmaz. \
                  Her sınıf: id (c3, other, g2, r0.1), adı, çizilip çizilmediği (enabled; kapalı sınıfın nesnelerini hiçbir sınıf çizmez), İfadeyle seç'in dilinde koşulu (expression; yoksa katmanın bütün nesneleri). \
                  count her sınıfın aldığı nesneleri çizimin kuralıyla sayar (kapalı sınıf da aldığını söyler) ve total katmanın nesne sayısıdır: nesne ilk kategorisine ve sayısını alan ilk aralığa gider, alt kural üst kuralın nesnelerinden alır, değilse kuralı hiçbir açık kardeşin almadığını alır. Veri katmanında satırlar kaynağından bir kez okunur, yalnız sınıfların okuduğu alanlarla. \
                  Sınıflar cad.layers.set ile açılıp kapanır (classVisible, classInvert)."
            .into(),
        aliases: vec!["siniflar".into(), "lejant".into(), "kategoriler".into(), "nesnesayisi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsellerin kullanıma göre sınıfları ve nesne sayıları".into(),
                input: json!({ "layer": "parseller", "count": true }),
                output: None,
            },
            CommandExample {
                title: "Yolların sınıfları".into(),
                input: json!({ "layer": "yollar" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_CLASSES)
    }
}

// Katmanı dışa aktar (docs/adr/9106), held together by fixtures/commands/v1/cad.layers.export.json.
pub(super) fn cad_layers_export() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanı dışa aktar".into(),
        summary: "Bir katmanın nesnelerini (veri katmanında kaynaktaki satırlarını) bir GeoPackage ya da PostGIS tablosuna, bir GeoJSON, Shapefile, CSV ya da KML dosyasına yazar (Dışa aktar › Farklı kaydet…). Veri katmanının satırları kaynaktan parça parça okunur ve geldikçe yazılır. \
                  Ne yazılır: katmanın bütün nesneleri; uids (çizim katmanı) ya da keys (veri katmanı) yalnız seçilenleri, bbox kutuya değenleri, filter İfadeyle seç'in dilindeki koşulu sağlayanları bırakır. fields alanları sırasıyla seçer, to ile yeniden adlandırır, labels ile listeli değerlerin etiketlerini yazar (görünen değer). \
                  geometry nesneleri bir türe çevirir (alanın çevresi çizgi, kapalı çizgi alan olur; çevrilemeyen yazılmaz ve export_skipped ile sayılır), multi çok parçalı yazar, m ölçüyü ekler ya da atar. z verilmezse Z katmandaki gibidir: veri katmanında sütununki, çizim katmanında nesnelerinki (hepsi Z'liyse Z'li, hiçbiri değilse Z'siz, bazısı Z'liyse her nesne kendi Z'siyle; Shapefile ve PostGIS tablosu bunu tutamaz, sorulur: mixed_elevations). z: true Z'siz nesneye 0 verir, eksik kotlu nesneyi yazmaz (export_skipped); z: false Z yazmaz. srid yazılan sistemdir (GeoJSON, projectCoordinates verilmezse, ve KML her zaman WGS 84). \
                  WGS 84'e yazılan GeoJSON'un kotları WGS 84 elipsoit yüksekliği, KML'ninkiler EGM96 kotudur: projenin kotları ancak düşey datumları aynı kalıyorsa olduğu gibi yazılır; değilse ya da projenin kotları söylenmemişken datumu kayıyorsa sorulur (vertical_datum): zMove: geoid kotları biçiminkine çevirir (geoit modeliyle ya da datum kaymasıyla), zMove: drop Z'siz yazar (z_dropped). Çıktının z'si Z'lerin ne olduğunu ve kaç satırın Z'li olduğunu söyler. \
                  existing hedef varken ne olacağıdır: refuse (target_exists), overwriteFile, replaceLayer, append (tabloda olmayan alan field_left_out ile bırakılır; Z tablonun sütununkidir: Z almayan sütuna Z'li, Z isteyene Z'siz nesne ve sütunun tutamadığı z sorulur, unfit_elevations; satırlar sütunun türüyle, sisteminde ve M'siyle yazılır: uymayan nesne export_skipped ile sayılır, sütunun tutmadığı geometry, m ya da srid geometry_mismatch ile reddedilir). options biçime özel seçeneklerdir: description, key, geometryColumn, noSpatialIndex (tablolar), separator ve xy (CSV; Z yazılınca z sütunu da), projectCoordinates (GeoJSON). encoding Shapefile ve CSV'nin kodlaması (utf8, windows1254). metadata GeoPackage tablosuna katmanın veri kümesi bilgisini yazar; addToMap yazılan tabloyu veri katmanı olarak ekler (tek geri alma adımı). plan hiçbir şey yazmadan yazılacak satırları sayar."
            .into(),
        aliases: vec!["disaaktar".into(), "farklikaydet".into(), "export".into(), "geopackageyaz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Konut parselleri bir GeoPackage tablosuna, haritaya eklenerek".into(),
                input: json!({
                    "layer": "parseller", "format": "gpkg", "path": "/veri/konut.gpkg", "name": "konut",
                    "filter": "kullanim = 'Konut'", "addToMap": true
                }),
                output: None,
            },
            CommandExample {
                title: "Seçilen satırlar Windows-1254 bir Shapefile'a".into(),
                input: json!({
                    "layer": "parseller", "format": "shapefile", "path": "/veri/secilen.shp",
                    "keys": [3, 7, 11], "encoding": "windows1254"
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_EXPORT)
    }
}

// Yeni veri katmanı (docs/adr/9107 §7), held together by fixtures/commands/v1/cad.layers.create.json.
pub(super) fn cad_layers_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yeni veri katmanı".into(),
        summary: "CBS projesinde yeni katmanı bir veri kaynağının yeni tablosu olarak yapar: bir GeoPackage dosyasında (dosya yoksa yapılır) ya da bir PostgreSQL şemasında tabloyu kurar ve onu veri katmanı olarak ekler (Yeni katman ▸ Nokta, Çizgi, Alan katmanı…). Nesneleri proje dosyasında değil tablonun satırlarında durur. \
                  table tablonun adıdır (verilmezse katmanın adından üretilir); geometry point, line, area ya da none (geometrisiz kayıt tablosu); multi çok parçalı, z üç boyutlu yapar; srid tablonun sistemidir (verilmezse projeninki). \
                  fields sütunlardır (ad, tür, metinde uzunluk); key anahtar sütunu (fid), geometryColumn geometri sütunu (geom). parent ve index katmanın ağaçtaki yeri. \
                  Tablo kendi işlemiyle yapılır; katmanın eklenmesi tek geri alma adımıdır, geri alınınca katman gider, tablo kaynakta kalır.".into(),
        aliases: vec!["yenikatman".into(), "yenitablo".into(), "newlayer".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Projenin GeoPackage'ında bir direk (nokta) katmanı".into(),
                input: json!({
                    "name": "Direkler", "target": "gpkg", "path": "/veri/sivas.gpkg", "geometry": "point",
                    "fields": [{ "name": "no", "kind": "integer" }, { "name": "durum", "kind": "text", "length": 20 }]
                }),
                output: None,
            },
            CommandExample {
                title: "PostgreSQL'de çok parçalı bir imar adası katmanı".into(),
                input: json!({
                    "name": "İmar adaları", "target": "postgis", "address": "postgresql://cbs@sunucu:5432/kent",
                    "schema": "imar", "table": "imar_adalari", "geometry": "area", "multi": true
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_CREATE)
    }
}

// Veri kaynağının sütunları (docs/adr/9318), held together by fixtures/commands/v1/cad.layers.columns.json.
pub(super) fn cad_layers_columns() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri kaynağının sütunları".into(),
        summary: "Bir veri katmanının tablosunu ve alanlarını birlikte tutar. \
                  add (Veri kaynağına sütun ekle): fields'in her biri tabloya boş bırakılabilir bir sütun olarak eklenir; tablonun var olan satırları o sütunda boştur (NULL). Tablo yeniden okunup sütunlar görülünce katmanın alanları da eklenir; alanın kuralları (değer listesi, yeni satırın varsayılanı) katmanda durur. PostgreSQL'de yalnız tablonun sahibi sütun ekleyebilir (columns_not_permitted); salt okunur dosyaya ve sorguya eklenmez. \
                  refresh (Kaynak şemasını yenile): katmanın alanlarını tablonun şimdiki sütunlarına getirir: başka yerde eklenmiş sütun alan olur, tablonun artık taşımadığı alan katmandan çıkar; kalan alanların kuralları korunur; kaynağın sütun kuralı, kendi kuralı olmayan alana liste ya da aralık olarak verilir. \
                  rules (Kuralları kaynağa yaz): alanların değer listeleri (kullanımdan kalkan kodlar da) ve sayı aralıkları tabloya kural olarak yazılır: GeoPackage'ta şema uzantısı, PostgreSQL'de sonraki her yazmayı denetleyen kural (tablonun sahibi gerekir). Var olan satırlar değişmez; kurala uymayan değerleri outside'da alan alan, satır sayısıyla söylenir; ruled yazılan sütunlardır. Listesi ya da aralığı olmayan alanın sütunu olduğu gibi kalır; hiçbiri yoksa no_field_rules. \
                  Katmanın alanları tek geri alma adımıdır; eklenen sütun ve yazılan kural tabloda kalır. plan tabloyu okur, hiçbir şey yazmaz; rows tablonun satır sayısıdır.".into(),
        aliases: vec!["sutunekle".into(), "semayiyenile".into(), "addcolumn".into(), "kurallarikaynagayaz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Saha varlıkları tablosuna bir not sütunu".into(),
                input: json!({
                    "action": "add", "layer": "saha_varliklari",
                    "fields": [{ "name": "saha_notu", "kind": "text" }]
                }),
                output: None,
            },
            CommandExample {
                title: "Tabloda başka yerde değişen sütunları katmana al".into(),
                input: json!({ "action": "refresh", "layer": "saha_varliklari" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_COLUMNS)
    }
}

// Katmanı kaynağa taşı (docs/adr/9107 §8), held together by fixtures/commands/v1/cad.layers.migrate.json.
pub(super) fn cad_layers_migrate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanı kaynağa taşı".into(),
        summary: "Nesneleri proje dosyasında duran bir CBS çizim katmanını tek adımda bir veri kaynağına taşır: nesnelerini bir GeoPackage dosyasında (yoksa yapılır) ya da bir PostgreSQL şemasında yeni bir tablonun satırları olarak yazar; nesneler çizimden çıkar, katmanın kendisi aynı kimlikle o tabloyu okur. Adı, stili (işleyicisi, etiketleri), süzgeci, etkinliği ve onu anan ağ, ilişki, form ve görünümler aynen kalır. \
                  Katmanın bütün nesneleri yazılır, katman süzgecinin gizledikleri de. Tabloya yazılamayan nesne (ölçü, blok, tarama gibi) varsa hiçbir şey yazılmaz (unwritable_objects): katmanla birlikte kaybolurlardı. Yazılar yanındaki <tablo>_yazilar tablosuna (yalnız yazı tutan katmanda kendi tablosuna) yazılır; o tabloyu okuyan yazı katmanı katmanın üstüne konur. \
                  Nesneler ve yazılar Z'lerini korur: hepsi Z'liyse tablo Z'lidir, bazısı Z'liyse GeoPackage'ta her satır kendi Z'siyle yazılır; PostGIS tablosu tek tür tutar, Z'li ve Z'siz nesneler ya da yazılar oraya birlikte taşınmaz. Eksik kotlu nesne de taşınmaz (unwritable_objects); ikisi de Kot ver ile onarılır. \
                  table tablonun adıdır (verilmezse katmanın adından üretilir). Tablo varsa existing ne olacağını söyler: verilmezse ret (target_exists), replaceLayer tabloyu yeniden kurar, append satırları ekler; eklenen tablo nesneleri ve yazıları sütununun Z'siyle alır, tutamadığı Z'li ya da Z'siz olanlar taşınmaz (unwritable_objects). Tek geri alma adımıdır: geri alınınca çizim katmanı nesneleriyle döner, tablo kaynakta kalır.".into(),
        aliases: vec!["kaynagatasi".into(), "tasi".into(), "migrate".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Direkler katmanını projenin GeoPackage'ına taşı".into(),
            input: json!({ "layer": "direkler", "target": "gpkg", "path": "/veri/sivas.gpkg" }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_MIGRATE)
    }
}

// Veri katmanı (docs/adr/9101 §4), held together by fixtures/commands/v1/cad.layers.data.json.
pub(super) fn cad_layers_data() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri katmanı".into(),
        summary: "Katman ağacına bir GeoPackage dosyasının ya da bir PostGIS veritabanının tablosundan çizilen veri katmanı ekler (add), birini değiştirir (update: adı, tablonun yeri, alanları) ya da kaldırır (remove; tablo olduğu gibi kalır); tek geri alma adımı, adı işlemin. \
                  Veri katmanının satırları çizime kopyalanmaz: kaynağında kalır, görünüm, tablo ve araçlar gerektikçe kaynaktan okunur. \
                  data: sürücü (gpkg ya da postgis), kaynağın adresi (dosyanın mutlak yolu ya da postgresql://kullanıcı@sunucu:port/veritabanı; parola yazılmaz), tablo, tam sayı anahtar sütunu, geometri sütunu (türü, EPSG kodu, Z, M), salt okunur. \
                  fields tablonun sütunlarıdır; ev sahibi tablonun kataloğunu okuyup verir, komut kaynağı okumaz. Katman tablonun çizdiği türü alır (nokta, çizgi, alan). \
                  parent katmanın gireceği grup, index gruptaki yeri: ilki en üstte çizilir. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["verikatmani".into(), "tabloekle".into(), "postgis".into(), "geopackage".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Belediyenin PostGIS parselleri".into(),
                input: json!({
                    "operation": "add",
                    "name": "Parseller",
                    "data": {
                        "driver": "postgis",
                        "address": "postgresql://kbs@db.ornek.bel.tr:5432/kent",
                        "table": "kadastro.parseller",
                        "key": "fid",
                        "geometry": { "column": "geom", "typeName": "MULTIPOLYGON", "srid": 5256 }
                    },
                    "fields": [
                        { "name": "ada", "kind": "integer" },
                        { "name": "parsel", "kind": "integer" },
                        { "name": "mahalle", "kind": "text" }
                    ]
                }),
                output: Some(json!({ "layer": "layer-7", "revision": "41" })),
            },
            CommandExample {
                title: "GeoPackage'taki direkler, salt okunur".into(),
                input: json!({
                    "operation": "add",
                    "name": "Direkler",
                    "data": {
                        "driver": "gpkg",
                        "address": "/veri/altyapi.gpkg",
                        "table": "direkler",
                        "key": "fid",
                        "geometry": { "column": "geom", "typeName": "POINT", "srid": 5256 },
                        "readOnly": true
                    }
                }),
                output: None,
            },
            CommandExample {
                title: "Veri katmanını kaldır (tablo kalır)".into(),
                input: json!({ "operation": "remove", "layer": "layer-7" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_DATA)
    }
}

// Katmanın koordinat sistemini tanımla (docs/adr/0583 §2), held together by fixtures/commands/v1/cad.layers.crs.json.
pub(super) fn cad_layers_crs() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanın koordinat sistemini tanımla".into(),
        summary: "Katmanın kaynak sistemi kaydını yazar ya da siler (srid verilmezse ya da null ise): nesnelerinin hangi koordinat sisteminden geldiği; adı, WKT2'si, EPSG eksen sırası, birimi ve kullanım alanı kayıttan. \
                  Nesneler her zaman projenin sistemindedir; atama hiçbir koordinatı değiştirmez (yanlış sistemde alınmış veriyi çevirmek için cad.layers.reproject). \
                  Katman ağacının değişikliğidir: tek geri alma adımı “Katmanın koordinat sistemini tanımla”; kayıt aynıysa hiçbir şey yazılmaz. Kilitli katmanda da çalışır, veri değişmez. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["tanimla".into(), "sistemata".into(), "assigncrs".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Katmanın verisi WGS 84'ten geldi".into(),
                input: json!({ "layer": "gps", "srid": 4326 }),
                output: None,
            },
            CommandExample {
                title: "Kaydı sil".into(),
                input: json!({ "layer": "gps" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_CRS)
    }
}

// Katmanın koordinatlarını dönüştür (docs/adr/0583 §2), held together by fixtures/commands/v1/cad.layers.reproject.json.
pub(super) fn cad_layers_reproject() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanın koordinatlarını dönüştür".into(),
        summary: "Katmanın nesnelerini verilen sistemden (from; verilmezse katmanın kaynak sistemi) projenin sistemine çevirir: projenin sisteminde sanılarak alınmış veriyi düzeltir. \
                  Kotlar ve ölçüler kalır; yalnız noktalar ve düz kenarlı çizgiler çevrilir. Çevrilemeyen nesne (sistemin ya da ızgaranın dışında; yay, daire, yazı, blok gibi türden) varsa hiçbir şey yazılmaz: crs_unreached her nedeni sayısıyla söyler, uids nesneleri verir. \
                  Katmanın kaynak sistemi from olur. Tek geri alma adımı “Katmanın koordinatlarını dönüştür”. \
                  Cevap önizlemedir, plan da aynısını verir: her nesnenin ilk noktasının şimdiki ve yeni yeri, kayması, noktalarının en küçük ve en büyük kayması; noktaları EPSG kullanım alanlarının dışına düşen nesnenin notları (outside_source_area, outside_operation_area, outside_project_area; outside_area uyarısı); bütün noktaların ortalama, en küçük ve en büyük kayması; dönüşüm zincirinin kararı (status, reasons; sınırlıysa chain_limited uyarısı). En çok 1000 nesne listelenir, notlular önce. \
                  Kilitli katman reddedilir; projenin sistemi yoksa ya da from projeninkiyse crs_mismatch. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["katmandonustur".into(), "izdusur".into(), "reproject".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "ED50 / TM36'da sanılan katmanı projenin sistemine çevir".into(),
            input: json!({ "layer": "eski-pafta", "from": 2322 }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_REPROJECT)
    }
}

// Koşullu biçim (docs/adr/0413), held together by fixtures/commands/v1/cad.layers.table.json.
pub(super) fn cad_layers_table() -> CommandDescriptor {
    CommandDescriptor {
        title: "Koşullu biçim".into(),
        summary: "Öznitelik tablosunun katmanın satırlarını ve hücrelerini koşullarla nasıl göstereceğini yazar. Her kural: koşul (condition; katmanın alanları adlarıyla, ifade dili), uygulandığı yer (field: bir alanın hücresi; verilmezse bütün satır), zemin rengi (background), yazı rengi (color, #RRGGBB) ve kalınlık (bold). \
                  Bir hücrenin her biri için tutan ilk kural verir; alanın kuralları satırınkilerden önce gelir. En çok 50 kural. Kuralların listesi verilen olur; boş liste kaldırır. \
                  Katman ağacının değişikliğidir: tek geri alma adımı “Koşullu biçim”; aynıysa hiçbir şey yazılmaz. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Hasarlı binalar kırmızı, kat sayısı yüksekse kalın".into(),
            input: json!({ "layer": "bina", "styles": [
                { "condition": "Durum = 'kotu'", "background": "#FFE4E1", "color": "#B91C1C" },
                { "field": "Kat", "condition": "Kat > 5", "bold": true }
            ] }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_TABLE)
    }
}

// Kayıt kuralları (docs/adr/0438 §1), held together by fixtures/commands/v1/cad.layers.rules.json.
pub(super) fn cad_layers_rules() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kayıt kuralları".into(),
        summary: "Katmanın kayıt kurallarını yazar: veri kümesinin kendi kısıtları (id, name, rule: kaydın alanlarını adlarıyla, $alan'ı ve @ değerlerini okuyan ifade, \
                  message, isteğe bağlı warning ve fields: formun kuralı gösterdiği alanların anahtarları). Kural, kaynağı ne olursa olsun (form, tablo, komut, \
                  içe aktarma, Python, ajan) katmanın her yazmasında sorulur: okuduğu alanları değiştiren yazma kuralı bozarsa reddedilir (rule_broken), uyarı kuralı \
                  söylenir (rule_unmet); boş cevap (okunan alan boş) kuralı bozmaz. Form kuralı kendi alanında gösterir. Boş liste kaldırır; tek geri alma adımı “Kayıt kuralları”."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bitiş tarihi başlangıçtan önce olamaz".into(),
            input: json!({ "layer": "ruhsat", "rules": [{ "id": "tarih-sirasi", "name": "Tarih sırası",
                "rule": "Bitiş >= Başlangıç", "message": "Bitiş tarihi başlangıçtan önce olamaz.", "fields": ["Bitiş"] }] }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_RULES)
    }
}

// Dizinler (docs/adr/0758), held together by fixtures/commands/v1/cad.layers.indexes.json.
pub(super) fn cad_layers_indexes() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dizinler".into(),
        summary: "Katmanın dizinlerini yazar: her dizin (name) 1–32 alanı (fields, \
                  anahtarlarıyla, sırayla) tutar; tekil olanı (unique) katmanın anahtarıdır: alanlarında başka bir kaydın değerlerini veren yazma, \
                  kaynağı ne olursa olsun (form, tablo, komut, içe aktarma, Python, ajan) reddedilir (not_unique). Boş değer değer sayılmaz; \
                  nullsEqual boşları aynı sayar (PostgreSQL'in NULLS NOT DISTINCT'i). Kayıtların zaten bozduğu yeni tekil dizin reddedilir \
                  (index_not_unique, kayıtların kimlikleriyle). GeoPackage'a yazılan katmanın tablosu dizinlerini alır, okunan tablonun dizinleri \
                  katmana gelir. Boş liste kaldırır; tek geri alma adımı “Dizinler”."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ada ve parsel numarası birlikte tekil, mahalle aranır".into(),
            input: json!({ "layer": "parsel", "indexes": [
                { "name": "Ada ve parsel", "fields": ["Ada", "Parsel"], "unique": true },
                { "name": "Mahalle", "fields": ["Mahalle"] }
            ] }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_INDEXES)
    }
}

// Değer bileşimleri (docs/adr/0423), held together by fixtures/commands/v1/cad.layers.contingents.json.
pub(super) fn cad_layers_contingents() -> CommandDescriptor {
    CommandDescriptor {
        title: "Değer bileşimleri".into(),
        summary: "Katmanın değer gruplarını yazar: her grup (name) 2–8 değer listeli alanı (fields, anahtarlarıyla) \
                  ve birlikte geçerli bileşimlerini (rows: cells, alan başına kind code ve code, kind any ya da kind empty; isteğe bağlı subtype) tutar. \
                  Grubun alanlarını değiştiren yazma, bileşimlerden birine uymuyorsa kısıtlayıcı grupta (restrictive) reddedilir (invalid_combination), \
                  öbüründe uyarılır (combination_unmet); formun ve tablonun seçenekleri öbür değerlere göre daralır. Boş liste kaldırır; tek geri alma adımı “Değer bileşimleri”."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Konut her malzemeyle, sanayi yalnız betonarme ya da çelikle".into(),
            input: json!({ "layer": "bina", "groups": [{ "name": "Yapı", "fields": ["Tür", "Malzeme"], "restrictive": true, "rows": [
                { "cells": [{ "kind": "code", "code": "konut" }, { "kind": "any" }] },
                { "cells": [{ "kind": "code", "code": "sanayi" }, { "kind": "code", "code": "beton" }] },
                { "cells": [{ "kind": "code", "code": "sanayi" }, { "kind": "code", "code": "celik" }] }
            ] }] }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_CONTINGENTS)
    }
}

// Alt türler (docs/adr/0422), held together by fixtures/commands/v1/cad.layers.subtypes.json.
pub(super) fn cad_layers_subtypes() -> CommandDescriptor {
    CommandDescriptor {
        title: "Alt türler".into(),
        summary: "Katmanın alt türlerini yazar: değer listeli tek değerli bir alan (field, alanın anahtarı) kayıtları türlerine ayırır; \
                  her alt tür (types: code, listenin bir değeri; label) öbür alanları o türün kayıtları için daraltır: sunulan değerler (values), yeni kaydın \
                  varsayılanı (default), zorunluluk (required). Alt türün sunmadığı değer kayda yeniden yazılamaz; tür değişince eski değerler kalır ve \
                  subtype_misfit uyarısıyla söylenir. subtypes verilmezse kaldırılır. Tek geri alma adımı “Alt türler”; aynıysa hiçbir şey yazılmaz."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Sanayi binası yalnız betonarme ya da çelik olur".into(),
            input: json!({ "layer": "bina", "subtypes": { "field": "Tür", "types": [
                { "code": "konut" },
                { "code": "sanayi", "fields": [
                    { "field": "Malzeme", "values": ["beton", "celik"], "default": "celik", "required": true }
                ] }
            ] } }),
            output: None,
        }],
        ..types::of(crate::CAD_LAYERS_SUBTYPES)
    }
}

// Katman çizimi (docs/adr/0226 §3, §4), held together by fixtures/commands/v1/cad.layers.compose.json.
pub(super) fn cad_layers_compose() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katman çizimi".into(),
        summary: "Katmanın çizime nasıl katıldığını yazar: saydamlığı (opacity, 0–1), karışım kipi (blend: normal, multiply, screen, overlay, darken, lighten, colorDodge, colorBurn, hardLight, softLight, difference, exclusion, addition) ve maskesi (mask: katmanın yerleşen etiketleri labels ve işaretleri markers, size mm kadar büyütülüp köşeleri yuvarlanarak targets'taki katmanlarda boşaltılır). \
                  Katmanın çizimi verilen olur: verilmeyen alan varsayılandır (opak, normal, maskesiz); hiçbiri verilmezse katman çizimi kalkar. Saydamlığı 1'den küçük, kipi normal olmayan ya da maskelenen katman ayrı bir resme çizilip çizimin o ana kadarki resmine bu kurallarla birleştirilir. \
                  Katman ağacının değişikliğidir: tek geri alma adımı “Katman çizimi”; aynıysa hiçbir şey yazılmaz. Kilitli katman da alır. Maskelenen katman çizimin başka bir katmanı olmalıdır (kendisi ya da grup değil); sonradan silinen maskelenen katman atlanır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Gölgeli kabartma çoğaltarak, yarı saydam".into(),
                input: json!({ "layer": "kabartma", "opacity": 0.6, "blend": "multiply" }),
                output: Some(json!({ "layer": "kabartma", "changed": true, "revision": "18" })),
            },
            CommandExample {
                title: "Yol adları alttaki çizgileri boşaltır".into(),
                input: json!({ "layer": "yol-adi", "mask": { "labels": true, "size": 1.0, "targets": ["yol", "parsel"] } }),
                output: None,
            },
            CommandExample {
                title: "Katman çizimini kaldır".into(),
                input: json!({ "layer": "kabartma" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_COMPOSE)
    }
}

// Bilgi kartı ve eylemler (docs/adr/0225 §4, §5), held together by fixtures/commands/v1/cad.layers.info.json.
pub(super) fn cad_layers_info() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bilgi kartı ve eylemler".into(),
        summary: "Katmanın eylemlerini ve bilgi kartını yazar. Eylem nesnenin açtığı adres ya da dosyadır: adı ve hedefi (http, https ya da mailto adresi ya da dosya yolu); kart Bilgi aracının nesnede gösterdiğidir: başlık, gösterilecek alanlar (boşsa hepsi), metin, ekler ve eylemler (attachments ve actions false ise gizlenir). \
                  Hedef, başlık ve metin şablondur: {…} arası nesne üstünde değerlendirilen bir ifadedir (İfadeyle seç'in dili: {Ada}, {[Tapu alanı]}, {yuvarla($alan, 2)}); {{ ve }} düz ayraçtır; tek başına {$enlem} ve {$boylam} nesnenin WGS 84'teki yeridir. Adreste değerler yüzde kodlanır. \
                  actions verilmezse eylem yoktur, card verilmezse ya da null ise varsayılan kart gösterilir. Katman ağacının değişikliğidir: tek geri alma adımı “Bilgi kartı”; aynıysa hiçbir şey yazılmaz. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselin kartı ve iki eylemi".into(),
                input: json!({
                    "layer": "parsel",
                    "actions": [
                        { "name": "Parsel sorgu", "target": "https://parselsorgu.example/{Ada}/{Parsel}" },
                        { "name": "Haritada aç", "target": "https://www.google.com/maps?q={$enlem},{$boylam}" }
                    ],
                    "card": { "title": "Parsel {Ada}/{Parsel}", "fields": ["Malik", "Nitelik"], "text": "Alan: {yuvarla($alan, 2)} m²" }
                }),
                output: Some(json!({ "layer": "parsel", "changed": true, "revision": "31" })),
            },
            CommandExample {
                title: "Varsayılan kart, eylemsiz".into(),
                input: json!({ "layer": "parsel" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_INFO)
    }
}

// Etiketler (docs/adr/0212 §5), held together by fixtures/commands/v1/cad.layers.labels.json.
pub(super) fn cad_layers_labels() -> CommandDescriptor {
    CommandDescriptor {
        title: "Etiketler".into(),
        summary: "Katmanın etiketlemesini yazar: label tek etiketin stilidir (metin şablonu ya da ifadesi, boy, renk, hale, zemin, gölge, çağrı çizgisi; noktada çevresinde ya da üstünde, çizgide paralel, kıvrık, yatay ya da eş yükselti, alanda yatay, eğik, çevre boyunca, sınır, parsel ya da köşe; yığma, kısaltma sözlüğü, küçültme, dışarıda; öncelik 0–10, çakışma, yinelenenler), labels katmanın nasıl etiketlendiğidir: single (tek etiket), rules (sıralı sınıflar: adı, koşulu ve kendi stili; koşulu tutan her sınıf nesneyi etiketler) ya da off (etiketsiz), ve obstacle ile nesneleri öbür etiketlere engeldir (ağırlık 1–10; interior ya da boundary). \
                  Verilmeyen değişmez, null kaldırır (label null: türün varsayılan etiketi; labels null: tek etiket). İfadeler İfadeyle seç'in dilidir; $sıra ve $ölçek kullanılamaz. \
                  Katman ağacının değişikliğidir: tek geri alma adımı “Etiketler”; hepsi aynıysa hiçbir şey yazılmaz. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsel numarası ve maliki, kurallı".into(),
                input: json!({
                    "layer": "parsel",
                    "labels": {
                        "mode": "rules",
                        "classes": [
                            { "name": "No", "style": { "placement": "center", "size": 11, "weight": 600, "text": "Parsel", "area": "parcel",
                                                      "stack": { "mode": "ifNeeded", "chars": 6 }, "outside": true, "callout": { "kind": "straight" }, "priority": 7 } },
                            { "name": "Malik", "when": "Malik <> ''", "style": { "placement": "center", "size": 9, "italic": true, "text": "Malik", "area": "free",
                                                                                "inside": true, "priority": 3,
                                                                                "abbreviate": { "words": [{ "word": "Arazisi", "short": "Ar." }] } } }
                        ]
                    }
                }),
                output: Some(json!({ "layer": "parsel", "changed": true, "revision": "29" })),
            },
            CommandExample {
                title: "Yol adları kıvrık, birleşik ve yinelenerek".into(),
                input: json!({
                    "layer": "yol",
                    "label": { "placement": "along", "size": 11, "line": "curved", "mergeLines": true, "repeat": 600, "duplicates": 250 }
                }),
                output: None,
            },
            CommandExample {
                title: "Binalar etiketsiz, etiketlere engel".into(),
                input: json!({ "layer": "bina", "labels": { "mode": "off", "obstacle": { "weight": 7 } } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_LABELS)
    }
}

// Etiket (docs/adr/0212 §5), held together by fixtures/commands/v1/cad.labels.pin.json.
pub(super) fn cad_labels_pin() -> CommandDescriptor {
    CommandDescriptor {
        title: "Etiketi sabitle".into(),
        summary: "Nesnelerin etiketlerini elle sabitler, döndürür, gizler ya da serbest bırakır: her değişiklik bir nesnenin bir etiketidir (class: kurallı katmanın sınıfının adı; yoksa nesnenin ilk etiketi), pin etiketin ortasının nesnenin çapasından uzaklığı (at, metre), açısı (rotation, derece, saat yönünün tersine) ya da gizliliğidir (hidden: true); pin null etiketi serbest bırakır, motor yeniden yerleştirir. \
                  Sabit etiket her zaman yerinde çizilir, öbür etiketler ondan kaçar; nesne taşınınca, kopyalanınca etiket onunla gider. \
                  Tek geri alma adımı “Etiket”; hiçbir iğne değişmiyorsa hiçbir şey yazılmaz. Kilitli katmandaki nesnenin etiketi değişmez. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselin numarasını taşı ve döndür".into(),
                input: json!({
                    "pins": [{ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2001", "class": "No", "pin": { "class": "No", "at": { "x": -8.0, "y": 6.0 }, "rotation": 20.0 } }]
                }),
                output: Some(json!({ "changed": 1, "revision": "30" })),
            },
            CommandExample {
                title: "Nokta adını gizle".into(),
                input: json!({ "pins": [{ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2002", "pin": { "hidden": true } }] }),
                output: None,
            },
            CommandExample {
                title: "Etiketi serbest bırak".into(),
                input: json!({ "pins": [{ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2001", "class": "No", "pin": null }] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LABELS_PIN)
    }
}

// Etiket denetimi (docs/adr/0533 §6), held together by fixtures/commands/v1/cad.labels.report.json.
pub(super) fn cad_labels_report() -> CommandDescriptor {
    CommandDescriptor {
        title: "Etiketleri denetle".into(),
        summary: "Bir pencerenin etiketlerini bir ölçekte etiket motoruyla yerleştirir ve sayar; çizimi değiştirmez. Ölçek pxPerMetre (görünümün ölçeği: ekran pikseli bölü metre) ya da paperScale (1:N: bir pafta haritasının o ölçekte yazdığı gibi, kâğıdın CSS pikseliyle) biridir; pencere window (batı, güney, doğu, kuzey) ya da çizimin kapsamıdır; layers yalnız bu katmanların etiketlerini sayar (öbürleri yine de yer tutar ve engeldir). \
                  Cevap toplamlar ve katman katman sayılar: placed (yeri olan), unplaced (boş yer bulunamayan; çizilmez), hidden (elle gizlenen), pinned (yeri sabitlenen), forced (üst üste gelebilen sınıfın bindirdiği), collisions (yerleştirilenlerden kutusu başka bir yerleştirilenin kutusunu kesen; çizildiği gibi okunur, eğri yazı kutulanmaz: üst üste gelebilen sınıf yoksa 0), repeats (aynı katmanda ve sınıfta daha önce yerleşmiş bir etiketin metnini yineleyen: bir yolun adı boyunca yinelenir). \
                  Bir kaynağın parçasını tutan bağlı katmanın (cad.sources.edit extent) etiketi ve engeli yalnız o parçanın satırlarıdır: katmanın source ve part'ı söylenir, pencere parçanın ötesine uzanıyorsa partial true olur. \
                  Bir etiket motorunun sonucu görünüme göre değişir: bu komut tek bir pencereyi sayar; ardışık küçük kaydırmalarda etiketlerin yerinde kalması masaüstünün işidir, bu komutun değil."
            .into(),
        aliases: vec!["etiketdenetle".into(), "labelreport".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Çizimin tamamını 1:1000 pafta ölçeğinde denetle".into(),
                input: json!({ "paperScale": 1000 }),
                output: None,
            },
            CommandExample {
                title: "Parsel katmanını 2 piksel/metrede bir pencerede denetle".into(),
                input: json!({ "pxPerMetre": 2.0, "window": [487000.0, 4420000.0, 487250.0, 4420180.0], "layers": ["parsel"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LABELS_REPORT)
    }
}

// Katman stili (docs/adr/0213 §5), held together by fixtures/commands/v1/cad.layers.renderer.json.
pub(super) fn cad_layers_renderer() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katman stili".into(),
        summary: "Katmanın işleyicisini yazar ya da kaldırır (renderer verilmezse ya da null ise katmanın basit görünüşü): single (tek sembol), categorized, graduated, rules ve tematik işleyiciler: \
                  unclassed (sürekli renk: değerin [min, max]'taki payı rampada bir renk, sembolün ana rengi), proportional (orantılı sembol: değer sembolün boyu; Alan, Yarıçap ya da Flannery), \
                  bivariate (iki değişkenli renk: iki değerin sınıfları n × n ızgarada bir renk), dotDensity (nokta yoğunluğu: alanın içinde değer / dotValue kadar nokta), chart (pasta, çubuk ya da yığılmış çubuk), \
                  heatmap (ısı haritası: noktaların dördüncü dereceden (quartic) çekirdekle yoğunluğu, rampa; en büyük değer sabit ya da dinamik), cluster (kümeleme: yakın noktalar tek işaret ve sayısı), \
                  displacement (yayma: üst üste binen noktalar halka, iç içe halkalar ya da ızgarada) ve inverted (ters alan: alanların dışı boyanır). \
                  Semboller kitaplıktan { ref } ya da yerinde yazılır; ifadeler İfadeyle seç'in dilidir. Katmanın görünüşüdür: kilitli katman da alır; tek geri alma adımı “Katman stili”; aynıysa hiçbir şey yazılmaz. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Mahalleler nüfusa göre sürekli renk".into(),
                input: json!({
                    "layer": "mahalle",
                    "renderer": {
                        "type": "unclassed", "expr": "Nüfus", "min": 0, "max": 40000,
                        "ramp": ["#FFF5B8", "#FDB863", "#E66101", "#A50F15"],
                        "symbols": { "fill": { "type": "fill", "layers": [
                            { "type": "simpleFill", "color": "#000000" },
                            { "type": "simpleLine", "color": "#FFFFFF", "width": 0.2 }
                        ] } }
                    }
                }),
                output: Some(json!({ "layer": "mahalle", "changed": true, "revision": "30" })),
            },
            CommandExample {
                title: "Olayların ısı haritası".into(),
                input: json!({
                    "layer": "olay",
                    "renderer": { "type": "heatmap", "radius": 24, "unit": "px", "quality": 2,
                                  "ramp": ["#2B83BA00", "#2B83BA", "#ABDDA4", "#FFFFBF", "#FDAE61", "#D7191C"] }
                }),
                output: None,
            },
            CommandExample {
                title: "Yakın noktaları kümele".into(),
                input: json!({ "layer": "olay", "renderer": { "type": "cluster", "distance": 40, "unit": "px", "grow": true } }),
                output: None,
            },
            CommandExample {
                title: "Basit görünüşe dön".into(),
                input: json!({ "layer": "mahalle", "renderer": null }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_RENDERER)
    }
}

// The layer tree (docs/adr/0248 §1), held together by fixtures/commands/v1/cad.layers.edit.json.
pub(super) fn cad_layers_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katman düzenle".into(),
        summary: "Katman ağacını tek geri alma adımıyla değiştirir (operation): add yeni katman ya da grup ekler (kind; name verilmezse “Yeni katman”, “Yeni grup”, ağaçta bir tane olacak biçimde; parent bir grup ya da grubuna girilecek katman, verilmezse en üst; index gruptaki yeri, üstte 0; color, lineType, lineWeight, visible, locked; activate yeni katmanı etkin yapar), \
                  style katmanın ya da grubun rengini (#rrggbb ya da fg, fg-dim, ink, paper), çizgi tipini ve kalınlığını (0–100 mm) yazar, kilitli düğüm de alır; move düğümü bir gruba (parent; verilmezse en üst) ve yerine (index) taşır; \
                  remove katmanı ya da grubu altındakiler ve üzerlerindeki nesnelerle siler (son katman, etkin katman ve kilitli düğüm silinmez); duplicate katmanı stili, görünürlüğü, alanları ve nesnelerinin kopyalarıyla aynı gruba “<ad> kopyası” olarak kopyalar; \
                  merge kaynak katmanların (layers) nesnelerini hedef katmana (layer) taşır ve kaynakları siler, etkin katman kaynaksa hedef etkin olur; fields katmanın alanlarını yazar ve renames ile nesnelerinin anahtarlarını yeniden adlandırır, alanın adının geçtiği yerler de (cad.fields.usage'ın yerleri, görünüş dahil) aynı adımda yeni adı alır; \
                  purge boş katmanları, boş kalan grupları ve hiçbir yerde kullanılmayan blok tanımlarını siler (layers ve blocks verilirse yalnız onları; kalanların kullandığı kalır, kept'te sayılır). \
                  Hiçbir şey değişmezse hiçbir şey yazılmaz (changed false). Adım adı işlemin adıdır: Katman ekle, Grup ekle, Katman rengi, Çizgi tipi, Çizgi kalınlığı, Katman stili, Katmanı taşı, Katman sil, Katmanı kopyala, Katmanları birleştir, Alanlar, Kullanılmayanları temizle. \
                  Ad, görünürlük, kilit ve etkin katman cad.layers.set'tedir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Ofis şablonunun bir katmanı: Duvar, kırmızı, 0,5 mm, etkin".into(),
                input: json!({ "operation": "add", "name": "Duvar", "color": "#FF0000", "lineWeight": 0.5, "activate": true }),
                output: Some(json!({ "layer": "layer-12", "changed": true, "objects": 0, "removed": [], "blocks": [], "kept": 0, "revision": "9" })),
            },
            CommandExample {
                title: "Mimari grubuna taşı, en üste".into(),
                input: json!({ "operation": "move", "layer": "layer-12", "parent": "mimari", "index": 0 }),
                output: None,
            },
            CommandExample {
                title: "Eski katmanları Bina katmanına birleştir".into(),
                input: json!({ "operation": "merge", "layer": "bina", "layers": ["bina-eski", "yapi"] }),
                output: Some(json!({ "layer": "bina", "changed": true, "objects": 48, "removed": ["bina-eski", "yapi"], "blocks": [], "kept": 0, "revision": "12" })),
            },
            CommandExample {
                title: "Kullanılmayanları temizle".into(),
                input: json!({ "operation": "purge" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_EDIT)
    }
}

// The tree's own changes (docs/adr/0248 §2), held together by fixtures/commands/v1/cad.layers.set.json.
pub(super) fn cad_layers_set() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katman ağacı".into(),
        summary: "Katmanlar panelinin göz, kilit, ad ve etkin katman değişikliklerini yapar (operation): rename (layer, name), visible ve locked (layer, value; grubun gizliliği ve kilidi altındakilerin hepsine geçer), \
                  active (layer: nesne alan, dondurulmamış bir katman; grup ve servis katmanı olmaz), isolate (layers: bu düğümler, üstlerindeki gruplar ve altlarındakiler görünür, gerisi gizlenir; gizlediklerini çizim oturum boyunca hatırlar), \
                  unisolate (isolate'in gizledikleri, hâlâ gizliyse yeniden görünür), showAll (hepsi görünür; dondurulmuş düğüm dondurulmuş kalır), plot (layer, value: yazdırılır mı), frozen (layer, value: dondurulmuş düğüm çizilmez, seçilmez, kenetlenmez, kapsama sayılmaz; etkin katman dondurulamaz), thawAll (hepsi çözülür) ve mobile (layer, mobile: show, edit ya da hide: düğüm mobil istemcilerde salt okunur gösterilir, mobil uygulamayla düzenlenir ya da hiç gösterilmez; edit yalnız CBS projesinin veri katmanında, yoksa mobile_not_offered; grubun seçimi altındakilere geçer). \
                  Bunlar ağacın kendi değişiklikleridir: çizimi kirli yapar ve sürümü değiştirir ama geri alma adımı değildir; etkin katman dosyada saklanır ama düzenleme sayılmaz; yalnız isolate'in hatırladıkları oturumundur. Değişmeyen hiçbir şey yazmaz (changed false). \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bina katmanını kilitle".into(),
                input: json!({ "operation": "locked", "layer": "bina", "value": true }),
                output: Some(json!({ "changed": true, "active": "parsel", "revision": "14" })),
            },
            CommandExample {
                title: "Yalnız Kadastro grubu görünsün".into(),
                input: json!({ "operation": "isolate", "layers": ["kadastro"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_SET)
    }
}

// Katman durumları (docs/adr/0248 §3), held together by fixtures/commands/v1/cad.layers.states.json.
pub(super) fn cad_layers_states() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katman durumları".into(),
        summary: "Projenin adlı katman durumlarını yönetir (operation): save ağacın şimdiki görünürlüğünü, istenirse kilitlerini (locks) ve katmanların stillerini (styles, verilmezse açık) yeni bir durum olarak kaydeder (name verilmezse “Durum n”); \
                  update durumu (state) şimdiki ağaçtan yeniden kaydeder; rename durumu yeniden adlandırır; remove siler; apply durumu uygular: adını verdiği ve ağaçta hâlâ olan düğümlerin görünürlüğü ve (saklandıysa) kilidi ağacın kendi değişikliği olarak, \
                  katmanların stilleri tek geri alma adımında (“Katman durumu: <ad>”) yazılır, saklandıysa dondurma ve yazdırma görünürlük gibi; ağaçta olmayan düğümler missing'de sayılır. \
                  export durumları (states, verilmezse hepsi) düğümlerinin yollarıyla bir dosya olarak verir (file; kentos.layer-states sürüm 1), çizimi değiştirmez; import dosyanın (file) durumlarını ekler: düğüm kimliğiyle, yoksa yoluyla (adlar büyük küçük harf ve Türkçe harfler katlanarak) bulunur; \
                  projede adı olan durum atlanır ya da replace ile üzerine yazılır (kimliği kalır), yenisi ilk boş durum-n kimliğini alır. Durumlar proje ayarıdır: kaydetmek, güncellemek, adlandırmak, silmek ve içe aktarmak çizimi kirli yapar, geri alma adımı değildir. \
                  Adlar baştaki ve sondaki boşluklar sayılmadan bir kez kullanılır. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Pafta görünümünü kilitleriyle kaydet".into(),
                input: json!({ "operation": "save", "name": "Pafta", "locks": true }),
                output: Some(json!({ "state": "durum-1", "changed": true, "visible": 0, "locked": 0, "styles": 0, "frozen": 0, "plot": 0, "missing": 0, "revision": "15" })),
            },
            CommandExample {
                title: "Pafta görünümüne dön".into(),
                input: json!({ "operation": "apply", "state": "durum-1" }),
                output: None,
            },
            CommandExample {
                title: "Ofisin durumlarını başka bir çizimden al; aynı adlıların üzerine yaz".into(),
                input: json!({ "operation": "import", "replace": true,
                               "file": { "format": "kentos.layer-states", "version": 1,
                                         "states": [{ "id": "durum-1", "name": "Pafta",
                                                      "nodes": [{ "node": "layer-4", "path": "Mimari / A-DUVAR", "visible": true, "frozen": false, "plot": true }] }] } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_STATES)
    }
}

// Alanın kullanıldığı yerler (docs/adr/0414 §3), held together by fixtures/commands/v1/cad.fields.usage.json.
pub(super) fn cad_fields_usage() -> CommandDescriptor {
    CommandDescriptor {
        title: "Alanın kullanıldığı yerler".into(),
        summary: "Bir katman alanının adının geçtiği yerler: alanın katmanının formlarının taslağı ve yayımlanmış sürümleri (öğe, koşullar, hesap, varsayılan, seçenek süzgeci, denetimler, notun metni), \
                  başka formların bu katmandan listeleri ve ilişkili kayıtları, ilişkiler, katmanın koşullu biçimi, süzgeci, görünüşü (işleyicinin ifadeleri, kuralların süzgeçleri, katmanda tanımlı simgelerin veriye bağlı değerleri; kitaplığın simgeleri değil), etiketleri, zamanı, bilgi kartı ve eylemleri. \
                  Her yerin Türkçe adı, yolu, alanı nasıl andığı (anahtar, ad, ifade, şablon) ve yayımlanmış sürümde olup olmadığı. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina katmanının Kat alanı nerede kullanılıyor".into(),
            input: json!({ "layer": "bina", "field": "Kat" }),
            output: None,
        }],
        ..types::of(crate::CAD_FIELDS_USAGE)
    }
}

// Katmanları bul (docs/adr/0311 §4), held together by fixtures/commands/v1/cad.layers.find.json.
pub(super) fn cad_layers_find() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanları bul".into(),
        summary: "Katmanları adlarının örüntüsüyle ve özellikleriyle bulur: name joker örüntüsüdür (* herhangi bir dizi, ? bir karakter, # rakam, @ harf, . ikisi de değil, [..] ve [~..] kümeler, ` kaçış, virgülle seçenekler, başta ~ değili; harfler Türkçe katlanır); \
                  group yalnız o grubun altındakiler; color, lineType, lineWeight katmanın kendi stili; on görünür (gözü ve üstündeki grupların gözü açık), frozen ve locked kendisi ya da üstündeki bir grup, plot üstündekilerle birlikte yazdırılıyor, empty nesnesiz (servis katmanı boş sayılmaz). \
                  Yalnız katmanlar bulunur, ağacın sırasıyla, yolları, nesne sayıları ve özellikleriyle. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Adı A- ile başlayan, nesnesiz katmanlar".into(),
                input: json!({ "name": "A-*", "empty": true }),
                output: None,
            },
            CommandExample {
                title: "Dondurulmuş ya da yazdırılmayan duvar katmanları".into(),
                input: json!({ "name": "*duvar*", "frozen": true }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LAYERS_FIND)
    }
}

// Katmanları çevir (docs/adr/0311 §5), held together by fixtures/commands/v1/cad.layers.translate.json.
pub(super) fn cad_layers_translate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Katmanları çevir".into(),
        summary: "Katmanları kurallarla bir çizim standardının katmanlarına birleştirir: nesne tutan her katman adına uyan ilk kuralı alır (from bir ad örüntüsüdür; adı kuralın to'su olan katman standart katmanın kendisidir); \
                  kuralın standart katmanı to adlı ilk katmandır, yoksa ve kuralı bir katman alırsa parent grubunun sonuna (verilmezse en üste) kuralın stiliyle (verilmeyen alanlar ilk kaynağınki) eklenir; var olanı kuralın verilen stilini alır. \
                  Kaynakların nesneleri standart katmana taşınır, kaynaklar silinir; etkin katman kaynaksa standart katman etkin olur; hepsi tek geri alma adımı (“Katmanları çevir”). Kilitli bir kaynak ya da standart katman hiçbir şeyi yazdırmaz (layer_locked). \
                  plan önizlemedir: neyin nereye gideceği, nesne sayıları, eklenecek ve stili değişecek katmanlar. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["laytrans".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Eski duvar katmanlarını ofisin A-DUVAR'ına çevir".into(),
                input: json!({ "rules": [{ "from": "duvar*,wall*", "to": "A-DUVAR", "color": "#E5484D", "lineWeight": 0.5 }] }),
                output: Some(json!({ "changed": true, "translations": [{ "layer": "layer-3", "name": "duvar", "rule": 0, "to": "layer-9", "toName": "A-DUVAR", "objects": 42 }],
                                     "created": ["layer-9"], "restyled": [], "objects": 42, "revision": "16" })),
            },
        ],
        ..types::of(crate::CAD_LAYERS_TRANSLATE)
    }
}

// A layer's values in their fields' canonical texts (docs/adr/0439 §8), held together by
// fixtures/commands/v1/cad.fields.migrate.json.
pub(super) fn cad_fields_migrate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Değerleri biçime çevir".into(),
        summary: "Katmanın alanları tiplenmeden önce yazılmış değerlerini alanlarının biçimine çevirir: 1,5 1.5, 17.10.2026 \
                  2026-10-17, evet true, listedeki değerin etiketi kodu olur. Kayıpsızdır: alana uymayan değer yazıldığı gibi kalır \
                  ve sayılır (values_unfit), boş değer boş, hiçbir alanın adlandırmadığı öznitelik olduğu gibi kalır. Alan verilmezse \
                  katmanın listesiz metin olmayan bütün alanları. Tek geri alma adımı “Değerleri biçime çevir”."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel katmanının değerlerini biçime çevir".into(),
            input: json!({ "layer": "parsel" }),
            output: None,
        }],
        ..types::of(crate::CAD_FIELDS_MIGRATE)
    }
}

// Toplu yazma of the attribute table (docs/adr/0507), held together by fixtures/commands/v1/cad.fields.write.json.
pub(super) fn cad_fields_write() -> CommandDescriptor {
    CommandDescriptor {
        title: "Alanlara toplu yaz".into(),
        summary: "Bir katmanın nesnelerine öznitelik değerlerini tek geri alma adımında yazar. calculate (Alan hesapla): expression'ın (İfadeyle seç'in dili; geometri değerleri projenin çizim biriminde, $sıra nesnelerin sırası) her nesnedeki değeri field'a; uids boşsa katmanın bütün nesneleri; boş sonuçta değer kalır (empty: keep) ya da kalkar (clear). values (Yapıştır): her satırın değerleri kendi nesnesine, null değeri kaldırır. \
                  Her değer cad.entities.set'in kurallarıyla denetlenir: alanın türü ve kuralları (kanonik metne çevrilir), zorunlu alan, alt türler, değer bileşimleri, kayıt kuralları, tekil alanlar (yazılanlar birlikte). Alanı olan katmanda alanların adlarıyla yazılır (field_not_found). \
                  policy all (varsayılan): uymayan bir değer bütün yazmayı reddeder (invalid_values); policy valid: uyanlar yazılır, öbürleri values_skipped ile söylenir. Bir değeri gösteren etiket yeni değeri gösterir. \
                  plan yazmadan değişecekleri (nesne, alan, eski ve yeni değer; ilk 200) ve sorunları (nesne, alan, değer, kod, ileti) sayılarıyla verir; policy all'da da reddetmez, sorunları listeler. Adım “Alan hesapla: alan” ya da “Yapıştır”."
            .into(),
        aliases: vec!["alanhesapla".into(), "toplu-yaz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsellerin alanını iki ondalıkla yaz".into(),
                input: json!({ "layer": "parsel", "write": { "kind": "calculate", "field": "Alan", "expression": "metin($alan, 2)" } }),
                output: None,
            },
            CommandExample {
                title: "Elektronik tablodan yapıştır".into(),
                input: json!({ "layer": "parsel", "write": { "kind": "values", "rows": [
                    { "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2401", "values": { "Ada": "101", "Parsel": "5" } }
                ] }, "policy": "valid" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_FIELDS_WRITE)
    }
}
