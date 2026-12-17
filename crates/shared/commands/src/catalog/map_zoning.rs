//! The catalog's commands of the zoning plan drawn from its roads (docs/adr/9255 §19 on): each command's descriptor is
//! a function of its own named after the command; map.rs lists them in the catalog's order.

use super::*;
use serde_json::json;

// Yapı yaklaşma sınırı (docs/adr/9255 §19), held by fixtures/commands/v1/cad.zoning.setbacks.draw.json.
pub(super) fn cad_zoning_setbacks_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yapı yaklaşma sınırı".into(),
        summary: "Her parselin yapı yaklaşma sınırını içine çizer; tek geri alma adımı “Yapı yaklaşma sınırı”. uids parseller (parsel katmanının alanları) ya da adalar (parselleri). \
                  Yola bakan kenar ön (köşe parselde iki), ilk önün karşısındaki arka, kalanlar yan; mesafeler adanın OnCekme, YanCekme, ArkaCekme'si, yoksa PAİY m.23: ön 5, yan ve arka 3 m ve 4'ün üstündeki her kat için 0,50; bitişik nizamda yan 0; blokta komşu parselle ortak yan, ikizde numara eşiyle (1–2, 3–4) ortak yan 0. \
                  Sınır yapi-yaklasma katmanına (yoksa aynı adımda açılır, kesik çizgi) kapalı çizgi olarak yazılır, önceki sınır kalkar. Her parsel için yapılaşabilir alan ve TAKS × parsel alanı verilir; küçük olan geçerlidir (PAİY 20/3). \
                  Uyarı: setback_empty (çekmelere yetmeyen parsel), no_road_front (yola bakmayan parsel; en uzun kenarı ön). Ret: no_entities, invalid_uid, entity_not_found, not_a_parcel, invalid_revision, revision_conflict, layer_locked."
            .into(),
        aliases: vec!["yapiyaklasma".into(), "cekme".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir adanın bütün parsellerine".into(),
            input: json!({ "uids": ["0192f5c0-1420-7000-8000-000000000003"] }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_SETBACKS_DRAW)
    }
}

// İmar planı lejandı (docs/adr/9255 §21), held by fixtures/commands/v1/cad.zoning.legend.json.
pub(super) fn cad_zoning_legend() -> CommandDescriptor {
    CommandDescriptor {
        title: "İmar planı lejandı".into(),
        summary: "İmar planının lejandını sol üst köşesi at'ta, layerId katmanına çizer; tek geri alma adımı “İmar planı lejandı”. Yalnız plandakiler yazılır: karar alanlarının taşıdığı kullanımlar, MPYY lejandının grup adlarının altında, lejandın sırasıyla. \
                  Her kullanım bir örnek alan (kullanımın plan kademesindeki alan sembolüyle, planda göründüğü gibi; sembolü olmayanın yalnız çevresi) ve adıdır. Sembolü olmayan kullanımlar “Diğer” başlığı altında, profilin bilmediği kod en sonda yazıldığı gibi. \
                  Yerleşim yazı yüksekliği H'ye göre (height kâğıt mm, yoksa 2,5; çizim ölçeğiyle metre): başlık LEJANT 1,2H; 2,4H aşağıdan başlayarak grup adı 3H'lik satırda, her kullanım 9H'lik satırda: örnek 8H × 7H (MPYY sembolünün işareti içine sığar), ad 9H sağda, örneğin ortası hizasında. Nesneler “İmar lejandı” özniteliğini taşır; yeniden çizilince eski lejant önce kalkar. \
                  rows her kullanımın kodunu, adını, grubunu, sembolünü, alan sayısını ve toplam alanını verir. Ret: not_finite, invalid_height, invalid_revision, revision_conflict, no_plan_areas (kullanımı yazılı karar alanı yok), katman (layer_not_found, not_a_layer, layer_locked), eski lejandın kilitli katmandaki nesnesi (layer_locked); gizli katmana layer_hidden uyarısı."
            .into(),
        aliases: vec!["imarlejandi".into(), "lejant".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Planın sağına lejant".into(),
            input: json!({ "at": { "x": 487500.0, "y": 4420300.0 }, "layerId": "plan-notlari" }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_LEGEND)
    }
}

// Yol alanları (docs/adr/9255 §47), held by fixtures/commands/v1/cad.zoning.roads.areas.json.
pub(super) fn cad_zoning_roads_areas() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yol alanları".into(),
        summary: "İmar planının yollarının e-Plan'ın istediği kapalı alanlarını, yolların enkesitinden (Kaldirim, Refuj) layerId katmanına çizer; tek geri alma adımı “Yol alanları”. \
                  Adanın kaldırımı: adanın bir yola bakan her kenarı (ortası yolun ekseninden yarı genişliği kadar uzakta, milimetreyle) o yolun kaldırımı kadar dışarı ötelenir; hiçbir yola bakmayan ama bir yolun yarı genişliği ve kaldırımı içinde kalan kenar (iki yol arasındaki köşe kırığı) en geniş böyle kaldırım kadar; öbürleri kalır. Ardışık ötelenen kenarlar doğrularının kesiştiği yerde buluşur (yay aynı merkezli yaydır); kaldırım bu halkanın adadan arta kalanıdır, her parçası kapalı alan. \
                  Yolun refüjü: ekseni çevresinde refüj genişliğinde şerit, öbür yolların şeritleri (kendi genişlikleri, uçları en geniş yolun yarısı kadar uzatılmış) çıkarılarak: refüj kavşakta açılır. \
                  Halkalar saat yönünün tersine, en alt köşeden (x, sonra y); önce adaların kaldırımları planın ada sırasıyla, sonra refüjler; parçalar en alt köşelerine göre. Nesneler “Yol alanı” özniteliğini taşır (kaldırım, refüj); yeniden çizilince eskiler önce kalkar; kaldırımı ve refüjü olmayan planda yalnız eskiler kalkar. Çizilmiş alanlar planın bir parçası değişince aynı adımda izler (belgenin izleyicisi, aynı hesap). \
                  Ret: invalid_revision, revision_conflict, no_zoning_plan (planın yolu yok), katman (layer_not_found, not_a_layer, layer_locked), eski yol alanının kilitli katmandaki nesnesi (layer_locked); gizli katmana layer_hidden uyarısı."
            .into(),
        aliases: vec!["yolalanlari".into(), "kaldirim".into(), "refuj".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kaldırım ve refüjleri Yollar katmanına çiz".into(),
            input: json!({ "layerId": "yollar" }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_ROADS_AREAS)
    }
}

