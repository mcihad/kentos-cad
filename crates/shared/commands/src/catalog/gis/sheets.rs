//! The catalog's descriptors of sheets and the drawing's setup: sheets, views, the coordinate system, settings
//! and units.

use super::*;
use serde_json::json;

// Proje ayarları by key (docs/adr/0248 §5), held together by fixtures/commands/v1/cad.settings.set.json.
pub(super) fn cad_settings_set() -> CommandDescriptor {
    CommandDescriptor {
        title: "Proje ayarları".into(),
        summary: "Projenin kendi ayarlarından verilenleri değiştirir, verilmeyenler kalır: name (çizimin adı), projectType (cad ya da gis; türü seçilmemiş projeye bir kez verilir, mevcut tür değişmez), srid (kayıttaki bir EPSG kodu ya da yerel proje için 0; atanır, koordinatlar dönüştürülmez; tanımlı sistemin yerini alır, sistem birimi metre yapar), \
                  secondSrid (kayıttaki, projeninkinden başka bir EPSG kodu ya da yok için 0), drawingUnit (yalnız sistemsiz yerel projede mm, cm ya da m), lengthDecimals ve areaDecimals (0–4), areaUnit (m2, donum, ha), angleUnit (grad, deg), \
                  plotScale (1 ile 1 000 000 arası tam sayı payda; eski genel yükseklikteki yazılar, kılavuzlar, ölçüler ve tablolar yenisini alır; ölçek ve onlar tek geri alma adımıdır, “Çizim ölçeği”: geri alma ikisini birlikte döndürür; izleyen yoksa ölçek de ayar gibi geri alma adımı değildir), drawingFont, heights (kotların ne olduğu, bütün olarak: ellipsoidal ya da orthometric, ortometrikte verticalSrid ve geoid {name, sha256}; {kind: unknown} kaldırır; atanır, kot değişmez) ve coordinateEpoch (1900–2100 ondalık yıl; 0 kaldırır; elipsoit yüksekliği ve epok sistem ister). \
                  arch bütün mimari tercihtir: katlar, ayrıntı, alan yöntemi, tadilat görünümü, planın kesme yüksekliği (cutHeight, katın döşemesinden metre, 0,3–3; yoksa 1,10), çizgi kalınlıkları (lineGroups: byScale TS 88-23 çizgi grubu ölçeğe göre, own ya da yoksa her nesne kendi kaleminde), isteğe bağlı spaceNames/spaceUsages listeleri, kalıcı kat kimliğine bağlı spaceNumberPrefixes ve parselin plan notları (planNotes: key groundStoreyHeight zemin kat yüksekliği ya da storeyHeight kat yüksekliği, en çok, value m, 0–20; buildingHeight bina yüksekliği, en çok, value m, 0–1000, ±0,00'dan saçak seviyesine; storeys kat adedi, en çok, value 1–200 tam sayı, zemin ve normal katlar; plinthMost ve plinthLeast subasman kotu, en çok ve en az, value m, ±0,00'dan, −10–10, en az en çoğu aşmaz; ridgeMost mahya yüksekliği, en çok, value m, 0–20; roofSlopeMost çatı eğimi, en çok, value %, 0–200; eavesMost saçak genişliği, en çok, value m, 0–5; projectionMost çıkma, en çok, value m, 0–5 (yapı yaklaşma sınırından; 0 çıkma yok); basementsMost bodrum kat adedi, en çok, value 0–20 tam sayı; source notun yeri, boş olmaz; her konu bir kez; Denetim'in mevzuat kuralları kat yüksekliği notlarını yerel yönetmeliğin ve PAİY'nin önüne koyar, bina yüksekliği ve kat adedini PAİY 5/11 ile okur, subasman notları 4/1-yyy'nin ±0,00 ile +1,20'sinin, çatı notları 40/4'ün, 42/1'in ve yerel yönetmeliğin değerlerinin, çıkma notu 41/1'in 1,50 m'sinin yerine geçer, bodrum notu binanın bodrum katlarını sayar) ve parselin bölgesi (zone: residential konut alanı, residentialShops zemin katında ticaret yapılabilen konut alanı, mixed karma alan, commercial ticaret alanı, other 28/1'in saymadığı kullanım; kat yüksekliğini PAİY 28/1-c, ç, b, a okur; yoksa konut projesinde konut alanı sayılır) ve binanın taşıyıcı sistemi (structure: system reinforcedConcrete betonarme, steel çelik, masonry yığma, cutStoneMasonry kesme taş yığma, timber ahşap, composite kompozit; traditional geleneksel mimari öğeler barındırıyor, yalnız cutStoneMasonry ile, öbüründe invalid_arch; geleneksel kesme taş yığma binada Emsal ve TAKS tablosu Taşlık, Dış sofa ve Eyvan adlı mahalleri emsal harici sayar (PAİY 22/1-m), Denetim zemin dahil 3 katı geçmeyen binada kat yüksekliğini 28/1-d'nin 4,50 m'siyle okur). Liste değişiminde mevcut kat ve tercihleri kopyalayın; arch iç içe yama değildir. Listeler öneridir; mevcut mahal adı/numarası/kullanımı değişmez, önek yalnız açık seçimle başlangıca alınır. \
                  pens projenin kalem kalınlıklarıdır, bütün olarak (en çok 64; name harf büyüklüğü dışında tek, weight kâğıtta 0–100 mm, başka kalemle aynı değil; boş liste kaldırır): adıyla kalan bir kalemin kalınlığı değişince o eski kalınlığı kendi kalınlığı olarak tutan nesneler ve o kalınlıkta çizilen katmanlar yenisini alır, kalemlerle tek geri alma adımı “Kalem kalınlıkları”; kilitli katmandaki nesne kalır ve sayılır. \
                  Ayarlar projenin düzenlemesidir, geri alma adımı değildir. Kullanıcının ve cihazın ayarları (tema, grafik, kısayollar) projenin değildir; bilinmeyen anahtar reddedilir. \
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
                title: "Mimari proje: CAD, 1:100, yerel ve milimetre".into(),
                input: json!({ "projectType": "cad", "srid": 0, "drawingUnit": "mm", "plotScale": 100 }),
                output: Some(json!({ "changed": ["projectType", "srid", "drawingUnit", "plotScale"], "followed": 0, "locked": 0, "revision": "3" })),
            },
            CommandExample {
                title: "TUREF / TM33 ata, WGS 84'ü ikinci sistem yap".into(),
                input: json!({ "srid": 5256, "secondSrid": 4326 }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SETTINGS_SET)
    }
}

