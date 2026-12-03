//! The catalog's descriptors of terrain surfaces: making, editing, reading and analysing them, and the LandXML
//! they come from.

use super::*;
use serde_json::json;

// KentOS Yol's terrain surfaces (plan/road.md Y2.3, docs/adr/0900 §11), held together by
// fixtures/commands/v1/road.terrains.{create,edit,query}.json.
pub(super) fn road_terrains_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Arazi yüzeyi oluştur".into(),
        summary: "Yol projesinde (cadWork road) çizimin noktalarından ve kırık hatlarından kısıtlı Delaunay üçgenleriyle (kentos.cdt/1) bir arazi yüzeyi kurar ve tanımını projenin yol ayarlarına sona yazar, kabul edilmiş olarak (built: kaynaklarının özeti). \
                  Kaynaklar: points ve breaklines için katman ya da grup kimlikleri (layers; grubun bütün katmanları) ve nesne kimlikleri (uids). Nokta nesnesinin kotlu yerleri nokta olur; çizginin, çoklu çizginin ve alanın her köşesi kotlu yolu kırık hattır (alanın halkaları kapalı). boundary ve voids düz kenarlı bir alanın ya da kapalı çoklu çizginin kimliğidir; köşeleri yüzeyin kotunu alır. tolerance aynı yerdeki iki kaydın tek köşe olacağı kot farkı (m, varsayılan 0,001), maxEdge dış kenarı bundan uzun dış üçgenlerin atılacağı uzunluk (m). \
                  Üçgenler kaydedilmez: yüzey her açılışta kaynaklarından yeniden kurulur. Kullanılamayan her kaynak (çizimde yok, kotu yok, kotu eksik: Z'li ve Z'siz köşe bir arada, yaylı kenar, türü uymuyor, kapalı değil) terrain_source_left uyarısıdır; yüzey onsuz kurulur. Kurulamayan yüzey (çok az nokta, bir yerde iki kot, kesişen kırık hatlar, noktaların dışında sınır) terrain_unbuildable ile reddedilir, ileti yeri söyler. \
                  id verilmezse t-1, t-2 … ilk boş olanıdır; kimlik ve ad (büyük küçük harf ayrımsız) projede tektir. Proje ayarıdır: çizimi kirli yapar, geri alma adımı değildir. Retler: not_a_road_project, invalid_terrain, invalid_revision, revision_conflict, terrain_unbuildable."
            .into(),
        aliases: vec!["yuzeyolustur".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Zemin katmanının noktalarından, eksen kırık hattıyla, parsel sınırında mevcut zemin".into(),
            input: json!({
                "name": "Mevcut zemin",
                "points": { "layers": ["zemin"] },
                "breaklines": { "layers": ["kirik"] },
                "boundary": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e17",
                "maxEdge": 60.0
            }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_CREATE)
    }
}

pub(super) fn road_terrains_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Arazi yüzeyini düzenle".into(),
        summary: "Yol projesinin bir arazi yüzeyini düzenler. set: surface tanımı aynı kimlikli yüzeyin yerini alır (built verilmez; yüzey son kabul edildiği özeti korur, tanımı değişen yüzey kabul edilene dek eskidir). \
                  accept: id'li yüzey kaynaklarından yeniden kurulur ve kabul edilir (built kaynakların bugünkü özeti olur); kurulamıyorsa terrain_unbuildable. remove: id'li yüzey kalkar. \
                  Cevap projenin yüzeyleri ve (set ve accept'te) yüzeyin bugünkü durumudur: current, stale, new ya da unbuildable, özeti, kullanılamayan kaynakları ve ölçüleri. Proje ayarıdır, geri alma adımı değildir. \
                  Retler: not_a_road_project, no_terrain, no_id, invalid_terrain, invalid_revision, revision_conflict, unknown_terrain, terrain_unbuildable."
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
                title: "Kaynakları değişen yüzeyi yeniden kabul et".into(),
                input: json!({ "operation": "accept", "id": "t-1" }),
                output: None,
            },
            CommandExample {
                title: "Yüzeyi sil".into(),
                input: json!({ "operation": "remove", "id": "t-1" }),
                output: None,
            },
        ],
        ..types::of(crate::ROAD_TERRAINS_EDIT)
    }
}

pub(super) fn road_terrains_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Arazi yüzeyini sorgula".into(),
        summary: "Yol projesinin arazi yüzeylerini kaynaklarından bugün kurulduğu gibi verir; hiçbir şey yazmaz. Her yüzeyin durumu (current: son kabul edildiği kaynaklarla aynı; stale: kaynakları ya da tanımı değişti; new: hiç kabul edilmedi; unbuildable: kurulamıyor, problem nedenini ve yerini söyler), kaynaklarının özeti, kullanılamayan kaynakları ve ölçüleri (köşe, üçgen, kısıt kenarı, plan alanı m², en düşük ve en yüksek kot, birleşen, bölünen, kırpılan). \
                  surface (kimlik ya da ad) verilince yalnız o yüzey; at yerlerin kotları (inside, outside, void; dışarıda ve boşlukta kot yok, dışa uzatılmaz), along iki ya da daha çok yerli hattın kesiti: hattın köşeleri ve üçgen kenarlarını kestiği her yer, başından uzaklığı (station), kotu, ve önceki yerden bu yere hattın yüzeyin dışında kalıp kalmadığı (gap). Kot ve kesit üçgenin düzleminde okunur (interpolation: linear); yer tek bir üçgenin içindeyse kot o üçgenin köşelerini (corners: x, y, z; x'e sonra y'ye göre), en uzun plan kenarını (longest) ve en yakın köşeye plan uzaklığını (corner) da verir; kenarda ve köşede iki düzlem buluşur, verilmez. Kaynak sürümü yüzeyin özetidir (digest). \
                  Retler: not_a_road_project, unknown_terrain, no_terrain, invalid_places."
            .into(),
        aliases: vec!["kotsor".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Projenin yüzeyleri ve durumları".into(),
                input: json!({}),
                output: None,
            },
            CommandExample {
                title: "Bir yerin kotu ve bir hattın kesiti".into(),
                input: json!({ "surface": "Mevcut zemin", "at": [[20.0, 15.0]], "along": [[0.0, 10.0], [40.0, 20.0]] }),
                output: None,
            },
        ],
        ..types::of(crate::ROAD_TERRAINS_QUERY)
    }
}

