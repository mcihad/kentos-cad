//! The catalog's descriptors of the drawing's style resources: line types, hatch patterns, the library, styles,
//! standards and plot styles.

use super::*;
use serde_json::json;

// Çizgi tipleri (docs/adr/0313 §2), held together by fixtures/commands/v1/cad.linetypes.edit.json.
pub(super) fn cad_line_types_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Çizgi tipleri".into(),
        summary: "Projenin desenli çizgi tiplerini değiştirir: load bir LIN dosyasının metnindeki (lin; source dosyanın adı, her tipin kaynağı) tipleri alır, names verilmişse yalnız onları; \
                  projede aynı adlı tip (harf büyüklüğüne bakılmaz) kalır ve skipped'da söylenir, replace ile değişir; dosyanın okunmayan satırları problems'ta satırlarıyla söylenir. add tek bir tipi (lineType: ad, öğeler, birim paper ya da drawing) ekler, replace ile aynı adlıyı değiştirir. \
                  remove adı verilen tipi siler; bir katman, katman durumu ya da nesne onu kullanıyorsa line_type_in_use. scale projenin çizgi tipi ölçeğini (LTSCALE, 0'dan büyük, en çok 1000; 1 ölçeksiz) verir. export tipleri (names verilmişse onları) LIN metni olarak lin'de verir, çizimi değiştirmez. \
                  Tablo proje ayarıdır: değiştirmek çizimi kirli yapar, geri alma adımı değildir. Katmana desen cad.layers.set'in stiliyle (linePattern), nesneye cad.entities.set'in linePattern'iyle verilir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["linetype".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bir LIN dosyasının tiplerini al".into(),
                input: json!({ "operation": "load", "lin": "*GAZ,Gaz hattı ---- GAZ ----\nA,.5,-.2,[\"GAZ\",STANDARD,S=.1,X=-.1,Y=-.05],-.25\n", "source": "kentos.lin" }),
                output: None,
            },
            CommandExample {
                title: "Çizgi tipi ölçeğini 2 yap".into(),
                input: json!({ "operation": "scale", "scale": 2.0 }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LINE_TYPES_EDIT)
    }
}

// Tarama desenleri (docs/adr/0331 §1), held together by fixtures/commands/v1/cad.hatchpatterns.edit.json.
pub(super) fn cad_hatch_patterns_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tarama desenleri".into(),
        summary: "Projenin kendi tarama desenlerini değiştirir: load bir PAT dosyasının metnindeki (pat; source dosyanın adı, her desenin kaynağı; unit sayıların birimi: mm ya da inch kâğıtta, drawing çizimde, yoksa mm) desenleri alır, names verilmişse yalnız onları; \
                  projede aynı adlı desen (harf büyüklüğüne bakılmaz) kalır ve skipped'da söylenir, replace ile değişir; dosyanın okunmayan satırları problems'ta satırlarıyla söylenir ve o desen alınmaz. add tek bir deseni (pattern: ad, açıklama, birim, aileler: açı, başlangıç, öteleme, kesikler) ekler, replace ile aynı adlıyı değiştirir. \
                  remove adı verilen deseni siler; tarama kendi tanımını taşıdığı için hiçbir tarama değişmez. export desenleri (names verilmişse onları) PAT metni olarak pat'ta verir, çizimi değiştirmez. \
                  fromObjects (Seçimden desen oluştur) çizimde bir karoya çizilen nesnelerden (uids: doğru çizgi, yaysız çoklu çizgi ve alan, nokta; yay, daire, yazı ve blok tile_not_linework) name adlı deseni yapar: \
                  karonun kutusu tile ({min, max}), yoksa nesnelerin arasındaki eksenlere paralel kapalı dikdörtgen (desene girmez), yoksa nesnelerin kutusudur (düz kutu invalid_tile); \
                  her doğru parçası kutuyu kenar kenara tekrarlayan bir aile, her nokta kutuda bir nokta olur; parçanın yönü kutunun kendini tekrarladığı bir yön değilse tile_not_repeating, kutuda bir şey yoksa tile_empty; \
                  kutunun dışı kesilir ve tile_outside ile söylenir; unit drawing (varsayılan, çizimin uzunlukları), mm ya da inch (kâğıtta, çizim ölçeğiyle okunur); aynı adlı desen replace ile değişir. \
                  Karolu desen (pattern.tile, ailesiz): kind svg (kitaplığın SVG çizimi taramanın renginde, spacing [x, y] aralıkla, stagger ile her ikinci sıra yarım kaydırılmış) ya da raster (PNG ya da JPEG görüntü kenar kenara), asset kitaplıktaki kimliği, size desenin biriminde eni; \
                  çizim türüne uymazsa tile_asset_kind, projenin ve KentOS'un kitaplığında yoksa tile_asset_not_found uyarısıyla kimliğiyle yazılır; PAT'a yazılmaz, DXF'e SVG karolar blok yerleştirmesi olarak gider. \
                  Desenin category'si / ile ayrılan bir yoldur (Arazi/Sulak alan; parçalar boş olmaz, başında ve sonunda boşluk olmaz); Tarama'nın Desen menüsü projenin desenlerini kategorilerine göre gruplar. \
                  Projenin desenleri kitaplığınkilerden önce aranır: cad.entities.hatch'in pattern.name'i ve Tarama'nın Desen menüsü. Tablo proje ayarıdır: değiştirmek çizimi kirli yapar, geri alma adımı değildir. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["hatchpattern".into(), "pat".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bir PAT dosyasının desenlerini al".into(),
                input: json!({ "operation": "load", "pat": "*TUGLA, Tuğla\n0, 0,0, 0,6.35\n90, 0,0, 6.35,6.35, 6.35,-6.35\n", "source": "ofis.pat", "unit": "mm" }),
                output: None,
            },
            CommandExample {
                title: "Projenin desenlerini PAT olarak ver".into(),
                input: json!({ "operation": "export" }),
                output: None,
            },
            CommandExample {
                title: "Çizilen karodan desen yap (Seçimden desen oluştur)".into(),
                input: json!({ "operation": "fromObjects", "name": "KARO",
                               "uids": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e41", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e42"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_HATCH_PATTERNS_EDIT)
    }
}