// The drawing's user coordinate system (docs/adr/0261), held together by
// fixtures/commands/v1/cad.ucs.set.json. The web is paused (docs/adr/0228).
pub(super) fn cad_ucs_set() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kullanıcı koordinat sistemi".into(),
        summary: "Çizimin 2B kullanıcı koordinat sistemini (UCS) değiştirir: dünyada bir başlangıç ve x ekseninin doğudan saat yönünün tersine açısı (radyan, [0, 2π)). \
                  to.kind: world (dünya), frame (origin ve angle verildiği gibi), origin (başlangıç point'e, açı kalır), rotate (açı angle kadar döner), twoPoints (başlangıç origin, x ekseni xPoint'e), \
                  object (uid'li nesneye at'ta hizalı: çizgide yakın uç, çoklu çizgi, alan ve taramada yakın kenar, yayda ve dairede merkez, elipste büyük eksen, yazıda ve blokta yerleştirme ve dönüş, noktada açı kalır), \
                  named (adlı UCS'e geçer), save (geçerli UCS'i adla saklar, aynı adlıyı değiştirir), delete (adlı UCS'i siler). \
                  Nesneler değişmez; tel her zaman dünyadır: komutların noktaları ve ölçüler UCS'ten bağımsızdır, UCS yalnız arayüzün yazma ve gösterme eksenidir. \
                  Proje ayarıdır, geri alma adımı değildir; aynı UCS'e geçmek bir şey değiştirmez (changed false). \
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
                title: "Eğik bir binanın duvarı boyunca: iki nokta".into(),
                input: json!({ "to": { "kind": "twoPoints", "origin": { "x": 487000.0, "y": 4420000.0 }, "xPoint": { "x": 487010.0, "y": 4420010.0 } } }),
                output: Some(json!({
                    "ucs": { "origin": { "x": 487000.0, "y": 4420000.0 }, "angle": std::f64::consts::FRAC_PI_4 },
                    "named": [],
                    "changed": true,
                    "revision": "12"
                })),
            },
            CommandExample {
                title: "Geçerli UCS'i “Bina” adıyla sakla".into(),
                input: json!({ "to": { "kind": "save", "name": "Bina" } }),
                output: None,
            },
            CommandExample {
                title: "Dünyaya dön".into(),
                input: json!({ "to": { "kind": "world" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_UCS_SET)
    }
}

// The project's named views (docs/adr/0285), held together by
// fixtures/commands/v1/cad.views.edit.json. The web is paused (docs/adr/0228).
pub(super) fn cad_views_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Adlı görünümler".into(),
        summary: "Projenin adlı görünümlerini düzenler. Görünüm, kameranın baktığı yerdir: alanın ortasındaki dünya noktası (center), gösterilen dünya eni ve boyu (width, height; ekranın x ve y'si boyunca) ve dönüşü (twist: ekranın x ekseninin doğudan saat yönünün tersine açısı, radyan, [0, 2π)'ye getirilir; 0 kuzeyi yukarıda gösterir). \
                  edit.kind: save (görünümü adla saklar; aynı adlı varsa yerine geçer, view_replaced uyarısı), rename (adlı görünümün adını to yapar, listedeki yeri kalır; to başka bir görünümün adıysa view_exists), delete (adlı görünümü siler). \
                  Adlar baştaki ve sondaki boşluklar atılarak karşılaştırılır; 1–64 karakter, denetim karakteri yok; projede en çok 100 görünüm. \
                  Proje ayarıdır, geri alma adımı değildir; bir görünüme gitmek arayüzün kamerasıdır, komut değildir; nesneler değişmez. \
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
                title: "Parselin çevresini “Ada 112” adıyla sakla, 30° döndürülmüş".into(),
                input: json!({ "edit": { "kind": "save", "name": "Ada 112", "center": { "x": 487020.0, "y": 4420015.0 }, "width": 60.0, "height": 40.0, "twist": std::f64::consts::FRAC_PI_6 } }),
                output: Some(json!({
                    "views": [{ "name": "Ada 112", "center": { "x": 487020.0, "y": 4420015.0 }, "width": 60.0, "height": 40.0, "twist": std::f64::consts::FRAC_PI_6 }],
                    "view": { "name": "Ada 112", "center": { "x": 487020.0, "y": 4420015.0 }, "width": 60.0, "height": 40.0, "twist": std::f64::consts::FRAC_PI_6 },
                    "changed": true,
                    "revision": "7"
                })),
            },
            CommandExample {
                title: "Yeniden adlandır".into(),
                input: json!({ "edit": { "kind": "rename", "name": "Ada 112", "to": "Ada 112 kuzey" } }),
                output: None,
            },
            CommandExample {
                title: "Sil".into(),
                input: json!({ "edit": { "kind": "delete", "name": "Ada 112 kuzey" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_VIEWS_EDIT)
    }
}

// A local project's unit, keeping the sizes or the numbers (docs/adr/0256 §1), held together
// by fixtures/commands/v1/cad.units.change.json. The web is paused (docs/adr/0228).
pub(super) fn cad_units_change() -> CommandDescriptor {
    CommandDescriptor {
        title: "Birimi değiştir".into(),
        summary: "Yerel projenin çizim birimini from'dan to'ya değiştirir (mm, cm, m, in, ft); from çizimin şimdiki birimi olmalıdır. geometry ne olacağını söyler: \
                  keep boyları korur, yalnız okuma ve yazma birimi değişir (4000 mm'lik duvar 4 m okunur, hiçbir nesne değişmez); \
                  scale sayıları korur, çizim iki birimin oranıyla 0,0'a göre ölçeklenir (4000 mm 4000 m okunur: ×1000; cm'den mm'ye ÷10). \
                  scale'de nesnelerin koordinatları, uzunlukları, yarıçapları, kotları, yazı, ölçü, kılavuz ve tablo yükseklikleri ve boyları, paragraf kutusu, eğri boyunca yazının eğrisi, tarama aralığı ve desen ölçeği, resim ve raster çerçeveleri, blok tanımları, ana görünüm ve geçerli/kayıtlı UCS başlangıçları ölçeklenir; \
                  açılar, oranlar, yerleştirmenin kendi ölçeği, kâğıt üstü boylar ve ölçüler (M) kalır. Nokta bulutlarının noktaları, pafta kitabı ve projenin toleransları değişmez; uyarı söyler. \
                  Telde geometri her durumda metredir. Birim ve ölçeklenen çizim tek geri alma adımıdır (“Birimi değiştir”). Koordinat sistemli projenin birimi sistemindir (unit_needs_local); scale'de kilitli katmanda nesne varsa hiçbir şey yazılmaz (layer_locked). \
                  Ölçeklenen UCS başlangıcı izin verilen alanın dışına çıkacaksa hiçbir şey yazılmaz (far_point). expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Milimetreden metreye, boylar korunarak".into(),
                input: json!({ "from": "mm", "to": "m", "geometry": "keep" }),
                output: Some(json!({ "from": "mm", "to": "m", "geometry": "keep", "factor": 1.0, "objects": 0, "blocks": 0, "revision": "8" })),
            },
            CommandExample {
                title: "Metre sanılan milimetrelik çizim: sayılar korunur, çizim binde birine iner".into(),
                input: json!({ "from": "m", "to": "mm", "geometry": "scale" }),
                output: Some(json!({ "from": "m", "to": "mm", "geometry": "scale", "factor": 0.001, "objects": 412, "blocks": 6, "revision": "9" })),
            },
        ],
        ..types::of(crate::CAD_UNITS_CHANGE)
    }
}