// Analizi çizime işaretle (docs/adr/9255 §43), held by fixtures/commands/v1/cad.zoning.marks.write.json.
pub(super) fn cad_zoning_marks_write() -> CommandDescriptor {
    CommandDescriptor {
        title: "Analizi çizime işaretle".into(),
        summary: "İmar planının analizinin (cad.zoning.analysis) dışarıda bıraktığı konut alanlarını layerId katmanına kalıcı olarak işaretler; tek geri alma adımı “Plan analizi işareti”. Hesap analizin kendisidir; bu komut yeniden hesaplamaz. \
                  İşaretlenen her alan (bir yürüme kuralının unserved'ı ya da KAKS'sız konut, population.withoutFar) planın karar alanı sırasıyla: alanın her dış halkası boyunca, yazı yüksekliğinin yarısı kadar içeride kapalı bir çizgi (alan buna dar gelirse halkanın kendisi) ve içinde satırları: dışında kaldığı her yürüme mesafesi kuralların sırasıyla (“<ad> <mesafe> m dışında”), KAKS'ı yoksa “KAKS yok”. Satırlar 1,5H arayla, ortaları alanın ağırlık merkezinde (merkez alanın dışındaysa kenarlarından en uzak noktasında); H yazı yüksekliği (height kâğıt mm, yoksa 2,5; çizim ölçeğiyle metre). walking yürümenin ölçüsü (straight kuş uçuşu, network yol ağı). \
                  Nesneler “Plan analizi” özniteliğini taşır; yeniden işaretlenince eski işaretler önce kalkar; dışarıda kalan alan yoksa yalnız eskiler kalkar. marks her alanın kimliğini ve satırlarını verir. \
                  Ret: not_finite, invalid_height, invalid_revision, revision_conflict, analizin reddi (no_plan_areas), katman (layer_not_found, not_a_layer, layer_locked), eski işaretin kilitli katmandaki nesnesi (layer_locked). Uyarı: layer_hidden, walking_no_roads (yolu olmayan planda yol ağı istenince kuş uçuşu)."
            .into(),
        aliases: vec!["analiziisaretle".into(), "hizmetdisi".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Dışarıda kalan konut alanlarını Plan notları katmanına işaretle".into(),
            input: json!({ "layerId": "plan-notlari", "walking": "network" }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_MARKS_WRITE)
    }
}

// Yol düzenle (docs/adr/9255 §22), held by fixtures/commands/v1/cad.zoning.roads.edit.json.
pub(super) fn cad_zoning_roads_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yol düzenle".into(),
        summary: "İmar planının çizilmiş yollarına yeni genişlik, tür ya da dönüş dairesi verir; tek geri alma adımı “Yol düzenle”. uids planın yolları; width, kind, turn verilmeyen olduğu gibi kalır, turn 0 dönüş dairesini kaldırır. \
                  Adalar adımın sonunda çizilen yoldaki gibi izler: her eski ada en çok örtüştüğü yeni adada nesnesini ve kararını korur, biçimi değişir; yola bağlı genişlik işaretleri yeni değeri yazar. Parseller yeniden bölünmez. \
                  blocks planın ada sayısı, changedBlocks biçimi değişenler; parcels yeni genişliğin girdiği parseller (yeni adaların dışında kalan alanı 0,01 m²'den çok artan), parcels_cut uyarısıyla; trimParcels ile bu parseller aynı adımda yeni adalara kırpılır (adada kalan en büyük parçası, numarası korunur; yolun bütünüyle aldığı parsel kalır), trimmed onları verir. Değer değişmiyorsa hiçbir şey yazılmaz. \
                  Ret: no_entities, invalid_input (değer yok), invalid_uid, entity_not_found, not_a_plan_road, not_finite, plan_road_width, invalid_revision, revision_conflict, layer_locked (kilitli katmandaki yol; hiçbiri değişmez). sidewalk (her yandaki kaldırım), median (ortadaki refüj) ve cycle (her yandaki bisiklet şeridi) yolun öznitelikleridir (Kaldirim, Refuj, BisikletSeridi; 0 kaldırır): iki kaldırım, refüj ve iki şerit taşıt yoluna yer bırakmalı (yoksa plan_road_width). Uyarı: plan_road_narrow, parcels_cut, sidewalk_narrow (2,25 m'den dar kaldırım, Yaya Yolları ve Kaldırımlar Yönetmeliği Ek-2 Tablo-1), cycle_narrow (1,30 m'den dar bisiklet şeridi, Bisiklet Yolları Yönetmeliği m.4/8). Plan yolların yeni hâlini, adaları, değişen ada sayısını ve kesilen parselleri verir."
            .into(),
        aliases: vec!["yolduzenle".into(), "yolgenisligi".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Yolu 15 m yap".into(),
            input: json!({ "uids": ["0192f5c0-1420-7000-8000-000000000002"], "width": 15.0 }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_ROADS_EDIT)
    }
}