pub(super) fn road_terrains_contours() -> CommandDescriptor {
    CommandDescriptor {
        title: "Eş yükselti eğrileri".into(),
        summary: "Yol projesinin bir arazi yüzeyinin (surface: kimliği ya da adı) eş yükselti eğrilerini bir katmana 3B çoklu çizgi olarak yazar: base'ten (yoksa 0) her interval metrede (m) bir düzey, base'ten sayılan her majorEvery'inci düzey (yoksa 5, 0: hiçbiri) kalın ana eğri. \
                  Düzey bir üçgenin köşeleri iki yanında olan kenarını keser (düzeydeki köşe üstte sayılır: köşeden geçen eğri bir kez çizilir); kesişim kenarın kendi doğrusundan, iki üçgende aynı yerde; parçalar kenarlarından zincirlenir, kapanan eğri kapalı çoklu çizgidir. Eğriler düzeye, sonra ilk yerlerine göre sıralıdır; açık eğri küçük ucundan, kapalı eğri en küçük yerinden başlar. \
                  Tek geri alma adımı “Eş yükselti eğrileri”. Retler: not_a_road_project, invalid_contours, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, unknown_terrain, terrain_unbuildable, no_contours."
            .into(),
        aliases: vec!["esyukselti".into(), "contours".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Mevcut zeminin 0,5 m'lik eğrileri, her 2 m'de bir ana eğri".into(),
            input: json!({ "surface": "Mevcut zemin", "interval": 0.5, "majorEvery": 4, "layerId": "esyukselti" }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_CONTOURS)
    }
}

// Pafta eş yükselti eğrileri (plan/map-cad.md MAP-14, docs/adr/1820, 2320, 2720, 3120).
pub(super) fn road_terrains_sheet_contours() -> CommandDescriptor {
    CommandDescriptor {
        title: "Pafta eş yükselti eğrileri".into(),
        summary: "Bir yüzeyin eş yükselti eğrilerini paftaya BÖHHBÜY m. 78(1)(c)–(ğ) ve Ek-3 0001–0005'e göre çizer; değerler kural paketinindir (rules; ilk değer bohhbuy-2018-m78): aralık ölçekten (c: 1/500 ve 1/1000 1 m, 1/2000 2 m, 1/5000 5 m; interval ile değişir), her beşinci eğri kalın 0,25 mm, öbürleri 0,13 mm (d). \
                  (e) Bir üçgende eğri arası paftada 2 mm'den azsa yalnız kalın eğriler, 20 mm'yi aşıyorsa yarım aralıkta kesik yardımcı eğri çizilir (steep, auxiliary). (f) Kalın eğrilere her 200 mm'de bir eğrinin kotu yazılır: 1,4 mm, eğri boyunca, üstü artan eğime dönük, kutusu maskeli (eğri bölünmez; labels). (g) Detay katmanlarının (details) kapalı nesnelerinin (bina, alan olarak çizilmiş yol ve dere, şev sınırı) içinden eğri geçmez; kalan uzunluk cut. (ğ) İstenirse (spots) tepe ve çukur kotları: en içteki kapalı kalın ya da ara eğrinin içindeki en yüksek (alçak) yüzey köşesi, detayın içindeki köşe sayılmaz, kotu dm'ye kadar kot noktası yazısıyla (paketin spotHeight'ı, Ek-3 0004); istenirse (slopes: top ve bottom katmanları) şevlerin üst ve dip çizgilerindeki çizgi ve çoklu çizgilerin köşeleri, kotları yüzeyden, aynı yazıyla; yüzeyin dışındaki köşe sayılır, yazılmaz; istenirse (points: nokta katmanları) ölçmecinin seçtiği noktalar: kendi ölçülmüş kotu varsa o (yüzeyinki surface'ta, en büyük fark notta), yoksa yüzeyden; yalnız kot yazısı yazılır, nokta ölçmecinindir; kotsuz ve yüzeyin dışındaki nokta sayılır. Kendi kotu olan, yüzeyde ve yüzeyin köşesi olmayan seçilen noktalarda ölçülen kotla yüzeyin kotu arasındaki farkların karesel ortalaması paketin sınırıyla (sectionCheck: m. 93(1)(c)'nin 1,5 · KOH_Z'si, KOH_Z m. 91(2)'den ölçeğe göre) karşılaştırılır (check); aşarsa uyarı section_check_exceeded. \
                  İstenirse (builtUp: areas, roads; m. 63(2)) yerleşik alan ve yollarda paftada yaklaşık her heightEvery mm'de (paket: 20 mm) bir kot: yol çizgisi boyunca başından yarım aralıkta başlayarak, sonra aralığın ızgarasında yerleşik alanın içinde, detayın dışında ve başka bir kota yarım aralıktan uzakta; kotlar yüzeyden. Izgara origin'den (yoksa koordinat başlangıcı) başlar, rotation kadar döner (radyan, doğudan saat yönü tersine; yoksa 0): yönetmelik ikisini de vermez, ölçmecinindir. \
                  3B çoklu çizgi ve yazı olarak tek geri alma adımı “Pafta eş yükselti eğrileri”. Çizim projenin ağacında yüzeyin ve okuduğu katmanların (detay, şev, seçilen nokta, yerleşik alan, yol) damgasıyla tutulur: biri değişince eskir, road.project.rebuild (ya da açıksa kendiliğinden) yeniden üretir. Yardımcı eğriler paketin desenini (auxiliaryPattern; Ek-3 0003: kâğıtta 5 mm çizgi, 1 mm boşluk) “Yardımcı eğri (paket)” proje çizgi tipi olarak alır: tip projede yoksa eklenir (proje ayarıdır, geri almada kalır), varsa projedeki kullanılır; cevabın pattern'ı adını söyler. Retler: not_a_road_project, invalid_contours, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, unknown_terrain, terrain_unbuildable, no_contours."
            .into(),
        aliases: vec!["paftaegrileri".into(), "esyukseltipafta".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Mevcut zeminin 1/1000 pafta eğrileri, binalar kesilerek".into(),
            input: json!({ "surface": "Mevcut zemin", "layerId": "esyukselti", "scale": 1000, "details": ["bina"] }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_SHEET_CONTOURS)
    }
}

// Kesit kontrolü (plan/map-cad.md MAP-14, docs/adr/5120).
pub(super) fn road_terrains_sectioncheck() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kesit kontrolü".into(),
        summary: "Paftanın eş yükselti eğrilerini BÖHHBÜY m. 93(1)'in kesit kontrolüyle denetler: kesit yüksekliği bilinen iki kontrol noktası arasındaki doğrudur (from, to; kendi kotu olan noktalar). Kesit noktaları (points; nivelmanla kotu taşınmış, kendi kotu olan noktalar) kesite izdüşümüyle okunur: başlangıçtan uzaklık ve kesitten uzaklık; corridor verilirse ondan uzak nokta offLine, kesitin uçlarının dışına düşen outside sayılır. \
                  Eğri katmanlarındaki (contours) her köşesi aynı kotta olan çoklu çizgiler kesitle kesiştirilir (yay kirişiyle; kotu tek olmayan çizgi sayılır, okunmaz); noktanın eğrilerden kotu önündeki ve ardındaki en yakın kesişimin kotları arasında doğrusal enterpolasyondur (bir yanında kesişim yoksa noContour). \
                  Ölçülen − eğriden farkların karesel ortalaması paketin sınırıyla karşılaştırılır (sectionCheck: KOH_Z m. 91(2)'den ölçeğe göre, sınır 1,5 · KOH_Z, m. 93(1)(c)); kesitin komşu iki yeri (uçlar ve kesitteki noktalar) paketin aralığından (spacing, m. 93(1)(b): 20 m) uzaksa gaps. Uyarılar section_check_exceeded, section_spacing_exceeded. Salt okunur. Uygunluk ya da kurum kabulü söylenmez. \
                  Retler: invalid_uid, entity_not_found, not_a_height_point (from, to, points[i]), invalid_input (iki uç aynı yerde, nokta yok, nokta iki kez ya da uç olarak, corridor 0'dan büyük değil), layer_not_found (contours), invalid_contours (ölçek 0, paket kesit sınırı vermiyor)."
            .into(),
        aliases: vec!["kesitkontrolu".into(), "sectioncheck".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "İki kontrol noktası arasında 1/1000 kesit".into(),
            input: json!({
                "from": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11",
                "to": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e12",
                "points": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e13", "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e14"],
                "contours": ["esyukselti"],
                "scale": 1000
            }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_SECTIONCHECK)
    }
}

// Sıfır hattı (plan/map-cad.md MAP-15, docs/adr/1620).
pub(super) fn road_terrains_zeroline() -> CommandDescriptor {
    CommandDescriptor {
        title: "Sıfır hattı".into(),
        summary: "İki arazi yüzeyinin kazı-dolgu sınırını (base: taban, comparison: karşılaştırma; kimlik ya da ad) bir katmana (layerId) 3B çoklu çizgi olarak yazar: karşılaştırmanın planında farkın (karşılaştırma − taban) sıfır olduğu çizgiler, tabanın kotuyla. \
                  Örtüşmenin her parçasında fark doğrusaldır: sıfır kümesi kestiği kenarlar arasında bir parçadır (sıfırdaki köşe bir kez sayılır); parçalar uçlarından birleştirilir (10⁻⁹ m), üç ya da daha çok parçanın buluştuğu köşe çizgileri ayırır; komşularıyla doğrudaş köşe (10⁻¹² oranında) atılır. Her çizgi en küçük yerinden (x, sonra y) başlar ve buna göre sıralıdır. İki yüzeyin çakıştığı alan (coincident) çizilmez, söylenir. Çizim projenin ağacında iki yüzeyin damgasıyla tutulur: yüzeylerden biri değişince eskir, road.project.rebuild (ya da açıksa kendiliğinden) yeniden üretir. \
                  Harita ve Yol projelerinde. Tek geri alma adımı “Sıfır hattı”. Retler: not_a_road_project, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, unknown_terrain, invalid_analysis, terrain_unbuildable, no_zero_line."
            .into(),
        aliases: vec!["sifirhatti".into(), "kazidolgusiniri".into(), "zeroline".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Tasarım yüzeyinin mevcut zeminle sıfır hattı".into(),
            input: json!({ "base": "Mevcut zemin", "comparison": "Tasarım", "layerId": "sifir-hatti" }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_ZEROLINE)
    }
}

// Kazı ve dolgu bölgeleri (plan/map-cad.md MAP-15, docs/adr/1840).
pub(super) fn road_terrains_cutfill() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kazı ve dolgu bölgeleri".into(),
        summary: "İki arazi yüzeyinin kazı ve dolgu bölgelerini (base: taban, comparison: karşılaştırma; kimlik ya da ad) bir katmana (layerId) yazar: karşılaştırmanın tabanın altında kaldığı yer kazı, üstünde kaldığı yer dolgu; her bölge aynı halkalarla bir düz tarama (dolgusu) ve bir delikli kapalı alandır (verisi). \
                  Örtüşmenin her parçasında fark (karşılaştırma − taban) doğrusaldır; parça sıfırda ve interval verilirse onun katlarında kesilir (bant k: [k·interval, (k+1)·interval); bantsız: bir kazı, bir dolgu bandı), bir bandın parçaları çekirdeğin alan cebiriyle (1 µm) bölgelere birleşir. Her bölgenin alanı ve hacmi parçalarının toplamıdır; kazı ve dolgu hacimleri road.terrains.compare'in kesin TIN–TIN hacimleridir. \
                  İkisi de öznitelikleriyle (Tür, Alan, Hacim, bantta alt ve üst sınır, yüzeylerin adları) yazılır; kazı kırmızı, dolgu mavi, derin bandın taraması daha az saydam. İki yüzeyin çakıştığı alan (coincident) bölge olmaz, söylenir. Çizim iki yüzeyin damgasıyla tutulur: biri değişince eskir, road.project.rebuild yeniden çizer. \
                  labels: her bölgenin türü ve hacmi içinde (çekirdeğin iç noktası, GEOS'un kuralı), projenin yazı yüksekliğiyle; table: bölgelerin yanında miktar tablosu (bölgeler, kazı, dolgu ve net toplam; iki ondalık), projenin tablo yüksekliğiyle. \
                  sections: road.terrains.compare'inki gibi bir aks boyunca kesitler (axis, interval, left, right, corners, formula, start: aksın başlangıç kilometresi); her kesit bir çizgi, solda kilometresi (k+mmm.cc), sağda kazı ve dolgu alanı, kesit boyunca okunur yönde; table ile kübaj cetveli (Km, Ara uzaklık, alanlar, hacimler, kümülatif hacimler). materials: malzeme bölgeleri (zones), her birinin içine adı ve kazı, dolgu hacmi; table ile malzeme tablosu. Aksın ve sınırların katmanları çizimin kaynağıdır. \
                  Her bölgenin en derin yeri ve derinliği cevapta (deepest, depth): parçalarının köşelerinden farkın mutlak değeri en büyük olanı, 1 nm içinde eşitlerden en batıdaki, sonra en güneydeki; depths: bu yerlere nokta ve yanına “derinlik 1.85 m” (dolguda “yükseklik”) yazısı. \
                  Harita ve Yol projelerinde. Tek geri alma adımı “Kazı ve dolgu bölgeleri”. Retler: not_a_road_project, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, invalid_analysis, unknown_terrain, entity_not_found, terrain_unbuildable, no_cut_fill. Uyarılar: layer_hidden, compare_uncovered (malzeme iki yüzeyin dışına taşar)."
            .into(),
        aliases: vec!["kazidolgu".into(), "kazidolguharitasi".into(), "cutfill".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Tasarım yüzeyinin mevcut zeminle 1 m'lik kazı-dolgu haritası".into(),
            input: json!({ "base": "Mevcut zemin", "comparison": "Tasarım", "layerId": "kazi-dolgu", "interval": 1.0 }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_CUTFILL)
    }
}

pub(super) fn file_import_landxml() -> CommandDescriptor {
    CommandDescriptor {
        title: "LandXML al".into(),
        summary: "Bir LandXML dosyasının TIN yüzeyini yol projesine alır (surface: dosyadaki adı; yoksa ilki): noktaları (P, “kuzey doğu kot”) nokta, kırık hatları 3B çoklu çizgi, ilk dış sınırı ve boşlukları alan olarak bir katmana (layerId) tek geri alma adımında “LandXML al”; sonra bunlardan bir arazi yüzeyi tanımlar ve kabul eder (road.terrains.create'in tanımı, name: adı; proje ayarı). \
                  Koordinatlar dosyanın birimiyle (Units linearUnit: meter, foot, USSurveyFoot …) metreye çevrilir. Dosyanın üçgenleri (Faces) saklanmaz: yüzey kentos.cdt/1 ile noktalardan ve kırık hatlardan yeniden kurulur; cevabın differs'i dosyanın yok sayılmayan üçgenlerinin ağırlık merkezlerinde iki yüzeyin en büyük kot farkıdır. Kurulamayan yüzey hiçbir şey almaz. \
                  Uyarılar: landxml_left (olmayan noktayı anan üçgen, iki kez yazılmış nokta kimliği, ikinci dış sınır). Retler: not_a_road_project, file_not_found, import_unreadable, landxml_no_surface, layer_not_found, not_a_layer, layer_locked, invalid_terrain, invalid_revision, revision_conflict, terrain_unbuildable."
            .into(),
        aliases: vec!["landxml".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Mevcut zemin yüzeyini zemin katmanına al".into(),
            input: json!({ "path": "/proje/zemin.xml", "layerId": "zemin", "name": "Mevcut zemin" }),
            output: None,
        }],
        ..types::of(crate::FILE_IMPORT_LANDXML)
    }
}