pub(super) fn cad_sheets_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Şablondan pafta oluştur".into(), summary: "Sistem şablonundan (source.type=system, id) ya da tam özel şablondan (custom, template) yeni pafta oluşturur. Sistem şablonları ve tam kitap cad.sheets.set(details=true) ile okunur. options: sayfa, ad, metre cinsinden center, ölçek paydası scale ve değişken values cevapları. Yeni id paftanın kimliğidir; öğe ve ana sayfa kimlikleri bu id’den türetilir. Resimler otomatik gömülür; index varsa paftayı o sıraya koyar. Tasarımcıyla aynı oluşturma işlemleri; hata halinde hiçbir şey yazılmaz. Model geometri değişmez. Bağımsız çağrı kâğıt geçmişinde, açık betik grubunda modelle birlikte tek undo/redo adımıdır; inverse ve inversePictures geri alır. expectedRevision korunur.".into(),
        aliases: vec![], effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document], permissions: vec![],
        undo: CommandUndo::None, cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {title: "Şablondan pafta oluştur".into(), input: json!({"id":"kat-plani","source":{"type":"system","id":"sys:cad-mimari"},"options":{"name":"A-101 Zemin kat","scale":50,"center":{"x":2.5,"y":0.0}}}), output: None}],
        ..types::of(crate::CAD_SHEETS_CREATE)
    }
}

