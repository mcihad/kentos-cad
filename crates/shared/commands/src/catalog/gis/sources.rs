//! The catalog's descriptors of data sources and what is made from them: sources, derivations, processing,
//! imports, topology and addresses.

use super::*;
use serde_json::json;

// Topolojiyi denetle (docs/adr/0589), held together by fixtures/commands/v1/cad.topology.check.json.
pub(super) fn cad_topology_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Topolojiyi denetle".into(),
        summary: "Projenin topoloji kurallarını (rules: bazılarının kimlikleri; verilmezse hepsi) çizimde çalıştırır; çizimi değiştirmez. \
                  Bağlı katmanın alan sınırlı parçasında alanın çevresindeki bant kaynağından okunur (dosyanın katmanın son eşleştiği sürümünden, veritabanının bugünkü hâlinden) ve komşu sayılır: parçanın nesnesiyle dışarıdaki satır arasındaki bulgu bulunur, dışarıdakilerin kendi aralarındaki bulgu parçanın değildir, verilmez. \
                  Komşular tam okunamazsa (dosya yok ya da başka sürümde, veritabanına ulaşılamıyor, parçanın nesnesi bandın dışına uzanıyor) complete false olur, incomplete nedenini söyler ve topology_incomplete uyarısı verilir: o katman temiz sayılmaz. \
                  Her bulgu kalıcı anahtarıyla (key), kuralıyla, sorunuyla, nesnelerinin kalıcı kimlikleriyle (dışarıdakiler outside'ta), yeri, ölçüsü, düzeltmeleri ve istisna durumuyla gelir; ilk limit tanesi (1–100 000, varsayılan 1 000) listelenir, sayılar hepsinindir. \
                  Geometri özetiyle yapılmış istisna, nesnelerin geometrisi değişince düşer: bulgu açık ve lapsed olur (exception_lapsed uyarısı); kural sürümüyle yapılmış işaret kural değişince de düşer. \
                  Her bulgunun state'i yaşam döngüsündeki yeridir: open (değerlendirilmedi), error (hata diye onaylandı, düzeltilecek), exception (bilerek bırakıldı), lapsed (işaretlendikten sonra geometrisi ya da kuralı değişti, yeniden değerlendirilmeli); reason işaretin gerekçesidir, errors onaylanmış hata sayısı. \
                  stamp denetimin gördüğü durumdur: çizimin revizyonu, kuralların, toleransın ve istisnaların özeti, bağlı katmanların kaynak sürümü ve okunan bandın özeti. \
                  preview bir bulgunun bir düzeltmesini yazmadan önizler: değişecek nesneler alanları ya da uzunluklarıyla önce ve sonra, silinecekler, kaynağına yazılacak bağlı katmanlar (yazmak cad.entities.edit'in topologyFix'idir). \
                  Retler: invalid_limit, topology_rule_not_found, finding_not_found, fix_unavailable."
            .into(),
        aliases: vec!["topolojidenetle".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Projenin bütün topoloji kurallarını denetle".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Bir kuralı denetle, ilk 50 bulgu".into(),
                input: json!({ "rules": ["kural-1"], "limit": 50 }),
                output: None,
            },
            CommandExample {
                title: "Bir bulgunun düzeltmesini önizle".into(),
                input: json!({ "preview": { "key": "3f9a0c12d4e5b678", "fix": "subtractFirst" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_TOPOLOGY_CHECK)
    }
}

// Topoloji istisnaları (docs/adr/0589 §3), held together by fixtures/commands/v1/cad.topology.exceptions.json.
pub(super) fn cad_topology_exceptions() -> CommandDescriptor {
    CommandDescriptor {
        title: "Topoloji istisnaları".into(),
        summary: "Bulguları istisna yapar (mark), hata diye onaylar (error) ya da işaretlerini kaldırır (unmark); bulgular cad.topology.check'in verdiği kalıcı anahtarlarla (keys) ve çizimin bugünkü hâliyle anılır. \
                  İşaret gerekçeyi (reason; projenin kalite profili varsa zorunlu, yoksa reason_required), kuralın sürümünü ve istisnada kapsamı (scope: finding yerindeki bulgu, objects aynı nesneler arasındaki kuralın her bulgusu) taşır; kural değişince de düşer. \
                  İstisna bulgunun kuralını, nesnelerini, yerini ve nesnelerin geometrisinin özetini tutar: geometri değişince istisna düşer, bulgu yeniden açılır; düşmüş istisnanın bulgusunu mark bugünkü geometriyle yeniden istisna yapar, unmark kaldırır. \
                  Zaten istisna olan (mark) ya da istisnası olmayan (unmark) bulgu sayılmaz. \
                  İstisnalar proje ayarıdır: yazmak çizimi kirli yapar, geri alma adımı değildir. \
                  Retler: invalid_input (anahtar yok ya da iki kez), finding_not_found; expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "İki bulguyu istisna yap".into(),
                input: json!({ "operation": "mark", "keys": ["3f9a0c12d4e5b678", "0a1b2c3d4e5f6071"] }),
                output: None,
            },
            CommandExample {
                title: "Bir bulgunun istisnasını kaldır".into(),
                input: json!({ "operation": "unmark", "keys": ["3f9a0c12d4e5b678"] }),
                output: None,
            },
            CommandExample {
                title: "Bir bulguyu gerekçesiyle hata diye onayla".into(),
                input: json!({ "operation": "error", "keys": ["3f9a0c12d4e5b678"], "reason": "Sayısallaştırma hatası; ölçüyle düzeltilecek" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_TOPOLOGY_EXCEPTIONS)
    }
}

// Topoloji onarım tarifi (docs/adr/1260 §4), held together by fixtures/commands/v1/cad.topology.repair.json.
pub(super) fn cad_topology_repair() -> CommandDescriptor {
    CommandDescriptor {
        title: "Topolojiyi onar (tarif)".into(),
        summary: "Bir onarım tarifini uygular: adımlar (steps, 1–1000) sırayla, her biri bir bulgunun kalıcı anahtarı (key) ve uygulanacak düzeltmesi (fix: subtractFirst, removeVertex …; bulgunun sunduklarından). \
                  Her adımdan önce kurallar önceki adımların bıraktığı çizimde yeniden çalışır (GRASS v.clean'in her araçtan önce topolojiyi kurması gibi); anahtar o çizimdeki bulgunun anahtarıdır. Kör “hepsini onar” yoktur: her adım bulgusunu anar. \
                  Cevap uygulanan tarifi (adım başına kural, sorun, nesneler), değişen her nesneyi (alanı ya da uzunluğu önce ve sonra, silindiyse removed, kaynak köşelerinden yerinde kalan ve taşınan sayısı, en uzak ve toplam taşınma uzaklığı, onu değiştiren adımlar), bütün taşınan köşe sayısını ve uzaklıklarını (kalite profili varsa depolama hassasiyetinin altında taşınanlar belowPrecision; yine taşınmış sayılır, yuvarlanmaz), alanların toplamındaki değişimi ve önce/sonra açık bulgu sayısını verir. Plan aynı cevabı verir, yazmaz. \
                  Hepsi ya da hiçbiri, tek geri alma adımı (Topoloji düzelt). Retler: invalid_input, invalid_revision, revision_conflict, finding_not_found (steps[i].key), repair_refused_exception (istisna olan bulgu), fix_unavailable (steps[i].fix), layer_locked (steps[i]: kilitli katmandaki nesneyi değiştiren adım), repair_beyond_acceptance (bir kaynak köşeyi kalite profilinin kabul eşiğinden uzağa taşıyan adım). İptal edilen iş hiçbir şey yazmaz."
            .into(),
        aliases: vec!["topolojionar".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "İki bulguyu sırayla onar".into(),
                input: json!({ "steps": [
                    { "key": "3f9a0c12d4e5b678", "fix": "subtractFirst" },
                    { "key": "0a1b2c3d4e5f6071", "fix": "removeVertex" }
                ] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_TOPOLOGY_REPAIR)
    }
}

// Adres verisini denetle (docs/adr/0579), held together by fixtures/commands/v1/cad.addresses.check.json.
pub(super) fn cad_addresses_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Adres verisini denetle".into(),
        summary: "Projenin adres verisini (locator: kimliği; verilmezse projenin ilki) denetler; çizimi değiştirmez. \
                  Dizinin tuttuklarını sayar (kapılar, yollar, yol çizgileri, mahalleler, bölgeler), dışarıda kalanları söyler (nokta olmayan kapı, yol adı olmayan kapı, kapı numarası okunmayan kapı, çizgi olmayan yol, adsız çizgi ve bölge) \
                  ve üç listeyi verir: aynı yolda aynı kapı numarası (repeats), birden çok kapıdaki adres kodu (codes) ve kapıları yolun adını birden çok biçimde yazan yollar (spellings: her yazılış ve onu yazan kapı sayısı, en çok yazılan önce; adresin normalleştirilmesinin bulgusu). \
                  Mahalle ve ilçe adlarının yazılışları da (neighbourhoodSpellings: mahallenin ve ilçenin anahtarıyla; districtSpellings: ilçenin anahtarıyla; within mahallenin ilçesi); cad.addresses.normalize onları tek yazılışa getirir. \
                  Yollar adın Türkçe katlanmış biçimi, mahalle ve ilçeyle gruplanır (“Atatürk Cad.” ile “ATATÜRK CADDESİ” bir yoldur). \
                  Her liste önce sayısını, sonra ilk kapılarına göre ilk limit tanesini (1–100, varsayılan 100) nesnelerin kalıcı kimlikleriyle verir. \
                  Retler: invalid_limit, no_address_data, unknown_locator."
            .into(),
        aliases: vec!["adresdenetle".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Projenin adres verisini denetle".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Numarataj'ı denetle, her listeden ilk 20".into(),
                input: json!({ "locator": "adres-1", "limit": 20 }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ADDRESSES_CHECK)
    }
}

// Adres kaydıyla karşılaştır (docs/adr/0736), held together by fixtures/commands/v1/cad.addresses.compare.json.
pub(super) fn cad_addresses_compare() -> CommandDescriptor {
    CommandDescriptor {
        title: "Adres kaydıyla karşılaştır".into(),
        summary: "Projenin adres verisinin (locator; verilmezse ilki) kapılarını bir adres kaydıyla (kurumun ya da Ulusal Adres Veri Tabanı'nın adres kodu tablosu, UAVT) karşılaştırır; çizimi değiştirmez. \
                  Kayıt bir tablo dosyası (register.path: CSV ya da metin, XLSX, ODS; register.sheet çalışma kitabının sayfası) ya da çizimin bir katmanıdır (register.layer: nesnelerin öznitelikleri sütunlar, noktası yeri); ilk satır sütunları adlandırır. \
                  register.code adres kodunun sütunudur; street, door, neighbourhood, district, x ve y verildikleri yerde karşılaştırılır (mahalle ve ilçe yalnız kapılarda o alan varsa; x ve y projenin koordinatlarında). \
                  Bulgular: kodu kayıtta olmayan kapı (unregisteredDoors); kodu bir satırın ama adresi başka yazılan kapı (differences: yol, kapı no, mahalle, ilçe; adresin anahtarlarıyla karşılaştırılır, “Atatürk Blv.” ile “ATATÜRK BULVARI” aynıdır, yolun türü ikisi de söylüyorsa); satırın yerinden tolerance metreden (varsayılan 10) uzak kapı (distances); \
                  kodu hiçbir kapıda olmayan ve yolunda o numarada kapı bulunmayan kayıt adresleri (undrawnAddresses: bir binanın birden çok bağımsız bölümü tek adres, kodlarıyla); kayıtta birden çok satırdaki kod (registerRepeats: kapı ilk satırla karşılaştırılır). \
                  Her liste önce sayısını, sonra ilk limit tanesini (1–10 000, varsayılan 100) kapıların kalıcı kimlikleriyle, kayıt satırlarını sıra numaralarıyla (katmanda nesnelerin kimlikleriyle de) verir. \
                  Retler: invalid_limit, invalid_tolerance, register_missing, invalid_input, no_address_data, unknown_locator, no_address_codes, invalid_file_path, file_not_found, register_unreadable, layer_not_found, register_column_missing. Uyarı: register_cut (250 000 satırdan çok)."
            .into(),
        aliases: vec!["adreskaydi".into(), "uavtkarsilastir".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Belediyenin UAVT tablosuyla karşılaştır".into(),
                input: json!({ "register": { "path": "/kayit/uavt.csv", "code": "ADRES_NO", "street": "YOL", "door": "DIS_KAPI", "neighbourhood": "MAHALLE", "x": "X", "y": "Y" } }),
                output: None,
            },
            CommandExample {
                title: "Çizimdeki kayıt katmanıyla, 25 m toleransla".into(),
                input: json!({ "register": { "layer": "kayit", "code": "UAVT", "street": "YOL_ADI", "door": "KAPI_NO" }, "tolerance": 25.0 }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ADDRESSES_COMPARE)
    }
}

// Adres yazılışlarını düzelt (docs/adr/0647 §2), held together by fixtures/commands/v1/cad.addresses.normalize.json.
pub(super) fn cad_addresses_normalize() -> CommandDescriptor {
    CommandDescriptor {
        title: "Adres yazılışlarını düzelt".into(),
        summary: "Projenin adres verisinin (locator; verilmezse ilki) kapılarının yol (what: street), mahalle (neighbourhood) ya da ilçe (district) adını her grupta tek yazılışa getirir; tek geri alma adımıdır (“Adres yazılışlarını düzelt”). \
                  Gruplar cad.addresses.check'inkilerdir: yolun kapıları; mahallenin ve ilçenin anahtarıyla gruplanan kapılar; ilçenin anahtarıyla gruplanan kapılar; yalnız adı birden çok biçimde yazılanlar. \
                  Her grup, prefer'deki yazılışlardan yazdığı ilkini, yoksa en çok yazılanını (eşitlikte önce yazılan) alır; kırpılmış adı başka olan her kapının kapı katmanındaki alanına o yazılır, alanın kuralından geçerek. \
                  Cevap grupları (to, from, doors), yazılan kapı sayısını ve kalıcı kimliklerini verir; yazılacak kapı yoksa adım açılmaz. \
                  Retler: invalid_revision, revision_conflict, no_address_data, unknown_locator, invalid_input (kapılarda o alan yok, boş tercih), layer_locked, alanın kuralına uymayan yazılış (invalid_attribute)."
            .into(),
        aliases: vec!["adresduzelt".into(), "yazilisduzelt".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Yolların adlarını en çok yazılana getir".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Mahalle adlarında “Kızılay Mahallesi” yazılışını tercih et".into(),
                input: json!({ "what": "neighbourhood", "prefer": ["Kızılay Mahallesi"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ADDRESSES_NORMALIZE)
    }
}

// Adres verisi (docs/adr/0229 §14), held together by fixtures/commands/v1/cad.addresses.define.json.
// The web is paused (docs/adr/0228): the desktop's host alone runs it for now.
pub(super) fn cad_addresses_define() -> CommandDescriptor {
    CommandDescriptor {
        title: "Adres verisi".into(),
        summary: "Projenin adres verilerine bir tanım yazar (set: aynı kimliklinin yerini alır, yoksa sona eklenir) ya da birini siler (remove). \
                  Tanım, adres aramasının her aramada çizimden kurduğu dizinin kaynağıdır: kapı noktaları (nokta katmanı; yol ve kapı no alanları zorunlu, mahalle, ilçe, il, posta kodu, bina adı ve adres kodu isteğe bağlı), yollar (çizgi katmanı; ad zorunlu, mahalle ve ilçe isteğe bağlı) ve bölgeler (alan katmanları; mahalle, ilçe ve il düzeyinden en çok birer, ad zorunlu, mahallede ilçe isteğe bağlı); en düşük eşleşme puanı (50–100) ve Konumdan adres'in uzaklığı (metre). \
                  Adres verisi proje ayarıdır: yazmak çizimi kirli yapar, geri alma adımı değildir. Çizimde olmayan katmanı adlandıran tanım yazılır, unknown_layer uyarısıyla. \
                  Adres arama ve konumdan adres çizimi değiştirmez; sonuçları cad.entities.create ile yazılır. \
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
                title: "Numarataj: kapı noktaları, yol orta hatları ve mahalle sınırları".into(),
                input: json!({
                    "operation": "set",
                    "locator": {
                        "id": "adres-1",
                        "name": "Numarataj",
                        "doors": {
                            "layer": "kapi",
                            "street": "YOL_ADI",
                            "door": "KAPI_NO",
                            "neighbourhood": "MAHALLE",
                            "district": "ILCE",
                            "code": "UAVT"
                        },
                        "streets": { "layer": "yol-ekseni", "name": "YOL_ADI" },
                        "areas": [{ "layer": "mahalle", "level": "neighbourhood", "name": "AD" }],
                        "minScore": 85,
                        "reach": 100.0
                    }
                }),
                output: None,
            },
            CommandExample {
                title: "Adres verisini sil".into(),
                input: json!({ "operation": "remove", "id": "adres-1" }),
                output: Some(json!({ "locators": [], "revision": "8" })),
            },
        ],
        ..types::of(crate::CAD_ADDRESSES_DEFINE)
    }
}

// A derived GIS dataset against the drawing it was made from (docs/adr/0530), fixtures/commands/v1/cad.gis.derivation.json.
pub(super) fn cad_gis_derivation() -> CommandDescriptor {
    CommandDescriptor {
        title: "GIS türevini denetle".into(),
        summary: "path'teki, file.export.gis'in yazdığı GeoPackage'ın her satırını açık çizimde kaynağı olan nesneyle karşılaştırır; hiçbir şey yazmaz. \
                  Satırın kalıcı kimliği (kentos_uids, yoksa kentos_uid sütunu) çizimdeki nesneyi bulur. Nesnenin türev özeti (kentos_digest: bakışı dışında bütün alanlarının SHA-256'sı, blokta tanımın öznitelikleri de) satırınkinden başkaysa satır stale'dir: kaynak dışa aktarmadan sonra değişti, türev eski. \
                  Özet aynıysa satırın geometrisi ve öznitelik sütunları tablonun kaydındaki algoritma ve toleransla yeniden türetilen satırla karşılaştırılır (koordinatlar 1e-9 m içinde); farklıysa satır edited'dır: GIS'te değiştirilmiş, kaynak nesne değişmemiş; hangi alanların (geometry, öznitelik adları) farklı olduğu fields'tadır. \
                  Kimliği çizimde olmayan satır source_gone, tablonun katmanında olup satırı olmayan nesne not_exported'tur. Bir tablonun kaydındaki sapma kaydındaki toleransın üstündeyse over_tolerance sayılır. \
                  Cevap her tablonun sayılarını, toplamları, dosyanın kaydettiği kaynağı (proje, ad, sürüm) ve eşleşmeyen satırlar önce olmak üzere en çok limit satırı listeler. Türev, kaynağın yerine geçmez: stale ve edited satırlar çizimi değiştirmez ve GIS'teki değişiklik çizime geri yazılmaz."
            .into(),
        aliases: vec!["turevdenetle".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Dışa aktarılan türev hâlâ güncel mi".into(),
            input: json!({ "path": "/veri/parsel-turev.gpkg" }),
            output: None,
        }],
        ..types::of(crate::CAD_GIS_DERIVATION)
    }
}

// What a GIS changed in a derived dataset written back (docs/adr/0634 §1), fixtures/commands/v1/cad.gis.takeback.json.
pub(super) fn cad_gis_takeback() -> CommandDescriptor {
    CommandDescriptor {
        title: "GIS'ten geri al".into(),
        summary: "file.export.gis'in yazdığı türevde GIS'te değiştirilmiş satırları kaynağı olan nesnelere yazar, tek geri alma adımında (“GIS'ten geri al”). \
                  Yalnız cad.gis.derivation'ın edited dediği satır alınır: kaynağı dışa aktarmadaki gibi (özeti satırınkiyle aynı), satır türevin verdiğinden farklı. Kaynağı da değişen satır row_stale ile reddedilir: iki yan da değişti, GIS'teki değişiklik çizimdekinin üstüne yazılmaz. \
                  take: attributes (varsayılan) farklı sütunları kaynağın özniteliklerine yazar (katmanın alanının kuralıyla; yazıda metin, yükseklik, dönüş; blok yerleştirmesinde ölçek ve dönüş), geometri olduğu gibi kalır (geometry_left). \
                  take: geometry sütunları ve geometriyi alır: düz geometrili kaynak GIS'tekini olduğu gibi alır; kaynağı bir eğri olan (daire, yay, bükümlü kenar, elips, eğri, NURBS) nesne kirişleri alır ve analitik tanımı bırakılır, bağı kopar (link_broken, satırın broken'ı eski tür). \
                  Ardından satırlar eski (stale) olur: türevi yeniden dışa aktarın."
            .into(),
        aliases: vec!["turevdengerial".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "GIS'te düzeltilen parselin özniteliklerini çizime al".into(),
            input: json!({ "path": "/veri/parsel-turev.gpkg", "rows": [{ "table": "Parsel", "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001" }] }),
            output: None,
        }],
        ..types::of(crate::CAD_GIS_TAKEBACK)
    }
}

// A derived table made the GIS's own data (docs/adr/0634 §2), fixtures/commands/v1/cad.gis.detach.json.
pub(super) fn cad_gis_detach() -> CommandDescriptor {
    CommandDescriptor {
        title: "GIS türevinin bağını kopar".into(),
        summary: "file.export.gis'in yazdığı türevin tablolarını (tables boşsa bütün türev tablolarını) GIS'in kendi verisi yapar: her tablonun türetim kaydı, ne olduğunu, ne zaman ve neden koparıldığını söyleyen bir notla (https://kentos.app/derivation-detached/1) değişir ve satırları çizimin kalıcı kimliklerini bırakır, tek SQLite işleminde. \
                  Ardından tablo her tablo gibi bağlanır, okunur ve içe aktarılır; satırları yeni nesnelerdir, kaynakları sayılmaz; cad.gis.derivation onu artık saymaz. Çizim değişmez ve geri alma adımı değildir: kopan bağ geri gelmez, türev yeniden dışa aktarılır. \
                  Satırların sütunları (kentos_uid, kentos_digest de) olduğu gibi kalır. plan yazmadan söyler."
            .into(),
        aliases: vec!["turevbaginikopar".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsel tablosu artık GIS'in".into(),
            input: json!({ "path": "/veri/parsel-turev.gpkg", "tables": ["Parsel"], "reason": "Kadastro güncellemesi GIS'te sürecek" }),
            output: None,
        }],
        ..types::of(crate::CAD_GIS_DETACH)
    }
}

// Bound layers (docs/adr/0503), held together by fixtures/commands/v1/cad.sources.*.json.
pub(super) fn cad_sources_describe() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaynakları tanı".into(),
        summary: "path verilirse o GeoPackage'ın obje ve öznitelik tablolarını söyler: satır sayısı, geometri türü, bildirdiği EPSG, sütunlar (dosyadaki bildirimi ve alan türü) ve neler yapılabildiği (okuma, ekleme, güncelleme, silme, tek işlem, Z, M, eğri). \
                  path verilmezse projenin bağlı katmanlarını söyler: bağ, dosya yerinde mi (found), dosya katman onunla son eşleştiğinden beri değişti mi (changed), katman değişti mi (edited) ve katmanın tablodan farkı: tabloda olmayan (added), ikisinde olup farklı (modified) ve katmanda olmayan (removed) nesne sayıları. \
                  Nesne ile satır kalıcı kimlikle eşlenir, satır olarak karşılaştırılır (koordinatlar 0,001 mm içinde). Hiçbir şey yazmaz. \
                  path bir PostGIS adresiyse (postgresql://kullanıcı@sunucu:5432/veritabanı; parolasız: invalid_address) veritabanının tek tam sayı anahtarlı tablolarını şema.tablo adlarıyla söyler; ulaşılamayan veritabanı source_unreachable, bağlı katmanında found false."
            .into(),
        aliases: vec!["kaynaklar".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bir dosyanın tabloları".into(),
                input: json!({ "path": "/veri/kadastro.gpkg" }),
                output: None,
            },
            CommandExample {
                title: "Projenin bağlı katmanları".into(),
                input: json!({}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SOURCES_DESCRIBE)
    }
}

pub(super) fn cad_sources_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaynağa bağla".into(),
        summary: "Bir katmanı bir GeoPackage tablosunun çalışma kopyası yapar ya da bağı değiştirir. link: layer verilmezse tablonun satırları yeni bir katmana alınır (file.import.gpkg gibi, tek geri alma adımı; boş tablo boş katman); layer verilirse o katman tablonun nesnelerini olduğu gibi taşımalıdır (source_differs). \
                  Başka sistemdeki tablo yalnız reproject ile bağlanır (yoksa crs_mismatch): katmanın nesneleri projenin sisteminde, tablonunkiler kendi sisteminde kalır; eşitleme her seferinde çevirir, yazma tablonun sistemine geri çevirerek yazar, yaylı nesneler kesin çevrilemediği için bağlanmaz ve tabloda dokunulmadan kalır. Bağ dosyanın SHA-256'sını ve katmanın özetini tutar; projenin ayarıdır (.kcad şema 74), geri alma adımı değildir. \
                  extent [minX, minY, maxX, maxY] (projenin sisteminde) yeni katmana bağlamada yalnız kutusu o alana değen satırları alır: büyük tablonun bir parçasının çalışma kopyası; eşitleme alanın dışındaki satırları silinmiş saymaz, alanın dışına taşınan nesne kendi satırına yazılır; ters alan, var olan katman, geometrisiz tablo ve veritabanı invalid_extent. \
                  unlink bağı çözer, nesneler kalır. relink taşınan dosyanın yeni yerini verir; dosya aynı (aynı SHA-256) olmalıdır (source_changed). Bir tablo ve bir katman tek bağa (source_bound), en çok 1000 bağ. \
                  CBS projesinde link yoktur (bound_in_gis): verisi kaynağın tablolarındadır, tablo cad.layers.data ile veri katmanı olarak eklenir; bağlı katman Harita'nın teslim yoludur. \
                  path bir PostGIS adresi de olabilir (postgresql://kullanıcı@sunucu:5432/veritabanı, table şema.tablo): parola adrese yazılmaz (invalid_address), PGPASSWORD ya da ~/.pgpass'tan okunur; tablo tek tam sayı birincil anahtarlı olmalıdır; ulaşılamayan veritabanı source_unreachable."
            .into(),
        aliases: vec!["kaynakbagla".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsel tablosunu yeni katman olarak bağla".into(),
                input: json!({ "edit": { "kind": "link", "path": "/veri/kadastro.gpkg", "table": "parsel" } }),
                output: None,
            },
            CommandExample {
                title: "Taşınan dosyanın yeni yeri".into(),
                input: json!({ "edit": { "kind": "relink", "id": "kaynak-1", "path": "/arsiv/kadastro.gpkg" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SOURCES_EDIT)
    }
}

// İşlemler's tools as commands (docs/adr/0508).
pub(super) fn cad_processing_tools() -> CommandDescriptor {
    CommandDescriptor {
        title: "İşlem araçları".into(),
        summary: "İşlemler'in araçlarını parametreleriyle listeler: kimlik, ad, kategori yolu, açıklama, takma adlar; her parametrenin adı, etiketi, türü (features, number, text, boolean, choice, layer, point, expression, field, file, saveFile, network, addressSource, rasterValues, rasterPairs, fieldMap, layers), isteğe bağlılığı, bu çizimdeki varsayılanı ve seçimin değerleri. \
                  query adı, açıklaması, anahtar sözcükleri ya da kategorisi bütün sözcükleri tutanları (Türkçe harfler katlanır), kimliği ya da takma adı tam yazılanı bulur; category (kimliği) o kategorinin ve alt kategorilerinin araçlarını. Bilinmeyen kategori invalid_input. models: true modelleri de listeler (kimliği model: ile başlar, parametreleri girdileridir). Çizimi değiştirmez."
            .into(),
        aliases: vec!["islemler".into(), "araclar".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Geometri araçları".into(),
            input: json!({ "category": "geometry" }),
            output: None,
        }],
        ..types::of(crate::CAD_PROCESSING_TOOLS)
    }
}

pub(super) fn cad_processing_run() -> CommandDescriptor {
    CommandDescriptor {
        title: "İşlem aracını çalıştır".into(),
        summary: "İşlemler'in bir aracını açık değerlerle çalıştırır; masaüstünün İşlemler penceresinin çalıştırıcısı, tek geri alma adımı (adı aracın adı). Verilmeyen parametre bu çizimdeki varsayılanını alır. \
                  Nesne girdisi { scope: all } (görünen katmanlar), { scope: layer, layerId }, { scope: uids, uids }, { scope: selection } (girdinin selection'ının adlandırdığı nesneler) ya da { scope: visible } (view kutusundakiler), isteğe bağlı kinds ile; nesne girdisinin varsayılanı seçimdir. Dosya parametresi { path } (tablo dosyası pencerenin okuduğu gibi okunur) ya da { name, rows }. Ekranın seçimi ve görünümü okunmaz: yalnız girdinin selection'ı ve view'u. \
                  Retler sırayla: tools_unavailable, unknown_tool, invalid_uid, entity_not_found, invalid_parameters (aracın olmayan parametresi, kuralına uymayan değer, okunmayan dosya, view'suz görünen alan; parametresiyle), tool_failed (araç çalıştı ve durdu: kilitli katman, girdi yok, aracın kendi reddi; çizim değişmez). \
                  Cevap aracın özeti, eklediği ve değiştirdiği nesneler (kalıcı kimlikleriyle), seçtikleri, açtığı katmanlar, çıktıları (nesne çıktıları kalıcı kimliklerle, sayılar, metinler, tablolar), notları ve adımın adı. plan aracı çizimin bir kopyasında çalıştırır: aynı algoritmayla ne yazılacağını söyler, yeni nesnelerin kimlikleri kopyanındır. Raster araçları başsız ortamda rasterin bağlı ya da gömülü GeoTIFF ve PNG dosyasını okur, sonucu COG olarak yazar; adresteki raster, JPEG, NetCDF ve nokta bulutu dosyaları yalnız masaüstünde, başsız ortamda tool_failed. \
                  sink { path, overwrite } sonucu çizim yerine yeni bir GeoPackage'a yazar: araç kopyada çalışır, yaptığı nesnelerin katmanları birer tablo (adı katmanın adı, alanları sütun, kimlikler kentos_uids'te), çizim değişmez; dosya geçici adla yazılıp tek adımla yerine konur, var olan dosya yalnız overwrite ile değişir; retler invalid_file_path, file_exists, file_unwritable, nothing_to_export, GeoPackage'ın tutmadığı nesneler export_losses; cevabın sink'i yolu, boyu, SHA-256'sı ve tabloları, inputs'u okunan katmanlar, içeriklerinin özeti ve bağlı katmanların kaynak sürümleri; her tablo soyunu GeoPackage'ın metadata uzantısında taşır (https://kentos.app/lineage/1: araç, istek, girdiler ve özetleri, motor, zaman). \
                  sink.mode: new (varsayılan: yeni dosya), addTables (var olan GeoPackage'a tablo ekler; aynı adlı tablo table_exists ile reddedilir, dosyanın başka tablosuna dokunulmaz) ya da replaceTables (aynı adlı nesne ya da öznitelik tablosunu yenisiyle değiştirir; başka tabloya dokunulmaz; ad nesne ya da öznitelik tablosu olmayan bir tablonunsa iki kipte de table_not_replaceable); mode new dışında dosya var olmalı (file_not_found), GeoPackage olarak okunmalı (import_unreadable), çizimin koordinat sistemini taşımalı (crs_mismatch), overwrite verilmez (invalid_input). Tablolar tek SQLite işleminde, beş bin satırlık parçalarla yazılır; hata ya da durdurma (iş olarak çalışırken) dosyayı olduğu gibi bırakır. sink.tables aracın tablo çıktılarını (özet, rapor) da birer öznitelik tablosu olarak yazar: adı çıktının etiketi, sütunları başlıkları (metin; hücreler aracın gösterdiği yazı), sinkReport'ta output adıyla görünür; yalnız tablo üreten araç yalnız onu yazar. Cevabın sinkReport'u kipi, her tablonun satırlarını, geometri türünü, Z ve M'ini, sütunlarının öznitelikleriyle eşlemesini, dosyanın dokunulmayan tablolarını ve parça sayısını söyler; satırların kalıcı kimlikleri kentos_uids tablosundadır. \
                  tool “model:” ve modelin kimliği de olabilir (model:builtin.parcelSheet; cad.processing.tools'un models'i listeler): modelin girdileri parametreleridir, adımları sırayla çalışır, hepsi tek geri alma adımıdır (adı modelin adı); bir adım çalışmazsa önceki adımların sonuçları geri alınır, hiçbir şey yazılmaz. \
                  Cevabın record'u koşunun kaydıdır (kentos.run-record 1): araç ya da model ve sürümü, aldığı değerler (varsayılanlar doldurulmuş, nesneler kalıcı kimliklerle: aynen verilince aynı işi yeniden çalıştırır), girdi katmanları ve içerik özetleri, çizimin sürümü, projenin koordinat sistemi, varsa tohum, motor ve ev sahibi, başlangıç zamanı ve süresi, her adımın girdi ve çıktı kayıt sayısı ve süresi, kesin toplam. Kayıt proje dosyasına yazılmaz (yazılsa kendisi bir düzenleme olurdu, çizimin sürümünü oynatırdı); requestId verilen çağrının cevabı, kaydıyla, proje dosyasının istek defterinde kalır (256 istek, her cevap 64 KB'a kadar) ve sink'e yazılan her tablo kaydı soyunun run alanında taşır. İş olarak çalışırken durdurma aracın kendi soru noktalarında da duyulur (iptal: çizim ve dosya olduğu gibi); aracın kendisi sormuyorsa araç bitince duyulur."
            .into(),
        aliases: vec!["islem".into(), "process".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Seçili parsellerin köşelerini numarala".into(),
                input: json!({ "tool": "points.numberVertices", "selection": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2401"] }),
                output: None,
            },
            CommandExample {
                title: "Parsel ve imar kesişimi dosyaya".into(),
                input: json!({ "tool": "geometry.intersection", "parameters": { "input": { "scope": "layer", "layerId": "parsel" }, "overlay": { "scope": "layer", "layerId": "imar" } }, "sink": { "path": "/is/kesisim.gpkg" } }),
                output: None,
            },
            CommandExample {
                title: "Bir katmanın nesnelerine tampon".into(),
                input: json!({ "tool": "geometry.buffer", "parameters": { "input": { "scope": "layer", "layerId": "parsel" }, "distance": 5 } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_PROCESSING_RUN)
    }
}

// Toplu çalıştırma (docs/adr/0529).
pub(super) fn cad_processing_batch() -> CommandDescriptor {
    CommandDescriptor {
        title: "İşlem aracını toplu çalıştır".into(),
        summary: "İşlemler'in bir aracını ya da modelini (tool, model: kimliğiyle) bir parametre tablosunun satırlarıyla sırayla çalıştırır: her satır cad.processing.run'ın aynı aracı, aynı çalıştırıcısı, aynı retleriyle koşar; parameters bütün satırların ortak değerleridir, rows[i].parameters satırın kendi değerleri onların üstüne gelir (örnek: aynı araç birkaç girdi katmanına ya da birkaç tampon uzaklığına); selection ve view her satıra aynen verilir. \
                  Satırlar sırayla çalışır, her biri kendinden öncekilerin yazdığını görür. Bütün toplu iş tek geri alma adımıdır (adı “Toplu: <araç>”) ve varsayılan onError: stop ile ya hep ya hiç yazılır: bir satır çalışıp dururlarsa ya da durdurulursa (iş olarak çalışırken: satırlar arasında ve çalışan aracın içinde) önceki satırların sonuçları geri alınır, hiçbir şey yazılmaz. onError: continue ile çalışırken duran satır tek başına geri alınır (modelin önceki adımlarını da), öteki satırlar yazılır, yine tek adımda; duran satırlar cevabın failed listesinde (index, label, code, message) ve kaydın failed'ında, batch_rows_failed uyarısıyla söylenir; bütün satırlar durursa hiçbir şey yazılmaz, adım yoktur. Durdurma (iptal) hiçbir kipte satır hatası değildir: bütün toplu iş geri alınır. En çok 500 satır. \
                  Retler sırayla: tools_unavailable, empty_batch, too_many_rows, sonra her satır için cad.processing.run'ın retleri (unknown_tool, invalid_uid, entity_not_found, invalid_parameters), yolu rows[i]. ile başlar; çalışırken batch_row_failed (onError: stop: satır çalıştı ve durdu ya da değerleri önceki satırların yazdıklarına artık uymuyor; ileti satırı söyler); çalıştırmadan önceki retler onError: continue ile de ret kalır. \
                  Cevap her satırın cad.processing.run cevabı (kendi kaydıyla), toplu işin özeti ve kaydı (kind batch, adımları satırlar) ve adımın adıdır. plan aynısını çizimin okuma kopyasında çalıştırır, çizim değişmez; sink bu komutta yoktur."
            .into(),
        aliases: vec!["topluislem".into(), "batch".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Aynı aracı üç tampon uzaklığıyla çalıştır".into(),
                input: json!({ "tool": "geometry.buffer", "parameters": { "input": { "scope": "layer", "layerId": "parsel" } }, "rows": [
                    { "label": "5 m", "parameters": { "distance": 5 } },
                    { "label": "10 m", "parameters": { "distance": 10 } },
                    { "label": "20 m", "parameters": { "distance": 20 } }
                ] }),
                output: None,
            },
            CommandExample {
                title: "Parsel ölçü yazıları modelini iki ön ekle çalıştır".into(),
                input: json!({ "tool": "model:builtin.parcelSheet", "selection": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2401"], "rows": [
                    { "parameters": { "prefix": "A" } },
                    { "parameters": { "prefix": "B" } }
                ] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_PROCESSING_BATCH)
    }
}

pub(super) fn cad_sources_sync() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaynakla eşitle".into(),
        summary: "Bağlı katmanı tablosuyla eşitler. write: katmanın değişikliklerini tabloya yazar, tek SQLite işleminde: yeni nesneler kalıcı kimlikleriyle eklenir (kentos_uids), değişenler fid'leriyle güncellenir, silinenler silinir, katmanın tabloda olmayan alanları sütun olarak eklenir; mekânsal dizin kendi tetikleyicileriyle izler, tanımadığı tablolara dokunulmaz. \
                  Dosya katman onunla son eşleştiğinden beri değiştiyse yazılmaz (source_changed, conflict); geometrisi tablonun sütununa uymayan nesne geometry_mismatch (Z ve M de: Z'yi yasaklayan sütuna kotlu, isteyene kotsuz, hiçbirine kısmen kotlu nesne yazılmaz; M için de aynı); tablonun tutmadığı nesneler (yazı, ölçü) ve alanı olmayan öznitelikler çizimde kalır (export_losses). Yazma geri alma adımı değildir: dosya yazılır. \
                  read: tablonun satırlarını katmana alır, tek geri alma adımı (“Kaynaktan oku: tablo”): değişen nesnelerin görünüşü kalır, yeni satırlar eklenir, tabloda olmayanlar silinir. Katman son eşleşmeden beri değiştiyse discard olmadan okunmaz (pending_changes, conflict). \
                  PostGIS tablosu da aynı kurallarla, tek veritabanı işleminde yazılır: tablo yazarlara kilitlenir, sürümü yeniden denetlenir, kalıcı kimlikler şemanın kentos_uids tablosunda; ulaşılamayan veritabanı source_unreachable. \
                  with (yalnız write) başka bağlı katmanları aynı işlemde yazar: üst kayıt ile alt kayıtları ya hep birlikte ya hiç: her katman önce denetlenir, biri reddedilirse (source_readonly, geometry_mismatch, source_changed, relation_dangling) hiçbiri yazılmaz; katmanlar tek GeoPackage dosyasında ya da tek PostGIS veritabanında olmalıdır (veritabanında tablolar adlarının sırasıyla kilitlenir, her birinin satırları tabanına karşı denetlenir; iki kaynağa birden tek işlem olmaz, transaction_split); cevabın layers'ı her katmanın payı, relations'ı eşli ilişkilerin eşleme satırlarıdır. \
                  cad.sources.relate ile eşlenen çoktan çoğa ilişki katmanlarıyla birlikte yazılır: eşleme tablosunun satırları alt katmanın çok değerli alanını izler, alan metin sütunu olarak yazılmaz; eşlenmemiş çoktan çoğa başvuru “; ” ile birleşmiş metin olarak kalır ve relation_unmapped ile söylenir, dosyanın tanınmayan temsilli ilişkisi metne çevrilmez. read eşli ilişkinin alanını eşleme satırlarından doldurur. \
                  plan dosyayı okur, hiçbir şey yazmaz ve sayıları söyler."
            .into(),
        aliases: vec!["kaynakesitle".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsel katmanının değişikliklerini dosyaya yaz".into(),
                input: json!({ "layer": "import-parsel", "direction": "write" }),
                output: None,
            },
            CommandExample {
                title: "Başkasının değiştirdiği tabloyu yeniden oku".into(),
                input: json!({ "layer": "import-parsel", "direction": "read" }),
                output: None,
            },
            CommandExample {
                title: "Parseli ve maliklerini aynı işlemde yaz".into(),
                input: json!({ "layer": "parsel", "direction": "write", "with": ["malik"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SOURCES_SYNC)
    }
}

// Both sides of a bound layer changed (docs/adr/0538), held together by
// fixtures/commands/v1/cad.sources.reconcile.json.
pub(super) fn cad_sources_reconcile() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaynakla uzlaştır".into(),
        summary: "Hem katmanı hem tablosu son eşleşmeden beri değişen bağlı katmanı uzlaştırır. Bağın tabanı (son eşleşmede her nesnenin katmandaki ve tablodaki özeti) ile karşılaştırılır: yalnız katmanın değiştirdiği nesne tabloya yazılır, yalnız tablonun değiştirdiği (başka bir yazılımda ya da KentOS'ta) katmana alınır, ikisinin aynı biçimde değiştirdiği uyuşur. \
                  İkisinin de değiştirdiği nesne tabana karşı alan alan birleştirilir: yalnız bir yanın değiştirdiği öznitelik ve geometri o yanınkini alır, iki yan birden farklı değiştirdiği öznitelik ya da geometri çatışmadır (iki yanın değerleriyle); nesne, tabanın alan kaydı yoksa bütün olarak çatışır (field_base_missing). Birinin silip öbürünün değiştirdiği nesne de çatışmadır. \
                  Birlikte değişen nesneler bir gruptur ve birlikte, tek yanla çözülür: ortak köşesini iki yanın da taşıdığı komşular ve bir yanın sildiği üst kayıtla öbür yanın eklediği ya da değiştirdiği alt kayıt (ilişki). Son yazan kazanmaz: take (nesne ya da grup için) ve rest (kalanlar) ile bir yan seçilir; bir grubun nesneleri farklı yanlara seçilemez (group_split). \
                  with ile aynı GeoPackage dosyasının başka bağlı katmanları aynı çağrıda ve tek SQLite işleminde uzlaştırılır (başka dosyadaki katman transaction_split). \
                  plan dosyayı okur, hiçbir şey yazmaz ve hepsini söyler. Yürütme bütün çatışmalar çözülmeden yapılmaz (unresolved_conflicts, conflict); çözülünce tablonun yanı katmana alınır, katmanın yanı tabloya yazılır: tek geri alma adımı (“Uzlaştır: tablo”) ve tek işlem, dosyanın yazılamaması ikisini de geri alır. \
                  Tabanı olmayan bağ (bu sürümden önce bağlanan, MAX_BASE_ROWS'tan çok nesneli katman) uzlaştırılamaz (no_source_base): önce yazın ya da okuyun. Alan sınırlı çalışma kopyasında yalnız alandaki satırlar karşılaştırılır."
            .into(),
        aliases: vec!["kaynakuzlastir".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parsel katmanıyla tablonun farkını gör".into(),
                input: json!({ "layer": "import-parsel" }),
                output: None,
            },
            CommandExample {
                title: "Bir çatışmada tablonun hâlini, kalanlarda katmanınkini al".into(),
                input: json!({ "layer": "import-parsel", "take": [{ "object": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2401", "side": "table" }], "rest": "layer" }),
                output: None,
            },
            CommandExample {
                title: "Parsel ve bina katmanlarını tek çağrıda, tek işlemde uzlaştır".into(),
                input: json!({ "layer": "import-parsel", "with": ["import-bina"], "rest": "table" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SOURCES_RECONCILE)
    }
}

// A many-to-many reference in a bound GeoPackage (docs/adr/0532), held together by
// fixtures/commands/v1/cad.sources.relate.json.
pub(super) fn cad_sources_relate() -> CommandDescriptor {
    CommandDescriptor {
        title: "İlişkiyi dosyaya eşle".into(),
        summary: "Projenin bir ilişkisinin (cad.relations.edit) çok değerli alanı (alt kayıt birden çok üstün kimliğini “; ” ile tutar) bağlı GeoPackage'da nasıl tutuluyor: iki katman da aynı dosyanın tablolarına bağlıysa metin sütunu (text), KentOS'un ilişki temsili (mapped), dosyanın başka bir temsilli ilişkisi (foreign) ya da profile uymayan ilişkisi (broken); bağlı olmayan (unbound), ayrı kaynaklardaki (split) ve tek kimlikli (single) ilişki. \
                  check hiçbir şey yazmaz, durumu ve nedenini söyler. map GeoPackage ilişki profilinde (OGC 18-000, gpkgext_relations) “kentos_references” ilişkisini ve eşleme tablosunu (base_id: alt kaydın fid'i, related_id: üstün fid'i) tek SQLite işleminde yazar; satırlar katmanların alandaki başvurularından kurulur. Eşlenen alan sütun olarak yazılmaz ve okunmaz, eşleme tablosu tek temsildir; cad.sources.sync eşleme satırlarını katmanlarla birlikte yazar ve okur. Dosyanın başka bir temsilli ilişkisi ya da eşleme tablosu olmayan bir tablo üzerine yazılmaz (relation_unsupported), noktalı virgüllü metne de çevrilmez. \
                  unmap ilişkiyi ve eşleme tablosunu dosyadan kaldırır; başvurular katmanda kalır ve sonraki yazmada metin sütunu olur (relation_unmapped uyarısıyla). Dosya katmanlar onunla son eşleştiğinden beri değiştiyse yazılmaz (source_changed, conflict). Bağ ve dosya revizyonları güncellenir; geri alma adımı değildir (dosya yazılır). plan yazmadan söyler."
            .into(),
        aliases: vec!["iliskiesle".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselin maliklerinin dosyada nasıl tutulduğunu söyle".into(),
                input: json!({ "relation": "parsel-malik", "action": "check" }),
                output: None,
            },
            CommandExample {
                title: "Parsel-malik ilişkisini GeoPackage ilişki profiline eşle".into(),
                input: json!({ "relation": "parsel-malik", "action": "map" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SOURCES_RELATE)
    }
}

// A question asked of a data set where it is (docs/adr/0581), held together by
// fixtures/commands/v1/cad.sources.query.json.
pub(super) fn cad_sources_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaynağı sorgula".into(),
        summary: "Bir veri kümesini bulunduğu yerde sorgular: path ve table ile bir GeoPackage dosyasının ya da bir PostGIS adresinin (postgresql://…, parolasız) tablosunu, layer ile çizimin bir katmanını (scope loaded: çizimin nesneleri, bağlı katmanda çalışma kopyası; scope source: bağlı katmanın kaynağının bütün tablosu). \
                  bbox (projenin sisteminde; kaynağın sistemi başkaysa ona çevrilir) kutusu değen kayıtları, near (at, tolerance) yere tolerans içindeki kayıtları (tanımlama), filter İfadeyle seç'in dilinde koşulu tutan kayıtları verir. fields döndürülecek alanları, geometry kaydın geometrisini projenin sisteminde ISO WKT olarak seçer. \
                  Kayıtlar anahtar sırasıyla sayfa sayfadır (limit 0–10 000, varsayılan 100; cursor önceki sayfanın next'i); anahtar sırası ekleme ve silmede kararlıdır. count sorunun tuttuğu bütün kayıtları sayar; statistics alanların istatistiğini (kentos.statistics/1: okunan, atlanan, toplam, ortalama, en az, en çok, standart sapma; kesin ondalık metinler) sayfadan değil bütün kayıtlardan verir. \
                  Kutu, sütunlar ve süzgecin kaynağın denetleyebildiği kısmı kaynağa gider: koşul ifadenin tuttuğu her kaydı tutar, kaynaktan gelen her kayıt ifadeyle burada yeniden sınanır; sonuç kaynağın kurallarından bağımsızdır. plan ne yapıldığını söyler: kutu (index, geometry, local), okunan sütunlar, kaynağa giden koşul değerleriyle ve tam olup olmadığı, burada yapılanlar, sıra. \
                  Kayıtların kalıcı kimliği (uid) aynı kaynağı açan her pencerede ve bağlı katmanın çalışma kopyasında aynıdır. Parçası bağlı katmanın çalışma kopyası tam veri kümesi değildir: partial ve partial_scope uyarısı. Çizimi değiştirmez."
            .into(),
        aliases: vec!["kaynaksorgu".into(), "sourcequery".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Büyük parsellerin ilk sayfası, dosyadan".into(),
                input: json!({ "path": "/veri/kadastro.gpkg", "table": "parsel", "filter": "alan > 1000",
                               "fields": ["ada", "parsel_no", "alan"], "limit": 50 }),
                output: None,
            },
            CommandExample {
                title: "Bağlı katmanın kaynağındaki bütün parsellerin alan istatistiği".into(),
                input: json!({ "layer": "parsel", "scope": "source", "limit": 0, "count": true, "statistics": ["alan"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SOURCES_QUERY)
    }
}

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
        permissions: vec![],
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

// A GeoPackage into the drawing (docs/adr/0502), held together by fixtures/commands/v1/file.import.gpkg.json.
pub(super) fn file_import_gpkg() -> CommandDescriptor {
    CommandDescriptor {
        title: "GeoPackage içe aktar".into(),
        summary: "path'teki GeoPackage'ın (.gpkg) obje ve öznitelik tablolarını açık çizime alır: her tablo çizimde aynı adlı katmana, yoksa tablonun sütunlarını alan olarak taşıyan yeni bir katmana gider; yeni katmanlar dosyanın adındaki gruba girer. tables yalnız adı verilen tabloları alır, layers bir tabloyu var olan bir katmana yönlendirir. \
                  Nokta ve çok nokta nokta nesnesi, çizgi ve eğri (dairesel yay, birleşik eğri) çoklu çizgi (yaylar bulge olarak kesin), alan ve eğri alan delikleriyle alan, çok parçalılar parçalarıyla gelir; Z köşelerin kotu, M çoklu çizginin ölçüsüdür. Geometrisi olmayan ya da boş satır geometrisiz kayıttır. \
                  NULL değer özniteliğin yokluğu, boş metin boş metindir; 2⁵³'ten büyük tam sayılar büyük tam sayı (bigint), dilimli ya da kesirli tarih ve saat zaman damgası (instant), BLOB ikili (binary) alanına kayıpsız gelir; KentOS'un yazdığı dosyanın belgesi UUID ve JSON sütunlarını da söyler. Her satırın kalıcı kimliği dosyanın kentos_uids'i ya da tablo ve fid'den türetilmiş kimliktir: aynı dosya ikinci kez alınmaz (entity_exists). \
                  Dosyanın koordinat sistemi projeninkinden başkaysa reproject ile projenin sistemine çevrilir (projenin datum seçimleriyle), yoksa crs_mismatch; sistem bildirmeyen dosya olduğu gibi alınır (crs_undeclared). Telde geometri metredir. Bütün alınanlar tek geri alma adımıdır (“GeoPackage: ad.gpkg”); plan dosyayı okur, hiçbir şey yazmaz. merge var olan katmanın nesneleriyle anahtar sütunuyla ya da kalıcı kimlikle birleştirir (eşleşen güncellenir, eşleşmeyen eklenir ya da atlanır, yinelenen anahtar durdurur ya da reddedilir), rejects reddedilen satırları nedenleriyle CSV'ye yazar."
            .into(),
        aliases: vec!["gpkgin".into(), "geopackage".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Belediyenin parsel ve bina GeoPackage'ı".into(),
            input: json!({ "path": "/veri/kadastro.gpkg", "tables": ["parsel", "bina"] }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_GPKG)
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
        permissions: vec![],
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
        permissions: vec![],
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
        permissions: vec![],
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
