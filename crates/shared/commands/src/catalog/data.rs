//! The catalog's commands of views, references, rasters, sensors, point clouds and meshes (docs/adr/0013): `descriptors` lists them in the catalog's order, each
//! command's descriptor is a function of its own named after the command.

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        cad_templates_apply(),
        cad_sheets_set(),
        cad_navigator_read(),
        cad_xrefs_edit(),
        cad_xrefs_list(),
        cad_images_edit(),
        cad_inserts_clip(),
        cad_assets_check(),
        cad_schedules_create(),
        cad_extract_run(),
        cad_extract_table(),
        cad_schedules_edit(),
        cad_schedules_query(),
    ]
}

fn cad_templates_apply() -> CommandDescriptor {
    CommandDescriptor {
        title: "Mimari şablonu".into(),
        summary: "Mimari çalışma paketinin eksik katman, yazı/ölçü stili, blok, duvar stili, kat ve paftalarını ekler. \
                  settingsMode=keep birim ve çizim ölçeğini korur (GUI varsayılanı); settingsMode=template gösterilen paket ayarını (m / 1:100, yeni Mimari projesiyle aynı; unit verilirse o gösterim birimi) uygular. Koordinat sistemli projede birim metre kalır; template kipi bu projede başka birimi unit_needs_local ile reddeder. Model koordinatlarını yeniden ölçeklemez. \
                  Açık kiplerde mevcut tanımlar, fontlar ve katman durumları korunur; planın review alanı önce/sonra birim-ölçek/mahal yöntemi ile kimlik/ad eşleşmesinde korunacak parçaları verir. Tüm paket ayarlar ve paftalar dahil tek undo adımıdır; hata kısmi yazmaz. keep ile unit birlikte template_settings_conflict olur. \
                  settingsMode alanı yoksa eski v1 davranışı sürer: boş çizime cm (unit yalnız mm/cm), nesneli çizimde birimi koruma uyarısı, her çizime 1:50 (paketin kendisi m / 1:100 olsa da); ayarlar ve pafta kitabı bu eski çağrıda undo dışında. Eski otomasyonu korumak içindir; yeni çağrılar açık kip kullanmalı. \
                  Paket: mimari-ofis standardı, KentOS blok kitaplığı ve duvar stilleri, iki kat, A-101/A-301 1:100 ve A-501 1:20 A3 paftalar. Çıktı eklenen adları sayar; plan yazmaz. expectedRevision değişmişse conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Mevcut birim ve ölçeği koruyarak mimari paketi ekle".into(),
                input: json!({ "name": "mimari", "settingsMode": "keep" }),
                output: None,
            },
            CommandExample {
                title: "Eski v1 otomasyon çağrısı, milimetre".into(),
                input: json!({ "name": "mimari", "unit": "mm" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_TEMPLATES_APPLY)
    }
}

fn cad_sheets_set() -> CommandDescriptor {
    CommandDescriptor {
        title: "Pafta seti".into(),
        summary: "Projenin pafta kitabını pafta seti olarak listeler; çizimi ve kitabı değiştirmez. details=true tam kitap, sistem şablonları, standardRatios ve güncel namedViews listesini verir; pictures=true gömülü resim baytlarını ekler. Canlı adlı görünümün çerçeve ölçeği ve köşeleri güncel kaynaktan hesaplanır; book içindeki capture değişmez. Paftalar kitabın sırasıyla, adlarının numarasıyla serilere ayrılır (A-101 → A-1 Planlar; A-2 Görünüşler, A-3 Kesitler, A-5 Detaylar; numarasız Diğer, en sonda). Her harita çerçevesi: kimliği, adı, ölçeği, gösterdiği zemin (dört köşesi doğu ve kuzey, metre; kutusu) ve ona bakan görünüm işaretleri; atlas gibi sabit görünümü olmayan çerçevenin zemini yoktur. \
                  uids verilince etkilenen çerçeveler: nesnelerden birinin kutusu çerçevenin zemin kutusuyla kesişen (shows), nesnelerden bir görünüm işaretinin hedefi olan (marked) ve zemini bilinmeyen (unknown) çerçeveler, kitabın sırasıyla; paftaları yeniden basılacaklardır. Kutu kesişimidir: fazladan pafta listelenebilir, eksik listelenmez."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Pafta seti".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Bir duvarın etkilediği paftalar".into(),
                input: json!({ "uids": ["01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e81"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SHEETS_SET)
    }
}

fn cad_navigator_read() -> CommandDescriptor {
    CommandDescriptor {
        title: "Proje gezgini".into(),
        summary: "Projenin katlarını, adlı görünümlerini, paftalarını ve çizelgelerini aralarındaki bağlarla listeler; çizimi ve kitabı değiştirmez. Her kat: kimliği, adı, kotu, üzerindeki nesnelerin sayısı (açıklık duvarının, etiket nesnesinin katında), tarifi o katı çizen görünümler ve o katı çizen pafta haritaları. Her görünüm: tarifinin katı, sürümü ve ölçeği, ona bağlı haritalar. Her pafta: serisi ve haritaları (bağlı görünüm, kayıp görünüm, kat, ölçek; cad.sheets.set'inkiler). Her çizelge: tablonun kimliği, neyi listelediği, başlığı ve listelediği nesne sayısı. unleveled katsız nesnelerin sayısıdır. \
                  uid verilince nesnenin nerede göründüğü: katı, onu çizen görünümler (alanının kutusu nesnenin kutusuyla kesişen, tarifi katını, tadilat durumunu ve türünü dışarıda bırakmayan), onu çizen haritalar (cad.sheets.set'in shows'u), onu listeleyen çizelgeler ve onu adlandıran etiketler. Kutu kesişimidir: fazladan listelenebilir, eksik listelenmez."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Proje gezgini".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Bir kapının göründüğü yerler".into(),
                input: json!({ "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e81" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_NAVIGATOR_READ)
    }
}

fn cad_xrefs_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dış başvuru".into(),
        summary: "Başka bir çizim dosyasını dış başvuru olarak bağlar ve yönetir; her işlem tek geri alma adımı. operation.kind: attach (path mutlak .kcad ya da .pdf yolu; page PDF'in sayfası, 1'den, yoksa 1; mode attach ya da overlay; name yoksa dosyanın adı; at, scale, rotation derece; layerId yerleştirmenin katmanı): kaynağın nesneleri (resim, raster ve tablo dışında) bir blok tanımı olur, katmanları “Dış başvuru: ad” grubunun altına gelir, bir yerleştirme konur; reload kaynağı yeniden okur (yerleştirmeler aynı, kaynağın nesnelerine bağlı ölçüler ve kılavuz uçları aynı nesneleri izler, silineninki kopar); unload içeriği boşaltır; repath yeni yoldaki dosyayı bağlar ve yükler; detach tanımı, getirdiklerini, bütün yerleştirmelerini ve katman grubunu siler; bind (mode bind: katmanlar grupta kalır; insert: aynı yoldaki katmanlarla birleşir) sıradan bloğa çevirir; paths projenin arama yollarını yazar (ayar; kaynak yolunda ve göreli yolunda yoksa bu klasörlerde aranır); underlay PDF altlığının görünüşünü yazar (fade %0–80 soldurma, monochrome tek renk, plot false yazdırılmaz); resetLayers bu çizimde dış başvurunun katmanlarına yapılan değişiklikleri (renk, çizgi tipi, kalınlık tek geri alma adımı; görünürlük, kilit, dondurma ve yazdırma katman bayrağı) kaynağınkine döndürür, katman durumları (paftaların kendi görünüşü) kalır. \
                  diff: true ile reload ve repath (planı önizlemedir) değişeni söyler: parçalar yerel kimlikleriyle same, changed, added, removed; getirdiği tanımlardan gelen ve giden; parçalara bağlı ölçü, kılavuz, tarama, yazı alanı ve tablo hücreleri followers'ta (follows, breaks, unties); kopan bağ ties_break uyarısıyla söylenir. Kaynağın kalıcı kimliğini tanımadığı nesne içeriğiyle bulunur; kaynakta silinen parçanın yeri ve yerel kimliği başka nesneye geçmez. \
                  PDF altlığı: sayfanın çizgileri, dolguları ve yazıları kâğıt metresinde (1 pt = 0,0254/72 m) sol alt köşesinden bir çizim olarak okunur, katmanları PDF'in isteğe bağlı içerik grupları; resimler ve gölgelemeler alınmaz (pdf_left_out); kenet ve ölçü onun çizgilerine olur ama sonuç kâğıttan okunmuştur, kanıtlanmış CAD geometrisi değildir (underlay_measure). \
                  Kaynağın attach dış başvuruları iç içe gelir, overlay olanlar gelmez; döngü xref_cycle. drawing açık çizimin dosya yolu: göreli yol ve döngü için. İç içe gelen dış başvuru kendi başına değiştirilemez (nested_xref). Plan yazmadan ne olacağını söyler."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Mimari planı dış başvuru olarak ekle".into(),
                input: json!({ "operation": { "kind": "attach", "path": "/proje/mimari/plan.kcad", "layerId": "0" } }),
                output: None,
            },
            CommandExample {
                title: "Yeniden yükle".into(),
                input: json!({ "operation": { "kind": "reload", "name": "plan" } }),
                output: None,
            },
            CommandExample {
                title: "Yeniden yüklemenin farkı (plan ile önizleme)".into(),
                input: json!({ "operation": { "kind": "reload", "name": "plan" }, "drawing": "/proje/ofis.kcad", "diff": true }),
                output: None,
            },
            CommandExample {
                title: "Taşınan kaynağı içerikle bulunan adaya bağla".into(),
                input: json!({ "operation": { "kind": "repath", "name": "plan", "path": "/arsiv/plan-tasindi.kcad" }, "diff": true }),
                output: None,
            },
            CommandExample {
                title: "Katmanları kaynağa döndür".into(),
                input: json!({ "operation": { "kind": "resetLayers", "name": "plan" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_XREFS_EDIT)
    }
}

fn cad_xrefs_list() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dış başvurular".into(),
        summary: "Çizimin dış başvurularını blok sırasıyla listeler; çizimi değiştirmez. Her biri: adı, blok kimliği, türü, bulunduğu yol (yolunda yoksa drawing'in klasöründen göreli yolu), durumu (loaded, unloaded, missing: dosya yok, changed: dosyanın özeti yüklenenden başka, Yeniden yükle alır), onu getiren, yerleştirme ve nesne sayısı, katman grubu, nasıl bulunduğu (path, relative, searchPath, none) ve bulunamadıysa denenen yollar; affected: true her birinin yerleştirmelerini gösteren paftaları ve adlı görünümleri de verir. review: true kaynak ağını inceler: kullanılan revizyon (digest, değiştiyse dosyanınki current), ağdaki derinlik (depth), çizimin gösterdiği (content: source kaynağın kendisi, cached kaynak yok ya da başka revizyon, son yüklenen kopya; none boşaltılmış), getirdikleri (brings), katmanlarını adlandıran katman durumları (layerStates), pafta pencerelerinin katmanları için kendi ezmeleri (viewportOverrides: pafta, harita öğesinin kimliği ve adı, katmanın ağaçtaki yolu, dondurma, yazdırma, renk, çizgi tipi, desen, kalınlık µm; hiçbir dış başvuru işlemi, Katmanları kaynağa döndür de, onlara dokunmaz) ve bulunamayan ya da değişen için izinli yerlerdeki (kayıtlı yolun, göreli yolun ve çizimin klasörü, arama yolları; alt klasörlere inilmez, en çok 512 dosya, dosya başına 512 MB) adaylar: içerik özeti aynı olan (match content: taşınmış ya da yeniden adlandırılmış) önce, aynı adlı başka içerik (match name) sonra. Aday kendiliğinden bağlanmaz; Yolu değiştir (repath) ile bağlanır. Kayıtlı mutlak yolu olmayan kaynağın yedekleri (göreli yol, arama yolları, sonunda çizimin klasöründe dosyanın adı) yalnız son yüklenen baytlarsa kaynaktır."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Dış başvurular ve durumları".into(),
                input: json!({ "drawing": "/proje/ofis.kcad" }),
                output: None,
            },
            CommandExample {
                title: "Etkilenen paftalar ve görünümlerle".into(),
                input: json!({ "drawing": "/proje/ofis.kcad", "affected": true }),
                output: None,
            },
            CommandExample {
                title: "Kaynak ağının incelemesi ve taşınan kaynağın adayları".into(),
                input: json!({ "drawing": "/proje/ofis.kcad", "affected": true, "review": true }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_XREFS_LIST)
    }
}

fn cad_images_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Resmin kaynağı".into(),
        summary: "Resimlerin kaynağını değiştirir; her işlem tek geri alma adımı, bütün ya da hiç; çerçeve, dönüş, kırpma ve saydamlık değişmez. operation.kind: embed (Göm: uids'in, verilmezse çizimin bütün bağlı resimlerinin dosyası okunur, PNG ya da JPEG ve en çok 32 MB; baytları projenin kitaplığına içeriğinden kimlikli resim olarak girer, resim gömülü olur); relink (Yeniden bağla: uids'in resimleri file dosyasını gösterir, mutlak ya da drawing'in klasöründen göreli; gömülü resim bağlı olur). Bağlı resmin dosyası kayıtlı yolda, drawing'in klasöründen göreli ve projenin arama yollarında aranır. Plan yazmadan ne olacağını söyler."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bütün bağlı resimleri göm".into(),
                input: json!({ "operation": { "kind": "embed" }, "drawing": "/proje/ofis.kcad" }),
                output: None,
            },
            CommandExample {
                title: "Resmi başka dosyaya bağla".into(),
                input: json!({ "operation": { "kind": "relink", "uids": ["018f6c1e-0000-7000-8000-000000000001"], "file": "fotograflar/cephe.jpg" }, "drawing": "/proje/ofis.kcad" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_IMAGES_EDIT)
    }
}

fn cad_inserts_clip() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kırp".into(),
        summary: "Blok ve dış başvuru yerleştirmelerini kırpar; tek geri alma adımı “Kırp”. operation.kind: set (boundary çizimde: rectangle a, b köşeleriyle ya da polygon points; inverted dışını gösterir; frame hide, show: yalnız ekranda çerçeve, plot: çerçeve içerikle çizilir ve yazdırılır), remove (sınır kalkar), frame (çerçevenin görünüşü), invert (içi ve dışı yer değiştirir). Sınır yerleştirmenin tanımında saklanır: yerleştirme taşınınca, döndürülünce, ölçeklenince onunla gider. Dolu alanlar alan olarak, çizgiler ve kapalı eğrilerin sınırları yol olarak kesilir; yazı, nokta ve tarama kutusunun ortasına göre ya bütün ya hiç. Kilitli katmandakiler atlanır ve sayılır. Retler: no_entities, invalid_uid, entity_not_found, not_an_insert, layer_locked, invalid_clipping (en az 3, en çok 10 000 köşe, alanı olan, kendini kesmeyen), not_clipped, invalid_revision, revision_conflict; uyarılar layer_locked, clip_empty. Plan yazmadan ne olacağını söyler."
            .into(),
        aliases: vec!["XCLIP".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Dikdörtgenle kırp".into(),
                input: json!({ "uids": ["018f6c1e-0000-7000-8000-000000000001"], "operation": { "kind": "set", "boundary": { "kind": "rectangle", "a": { "x": 0, "y": 0 }, "b": { "x": 10, "y": 6 } } } }),
                output: None,
            },
            CommandExample {
                title: "Çokgenin dışını göster, çerçeveyi yazdır".into(),
                input: json!({ "uids": ["018f6c1e-0000-7000-8000-000000000001"], "operation": { "kind": "set", "boundary": { "kind": "polygon", "points": [{ "x": 0, "y": 0 }, { "x": 8, "y": 0 }, { "x": 4, "y": 5 }] }, "inverted": true, "frame": "plot" } }),
                output: None,
            },
            CommandExample {
                title: "Kırpmayı kaldır".into(),
                input: json!({ "uids": ["018f6c1e-0000-7000-8000-000000000001"], "operation": { "kind": "remove" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_INSERTS_CLIP)
    }
}

fn cad_assets_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bağlı dosyalar".into(),
        summary: "Çizimin bağlı olduğu bütün dosyaları tek listede verir; çizimi değiştirmez: dış başvurular (arama yollarıyla), bağlı resimler, rasterler, nokta bulutları, bağlı tablolar, ekler ve bağlı katmanların kaynakları. Her biri: türü, kimin (uid, block, source), adı, kayıtlı yolu, bulunduğu yer ve nasıl (path, relative, searchPath, none; adres ve veritabanına bakılmaz), durumu (ok, changed: kayıtlı SHA-256'dan başka, missing, unloaded, remote, database), denenen yollar. drawing açık çizimin dosyası; kinds yalnız bu türler; digests: false özet hesaplamaz."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bütün bağlı dosyalar".into(),
                input: json!({ "drawing": "/proje/ofis.kcad" }),
                output: None,
            },
            CommandExample {
                title: "Yalnız dış başvurular ve resimler, özetsiz".into(),
                input: json!({ "drawing": "/proje/ofis.kcad", "kinds": ["xref", "image"], "digests": false }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ASSETS_CHECK)
    }
}

