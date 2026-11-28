//! The catalog's descriptors of a road's structures: guardrails, culverts, drainage, platforms and walls.

use super::*;
use serde_json::json;

pub(super) fn road_guardrails_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Otokorkuluğu düzenle".into(),
        summary: "Yol projesinin otokorkuluğunu (guardrail: kimliği ya da adı; yoksa yeni) yazar, koridoruna yeniden bağlar ya da kaldırır. Otokorkuluk bir koridorun (corridor) her step metrede okunan kesitlerinden çıkar: bir yanın dolgu yüksekliği şev başının şev topuğundan yüksekliği, şevi aradaki yatayın o yüksekliğe oranı (1:n). Kural (rule) projenin kendi tablosudur, KentOS sayı vermez: source standardın ve tablosunun adı (zorunlu), warrants satırları (height en az dolgu yüksekliği m, slope verilirse 1:slope'tan dik şev; herhangi bir satır tutarsa korkuluk gerekir), approach ve leaving gerekli bölümden önce ve sonra eklenen boylar (sağda trafik km yönünde, solda tersine: yaklaşma ucu solda km'nin arkasıdır), gap iki korkuluk arasında bırakılabilecek en az aralık (daha yakınlar birleşir). offset korkuluğun şev başından dışa uzaklığı. \
                  Yeni otokorkuluğun kimliği verilen ya da ilk boş o-n; rebind koridorun bugünkü sürümünü alır. Tek geri alma adımı “Otokorkuluk”. Retler: not_a_road_project, unknown_guardrail, unknown_corridor, invalid_guardrail, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["otokorkuluk".into(), "bariyer".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ana koridorun otokorkuluğu, kurumun tablosuyla".into(),
            input: json!({ "operation": "set", "name": "Ana korkuluk", "corridor": "Ana koridor", "step": 10.0,
                "rule": { "source": "Kurum tablosu, sürüm 1", "warrants": [ { "height": 3.0, "slope": 3.0 } ],
                    "approach": 40.0, "leaving": 20.0, "gap": 50.0 } }),
            output: None,
        }],
        ..types::of(crate::ROAD_GUARDRAILS_EDIT)
    }
}

pub(super) fn road_guardrails_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Otokorkuluğu sorgula".into(),
        summary: "Yol projesinin otokorkuluklarını bugün okur; hiçbir şey yazmaz. Her biri için kuralın kaynağı, okunan kesit sayısı, solda ve sağda km sırasıyla korkuluklar (km'ler ve km yazıları, boy, korkuluğun gerekli olduğu bölüm, koruduğu en yüksek dolgu ve en dik şev) ve her yanın toplam boyu; koridoru değiştiyse guardrail_stale; koridorun kendi uyarıları (corridor_stale, corridor_surface_gone, corridor_unsolved) da gelir. guardrail ile yalnız biri; koridoru okunamıyorsa invalid_guardrail. \
                  Retler: not_a_road_project, unknown_guardrail, invalid_guardrail."
            .into(),
        aliases: vec!["otokorkuluksor".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ana korkuluk".into(),
            input: json!({ "guardrail": "Ana korkuluk" }),
            output: None,
        }],
        ..types::of(crate::ROAD_GUARDRAILS_QUERY)
    }
}

pub(super) fn road_guardrails_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Otokorkuluk çiz".into(),
        summary: "Otokorkuluğun korkuluklarını planda layerId katmanına çoklu çizgi olarak çizer: her kesitte şev başı artı offset dışa, uçları korkuluğun başladığı ve bittiği km'de (şev başı yandaki kesitler arasında doğrusal okunur), koridorun aksına yerleştirilmiş; labels ile her korkuluğun ortasında km'si ve boyu yazılır. Tek geri alma adımı “Otokorkuluk çiz”. \
                  Uyarılar: layer_hidden, guardrail_stale, corridor_stale, corridor_unsolved. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_guardrail, invalid_guardrail, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["otokorkulukciz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ana korkuluk yazılarıyla".into(),
            input: json!({ "guardrail": "Ana korkuluk", "layerId": "korkuluk", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_GUARDRAILS_DRAW)
    }
}