pub(super) fn cad_sheets_fit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Görünüm penceresini nesnelere sığdır".into(), summary: "Sabit haritayı item kimliğiyle nesneye sığdırır. uids verilirse kalıcı kimlikli model nesneleri, bounds verilirse metre cinsinden [minX,minY,maxX,maxY], ikisi de yoksa bütün model kullanılır. uids ve bounds birlikte verilmez; boş seçim reddedilir. Döndürme korunur, iç boşluk ve yazı bandından kalan alan kullanılır; marginPct her yanda kutu boyunun yüzdesidir (varsayılan %5). standardScales=false en küçük sığan tam paydayı, true standart paydayı seçer. Tek nokta mevcut ölçeği korur. Kaynak nesneler ve modelin 1:1 boyu değişmez; yalnız görünüm merkez ve ölçeği değişir. Kilitli öğe ve atlas haritası reddedilir. Pafta tasarımcısı ile aynı çekirdek; inverse geri alır, açık betik grubunda modelle tek adımdır.".into(),
        aliases: vec![], effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document], permissions: vec![],
        undo: CommandUndo::None, cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {title: "Görünüm penceresini nesnelere sığdır".into(), input: json!({"item":"kat-plani-item-0","bounds":[0.0,0.0,5.0,3.0],"marginPct":5}), output: None}],
        ..types::of(crate::CAD_SHEETS_FIT)
    }
}