// Planın ayarları (docs/adr/9255 §25), held by fixtures/commands/v1/cad.zoning.design.set.json.
pub(super) fn cad_zoning_design_set() -> CommandDescriptor {
    CommandDescriptor {
        title: "Planın ayarları".into(),
        summary: "Yollarından çizilen imar planının ayarlarını değiştirir; tek geri alma adımı “Planın ayarları”. Verilmeyen değer olduğu gibi kalır. \
                  preset hazır köşe kuralıdır (İstanbul BB Ulaşım Daire Başkanlığı 07.06.2012 kararının satırları): tarihi (20 m'den dar yola bakan kenar 3 m, öbürü 5 m), yerlesik (15 m'den dar 3 m, öbürü 5 m), gelisme (20 m'den dar 5 m, öbürü 7 m; öntanımlı), calisma (her yolda 12 m). corners kuralın kendisidir (basamaklar dardan genişe, en çok 10; ölçüler 0–100 m); ikisi birden verilmez. \
                  personArea kişi başına inşaat alanı (5–500 m²), districtPopulation ilçenin projeksiyon nüfusu (0 kaldırır; EK-2'nin sütununu seçer). Yeni köşe kuralı adaları aynı adımda yeniden kırar; adalar nesnelerini ve kararlarını korur. \
                  Çıktı ve plan: ayarların yeni hâli, kural hazır kurallardan biriyse preset, ada sayısı ve biçimi değişen ada sayısı (changedBlocks). Değer değişmiyorsa hiçbir şey yazılmaz. \
                  Ret: invalid_input (değer yok; preset ile corners birlikte), not_finite, invalid_plan_design (aralık dışı değer, yolu söylenir), no_zoning_plan, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["planinayarlari".into(), "kosekurali".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Tarihî alanın köşe kuralı".into(),
            input: json!({ "preset": "tarihi" }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_DESIGN_SET)
    }
}

