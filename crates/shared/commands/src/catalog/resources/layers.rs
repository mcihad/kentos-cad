//! The catalog's descriptors of layers: their fields, states and tree.

use super::*;
use serde_json::json;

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
                  active (layer: nesne alan, dondurulmamış bir katman; grup olmaz), isolate (layers: bu düğümler, üstlerindeki gruplar ve altlarındakiler görünür, gerisi gizlenir; gizlediklerini çizim oturum boyunca hatırlar), \
                  unisolate (isolate'in gizledikleri, hâlâ gizliyse yeniden görünür), showAll (hepsi görünür; dondurulmuş düğüm dondurulmuş kalır), plot (layer, value: yazdırılır mı), frozen (layer, value: dondurulmuş düğüm çizilmez, seçilmez, kenetlenmez, kapsama sayılmaz; etkin katman dondurulamaz) thawAll (hepsi çözülür) ve previous (katmanların renk, çizgi tipi, kalınlık ve durumlarındaki son değişiklik geri gelir, arada çizilenler kalır; yinelenince bir öncekine gider; ad, eklenen, taşınan ve silinen katman yerinde kalır). \
                  Her değişiklik bir geri alma adımıdır; etkin katman dosyada saklanır ama düzenleme sayılmaz; yalnız isolate'in hatırladıkları oturumundur. Değişmeyen hiçbir şey yazmaz (changed false). \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Duvar katmanını kilitle".into(),
                input: json!({ "operation": "locked", "layer": "duvar", "value": true }),
                output: Some(json!({ "changed": true, "active": "kapi", "revision": "14" })),
            },
            CommandExample {
                title: "Yalnız Mimari grubu görünsün".into(),
                input: json!({ "operation": "isolate", "layers": ["mimari"] }),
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
                  update durumu (state) şimdiki ağaçtan yeniden kaydeder; rename durumu yeniden adlandırır; remove siler; apply durumu uygular: adını verdiği ve ağaçta hâlâ olan düğümlerin görünürlüğü, saklandıysa kilidi, dondurması, yazdırması ve katmanların stilleri \
                  tek geri alma adımında (“Katman durumu: <ad>”) yazılır; ağaçta olmayan düğümler missing'de sayılır. \
                  export durumları (states, verilmezse hepsi) düğümlerinin yollarıyla bir dosya olarak verir (file; kentos.layer-states sürüm 1), çizimi değiştirmez; import dosyanın (file) durumlarını ekler: düğüm kimliğiyle, yoksa yoluyla (adlar büyük küçük harf ve Türkçe harfler katlanarak) bulunur; \
                  projede adı olan durum atlanır ya da replace ile üzerine yazılır (kimliği kalır), yenisi ilk boş durum-n kimliğini alır. Durumlar proje ayarıdır: kaydetmek, güncellemek, adlandırmak, silmek ve içe aktarmak çizimi kirli yapar, geri alma adımı değildir. \
                  Adlar baştaki ve sondaki boşluklar sayılmadan bir kez kullanılır. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