// Projenin stil kitaplığı (docs/adr/0314 §3), held together by fixtures/commands/v1/cad.library.edit.json.
pub(super) fn cad_library_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Stil kitaplığı".into(),
        summary: "Projenin stil kitaplığını değiştirir (semboller, çizimler ve resimler, nesne şablonları; sistemin ve kullanıcının kitaplıkları ev sahibinindir): create bir öğe ekler (item: id, kind, name, path ve türünün alanları; .kstil dosyasının kurallarıyla, çizimler temizlenir), \
                  update id'nin alanlarını patch'le değiştirir (null kaldırır), duplicate kopyasını newId (yoksa yeni), name ve path ile ekler, rename adını, move kategorisini değiştirir, remove bir nesne, katman, şablon ya da sembol kullanmıyorsa siler (library_item_in_use). \
                  import bir .kstil dosyasının metnini (kstil) alır: kitaplıkta olan kimlik kalır (conflict: skip) ya da değişir (replace); export öğeleri (ids, yoksa hepsi) çizdikleriyle .kstil metni olarak kstil'de verir, çizimi değiştirmez. \
                  Kitaplık geri alma adımı değildir, çizimi kirli yapar. assign sembolü nesnelere (uids; cad.entities.set'in “Sembol ata” adımı) ya da bir katmana (layer; tek sembollü işleyicinin sembolün türündeki yuvası, cad.layers.renderer'ın “Katman stili” adımı) verir. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["stylelibrary".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Projenin bir sembolünü kopyala".into(),
                input: json!({ "operation": "duplicate", "id": "p-agac", "newId": "p-agac-2", "name": "Ağaç (büyük)" }),
                output: None,
            },
            CommandExample {
                title: "Sembolü seçili nesnelere ver".into(),
                input: json!({ "operation": "assign", "id": "p-agac", "uids": ["01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f"] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_LIBRARY_EDIT)
    }
}

