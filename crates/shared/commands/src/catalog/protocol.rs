//! The catalog's descriptors of the change set (docs/adr/0253 §8) and of the commands the drawing tools run with
//! what the user gave them: shapes, constructions, the tools' own edits. In the catalog's order.

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        cad_changeset_apply(),
        cad_donut_create(),
        cad_rectangle_create(),
        cad_polygon_regular(),
        cad_sector_create(),
        cad_revcloud_create(),
        cad_entities_adjoin(),
        cad_parcels_create(),
        cad_shapes_edit(),
        cad_survey_points(),
        cad_survey_adjust(),
        cad_images_clip(),
        cad_time_version(),
        cad_roads_edit(),
        cad_objects_derive(),
        cad_annotations_write(),
        cad_areas_edit(),
        cad_constructions_create(),
        cad_entities_vertex(),
        cad_entities_pick(),
        cad_crs_transform(),
        cad_entities_relate(),
        cad_entities_isolate(),
        cad_entities_select(),
        cad_snap_find(),
        cad_points_construct(),
        cad_curves_construct(),
    ]
}

fn cad_changeset_apply() -> CommandDescriptor {
    CommandDescriptor {
        title: "Değişiklik kümesi".into(),
        summary: "Birden çok komutu tek iş olarak yazar: steps sırayla, aynı adımın içinde çalışır; biri reddederse hepsi geri alınır, proje ayarları, stil kitaplığı ve pafta kitabı da. \
                  Sonraki adım önceki bir adımın çıktısını tam değer olan bir metinle adlar: \"$ad\" o adımın uid'i, \"$ad[2]\" created[2]'si, \"$ad.layer\" layer'ı (ad, adımın as'i). \
                  Bağlı yazılar, taramalar ve ölçüler son adımdan sonra bir kez izler, çizimin bütünlüğü o zaman denetlenir. Nesneler, katmanlar, bloklar ve pafta kitabı label adlı tek geri alma adımıdır; ayarlar ve stil kitaplığı ayrı politikalarını korur, özet hangisinin değiştiğini söyler. \
                  İsteğe bağlı modelScope={sheet,item}, paftaya ait sabit ve yerleştirilmiş model görünümünü açıkça doğrular; model koordinatları yine metredir. Bu kapsamda pafta, görünüm, proje ayarı ve history komutları reddedilir. İç içe küme ve dosyaya yazan komut girmez. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec!["degisiklik kumesi".into(), "changeset".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Yeni katmana iki köşeli bir alan ve onu öteleyen bir kopya".into(),
            input: json!({
                "label": "Parsel ve çekme hattı",
                "steps": [
                    { "command": "cad.layers.edit", "as": "katman",
                      "input": { "operation": "add", "name": "Çekme hattı" } },
                    { "command": "cad.polygon.create", "as": "parsel",
                      "input": { "layerId": "0", "pts": [ { "x": 0.0, "y": 0.0 }, { "x": 20.0, "y": 0.0 }, { "x": 20.0, "y": 30.0 }, { "x": 0.0, "y": 30.0 } ] } },
                    { "command": "cad.entities.offset",
                      "input": { "uids": ["$parsel"], "by": { "kind": "distance", "distance": 5.0, "side": { "x": 10.0, "y": 15.0 } }, "layerId": "$katman.layer" } }
                ]
            }),
            output: None,
        }],
        ..types::of(crate::CAD_CHANGESET_APPLY)
    }
}

fn cad_donut_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Halka oluştur".into(),
        summary: "Merkez (center), iç ve dış çap (inner, outer; metre) ile verilen katmana tek dolu halka taraması ekler. İç çap sıfırsa disk olur. Dış çap iç çaptan büyük olmalı. Sınırlar iki yarım daire yayıyla kesin olarak saklanır; Python, MCP ve Halka aracı aynı hesabı kullanır. Tek geri alma adımı.".into(),
        aliases: vec!["halka".into(), "donut".into()], effect: CommandEffect::Document,
        headless: true, requires: vec![CommandRequirement::Document],
        permissions: vec![], undo: CommandUndo::Step, cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {title: "İç çapı 1 m, dış çapı 2 m halka".into(),
            input: json!({"layerId":"0", "center":{"x":0.0,"y":0.0}, "inner":1.0,"outer":2.0}), output:None}],
        ..types::of(crate::CAD_DONUT_CREATE)
    }
}

fn cad_rectangle_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dikdörtgen oluştur".into(),
        summary: "Verilen katmana bir dikdörtgen alan ekler; köşeleri komut hesaplar. Çerçeve iki köşe (corners), köşe ile boy ve en (size), köşe ile alan ve bir kenar (area) ya da kenar ve en (edge); rotation kenarların doğrultusu (radyan), corners keskin, yuvarlak (fillet, yarıçap) ya da pah (chamfer, uzaklık). \
                  Halka paylaşılan çekirdekle hesaplanır ve cad.polygon.create gibi yazılır: tek geri alma adımı, kilitli katmana yazılmaz, gizli katmana uyarıyla. \
                  Dikdörtgen ve Döndürülmüş dikdörtgen araçları, Python ve ajan aynı girdiye aynı dikdörtgeni alır."
            .into(),
        aliases: vec!["dikdortgen".into(), "rectang".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "20 × 12.5 m'lik, köşeleri 1 m yuvarlak bir oda".into(),
            input: json!({ "layerId": "yapi",
                           "frame": { "kind": "size", "corner": { "x": 423500.0, "y": 4512300.0 },
                                      "length": 20.0, "width": 12.5, "toward": { "x": 423510.0, "y": 4512305.0 } },
                           "corners": { "kind": "fillet", "radius": 1.0 } }),
            output: None,
        }],
        ..types::of(crate::CAD_RECTANGLE_CREATE)
    }
}

fn cad_polygon_regular() -> CommandDescriptor {
    CommandDescriptor {
        title: "Düzgün çokgen oluştur".into(),
        summary: "Verilen katmana kenar sayısıyla bir düzgün çokgen alan ekler; köşeleri komut hesaplar. Çerçeve merkez ve ilk köşe (inscribed), merkez ve ilk kenarın ortası (circumscribed) ya da bir kenar (edge, çokgen solunda). \
                  Halka paylaşılan çekirdekle hesaplanır ve cad.polygon.create gibi yazılır; Düzgün çokgen aracı, Python ve ajan aynı girdiye aynı çokgeni alır."
            .into(),
        aliases: vec!["cokgen".into(), "polygon".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Merkezi ve ilk köşesiyle altıgen".into(),
            input: json!({ "layerId": "yapi", "sides": 6,
                           "frame": { "kind": "inscribed", "center": { "x": 423500.0, "y": 4512300.0 },
                                      "corner": { "x": 423505.0, "y": 4512300.0 } } }),
            output: None,
        }],
        ..types::of(crate::CAD_POLYGON_REGULAR)
    }
}