pub(super) fn road_culverts_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Menfezi düzenle".into(),
        summary: "Yol projesinin menfezini (culvert: kimliği ya da adı; yoksa yeni) yazar, koridoruna yeniden bağlar ya da kaldırır. Menfez bir koridorun (corridor) km'sinde (station, aksın istasyonu) yolu kesen gövdedir: skew aksın dikinden sapma (derece, sağ ucu ileride artı, ±90'dan küçük), shape boru (kind pipe: diameter iç çap, thickness et, count boru sayısı, spacing borular arası boşluk) ya da kutu (kind box: width ve height göz içi, thickness yan duvar, slab taban ve tavan, cells göz sayısı); invert aksın altındaki akış kotu, slope akış eğimi (oran, 0,02 %2'dir), flow suyun aktığı yan (right ya da left); extend her uçta şev topuğunun ötesine boy, cover istenen en az örtü (denetlenir), material ve roughness (Manning n) tipli öznitelik. Ölçüler projenin; KentOS öntanımlı ölçü vermez. Menfezin km'sinde kesitin iki yanı dolguda olmalı. null cover, material ve roughness'ı kaldırır. \
                  Yeni menfezin kimliği verilen ya da ilk boş m-n; rebind koridorun bugünkü sürümünü alır. Tek geri alma adımı “Menfez”. Retler: not_a_road_project, unknown_culvert, unknown_corridor, invalid_culvert, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["menfez".into(), "culvert".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ana koridorda iki gözlü kutu menfez".into(),
            input: json!({ "operation": "set", "name": "Km 1+380 menfezi", "corridor": "Ana koridor", "station": 380.0,
                "shape": { "kind": "box", "width": 2.0, "height": 1.5, "thickness": 0.25, "slab": 0.3, "cells": 2 },
                "invert": 101.0, "slope": 0.01, "flow": "right", "extend": 1.0, "cover": 0.5 }),
            output: None,
        }],
        ..types::of(crate::ROAD_CULVERTS_EDIT)
    }
}

pub(super) fn road_culverts_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Menfezi sorgula".into(),
        summary: "Yol projesinin menfezlerini bugün okur; hiçbir şey yazmaz. Her biri için km ve km yazısı, gövdenin iki şev topuğu arası eğik boyu (artı uçlardaki ek boy) ve dış genişliği, uçları (sol ve sağ: gövde boyunca uzaklık, kesitteki öteleme, plandaki yer, akış kotu), suyun girdiği yan (inlet), yolun şev başları arasındaki üst yüzeyinden gövdenin üstüne en az örtü ve ötelemesi, metraj (boru boyu ve gövde betonu). Okunamayan menfez listede boy 0 ile gelir; tek sorulursa invalid_culvert. \
                  Uyarılar: culvert_stale, culvert_cover ve koridorun kendi uyarıları. Retler: not_a_road_project, unknown_culvert, invalid_culvert."
            .into(),
        aliases: vec!["menfezsor".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün menfezler".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::ROAD_CULVERTS_QUERY)
    }
}

pub(super) fn road_culverts_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Menfez çiz".into(),
        summary: "Menfezin gövdesini planda layerId katmanına çizer: dış genişliğin yarısı kadar iki yandaki kenarları uçlarıyla kapalı çoklu çizgi ve uçları arasında ekseni; labels ile gövde boyunca km, kesit ve boy. Tek geri alma adımı “Menfez çiz”. \
                  Uyarılar: layer_hidden ve okumanın uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_culvert, invalid_culvert, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["menfezciz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Menfez yazısıyla".into(),
            input: json!({ "culvert": "m-1", "layerId": "menfez", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_CULVERTS_DRAW)
    }
}

pub(super) fn road_culverts_hydraulics() -> CommandDescriptor {
    CommandDescriptor {
        title: "Menfez hidroliği".into(),
        summary: "Menfezin flow debisinde (m³/s) giriş önündeki su yüksekliğini FHWA HDS-5'in giriş ve çıkış kontrolüyle hesaplar: inlet HDS-5 Tablo A.1 satırı, entranceLoss giriş kaybı ke, roughness Manning n (yoksa menfezinki), tailwater çıkıştaki su derinliği (yoksa 0). weir ile yol savak olur (Cd, boy, kret; kret yoksa gövde üstündeki yolun en yüksek kotu): su kreti aşınca yoldan geçen debi, kret üstünde derinlik, hız ve AIDR tehlike sınıfı (H1–H6). curve ile 0'dan 1,5 × debiye nokta nokta performans eğrisi. Katsayıları KentOS vermez. Yalnız okur. \
                  Uyarılar: culvert_overtopped ve okumanın uyarıları. Retler: not_a_road_project, unknown_culvert, invalid_culvert_hydraulics, invalid_culvert."
            .into(),
        aliases: vec!["menfezhidrolik".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kutu menfez, yolu savak sayarak".into(),
            input: json!({ "culvert": "m-1", "flow": 12.0, "inlet": "boxWingwall30To75", "entranceLoss": 0.4, "weir": { "cd": 1.66, "length": 60.0 }, "curve": 25 }),
            output: None,
        }],
        ..types::of(crate::ROAD_CULVERTS_HYDRAULICS)
    }
}