fn cad_schedules_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Çizelge".into(),
        summary: "Çizimin açıklıklarından, mahallerinden, kolonlarından ya da duvarlarından (of: openings, spaces, columns, walls) bir çizelge tablosu yerleştirir; sol üst köşesi at. Tek geri alma adımı “Çizelge”. \
                  columns sütunlardır (field: number, type, form, width, height, sill, head, wall, level, phase, count, area, perimeter, volume, name, usage, tag, place, length, thickness, attr; title başlık, attr öznitelik adı); verilmezse türün sütunları. filter kat, tadilat durumu, biçim (yalnız açıklıkta) ve katmanla süzer; sort sütunlara göre sıralar (yoksa çizimin sırası); group aynı satırları birleştirir (adet, alan, çevre, hacim ve uzunluk toplanır); total toplam satırı ekler. \
                  Çizelgenin satırları her adımda belgece yeniden yazılır: kapı değişince satırı da değişir. Uzunluklar projenin biriminde ve basamağında, alanlar alan biriminde. height yazı yüksekliği (m; verilmezse projenin tablo yüksekliği çizim ölçeğinde). Katman açıkça verilir."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Kapı ve pencere çizelgesi, numaraya göre".into(),
                input: json!({ "layerId": "cizelge", "at": { "x": 20.0, "y": 10.0 }, "of": "openings", "sort": [{ "column": 0 }], "total": true }),
                output: None,
            },
            CommandExample {
                title: "Zemin katın mahal çizelgesi".into(),
                input: json!({ "layerId": "cizelge", "at": { "x": 20.0, "y": 0.0 }, "of": "spaces", "filter": { "levels": ["zemin"] }, "total": true }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SCHEDULES_CREATE)
    }
}