// Stil değişikliğinin etkisi (docs/adr/0314 §4), held together by fixtures/commands/v1/cad.styles.impact.json.
pub(super) fn cad_styles_impact() -> CommandDescriptor {
    CommandDescriptor {
        title: "Stil değişikliğinin etkisi".into(),
        summary: "Bir katmanın görünüşü, bir yazı ya da ölçü stili ya da bir çizgi tipi değişince neye ulaşacağını söyler (target: layer, textStyle, dimensionStyle, lineType; id katmanın ya da stilin kimliği, çizgi tipinin adı): \
                  değişikliği alan nesneler (follow, ilk 1000'inin kimlikleri uids'te), kendi değerini koruyanlar özelliklerine göre (own: color, lineType, lineWeight, transparency; yazıda font, bold, italic, oblique, widthFactor, height; ölçüde görünüşün alanları), \
                  kilitli katmanda kalanlar (stil değişince olduğu gibi kalır; katmanın görünüşü onlara da yansır), deseni kullanan katmanlar, onu izleyen blok parçaları ve onları gösteren yerleştirmeler (iç içe olanlar da), \
                  kendi görünüşünü saklayan katman durumları, onu geçersiz kılan pafta haritaları ve dış başvurular (KentOS dış başvuru taşımaz: hep 0); notes Türkçe özettir. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["styleimpact".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Duvar katmanının rengi değişirse neye ulaşır".into(),
            input: json!({ "target": "layer", "id": "duvar" }),
            output: None,
        }],
        ..types::of(crate::CAD_STYLES_IMPACT)
    }
}

pub(super) fn cad_standards_resolve() -> CommandDescriptor {
    CommandDescriptor {
        title: "Proje standartlarını birleştir".into(),
        summary: "Projeye bağlı standartları değiştirmeden birleşik bir standart hazırlar. Genel kurallar ilk kaynaktan, katman ve stil tanımları ile sürüm 2 çizgi tipi, tarama ve yayımlanmış blok referanslarının her adı ilk bulunduğu kaynaktan alınır. Tanımların kaynağı, kaynak sırası ve belge revizyonu sonuçla döner. Bu sorgu çizime hiçbir şey uygulamaz; sonucu cad.standards.check veya cad.standards.apply ile ayrı kullanın. Geçersiz veya eksik standart reddedilir.".into(),
        aliases: vec![], effect: CommandEffect::Query, headless: true,
        requires: vec![CommandRequirement::Document], permissions: vec![], undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None, examples: vec![CommandExample { title: "Bağlı standartları birleştir".into(), input: json!({}), output: None }],
        ..types::of(crate::CAD_STANDARDS_RESOLVE)
    }
}

// Ofis araç paletleri (docs/adr/1014), held together by fixtures/commands/v1/cad.standards.palettes.json.
pub(super) fn cad_standards_palettes() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ofis araç paletleri".into(),
        summary: "Projeye bağlı standartların yayımladığı araç paletlerini okur (sürüm 2 paketin resources.toolPalettes'i). Palet çizime kurulmaz, paketinden okunur; aynı palet kimliği bir kez, ilk standardınkidir. \
                  Her araç bir katalog komutu, sürümü ve tam girdisidir: cevap aracın kişisel favori anahtarını (standart:<paket>:<palet>:<araç>), tarifin özetini (komut, sürüm ve girdinin kanonik JSON'unun SHA-256'sı; özet değişince favori başka araca kaymaz) ve komutun bu çizimde girdiyi kabul edip etmediğini (ready; komutun kendi validate'i, çizimin kopyasında, hiçbir şey yazmadan) verir; etmiyorsa nedenini komutun koduyla ve sözüyle (problem). \
                  Bağlı standart yoksa paletler boştur. Ret: invalid_standard."
            .into(),
        aliases: vec!["paletler".into(), "toolpalettes".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample { title: "Ofisin araç paletleri".into(), input: json!({}), output: None }],
        ..types::of(crate::CAD_STANDARDS_PALETTES)
    }
}

// Standart kaynaklarını kur (docs/adr/1002), held together by fixtures/commands/v1/cad.standards.install.json.
pub(super) fn cad_standards_install() -> CommandDescriptor {
    CommandDescriptor {
        title: "Standart kaynaklarını kur".into(),
        summary: "Projeye bağlı ofis standartlarının adlandırılmış kaynaklarını (çizgi tipi, tarama deseni, yazı, ölçü ve kılavuz stili; cad.standards.resolve'un ilk kaynak önceliğiyle) çizime kurar; tek geri alma adımı, adı “Standart kaynaklarını kur”. \
                  Her kaynak çizimdeki aynı adlıyla karşılaştırılır: missing (yok), same (görünüşü aynı), differs (farklı; farklı alanlar fields'ta). Varsayılan: eksik olan eklenir, farklı olan çizimdeki olarak kalır; aynı adlı farklı kaynak seçim olmadan asla ezilmez. \
                  choices: kind, name ve action — add (eksikse), replace (farklıysa yerinde; çizimdeki ad ve yerel kimlik korunur, onu kullananlar izler), keepLocal, renameIncoming (farklıysa standarttakini newName ile ekler). Hiçbir kaynak silinmez. Plan aynı cevabı çizimi değiştirmeden verir. \
                  libraries: projenin ya da ofisin .kblok blok kitaplıklarının mutlak yolları; verilen sırayla KentOS'un kitaplıklarından önce aranır, çizime yazılmaz. \
                  Retler: invalid_file_path, file_not_found, block_library_unreadable (kitaplık yolu), no_standard, invalid_standard, standard_resource_not_found, invalid_install_choice, duplicate_name, invalid_revision, revision_conflict, block_refused."
            .into(),
        aliases: vec!["standartkur".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Eksikleri ekle, farklı GAZ çizgi tipini yeni adla al".into(),
            input: json!({ "choices": [{ "kind": "lineType", "name": "GAZ", "action": "renameIncoming", "newName": "GAZ-OFIS" }] }),
            output: None,
        }],
        ..types::of(crate::CAD_STANDARDS_INSTALL)
    }
}