pub(super) fn road_culverts_closure() -> CommandDescriptor {
    CommandDescriptor {
        title: "Taşkında yol kapanması".into(),
        summary: "Bir taşkının hidrografını (saat, m³/s; noktalar arası doğrusal) menfezden ve savak sayılan yoldan geçirir (road.culverts.hydraulics'in inlet, entranceLoss, roughness, tailwater ve weir'i): yolun kaç saat su altında kaldığını, küçük binek, büyük binek ve büyük 4×4 araçlara (Shand 2011) ve H2–H6 tehlike sınıflarında kaç saat kapalı olduğunu, eşik debileri ve saat aralıklarıyla verir. range ile debi çarpanı ve Cd aralığında en kısa ve en uzun süreler (köşelerde kesin). Katsayıları ve hidrografı KentOS vermez. Yalnız okur. \
                  Uyarılar: culvert_overtopped, culvert_road_closed ve okumanın uyarıları. Retler: not_a_road_project, unknown_culvert, invalid_culvert_hydraulics, invalid_culvert."
            .into(),
        aliases: vec!["yolkapanma".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Üçgen hidrograf, debi ±%20".into(),
            input: json!({ "culvert": "m-1", "hydrograph": [{ "time": 0.0, "flow": 0.0 }, { "time": 3.0, "flow": 60.0 }, { "time": 12.0, "flow": 0.0 }], "inlet": "boxWingwall30To75", "entranceLoss": 0.4, "weir": { "cd": 1.66, "length": 60.0 }, "range": { "flowLow": 0.8, "flowHigh": 1.2, "cdLow": 1.5, "cdHigh": 1.8 } }),
            output: None,
        }],
        ..types::of(crate::ROAD_CULVERTS_CLOSURE)
    }
}

pub(super) fn road_drainage_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Drenajı sorgula".into(),
        summary: "Bir arazi yüzeyinde (surface: kimliği ya da adı) suyun nereden aktığını ve nerede durduğunu okur; hiçbir şey yazmaz. ponds (minDepth m): göletler, kenardan öncelikli taşkınla; dip, taşma seviyesi ve taştığı köşe, derinlik, su alanı ve hacmi. drops: verilen noktalardan su damlası (üçgenlerde en dik iniş, vadide kenar boyunca), yolu, son yeri, boyu, bitişi (lowPoint, flat, edge, outside). catchment: boşaltım noktasının (at ya da culvert: menfezin girişi) havzası, cell aralıklı ızgaranın hücrelerinden su damlası radius eriminden geçenler; hücre sayısı, alan (ızgaranın çözünürlüğünde), dış hatları, en uzak hücreden akış yolu, boyu, düşüsü, ortalama eğimi; runoff (C) ve intensity (mm/sa) ile Rasyonel en yüksek debi Q = C·i·A/3,6; culvert ile menfezin dolu akış kapasitesi (Manning: menfezin eğimi ve pürüzlülüğü, her boru ya da göz) ve debinin kapasiteye oranı. Değerler kullanıcının: KentOS C, i, aralık ya da erim vermez. \
                  Uyarılar: drainage_catchment_empty, culvert_no_roughness, culvert_over_capacity. Retler: not_a_road_project, invalid_drainage, unknown_terrain, unknown_culvert, terrain_unbuildable, invalid_culvert."
            .into(),
        aliases: vec!["drenaj".into(), "havza".into(), "sudamlasi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Menfezin havzası ve kapasitesi".into(),
            input: json!({ "surface": "Mevcut zemin", "ponds": { "minDepth": 0.1 },
                "catchment": { "culvert": "m-1", "cell": 5.0, "radius": 3.0, "runoff": 0.6, "intensity": 90.0 } }),
            output: None,
        }],
        ..types::of(crate::ROAD_DRAINAGE_QUERY)
    }
}