fn cad_sector_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Daire dilimi oluştur".into(),
        summary: "Verilen katmana kapalı bir daire dilimi alan ekler: merkez (c), yarıçap (r) ve yayın doğudan saat yönünün \
                  tersine a0'dan a1'e süpürüldüğü açılar (radyan). Halkayı komut hesaplar: merkez, yayın başı ve sonu, ortadaki \
                  kenar kesin yay; alan cad.polygon.create gibi yazılır. Süpürmesi sıfır ya da tam tur olan dilim degenerate_shape, \
                  sıfırdan büyük olmayan yarıçap invalid_distance ile reddedilir. Daire dilimi aracı, Python ve ajan aynı girdiye \
                  aynı dilimi alır; tek geri alma adımı."
            .into(),
        aliases: vec!["dilim".into(), "sector".into(), "pie".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Yarıçapı 10 m, doğudan kuzeye çeyrek dilim".into(),
            input: json!({ "layerId": "yapi", "c": { "x": 423500.0, "y": 4512300.0 }, "r": 10.0,
                           "a0": 0.0, "a1": std::f64::consts::FRAC_PI_2 }),
            output: None,
        }],
        ..types::of(crate::CAD_SECTOR_CREATE)
    }
}

fn cad_revcloud_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Revizyon bulutu oluştur".into(),
        summary: "Verilen katmana kapalı bir revizyon bulutu alan ekler. Çerçeve doğu ve kuzey boyunca bir dikdörtgenin iki \
                  köşesi (rectangle), bir çokgenin köşeleri (polygon) ya da kapalı bir nesnenin kalıcı kimliğidir (object: alan, \
                  kapalı çoklu çizgi, daire, kapalı eğri, tam elips; nesne kalır). Halkanın her kenarı yaklaşık arc uzunluğunda \
                  eşit kirişlere bölünür, her kiriş dışa doğru 0,5 bükümlü bir yaydır; alan cad.polygon.create gibi yazılır. \
                  10 000'den çok yay too_many_points ile reddedilir. Revizyon bulutu aracı yay boyunu kâğıt milimetresinden \
                  çizimin ölçeğiyle çevirip aynı girdiyi verir; Python ve ajan aynı bulutu alır; tek geri alma adımı."
            .into(),
        aliases: vec!["bulut".into(), "revcloud".into(), "revizyon".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "20 × 10 m'lik dikdörtgenin çevresinde 2 m'lik yaylar".into(),
            input: json!({ "layerId": "yapi", "arc": 2.0,
                           "frame": { "kind": "rectangle", "a": { "x": 423500.0, "y": 4512300.0 },
                                      "b": { "x": 423520.0, "y": 4512310.0 } } }),
            output: None,
        }],
        ..types::of(crate::CAD_REVCLOUD_CREATE)
    }
}

fn cad_entities_adjoin() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bitişik alan".into(),
        summary: "Yalnız yeni sınır verilir: komşu bir alanın içinden ya da sınırından başka birine giden açık bir yol (pts, \
                  kenar başına bulges). Yolun neighbours katmanlarının (yoksa layerId'nin) görünen alanlarıyla kapattığı bölge \
                  yeni alandır; komşuların sınırı onun sınırı olur, parçaları ve delikleri olduğu gibi tek nesne olarak \
                  cad.polygon.create gibi yazılır, rules ile Çakışma ve Topoloji. within komşuları bir kutuya değenlerle \
                  sınırlar (aracın görünümü). Kapanmayan yol no_region ile reddedilir. Bitişik alan aracı, Python ve ajan \
                  aynı girdiye aynı alanı alır; tek geri alma adımı “Bitişik alan”."
            .into(),
        aliases: vec!["bitişik".into(), "bitisikalan".into(), "adjoin".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "İki parselin arasını kapatan yol".into(),
            input: json!({ "layerId": "parsel",
                           "pts": [ { "x": 423510.0, "y": 4512305.0 }, { "x": 423510.0, "y": 4512330.0 },
                                    { "x": 423530.0, "y": 4512330.0 }, { "x": 423530.0, "y": 4512305.0 } ] }),
            output: None,
        }],
        ..types::of(crate::CAD_ENTITIES_ADJOIN)
    }
}

fn cad_parcels_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Parsel oluştur".into(),
        summary: "Etkin katman ne olursa olsun parsel katmanına (parsel) kapalı bir alan ekler ve numarasını komut verir: number \
                  verilirse o (başka parselde de varsa parcel_number_taken uyarısıyla), verilmezse parsellerin Parsel değerlerinin \
                  başındaki en büyük tam sayının bir fazlası. Öznitelikleri Ada, Parsel, Mahalle, Nitelik “Arsa”, Tapu alanı (m²), \
                  Pafta; attrs onların üstüne, etiketi numara; tapu alanı boş kalır (tapunundur). Çizimde parsel katmanı yoksa \
                  yeni projedeki gibi aynı adımda açılır. Alan cad.polygon.create gibi, rules ile Çakışma ve Topoloji. Parsel \
                  oluştur aracı, Python ve ajan aynı girdiye aynı parseli alır; tek geri alma adımı."
            .into(),
        aliases: vec!["parsel".into(), "parcel".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Sıradaki numarayla 20 × 15 m'lik parsel".into(),
            input: json!({ "pts": [ { "x": 423500.0, "y": 4512300.0 }, { "x": 423520.0, "y": 4512300.0 },
                                    { "x": 423520.0, "y": 4512315.0 }, { "x": 423500.0, "y": 4512315.0 } ],
                           "attrs": { "Ada": "101" } }),
            output: None,
        }],
        ..types::of(crate::CAD_PARCELS_CREATE)
    }
}