// Kat planı paftaları (docs/adr/0718), held together by fixtures/commands/v1/cad.sheets.levels.json.
pub(super) fn cad_sheets_levels() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kat planı paftaları".into(),
        summary: "Projenin her katı için bir pafta yapar: aynı şablondan (source; yok: sys:cad-mimari), haritası o katı çizer (below: alt kat soluk), bütün haritalar aynı zemini gösterir: seçilen katların nesnelerinin kutusu (yoksa bütün çizim), options.scale ölçeğinde ya da verilmezse sığdığı standart ölçekte; planlar kâğıtta üst üste oturur. levels: katların kimlikleri (yok: projenin bütün katları). Paftalar first'ten (yok: A-101) son rakamları artarak numaralanır, kullanılan numaralar atlanır; adı “A-101 Zemin kat planı”, çizim bilgisi numara, başlık ve Mimari › Kat planları. Bir haritası zaten gösterdiği kat atlanır; again true yeniden yapar. Plan yapılacak paftaları ve haritalarını verir; hepsi tek değişiklik, inverse geri alır. Projede olmayan kat level_not_found, options.name invalid_options, katların hepsinin paftası varsa levels_have_sheets, haritasız şablon not_fixed_map, rakamla bitmeyen first bad_drawing_info."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Her kat için A1 mimari pafta, 1:100".into(),
            input: json!({ "options": { "scale": 100 } }),
            output: None,
        }],
        ..types::of(crate::CAD_SHEETS_LEVELS)
    }
}

// Detay paftaları (docs/adr/1090 §2), held together by fixtures/commands/v1/cad.sheets.details.json.
pub(super) fn cad_sheets_details() -> CommandDescriptor {
    CommandDescriptor {
        title: "Detay paftaları".into(),
        summary: "Aynı modelin genel 2B detaylarını kesin oranlarla paftalara yerleştirir; mimari kat verisi gerekmez. Her detay: name, bounds (model kapsamı, metre: en küçük doğu, kuzey, en büyük doğu, kuzey) ya da table {table, part} (bölünmüş model tablosunun parçası), ratio {paper, model} (1:5 = paper 1, model 5; 2:1 = paper 2, model 1), isteğe bağlı layers (katman durumu {type:theme,name}; başka kullanıcının katman aç/kapası baskıyı değiştirmez), layerOverrides, annotation {type:fixed,scale} ve locked (yok: kilitli; ekran yakınlaştırması baskı ölçeğini değiştirmez). Pencere boyu kapsam × paper/model, en yakın µm'ye yuvarlanır. Detaylar şablonun (source; yok: sys:cad-teknik) ilk sabit görünüm penceresinin alanına verilen sırayla, soldan sağa satır satır (aralık 10 mm, başlık bandı 6,5 mm, hücre en az 40 mm) yerleşir; paftaya sığmayan detay setin sonraki paftasına geçer. Şablonun penceresi detaylara yer açar; her detayın altında “<ad> — Ölçek 1/N” yazısı görünümün kendi ölçeğini okur. Paftalar first'ten (yok: D-501) numaralanır, başlık title (yok: Detaylar), alt küme Detaylar. Plan yapılacak paftaları ve her detayın kâğıt çerçevesini verir; hepsi tek değişiklik, inverse geri alır. Boş kapsam invalid_extent, geçersiz oran invalid_ratio, 1 mm'den küçük pencere detail_too_small, boş alana bile sığmayan detay detail_does_not_fit, bounds ile table birlikte ya da hiçbiri ambiguous_source, tablo olmayan nesne not_a_table, olmayan parça table_part_missing."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Aynı bağlantının 1:1, 1:5, 1:20 ve 1:100 detayları".into(),
            input: json!({ "details": [
                { "name": "Bulon", "bounds": [0.0, 0.0, 0.1, 0.06], "ratio": { "paper": 1.0, "model": 1.0 } },
                { "name": "Levha", "bounds": [0.0, 0.0, 0.5, 0.3], "ratio": { "paper": 1.0, "model": 5.0 } },
                { "name": "Bağlantı", "bounds": [-0.5, -0.5, 1.5, 1.0], "ratio": { "paper": 1.0, "model": 20.0 } },
                { "name": "Genel", "bounds": [-5.0, -3.0, 5.0, 3.0], "ratio": { "paper": 1.0, "model": 100.0 } }
            ] }),
            output: None,
        }],
        ..types::of(crate::CAD_SHEETS_DETAILS)
    }
}