pub(super) fn road_terrains_analysis() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yüzeyi analiz et".into(),
        summary: "Bir arazi yüzeyinin (surface: kimliği ya da adı) analizini okur; hiçbir şey yazmaz. elevations (m), slopes (yüzde) ve aspects (derece, kuzeyden saat yönünde) aralık sınırlarıyla her aralığın plan ve 3B alanı (kotta üçgenler seviyelerle kırpılır, eğim ve bakıda üçgen bütünüyle aralığına girer; aralık [bᵢ, bᵢ₊₁), sonuncusu kapalı), aralık dışı ve (bakıda) düz alan; pieces ile aralığın parçaları plan çokgeni. roughness: vektör pürüzlülük ölçüsü (VRM, 0 düz, 1'e doğru pürüzlü) köşelerde, ortalaması ve en büyüğü. grid (m): yüzeyden örneklenen rasterde Horn yöntemiyle eğimin üçgenlerinkinden farkı (ortalama, mutlak ortalama, en büyük ve yeri). Aralıklar ve hücre kullanıcının; KentOS değer vermez. \
                  Retler: not_a_road_project, invalid_analysis, unknown_terrain, terrain_unbuildable."
            .into(),
        aliases: vec!["yuzeyanalizi".into(), "egimanalizi".into(), "bakianalizi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Eğim aralıkları ve pürüzlülük".into(),
            input: json!({ "surface": "Mevcut zemin", "slopes": [0.0, 2.0, 5.0, 10.0, 30.0, 100.0], "roughness": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_ANALYSIS)
    }
}

