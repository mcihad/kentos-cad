//! The catalog's descriptors of the road project: its graph, its state and what it produces.

use super::*;
use serde_json::json;

pub(super) fn road_project_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yol projesini sorgula".into(),
        summary: "Yol projesinin ağacını bugün okur; hiçbir şey yazmaz: yüzeyler, akslar (altında boykesitleri, kesit takımları, deverleri, kavşakları), tip kesitler, koridorlar (altında kübajları ve Brükner'leri, korkulukları, menfezleri, duvarları), pafta takımları, poz defteri; yol komutlarının çizimleri ana kaynaklarının altında. Her satırın türü, kimliği, adı, ebeveyninin sırası, durumu (current, new, stale, unbuildable, unsolved, approved, changed, missing, edited, gone) ve nedenleri. Çizim, kaynaklarından biri çizildiğinden beri değişince stale, nesnelerinden biri silinince missing, elle değişince edited, ana kaynağı silinince gone olur. deep yüzeyleri ve koridorları kurar, onaylı kübajları ve Brükner'leri hesaplar. \
                  Harita projesinde de: yüzeyleri, platformları ve onlardan çizilenler (eş yükselti, planda platform, sıfır hattı; sıfır hattı iki yüzeyinin değişimini izler). \
                  Retler: not_a_road_project (yol ve harita projesi değil)."
            .into(),
        aliases: vec!["yolprojesi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kurarak, sorunlarıyla".into(),
            input: json!({ "deep": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_PROJECT_QUERY)
    }
}

// İş grafiği (plan/map-cad.md MAP-20, docs/adr/1940).
pub(super) fn road_project_graph() -> CommandDescriptor {
    CommandDescriptor {
        title: "İş grafiği".into(),
        summary: "Yol ve harita projesinin kaynaktan paftaya zincirini tek grafik olarak okur; hiçbir şey yazmaz. Düğümler: yüzeylerin nokta ve kırık çizgi katmanları (layer), proje ağacının satırları sırasıyla (road.project.query'nin; deep onunki gibi kurar) ve bir çizimi gösteren paftalar (sheet, kitabın sırasıyla). Kenarlar: katman yüzeyi kurar (builds), satır ağaçtaki ebeveyninin üstüne yapılır (basis), çizim kaynaklarından yapılır (source: her kaynağı, main ana kaynağı, kept çizildiğindeki damga, now bugünkü; kaynak yoksa now yok), paftanın sabit görünüşlü haritası çizimin bir nesnesini zemininde gösterir (shows, map haritanın adı; atlas haritası her sayfada başka zemin gösterdiği için dışarıda). \
                  Her çizimin tarifi (recipe): komut, yeniden çizen sürüm, saklanan girdi, yazılan ve bugün duran nesne sayısı, nesnelerin damgası; çizildiği katmanın tanımı (layer: adı, rengi, çizgi türü, kalınlığı, grupları, bütün stili ve adladığı proje çizgi türü; saydamlığı ve karışım kipi, maskesi değil, türü ve yazdırılmıyorsa Yazdır'ı). Güncel olmayan (stale, missing, edited, gone) bir çizimi gösteren pafta stale olur: baskı öncesi denetim onu outdated_drawing ile reddeder. Projenin sistemi (EPSG ve adı), epoku ve kot sistemi; sayılar: çizim, güncel olmayan çizim, pafta, teslim edilemeyen pafta. \
                  Retler: not_a_road_project (yol ve harita projesi değil)."
            .into(),
        aliases: vec!["isgrafigi".into(), "projegrafigi".into(), "lineage".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample { title: "Kaynaktan paftaya zincir".into(), input: json!({}), output: None }],
        ..types::of(crate::ROAD_PROJECT_GRAPH)
    }
}

pub(super) fn road_project_rebuild() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yol çizimlerini yeniden üret".into(),
        summary: "Yol ve harita projesinde yol komutlarının çizimlerini (sıfır hattı dahil) çizildikleri girdiyle yeniden yazar: eski nesneleri silinir, aynı katmana yenileri yazılır, kaydın kaynak damgaları ve nesneleri yenilenir; tek geri alma adımı “Yeniden üret”. drawings verilmezse eskiyen ve nesnesi eksik bütün çizimler; elle değişenler ve kaynağı silinenler left'te nedeniyle kalır. Adıyla verilen elle değişmiş çizim yalnız edited ile yeniden üretilir (değişiklikleri silinir). Çizim komutunun kendi retleri (katman yok ya da kilitli, kaynak çizilmiyor) bütün yazmayı geri alır. İş olarak çalıştırılınca ilerlemesi çizim çizimdir, durdurma çizimler arasında duyulur; durdurulan yeniden üretim hiçbir şey yazmaz (cancelled). regional yalnız değişeni yazar: her çizim önce projenin bir kopyasında yeniden yapılır; nesneleri aynı çıkan çizim yazılmaz (kaydı kaynaklarının bugünkü damgasını alır, nesneleri kimlikleriyle yerinde kalır); değişen çizimde komutun sırasıyla her yeni nesne tıpatıp aynı, alınmamış ilk eski nesnenin yerinde kimliğiyle kalır; yalnız sırada önündeki bir nesne yazılıyorsa ya da daha sonraki bir yerden kalıyorsa ve ikisi öbür sırada başka bir resim çizebiliyorsa yazılır (yalnız tek renk ve saydamlıktaki yazısız çizgi ve çoklu çizgiler her sırada aynı resmi çizer; maskeli yazı, nokta, dolgu sırasını korur); kalan eskiler silinir, kalan yeniler çizimin sırasıyla sona yazılır. Pafta eğrilerinde aynı çıkan eğriler kalır, bir eğri yazılınca ondan sonraki kotlar da yeniden yazılır (maskeleri eğrilerin üstünde kalır). Cevabın her çiziminde kept (yerinde kalan nesne) ve region (silinen ve yazılan nesnelerin kutusu, yazı ekleme noktasıyla: değişen bölge). \
                  Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_drawing, drawing_source_gone, drawing_edited ve çizim komutlarının retleri."
            .into(),
        aliases: vec!["yenidenuret".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Eskiyen bütün çizimler".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Yalnız değişeni yaz".into(),
                input: json!({"regional": true}),
                output: None,
            },
        ],
        ..types::of(crate::ROAD_PROJECT_REBUILD)
    }
}