// The sheet book by the sheet core's own operations (docs/adr/0252 §2), held together by
// fixtures/commands/v1/cad.sheets.edit.json. The web is paused (docs/adr/0228).
pub(super) fn cad_sheets_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Pafta kitabı".into(),
        summary: "Projenin pafta kitabını pafta çekirdeğinin kendi işlemleriyle değiştirir (kentos.sheet/1; pafta tasarımcısının yaptıkları): ops sırayla ve tek değişiklik olarak uygulanır. \
                  Her işlem op ile adlanan bir nesnedir: addSheet (sayfası, öğeleriyle bir pafta), removeSheet, renameSheet, setPage, addItems (harita, antet, ölçek çubuğu, kuzey oku, yazı …), setItemProps, removeItems, applyTemplate, saveVariables ve ötekiler. \
                  Kâğıt üstündeki uzunluklar mikrometre (A3 yatay 420000 × 297000), açılar derecenin binde biridir; haritanın görünümü projenin koordinatlarında merkez ve ölçek paydasıyla verilir. \
                  Tek başına çağrı kâğıdın geçmişindedir; açık Python/belge grubu ve changeset kitabı ve resimleri modelle tek undo/redo adımına alır. Sonuçtaki inverse işlemleri geri alır. pictures, addAssets bilgisindeki SHA-256 ve byte boyuyla eşleşen base64 resim baytlarıdır; applyTemplate içindeki resim baytları otomatik gömülür. inversePictures gelirse ters işlemlerle birlikte pictures olarak ve replacePictures=true ile verilir. Sonuç kitabın paftalarını boyları ve haritalarının ölçekleriyle sayar. \
                  Çekirdeğin okumadığı ya da reddettiği işlem hiçbir şey yazdırmaz; ret çekirdeğin kodu ve ops[i] yoluyla döner. \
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
                title: "A3 yatay pafta, 1:50 haritayla".into(),
                input: json!({ "ops": [{
                    "op": "addSheet",
                    "sheet": {
                        "id": "kat-plani", "name": "Kat planı",
                        "page": { "paper": "a3", "orientation": "landscape",
                                  "size": { "width": 420000, "height": 297000 },
                                  "margins": { "top": 10000, "right": 10000, "bottom": 10000, "left": 20000 } },
                        "items": [{
                            "id": "harita", "name": "Harita",
                            "frame": { "left": 20000, "top": 10000, "width": 390000, "height": 277000 },
                            "kind": { "type": "map", "view": { "type": "fixed", "center": { "x": 2.0, "y": 1.5 }, "scale": 50, "rotation": 0 } }
                        }]
                    }
                }] }),
                output: Some(json!({
                    "label": "Pafta ekle: Kat planı",
                    "inverse": [{ "op": "removeSheet", "id": "kat-plani" }],
                    "sheets": [{ "id": "kat-plani", "name": "Kat planı", "width": 420.0, "height": 297.0, "items": 1,
                                 "maps": [{ "item": "harita", "name": "Harita", "scale": 50 }] }],
                    "revision": "12"
                })),
            },
            CommandExample {
                title: "Paftayı sil".into(),
                input: json!({ "ops": [{ "op": "removeSheet", "id": "kat-plani" }] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SHEETS_EDIT)
    }
}