pub(super) fn road_terrains_compare() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yüzeyleri karşılaştır".into(),
        summary: "İki arazi yüzeyinin farkını okur; hiçbir şey yazmaz. comparison yüzeyinin base yüzeyinden farkı d = z_karşılaştırma − z_taban, karşılaştırmanın planında: iki yüzeyin üçgenleri üst üste kırpılır, her parçada d doğrusal, hacim kesin. Kazı (karşılaştırma tabanın altında) ve dolgu hacmi, net (dolgu − kazı), alanları, iki yüzeyin örttüğü alan ve tabanın dışında kalan alan; en küçük ve en büyük fark ve yeri; ranges (m) ile farkın aralıklarının plan alanı ve aralık dışı. \
                  Malzeme bölgeleri (zones): her biri bir malzemenin yeri olan kapalı nesne (düz kenarlı tek parçalı kapalı çoklu çizgi ya da alan, delikli olabilir), adı ve kendi kazı/dolgu katsayıları (yoksa karşılaştırmanınki, o da yoksa 1); her bölgenin içinde kesin TIN–TIN farkı (alan, örtülen alan, kazı, dolgu, net, katsayılı), bölgelerin dışı (rest, karşılaştırmanın katsayılarıyla) ve malzemeye göre katsayılı toplam (zoned); bölgeler 1 mm²'den çok örtüşemez, ızgara yönteminde istenmez; iki yüzeyin dışına taşan bölge uyarıyla (compare_uncovered). \
                  Kesit yöntemi (method: sections): semti azimuth (derece, kuzeyden saat yönünde; yoksa 0) olan eksene dik paralel kesitler, karşılaştırmanın eksen boyunca ilk yerinden başlayıp interval (m) arayla, sonuncusu son yerinde; her kesitin kazı ve dolgu alanı iki yüzeyin ortak yerinde farkın kesin integralidir (fark sıfırında bölünür). Aks boyunca (axis): çizimdeki bir çizgi ya da tek parçalı açık çoklu çizgi (yaylar dahil), kesitler başından her interval'da ve sonunda (corners ile iç köşelerinde de), aksa dik (kurpta yarıçap doğrultusunda, köşede açıortaya dik), solda left, sağda right metre; boy aks boyunca; cevapta axis, length, her kesitin at'ı ve ends'i; semtle birlikte verilmez. Hacim ardışık iki kesit arasında ortalama alan L·(A₀ + A₁)/2 ya da formula: prismoidal ile ortadaki kesitle L/6·(A₀ + 4·Aₘ + A₁); kesin TIN–TIN exact'te yanında, plan alanları kesin TIN'in. Cevapta interval, azimuth, formula ve sections (uzaklık, kazı alanı, dolgu alanı). Retler (invalid_analysis): kesitte aralık yok ya da 0'dan büyük değil, semt [0, 360) dışında, kesitte fark aralığı ya da malzeme bölgesi, kesit yöntemi olmadan formül, 10 000'den çok kesit. \
                  Kotlar: iki yüzeyin kaynakları (çizimin kendi kotları projenin ayarındaki düşey sistemde, buluttan alınan zemin dosyasının söylediğinde) tek düşey sistemde gösterilmeli; biri bilinmiyorsa ret, assumeHeights: true ile aynı sayılır ve sonuç taslaktır (heights_assumed); bilinen iki ayrı sistem her durumda ret. Uyarılar: heights_assumed, compare_uncovered. Retler: not_a_road_project, invalid_analysis, unknown_terrain, entity_not_found, unproven_heights, terrain_unbuildable."
            .into(),
        aliases: vec!["yuzeyfarki".into(), "yuzeykarsilastir".into(), "tinhacim".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Ölçüm öncesi ve sonrası".into(),
            input: json!({ "base": "Mevcut zemin", "comparison": "Kazı sonrası", "ranges": [-2.0, -1.0, 0.0, 1.0, 2.0] }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_COMPARE)
    }
}