// Standart bulgusunu gerekçeyle kabul et (docs/adr/1129), held together by
// fixtures/commands/v1/cad.standards.exceptions.json.
pub(super) fn cad_standards_exceptions() -> CommandDescriptor {
    CommandDescriptor {
        title: "Standart bulgusunu kabul et".into(),
        summary: "cad.standards.check'in bulgularını gerekçesiyle kabul eder (operation accept) ya da kabulü geri alır (withdraw). Bulgu bugünkü denetimdeki türü, konusu ve katmanıyla anılır; standart denetimdeki gibi verilir (name ya da standard, resources) ve origin bağlı paketin kimliği ve revizyonudur (yoksa standardın adı). \
                  Kabul standardın kaynağını, revizyonunu ve bulgunun o anki beklenen ve bulunan değerini saklar; revizyon ya da çizimdeki değer değişince denetim bulguyu lapsed (yeniden değerlendirilecek) verir, kabul edilenleri accepted olarak listede tutar ve ayrı sayar. \
                  Gerekçe zorunludur (en çok 500 karakter); by ve at (kim, ne zaman) verilirse kaydedilir. Kabuller proje ayarıdır (standardExceptions): çizimi kirli yapar, geri alma adımı değildir. Eski projeyi açmak standardı uygulamaz. \
                  Retler: invalid_input, reason_required, standard_not_found, no_standard, invalid_standard, invalid_revision, revision_conflict, finding_not_found."
            .into(),
        aliases: vec!["standartistisna".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "A-DUVAR'ın rengini müşteri isteğiyle kabul et".into(),
            input: json!({ "operation": "accept", "name": "mimari-ofis",
                "findings": [{ "kind": "layerColor", "subject": "A-DUVAR", "layer": "duvar" }],
                "reason": "Müşteri duvarların kırmızı basılmasını istedi" }),
            output: None,
        }],
        ..types::of(crate::CAD_STANDARDS_EXCEPTIONS)
    }
}

pub(super) fn cad_standards_conflicts() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bağlı standartlardaki farklı tanımları göster".into(),
        summary: "Projeye bağlı standartlarda genel kuralları ve aynı adlı katman, yazı ve ölçü stili ile sürüm 2 çizgi tipi, tarama ve yayımlanmış blok referanslarını ilk tanımla karşılaştırır. Farklı alanları ve iki kaynağın kimliğini gösterir. Standartları birleştirmez ve çizimi değiştirmez. Okunamayan bağlı belge varsa raporu reddeder.".into(),
        aliases: vec![], effect: CommandEffect::Query, headless: true,
        requires: vec![CommandRequirement::Document], permissions: vec![], undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None, examples: vec![CommandExample { title: "Bağlı standartları karşılaştır".into(), input: json!({}), output: None }],
        ..types::of(crate::CAD_STANDARDS_CONFLICTS)
    }
}