fn cad_shapes_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Biçim işlemleri".into(),
        summary: "Nesnelerin biçimini kalıcı kimlikleriyle değiştirir; geometriyi komut ortak çekirdekle hesaplar: Biçim \
                  değiştir (reshape: alanı ya da çizgiyi çizilen hatla keser ya da büyütür; çizgi çoklu çizgi olur), \
                  Sürdür (continue: çizgiyi ya da çoklu çizgiyi ucundan ya da başından noktalarla ve bükümlerle uzatır, \
                  köşeler kotlarını korur), Paralel kaydır (edgeShift: at'a en yakın düz kenarı distance kadar ya da \
                  area m²'lik alana ulaşana dek kaydırır; alanda dışarı, çoklu çizgide yürüme yönünün sağı artı; topology ile \
                  ortak köşeleri ve kenarları paylaşan görünen nesneler aynı adımda birlikte kayar, komşu parsel \
                  edinilen alanı verir, neighbours her komşunun önceki ve sonraki boyunu söyler; kilitli komşu ayrılır \
                  ve neighbour_locked ile söylenir ya da stopOnLocked ile shared_boundary_locked reddi gelir; \
                  reference ile distance kenarın referans kenarın doğrusuna uzaklığıdır, kenar ve referans 0,001° \
                  içinde paralel olmalı; keep (Bu uzaklığı koru) uzaklığı aynı adımda kalıcı bağ olarak yazar, \
                  referans değişince kenar izler, bonds yeni bağların kimlikleri), \
                  Sadeleştir (simplify: toleranstaki köşeleri atar), Kot ver (elevation: Sabit, Artır, Sıfırla ve Yol \
                  boyunca doldur; noktanın, çizginin, yolun, alanın, spline'ın ve NURBS'ün köşelerine, düzlemdeki \
                  türün (daire, yay, elips, yazı, tarama, blok, kılavuz, tablo, resim) düzlemine; Yol boyunca doldur \
                  spline'ın noktalarını eğrinin kendi boyunca, NURBS'ün denetim ve uydurma noktalarını içlerinden \
                  geçen yol boyunca doldurur) ve \
                  Okunur yap (readable: baş aşağı okunan yazıları yarım tur döndürür) ve Parçala (split: çizgi, açık \
                  çoklu çizgi, yay ve daireyi kesişimlerinden, eşit parçalara ya da uzunluktan ayrı nesnelere böler; \
                  ilk parça nesnenin yerini ve kimliğini korur, yeniler created'da). Cevap ölçüleri (önce ve sonra \
                  alan ya da uzunluk, eklenen ya da atılan köşe, kaydırma, parça) verir. Tek geri alma adımı, aracın \
                  adıyla."
            .into(),
        aliases: vec!["bicim-islemleri".into(), "shapes".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselin kenarını 1250 m²'ye ulaşana dek kaydır".into(),
                input: json!({ "work": { "kind": "edgeShift", "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001",
                    "at": { "x": 423540.0, "y": 4512315.0 }, "area": 1250.0 } }),
                output: None,
            },
            CommandExample {
                title: "Parselin ön kenarını yolun kenarından 5 m'de tut (Bu uzaklığı koru)".into(),
                input: json!({ "work": { "kind": "edgeShift", "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001",
                    "at": { "x": 423540.0, "y": 4512315.0 }, "distance": 5.0,
                    "reference": { "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002",
                        "at": { "x": 423540.0, "y": 4512308.0 }, "keep": true } } }),
                output: None,
            },
            CommandExample {
                title: "Seçilen nesnelerin köşelerine 125,40 m kot ver".into(),
                input: json!({ "work": { "kind": "elevation", "ids": [ "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001" ],
                    "elevation": { "mode": "set", "z": 125.4 } } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SHAPES_EDIT)
    }
}

fn cad_survey_points() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ölçme hesabı".into(),
        summary: "Ölçme pencerelerinin noktalarını hesaplayıp verilen katmana adlı noktalar olarak yazar; hesabı komut \
                  ortak çekirdekle yapar: Poligon hesabı (traverse: bağlı, kapalı ya da açık; kırılma açıları ve kenar \
                  uzunlukları, kapanma hataları dağıtılır; heights ile trigonometrik kotlar; heights.back ile karşılıklı \
                  başucu açıları: geri nişanlı kenarın kot farkı iki yönün ortalaması, k düşer, aynı iki uç arasındaki çiftin \
                  kırılma katsayısı refractions'ta), Kutupsal alım (polar: bakılan noktaya yöneltilmiş okumalar, \
                  başucu açısıyla kot), Önden kestirme (forward) ve Geriden kestirme (resection). Bilinen noktalar \
                  adıyla (named) ya da koordinatıyla (at); açılar unit'te, yoksa projenin açı biriminde. Noktalar Ad, \
                  Tür ve kotuyla yazılır. Tek geri alma adımı, pencerenin adıyla."
            .into(),
        aliases: vec!["olcme-hesabi".into(), "survey".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "A ve B'den önden kestirme".into(),
                input: json!({ "layerId": "nokta", "work": { "kind": "forward",
                    "a": { "kind": "named", "name": "A" }, "b": { "kind": "named", "name": "B" },
                    "alpha": 48.25, "beta": 51.75, "name": "P1" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SURVEY_POINTS)
    }
}

fn cad_survey_adjust() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ağ dengelemesi".into(),
        summary: "Yatay ağı (horizontal: bilinen noktalar, doğrultu ve kenar ölçüleri) ya da kot ağını (level: bilinen \
                  kotlar, kot farkları; geometrik ya da trigonometrik) ortak çekirdekle, projenin önsel doğrulukları \
                  ve ızgarasıyla dengeler ve yeni noktaları yazar; bilinenler yazılmaz. Yalnız adı verilen bilinen \
                  nokta ya da kot çizimin aynı adlı noktasınındır. Yatay ağ çizimin aynı adlı noktalarını, \
                  üzerlerindeki çizgi, çoklu çizgi ve alan köşeleriyle dengelenmiş yerlerine taşır, olmayanları \
                  layerId'ye Ağ noktası olarak ekler; kot ağı aynı adlı noktalara kotlarını, köşelerine ve Z (m)'lerine \
                  de yazar, çizimde olmayanları söyler. Çıktı yeni noktaların yerleri ya da kotları ve standart \
                  sapmaları, serbestlik, m0 ve model testi. Tek geri alma adımı, pencerenin adıyla. \
                  Kot ağında leapfrog (atlamalı trigonometrik nivelman, yalnız method trigonometric): alet iki noktanın \
                  arasında; her kurulumun geri ve ileri nişanı (eğik uzunluk, başucu açısı, işaret yüksekliği); kot farkı \
                  ileri nişanın S·cos z + (1 − k)·D²/2R − t'sinden geri nişanınki (projenin k'sı, alet yüksekliği düşer), \
                  uzunluğu iki yatay uzunluğun toplamı; kot farklarının ardından dengelenir, çıktının leapfrog'u."
            .into(),
        aliases: vec!["ag-dengelemesi".into(), "adjust".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "K1 ve K2'den kenarlarla bir nokta".into(),
                input: json!({ "layerId": "nokta", "work": { "kind": "horizontal",
                    "known": [{ "name": "K1" }, { "name": "K2" }],
                    "rows": [{ "station": "K1", "target": "Y1", "distance": 351.2847 },
                             { "station": "K2", "target": "Y1", "distance": 492.0591 },
                             { "station": "K1", "target": "K2", "distance": 400.4979 }] } }),
                output: None,
            },
            CommandExample {
                title: "İki reperden nivelman".into(),
                input: json!({ "work": { "kind": "level", "known": [{ "name": "R1", "h": 102.4567 }, { "name": "R2" }],
                    "rows": [{ "from": "R1", "to": "N1", "dh": 2.54398, "length": 820.0 },
                             { "from": "N1", "to": "R2", "dh": -6.87731, "length": 1550.0 }] } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SURVEY_ADJUST)
    }
}

fn cad_images_clip() -> CommandDescriptor {
    CommandDescriptor {
        title: "Resmi kırp".into(),
        summary: "Resmin gösterilen kısmını sınırlar; kırpmayı komut ortak çekirdekle hesaplar: çizimde verilen sınır \
                  (rectangle: a ve b köşeleriyle eksenlere paralel dikdörtgen; polygon: en az üç köşe) resmin kendi \
                  kesirlerine çevrilip resme kesilir; remove kırpmayı kaldırır. Sınır resimle alan paylaşmıyorsa \
                  clip_outside. Resmin zaten gösterdiği kırpma hiçbir şey yazmaz. Tek geri alma adımı, Resmi kırp."
            .into(),
        aliases: vec!["resmi-kirp".into(), "imageclip".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Resmin sol alt çeyreği".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001",
                    "clip": { "kind": "rectangle", "a": { "x": 0.0, "y": 0.0 }, "b": { "x": 2.0, "y": 1.5 } } }),
                output: None,
            },
            CommandExample {
                title: "Kırpmayı kaldır".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "clip": { "kind": "remove" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_IMAGES_CLIP)
    }
}