pub(super) fn road_terrains_quality() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ölçme kalitesini denetle".into(),
        summary: "Bir arazi yüzeyinin ölçme kalitesini okur; hiçbir şey değiştirmez, ham kayıtlar kalır. near (m): planda bundan yakın köşe çiftleri (aynı yerin iki ölçüsü), yerleri, uzaklıkları ve kot farkları. spikes (radius, limit m): kotu radius içindeki öbür köşelerin ortalamasından limit'ten çok ayrılan köşeler (sivri nokta), en çok ayrılan önce. gaps (m): bir kenarı bundan uzun üçgenler (seyrek ölçü), sayısı, alanı ve yüzeyin en uzun kenarı. checkpoints (layer ve uids: kotlu noktalar; classField ile sınıfları, ör. sert zemin ve bitkili): her noktanın yüzeye farkı (nokta − yüzey) ve her sınıfın ve hepsinin sayısı, yüzey dışı, ortalaması, standart sapması (n − 1), RMSE'si, en küçük ve en büyük farkı; tek RMSE değil, sınıf sınıf. Listeler en çok 1000, sayıları bütün. Sınırlar kullanıcının; KentOS değer vermez.  Her sınıfta RMSE'nin yanında sağlam ölçüler de verilir (Höhle ve Höhle 2009): RMSE'nin %95 aralığı (χ²), medyan, NMAD (1,4826 × medyandan mutlak sapmaların medyanı), |fark|'ın %68,3 ve %95 yüzdelikleri, çarpıklık ve basıklık, sınıfının medyanından 3 NMAD'den uzak noktalar (işaretlenir, çıkarılmaz; uyarı terrain_checkpoints_far); checkpoints.sigma (kontrol noktalarının kendi RMSE'si) verilirse birleşik hata √(RMSE² + σ²).\
                  Retler: not_a_road_project, invalid_analysis, unknown_terrain, terrain_unbuildable, layer_not_found, entity_not_found."
            .into(),
        aliases: vec!["olcmekalitesi".into(), "kontrolnoktasi".into(), "sivrinokta".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kontrol noktaları sınıflarıyla".into(),
            input: json!({ "surface": "Mevcut zemin", "near": 0.05, "spikes": { "radius": 5.0, "limit": 0.5 },
                "gaps": 30.0, "checkpoints": { "layer": "kontrol", "classField": "Sınıf" } }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_QUALITY)
    }
}