// Standardı denetle (docs/adr/0312 §2), held together by fixtures/commands/v1/cad.standards.check.json.
pub(super) fn cad_standards_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Standardı denetle".into(),
        summary: "Çizimin bir çizim standardından neyi bozduğunu söyler: standart adıyla (name: mimari-ofis gibi yerleşik bir standart) ya da kendisiyle (standard: katmanları adları, renkleri, çizgi tipleri, kalınlıkları, Yazdır'ları ve topladıkları ad örüntüleriyle; \
                  öbür katmanların ad örüntüleri, yazı tipleri, yazı ve ölçü stilleri, çizgi tipleri, nesnelerin katmana göreliği) verilir. Bulgular sırasıyla: standardın katmanları (eksik; rengi, çizgi tipi, kalınlığı, Yazdır'ı farklı), \
                  çizimin öbür katmanları (bir standart katmana ait ad, ad örüntülerine uymayan ad, izinsiz çizgi tipi), projenin yazı tipi, stillerin yazı tipleri, eksik ve standartta olmayan stiller, izinsiz kendi çizgi tipli ve kendi görünüşlü nesnelerin sayıları. \
                  resources verilirse çizgi tipi ve tarama deseninin eksik/farklı tanımları ile yayımlanmış blok referansının eksik veya farklı kimlik/sürümü de raporlanır; bunlar otomatik düzeltilmez. Her bulgu türü, konusu, katmanı, beklenen ve bulunan değeri, Türkçe iletisi ve cad.standards.apply'ın düzeltip düzeltmediğiyle gelir. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["checkstandards".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Çizimi mimari ofis standardıyla denetle".into(),
            input: json!({ "name": "mimari-ofis" }),
            output: None,
        }],
        ..types::of(crate::CAD_STANDARDS_CHECK)
    }
}

// Standardı uygula (docs/adr/0312 §3), held together by fixtures/commands/v1/cad.standards.apply.json.
pub(super) fn cad_standards_apply() -> CommandDescriptor {
    CommandDescriptor {
        title: "Standardı uygula".into(),
        summary: "Çizimi bir çizim standardına getirir; cad.standards.check'in düzeltilebilir bulgularının ayrı, planlı düzeltmesidir. Standart denetimdeki gibi verilir. \
                  rename (varsayılan açık): standart katmanlara ait eski katmanlar (standart katmanın from örüntüsü) Katmanları çevir'in yazmasıyla birleşir; layers: eksik standart katmanlar standardın sırasıyla parent grubunun sonuna (verilmezse en üste) eklenir; \
                  restyle: var olan standart katmanlar standardın rengini, çizgi tipini, kalınlığını ve Yazdır'ını alır (birleşmede açılan katman her zaman alır). Katmanlar tek geri alma adımıdır (“Standardı uygula”). \
                  styles: projenin yazı tipi, stillerin yazı tipleri ve eksik yazı ve ölçü stilleri proje ayarı olarak yazılır (geri alma adımı değil; yeni stiller UUIDv7 kimlik alır, cevap onları adlarıyla söyler). Nesnelerin kendi görünüşüne dokunulmaz. \
                  plan önizlemedir. Kilitli bir eski katman hiçbir şeyi yazdırmaz (layer_locked). expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["standards".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Mimari ofis standardını uygula".into(),
                input: json!({ "name": "mimari-ofis" }),
                output: None,
            },
            CommandExample {
                title: "Yalnız eksik katmanları ekle".into(),
                input: json!({ "name": "mimari-ofis", "restyle": false, "rename": false, "styles": false }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_STANDARDS_APPLY)
    }
}