fn cad_extract_run() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri çıkarımı".into(),
        summary: "Bir veri çıkarımı tarifini (recipe) ya da bir çıkarım tablosunun (table) tarifini çalıştırır; hiçbir şey yazmaz. Tarif açık çizimi (current, varsayılan evet) ve salt okunur başka çizimleri (drawings: .kcad ya da KentOS JSON yolları, base klasöründen) okur; türler (kinds: insert, line, polyline, polygon, circle, arc, ellipse, spline, hatch, dimension, text, point, leader; yoksa insert), blok adları ve katman adlarıyla süzer. \
                  Sayım kapsamı (scope) açıktır: nested iç içe blokların içine bakar (her iç yerleştirme ve parça kendi yoluyla sayılır), arrays items her dizi öğesini, whole diziyi bir Dizi olarak sayar; hidden görünürlük durumunun gizlediği parçaları ve gizli/dondurulmuş katmanlardakileri de sayar; xrefs dış referansın içine bakar, tarifin ayrıca okuduğu çizime giden referansa asla bakmaz (bir kez sayılır). Her oluşumun yolu (çizim#kimlik/yerel kimlik, dış referansta /x:kaynak kimliği) bir kez sayılır ve members'ta izlenir. \
                  Sütunlar (columns): drawing, kind, block, layer, variant, attribute (tag), count (adet), length (m/cm/mm/km), area (m2/donum/ha), measured (ölçünün gerçek uzunluğu), shown (ölçünün yazılan metni: sözcüktür, toplanmaz), overridden, computed (önceki bir miktar sütunu × noktalı ondalık katsayı, birimiyle), joined (join ile eşlenen dış tablonun sütunu). group yazı sütunları aynı satırları birleştirip miktarları toplar; sort sütunlara göre sıralar; total yuvarlanmamış değerlerden Toplam satırı yazar; hücreler en sonda yuvarlanır. \
                  join: CSV/XLSX/ODS dosyasının key başlıklı sütunu tarifin on sütunuyla eşlenir; eşlenmeyen anahtarlar notes.unmatched, kullanılmayanlar notes.unused. table verilince stale tablonun kaynaklarının değişip değişmediğini söyler. drawingPath açık çizimin kendi dosyasıdır: tarif onu okursa reddedilir. Okunan dosyalar yalnız okunur, özetleri read'de.".into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "İki çizimden iç içe bloklarla parça listesi, dış açıklama tablosuyla".into(),
                input: json!({ "recipe": { "name": "Mobilya listesi", "drawings": ["kat2.kcad"], "kinds": ["insert"], "scope": { "nested": true, "xrefs": true }, "columns": [{ "label": "Blok", "value": { "of": "block" } }, { "label": "Açıklama", "value": { "of": "joined", "field": "Açıklama" } }, { "label": "Adet", "value": { "of": "count" } }], "group": true, "sort": [{ "column": 0 }], "total": true, "join": { "path": "aciklama.csv", "key": "Blok", "on": 0 } }, "base": "/proje" }),
                output: None,
            },
            CommandExample {
                title: "Duvar uzunluğu ve ölçülerin gerçek değeri".into(),
                input: json!({ "recipe": { "name": "Metraj", "kinds": ["line", "dimension"], "columns": [{ "label": "Katman", "value": { "of": "layer" } }, { "label": "Uzunluk", "value": { "of": "length" }, "decimals": 2 }, { "label": "Gerçek ölçü", "value": { "of": "measured" } }, { "label": "Yazılan", "value": { "of": "shown" } }], "group": true, "total": true } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_EXTRACT_RUN)
    }
}