fn cad_time_version() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yeni sürüm oluştur".into(),
        summary: "Aralıklı zamansal katmanlardaki nesneleri bir tarihte sona erdirir; version (varsayılan) yanlarına \
                  geometrisi, rengi, kalınlığı, öznitelikleri, etiketi ve sembolüyle, at tarihinde başlayıp nesnenin \
                  bittiği yerde biten yeni sürümlerini de yazar, end yalnız sona erdirir. Her nesnenin katmanı \
                  başlangıç ve bitiş alanlı (not_ranged), kilitsiz (layer_locked), tarihleri okunur (time_unreadable), \
                  yeni sürümde kopyalanabilir (not_versionable: kayıt ve mimari nesneler) ve zamanı tarihi içermeli \
                  (not_within: başlangıcı önce, bitişi sonra); tipli alan tarihi almalı (invalid_attribute). Tarih \
                  alanı tarih türündeki katmanda gün yazılır. Tek geri alma adımı, aracın adıyla (Yeni sürüm oluştur \
                  ya da Sona erdir)."
            .into(),
        aliases: vec!["yeni-surum".into(), "sona-erdir".into(), "timeversion".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselin 2024'ten sonraki sürümü".into(),
                input: json!({ "uids": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001"], "at": "2024-03-05" }),
                output: None,
            },
            CommandExample {
                title: "Binayı sona erdir".into(),
                input: json!({ "uids": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002"], "at": "05.03.2024",
                    "kind": "end" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_TIME_VERSION)
    }
}

fn cad_roads_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Plan yolu çizimi".into(),
        summary: "Plan yollarını çizer ve düzenler; geometriyi komut ortak çekirdekle hesaplar: Plan yolu (plan: \
                  eksenin iki yanında width genişliğinde yol alanı Tür ve Genişlik öznitelikleriyle; Yol'da kerb \
                  kaldırımlarıyla taşıt yolu, median refüjü yarım daire uçlu; axisLine ekseni de yazar; layerId'ye), \
                  Kavşak temizle (junctions: ids'in alanları Refüj ve Yol ekseni dışında türlerine göre birleşir, iç \
                  köşeleri taşıt yolunda kerbRadius, öbürlerinde blockRadius ile yuvarlanır) ve Refüj kapat (median: \
                  first ve second çizgileri refüj alanı olur, uçları yarım daire ya da round false ile düz; first alan \
                  olur, second silinir). Tek geri alma adımı, aracın adıyla."
            .into(),
        aliases: vec!["plan-yolu".into(), "roads".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "15 m'lik, 3 m kaldırımlı yol".into(),
                input: json!({ "layerId": "yol", "work": { "kind": "plan", "road": "road",
                    "axis": [ { "x": 423500.0, "y": 4512300.0 }, { "x": 423560.0, "y": 4512310.0 } ],
                    "width": 15.0, "kerb": 3.0 } }),
                output: None,
            },
            CommandExample {
                title: "İki yolun kavşağı, ada köşeleri 6 m".into(),
                input: json!({ "work": { "kind": "junctions",
                    "ids": [ "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002" ],
                    "blockRadius": 6.0, "kerbRadius": 3.0 } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ROADS_EDIT)
    }
}

fn cad_objects_derive() -> CommandDescriptor {
    CommandDescriptor {
        title: "Nesneden türet".into(),
        summary: "Kalıcı kimlikleriyle verilen nesnelerden yeni nesneler türetip verilen katmana ekler; hesabı komut \
                  ortak çekirdekle yapar: Köşelere nokta (vertexPoints: çizgi, çoklu çizgi ve alanların köşelerine \
                  adlı, kodlu, kotlu nokta; paylaşılan ve noktası olan köşe atlanır), Orta hat (centerline: iki \
                  kenarın ekseni, kenar bir nesne ya da uç uca birleşen zincir; eşleşen kenarlarda kesin, öbürlerinde \
                  step aralıkla) ve Toplu alan (polygonize: çizgilerin kapattığı her bölge bir alan, içindeki tek \
                  etiket attribute özniteliği). Cevap yeni nesneleri, atlananları ve sıradaki adı verir. Tek geri \
                  alma adımı, aracın adıyla."
            .into(),
        aliases: vec!["turet".into(), "derive".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Parselin köşelerine N1'den başlayan noktalar".into(),
                input: json!({ "layerId": "nokta", "work": { "kind": "vertexPoints",
                    "ids": [ "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001" ], "name": "N1", "code": "KS" } }),
                output: None,
            },
            CommandExample {
                title: "İki yol kenarının ekseni, 1 m adımla".into(),
                input: json!({ "layerId": "eksen", "work": { "kind": "centerline",
                    "first": [ "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001" ],
                    "second": [ "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002" ], "step": 1.0 } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_OBJECTS_DERIVE)
    }
}

fn cad_annotations_write() -> CommandDescriptor {
    CommandDescriptor {
        title: "Açıklama yaz".into(),
        summary: "Koordinat ve km yazılarını verilen katmana ekler; yerleşimi komut ortak çekirdekle yapar: Koordinat \
                  yaz ve Köşelere koordinat yaz (coordinates: at yerlerine ya da ids nesnelerinin köşelerine; şablon \
                  {Y}, {X}, {Z}, {ad}, basamak, kol, yön; yerin kotu ve adı oradaki görünen nesnelerden) ve Km yaz \
                  (stations: güzergâhın aralıkla km'si, başlangıç, ters, ölçü, uçlar; yazı, işaret, enkesit, nokta) ve \
                  Eğri boyunca yazı (along: yazı eğrinin tıklanan yere en yakın yolunda, harflerinin kapladığı \
                  parçada, hizanın payıyla, okunur yönde), Hızlı ölçü (dimensions: ids'in düz kenarlarına hizalı, \
                  yaylarına yay uzunluğu ölçüsü, at'ın uzaklığında ya da distance'ta; style, mask) ve Etiketleri \
                  yazıya çevir (labels: ids'in ya da görünen \
                  bütün nesnelerin etiketleri etiket motorunun 1:scale'de yerleştirdiği yerde yazı, çağrı çizgileri \
                  çizgi; every, mask, linked). Yazının kâğıt yüksekliği mm, çizimde ölçekle çarpılır. Çizimde \
                  olmayan standart katman (yazi …) aynı adımda açılır. Tek geri alma adımı, aracın adıyla."
            .into(),
        aliases: vec!["aciklama-yaz".into(), "annotate".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bir noktaya kollu koordinat yazısı".into(),
                input: json!({ "layerId": "yazi", "height": 2.5, "work": { "kind": "coordinates",
                    "at": [ { "x": 423500.0, "y": 4512300.0 } ], "leader": true, "lean": "northEast" } }),
                output: None,
            },
            CommandExample {
                title: "Yol ekseninde 20 m'de bir km".into(),
                input: json!({ "layerId": "km", "work": { "kind": "stations",
                    "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "interval": 20.0, "ends": true,
                    "text": "left", "tick": true } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ANNOTATIONS_WRITE)
    }
}

fn cad_areas_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Alan işlemleri".into(),
        summary: "Alan işlemlerini kalıcı kimlikleriyle verilen nesnelerde yapar; geometriyi komut ortak çekirdeğin kesin \
                  alan cebiriyle hesaplar (yaylar yay kalır, köşeler koordinatlarını korur): Alan birleştir (union; \
                  single ile değmeyenler tek çok parçalı alan), Alan kesiştir (intersect; erase ile kaynaklar silinir), \
                  Alan çıkar (subtract: from'dan cut çıkar; içteki alan delik bırakır), Alan böl (split: line noktaları \
                  ya da cutter nesnesiyle; ilk parça alanın kendisi), Alana çevir (toArea: kapalı nesneler yerinde, \
                  çizgilerin kapattığı bölgeler yeni alan), Çizgiye çevir (toPolyline), Parçaları birleştir ve \
                  Parçalara ayır (partsJoin, partsSplit: alan, çizgi ya da nokta), Delik ekle (holeAdd: halka), \
                  Deliği sil ve Deliği doldur (holeRemove, holeFill: delikteki nokta). Cevap yazılanları, sonucun \
                  nesnelerini (result) ve ölçülerini (alan m², parça sayısı) verir. Tek geri alma adımı, aracın adıyla."
            .into(),
        aliases: vec!["alan-islemleri".into(), "areas".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "İki alanı birleştir".into(),
                input: json!({ "work": { "kind": "union", "ids": [
                    "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002" ] } }),
                output: None,
            },
            CommandExample {
                title: "Alanı iki noktadan geçen çizgiyle böl".into(),
                input: json!({ "work": { "kind": "split", "ids": [ "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001" ],
                    "line": [ { "x": 423510.0, "y": 4512290.0 }, { "x": 423510.0, "y": 4512340.0 } ] } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_AREAS_EDIT)
    }
}

fn cad_constructions_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yapım yardımcıları".into(),
        summary: "Yapım araçlarının nesnelerini verilen katmana ekler; geometriyi komut hesaplar: Paralel çizgi (eksenin iki \
                  yanı, isteğe bağlı eksen ya da koridor alanı), Dik in (noktalardan çizgiye ya da daireye dikler), Dik çık \
                  (dik ayak ve dik boyla), İki daireye teğet (tıklamalara en yakın ortak teğet), Dördüncü köşe (nokta ya da \
                  paralelkenar alanı), Menzil halkaları (aralık, sayı, ışın), Ara nokta (eşit parçalar, uzaklıklar ya da \
                  oranlar), Kesişim noktası (iki uzaklık, iki doğrultu ya da iki doğru), yardımcı çizginin Açıortay'ı ve \
                  Paralel'i. Uzaklıklar çizim biriminde, doğrultular kuzeyden saat yönünde radyan. Teğeti ya da kesişimi \
                  olmayan yapım no_intersection, çakışan ya da aynı doğrudaki noktalar degenerate_shape ile reddedilir. \
                  Araç, Python ve ajan aynı girdiye aynı nesneleri alır; tek geri alma adımı, aracın adıyla."
            .into(),
        aliases: vec!["yapim".into(), "construction".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Eksenin iki yanında 3 m'lik paralel çizgiler".into(),
                input: json!({ "layerId": "yol", "construction": { "kind": "parallel",
                    "axis": [ { "x": 423500.0, "y": 4512300.0 }, { "x": 423560.0, "y": 4512330.0 } ],
                    "left": 3.0, "right": 3.0 } }),
                output: None,
            },
            CommandExample {
                title: "İki noktadan uzaklıklarla kesişim noktası".into(),
                input: json!({ "layerId": "nokta", "construction": { "kind": "intersection", "meeting": {
                    "method": "distances", "a": { "x": 423500.0, "y": 4512300.0 }, "da": 25.0,
                    "b": { "x": 423530.0, "y": 4512300.0 }, "db": 20.0 } } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_CONSTRUCTIONS_CREATE)
    }
}

fn cad_entities_vertex() -> CommandDescriptor {
    CommandDescriptor {
        title: "Köşe ve kenar".into(),
        summary: "Bir yolun köşesini ya da kenarını düzenler: Köşeyi sil (köşe yeri), Ortasına köşe ekle, Düz kenar yap ve Yaya dönüştür (kenarın ortasının yeri); nesne kalıcı kimliğiyle, yer cad.snap.find ya da cad.entities.pick'in verdiği gibi. \
                  Yay kenara eklenen köşe yayı çemberinde ikiye böler; Yaya dönüştür kenarı kirişin dörtte biri sehimle halkanın dışına ya da açık yolun sağına büker, through ile verilen noktadan, radius ile verilen yarıçapla (artı: kenarın sağına) geçen yay yapar, yay kenarı da yeniden biçimler; Kenar genişliği (width) çoklu çizginin kenarına başlangıç ve bitiş genişliği verir; çizgiye köşe eklenince çoklu çizgi olur. Köşeyi sil iki kenarı düz bir kenar yapar; joinArcs (uzunluk toleransı) ile iki yanı aynı yöne dönen ve merkezleri ile yarıçapları tolerans içinde aynı olan iki yay tek yay olur (süpürmeleri toplanır), olmazsa kenar düz kalır ve arcs_not_joined uyarısı nedenini söyler; aynı yayları paylaşan komşu topology ile tek yayı alır. Alanın delikleri ve öbür parçaları kalır; topology ile ortak köşe ve kenarları olan komşular aynı adımda izler; topology.stopOnLocked ile kilitli komşu düzenlemeyi reddeder (shared_boundary_locked). Tek geri alma adımı."
            .into(),
        aliases: vec!["kose".into(), "vertex".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir alanın üçüncü köşesini sil".into(),
            input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "action": "remove",
                           "place": { "kind": "vertex", "part": 0, "ring": 0, "index": 2 } }),
            output: None,
        }, CommandExample {
            title: "İki yayın ortak köşesini sil, aynı dairedeyse (1 mm içinde) tek yay olsun".into(),
            input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002", "action": "remove", "joinArcs": 0.001,
                           "place": { "kind": "vertex", "part": 0, "ring": 0, "index": 1 } }),
            output: None,
        }, CommandExample {
            title: "Çoklu çizginin ikinci kenarını 25 m yarıçaplı yaya dönüştür".into(),
            input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002", "action": "arc", "radius": 25.0,
                           "place": { "kind": "mid", "part": 0, "ring": 0, "index": 1 } }),
            output: None,
        }, CommandExample {
            title: "Çoklu çizginin ilk kenarını 0,5 m'den 0'a incelt".into(),
            input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4002", "action": "width", "widths": [0.5, 0.0],
                           "place": { "kind": "mid", "part": 0, "ring": 0, "index": 0 } }),
            output: None,
        }],
        ..types::of(crate::CAD_ENTITIES_VERTEX)
    }
}