pub(super) fn road_terrains_repair() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yüzeyi onar".into(),
        summary: "Bir arazi yüzeyinden nokta kayıtlarını yerleriyle dışarıda bırakır (exclude: sivri nokta, iki kez ölçülen) ya da geri alır (restore); çizimin noktaları değişmez, kırık hattın köşesi dışarıda bırakılmaz, nokta kaydırılmaz. Plan önce farkı söyler (onarılmış eksi önceki, onarılmış planda): kazı ve dolgu hacmi, net, değişen alan, en büyük değişiklik ve yeri; köşe ve üçgen sayısı önce ve sonra. Tek geri alma adımı “Yüzeyi onar”; kabul edilmiş yüzey kabul edilmiş kalır. \
                  Retler: not_a_road_project, invalid_repair, unknown_terrain, repair_breakline, repair_not_a_point, terrain_unbuildable, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["yuzeyonar".into(), "noktadislama".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Sivri noktayı dışarıda bırak".into(),
            input: json!({ "surface": "Mevcut zemin", "exclude": [[401.838, 123.255]] }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_REPAIR)
    }
}

pub(super) fn road_terrains_coverage() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yüzeyin kapsamı".into(),
        summary: "Bir arazi yüzeyinin proje sınırını ne kadar örttüğünü okur; hiçbir şey yazmaz. Sınır (boundary) çizimin kapalı nesnesidir: düz kenarlı, tek parçalı kapalı çoklu çizgi ya da alan; alanın delikleri sayılmaz; yoksa yüzeyin kendisi. Her üçgen sınırın halkalarıyla kesin kırpılır. Planda kenarı longest'tan uzun üçgen ölçülmemiş, tahmin edilmiş sayılır: noktalar arasında çok geniş boşluğu geçer; longest kullanıcınındır. Cevap: yüzeyin alanı; sınırla sınırın alanı, örtülen, verisiz kalan, dışarıdaki, örtülen payı; örtülenin tahmin edilen kısmı, payı ve üçgen sayısı; içerideki en uzun kenar. \
                  Uyarılar: terrain_no_data. Retler: invalid_coverage, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found."
            .into(),
        aliases: vec!["yuzeykapsam".into(), "verisizalan".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Proje sınırında, 20 m'den uzun üçgen tahmin".into(),
            input: json!({ "surface": "Mevcut zemin", "boundary": "0192f5d0-7c3e-7d4a-9b1e-000000000124", "longest": 20.0 }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_COVERAGE)
    }
}