pub(super) fn road_drainage_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Drenajı çiz".into(),
        summary: "Bir drenaj sorusunun (query: road.drainage.query'nin girdisi) havzasını ve göletlerini katmana çizer: havzanın dış hatları kapalı çoklu çizgi, akış yolu 3B çoklu çizgi, her göletin dibi kotlu nokta; labels ile boşaltım noktasında havzanın alanı (ha) ve debisi, göletin derinliği. Tek geri alma adımı “Drenaj çiz”. \
                  Uyarılar: sorgunun, layer_hidden. Retler: sorgunun, drainage_nothing, katmanın retleri, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["drenajciz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Havza yazısıyla".into(),
            input: json!({ "query": { "surface": "t-1", "catchment": { "at": [120.0, 80.0], "cell": 5.0, "radius": 3.0 } },
                "layerId": "drenaj", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_DRAINAGE_DRAW)
    }
}

pub(super) fn road_platforms_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Platformu düzenle".into(),
        summary: "Yol projesinin platformunu (platform: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Platform kapalı bir sınırın (corners: köşeler, her iki yönde de) içindeki düzlemdir: base taban noktası (x, y, z), grade eğimi (oran, 0,02 %2'dir), direction yükseldiği yön (derece, +x'ten saat yönü tersine). Kazı (cut) ve dolgu (fill) şevi yatay bölü düşey; step kenar boyunca şev çizgilerinin aralığı, fan dışbükey köşedeki yelpazenin en geniş açısı (derece, en çok 90), reach şevin en uzun erimi; surface tesviye edildiği arazi yüzeyi. Değerler kullanıcının: KentOS öntanımlı şev, aralık ya da erim vermez. \
                  Yeni platformun kimliği verilen ya da ilk boş p-n. Kendini kesen ya da aynı yerde iki köşesi olan sınır reddedilir. Tek geri alma adımı “Platform”. Retler: not_a_road_project, unknown_platform, unknown_terrain, invalid_platform, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["platform".into(), "tesviye".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Mevcut zemin üstünde 40 × 30 m platform".into(),
            input: json!({ "operation": "set", "name": "Depo platformu",
                "corners": [[100.0, 100.0], [140.0, 100.0], [140.0, 130.0], [100.0, 130.0]],
                "base": [100.0, 100.0, 112.5], "grade": 0.01, "direction": 90.0,
                "cut": 1.5, "fill": 2.0, "step": 5.0, "fan": 15.0, "reach": 100.0, "surface": "Mevcut zemin" }),
            output: None,
        }],
        ..types::of(crate::ROAD_PLATFORMS_EDIT)
    }
}

pub(super) fn road_platforms_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Platformu sorgula".into(),
        summary: "Yol projesinin platformlarını bugün tesviye eder; hiçbir şey yazmaz. Her biri için sınırı (saat yönü tersine, kotlarıyla), şev çizgileri (başı, araziyle buluştuğu yer, yanı: cut, fill ya da open; köşesi), günışığı halkası, açık çizgi sayısı, platformun ve ayak izinin plan alanı, araziye karşı kazı ve dolgu (m³) ve alanları. Açık çizgi varsa ayak izi ve hacim yok, why nedenini söyler. balance (tek platformla: low, high öteleme aralığı m, tolerance m³) kazı ile dolguyu ikiye bölmeyle eşitleyen ötelemeyi ve tabanın kotunu verir, yazmaz; adım sayısı ve yakınsayıp yakınsamadığıyla. \
                  Uyarılar: platform_open, platform_no_balance. Retler: not_a_road_project, unknown_platform, invalid_platform."
            .into(),
        aliases: vec!["platformsor".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Platformu dengele".into(),
            input: json!({ "platform": "p-1", "balance": { "low": -5.0, "high": 5.0, "tolerance": 1.0 } }),
            output: None,
        }],
        ..types::of(crate::ROAD_PLATFORMS_QUERY)
    }
}