// Tariften üret (plan/map-cad.md MAP-20, docs/adr/3240).
pub(super) fn road_project_produce() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tariften üret".into(),
        summary: "Bir tarifin (İş grafiği'nin Tarifi kaydet… ile yazdığı road.project.graph cevabı, mutlak .json yolu: path) çizimlerini bu projede çizer; tek geri alma adımı “Tariften üret”. Her çizim tarifteki komutuyla (bu KentOS'un çizdiği sürüm; başkası ret), tarifin sakladığı girdiyle çizilir; girdinin tarifin projesindeki kimlikle andığı kaynak (yüzey, aks, boykesit, koridor…) bu projede adıyla bulunur. Çizimin katmanı: layers'ın tarifin katmanına verdiği bu projenin katmanı; yoksa tarif katmanın tanımını taşıyorsa burada o adlı tek katman (Katmanları çevir gibi büyük küçük harf ayrımsız; iki tane ise sorulur) ya da tarifteki rengi, çizgi türü ve kalınlığıyla eklenen katman (hiçbir çizim ona çizilmezse geri alınır); eski tarifte katmanın kimliği. Eklenen katman tarifteki gruplarına, bütün stiliyle ve proje çizgi türüyle, saydamlığı, karışım kipi, türü ve Yazdır'ıyla eklenir; adıyla bulunan ya da verilen katman kendi görünüşünü korur. Cevabın layers'ı çizimlerin gittiği katmanları ve nasıl bulunduklarını (given, name, id, created) söyler. Projede aynı komutla, aynı ana kaynaktan, aynı katmana çizilmiş çizim varsa çizim left'te exists ile kalır (güncellemesi road.project.rebuild'in). drawings verilirse yalnız o çizimler (tarifteki kimlikleri), hepsi ya da hiçbiri: komutun reddi, tarifin çizimi iletisinde adlanarak bütün yazmayı geri alır; verilmezse bütün çizimler, burada çizilmeyen çizim left'te refused ve komutun sözüyle kalır. Her çizim bu projenin çizimi olarak kaydedilir (kaynak damgaları, nesneleri); İş grafiği'nde ve Proje ağacında görünür. İş olarak ilerleme çizim çizimdir, durdurma çizimler arasında duyulur. \
                  Eklenen katman tarifin değer bileşimlerini, kayıt kurallarını, dizinlerini ve onu düzenleyen formların taslağını da alır (form kimliği burada doluysa -2, -3 …; yayımlamak bu projenindir). addFields ile adıyla bulunan ya da verilen katman tarifin onda olmayan alanlarını kendi alanlarının sonuna alır (listeleri eklenen katmanınki gibi); kendi alanları ve öbür tanımları değişmez; cevapta fieldsAdded, eklenen katmanda formsAdded. \
                  Uyarılar: recipe_other_system (tarif başka sistemdeki projede kaydedilmiş; girdiler aynen alınır), recipe_layer_created (tarifin katmanı tanımıyla eklendi), recipe_layer_fields_added (bulunan katmana tarifin eksik alanları eklendi) ve çizim komutlarının uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, invalid_file_path, file_not_found, invalid_project_recipe, unknown_drawing, unknown_recipe_layer, ambiguous_recipe_layer, layers'ta verilen katmanın layer_not_found, not_a_layer, service_layer, layer_locked'u, çizimin yazdığı nesneyi katmanının türü tutmuyorsa layer_geometry_mismatch (plan da) ve çizim komutlarının retleri."
            .into(),
        aliases: vec!["tariftenuret".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kayıtlı tarifin bütün çizimleri".into(),
            input: json!({ "path": "/proje/tarifler/sifir-hatlari.json" }),
            output: None,
        }],
        ..types::of(crate::ROAD_PROJECT_PRODUCE)
    }
}

pub(super) fn road_project_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kendiliğinden yeniden üret".into(),
        summary: "autoRebuild açıkken bir yazma, eskittiği yol çizimlerini kendi adımında yeniden üretir (uyarı drawings_rebuilt); elle değişenler (drawing_edited) ve üretilemeyenler (drawing_not_rebuilt) kalır ve söylenir. regional: yeniden üretim, elle de kendiliğinden de, yalnız değişeni yazar (true, projenin ilk seçimi) ya da her çizimi bütün çizer (false). Tek geri alma adımı “Kendiliğinden yeniden üret”, “Yalnız değişeni yaz” ya da ikisi birden “Yeniden üretim”. \
                  Retler: invalid_revision, revision_conflict, not_a_road_project, nothing_to_set."
            .into(),
        aliases: vec!["otouret".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Aç".into(),
            input: json!({ "autoRebuild": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_PROJECT_EDIT)
    }
}