// Plan notları (docs/adr/9255 §27), held by fixtures/commands/v1/cad.zoning.notes.write.json.
pub(super) fn cad_zoning_notes_write() -> CommandDescriptor {
    CommandDescriptor {
        title: "Plan notları".into(),
        summary: "İmar planının notlarını (plan hükümlerini) çizer; tek geri alma adımı “Plan notları”. notes sırasıyla notlardır (en çok 60, her biri en çok 1 000 karakter, boş olmaz; baştaki ve sondaki boşluk atılır); boş liste notları kaldırır. \
                  Başlık PLAN NOTLARI ve notlar tek çok satırlı yazıdır: her not kendi satırında “n. not”, kutu genişliği width (kâğıt mm, yoksa 150; 20–1 000) içinde sarılır; yazı yüksekliği height (kâğıt mm, yoksa 2,5), başlık 1,2 katı, yazı başlığın 2,4H altında. Notlar yazının Not 1, Not 2… özniteliklerinde de durur, oradan geri okunur. \
                  Yer at, yoksa eski notların yeri, yoksa plan sınırının sağ üst köşesinin 2H doğusu; katman layerId, yoksa eski notlarınki, yoksa profilin Plan notları katmanı, yoksa etkin katman. Nesneler “Plan notları” özniteliğini taşır; yeniden yazılınca eski notlar aynı adımda kalkar. \
                  Ret: invalid_input (çok not, boş not, uzun not, yer yok, genişlik aralık dışı), not_finite, invalid_height, invalid_revision, revision_conflict, katman (layer_not_found, not_a_layer, layer_locked), eski notların kilitli katmandaki nesnesi (layer_locked); gizli katmana layer_hidden uyarısı."
            .into(),
        aliases: vec!["plannotlari".into(), "planhukumleri".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "İki not".into(),
            input: json!({ "notes": ["Bu plan 1/1000 ölçekli uygulama imar planıdır.", "Plan onama sınırı içinde PAİY hükümleri geçerlidir."] }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_NOTES_WRITE)
    }
}

// Ada (docs/adr/9255 §29), held by fixtures/commands/v1/cad.zoning.blocks.define.json.
pub(super) fn cad_zoning_blocks_define() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ada tanımla".into(),
        summary: "İmar planına elle ada tanımlar; tek geri alma adımı “Ada tanımla”. at noktasının çevresinde çizgilerin kapattığı bölge (cad.entities.boundary'nin bulduğu; içteki kapalı çizgiler delik) planın Karar alanları katmanına, Ada özniteliği numarasıyla yazılır; orada karar alanıdır: Kullanım, Yapılaşma koşulu, Parsellere böl ve Plan analizi ona çalışır. \
                  number ada numarasıdır (1–20 karakter, baştaki ve sondaki boşluk atılır); yoksa karar alanlarının en büyük tam sayı numarasının bir fazlası, o da yoksa 1. boundaries ve boundaryLayer bölgeyi saran çizgileri sınırlar (cad.entities.boundary'ninki gibi). Çizimde planın katmanları yoksa aynı adımda açılır. \
                  Ret: invalid_input (numara boş ya da uzun), not_finite, already_a_block (nokta zaten bir adanın içinde; adanın numarası söylenir), sonra cad.entities.boundary'ninkiler (no_entities, invalid_uid, invalid_revision, revision_conflict, entity_not_found, layer_not_found, not_enclosed) ve Karar alanları katmanınınkiler (not_a_layer, layer_locked); gizli katmana layer_hidden uyarısı. Plan yazılacak adayı ve numarasını verir."
            .into(),
        aliases: vec!["ada".into(), "adatanimla".into(), "adaolustur".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Çizgilerle çevrili alanı ada yap".into(),
            input: json!({ "at": { "x": 487030.0, "y": 4420040.0 } }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_BLOCKS_DEFINE)
    }
}

// Adaları numarala (docs/adr/9255 §32), held by fixtures/commands/v1/cad.zoning.blocks.number.json.
pub(super) fn cad_zoning_blocks_number() -> CommandDescriptor {
    CommandDescriptor {
        title: "Adaları numarala".into(),
        summary: "İmar planının adalarına numara verir; tek geri alma adımı “Adaları numarala”. AADHY m.21: düzenleme sahasının kuzeybatısından saat yönünde, mahallenin son ada numarasından (after; yoksa 0) devam. \
                  Sıra sabit kuraldır: adaların ağırlık merkezleri, alanlarıyla ağırlıklı ortak merkezlerinin çevresinde, en kuzeybatıdaki adadan (kuzey eksi doğu en büyük) başlayarak saat yönünde; aynı yöndekilerden merkeze yakın olan önce, sonra çizimdeki sıra. uids yalnız bu adalar; yoksa bütün karar alanları. Ada özniteliği yazılır; numara zaten öyleyse dokunulmaz. \
                  Numaralar planındır; kesin numarayı kadastronun izleme cetveli verir (TKGM 2025/4 m.17). Ret: no_entities, invalid_uid, entity_not_found, not_a_decision, no_plan_areas, invalid_revision, revision_conflict, layer_locked (kilitli katmandaki ada; hiçbiri numaralanmaz). Plan sırayı ve numaraları verir."
            .into(),
        aliases: vec!["adanumarala".into(), "adano".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Mahallenin son ada numarası 120".into(),
            input: json!({ "after": 120 }),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_BLOCKS_NUMBER)
    }
}