fn cad_extract_table() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri çıkarımı tablosu".into(),
        summary: "cad.extract.run'ın tarifini sol üst köşesi at olan bir tablo olarak yazar; tek geri alma adımı “Veri çıkarımı tablosu”. Tablo tarifini, okunan kaynakların özetlerini, her veri satırının anahtarını ve son çıkarılan hücreleri saklar. \
                  Tabloyu güncelle (cad.tables.edit refresh) tarifi yeniden çalıştırır: kaynağı değişmeyen elle düzeltilmiş hücre ve kullanıcının eklediği sütunlar, biçimler, formüller, alanlar ve satır yükseklikleri satır anahtarıyla taşınır; toplamın tüm veri satırlarını kapsayan formül aralığı büyür ya da küçülür. Kaynağı da değişen elle düzeltme, kullanıcı verisi olan ve kaynaktan kalkan satır ya da elle eklenen satır tabloyu olduğu gibi bırakır (refresh_kept); overrides replace kaynağı yazar ve sayar. \
                  Satır bulamayan tarif tablo yazmaz (extraction_empty). Katman verilmezse etkin katman; height yazı yüksekliği (m; verilmezse projenin tablo yüksekliği çizim ölçeğinde). Miktar sütunları sağa yaslanır.".into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Blok adetleri tablosu".into(),
            input: json!({ "recipe": { "name": "Bloklar", "columns": [{ "label": "Blok", "value": { "of": "block" } }, { "label": "Adet", "value": { "of": "count" } }], "group": true, "total": true }, "at": { "x": 20.0, "y": 0.0 } }),
            output: None,
        }],
        ..types::of(crate::CAD_EXTRACT_TABLE)
    }
}