fn cad_entities_pick() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tıklanan nesneler".into(),
        summary: "Bir tıklamanın seçebileceği nesneleri en belirliden verir (Sıradakini seç'in adayları: noktalar ve kenarlar uzaklıklarıyla, sonra içinde kalınan alanlar boylarıyla); her birinin kalıcı kimliği ve tıklamanın düştüğü alt nesne: toleranstaki en yakın noktası (uç, köşe, nokta, ekleme noktası), yoksa kenarının ya da eğrisinin en yakın noktası (along); blokta parçanın yolu. \
                  Cevabın uid, place ve path'i cad.dimensions.create'in place noktasına ve öbür komutlara olduğu gibi verilir. Yalnız gösterilen nesneler; kinds seçim süzgecidir. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["tikla".into(), "pick".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir köşenin yanına, yarım metrelik toleransla".into(),
            input: json!({ "at": { "x": 487010.1, "y": 4420009.9 }, "tolerance": 0.5 }),
            output: None,
        }],
        ..types::of(crate::CAD_ENTITIES_PICK)
    }
}

// Points between coordinate systems with heights and the operation's record (docs/adr/0519), held together by
// fixtures/commands/v1/cad.crs.transform.json. The web is paused (docs/adr/0228).
fn cad_crs_transform() -> CommandDescriptor {
    CommandDescriptor {
        title: "Koordinat dönüştür".into(),
        summary: "Noktaları from tarafının sisteminden to tarafınınkine taşır; taraf srid (kayıttaki EPSG kodu) verilmezse projenin sistemidir ve projenin yükseklik tanımıyla (heights) ve epokuyla gelir. Noktalar tarafın kendi biriminde: ızgarada metre doğu ve kuzey, coğrafide derece boylam ve enlem; z kot.  \
                  Kayıt (operation): işlemin kimliği (datum adımlarının EPSG kodları ya da projenin seçiminin adı), adımları, aynı işi yapan PROJ pipeline'ı, motor, ızgaralar (dosya adı ve SHA-256), kullanım alanı, belirtilen doğruluk, kotların nasıl gittiği, epoklar.  \
                  Kotlar: elipsoit yüksekliği datum kaymasıyla birlikte (yer merkezli koordinatlarda) taşınır; aynı düşey sistemdeki ortometrik kot kalır, aynı datumun başka biriminde çevrilir (MSL m ↔ ft). Ortometrik kot, yanın geoit modeliyle (heights.geoid, SHA-256'sıyla; bu cihazın ızgara kitaplığında GTX ya da GeoTIFF) elipsoit yüksekliğine ve geri çevrilir (H = h − N, ızgaradan çift doğrusal ara değerle); geoit modeli söylenmemişse geoid_required, iki düşey datumdan birinin geoidi yoksa vertical_unsupported, ızgara bu cihazda yoksa geoid_missing.  \
                  Epoklar: iki ayrı epok velocity (hız ızgarası: doğu, kuzey, yukarı mm/yıl, GeoTIFF; SHA-256'sıyla) verilince noktalar kaynağın datumunda epok farkı kadar yer merkezli koordinatlarda taşınır; verilmezse epoch_unsupported, ızgara bu cihazda yoksa velocity_missing. KentOS kotları olduğu gibi bırakan yaklaşık bir yola geçmez.  \
                  Bir yanın yüksekliği söylenmiş öbürününki söylenmemişse kotlar varsayımla çevrilmez (heights_unknown); ikisi de söylenmemişse kotlar değişmeden kalır (heights_unchanged).  \
                  Rapor (report) sayıları ayrı tutar: kaynağın belirsizliği (uncertainty, verilen), dönüşümün doğruluğu, ikisinin karelerinin toplamının kökü (tahmin), topoloji toleransı ve gösterim basamakları.  \
                  Zincir (chain): iki tarafın yatay sistemi (kod, aile, datum, birim, eksen sırası, datum topluluğunun doğruluğu), düşey sistemi, epoku ve epokun nereden geldiği; okunan ızgaraların türü, SHA-256'sı ve düğüm kutusu; her adımın doğruluk dayanağı; karar (complete ya da limited) ve nedenleri; motorun bağımsız başvuruya göre sayısal bütçesi (en büyük fark; doğruluk değil). Sınırlı zincir hassas dönüşüm değildir (chain_limited). Nokta başına karar: her dönüştürülen nokta EPSG'nin kullanım alanlarına karşı okunur (kaynak sistemin ve datum dönüşümünün alanı noktanın kaynaktaki yerinde, hedef sistemin alanı vardığı yerde; kenara 10⁻⁹° yakın kenardadır; datum dönüşümünün alanı EPSG alanının çokgenidir, kaydın area.extent'i); dışında kalan flagged'de sırası ve notlarıyla (outside_source_area, outside_operation_area, outside_target_area) söylenir, yine dönüştürülür, outside_area uyarısı sayar. Projenin kayıtlı kodu KentOS'un çözdüğü sistemlerden değilse unsupported_srid. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["koordinat-donustur".into(), "cs2cs".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "ED50 / TM30'dan TUREF / TM30'a, elipsoit yüksekliğiyle".into(),
                input: json!({ "points": [{ "x": 412345.0, "y": 4512345.0, "z": 812.4 }], "from": { "srid": 2320, "heights": { "kind": "ellipsoidal" } }, "to": { "srid": 5254, "heights": { "kind": "ellipsoidal" } } }),
                output: None,
            },
            CommandExample {
                title: "Elipsoit yüksekliğinden geoit modeliyle ortometrik kota".into(),
                input: json!({ "points": [{ "x": 487200.0, "y": 4420600.0, "z": 1036.12 }], "from": { "heights": { "kind": "ellipsoidal" } }, "to": { "heights": { "kind": "orthometric", "verticalSrid": 5775, "geoid": { "name": "TG-20", "sha256": "0000000000000000000000000000000000000000000000000000000000000000" } } } }),
                output: None,
            },
            CommandExample {
                title: "Antalya kotu EGM2008'e: reddedilir".into(),
                input: json!({ "points": [{ "x": 412345.0, "y": 4512345.0, "z": 812.4 }], "from": { "srid": 5254, "heights": { "kind": "orthometric", "verticalSrid": 5775 } }, "to": { "srid": 5254, "heights": { "kind": "orthometric", "verticalSrid": 3855 } } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_CRS_TRANSFORM)
    }
}

fn cad_entities_relate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Standart ilişkiler".into(),
        summary: "a'nın her nesnesinin b'nin her nesnesiyle DE-9IM matrisini standart profille verir: kayan noktaya kadar kesin, Konuma göre seç'in 1 mm'lik toleransı yok (OGC SFA, PostGIS ST_Relate gibi). \
                  predicate (intersects, disjoint, contains, within, covers, coveredBy, touches, crosses, overlaps, equals) ya da pattern (dokuz harf: T, F, *, 0, 1, 2) verilirse yalnız tutan çiftler; ikisi de yoksa bütün çiftler matrisleriyle. \
                  Sınırdaki nokta covers'ta tutar, contains'te tutmaz. Nesne alanları ve delikleriyle (yaylar kesin), açık yollarıyla ya da noktalarıyla okunur; Z okunmaz; yardımcı çizgi ve ışın okunmaz (unread). Kimlikler verildiği için gizli ve kilitli nesneler de okunur. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["iliski".into(), "relate".into(), "de9im".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parselin sınırındaki nokta: kapsar ama içermez".into(),
            input: json!({ "a": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3001"], "b": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3002"], "predicate": "covers" }),
            output: None,
        }],
        ..types::of(crate::CAD_ENTITIES_RELATE)
    }
}