pub(super) fn road_terrains_low_confidence_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Düşük güvenli alanları çiz".into(),
        summary: "Bir arazi yüzeyinin tahmin edilen alanlarını, planda kenarı longest'tan uzun üçgenlerini, layerId katmanına kapalı çoklu çizgi olarak çizer: üçgenlerin dış çizgileri (yalnız bir seçili üçgenin kenarları), düz giden köşeleri atılmış; dış çizgi saat yönü tersine, delik saat yönünde. ASPRS'in düşük güvenli alan çokgenleridir; longest kullanıcınındır. outline ile yüzeyin kendi dış çizgisi de (verinin olduğu yer), labels ile her alanın alanı ortasında. Tek geri alma adımı “Düşük güvenli alanları çiz”. \
                  Uyarılar: layer_hidden. Retler: invalid_revision, revision_conflict, invalid_coverage, not_a_road_project, unknown_terrain, terrain_unbuildable, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["dusukguven".into(), "tahminalan".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "20 m'den uzun üçgenler, alanlarıyla".into(),
            input: json!({ "surface": "Mevcut zemin", "longest": 20.0, "layerId": "kapsam", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_LOW_CONFIDENCE_DRAW)
    }
}

pub(super) fn road_terrains_density() -> CommandDescriptor {
    CommandDescriptor {
        title: "Nokta yoğunluğu".into(),
        summary: "Bir arazi yüzeyinin köşelerini cell metrelik kare hücrelerde sayar; hiçbir şey yazmaz. Hücreler dünyanın başlangıcından cell'in katlarıdır, kenardaki nokta sağ ve üstteki hücrenindir. Merkezi sınırın (boundary: road.terrains.coverage'daki gibi kapalı nesne, alanın delikleri dışarıda) içinde ya da sınır yoksa yüzeyin üstünde olan hücre sayılır. USGS'nin yoğunluk ızgarası budur (hücre nominal nokta aralığının iki katı); cell, least ve share kullanıcınındır. least ile bundan az noktalı hücreler seyrektir; share (0–1) ile noktası olan hücrelerin payı istenene ulaşıyor mu söylenir. Cevap: ızgara (hücre, başlangıç, sütun ve satır), sayılan, noktalı ve boş hücreler, pay, seyrek hücreler, noktalar, alan, ortalama yoğunluk (nokta/m²), en kalabalık hücre, istenen pay tuttu mu. \
                  Uyarılar: terrain_density_short. Retler: invalid_point_density, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found, invalid_coverage."
            .into(),
        aliases: vec!["noktayogunlugu".into(), "yogunlukizgarasi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Proje sınırında 2 m hücre, 1'den az nokta seyrek".into(),
            input: json!({ "surface": "Mevcut zemin", "cell": 2.0, "boundary": "0192f5d0-7c3e-7d4a-9b1e-000000000124", "least": 1, "share": 0.9 }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_DENSITY)
    }
}

// Stok hacmi (plan/map-cad.md MAP-15, docs/adr/3140).
pub(super) fn road_terrains_stockpile() -> CommandDescriptor {
    CommandDescriptor {
        title: "Stok hacmi".into(),
        summary: "Bir yığının (stok) hacmini sınırından çizilen bir tabana göre ölçer; hiçbir şey yazmaz. Yüzey (surface) ve sınır (boundary: road.terrains.coverage'daki gibi düz kenarlı, tek parçalı kapalı nesne, alanın delikleri dışarıda) verilir. Taban (base): lowest, highest, average sınırın dış köşelerinin yüzeydeki kotlarının en alçağında, en yükseğinde ya da ortalamasında yatay düzlem; fit köşelere düşey farkların kareleri toplamı en küçük olan eğimli düzlem; triangulated köşelerin yüzeydeki kotlarıyla dış halkanın içinde üçgenlenmesi (yüzey çekirdeğinin kısıtlı Delaunay üçgenlemesi, her üçgen kendi düzlemi; dört köşe bir çemberdeyse notta söylenir); elevation verilen kotta (elevation) yatay düzlem. Tabanın üstü kazı (yığın), altı dolgudur; toplam ikisinin toplamı. \
                  Yüzeyin her üçgeni sınırın halkalarıyla (üçgenlenmiş tabanda bir de tabanın üçgenleriyle) kırpılır, farkın sıfır çizgisinde bölünür, doğrusal fark parçanın alanı ve birinci momentleriyle kesin tümlenir. Cevap: taban düzlemi (z = a·x + b·y + c; üçgenlenmiş tabanda onun yerine üçgenleri), köşelerin kotları, sınırın alanı, yüzeyin örttüğü ve örtmediği alan, kazı, dolgu, toplam ve alanları. \
                  Uyarılar: terrain_no_data. Retler: invalid_stockpile, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found, invalid_coverage."
            .into(),
        aliases: vec!["stokhacmi".into(), "yiginhacmi".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Yığının tabanı sınır köşelerine oturan eğimli düzlem".into(),
            input: json!({ "surface": "Mevcut zemin", "boundary": "0192f5d0-7c3e-7d4a-9b1e-000000000124", "base": "fit" }),
            output: None,
        }, CommandExample {
            title: "Yığının tabanı sınır köşelerinden üçgenlenmiş yüzey".into(),
            input: json!({ "surface": "Mevcut zemin", "boundary": "0192f5d0-7c3e-7d4a-9b1e-000000000124", "base": "triangulated" }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_STOCKPILE)
    }
}

pub(super) fn road_terrains_sparse_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Seyrek alanları çiz".into(),
        summary: "Bir arazi yüzeyinin yoğunluk ızgarasında (road.terrains.density'deki gibi) least'ten az noktalı hücrelerini layerId katmanına kapalı çoklu çizgi olarak çizer: kenarla birleşen hücreler tek alan, dış çizgisi saat yönü tersine, delikleri saat yönünde. cell ve least kullanıcınındır. labels ile her alanın alanı ortasında. Tek geri alma adımı “Seyrek alanları çiz”. \
                  Uyarılar: layer_hidden. Retler: invalid_revision, revision_conflict, invalid_point_density, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found, invalid_coverage, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["seyrekalan".into(), "yogunlukciz".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "2 m hücrede noktasız yerler, alanlarıyla".into(),
            input: json!({ "surface": "Mevcut zemin", "cell": 2.0, "least": 1, "layerId": "kapsam", "labels": true }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_SPARSE_DRAW)
    }
}