fn cad_schedules_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Çizelgeyi düzenle".into(),
        summary: "Bir çizelgeyi değiştirir; tek geri alma adımı “Çizelgeyi düzenle”. operation: cell (row tablonun satırı, 0 başlıktır; column sütun; value hücrenin yazısı) satırın nesnelerinin kendi alanına yazılır: numara, tür, genişlik, denizlik, lento, ad, kullanım, etiket, kalınlık ve öznitelik düzenlenir, uzunluk projenin biriminde okunur, boş yazı isteğe bağlı alanı kaldırır; \
                  adet, alan, çevre, hacim, yükseklik, uzunluk, duvar, kat, tadilat durumu, konum ve biçim hesaplanır (cell_computed); birden çok nesneli gruplu satırın numarası yazılmaz (schedule_group_number). set sütunları, süzgeci (null kaldırır), sıralamayı, grubu ve toplamı değiştirir. \
                  Satırın nesnelerinden biri kilitli katmandaysa hiçbir şey yazılmaz. Plan yazmadan çizelgeyi olacağı gibi gösterir."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "İkinci satırın numarasını yaz".into(),
                input: json!({ "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e70", "operation": { "kind": "cell", "row": 2, "column": 0, "value": "K02" } }),
                output: None,
            },
            CommandExample {
                title: "Türe göre grupla".into(),
                input: json!({ "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e70", "operation": { "kind": "set", "columns": [{ "field": "type" }, { "field": "width" }, { "field": "count" }], "group": true } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SCHEDULES_EDIT)
    }
}

// A schedule's columns and rows read back (docs/adr/0733 §6).
fn cad_schedules_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Çizelgeyi oku".into(),
        summary: "Bir çizelgenin (uid) sütunlarını ve satırlarını okur, yazmaz. columns: başlık (birimiyle), alan, editable (hücresi satırın nesnelerine yazılır: numara, tür, genişlik, denizlik, lento, ad, kullanım, etiket, kalınlık, kaplamalar, öznitelik) ya da hesaplanır, summed (gruplu satır, ara toplam ve toplam toplar). \
                  rows: tablodaki sırası (cad.schedules.edit'in row'u), rolü (heading başlık, data nesnelerin satırı, header grup başlığı, footer ara toplam, total genel toplam), hücreleri ve veri satırının nesneleri (kalıcı kimlikler, çizimin sırasıyla): düzenlenen bir hücre bu nesnelere yazılır. Başlık ve ara toplam satırının nesnesi yoktur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Hangi hücre hangi kapılara yazılır".into(),
            input: json!({ "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e70" }),
            output: None,
        }],
        ..types::of(crate::CAD_SCHEDULES_QUERY)
    }
}