fn cad_entities_isolate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Geçici nesne yalıtımı".into(),
        summary: "action.kind=isolate verilen nesneler dışındakileri yalnız bu oturumda gizler; action.kind=end bitirir, action.kind=query durumu okur. Kalıcı katman süzgeci, görünürlük, kilit ve geometri değişmez. Sonradan oluşturulan nesneler görünürdür. Yalıtım dosyaya, çıktıya ve geometri Undo geçmişine yazılmaz. Tekrar isolate mevcut geçici maskeyi değiştirir. Plan salt okunurdur; hidden/retained sayıları yalnız yalıtım maskesinindir, diğer görünürlük kuralları bağımsızdır.".into(),
        aliases: vec!["isolateobjects".into(), "unisolateobjects".into()],
        effect: CommandEffect::View,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample { title: "Geçici yalıtımı bitir".into(), input: json!({"action":{"kind":"end"}}), output: None }],
        ..types::of(crate::CAD_ENTITIES_ISOLATE)
    }
}

fn cad_entities_select() -> CommandDescriptor {
    CommandDescriptor {
        title: "Nesne seç".into(),
        summary: "Bir bölgenin, listenin ya da benzerliğin nesnelerini kalıcı kimlikleriyle verir: pencere, kesişen kutu, çit, çokgen (içindekiler, kesişenler, dışındakiler), daire, noktayı içeren alanlar (küçükten büyüğe), bir tıklamanın adayları, hepsi, verilenler (önceki seçim), ters çevir ve benzerleri (tür, katman, renk, sembol). \
                  Seçim süzgecinin türleri ve katman listesiyle süzülür, dışarıda kalanlar sayılır. Yalnız gösterilen nesneler sayılır (gizli katman, katman süzgeci ve zaman penceresi dışarıda); kilitli katmanınkiler seçilir. Araçlar aynı sorguyla seçer. modelScope verilirse pafta viewport katmanları, açıklama temsili ve kırpması uygulanır; uid modelin özgün kimliğidir. \
                  properties bölgesi source bölgesini query ile daraltır: textHeightMin/Max gerçek model metresi, assignedColor nesnenin kendi rengi (byLayer: kendi rengi yok), displayedColor katmandan çözülmüş CAD rengi (tema paletinden önce; tematik renderer bulunan çizimde reddedilir), expression katman süzgeci dili ve proje çizim birimindeki geometri okumalarıdır. Blokta hedef yerleştirmedir; tanım üyeleri değiştirilmez. İç içe properties reddedilir. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["sec".into(), "select".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bir pencerenin içindeki alanlar".into(),
                input: json!({ "region": { "kind": "window", "a": { "x": 487000.0, "y": 4420000.0 },
                                           "b": { "x": 487050.0, "y": 4420030.0 } },
                               "kinds": ["polygon"] }),
                output: None,
            },
            CommandExample {
                title: "Bir nesnenin katmanındaki ve türündeki bütün nesneler".into(),
                input: json!({ "region": { "kind": "similar", "uids": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001"],
                                           "criteria": { "kind": true, "layer": true, "color": false,
                                                         "symbol": false } } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ENTITIES_SELECT)
    }
}

fn cad_snap_find() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kenet bul".into(),
        summary: "Bir tıklamanın kenetleneceği noktayı verir: türü, noktası, nesnenin kalıcı kimliği, nesnedeki yeri (uç, köşe, kenar ortası, merkez, düğüm, kenar üstü) ve blok içindeyse parçanın yolu; all ile bütün adaylar en iyiden (Tab'ın sırası). \
                  Cevabın uid, place ve path'i cad.dimensions.create'in place noktasına olduğu gibi verilir: ölçü o yere bağlanır. Araçlar aynı kenet kuralıyla alır; gizli katmanlar kenetlenmez. modelScope ile viewport katman/temsil/kırpması aday sırasından önce uygulanır; kaynak uid değişmez. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["kenetbul".into(), "snap".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir köşenin yanında, yarım metrelik açıklıkla".into(),
            input: json!({ "at": { "x": 487012.2, "y": 4420010.1 }, "aperture": 0.5 }),
            output: None,
        }],
        ..types::of(crate::CAD_SNAP_FIND)
    }
}