pub(super) fn road_platforms_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Platform çiz".into(),
        summary: "Platformu planda layerId katmanına çizer: sınırı ve günışığı çizgisi kotlu kapalı çoklu çizgi, her şev çizgisi bir çizgi; labels ile ortasında tabanın kotu, kazı ve dolgu. Açık çizgiler ve (açık çizgi varken) günışığı çizgisi çizilmez. Tek geri alma adımı “Platform çiz”; yol çizimlerinin kaydına girer. \
                  Uyarılar: layer_hidden, platform_open. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_platform, invalid_platform, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["platformciz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Platform yazısıyla".into(),
            input: json!({ "platform": "p-1", "layerId": "platform", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_PLATFORMS_DRAW)
    }
}

pub(super) fn road_walls_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "İstinat duvarını düzenle".into(),
        summary: "Yol projesinin istinat duvarını (wall: kimliği ya da adı; yoksa yeni) yazar, koridoruna yeniden bağlar ya da kaldırır. Duvar bir koridorun (corridor) bir yanında (side: left ya da right) from ile to km'leri (aksın istasyonları) arasında yolun şev başında şevin yerine duran konsol duvardır; step her kaç metrede okunduğu (aralığın uçları da). shape: top gövdenin üst kalınlığı, batter gövdenin metrede genişlemesi (arka yüzün eğimi), footing temelin genişliği, base kalınlığı, toe yüzün önüne taşan temel, cover temelin üstündeki zemin, above yol kenarı ile zeminin yükseğinin üstünde kalan (korkuluk payı). Her km'de duvarın üstü yol kenarı ile yüzün altındaki zeminin yükseği artı above, temelin üstü alçağı eksi cover. highest istenen en yüksek gövde (aşılırsa uyarı), material tipli öznitelik. Ölçüler projenin; KentOS öntanımlı ölçü vermez. null highest ve material'ı kaldırır. \
                  Yeni duvarın kimliği verilen ya da ilk boş d-n; rebind koridorun bugünkü sürümünü alır. Tek geri alma adımı “İstinat duvarı”. Retler: not_a_road_project, unknown_retaining_wall, unknown_corridor, invalid_retaining_wall, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["istinat".into(), "retainingwall".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ana koridorun sağında 100 m duvar".into(),
            input: json!({ "operation": "set", "name": "Sağ istinat", "corridor": "Ana koridor", "side": "right",
                "from": 300.0, "to": 400.0, "step": 10.0,
                "shape": { "top": 0.3, "batter": 0.1, "footing": 2.4, "base": 0.5, "toe": 0.6, "cover": 0.6, "above": 0.9 },
                "highest": 6.0 }),
            output: None,
        }],
        ..types::of(crate::ROAD_WALLS_EDIT)
    }
}

pub(super) fn road_walls_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "İstinat duvarını sorgula".into(),
        summary: "Yol projesinin istinat duvarlarını bugün okur; hiçbir şey yazmaz. Her biri için her km'de (rows) km yazısı, yüzün ötelemesi (sağa artı) ve plandaki yeri, yol kenarının ve altındaki zeminin kotu, gövdenin üstü, temelin üstü, gövde yüksekliği, kesitin beton alanı ve dolgu tutup tutmadığı; boyunca yüz boyunca plan boyu, gövde yüzü alanı, beton hacmi (ortalama alan), en yüksek gövde ve km'si. Okunamayan duvar listede boy 0 ile gelir; tek sorulursa invalid_retaining_wall. \
                  Uyarılar: retaining_wall_stale, retaining_wall_high ve koridorun kendi uyarıları. Retler: not_a_road_project, unknown_retaining_wall, invalid_retaining_wall."
            .into(),
        aliases: vec!["istinatsor".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün istinat duvarları".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::ROAD_WALLS_QUERY)
    }
}

pub(super) fn road_walls_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "İstinat duvarı çiz".into(),
        summary: "İstinat duvarını planda layerId katmanına çizer: km'lerdeki yüz yerlerinden geçen açık çoklu çizgi ve temelin ön ve arka kenarlarıyla kapalı dış çizgisi; labels ile ortasında km aralığı ve en yüksek gövde. Tek geri alma adımı “İstinat duvarı çiz”. \
                  Uyarılar: layer_hidden ve okumanın uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_retaining_wall, invalid_retaining_wall, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["istinatciz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Duvar yazısıyla".into(),
            input: json!({ "wall": "d-1", "layerId": "duvar", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_WALLS_DRAW)
    }
}