pub(super) fn road_terrains_from_cloud() -> CommandDescriptor {
    CommandDescriptor {
        title: "Buluttan arazi".into(),
        summary: "Nokta bulutlarından (clouds: bulut nesnelerinin kimlikleri) arazi yüzeyinin noktalarını çıkarır. Yalnız istenen LAS sınıflarının (classes; ASPRS'de 2 zemin) ve dönüşlerin (returns: all, first, last, single) noktaları, area verilmişse kapalı çoklu çizginin ya da alanın içinde kalanlar alınır; bulut bir kez okunur. Noktalar cell metrelik plan ızgarasında seyreltilir: her hücrede merkezine en yakın nokta (eşitlikte ilk okunan), zTolerance ile kotları bundan çok yayılan hücrenin en alçağı ve en yükseği de, near ile yüzeyin kırık hatlarına bu erimdeki her nokta. Kalanlar layerId katmanına kotlarıyla çok noktalı nesneler olarak yazılır (tek geri alma adımı “Buluttan arazi”) ve katman yüzeyin nokta kaynağı olur: surface ile projedeki yüzeye eklenir, name ile yeni yüzey kurulur (breaklines ve boundary ile). Yüzeyin tanımına bulut kaydı yazılır: okunan ve kalan nokta, alanın (ya da hücre kutusunun) kapsaması ve yoğunluğu, atılan noktaların kalan noktaların yüzeyine düşey farkı (en büyük ve karesel ortalama). Değerler kullanıcının: KentOS sınıf, hücre ya da tolerans vermez. Köprü tabliyesi (17) ve üst yapı (19) zemine katılmaz. \
                  Bulut dosyalarının söylediği düşey sistem (WKT'nin VERT_CS'i ya da GeoTIFF anahtarı) kayda vertical olarak yazılır; kaynaklar ya da proje ya da yüzeyin öbür bulutları başka bir sistem söylüyorsa ret (cloud_heights_differ). heights bulutun kotlarını söyler (dosya söylemiyorsa, ör. elipsoit yüksekliği): kalan noktaların kotları cad.crs.transform gibi geoit modelleriyle projenin kotlarına çevrilir (H = h − N) ve kayda heights (from, to) yazılır; projenin kotları bilinmiyorsa heights_unknown, geoit özeti ya da ızgarası yoksa geoid_required ya da geoid_missing, iki ayrı datumda geoit yoksa vertical_unsupported, nokta ızgaranın dışındaysa invalid_cloud_terrain; dosya başka sistem söylüyorsa cloud_heights_differ. Uyarılar: layer_hidden, cloud_class_above_ground, cloud_source_unreadable. Retler: not_a_road_project, not_a_pointcloud, invalid_cloud_terrain, cloud_class_not_ground, unknown_terrain, katmanın retleri, invalid_heights, heights_unknown, geoid_required, geoid_missing, vertical_unsupported, cloud_heights_differ, too_many_cloud_points, cloud_ground_empty, invalid_terrain, terrain_unbuildable, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["buluttanarazi".into(), "bulutyuzey".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Zemin sınıfından 1 m hücreyle yeni yüzey".into(),
            input: json!({ "clouds": ["0192b9f0-0000-7000-8000-000000000001"], "classes": [2], "returns": "last",
                "cell": 1.0, "zTolerance": 0.25, "layerId": "zemin-noktalari", "name": "Lidar zemini" }),
            output: None,
        }],
        ..types::of(crate::ROAD_TERRAINS_FROM_CLOUD)
    }
}