fn cad_points_construct() -> CommandDescriptor {
    CommandDescriptor {
        title: "Nokta yapımı".into(),
        summary: "Çizim yardımlarının verdiği noktaları neyle yapıldıklarıyla hesaplar: iki nokta ortası (mid), bir ucun uzantısında uzaklık (extension), bir noktadan nesnenin düz kenarına paralel uzaklık (parallel), birinin X'i ve öbürünün Y'si (track, UCS'te), kutupsal (polar, açı UCS'in x ekseninden saat yönünün tersine radyan) ve hat üzerinde uzaklık (along). \
                  Noktalar koordinat ya da nesnenin yeri (uç, köşe, kenar ortası, merkez, düğüm) olarak verilir; araçlar aynı kuralla alır. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["noktayap".into(), "nokta-yapimi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "İki noktanın ortası ve bir doğrunun ucundan 5 m".into(),
            input: json!({ "constructions": [
                { "kind": "mid", "a": { "kind": "at", "at": { "x": 0.0, "y": 0.0 } }, "b": { "kind": "at", "at": { "x": 10.0, "y": 4.0 } } },
                { "kind": "extension", "end": { "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "place": { "kind": "end" } }, "distance": 5.0 }
            ] }),
            output: None,
        }],
        ..types::of(crate::CAD_POINTS_CONSTRUCT)
    }
}