// Yazı ve ölçü stilleri (docs/adr/0248 §4), held together by fixtures/commands/v1/cad.styles.edit.json.
pub(super) fn cad_styles_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yazı ve ölçü stilleri".into(),
        summary: "Projenin adlı yazı (kind text) ya da ölçü (kind dimension) stillerinden birini değiştirir (operation): create yeni stili tablonun sonuna ekler (kimliği boşsa yeni bir UUIDv7 verilir), \
                  update stilin değerlerini değiştirir: o stildeki yazılar (ölçüler) eski değeri hâlâ taşıyan alanlarında yenisini alır, elle değiştirilenler kalır; rename stilin adını değiştirir, nesneler değişmez; \
                  remove stili siler, nesneleri görünüşlerini korur ve bağlarını yitirir; export türün stillerini (styles verilmişse onları) kentos.annotation-styles dosyasının metni olarak library'de verir, yazmaz; \
                  import library'deki dosyanın stillerini adlarıyla alır: yeni ad eklenir, tablodaki ad olduğu gibi kalır (skipped) ya da replace ile yerinde güncellenir ve nesneleri izler. Adlar büyük küçük harf ayırmadan bir kez kullanılır, Standart başka stile verilmez. \
                  Tablo proje ayarıdır: değiştirmek çizimi kirli yapar, geri alma adımı değildir; izleyen nesneler tek geri alma adımında (“Yazı stili”, “Ölçü stili”) yazılır, kilitli katmandakiler değişmez ve locked'da sayılır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur. \
                  Duvar stilinin (kind wall) materialId'li bileşeni projenin malzemesinin metnini, taramasını ve kalemini alır; projede olmayan malzemeye bağlı bileşen create, update ve import'ta material_not_found ile reddedilir. \
                  Tablo stili (kind table) başlık, sütun başı ve veri hücre stilleriyle tablosunu kendi değeri olmayan yerde çizdirir: update ve rename tablo yazmaz; remove stilin tablolarının bağını tek adımda (“Tablo stili”) kaldırır. \
                  Yazı stili yeniden adlandırılınca tablo stillerinin hücre stilleri onu yeni adıyla anar."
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
                title: "Ada no yazı stili: Arimo, kalın, 3,5 mm".into(),
                input: json!({
                    "kind": "text",
                    "operation": "create",
                    "text": { "id": "", "name": "Ada no", "font": "arimo", "bold": true, "height": 3.5 }
                }),
                output: None,
            },
            CommandExample {
                title: "CETVEL tablo stili: veri hücreleri sağa, 2,5 mm, sütun başı 0,5 mm kenarla".into(),
                input: json!({
                    "kind": "table",
                    "operation": "create",
                    "table": { "id": "", "name": "CETVEL", "header": { "align": "center", "borderWeight": 0.5 },
                               "data": { "align": "right", "height": 2.5, "horizontalMargin": 1.5 } }
                }),
                output: None,
            },
            CommandExample {
                title: "Yazı stillerini dosyaya ver".into(),
                input: json!({ "kind": "text", "operation": "export" }),
                output: None,
            },
            CommandExample {
                title: "Mimari ölçü stilini sil".into(),
                input: json!({ "kind": "dimension", "operation": "remove", "style": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0201" }),
                output: Some(json!({ "style": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0201", "changed": true, "followed": 12, "locked": 0, "revision": "21" })),
            },
        ],
        ..types::of(crate::CAD_STYLES_EDIT)
    }
}

// Plot style tables (.ctb, .stb) (docs/adr/1130), held together by fixtures/commands/v1/cad.plotstyles.import.json.
pub(super) fn cad_plotstyles_import() -> CommandDescriptor {
    CommandDescriptor {
        title: "Baskı stili tablosu içe aktar".into(),
        summary: "İkili baskı stili tablosunu (.ctb renge bağlı, ACI 1–255 için 255 kalem; .stb adlı stiller) pafta kitabına bir baskı profili olarak alır. Dosya yalnız okunur: 60 baytlık üst bilgi (PIAFILEVERSION_2.0,CTBVER1|STBVER1,compress, pmzlibcodec, üç küçük-sonlu u32) ve zlib ile sıkıştırılmış ad=değer metni. Her alan açıkça eşlenir: renk (-1 nesnenin; 0xC2/0xC3 türlü RGB #rrggbb), gri tonlama, tarama (yalnız titreşim açıkken), kalınlık (kalınlık tablosunun mm değeri µm'ye; 0 nesnenin), uç/birleşim (elmas yok), çizgi tipi (0 sürekli, 31 nesnenin; 1–30 eşlenmez). KentOS'un başka bastığı her şey losses'ta türü, ağırlığı (lost, approximate, note), stilleri ve dosyadaki değerleriyle söylenir; sessiz kırpma yoktur. Profil dosyanın biçimini, SHA-256'sını ve adını taşır. assignments kalemleri ya da stilleri model katmanlarına ({type:modelLayer,id}) veya kâğıt öğelerine açıkça verir (katmanın RGB'sinden kalem tahmin edilmez); sheets profili paftalara uygular, yayın onunla basar. Kitabın tek değişikliğidir; inverse geri alır. Plan yazmaz. Aynı ad ya da aynı dosya ikinci kez duplicate_plot_profile; .ctb/.stb olmayan dosya unsupported_plot_style_file; bozuk üst bilgi, metin ya da alan bad_plot_style_file."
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
            title: "Siyah-beyaz CTB'yi al, 1. kalemi Duvar katmanına ver ve A-101 paftasına uygula".into(),
            input: json!({
                "path": "siyah.ctb",
                "assignments": [{ "target": { "type": "modelLayer", "id": "duvar" }, "key": { "type": "aci", "index": 1 } }],
                "sheets": ["a-101"]
            }),
            output: None,
        }],
        ..types::of(crate::CAD_PLOTSTYLES_IMPORT)
    }
}