fn cad_curves_construct() -> CommandDescriptor {
    CommandDescriptor {
        title: "Eğri yapımı".into(),
        summary: "Daire, Yay ve Elips araçlarının yöntemleriyle daireyi, yayı ve elipsi neyle yapıldıklarıyla hesaplar: iki ya da üç noktadan daire, iki nesneye teğet ve yarıçaplı, üç nesneye teğet daire; üç noktadan, başlangıç–merkez–bitiş, –açı, –kiriş, başlangıç–bitiş–açı, –yön, –yarıçap yay ve bir nesnenin ucundan teğet Devam; eksen uçlarından ya da merkezden elips ve eliptik yay (diğer yarı eksen ya da döndürme). \
                  Açılar doğudan saat yönünün tersine radyan. Cevap cad.circle.create, cad.arc.create ve cad.entities.create'in elipsinin aldığıdır; araçlar aynı hesabı kullanır. Çizimi değiştirmez; plan aynı cevabı verir."
            .into(),
        aliases: vec!["egriyap".into(), "egri-yapimi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Üç noktadan yay ve bir çizginin ucundan teğet devam".into(),
                input: json!({ "constructions": [
                    { "kind": "arcThreePoints", "start": { "kind": "at", "at": { "x": 10.0, "y": 0.0 } }, "mid": { "kind": "at", "at": { "x": 0.0, "y": 10.0 } }, "end": { "kind": "at", "at": { "x": -10.0, "y": 0.0 } } },
                    { "kind": "arcContinue", "from": { "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "place": { "kind": "end" } }, "end": { "kind": "at", "at": { "x": 20.0, "y": 10.0 } } }
                ] }),
                output: None,
            },
            CommandExample {
                title: "İki nesneye teğet, 5 m yarıçaplı daire".into(),
                input: json!({ "constructions": [
                    { "kind": "circleTangentTangentRadius", "first": { "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "near": { "x": 0.0, "y": 3.0 } }, "second": { "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e60", "near": { "x": 3.0, "y": 0.0 } }, "r": 5.0 }
                ] }),
                output: None,
            },
            CommandExample {
                title: "Eksen uçlarından eliptik yay".into(),
                input: json!({ "constructions": [
                    { "kind": "ellipseAxis", "a": { "kind": "at", "at": { "x": 0.0, "y": 0.0 } }, "b": { "kind": "at", "at": { "x": 20.0, "y": 0.0 } }, "other": 4.0, "startAngle": 0.0, "endAngle": std::f64::consts::FRAC_PI_2 }
                ] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_CURVES_CONSTRUCT)
    }
}
