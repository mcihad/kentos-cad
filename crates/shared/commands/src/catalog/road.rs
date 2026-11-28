//! The catalog's commands of road design (docs/adr/0013), in the catalog's order: one of the parts the catalog
//! was cut into, so the compiler builds no single function of 19 000 lines (docs/adr/8054 §4).

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        // KentOS Yol's terrain surfaces (plan/road.md Y2.3, docs/adr/0900 §11), held together by
        // fixtures/commands/v1/road.terrains.{create,edit,query}.json.
        CommandDescriptor {
            title: "Arazi yüzeyi oluştur".into(),
            summary: "Yol projesinde (cadWork road) çizimin noktalarından ve kırık hatlarından kısıtlı Delaunay üçgenleriyle (kentos.cdt/1) bir arazi yüzeyi kurar ve tanımını projenin yol ayarlarına sona yazar, kabul edilmiş olarak (built: kaynaklarının özeti). \
                      Kaynaklar: points ve breaklines için katman ya da grup kimlikleri (layers; grubun bütün katmanları) ve nesne kimlikleri (uids). Nokta nesnesinin kotlu yerleri nokta olur; çizginin, çoklu çizginin ve alanın her köşesi kotlu yolu kırık hattır (alanın halkaları kapalı). boundary ve voids düz kenarlı bir alanın ya da kapalı çoklu çizginin kimliğidir; köşeleri yüzeyin kotunu alır. tolerance aynı yerdeki iki kaydın tek köşe olacağı kot farkı (m, varsayılan 0,001), maxEdge dış kenarı bundan uzun dış üçgenlerin atılacağı uzunluk (m). \
                      Üçgenler kaydedilmez: yüzey her açılışta kaynaklarından yeniden kurulur. Kullanılamayan her kaynak (çizimde yok, kotu eksik, yaylı kenar, türü uymuyor, kapalı değil) terrain_source_left uyarısıdır; yüzey onsuz kurulur. Kurulamayan yüzey (çok az nokta, bir yerde iki kot, kesişen kırık hatlar, noktaların dışında sınır) terrain_unbuildable ile reddedilir, ileti yeri söyler. \
                      id verilmezse t-1, t-2 … ilk boş olanıdır; kimlik ve ad (büyük küçük harf ayrımsız) projede tektir. Proje ayarıdır: çizimi kirli yapar, geri alma adımı değildir. Retler: not_a_road_project, invalid_terrain, invalid_revision, revision_conflict, terrain_unbuildable."
                .into(),
            aliases: vec!["yuzeyolustur".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Arazi yüzeyini düzenle".into(),
            summary: "Yol projesinin bir arazi yüzeyini düzenler. set: surface tanımı aynı kimlikli yüzeyin yerini alır (built verilmez; yüzey son kabul edildiği özeti korur, tanımı değişen yüzey kabul edilene dek eskidir). \
                      accept: id'li yüzey kaynaklarından yeniden kurulur ve kabul edilir (built kaynakların bugünkü özeti olur); kurulamıyorsa terrain_unbuildable. remove: id'li yüzey kalkar. \
                      Cevap projenin yüzeyleri ve (set ve accept'te) yüzeyin bugünkü durumudur: current, stale, new ya da unbuildable, özeti, kullanılamayan kaynakları ve ölçüleri. Proje ayarıdır, geri alma adımı değildir. \
                      Retler: not_a_road_project, no_terrain, no_id, invalid_terrain, invalid_revision, revision_conflict, unknown_terrain, terrain_unbuildable."
                .into(),
            aliases: vec![],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Arazi yüzeyini sorgula".into(),
            summary: "Yol projesinin arazi yüzeylerini kaynaklarından bugün kurulduğu gibi verir; hiçbir şey yazmaz. Her yüzeyin durumu (current: son kabul edildiği kaynaklarla aynı; stale: kaynakları ya da tanımı değişti; new: hiç kabul edilmedi; unbuildable: kurulamıyor, problem nedenini ve yerini söyler), kaynaklarının özeti, kullanılamayan kaynakları ve ölçüleri (köşe, üçgen, kısıt kenarı, plan alanı m², en düşük ve en yüksek kot, birleşen, bölünen, kırpılan). \
                      surface (kimlik ya da ad) verilince yalnız o yüzey; at yerlerin kotları (inside, outside, void; dışarıda ve boşlukta kot yok, dışa uzatılmaz), along iki ya da daha çok yerli hattın kesiti: hattın köşeleri ve üçgen kenarlarını kestiği her yer, başından uzaklığı (station), kotu, ve önceki yerden bu yere hattın yüzeyin dışında kalıp kalmadığı (gap). Kot ve kesit üçgenin düzleminde okunur (interpolation: linear); yer tek bir üçgenin içindeyse kot o üçgenin köşelerini (corners: x, y, z; x'e sonra y'ye göre), en uzun plan kenarını (longest) ve en yakın köşeye plan uzaklığını (corner) da verir; kenarda ve köşede iki düzlem buluşur, verilmez. Kaynak sürümü yüzeyin özetidir (digest). \
                      Retler: not_a_road_project, unknown_terrain, no_terrain, invalid_places."
                .into(),
            aliases: vec!["kotsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Eş yükselti eğrileri".into(),
            summary: "Yol projesinin bir arazi yüzeyinin (surface: kimliği ya da adı) eş yükselti eğrilerini bir katmana 3B çoklu çizgi olarak yazar: base'ten (yoksa 0) her interval metrede (m) bir düzey, base'ten sayılan her majorEvery'inci düzey (yoksa 5, 0: hiçbiri) kalın ana eğri. \
                      Düzey bir üçgenin köşeleri iki yanında olan kenarını keser (düzeydeki köşe üstte sayılır: köşeden geçen eğri bir kez çizilir); kesişim kenarın kendi doğrusundan, iki üçgende aynı yerde; parçalar kenarlarından zincirlenir, kapanan eğri kapalı çoklu çizgidir. Eğriler düzeye, sonra ilk yerlerine göre sıralıdır; açık eğri küçük ucundan, kapalı eğri en küçük yerinden başlar. \
                      Tek geri alma adımı “Eş yükselti eğrileri”. Retler: not_a_road_project, invalid_contours, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, unknown_terrain, terrain_unbuildable, no_contours."
                .into(),
            aliases: vec!["esyukselti".into(), "contours".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        // Pafta eş yükselti eğrileri (plan/map-cad.md MAP-14, docs/adr/1820, 2320, 2720, 3120).
        CommandDescriptor {
            title: "Pafta eş yükselti eğrileri".into(),
            summary: "Bir yüzeyin eş yükselti eğrilerini paftaya BÖHHBÜY m. 78(1)(c)–(ğ) ve Ek-3 0001–0005'e göre çizer; değerler kural paketinindir (rules; ilk değer bohhbuy-2018-m78): aralık ölçekten (c: 1/500 ve 1/1000 1 m, 1/2000 2 m, 1/5000 5 m; interval ile değişir), her beşinci eğri kalın 0,25 mm, öbürleri 0,13 mm (d). \
                      (e) Bir üçgende eğri arası paftada 2 mm'den azsa yalnız kalın eğriler, 20 mm'yi aşıyorsa yarım aralıkta kesik yardımcı eğri çizilir (steep, auxiliary). (f) Kalın eğrilere her 200 mm'de bir eğrinin kotu yazılır: 1,4 mm, eğri boyunca, üstü artan eğime dönük, kutusu maskeli (eğri bölünmez; labels). (g) Detay katmanlarının (details) kapalı nesnelerinin (bina, alan olarak çizilmiş yol ve dere, şev sınırı) içinden eğri geçmez; kalan uzunluk cut. (ğ) İstenirse (spots) tepe ve çukur kotları: en içteki kapalı kalın ya da ara eğrinin içindeki en yüksek (alçak) yüzey köşesi, detayın içindeki köşe sayılmaz, kotu dm'ye kadar kot noktası yazısıyla (paketin spotHeight'ı, Ek-3 0004); istenirse (slopes: top ve bottom katmanları) şevlerin üst ve dip çizgilerindeki çizgi ve çoklu çizgilerin köşeleri, kotları yüzeyden, aynı yazıyla; yüzeyin dışındaki köşe sayılır, yazılmaz; istenirse (points: nokta katmanları) ölçmecinin seçtiği noktalar: kendi ölçülmüş kotu varsa o (yüzeyinki surface'ta, en büyük fark notta), yoksa yüzeyden; yalnız kot yazısı yazılır, nokta ölçmecinindir; kotsuz ve yüzeyin dışındaki nokta sayılır. Kendi kotu olan, yüzeyde ve yüzeyin köşesi olmayan seçilen noktalarda ölçülen kotla yüzeyin kotu arasındaki farkların karesel ortalaması paketin sınırıyla (sectionCheck: m. 93(1)(c)'nin 1,5 · KOH_Z'si, KOH_Z m. 91(2)'den ölçeğe göre) karşılaştırılır (check); aşarsa uyarı section_check_exceeded. \
                      İstenirse (builtUp: areas, roads; m. 63(2)) yerleşik alan ve yollarda paftada yaklaşık her heightEvery mm'de (paket: 20 mm) bir kot: yol çizgisi boyunca başından yarım aralıkta başlayarak, sonra aralığın ızgarasında yerleşik alanın içinde, detayın dışında ve başka bir kota yarım aralıktan uzakta; kotlar yüzeyden. Izgara origin'den (yoksa koordinat başlangıcı) başlar, rotation kadar döner (radyan, doğudan saat yönü tersine; yoksa 0): yönetmelik ikisini de vermez, ölçmecinindir. \
                      3B çoklu çizgi ve yazı olarak tek geri alma adımı “Pafta eş yükselti eğrileri”. Çizim projenin ağacında yüzeyin ve okuduğu katmanların (detay, şev, seçilen nokta, yerleşik alan, yol) damgasıyla tutulur: biri değişince eskir, road.project.rebuild (ya da açıksa kendiliğinden) yeniden üretir. Yardımcı eğriler paketin desenini (auxiliaryPattern; Ek-3 0003: kâğıtta 5 mm çizgi, 1 mm boşluk) “Yardımcı eğri (paket)” proje çizgi tipi olarak alır: tip projede yoksa eklenir (proje ayarıdır, geri almada kalır), varsa projedeki kullanılır; cevabın pattern'ı adını söyler. Retler: not_a_road_project, invalid_contours, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, unknown_terrain, terrain_unbuildable, no_contours."
                .into(),
            aliases: vec!["paftaegrileri".into(), "esyukseltipafta".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        // Kesit kontrolü (plan/map-cad.md MAP-14, docs/adr/5120).
        CommandDescriptor {
            title: "Kesit kontrolü".into(),
            summary: "Paftanın eş yükselti eğrilerini BÖHHBÜY m. 93(1)'in kesit kontrolüyle denetler: kesit yüksekliği bilinen iki kontrol noktası arasındaki doğrudur (from, to; kendi kotu olan noktalar). Kesit noktaları (points; nivelmanla kotu taşınmış, kendi kotu olan noktalar) kesite izdüşümüyle okunur: başlangıçtan uzaklık ve kesitten uzaklık; corridor verilirse ondan uzak nokta offLine, kesitin uçlarının dışına düşen outside sayılır. \
                      Eğri katmanlarındaki (contours) her köşesi aynı kotta olan çoklu çizgiler kesitle kesiştirilir (yay kirişiyle; kotu tek olmayan çizgi sayılır, okunmaz); noktanın eğrilerden kotu önündeki ve ardındaki en yakın kesişimin kotları arasında doğrusal enterpolasyondur (bir yanında kesişim yoksa noContour). \
                      Ölçülen − eğriden farkların karesel ortalaması paketin sınırıyla karşılaştırılır (sectionCheck: KOH_Z m. 91(2)'den ölçeğe göre, sınır 1,5 · KOH_Z, m. 93(1)(c)); kesitin komşu iki yeri (uçlar ve kesitteki noktalar) paketin aralığından (spacing, m. 93(1)(b): 20 m) uzaksa gaps. Uyarılar section_check_exceeded, section_spacing_exceeded. Salt okunur. Uygunluk ya da kurum kabulü söylenmez. \
                      Retler: invalid_uid, entity_not_found, not_a_height_point (from, to, points[i]), invalid_input (iki uç aynı yerde, nokta yok, nokta iki kez ya da uç olarak, corridor 0'dan büyük değil), layer_not_found (contours), invalid_contours (ölçek 0, paket kesit sınırı vermiyor)."
                .into(),
            aliases: vec!["kesitkontrolu".into(), "sectioncheck".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        // Sıfır hattı (plan/map-cad.md MAP-15, docs/adr/1620).
        CommandDescriptor {
            title: "Sıfır hattı".into(),
            summary: "İki arazi yüzeyinin kazı-dolgu sınırını (base: taban, comparison: karşılaştırma; kimlik ya da ad) bir katmana (layerId) 3B çoklu çizgi olarak yazar: karşılaştırmanın planında farkın (karşılaştırma − taban) sıfır olduğu çizgiler, tabanın kotuyla. \
                      Örtüşmenin her parçasında fark doğrusaldır: sıfır kümesi kestiği kenarlar arasında bir parçadır (sıfırdaki köşe bir kez sayılır); parçalar uçlarından birleştirilir (10⁻⁹ m), üç ya da daha çok parçanın buluştuğu köşe çizgileri ayırır; komşularıyla doğrudaş köşe (10⁻¹² oranında) atılır. Her çizgi en küçük yerinden (x, sonra y) başlar ve buna göre sıralıdır. İki yüzeyin çakıştığı alan (coincident) çizilmez, söylenir. Çizim projenin ağacında iki yüzeyin damgasıyla tutulur: yüzeylerden biri değişince eskir, road.project.rebuild (ya da açıksa kendiliğinden) yeniden üretir. \
                      Harita ve Yol projelerinde. Tek geri alma adımı “Sıfır hattı”. Retler: not_a_road_project, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict, unknown_terrain, invalid_analysis, terrain_unbuildable, no_zero_line."
                .into(),
            aliases: vec!["sifirhatti".into(), "kazidolgusiniri".into(), "zeroline".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        // Kazı ve dolgu bölgeleri (plan/map-cad.md MAP-15, docs/adr/1840).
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
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "LandXML al".into(),
            summary: "Bir LandXML dosyasının TIN yüzeyini yol projesine alır (surface: dosyadaki adı; yoksa ilki): noktaları (P, “kuzey doğu kot”) nokta, kırık hatları 3B çoklu çizgi, ilk dış sınırı ve boşlukları alan olarak bir katmana (layerId) tek geri alma adımında “LandXML al”; sonra bunlardan bir arazi yüzeyi tanımlar ve kabul eder (road.terrains.create'in tanımı, name: adı; proje ayarı). \
                      Koordinatlar dosyanın birimiyle (Units linearUnit: meter, foot, USSurveyFoot …) metreye çevrilir. Dosyanın üçgenleri (Faces) saklanmaz: yüzey kentos.cdt/1 ile noktalardan ve kırık hatlardan yeniden kurulur; cevabın differs'i dosyanın yok sayılmayan üçgenlerinin ağırlık merkezlerinde iki yüzeyin en büyük kot farkıdır. Kurulamayan yüzey hiçbir şey almaz. \
                      Uyarılar: landxml_left (olmayan noktayı anan üçgen, iki kez yazılmış nokta kimliği, ikinci dış sınır). Retler: not_a_road_project, file_not_found, import_unreadable, landxml_no_surface, layer_not_found, not_a_layer, layer_locked, invalid_terrain, invalid_revision, revision_conflict, terrain_unbuildable."
                .into(),
            aliases: vec!["landxml".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Aks oluştur".into(),
            summary: "Yol projesinde (cadWork road) PI'lardan bir yatay güzergâh (aks) kurar ve tanımını projenin yol ayarlarına yazar: aliyman, kurp ve klotoid tek analitik biçimde (kentos.alignment/1). \
                      pis başlangıç, ara PI'lar ve bitiştir; her ara PI'da radius (yoksa kurp yok, kırık nokta), spiralIn ve spiralOut (giriş ve çıkış klotoidinin boyu, m; A² = R·L). Eşit olmayan klotoidlerde kurpun merkezi iki teğetin içe R+p kadar ötelenmiş doğrularının kesişimidir. ove: true bir PI'nın kurbunu sonraki PI'nın kurbuna ove klotoidiyle bağlar (aynı yöne dönen, yarıçapları farklı, aradaki yanda klotoidsiz iki kurp; A PI'lardan çözülür, ortadaki aliyman klotoidin başlangıç teğetidir); cevapta bağın ove'si A, boy, başladığı km ve iki dairenin arası. designSpeed yolun proje hızıdır (km/sa, 0'dan büyük, en çok 200); bir PI'nın speed'i yalnız kendi kurbu içindir (KGM aynı yolda bir kurba V=110, kavşaktakine V=50 yazar); paftadaki some bilgisinin V'si budur; paralel aksın hızı kaynağınındır. \
                      offsetOf {alignment, offset} bir aksın paralelini kurar (sağa artı, sola eksi, m): kendi geometrisi saklanmaz, kaynağını izler, km'si kaynağınındır; bir kurpun yarıçapı ötelemeden küçükse ya da kendini keserse offset_cusp. \
                      stationing başlangıç km'si (start) ve km eşitlikleri (back: eşitliğin olduğu yerin önceki km'si, ahead: sonraki km, increasing: km sonra artar mı). Elemanların kimlikleri PI'larınkinden türer (p3/aliyman, p3/giris, p3/kurp, p3/cikis, p3/ove). \
                      Cevap aksın raporudur: boy (projenin düzleminde), zemin boyu (ölçek ve yükseklik çarpanıyla, sistem ve ortalama elipsoit yüksekliği varsa), km'ler, elemanlar, kurplar (sapma, teğet boyları, TS–SC–CS–ST km'leri), ters ve bileşik kurplar ve integralin PI geometrisine artığı. \
                      Tek geri alma adımı “Aks oluştur”. id verilmezse g-1, g-2 … ilk boş olanıdır. Retler: not_a_road_project, invalid_alignment, alignment_spirals_long, alignment_curves_overlap, invalid_stationing, offset_cusp, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["aksolustur".into(), "guzergah".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![
                CommandExample {
                    title: "Üç PI, ortadakinde 400 m kurp ve 80 m klotoidler, km 2+000'den".into(),
                    input: json!({
                        "name": "Ana aks",
                        "pis": [
                            { "id": "a", "x": 1000.0, "y": 2000.0 },
                            { "id": "p1", "x": 1600.0, "y": 2000.0, "radius": 400.0, "spiralIn": 80.0, "spiralOut": 80.0 },
                            { "id": "b", "x": 2100.0, "y": 2500.0 }
                        ],
                        "stationing": { "start": 2000.0 }
                    }),
                    output: None,
                },
                CommandExample {
                    title: "Ana aksın 7,5 m sağında paralel aks".into(),
                    input: json!({ "name": "Sağ kenar", "offsetOf": { "alignment": "g-1", "offset": 7.5 } }),
                    output: None,
                },
            ],
            ..types::of(crate::ROAD_ALIGNMENTS_CREATE)
        },
        CommandDescriptor {
            title: "Aksı düzenle".into(),
            summary: "Yol projesinin bir aksını (alignment: kimliği ya da adı) düzenler. set: verilen alanlar (name, pis, stationing, paralel aksta offset, designSpeed) aksınkinin yerini alır; boş stationing km'yi sıfırlar, designSpeed 0 proje hızını kaldırır; proje hızı ve PI'ların speed'i geometri değildir, aksın revizyonu artmaz. reverse: aks ters çevrilir (PI'lar ters sırada, her PI'nın giriş ve çıkış klotoidi yer değiştirir; başlangıç km'si kalır, eşitlikler gider: equations_dropped). remove: aks kalkar, onu izleyen paralel aks varken alignment_in_use. \
                      Cevabın mapping'i düzenlemenin km'lere ne yaptığıdır: her eleman kimliğiyle kept (aynı yerde aynı), moved (aynı ama km'si kaydı), changed (geometrisi değişti), added, removed ya da reversed; önceki ve sonraki km aralığıyla. dependents aksı izleyen paralel akslardır; düzenleme onlardan birini kıvırırsa offset_cusp ile reddedilir. Aksın revizyonu her değişiklikte bir artar. \
                      Tek geri alma adımı “Aksı düzenle”. Retler: not_a_road_project, unknown_alignment, invalid_alignment, alignment_spirals_long, alignment_curves_overlap, invalid_stationing, offset_cusp, alignment_in_use, invalid_revision, revision_conflict."
                .into(),
            aliases: vec![],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![
                CommandExample {
                    title: "Km eşitliği ekle: 2+200 geri, 2+500 ileri".into(),
                    input: json!({ "alignment": "Ana aks", "operation": "set",
                        "stationing": { "start": 2000.0, "equations": [{ "back": 2200.0, "ahead": 2500.0 }] } }),
                    output: None,
                },
                CommandExample {
                    title: "Aksı ters çevir".into(),
                    input: json!({ "alignment": "g-1", "operation": "reverse" }),
                    output: None,
                },
            ],
            ..types::of(crate::ROAD_ALIGNMENTS_EDIT)
        },
        CommandDescriptor {
            title: "Aks km yazısı".into(),
            summary: "Yol projesinin bir aksının (alignment: kimliği ya da adı) km'sini bir katmana çizgi ve yazı nesneleri olarak yazar, paftaya ve DXF'e gider: km eşitliklerinden okunan her yuvarlak every metrelik km'de (yoksa 20) aksı kesen kısa işaret, her major'da (yoksa 100; every'nin tam katı) uzun işaret ve sağında km yazısı (2+100), başlangıç ve bitişte milimetresine km, curves açıksa (varsayılan) kurpların TS, SC, CS, ST noktaları (klotoidsiz kurpta TC, CT) solda km'leriyle. \
                      Kâğıtta işaret her yana 1,5 mm (uzun 3 mm), yazı height mm (yoksa 2,5) yüksekliğinde, çizim ölçeğiyle. Cevap yazılanların aks boyunca sırasıdır: türü (tick, major, start, end ya da noktanın adı), aksın kendi km'si, km yazısı ve metni. \
                      Tek geri alma adımı “Aks km yazısı”. Retler: not_a_road_project, unknown_alignment, invalid_label, layer_not_found, not_a_layer, service_layer, layer_locked, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["kmyaz".into(), "aksyazi".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aksın km'si her 20 m'de işaret, her 100 m'de yazı".into(),
                input: json!({ "alignment": "Ana aks", "layerId": "km" }),
                output: None,
            }],
            ..types::of(crate::ROAD_ALIGNMENTS_LABEL)
        },
        CommandDescriptor {
            title: "Boykesit oluştur".into(),
            summary: "Yol projesinde (cadWork road) bir aksın (alignment: kimliği ya da adı; PI'larıyla kurulan aks, paralel aks değil) üstünde PVI'lerden bir düşey güzergâh (boykesit) kurar ve tanımını projenin yol ayarlarına yazar (kentos.profile/1). \
                      pvis başlangıç, ara PVI'ler ve bitiştir; station aksın kendi km'si (başından yatay uzunluk, km yazısı değil), elevation kot. Her ara PVI'de tek kurp: length simetrik parabol (yatay boy), lengthIn ve lengthOut birlikte asimetrik parabol (PVI'den önceki ve sonraki kol), radius km–kot düzleminde gerçek çember (teğet boyu R·tan(Δθ/2)); hiçbiri yoksa kırık PVI. \
                      surface (kimliği ya da adı) siyah kotların okunacağı arazi yüzeyidir. Boykesit kurulduğu andaki aks revizyonunu tutar; aks sonra değişirse boykesit eskir (profile_stale), PVI'ler kendiliğinden kaydırılmaz. \
                      Cevap boykesitin raporudur: eğimler (oran), kurplar (tür, giriş ve çıkış eğimi, başı ve sonu, boyu, A yüzde, K = L/|A| m/%, tepe ya da çukur, en yüksek ya da en alçak noktası). \
                      Tek geri alma adımı “Boykesit oluştur”. id verilmezse b-1, b-2 … ilk boş olanıdır. Retler: not_a_road_project, unknown_alignment, unknown_terrain, invalid_road_profile, profile_curves_overlap, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["boykesit".into(), "duseyguzergah".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aksta üç PVI, ortadakinde 160 m parabol, mevcut zeminle".into(),
                input: json!({
                    "name": "Proje kotu",
                    "alignment": "Ana aks",
                    "surface": "Mevcut zemin",
                    "pvis": [
                        { "id": "a", "station": 0.0, "elevation": 100.0 },
                        { "id": "v1", "station": 300.0, "elevation": 94.0, "length": 160.0 },
                        { "id": "b", "station": 700.0, "elevation": 106.0 }
                    ]
                }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_CREATE)
        },
        CommandDescriptor {
            title: "Boykesiti düzenle".into(),
            summary: "Yol projesinin bir boykesitini (profile: kimliği ya da adı) düzenler. set: verilen alanlar (name, pvis, surface; boş surface yüzeyi kaldırır) boykesitinkinin yerini alır. rebind: boykesit aksının bugünkü revizyonunu alır, eskimiş olmaktan çıkar; PVI'ler kaydırılmaz. remove: boykesit kalkar.  Kesişmeler (crossings: ad, km, side above/below, elevation alt ya da üst yüzü, clearance açıklık ya da örtü) da yazılır, boş liste kaldırır (KCAD şema 172).\
                      Boykesitin revizyonu her değişiklikte bir artar. Tek geri alma adımı “Boykesiti düzenle”. Retler: not_a_road_project, unknown_road_profile, unknown_terrain, invalid_road_profile, profile_curves_overlap, invalid_revision, revision_conflict."
                .into(),
            aliases: vec![],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![
                CommandExample {
                    title: "Ortadaki PVI'yi 1 m indir, kurbu 4000 m yarıçaplı çember yap".into(),
                    input: json!({ "profile": "Proje kotu", "operation": "set", "pvis": [
                        { "id": "a", "station": 0.0, "elevation": 100.0 },
                        { "id": "v1", "station": 300.0, "elevation": 93.0, "radius": 4000.0 },
                        { "id": "b", "station": 700.0, "elevation": 106.0 }
                    ] }),
                    output: None,
                },
                CommandExample {
                    title: "Değişen aksa yeniden bağla".into(),
                    input: json!({ "profile": "b-1", "operation": "rebind" }),
                    output: None,
                },
            ],
            ..types::of(crate::ROAD_PROFILES_EDIT)
        },
        CommandDescriptor {
            title: "Aksı denetle".into(),
            summary: "Bir aksı kullanıcının tasarım kurallarıyla denetler; hiçbir şey yazmaz. Kurallar (hepsi isteğe bağlı, verilmeyen denetlenmez; değerler tasarım standardınındır, KentOS sayı vermez): leastRadius (en küçük yarıçap), leastArc (kurbun daire boyu), leastSpiral (klotoid boyu), leastTangent (iki kurp arasındaki aliyman), leastReverse (ters dönen iki kurp arasındaki aliyman; bitişik olan 0), leastBrokenBack (aynı yöne dönen iki kurp arasındaki aliyman; bitişik olan birleşik kurptur, bu değil), mostRadiusRatio (bitişik iki kurbun büyük yarıçapının küçüğüne oranı), kinks (kurpsuz dönen PI). Cevap: ardışık kurp çiftleri (ters mi, bitişik mi, aradaki aliyman ve yeri) ve kırılan kurallar km sırasıyla: kural, PI'ler, km aralığı, bulunan değer, sınır ve sözü. \
                      Uyarılar: design_rule_broken. Retler: not_a_road_project, unknown_alignment, invalid_design_check."
                .into(),
            aliases: vec!["aksdenetle".into(), "tasarimdenetimi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ters kurplar arasında en az 60 m aliyman".into(),
                input: json!({ "alignment": "g-1", "leastRadius": 180.0, "leastReverse": 60.0, "kinks": true }),
                output: None,
            }],
            ..types::of(crate::ROAD_ALIGNMENTS_CHECK)
        },
        CommandDescriptor {
            title: "Boykesiti denetle".into(),
            summary: "Bir boykesiti kullanıcının tasarım kurallarıyla denetler; hiçbir şey yazmaz. Kurallar (hepsi isteğe bağlı, verilmeyen denetlenmez; değerler tasarım standardınındır, KentOS sayı vermez): mostGrade ve leastGrade (iki PVI arasındaki en dik ve en yatık eğim, oran, iki yöne), leastCrestK ve leastSagK (tepe ve çukur kurbun en küçük K'si, m/%), leastCurve (düşey kurbun yatay boyu), leastGradeLength (iki kurp arasındaki düz eğim). Cevap: kırılan kurallar km sırasıyla: kural, PVI'ler, km aralığı, bulunan değer, sınır ve sözü.  Boykesitin kesişmeleri de denetlenir: açıklığı ya da örtüsü yetmeyen her kesişme clearance kuralıyla bulgu olur; kesişmesi olan boykesit başka kural verilmeden de denetlenir.\
                      Uyarılar: design_rule_broken, profile_stale. Retler: not_a_road_project, unknown_road_profile, invalid_design_check."
                .into(),
            aliases: vec!["boykesitdenetle".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Eğim en çok %6, tepe K en az 30".into(),
                input: json!({ "profile": "b-1", "mostGrade": 0.06, "leastCrestK": 30.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_CHECK)
        },
        CommandDescriptor {
            title: "Düşey kurp boyu öner".into(),
            summary: "Bir boykesitin her düşey kurbu için verilen ölçütlerin istediği en kısa boyu ve öneriyi verir; hiçbir şey yazmaz. speed verilmezse boykesitin aksının proje hızıdır. Durma görüş mesafesi v·t + v²/(2(a + g·G)), v = speed/3,6, g 9,80665 (time ve decel; grades ile yaklaşma eğimlerinde, iki yönün uzunu). Tepe (eye, object): S ≤ L için L = A·S²/(200(√h₁ + √h₂)²), S > L için 2S − 200(√h₁ + √h₂)²/A; passing ile geçme görüşü (nesne göz yüksekliğinde). Çukur far (headlight, beam derece): L = A·S²/(200(h + S·tan β)) ya da 2S − 200(h + S·tan β)/A; konfor (accel): A·V²/(1296·a). Bisektris (external): 800·E/A. Eğimler görüşü kendi verirse 0. Değerlerin hepsi standardın ya da kullanıcının; KentOS sayı vermez. Cevap: düz yoldaki durma mesafesi; her kurbun tepe ya da çukur oluşu, A, şimdiki boyu (dairenin aynı K'li parabol boyu R·|A|/100), ölçütlerin boyları, belirleyen ölçüt, gereken ve step'e yukarı yuvarlanmış önerilen boy, kısa olup olmadığı. \
                      Uyarılar: profile_stale, vertical_curve_short. Retler: invalid_profile_lengths, not_a_road_project, unknown_road_profile."
                .into(),
            aliases: vec!["kurpboyu".into(), "dusaykurpboyu".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "80 km/sa, AASHTO'nun değerleriyle örnek: 2,5 s, 3,4 m/s², göz 1,08, engel 0,60, far 0,60 ve 1°, 5 m'ye".into(),
                input: json!({ "profile": "b-1", "speed": 80.0, "time": 2.5, "decel": 3.4, "eye": 1.08, "object": 0.6, "headlight": 0.6, "beam": 1.0, "step": 5.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_LENGTHS)
        },
        CommandDescriptor {
            title: "Görüş mesafesi".into(),
            summary: "Bir boykesitte görüş mesafesini okur; hiçbir şey yazmaz. from'dan to'ya (iç km, m; yoksa boykesitin uçları) her step metrede ve to'da: profilin eye metre üstündeki gözden, profilin object metre üstündeki nesnenin ileride (forward), geride (backward) ya da ikisinde (side, öntanımlı both) reach metreye kadar ne kadar uzaktan göründüğü. Görüş çizgisi km–kot düzlemindedir; profil çizginin üstüne çıktığı yerde kapanır: her parçada kesin (eğimin uçları, parabolün ve dairenin çizgiyle aynı eğimdeki noktası). Uzaklık step adımlarıyla ilerler, ilk kapanan çizgiden sonra milimetreye ikiye bölünür; iki görünen adım arasında step'ten kısa bir kapanma görülmez (yöntemin örneklemesi, cevapta söylenir). required ile profilin nesneyi istenenden yakında kapattığı ardışık km'ler aralık olarak verilir; boykesitin ya da bakılan uzaklığın bittiği yer kısa sayılmaz (ötesi okunmaz). Yükseklikler, reach, step ve required kullanıcının (tasarım standardının); KentOS değer vermez. Yalnız boykesit: arazi, plan ve engeller değil. Cevap: her km'nin kotu ve iki yönün uzaklığı, neden durduğu (hidden, reach, end) ve kapandığı km; iki yönün profilin kapattığı en kısası; kısa aralıklar. \
                      Uyarılar: sight_short, profile_stale. Retler: not_a_road_project, unknown_road_profile, invalid_sight."
                .into(),
            aliases: vec!["gorusmesafesi".into(), "durmagorus".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Göz 1,08 m, nesne 0,60 m, 20 m'de bir, 150 m gereken".into(),
                input: json!({ "profile": "b-1", "eye": 1.08, "object": 0.6, "reach": 300.0, "step": 20.0, "required": 150.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_SIGHT)
        },
        CommandDescriptor {
            title: "Kırmızı kot önerisi".into(),
            summary: "Bir boykesitin PVI'larına araziye en yakın kırmızı kotu önerir; hiçbir şey yazmaz. PVI'ların km'si ve parabolik kurpları kalır, kotları değişir: tasarım kotları PVI kotlarında doğrusaldır, arazi boykesiti noktaları arasında doğrusal; ∫(kırmızı − siyah)² yüzeyin üstündeki aralıklarda kesin (üç noktalı Gauss–Legendre) en küçüktür. hold'daki PVI'lar kotunu korur, mostGrade (oran) hiçbir eğimin aşamayacağı sınırdır, balanced kazı alanını dolgu alanına eşitler. Dışbükey ikinci dereceden program etkin kümeyle tam çözülür (KKT koşulları tutar). Sınırlar ve kilitler kullanıcınındır; KentOS değer vermez. Öneri yazılacaksa road.profiles.create ile yeni boykesit olur. Cevap: PVI'ların önerilen ve önceki kotları, eğimler ve sınıra dayananlar, kareler toplamı, yüzeydeki boy, karesel ortalama fark, kazı ve dolgu alanları.  Boykesitin kesişmeleri kısıttır: üstteki yapının altında kırmızı kot alt yüzünden açıklık kadar aşağıda, alttakinin üstünde üst yüzünden örtü kadar yukarıda kalır; rapor her kesişmenin sınırını, önerilen kotu, payını ve çizgiyi tutup tutmadığını verir.\
                      Uyarılar: profile_stale. Retler: not_a_road_project, unknown_road_profile, invalid_profile_proposal (yüzeyi yoksa ya da kurulamıyorsa da)."
                .into(),
            aliases: vec!["kirmizikotoneri".into(), "bestfit".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Uçlar kilitli, en büyük eğim %4, kazı alanı dolgu alanına eşit".into(),
                input: json!({ "profile": "b-1", "hold": ["a", "b"], "mostGrade": 0.04, "balanced": true }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_PROPOSE)
        },
        CommandDescriptor {
            title: "Boykesit çiz".into(),
            summary: "Yol projesinin bir boykesitini (profile: kimliği ya da adı) bir katmana çizgi ve yazı nesneleri olarak yazar, paftaya ve DXF'e gider: ilk PVI'den son PVI'ye çerçeve (sol altı at: ilk PVI'nin km'si ve datum kotu; km'nin bir metresi bir çizim birimi, kotun bir metresi exaggeration birim, yoksa 10), kot ızgarası ve kotları, arazi (siyah; yüzeyin dışı çizilmez), proje çizgisi (kırmızı; kurp 16 parçada) ve her kurbun boyları ve K'sı. \
                      Çerçevenin altında bantlar: Km, Siyah kot, Kırmızı kot, Fark (kırmızı − siyah), her every metrelik yuvarlak km'de (yoksa 50) ve uçlarda, Eğim PVI'ler arasında. bands: kgm KGM'nin 2019 teknik şartnamesinin sırasını çizer: Kırmızı Kot, Siyah Kot, Kilometre (değerler bant boyunca dik), Yatay Geometri (aliyman eksende, kurp sağa dönüşte yukarı sola dönüşte aşağı basamak, klotoid aradaki eğik çizgi; R, grad cinsinden Δ, L, klotoidin A'sı), Düşey Geometri (eğimler +%5.241 biçiminde, tepe kurbu yukarı çukur aşağı basamak, ŞK ve K; PVI'lerin km ve kotu) ve Dever (sol yan düz, sağ yan kesikli; superelevation: boykesitin aksındaki dever çizelgesi, yoksa bant çizelge verilmedi der). Yazılar height mm (yoksa 2,5) yüksekliğinde, çizim ölçeğiyle. datum verilmezse gösterilen en alçak kotun bir metre altı (aşağı yuvarlanmış), tepe en yükseğin bir metre üstü. \
                      Cevap çerçevenin köşeleri, datum, tepe, abartma, ızgara aralığı ve bantların sütunlarıdır. Tek geri alma adımı “Boykesit çiz”. Retler: not_a_road_project, unknown_road_profile, invalid_label, unknown_superelevation, layer_not_found, not_a_layer, service_layer, layer_locked, invalid_revision, revision_conflict; uyarılar layer_hidden, profile_stale, profile_surface_gone."
                .into(),
            aliases: vec!["boykesitciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Proje kotunu 1000, -500'den başlayarak çiz, her 20 m'de bant".into(),
                input: json!({ "profile": "Proje kotu", "layerId": "boykesit", "at": [1000.0, -500.0], "every": 20.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_DRAW)
        },
        CommandDescriptor {
            title: "Boykesiti sorgula".into(),
            summary: "Yol projesinin boykesitlerini bugün kuruldukları gibi verir; hiçbir şey yazmaz. profile verilmezse her boykesitin raporu; verilince yalnız onunki ve soruları: stations aksın kendi km'lerinde, every her every metrelik yuvarlak km'de kırmızı kot (proje kotu), eğim, siyah kot (yüzeyden; yüzeyin dışında ya da yüzey yoksa yok) ve fark (kırmızı − siyah: dolgu artı, yarma eksi); kırmızı kot boykesitin ilk ve son PVI'si arasında vardır. \
                      terrain aksın yüzeydeki arazi boykesitini verir: aksın üçgen kenarlarını kestiği her yer (kesin, kenarın kotuyla), elemanların uçları ve aksın uçları; yüzeyin dışı gap'tir, kot uydurulmaz. Kurp boyunca iki nokta arası doğrusal okunmaz: ara km'ler stations ile sorulur. \
                      Uyarılar: profile_stale (aks boykesitten sonra değişti), profile_surface_gone (yüzey yok ya da kurulamıyor). Retler: not_a_road_project, unknown_road_profile, invalid_places, station_outside, no_terrain ve aks ya da boykesit artık kurulamıyorsa geometrinin retleri."
                .into(),
            aliases: vec!["kotsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![
                CommandExample {
                    title: "Her 20 m'de kırmızı ve siyah kot".into(),
                    input: json!({ "profile": "Proje kotu", "every": 20.0 }),
                    output: None,
                },
                CommandExample {
                    title: "Arazi boykesiti".into(),
                    input: json!({ "profile": "b-1", "terrain": true }),
                    output: None,
                },
            ],
            ..types::of(crate::ROAD_PROFILES_QUERY)
        },
        CommandDescriptor {
            title: "Tip kesiti düzenle".into(),
            summary: "Yol projesinin tip kesitini (template: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Bir yan eksenden dışa bileşenlerdir: şerit (lane) ve banket (shoulder), her biri genişlik (m) ve enine eğim (oran: −0,025 %−2,5'tir, dışa düşen eksi); uç koşulu yarma şevi cut ve dolgu şevi fill (bir düşeye yatay, 1,5 = 3/2) ve isteğe bağlı hendek (ditch: iç şev fore, derinlik depth, taban bottom) yalnız yarmada. \
                      right verilmezse ya da mirror ile sağ yan solun aynısıdır. pavement üstyapıdır (iki yanda aynı): layers yukarıdan aşağı tabakalar (ad name, kalınlık thickness m, isteğe bağlı malzeme kodu material), bitmiş yüze paralel; edge menteşede nasıl bittikleri: vertical dik, slope h ile menteşeden 1 düşeye h yatay inen çizgiye kadar (h dolgu şevi olunca kenar dolgunun yüzü). Son tabakanın tabanı formasyondur. removePavement üstyapıyı kaldırır. Değerleri KGM'nin standardından ya da projeden kullanıcı yazar; öntanımlı sayı yoktur. set: yeni tip kesitin kimliği verilen ya da ilk boş tk-n, adı ve sol yanı gerekir; var olanın verilen alanları onunkinin yerini alır, revizyonu bir artar. remove: tip kesit kalkar. \
                      Tek geri alma adımı “Tip kesit”. Retler: not_a_road_project, unknown_road_template, invalid_road_template, road_template_in_use, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["tipkesit".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "İki şeritli tip kesit, simetrik, yarmada hendekli".into(),
                input: json!({ "operation": "set", "name": "Tip 1", "left": {
                    "components": [
                        { "kind": "lane", "width": 3.5, "slope": -0.025 },
                        { "kind": "shoulder", "width": 1.0, "slope": -0.04 }
                    ],
                    "cut": 1.0, "fill": 1.5,
                    "ditch": { "fore": 2.0, "depth": 0.5, "bottom": 0.5 }
                } }),
                output: None,
            }],
            ..types::of(crate::ROAD_TEMPLATES_EDIT)
        },
        CommandDescriptor {
            title: "Kesit takımını düzenle".into(),
            summary: "Yol projesinin kesit hattı takımını (set: kimliği ya da adı; yoksa yeni) yazar, aksına yeniden bağlar ya da kaldırır. Bir kesit hattı aksın bir km'sinde aksa diktir, sola left, sağa right metre. Km'ler: range (from, to, her every metrelik yuvarlak km, uçlar, geometry ile kurp noktaları ve boykesitin PVI'leri, curve ile kurpta ve klotoidde her curve metrede bir), breaks (yüzeyin üçgen kenarlarını aksın kestiği her kırık, iki kesit arasında doğrusal okunan arazi kesin profilden en çok tolerance metre ayrılacak kadarı, en çok most metre aralıkla; takımın yüzeyi olmalı), stations (yazılan km'ler) ya da lines (çizimdeki çizgi ve çoklu çizgilerin aksı ilk kestiği yer); 1 mm içindekiler bir. clip: iç kurpta buluşan kollar yakından uzağa buluşma noktasına kısaltılır. \
                      Takım bir aksın, isteğe bağlı boykesitinin (profile), tip kesitinin (template) ve yüzeyinin (surface) kesitleridir; adlarla da verilir, boş değer kaldırır. Yeni takımın kimliği verilen ya da ilk boş k-n; name, alignment, left, right ve stations gerekir; aksının bugünkü revizyonunu tutar. rebind: aksın bugünkü revizyonunu alır. Kesitler saklanmaz, road.sections.query ile her seferinde çıkar. \
                      Tek geri alma adımı “Kesit takımı”. Retler: not_a_road_project, unknown_section_set, unknown_alignment, unknown_road_profile, unknown_road_template, unknown_terrain, invalid_section_set, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["kesithatti".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aksın 0–600 m arasında her 20 m'sinde, kurp noktalarında, 30 m şeritli takım".into(),
                input: json!({ "operation": "set", "name": "Enkesitler", "alignment": "Ana aks", "profile": "Proje kotu",
                    "template": "Tip 1", "surface": "Mevcut zemin", "left": 30.0, "right": 30.0,
                    "stations": { "method": "range", "from": 0.0, "to": 600.0, "every": 20.0, "geometry": true } }),
                output: None,
            }],
            ..types::of(crate::ROAD_SECTIONS_EDIT)
        },
        CommandDescriptor {
            title: "Enkesitleri sorgula".into(),
            summary: "Yol projesinin kesit hattı takımlarını ve enkesitlerini bugün kuruldukları gibi verir; hiçbir şey yazmaz. Bir takım sorulunca kesitlerin neyden hesaplandığını sources'ta söyler: takımın, aksının, boykesitinin, tip kesitinin ve dever çizelgesinin bugünkü sürümleri, arazinin bugünkü kaynak özeti (digest; çizim kabulden sonra değiştiyse son kabul özetinden, built, farklıdır) ve son kabul özeti. set verilmezse her takımın raporu; verilince yalnız onunki ve kesitleri (stations ile yalnız takımın o km'lerindekiler): kesit hattının uçları, arazi (yüzeyin üçgen kenarlarını kestiği her yer, kesin; yüzeyin dışı gap), boykesitin kırmızı kotunda tip kesitin platformu ve şevleri. Takım raporu iç kurpta buluşan kol çiftlerini (crossings) verir; kırpmayan takımda section_lines_cross uyarılır, kırpanda kollar buluşmada biter. \
                      Menteşede arazi üstteyse yarma (hendek, yarma şevi yukarı), değilse dolgu (dolgu şevi aşağı); şevin araziyle ilk buluştuğu yer daylight, kesin. Yarma ve dolgu alanı (m²) iki uç arasında proje ile arazi arasındaki alanın kapalı biçimde integrali. Şerit içinde araziyle buluşmayan yan open'dır, kot uydurulmaz. Tip kesitin üstyapısı varsa pavement: tabaka alanları, zeminin altında ve üstünde kalan üstyapı, formasyon ve tabaka tabanları (soldan sağa), formasyondan yarma ve dolgu alanı (Formasyon–Zemin: yolun yarması + zeminin altındaki üstyapı, dolgusu − üstündeki). \
                      Raporda km'si artık çıkmayan (çizgisi silinmiş ya da aksı kesmeyen) takımın km listesi boştur; kesitleri sorulunca neden söylenir. Her kesit şeridin yüzeyin dışında ya da boşluğunda kalan öteleme aralıklarını missing'de verir; tasarımın altına düşen aralıkta kazı ve dolgu alana katılmaz, section_ground_missing söyler. Uyarılar: section_set_stale, section_surface_gone, section_open, section_ground_missing, pavement_unbuilt. Retler: not_a_road_project, unknown_section_set, invalid_section_set, invalid_places ve aks ya da boykesit artık kurulamıyorsa geometrinin retleri."
                .into(),
            aliases: vec!["enkesitsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Bir takımın iki km'deki enkesiti".into(),
                input: json!({ "set": "Enkesitler", "stations": [100.0, 120.0] }),
                output: None,
            }],
            ..types::of(crate::ROAD_SECTIONS_QUERY)
        },
        CommandDescriptor {
            title: "Enkesit çiz".into(),
            summary: "Yol projesinin bir kesit takımının enkesitlerini (set: kimliği ya da adı; stations ile yalnız takımın o km'lerindekiler) bir katmana çizgi ve yazı nesneleri olarak yazar, paftaya ve DXF'e gider: görünüşler at'tan (sayfanın sol üstü) başlayarak satırlarda columns tane (yoksa 5), soldan sağa sonra aşağı. Bir görünüş şerit genişliğinde (ötelemenin bir metresi bir çizim birimi) ve takımın en uzun kot aralığı boyunda (kotun bir metresi exaggeration birim, yoksa 1); kıyas kotu en alçak kotun bir metre altı, aşağı yuvarlanmış. \
                      Her görünüşte çerçeve, kot ve öteleme ızgaraları ve sayıları, arazi (siyah; yüzeyin dışı çizilmez), platform ve şevler (kırmızı), eksen, üstünde km, altında eksen kotu ile yarma ve dolgu alanı. Yazılar height mm (yoksa 2,5) yüksekliğinde, çizim ölçeğiyle. \
                      Cevap her görünüşün km'si, çerçevesi, kıyas ve tepe kotu, alanları ile ızgara aralıklarıdır. Tek geri alma adımı “Enkesit çiz”. Retler: not_a_road_project, unknown_section_set, invalid_label, invalid_section_set, invalid_places, no_terrain, layer_not_found, not_a_layer, service_layer, layer_locked, invalid_revision, revision_conflict; uyarılar layer_hidden, section_set_stale, section_open, section_ground_missing."
                .into(),
            aliases: vec!["enkesitciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Enkesitleri 2000, -500'den başlayarak satırda 4 görünüşle çiz".into(),
                input: json!({ "set": "Enkesitler", "layerId": "enkesit", "at": [2000.0, -500.0], "columns": 4 }),
                output: None,
            }],
            ..types::of(crate::ROAD_SECTIONS_DRAW)
        },
        CommandDescriptor {
            title: "Deveri düzenle".into(),
            summary: "Yol projesinin dever çizelgesini (superelevation: kimliği ya da adı; yoksa yeni) yazar, aksına yeniden bağlar ya da kaldırır. Enine eğim her yanda eksenden dışa orandır (−0,025 %−2,5'tir), dışa düşen eksi; normalLeft ve normalRight normal eğimdir. method curves: her kurp için oran rate (eğim oranı, 0,06 %6'dır), geçiş boyu runoff (m, düz taçtan tam devere), teğet payı onTangent (0–1, geçişin kurptan önce kalan payı) ve iç yanda genişleme widening (m); orta eksen etrafında döndürülür: dış yan normalden (NC) düz taca (LC), iç yanla aynı eğime (RC), sonra ikisi birlikte tam devere (FS). method stations: km, sol ve sağ eğim satırları; aralarında doğrusal. \
                      Değerleri KGM'nin standardından ya da projeden kullanıcı yazar; öntanımlı sayı yoktur. Kurbu olmayan PI, normal eğimden küçük oran, kurba sığmayan tam dever, binen geçişler ve aksın dışına taşan geçiş reddedilir; sessiz çözüm yoktur. Yeni çizelgenin kimliği verilen ya da ilk boş d-n. \
                      Tek geri alma adımı “Dever”. Retler: not_a_road_project, unknown_superelevation, unknown_alignment, invalid_superelevation, superelevation_in_use, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["dever".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aksın p1 kurbunda %6 dever, 60 m geçiş klotoidde".into(),
                input: json!({ "operation": "set", "name": "Ana aks deveri", "alignment": "Ana aks", "normalLeft": -0.025,
                    "normalRight": -0.025, "method": { "method": "curves", "curves": [
                        { "pi": "p1", "rate": 0.06, "runoff": 60.0, "onTangent": 0.0 } ] } }),
                output: None,
            }],
            ..types::of(crate::ROAD_SUPERELEVATIONS_EDIT)
        },
        CommandDescriptor {
            title: "Deveri sorgula".into(),
            summary: "Yol projesinin dever çizelgelerini bugün kuruldukları gibi verir; hiçbir şey yazmaz. superelevation verilmezse her çizelgenin raporu (her yanın kırılma noktaları ve genişlemesi, kurpların kritik km'leri NC, LC, RC, FS; kurulamıyorsa nedeni); verilince yalnız onunki ve stations ile o km'lerde sol ve sağ eğim ve genişleme. \
                      Uyarı: superelevation_stale (aks çizelgeden sonra değişti). Retler: not_a_road_project, unknown_superelevation, invalid_places, station_outside, invalid_superelevation."
                .into(),
            aliases: vec!["deversor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "İki km'de eğimler".into(),
                input: json!({ "superelevation": "Ana aks deveri", "stations": [300.0, 400.0] }),
                output: None,
            }],
            ..types::of(crate::ROAD_SUPERELEVATIONS_QUERY)
        },
        CommandDescriptor {
            title: "Deveri denetle".into(),
            summary: "Bir dever çizelgesini tip kesitin şerit genişlikleriyle okur ve kullanıcının sınırlarıyla denetler; hiçbir şey yazmaz. Göreli eğim: şerit kenarının dönme eksenine (çizelgenin pivot'u: eksen, sol, sağ, iç ya da dış kenar; kenar etrafında bütün genişlik döner) göre km başına yükselmesi, eğimin ve genişlemenin kırılma noktaları arasındaki her aralıkta iki yanın en büyüğü, kesin. speed (km/sa) verilirse, verilmezse kurbun kendi proje hızında (PI'nın, yoksa aksın) her kurbun yanal sürtünme ihtiyacı: nokta kütle dengesi V²/(gR) = (e + f)/(1 − e·f), e merkeze doğru eğimi en az olan yanınki (ters eğimli dış yan eksi), g 9,80665; daire kısmında kırılma noktalarında kesin, klotoidde step metrede bir (öntanımlı 1). mostRelative (oran; 0,005 = 1:200) ve mostFriction aşılan yerleri bulgu yapar; sınırlar tasarım standardınındır, KentOS sayı vermez. Cevap: dönme ekseni, göreli eğim satırları, kurpların sürtünmesi (en çok istendiği km, yarıçap, dever), bulgular ve adım. \
                      Uyarı: superelevation_limit_broken. Retler: not_a_road_project, unknown_superelevation, unknown_road_template, invalid_superelevation_check."
                .into(),
            aliases: vec!["deverdenetle".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "80 km/sa, sürtünme en çok 0,14, göreli eğim en dik 1:200".into(),
                input: json!({ "superelevation": "Ana aks deveri", "template": "Tip 1", "speed": 80.0, "mostFriction": 0.14, "mostRelative": 0.005 }),
                output: None,
            }],
            ..types::of(crate::ROAD_SUPERELEVATIONS_CHECK)
        },
        CommandDescriptor {
            title: "Genişletme öner".into(),
            summary: "Bir dever çizelgesinin aksındaki her kurp için tasarım taşıtına göre kaplama genişletmesi önerir; hiçbir şey yazmaz. AASHTO: W_c = N(U + C) + (N − 1)·F_A + Z, genişletme W_c − W_n. N ve W_n tip kesitin şerit sayısı ve teğetteki şerit genişliğidir. U = u + R − √(R² − ΣLᵢ²): taşıtın kararlı durum izi, ΣLᵢ² = L₁² − k² + L₂² (mafsal ötelemesi eksi). F_A = √(R² + A(2L + A)) − R ön çıkıntının genişliğidir, Z = 0,1·V/√R. method: standard (öntanımlı) ya da simple (N(U + C)). Taşıt road.swept.query'ninkidir; track lastiklerin dıştan dışa iz genişliğidir, yoksa taşıtın genişliği alınır. clearance (C, şerit başına), speed, step (yukarı yuvarlama) ve least (bunun altı yazılmaz) standardındır, KentOS sayı vermez; speed verilmezse her kurp kendi proje hızıyla okunur. drive: taşıt her kurpta aks üzerinde sürülür (tractrix) ve ulaştığı en büyük iz söylenir; kararlı duruma varmayan kısa kurpta formülün altında kalır. Cevap: şerit sayısı, teğet genişliği, her kurbun U, F_A, Z, W_c, genişletmesi, önerisi, çizelgedeki genişletmesi ve sürüşü; kararlı dönülemeyen kurplar. \
                      Uyarılar: widening_unturnable, superelevation_stale. Retler: invalid_widening, not_a_road_project, unknown_superelevation, unknown_road_template."
                .into(),
            aliases: vec!["genisletme".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "WB-19 boyutlarında çekici ve römork, 7,2 m'de C 0,9 m, 80 km/sa, 0,1 m'ye yuvarla".into(),
                input: json!({
                    "superelevation": "Ana aks deveri",
                    "template": "Tip 1",
                    "vehicle": { "wheelbase": 6.6, "front": 1.2, "rear": 0.0, "width": 2.59, "trailer": { "kingpin": -0.8, "wheelbase": 12.5, "front": 0.9, "rear": 1.0, "width": 2.59 } },
                    "clearance": 0.9,
                    "speed": 80.0,
                    "step": 0.1,
                    "drive": true
                }),
                output: None,
            }],
            ..types::of(crate::ROAD_SUPERELEVATIONS_WIDEN)
        },
        CommandDescriptor {
            title: "Geçiş öner".into(),
            summary: "Kurplardan kurulan bir dever çizelgesinin her kurbu için geçişi önerir; hiçbir şey yazmaz. Geçiş boyu (runoff) göreli eğimden: kurbun kendi geçişindeki en dik kenar eğimi G çizelgenin dönme ekseni ve genişletmesiyle okunur ve L·G/Δ en kısa geçiştir. Runout L·|n|/e. Klotoid konfordan (Shortt): v·(v²/R − g·e)/C, v = V/3,6; kaydırmadan: √(24·p·R) en az, √(24·p_max·R) en çok. Klotoidli kurpta geçiş klotoidin üstündedir: en az klotoid boyu, teğet payı 0. Klotoidsiz kurpta teğet payı onTangent'tir. Ardışık iki kurbun teğetteki geçişleri (runout + payı) aradaki teğete sığmalıdır. mostRelative, speed, comfort, shift, mostShift, onTangent ve step (yukarı yuvarlama) standardındır, KentOS sayı vermez; speed verilmezse her kurp kendi proje hızıyla okunur. Cevap: her kurbun TS, ST, yarıçap, dever, klotoidleri, şimdiki geçişi ve göreli eğimi, göreli eğimden geçiş, konfor ve kaydırma klotoidleri, önerilen geçiş ve payı, runout ve tam deverli boy; bulgular (spiralShort, spiralLong, full, tangent). \
                      Uyarılar: superelevation_transition_conflict. Retler: invalid_superelevation_transition, not_a_road_project, unknown_superelevation, unknown_road_template."
                .into(),
            aliases: vec!["gecis".into(), "runoff".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "1:200 göreli eğim, 80 km/sa'te C 0,6 m/s³, kaydırma 0,20–1,0 m, teğet payı 0,67, 5 m'ye yuvarla".into(),
                input: json!({
                    "superelevation": "Ana aks deveri",
                    "template": "Tip 1",
                    "mostRelative": 0.005,
                    "speed": 80.0,
                    "comfort": 0.6,
                    "shift": 0.2,
                    "mostShift": 1.0,
                    "onTangent": 0.67,
                    "step": 5.0
                }),
                output: None,
            }],
            ..types::of(crate::ROAD_SUPERELEVATIONS_TRANSITIONS)
        },
        CommandDescriptor {
            title: "Koridoru düzenle".into(),
            summary: "Yol projesinin koridorunu (corridor: kimliği ya da adı; yoksa yeni) yazar, aksına yeniden bağlar ya da kaldırır. Koridor bir aksın üstündedir: boykesiti (profile) eksen kotunu, yüzeyi (surface) şevin buluştuğu araziyi verir; isteğe bağlı dever çizelgesi (superelevation) şeritlerin eğimini; left ve right her yanda arama genişliğidir (m). Bölgeler (regions: from, to aksın istasyonu, m; template tip kesit) kesişmez, boşluk bırakabilir. \
                      Km örneklemesi: bölgenin başı ve sonu, aliymanda tangent aralığının katları, kurp ve klotoidde elemanın curve aralığıyla (sag verilirse kirişin yaydan sapması en çok sag olacak adımla) eşit bölünmesi, yatay geometri noktaları; profilePoints ile boykesitin PVI'leri, düşey kurp uçları, tepe ve çukuru; critical ile dever kritik km'leri; stations ile kullanıcının km'leri. Sonuç saklanmaz, her okumada kurulur. \
                      superelevation \"\" çizelgeyi, sag 0 toleransı kaldırır. Yeni koridorun kimliği verilen ya da ilk boş c-n. Tek geri alma adımı “Koridor”. Retler: not_a_road_project, unknown_corridor, unknown_alignment, unknown_road_profile, unknown_terrain, unknown_superelevation, unknown_road_template, invalid_road_corridor, corridor_in_use (bir kübaj hesabının kullandığı koridor silinmez), invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["koridor".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aksta tek bölgeli koridor, her 20 m ve kurpta 10 m".into(),
                input: json!({ "operation": "set", "name": "Ana koridor", "alignment": "Ana aks", "profile": "Proje kotu",
                    "surface": "Mevcut zemin", "left": 25.0, "right": 25.0, "tangent": 20.0, "curve": 10.0,
                    "regions": [ { "from": 0.0, "to": 300.0, "template": "tk-1" } ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_EDIT)
        },
        CommandDescriptor {
            title: "Platform suyu".into(),
            summary: "Bir koridorun platformunda suyu okur; hiçbir şey yazmaz. Üst yüzeyin şerit ve banket üçgenlerinden eğimi least'ten (oran, kullanıcının; KentOS değer vermez) yatık olanlar: boy eğimi ve enine eğimin suyu bıraktığı yerler, dever geçişinin yatık yeri; km aralıkları, plan alanları ve en küçük eğimleriyle. Her yanın ilk şeridinin enine eğiminin sıfırdan geçtiği km'ler (eksen ile c1 noktası arasında, km'ler arasında doğrusal). Platform kenarlarında (eksen ve bileşenlerin kenarları) iki komşusundan alçak noktalar: suyun toplandığı, ızgara isteyen yerler. Üçgenin eğimi düzleminin en dik eğimidir. \
                      Uyarılar: corridor_flat ve koridorun kendi uyarıları. Retler: not_a_road_project, unknown_corridor, invalid_platform_water."
                .into(),
            aliases: vec!["platformsuyu".into(), "yatikyer".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Platformda %0,5'ten yatık yerler".into(),
                input: json!({ "corridor": "c-2", "least": 0.005 }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_WATER)
        },
        CommandDescriptor {
            title: "Şev uçları".into(),
            summary: "Koridorun her kesitinde iki yanın şevinin araziye nasıl vardığını verir: şev ucu, şevin şerit boyunca araziyi kaç kez kestiği, bir sonraki kesişmenin uzaklığı ve şev ucunun arazinin her metre kot hatasıyla kaç metre kaydığı (1/|m − g|); ya da neden şev ucu olmadığı: menteşede arazi yok, şev araziye varmadan arazi bitiyor, şerit bitiyor. sensitive ile daha duyarlı şev uçları uyarılır. Yalnız okur. \
                      Uyarılar: corridor_daylight_crossings, corridor_daylight_sensitive ve koridorun uyarıları. Retler: not_a_road_project, unknown_corridor, invalid_daylight_check."
                .into(),
            aliases: vec!["sevuclari".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana koridor, 10 m/m'den duyarlılar uyarılsın".into(),
                input: json!({ "corridor": "c-1", "sensitive": 10.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_DAYLIGHTS)
        },
        CommandDescriptor {
            title: "Koridor ön denetimi".into(),
            summary: "Bir koridoru, yüzeyine ve hacmine güvenilmeden önce denetler; hiçbir şey yazmaz. Katlanma: kesitin her noktasının payı 1 + κ·o (κ kurbun eğriliği, o ofset): kurbun iç tarafında yarıçapı aşan nokta 0'ın altına iner, koridor orada kendi üstüne katlanır; margin verilirse altındaki kesitler de söylenir. Örneklenmiş kesitlerin planda kesiştiği aralıklar. Üst yüzeyin km paylaşmayan iki parçasının planda üst üste bindiği yerler (serpantin, dar dönüş): alan ve iki yüzey arasındaki kot. Bitişik bölgelerin aynı km'deki kesitleri kod kod: kot ve plan sıçraması, yalnız birinde olan kodlar (tolerance, yoksa 1 mm). \
                      Uyarılar: corridor_tight, corridor_overlap, corridor_seam, corridor_folded, corridor_stale, corridor_unsolved, corridor_gap, corridor_surface_gone. Retler: not_a_road_project, unknown_corridor, invalid_preflight."
                .into(),
            aliases: vec!["koridordenetimi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana koridor, %20 pay".into(),
                input: json!({ "corridor": "c-1", "margin": 0.2 }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_PREFLIGHT)
        },
        CommandDescriptor {
            title: "Korunan alanlar".into(),
            summary: "Koridorun izini (üst yüzeyin plandaki üçgenleri, şev uçlarına kadar) layers katmanlarındaki alan nesneleriyle (bina parseli, sit alanı, dere yatağı; parçaları ve delikleriyle) karşılaştırır: her alanın ne kadarını kapladığı (m² ve pay), izi alana giren kesitler ve km aralığı, bir kesitin alana giren en uzun boyu. Yalnız okur. Uyarılar: corridor_protected ve koridorun uyarıları. Retler: not_a_road_project, unknown_corridor, invalid_protected_check."
                .into(),
            aliases: vec!["korunanalan".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana koridor ve korunan alanlar katmanı".into(),
                input: json!({ "corridor": "c-1", "layers": ["korunan"] }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_PROTECTED)
        },
        CommandDescriptor {
            title: "Şevli plan çiz".into(),
            summary: "Yol projesinin koridorunu (corridor: kimliği ya da adı) bir katmana şevli kotlu plan olarak çizer: eksen dışındaki öznitelik çizgileri (şerit ve banket kenarları, menteşe, hendek, şev ayağı) köşe kotlarıyla çoklu çizgi; iki ardışık km'de çözülmüş her yanda, aralarındaki tick metrenin (yoksa 5 m) her katında şevin üstünden (yarmada şev ayağı, dolguda menteşe) ayağına doğru şev taraması, çift katlar tam, tekler yarım; çözülmüş her km'de eksen kotu (kırmızı, iki basamak), yol boyunca okunur. Yazı height kâğıt mm (yoksa 2,5). \
                      Tek geri alma adımı “Şevli plan”. Uyarılar: koridorunkiler ve layer_hidden. Retler: not_a_road_project, unknown_corridor, invalid_label, invalid_road_corridor, no_terrain, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["sevliplan".into(), "şevliplan".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana koridorun şevli planı, şev taraması 5 m'de".into(),
                input: json!({ "corridor": "Ana koridor", "layerId": "0", "tick": 5.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_DRAW)
        },
        CommandDescriptor {
            title: "Koridoru sorgula".into(),
            summary: "Yol projesinin koridorlarını bugün kurar ve verir; hiçbir şey yazmaz. Her koridorun km'leri (nedenleriyle), bölgeleri arasındaki boşluklar, çözülmeyen aralıklar (kesit kurulmadı ya da şev araziyle buluşmadı; sol ve sağ ayrı), kesitlerin planda kesiştiği aralıklar, öznitelik çizgileri (axis, left.c1 …, left.hinge, left.ditchToe, left.ditchBottom, left.daylight; km aralığı ve 3B uzunluk), üst yüzeyin üçgen sayısı ve plan alanı; kurulamıyorsa nedeni. corridor ile yalnız biri; points öznitelik çizgilerinin noktalarını, triangles üst yüzeyin üçgenlerini de verir. \
                      Uyarılar: corridor_stale, corridor_unsolved, corridor_folded, corridor_gap, corridor_surface_gone, corridor_superelevation_gone. Retler: not_a_road_project, unknown_corridor, invalid_road_corridor."
                .into(),
            aliases: vec!["koridorsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Bir koridorun öznitelik çizgileri noktalarıyla".into(),
                input: json!({ "corridor": "Ana koridor", "points": true }),
                output: None,
            }],
            ..types::of(crate::ROAD_CORRIDORS_QUERY)
        },
        CommandDescriptor {
            title: "Kübaj hesabını düzenle".into(),
            summary: "Yol projesinin kübaj hesabını (volume: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Kübaj bir koridorun (corridor) hacmidir; yöntem (method): endArea ardışık iki kesit arasında ortalama alan L·(A₀ + A₁)/2 (curve ile kurpta kesitlerin momentleriyle etkin alan A + κQ, Pappus; yalnız endArea), prismoidal iki kesitin ortasında kurulan kesitle L·(A₀ + 4Aₘ + A₁)/6, surfaces koridorun üst yüzeyiyle arazisi arasındaki hacim (üçgenler planda üst üste konur). Kazı ve dolgu ayrıdır. \
                      factors km aralıklarına (from, to aksın istasyonu, m) kazının kabarma (cut) ve dolgunun sıkışma (fill) çarpanını verir; artan, birbirine binmeyen satırlar, çarpan 0'dan büyük, en çok 10; KentOS öntanımlı katsayı vermez. Kesit yöntemlerinde strip km aralıklarına bitkisel toprak kalınlığı (depth, m) verir: kübaj zeminin kalınlık kadar indirilmiş hâline göre, bitkisel toprak hacmi ayrı kalem; bench diş kazısıdır (slope: arazinin enine eğimi bu orandan dikken; 0,2 %20'dir dolgunun altında, height: basamak yüksekliği; hacmi genişlik × yükseklik/2), ayrı kalem, kazı ve dolguya katılmaz; bench null kaldırır. rule kübajın kuralıdır: roadGround Yol–Zemin, formationGround Formasyon–Zemin, roadTopsoil Yol–Bitkisel Toprak, formationTopsoil Formasyon–Bitkisel Toprak; bitkisel topraklı kural strip ister, formasyon kuralı kesit yöntemi ve koridorun her tip kesitinde üstyapı ister; rule yoksa sıyırma varsa Yol–Bitkisel Toprak, yoksa Yol–Zemin. Sıyırma kazısı her kuralda ayrı kalemdir. Kübaj koridorunu izler, başka koridora bağlanmaz, yeniden bağlanmaz. Sonuç saklanmaz, her okumada hesaplanır. \
                      Yeni hesabın kimliği verilen ya da ilk boş v-n. Tek geri alma adımı “Kübaj”. Onaylı kübaj değiştirilmez ve silinmez (volume_approved); önce road.volumes.approve revoke. Bir Brüknerin kullandığı kübaj silinmez (volume_in_use). Retler: not_a_road_project, unknown_volume, volume_approved, volume_in_use, unknown_corridor, invalid_volume, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["kubaj".into(), "kübaj".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana koridorun ortalama alanla kübajı, km 0 – 300 kabarma 1,25 ve sıkışma 0,90".into(),
                input: json!({ "operation": "set", "name": "Ana kübaj", "corridor": "Ana koridor", "method": "endArea",
                    "factors": [ { "from": 0.0, "to": 300.0, "cut": 1.25, "fill": 0.9 } ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_EDIT)
        },
        CommandDescriptor {
            title: "Kübajı sorgula".into(),
            summary: "Yol projesinin kübaj hesaplarını bugün hesaplar ve kübaj cetvelini verir; hiçbir şey yazmaz. Her hesap ne ölçtüğünü basis'te söyler: kuralı (kuralsızda yol üstü ile zemin, sıyırmada sıyrılmış zemin) ve kendisinin mi olduğu, kuralın anlamının sürümü (kentos.volume-rule/1), üst ve alt çizgi (road, formation; ground, topsoil), yanlar (kesit yöntemlerinde şev uçları, yüzey ve ızgara yönteminde koridor yüzeyi), km aralığı, kazının yerinde ve dolgunun sıkışmış olduğu ve yöntemin algoritması adı ve sürümüyle (kentos.end-area/1, kurp düzeltmeli kentos.end-area-curved/1, kentos.prismoidal/1, kentos.tin-overlay/1, kentos.grid-midpoint/1; toplamlar satırların km sırasıyla binary64 toplamıdır). Hesaplanan her kübaj neyden hesaplandığını sources'ta söyler: koridorun, aksının, boykesitinin, bölgelerinin tip kesitlerinin ve dever çizelgesinin bugünkü sürümleri, arazinin bugünkü kaynak özeti (digest) ve son kabul özeti (built). Onaylı kübajın approval'ı, onay kaynaklarını saklıyorsa onaydan beri değişenleri moved'da sayar: her biri türü (corridor, alignment, profile, template, superelevation, surface, algorithm), kimliği (algoritmada adı), onaydaki ve bugünkü sürümü (arazide özeti) ile; onaydan önce saklanmayan kaynaklarda liste yoktur. Kurp düzeltmeli hesapta kazı ve dolgu düzeltilmiş olanlardır, curve düzeltmenin etkisini ve merkezi geçen kesit yüzünden düz kalan aralıkları söyler (volume_curve_past_centre). Her hesabın satırları ardışık iki kesit arasıdır: km'ler, kazı ve dolgu (m³; kesiti çözülmeyen aralıkta yok), aralığın ortasının katsayıları, kabarma ve sıkışmayla düzeltilmiş kazı ve dolgunun birikimli toplamları ve farkı (kütle ordinatı). Toplamlar ham ve düzeltilmiş; surfaces yönteminde kazı ve dolgu plan alanları ve arazinin örtmediği alan; hacmi olmayan aralıklar; sıyırma ve diş kazısı varsa bitkisel toprak ve diş kazısı hacimleri (satırda ve toplamda); kural (rule) varsa adı; tip kesitlerin üstyapısı varsa tabaka hacimleri (layers: ad, malzeme, toplam; satırda tabaka sırasıyla); hesaplanamıyorsa nedeni. volume ile yalnız biri. \
                      Onaylı kübajda onay (approval): onaylı toplamlar, bugünkü toplamların farkı ve değişen, eklenen ya da kalkan aralıklar. Uyarılar: corridor_stale, volume_gap, pavement_unbuilt, volume_uncovered, volume_unfactored, volume_changed. Retler: not_a_road_project, unknown_volume, invalid_volume."
                .into(),
            aliases: vec!["kubajsor".into(), "kübajsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana kübajın cetveli".into(),
                input: json!({ "volume": "Ana kübaj" }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_QUERY)
        },
        CommandDescriptor {
            title: "Kübajı onayla".into(),
            summary: "Yol projesinin kübaj hesabını (volume: kimliği ya da adı) bugün hesaplandığı gibi onaylar: toplamlar ve ardışık iki kesit arası her aralığın kazı ve dolgusu, onay günü (at, YYYY-AA-GG) ve isteğe bağlı not (note) kübajın tanımına yazılır; onay hesabın kaynaklarını (sources: koridor, aks, boykesit, tip kesitler, dever sürümleri, arazinin o anki özeti ve son kabul özeti) ve yöntemin algoritmasını (algorithm, ör. kentos.end-area/1) da saklar (KCAD şema 197). Onaylı kübajın tanımı değişmez ve silinmez; kaynakları (koridor, aks, boykesit, arazi) değişirse road.volumes.query bugünkü hacmi onaylı hâliyle karşılaştırır ve onaydan beri değişen kaynakları approval.moved'da sayar (source, id, then, now). revoke onayı kaldırır. \
                      Tek geri alma adımı “Kübaj onayı”. Retler: not_a_road_project, unknown_volume, volume_not_approved, invalid_volume, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["kubajonayla".into(), "kübajonayla".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana kübajı onayla".into(),
                input: json!({ "volume": "Ana kübaj", "at": "2026-11-03", "note": "Uygulama projesi" }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_APPROVE)
        },
        CommandDescriptor {
            title: "Kübajın belirsizliği".into(),
            summary: "Bir kübaj hesabının (volume) belirsizlik bütçesini okur; hiçbir şey yazmaz. Arazi kotlarının rastgele hatası sigma (m) ve isteğe bağlı sistematik kayması systematic (m) koridorun üst yüzeyi ile arazi arasında her arazi noktasının hacimdeki ağırlığıyla yayılır: ∂V/∂zⱼ = ∫φⱼ dA (kazıda artı, dolguda eksi), σ_V = σ·√Σwⱼ², kayma β·A. Net hacim (kazı − dolgu) kotlara doğrusal: σ'sı kesin; kazı ve dolgunun ayrı σ'sı alanın yarıdan çoğu sıfır çizgisinin 2σ yakınındaysa yaklaşıktır (nearShare). %95 sınırı |β·A| + 1,96σ; accept (yüzde) verilirse her hacmin sınırı payın içinde mi. Yöntemin payı öbür yöntemin hacmidir (ortalama alana prizmoidal, ötekilere ortalama alan); aritmetiğin payı binary64 toplama sınırı n·u·Σ|v|. Her aralığın kendi σ'sı da verilir (aralıklar arazi noktalarını paylaştığından toplanmaz). sigma, systematic ve accept ölçmenin ve sözleşmenindir, KentOS sayı vermez. \
                      Uyarılar: volume_uncertainty_near_zero, volume_uncertainty_over ve kübajın kendi uyarıları (corridor_stale, volume_uncovered, volume_unfactored). Retler: invalid_volume_uncertainty, not_a_road_project, unknown_volume, invalid_volume."
                .into(),
            aliases: vec!["belirsizlik".into(), "kubajbelirsizligi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Kontrol noktalarının RMSE'si 5 cm, GNSS kayması 2 cm, kabul %3".into(),
                input: json!({ "volume": "Ana kübaj", "sigma": 0.05, "systematic": 0.02, "accept": 3.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_UNCERTAINTY)
        },
        CommandDescriptor {
            title: "Dönem metrajı".into(),
            summary: "Bir kübaj hesabının (volume) işinin bir ara ölçüye (survey: arazi yüzeyinin kimliği ya da adı) göre ne kadarının yapıldığını okur; hiçbir şey yazmaz. Tasarım koridorun üst yüzeyi, ilk arazi koridorun yüzeyidir; üçü kesin bindirilir. Yarmada (z_o > z_d) yapılan max(0, z_o − max(z_n, z_d)), kalan max(0, min(z_n, z_o) − z_d), fazla kazı max(0, z_d − z_n); dolguda yapılan max(0, min(z_n, z_d) − z_o), kalan max(0, z_d − max(z_n, z_o)), fazla dolgu max(0, z_n − z_d). Ölçünün örttüğü her yerde yapılan + kalan tasarımın kendi kazısı ve dolgusudur; yarmanın üstüne yığılan ya da dolgu yerinden kazılan malzeme tasarımın işi değildir. previous (önceki ölçü) verilirse onun işi ve dönemin işi (şimdiki eksi önceki: hakedişin kümülatif farkı) de verilir. Yüzeylerin kaynak özetleri (digest), yapılan payı (yüzde), örtülen ve örtülmeyen alan ve her aralığın kendi işi ile örtülmeyen alanı raporlanır. Hacimler yerindedir (kabarma ve sıkışma katsayısı uygulanmaz). \
                      Kotlar: karşılaştırılan yüzeylerin kaynakları (çizimin kendi kotları projenin ayarındaki düşey sistemde, buluttan alınan zemin dosyasının söylediğinde) tek düşey sistemde gösterilmeli; biri bilinmiyorsa ret, assumeHeights: true ile aynı sayılır ve sonuç taslaktır (heights_assumed); bilinen iki ayrı sistem her durumda ret, sıfır ayrım ya da geoit tahmini yapılmaz. Uyarılar: heights_assumed (kotlar varsayımla aynı sayıldı), volume_progress_uncovered (ölçü ilk arazinin örttüğü bir yeri örtmüyor), volume_progress_backward (dönemde yapılan iş eksi). Retler: invalid_volume_progress (ölçü ilk arazi ya da önceki ölçüyle aynı, ya da kurulamıyor), not_a_road_project, unknown_volume, unknown_terrain, unproven_heights (kotların düşey sistemi gösterilemiyor), invalid_volume."
                .into(),
            aliases: vec!["donemmetraji".into(), "arametraj".into(), "hakedismetraji".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ekim ölçüsüne göre, eylül ölçüsünden bu yana".into(),
                input: json!({ "volume": "Ana kübaj", "survey": "Ekim ölçüsü", "previous": "Eylül ölçüsü" }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_PROGRESS)
        },
        CommandDescriptor {
            title: "Alternatifleri karşılaştır".into(),
            summary: "İkiden altıya kadar kübaj hesabını (volumes; ilki taban) yan yana koyar; hiçbir şey yazmaz. Her alternatif için koridor, aks, boykesit ve yüzey revizyonlarıyla, yüzeyin kaynak özeti (digest), aksın uzunluğu, kazı ve dolgu (doğal ve düzeltilmiş) ve onaylıysa onaydan bu yana değişimi; tabana göre uzunluk ve hacim farkı, aksın planda tabandan tolerance (m, öntanımlı 0,01) uzaklaştığı ve kırmızı kotun height (m, öntanımlı 0,01) farklılaştığı km aralıkları, en büyük ayrılmayla. Ayrılma, uzaklığın 1-Lipschitz olmasından yararlanan, kaçırmayan bir yürüyüşle bulunur; 1 cm'den kısa ayrılmalar görünmeyebilir. Kot yalnız iki aksın birlikte gittiği yerde karşılaştırılır. \
                      Uyarı: volume_compare_broken (bir kübaj hesaplanamıyor; hacmi yok). Retler: invalid_volume_compare (ikiden az ya da altıdan çok kübaj, aynı kübaj iki kez, tolerans 0 ya da 10 m'den büyük), not_a_road_project, unknown_volume."
                .into(),
            aliases: vec!["alternatifkarsilastir".into(), "kubajkarsilastir".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Uygulama projesine karşı yarıçapı büyütülmüş alternatif".into(),
                input: json!({ "volumes": ["Ana kübaj", "Geniş kurp"], "tolerance": 0.01 }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_COMPARE)
        },
        CommandDescriptor {
            title: "Aks değişikliğinin etkisi".into(),
            summary: "Bir aksın yeni PI'ları yazılmadan km'lere bağlı her şeye ne yapacağını söyler; hiçbir şey yazmaz. Eski aksın her km'sinin yeri yeni aksa izdüşürülür: toleransın (öntanımlı 1 mm) içindeyse km yeni aksın km'sine taşınır, değilse yer aksın üstünde kalmaz. Yeni aksın dışında kalan eski aralıklar, eski aksın dışında kalan yeni aralıklar, aradaki aralıkların km kayması; boykesit PVI'ları, kesit takımlarının km'leri, koridor bölgelerinin uçları ve km'leri, dever çizelgesinin satırları ve PI'ı kalkan kurpları taşınır ya da çözülmez diye; paralel akslar ve dokunulan koridorlardaki kübaj ve taşıma planları, onaylılar. \
                      Ters çevirme (`reverse`) de sorulur: her km L − s'ye gider, boykesitler ve dever çizelgeleri onunla döner, gerisi eski yönde kalır ve söylenir. Kübaj katsayı ve sıyırma aralıkları, Brükner alanları, uygunsuz aralıkları ve engelleri, menfez, duvar ve pafta takımı km'leri de raporda. \
                      Uyarılar: alignment_impact_unresolved, alignment_impact_approved, alignment_reverse_stale. Retler: not_a_road_project, unknown_alignment, invalid_alignment, invalid_alignment_impact."
                .into(),
            aliases: vec!["aksetkisi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aksın PI'ları".into(),
                input: json!({ "alignment": "g-1", "pis": [
                    { "id": "BA", "x": 0.0, "y": 0.0 },
                    { "id": "BT", "x": 500.0, "y": 0.0 }
                ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_ALIGNMENTS_IMPACT)
        },
        CommandDescriptor {
            title: "Boykesit değişikliğinin etkisi".into(),
            summary: "Bir boykesitin yeni PVI'ları yazılmadan neyi eskiteceğini söyler; hiçbir şey yazmaz. Yeni kırmızı kotun kayıtlı olandan toleranstan (öntanımlı 1 mm) çok ayrıldığı km aralıkları ve en büyük kot farkı; boykesit uzayıp kısalınca yalnız bir çizginin olduğu aralıklar. Bu aralıkların üstündeki koridor bölgeleri, kesit takımlarının km'leri, o koridorlardaki kübajlar ve o kübajlardaki taşıma planları; onaylı olan söylenir, çünkü yazılınca onayı eskir. \
                      Uyarılar: profile_impact_approved. Retler: not_a_road_project, unknown_road_profile, invalid_road_profile, profile_curves_overlap, invalid_profile_impact."
                .into(),
            aliases: vec!["boykesitetkisi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana boykesitin bir PVI'sı 1 m yükselirse".into(),
                input: json!({ "profile": "b-1", "pvis": [
                    { "id": "a", "station": 0.0, "elevation": 102.0 },
                    { "id": "b", "station": 669.0, "elevation": 114.0 }
                ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_PROFILES_IMPACT)
        },
        CommandDescriptor {
            title: "Hacim halleri".into(),
            summary: "Bir kübajın toprağını katsayı satırı satırı üç halde verir; hiçbir şey yazmaz. Kütle korunur: yerinde V m³ kazı ρ_yerinde·V ton tartar, gevşeyince V·ρ_yerinde/ρ_gevşek, sıkışınca V·ρ_yerinde/ρ_sıkışık m³ olur; sıkışık V m³ dolgu yerinde V·ρ_sıkışık/ρ_yerinde, gevşek V·ρ_sıkışık/ρ_gevşek m³ ister. Kütle ordinatı kazıyı ve dolgunun istediğini gevşek hacimle karşılaştırır (katsayılar ya da yoğunluklardan çıkan yerinde/gevşek ve sıkışık/gevşek). Her satırın kaynağı, ölçülen kazı ve dolgu, gevşek hâlleri; yoğunluk verilmişse dolgunun istediği yerinde hacim, kazının yapacağı sıkışık hacim ve iki kütle. 1'den küçük katsayı ve zeminin yapamayacağı yoğunluklar söylenir. \
                      Uyarılar: volume_factor_physics, volume_unfactored, corridor_stale, volume_gap, volume_uncovered. Retler: not_a_road_project, unknown_volume, invalid_volume."
                .into(),
            aliases: vec!["hacimhalleri".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana kübajın hacim halleri".into(),
                input: json!({ "volume": "v-1" }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_STATES)
        },
        CommandDescriptor {
            title: "Kübaj defteri".into(),
            summary: "Kübajın toplamını parçalarına ayırır: aralıkları km'ye (by.step metrelik dilimler) ya da koridorun bölgelerine göre, ortalarından, bütün olarak toplar; gruplar toplamı tam verir. Her malzeme (kazı, dolgu, düzeltilmişleri, bitkisel toprak, diş kazısı, üstyapı tabakaları) bir sütundur. Kazının ve dolgunun en büyük top aralığı payları, boyları ve ortalama alanlarıyla (medyana oranla: büyüklük kesitten mi boydan mı); hacmin yol boyunca yoğunlaşması (Gini, hacmin yarısını ve beşte dördünü taşıyan boy payı); decimals basamağa yuvarlanmış aralıkların toplamı ile yuvarlanmış toplamın farkı. Yalnız okur. \
                      Uyarılar: kübajın kendi uyarıları. Retler: not_a_road_project, unknown_volume, invalid_volume_ledger, invalid_volume."
                .into(),
            aliases: vec!["kubajdefteri".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "100 m'lik dilimler".into(),
                input: json!({ "volume": "v-1", "by": { "kind": "stations", "step": 100.0 }, "top": 5 }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_LEDGER)
        },
        CommandDescriptor {
            title: "Onay geçmişi".into(),
            summary: "Kübajın onaylarını eskiden yeniye verir: biten onaylar onaylandıkları hâliyle, bitiş günü ve nedeniyle (kaldırıldı ya da yeni onay yerine geçti), geçerli onay ayrıca; her onay bir öncekine göre (toplamların farkı, değişen, yeni ve kalkan aralıklar); bugünkü hesap son onaya göre. Onaylı miktar hiç değişmez, silinmez: yeni onay ya da kaldırılan onay geçmişe geçer. Hesaplanamayan kübajın geçmişi yine verilir, nedeniyle. Yalnız okur. Retler: not_a_road_project, unknown_volume."
                .into(),
            aliases: vec!["onaygecmisi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana kübajın onayları".into(),
                input: json!({ "volume": "v-1" }),
                output: None,
            }],
            ..types::of(crate::ROAD_VOLUMES_HISTORY)
        },
        CommandDescriptor {
            title: "Brükneri düzenle".into(),
            summary: "Yol projesinin Brüknerini (haul: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Brükner bir kübaj hesabının (volume) kütle ordinatıdır (birikimli düzeltilmiş kazı eksi dolgu): denge çizgisi balance (m³, öntanımlı 0), serbest taşıma uzaklığı free (m; null kaldırır, yoksa bütün taşıma fazla taşımadır), ödünç ve döküm alanları sites (name, kind borrow ya da waste, station aksın istasyonu, volume m³; ödünç eğriyi yükseltir, döküm düşürür). cost birim fiyatlar: currency para birimi, overhaul fazla taşımanın para/(m³·km)'si, waste ve borrow döküm ve ödüncün para/m³'ü, payload kamyon yükü (m³); null kaldırır. KentOS öntanımlı serbest taşıma ya da fiyat vermez. Brükner kübajını izler, yeniden bağlanmaz ve başka kübaja geçmez.  Uygunsuz malzeme (unsuitable: km aralıklarıyla kazının dolguya konamayan yüzde payı) ve engeller (barriers: ad, km, isteğe bağlı dolaşma m; yoksa kapalı) da yazılır, boş liste kaldırır (KCAD şema 171). \
                      Yeni Brüknerin kimliği verilen ya da ilk boş h-n. Tek geri alma adımı “Brükner”. Retler: not_a_road_project, unknown_haul, unknown_volume, invalid_haul, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["bruckner".into(), "brükner".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana kübajın Brüknerini serbest taşıma 300 m ve bir döküm alanıyla".into(),
                input: json!({ "operation": "set", "name": "Ana Brükner", "volume": "Ana kübaj", "free": 300.0,
                    "sites": [ { "name": "Döküm 1", "kind": "waste", "station": 450.0, "volume": 2000.0 } ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_HAULS_EDIT)
        },
        CommandDescriptor {
            title: "Taşıma planı".into(),
            summary: "Bir Brüknerin kübajındaki toprağı en küçük taşıma momentiyle (m³·m) taşır; hiçbir şey yazmaz. Her aralığın net hacmi (yarmanın dolgudan fazlası ya da eksiği) ortasına, ödünç ve döküm alanları km'lerine konur; alanın hacmi kapasitesidir. Bütün yarma yerleşir, bütün dolgu karşılanır; ödünç alanı en çok kapasitesi kadar verir, döküm alanı alır. En küçük maliyetli akış ardışık en kısa yollarla kesin bulunur; yol bir doğru olduğundan parçaların akışı her yerin verdiği ve aldığıyla belirlidir. Cevap: yerleşiyor mu, yarma ve dolgu fazlası, taşınan, moment ve ortalama uzaklık, alanların kullanımı, parçaların akışı (ileri artı); yerleşmiyorsa karşılanmayan dolgu ve yerleşmeyen yarma. `objective: cost` en düşük maliyeti arar: her yarma–dolgu, yarma–döküm ve ödünç–dolgu çifti bir yay, fiyatı fazla taşıma birim fiyatı × serbest taşımanın ötesindeki uzaklık ve alanın birim fiyatı; aynı maliyette en küçük moment. Cevabın `cost`'u fazla taşıma momenti, kalemler, toplam ve ekonomik taşıma sınırı.  Brüknerde uygunsuz malzeme ya da engel varsa plan malzemeyi ayırır: uygunsuz kazı yalnız döküm alanlarına gider ve döküm yetmezse önce o yerleşir, açık engeli geçen taşıma dolaşmayı da yürür, kapalısını geçemez; rapor uygunsuz kazıyı, dökülemeyeni, momentteki payını, alanların uygunsuz kısmını ve engellerden geçeni verir; ekonomik amaçla birlikte reddedilir. \
                      Uyarılar: haul_plan_infeasible, corridor_stale, volume_gap. Retler: not_a_road_project, unknown_haul, invalid_haul (maliyette fiyat yoksa da)."
                .into(),
            aliases: vec!["tasimaplani".into(), "enkisatasima".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Yan Brüknerin taşıma planı".into(),
                input: json!({ "haul": "h-2" }),
                output: None,
            }],
            ..types::of(crate::ROAD_HAULS_PLAN)
        },
        CommandDescriptor {
            title: "Taşıma planını onayla".into(),
            summary: "Brüknerin taşıma planını objective amacıyla bugün kurulduğu gibi onaylar (at günü, note notu): momenti, taşınan hacmi, maliyeti, her alanın kapasitesi ve kullanılanı, Brüknerin ve kübajın sürümü, kübajın onayı. revoke ile onayı kaldırır. Biten onay geçmişe geçer, silinmez. Sonra okunan plan onaylıyla karşılaştırılır; kapasite, tanım, kübaj ya da plan değişince eskidi der. Tek geri alma adımı “Taşıma planı onayı”. Retler: not_a_road_project, unknown_haul, haul_not_approved, invalid_haul, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["tasimaplanionayla".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "1. hakediş planı".into(),
                input: json!({ "haul": "h-1", "at": "2026-11-05", "note": "1. hakediş" }),
                output: None,
            }],
            ..types::of(crate::ROAD_HAULS_APPROVE)
        },
        CommandDescriptor {
            title: "Taşıma ağı".into(),
            summary: "Bir Brüknerin taşıma ağını okur; hiçbir şey yazmaz. Ağın katmanlarındaki çizgi ve çoklu çizgiler yoldur (yaylar düzleştirilir). İki yol yalnız birinin ucu ötekine bağlantı toleransı (connect) içinde değdiğinde birleşir: ucuna ya da gövdesine (T, öteki orada bölünür); gövdeleri yalnız ekranda kesişen yollar birleşmez ve söylenir. Yol, ucu aksa erişim uzaklığı (reach) içinde olduğu yerde o km'de aksa bağlanır; aksı gövdesiyle kesmek bağlamaz. Konumu verilen alan en yakın yola toleransla bağlanır; aksa en kısa yol (Dijkstra) erişim boyudur. Yolların uzunlukları ve noktaları, aksa bağlandıkları km'ler, birleşmeler, birleşmeyen yerler (kesişme, aksı kesme, boşta uç ve ne kadar açık olduğu), her alanın erişimi ya da neden bağlanmadığı. \
                      Uyarılar: haul_network_gap, haul_site_unconnected. Retler: not_a_road_project, unknown_haul, invalid_haul."
                .into(),
            aliases: vec!["tasimaagi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana Brüknerin taşıma ağı".into(),
                input: json!({ "haul": "h-1" }),
                output: None,
            }],
            ..types::of(crate::ROAD_HAULS_NETWORK)
        },
        CommandDescriptor {
            title: "Taşıma filosu".into(),
            summary: "Bir Brüknerin taşıma planını kamyonlarla yürütür; hiçbir şey yazmaz. Planın akışları taşımalara bölünür (ilk giren ilk çıkar), her taşımayı kullanıcının kamyonu yolun kendi kotlarında (track: profile koridorun boykesiti, ground arazi) yüklü gider, boş döner: Newton'un ikinci yasasıyla, çekiş tekerleğe varan güç ile tahrik tekerleklerinin tutunmasının küçüğü, direnç yuvarlanma ve eğim, hız en yüksek hızın, inişte iniş hızının ve sonda durduran fren eğrisinin altında. Her taşımanın km'leri, hacmi, uzaklığı, kot farkı, yüklü ve boş süresi, çevrimi (yükleme, boşaltma, manevra dahil), seferi (hacim bölü load, yukarı yuvarlanmış) ve denge sayısı (çevrim bölü yükleme: yükleyiciyi boş bırakmayan kamyon sayısı). trucks verilirse tek yükleyicide filo: uyum katsayısı, üretim belirlenimci ve sonlu kaynaklı kuyrukla (süreler üstel; gerçek ikisinin arasında), yükleyicinin meşguliyeti, kamyonun yükleyicide beklemesi, çalışma saatleri (hour: saatte çalışılan dakika). fuel (motorda L/kWh) yakıtı, idle (L/sa) motorun çekmediği süreyi, co2 (kg/L) karbonu katar; trace bir taşımanın hızlarını verir. Değerlerin hiçbiri KentOS'tan gelmez. \
                      Uyarılar: haul_plan_infeasible, corridor_stale, volume_gap. Retler: not_a_road_project, unknown_haul, invalid_haul, invalid_haul_trucks, haul_truck_stalls."
                .into(),
            aliases: vec!["kamyonfilosu".into(), "tasimafilosu".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana Brüknerin planını 6 kamyonla proje kotunda yürüt".into(),
                input: json!({ "haul": "h-1", "track": "profile",
                    "truck": { "empty": 15.0, "gross": 40.0, "power": 300.0, "efficiency": 0.8, "top": 50.0, "downhill": 30.0, "traction": 0.6, "drive": 0.7, "brake": 2.0 },
                    "rolling": 3.0, "load": 15.0, "loading": 2.5, "dumping": 1.0, "spotting": 0.5, "trucks": 6, "hour": 50.0,
                    "fuel": 0.25, "idle": 5.0, "co2": 2.68 }),
                output: None,
            }],
            ..types::of(crate::ROAD_HAULS_TRUCKS)
        },
        CommandDescriptor {
            title: "Brükneri sorgula".into(),
            summary: "Yol projesinin Brüknerlerini bugün okur; hiçbir şey yazmaz. Kütle eğrisi denge çizgisine göre katman katman okunur: denge noktaları, döngüler (ileri ya da geri; km'ler, dengelenen hacim, taşıma momenti m³·m, ortalama taşıma uzaklığı, serbest taşımayı aşan hacim ve moment, ucunda varacak yeri olmayan hacim), toplamlar, döküm ve ödünç; yöntem (method: layers, katman okuması; en iyileme değil); fiyatlıysa maliyet (fazla taşıma, döküm, ödünç, toplam, kamyon seferi); okunamıyorsa nedeni. haul ile yalnız biri; points kütle eğrisinin noktalarını (km, m³; ödünç ve döküm alanında basamak) da verir. \
                      Uyarılar: corridor_stale, volume_gap, haul_unbalanced. Retler: not_a_road_project, unknown_haul, invalid_haul."
                .into(),
            aliases: vec!["brucknersor".into(), "brüknersor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana Brükner noktalarıyla".into(),
                input: json!({ "haul": "Ana Brükner", "points": true }),
                output: None,
            }],
            ..types::of(crate::ROAD_HAULS_QUERY)
        },
        CommandDescriptor {
            title: "Otokorkuluğu düzenle".into(),
            summary: "Yol projesinin otokorkuluğunu (guardrail: kimliği ya da adı; yoksa yeni) yazar, koridoruna yeniden bağlar ya da kaldırır. Otokorkuluk bir koridorun (corridor) her step metrede okunan kesitlerinden çıkar: bir yanın dolgu yüksekliği şev başının şev topuğundan yüksekliği, şevi aradaki yatayın o yüksekliğe oranı (1:n). Kural (rule) projenin kendi tablosudur, KentOS sayı vermez: source standardın ve tablosunun adı (zorunlu), warrants satırları (height en az dolgu yüksekliği m, slope verilirse 1:slope'tan dik şev; herhangi bir satır tutarsa korkuluk gerekir), approach ve leaving gerekli bölümden önce ve sonra eklenen boylar (sağda trafik km yönünde, solda tersine: yaklaşma ucu solda km'nin arkasıdır), gap iki korkuluk arasında bırakılabilecek en az aralık (daha yakınlar birleşir). offset korkuluğun şev başından dışa uzaklığı. \
                      Yeni otokorkuluğun kimliği verilen ya da ilk boş o-n; rebind koridorun bugünkü sürümünü alır. Tek geri alma adımı “Otokorkuluk”. Retler: not_a_road_project, unknown_guardrail, unknown_corridor, invalid_guardrail, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["otokorkuluk".into(), "bariyer".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Otokorkuluğu sorgula".into(),
            summary: "Yol projesinin otokorkuluklarını bugün okur; hiçbir şey yazmaz. Her biri için kuralın kaynağı, okunan kesit sayısı, solda ve sağda km sırasıyla korkuluklar (km'ler ve km yazıları, boy, korkuluğun gerekli olduğu bölüm, koruduğu en yüksek dolgu ve en dik şev) ve her yanın toplam boyu; koridoru değiştiyse guardrail_stale; koridorun kendi uyarıları (corridor_stale, corridor_surface_gone, corridor_unsolved) da gelir. guardrail ile yalnız biri; koridoru okunamıyorsa invalid_guardrail. \
                      Retler: not_a_road_project, unknown_guardrail, invalid_guardrail."
                .into(),
            aliases: vec!["otokorkuluksor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Otokorkuluk çiz".into(),
            summary: "Otokorkuluğun korkuluklarını planda layerId katmanına çoklu çizgi olarak çizer: her kesitte şev başı artı offset dışa, uçları korkuluğun başladığı ve bittiği km'de (şev başı yandaki kesitler arasında doğrusal okunur), koridorun aksına yerleştirilmiş; labels ile her korkuluğun ortasında km'si ve boyu yazılır. Tek geri alma adımı “Otokorkuluk çiz”. \
                      Uyarılar: layer_hidden, guardrail_stale, corridor_stale, corridor_unsolved. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_guardrail, invalid_guardrail, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["otokorkulukciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Menfezi düzenle".into(),
            summary: "Yol projesinin menfezini (culvert: kimliği ya da adı; yoksa yeni) yazar, koridoruna yeniden bağlar ya da kaldırır. Menfez bir koridorun (corridor) km'sinde (station, aksın istasyonu) yolu kesen gövdedir: skew aksın dikinden sapma (derece, sağ ucu ileride artı, ±90'dan küçük), shape boru (kind pipe: diameter iç çap, thickness et, count boru sayısı, spacing borular arası boşluk) ya da kutu (kind box: width ve height göz içi, thickness yan duvar, slab taban ve tavan, cells göz sayısı); invert aksın altındaki akış kotu, slope akış eğimi (oran, 0,02 %2'dir), flow suyun aktığı yan (right ya da left); extend her uçta şev topuğunun ötesine boy, cover istenen en az örtü (denetlenir), material ve roughness (Manning n) tipli öznitelik. Ölçüler projenin; KentOS öntanımlı ölçü vermez. Menfezin km'sinde kesitin iki yanı dolguda olmalı. null cover, material ve roughness'ı kaldırır. \
                      Yeni menfezin kimliği verilen ya da ilk boş m-n; rebind koridorun bugünkü sürümünü alır. Tek geri alma adımı “Menfez”. Retler: not_a_road_project, unknown_culvert, unknown_corridor, invalid_culvert, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["menfez".into(), "culvert".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Menfezi sorgula".into(),
            summary: "Yol projesinin menfezlerini bugün okur; hiçbir şey yazmaz. Her biri için km ve km yazısı, gövdenin iki şev topuğu arası eğik boyu (artı uçlardaki ek boy) ve dış genişliği, uçları (sol ve sağ: gövde boyunca uzaklık, kesitteki öteleme, plandaki yer, akış kotu), suyun girdiği yan (inlet), yolun şev başları arasındaki üst yüzeyinden gövdenin üstüne en az örtü ve ötelemesi, metraj (boru boyu ve gövde betonu). Okunamayan menfez listede boy 0 ile gelir; tek sorulursa invalid_culvert. \
                      Uyarılar: culvert_stale, culvert_cover ve koridorun kendi uyarıları. Retler: not_a_road_project, unknown_culvert, invalid_culvert."
                .into(),
            aliases: vec!["menfezsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Menfez çiz".into(),
            summary: "Menfezin gövdesini planda layerId katmanına çizer: dış genişliğin yarısı kadar iki yandaki kenarları uçlarıyla kapalı çoklu çizgi ve uçları arasında ekseni; labels ile gövde boyunca km, kesit ve boy. Tek geri alma adımı “Menfez çiz”. \
                      Uyarılar: layer_hidden ve okumanın uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_culvert, invalid_culvert, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["menfezciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Menfez hidroliği".into(),
            summary: "Menfezin flow debisinde (m³/s) giriş önündeki su yüksekliğini FHWA HDS-5'in giriş ve çıkış kontrolüyle hesaplar: inlet HDS-5 Tablo A.1 satırı, entranceLoss giriş kaybı ke, roughness Manning n (yoksa menfezinki), tailwater çıkıştaki su derinliği (yoksa 0). weir ile yol savak olur (Cd, boy, kret; kret yoksa gövde üstündeki yolun en yüksek kotu): su kreti aşınca yoldan geçen debi, kret üstünde derinlik, hız ve AIDR tehlike sınıfı (H1–H6). curve ile 0'dan 1,5 × debiye nokta nokta performans eğrisi. Katsayıları KentOS vermez. Yalnız okur. \
                      Uyarılar: culvert_overtopped ve okumanın uyarıları. Retler: not_a_road_project, unknown_culvert, invalid_culvert_hydraulics, invalid_culvert."
                .into(),
            aliases: vec!["menfezhidrolik".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Taşkında yol kapanması".into(),
            summary: "Bir taşkının hidrografını (saat, m³/s; noktalar arası doğrusal) menfezden ve savak sayılan yoldan geçirir (road.culverts.hydraulics'in inlet, entranceLoss, roughness, tailwater ve weir'i): yolun kaç saat su altında kaldığını, küçük binek, büyük binek ve büyük 4×4 araçlara (Shand 2011) ve H2–H6 tehlike sınıflarında kaç saat kapalı olduğunu, eşik debileri ve saat aralıklarıyla verir. range ile debi çarpanı ve Cd aralığında en kısa ve en uzun süreler (köşelerde kesin). Katsayıları ve hidrografı KentOS vermez. Yalnız okur. \
                      Uyarılar: culvert_overtopped, culvert_road_closed ve okumanın uyarıları. Retler: not_a_road_project, unknown_culvert, invalid_culvert_hydraulics, invalid_culvert."
                .into(),
            aliases: vec!["yolkapanma".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Drenajı sorgula".into(),
            summary: "Bir arazi yüzeyinde (surface: kimliği ya da adı) suyun nereden aktığını ve nerede durduğunu okur; hiçbir şey yazmaz. ponds (minDepth m): göletler, kenardan öncelikli taşkınla; dip, taşma seviyesi ve taştığı köşe, derinlik, su alanı ve hacmi. drops: verilen noktalardan su damlası (üçgenlerde en dik iniş, vadide kenar boyunca), yolu, son yeri, boyu, bitişi (lowPoint, flat, edge, outside). catchment: boşaltım noktasının (at ya da culvert: menfezin girişi) havzası, cell aralıklı ızgaranın hücrelerinden su damlası radius eriminden geçenler; hücre sayısı, alan (ızgaranın çözünürlüğünde), dış hatları, en uzak hücreden akış yolu, boyu, düşüsü, ortalama eğimi; runoff (C) ve intensity (mm/sa) ile Rasyonel en yüksek debi Q = C·i·A/3,6; culvert ile menfezin dolu akış kapasitesi (Manning: menfezin eğimi ve pürüzlülüğü, her boru ya da göz) ve debinin kapasiteye oranı. Değerler kullanıcının: KentOS C, i, aralık ya da erim vermez. \
                      Uyarılar: drainage_catchment_empty, culvert_no_roughness, culvert_over_capacity. Retler: not_a_road_project, invalid_drainage, unknown_terrain, unknown_culvert, terrain_unbuildable, invalid_culvert."
                .into(),
            aliases: vec!["drenaj".into(), "havza".into(), "sudamlasi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Drenajı çiz".into(),
            summary: "Bir drenaj sorusunun (query: road.drainage.query'nin girdisi) havzasını ve göletlerini katmana çizer: havzanın dış hatları kapalı çoklu çizgi, akış yolu 3B çoklu çizgi, her göletin dibi kotlu nokta; labels ile boşaltım noktasında havzanın alanı (ha) ve debisi, göletin derinliği. Tek geri alma adımı “Drenaj çiz”. \
                      Uyarılar: sorgunun, layer_hidden. Retler: sorgunun, drainage_nothing, katmanın retleri, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["drenajciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Araç izini sorgula".into(),
            summary: "Bir tasarım aracının (vehicle: dingil aralığı wheelbase, ön dingilin önündeki gövde front, arka dingilin arkasındaki gövde rear, genişlik width; isteğe bağlı trailer: mafsalın arka dingilden geriliği kingpin, mafsaldan römork dingiline wheelbase, römorkun front, rear, width) ön dingilini bir yol boyunca sürer ve izini okur; hiçbir şey yazmaz. Yol path (noktalar), uid (çizimdeki çizgi, açık tek parçalı çoklu çizgi ya da yay) ya da junction (kavşağın çeyreği: junction, quadrant 0–3, bordürden offset uzaklıkta, kollarda approach boyunca düz) olur; reverse sondan sürer. Ön dingil kirişler boyunca her step metrede, yaylar step'ten uzun olmayan kirişlerle; arka dingil ve römork her kirişte kesin traktrisle izler (düşük hız, kaymasız). Cevap: yolun boyu, örnek sayısı, ön, arka ve römork dingilinin izleri, gövdelerin dört köşesinin izleri, arka dingilin ve römorkun en büyük iç kayması, engellere (obstacles: çizimin çizgileri, çoklu çizgileri, yayları, daireleri; kavşakta çeyreğin bordürü de) en az açıklık. Aracın ölçüleri kurumun; KentOS araç vermez. \
                      Uyarılar: swept_touches. Retler: invalid_swept, not_a_road_project, unknown_junction, invalid_junction, entity_not_found."
                .into(),
            aliases: vec!["aracizi".into(), "donusizi".into(), "sweptpath".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Kavşağın çeyreğinde kamyon".into(),
                input: json!({ "vehicle": { "wheelbase": 6.1, "front": 1.2, "rear": 1.8, "width": 2.6 },
                    "junction": { "junction": "j-1", "quadrant": 0, "offset": 1.5, "approach": 20.0 }, "step": 0.5 }),
                output: None,
            }],
            ..types::of(crate::ROAD_SWEPT_QUERY)
        },
        CommandDescriptor {
            title: "Araç izini çiz".into(),
            summary: "Bir araç izi sorusunun (query: road.swept.query'nin girdisi) izlerini katmana çizer: ön dingilin yolu ve gövdelerin köşelerinin izleri çoklu çizgi, every ile her every'inci örnekte (ilk ve son her zaman) gövdeler kapalı çoklu çizgi; labels ile yolun sonunda iç kayma ve açıklık. Tek geri alma adımı “Araç izi çiz”. \
                      Uyarılar: sorgunun, layer_hidden. Retler: sorgunun, invalid_swept (every sıfır), katmanın retleri, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["aracizician".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Her onuncu örnekte gövde".into(),
                input: json!({ "query": { "vehicle": { "wheelbase": 6.1, "front": 1.2, "rear": 1.8, "width": 2.6 },
                    "path": [[0.0, 0.0], [30.0, 0.0], [30.0, 30.0]], "step": 0.5 }, "layerId": "arac", "every": 10, "labels": true }),
                output: None,
            }],
            ..types::of(crate::ROAD_SWEPT_DRAW)
        },
        CommandDescriptor {
            title: "Yüzeyi analiz et".into(),
            summary: "Bir arazi yüzeyinin (surface: kimliği ya da adı) analizini okur; hiçbir şey yazmaz. elevations (m), slopes (yüzde) ve aspects (derece, kuzeyden saat yönünde) aralık sınırlarıyla her aralığın plan ve 3B alanı (kotta üçgenler seviyelerle kırpılır, eğim ve bakıda üçgen bütünüyle aralığına girer; aralık [bᵢ, bᵢ₊₁), sonuncusu kapalı), aralık dışı ve (bakıda) düz alan; pieces ile aralığın parçaları plan çokgeni. roughness: vektör pürüzlülük ölçüsü (VRM, 0 düz, 1'e doğru pürüzlü) köşelerde, ortalaması ve en büyüğü. grid (m): yüzeyden örneklenen rasterde Horn yöntemiyle eğimin üçgenlerinkinden farkı (ortalama, mutlak ortalama, en büyük ve yeri). Aralıklar ve hücre kullanıcının; KentOS değer vermez. \
                      Retler: not_a_road_project, invalid_analysis, unknown_terrain, terrain_unbuildable."
                .into(),
            aliases: vec!["yuzeyanalizi".into(), "egimanalizi".into(), "bakianalizi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Yüzeyleri karşılaştır".into(),
            summary: "İki arazi yüzeyinin farkını okur; hiçbir şey yazmaz. comparison yüzeyinin base yüzeyinden farkı d = z_karşılaştırma − z_taban, karşılaştırmanın planında: iki yüzeyin üçgenleri üst üste kırpılır, her parçada d doğrusal, hacim kesin. Kazı (karşılaştırma tabanın altında) ve dolgu hacmi, net (dolgu − kazı), alanları, iki yüzeyin örttüğü alan ve tabanın dışında kalan alan; en küçük ve en büyük fark ve yeri; ranges (m) ile farkın aralıklarının plan alanı ve aralık dışı. \
                      Malzeme bölgeleri (zones): her biri bir malzemenin yeri olan kapalı nesne (düz kenarlı tek parçalı kapalı çoklu çizgi ya da alan, delikli olabilir), adı ve kendi kazı/dolgu katsayıları (yoksa karşılaştırmanınki, o da yoksa 1); her bölgenin içinde kesin TIN–TIN farkı (alan, örtülen alan, kazı, dolgu, net, katsayılı), bölgelerin dışı (rest, karşılaştırmanın katsayılarıyla) ve malzemeye göre katsayılı toplam (zoned); bölgeler 1 mm²'den çok örtüşemez, ızgara yönteminde istenmez; iki yüzeyin dışına taşan bölge uyarıyla (compare_uncovered). \
                      Kesit yöntemi (method: sections): semti azimuth (derece, kuzeyden saat yönünde; yoksa 0) olan eksene dik paralel kesitler, karşılaştırmanın eksen boyunca ilk yerinden başlayıp interval (m) arayla, sonuncusu son yerinde; her kesitin kazı ve dolgu alanı iki yüzeyin ortak yerinde farkın kesin integralidir (fark sıfırında bölünür). Aks boyunca (axis): çizimdeki bir çizgi ya da tek parçalı açık çoklu çizgi (yaylar dahil), kesitler başından her interval'da ve sonunda (corners ile iç köşelerinde de), aksa dik (kurpta yarıçap doğrultusunda, köşede açıortaya dik), solda left, sağda right metre; boy aks boyunca; cevapta axis, length, her kesitin at'ı ve ends'i; semtle birlikte verilmez. Hacim ardışık iki kesit arasında ortalama alan L·(A₀ + A₁)/2 ya da formula: prismoidal ile ortadaki kesitle L/6·(A₀ + 4·Aₘ + A₁); kesin TIN–TIN exact'te yanında, plan alanları kesin TIN'in. Cevapta interval, azimuth, formula ve sections (uzaklık, kazı alanı, dolgu alanı). Retler (invalid_analysis): kesitte aralık yok ya da 0'dan büyük değil, semt [0, 360) dışında, kesitte fark aralığı ya da malzeme bölgesi, kesit yöntemi olmadan formül, 10 000'den çok kesit. \
                      Kotlar: iki yüzeyin kaynakları (çizimin kendi kotları projenin ayarındaki düşey sistemde, buluttan alınan zemin dosyasının söylediğinde) tek düşey sistemde gösterilmeli; biri bilinmiyorsa ret, assumeHeights: true ile aynı sayılır ve sonuç taslaktır (heights_assumed); bilinen iki ayrı sistem her durumda ret. Uyarılar: heights_assumed, compare_uncovered. Retler: not_a_road_project, invalid_analysis, unknown_terrain, entity_not_found, unproven_heights, terrain_unbuildable."
                .into(),
            aliases: vec!["yuzeyfarki".into(), "yuzeykarsilastir".into(), "tinhacim".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Ölçme kalitesini denetle".into(),
            summary: "Bir arazi yüzeyinin ölçme kalitesini okur; hiçbir şey değiştirmez, ham kayıtlar kalır. near (m): planda bundan yakın köşe çiftleri (aynı yerin iki ölçüsü), yerleri, uzaklıkları ve kot farkları. spikes (radius, limit m): kotu radius içindeki öbür köşelerin ortalamasından limit'ten çok ayrılan köşeler (sivri nokta), en çok ayrılan önce. gaps (m): bir kenarı bundan uzun üçgenler (seyrek ölçü), sayısı, alanı ve yüzeyin en uzun kenarı. checkpoints (layer ve uids: kotlu noktalar; classField ile sınıfları, ör. sert zemin ve bitkili): her noktanın yüzeye farkı (nokta − yüzey) ve her sınıfın ve hepsinin sayısı, yüzey dışı, ortalaması, standart sapması (n − 1), RMSE'si, en küçük ve en büyük farkı; tek RMSE değil, sınıf sınıf. Listeler en çok 1000, sayıları bütün. Sınırlar kullanıcının; KentOS değer vermez.  Her sınıfta RMSE'nin yanında sağlam ölçüler de verilir (Höhle ve Höhle 2009): RMSE'nin %95 aralığı (χ²), medyan, NMAD (1,4826 × medyandan mutlak sapmaların medyanı), |fark|'ın %68,3 ve %95 yüzdelikleri, çarpıklık ve basıklık, sınıfının medyanından 3 NMAD'den uzak noktalar (işaretlenir, çıkarılmaz; uyarı terrain_checkpoints_far); checkpoints.sigma (kontrol noktalarının kendi RMSE'si) verilirse birleşik hata √(RMSE² + σ²).\
                      Retler: not_a_road_project, invalid_analysis, unknown_terrain, terrain_unbuildable, layer_not_found, entity_not_found."
                .into(),
            aliases: vec!["olcmekalitesi".into(), "kontrolnoktasi".into(), "sivrinokta".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Yüzeyi onar".into(),
            summary: "Bir arazi yüzeyinden nokta kayıtlarını yerleriyle dışarıda bırakır (exclude: sivri nokta, iki kez ölçülen) ya da geri alır (restore); çizimin noktaları değişmez, kırık hattın köşesi dışarıda bırakılmaz, nokta kaydırılmaz. Plan önce farkı söyler (onarılmış eksi önceki, onarılmış planda): kazı ve dolgu hacmi, net, değişen alan, en büyük değişiklik ve yeri; köşe ve üçgen sayısı önce ve sonra. Tek geri alma adımı “Yüzeyi onar”; kabul edilmiş yüzey kabul edilmiş kalır. \
                      Retler: not_a_road_project, invalid_repair, unknown_terrain, repair_breakline, repair_not_a_point, terrain_unbuildable, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["yuzeyonar".into(), "noktadislama".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Yüzeyin kapsamı".into(),
            summary: "Bir arazi yüzeyinin proje sınırını ne kadar örttüğünü okur; hiçbir şey yazmaz. Sınır (boundary) çizimin kapalı nesnesidir: düz kenarlı, tek parçalı kapalı çoklu çizgi ya da alan; alanın delikleri sayılmaz; yoksa yüzeyin kendisi. Her üçgen sınırın halkalarıyla kesin kırpılır. Planda kenarı longest'tan uzun üçgen ölçülmemiş, tahmin edilmiş sayılır: noktalar arasında çok geniş boşluğu geçer; longest kullanıcınındır. Cevap: yüzeyin alanı; sınırla sınırın alanı, örtülen, verisiz kalan, dışarıdaki, örtülen payı; örtülenin tahmin edilen kısmı, payı ve üçgen sayısı; içerideki en uzun kenar. \
                      Uyarılar: terrain_no_data. Retler: invalid_coverage, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found."
                .into(),
            aliases: vec!["yuzeykapsam".into(), "verisizalan".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Düşük güvenli alanları çiz".into(),
            summary: "Bir arazi yüzeyinin tahmin edilen alanlarını, planda kenarı longest'tan uzun üçgenlerini, layerId katmanına kapalı çoklu çizgi olarak çizer: üçgenlerin dış çizgileri (yalnız bir seçili üçgenin kenarları), düz giden köşeleri atılmış; dış çizgi saat yönü tersine, delik saat yönünde. ASPRS'in düşük güvenli alan çokgenleridir; longest kullanıcınındır. outline ile yüzeyin kendi dış çizgisi de (verinin olduğu yer), labels ile her alanın alanı ortasında. Tek geri alma adımı “Düşük güvenli alanları çiz”. \
                      Uyarılar: layer_hidden. Retler: invalid_revision, revision_conflict, invalid_coverage, not_a_road_project, unknown_terrain, terrain_unbuildable, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["dusukguven".into(), "tahminalan".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Nokta yoğunluğu".into(),
            summary: "Bir arazi yüzeyinin köşelerini cell metrelik kare hücrelerde sayar; hiçbir şey yazmaz. Hücreler dünyanın başlangıcından cell'in katlarıdır, kenardaki nokta sağ ve üstteki hücrenindir. Merkezi sınırın (boundary: road.terrains.coverage'daki gibi kapalı nesne, alanın delikleri dışarıda) içinde ya da sınır yoksa yüzeyin üstünde olan hücre sayılır. USGS'nin yoğunluk ızgarası budur (hücre nominal nokta aralığının iki katı); cell, least ve share kullanıcınındır. least ile bundan az noktalı hücreler seyrektir; share (0–1) ile noktası olan hücrelerin payı istenene ulaşıyor mu söylenir. Cevap: ızgara (hücre, başlangıç, sütun ve satır), sayılan, noktalı ve boş hücreler, pay, seyrek hücreler, noktalar, alan, ortalama yoğunluk (nokta/m²), en kalabalık hücre, istenen pay tuttu mu. \
                      Uyarılar: terrain_density_short. Retler: invalid_point_density, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found, invalid_coverage."
                .into(),
            aliases: vec!["noktayogunlugu".into(), "yogunlukizgarasi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        // Stok hacmi (plan/map-cad.md MAP-15, docs/adr/3140).
        CommandDescriptor {
            title: "Stok hacmi".into(),
            summary: "Bir yığının (stok) hacmini sınırından çizilen bir tabana göre ölçer; hiçbir şey yazmaz. Yüzey (surface) ve sınır (boundary: road.terrains.coverage'daki gibi düz kenarlı, tek parçalı kapalı nesne, alanın delikleri dışarıda) verilir. Taban (base): lowest, highest, average sınırın dış köşelerinin yüzeydeki kotlarının en alçağında, en yükseğinde ya da ortalamasında yatay düzlem; fit köşelere düşey farkların kareleri toplamı en küçük olan eğimli düzlem; triangulated köşelerin yüzeydeki kotlarıyla dış halkanın içinde üçgenlenmesi (yüzey çekirdeğinin kısıtlı Delaunay üçgenlemesi, her üçgen kendi düzlemi; dört köşe bir çemberdeyse notta söylenir); elevation verilen kotta (elevation) yatay düzlem. Tabanın üstü kazı (yığın), altı dolgudur; toplam ikisinin toplamı. \
                      Yüzeyin her üçgeni sınırın halkalarıyla (üçgenlenmiş tabanda bir de tabanın üçgenleriyle) kırpılır, farkın sıfır çizgisinde bölünür, doğrusal fark parçanın alanı ve birinci momentleriyle kesin tümlenir. Cevap: taban düzlemi (z = a·x + b·y + c; üçgenlenmiş tabanda onun yerine üçgenleri), köşelerin kotları, sınırın alanı, yüzeyin örttüğü ve örtmediği alan, kazı, dolgu, toplam ve alanları. \
                      Uyarılar: terrain_no_data. Retler: invalid_stockpile, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found, invalid_coverage."
                .into(),
            aliases: vec!["stokhacmi".into(), "yiginhacmi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Seyrek alanları çiz".into(),
            summary: "Bir arazi yüzeyinin yoğunluk ızgarasında (road.terrains.density'deki gibi) least'ten az noktalı hücrelerini layerId katmanına kapalı çoklu çizgi olarak çizer: kenarla birleşen hücreler tek alan, dış çizgisi saat yönü tersine, delikleri saat yönünde. cell ve least kullanıcınındır. labels ile her alanın alanı ortasında. Tek geri alma adımı “Seyrek alanları çiz”. \
                      Uyarılar: layer_hidden. Retler: invalid_revision, revision_conflict, invalid_point_density, not_a_road_project, unknown_terrain, terrain_unbuildable, entity_not_found, invalid_coverage, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["seyrekalan".into(), "yogunlukciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Buluttan arazi".into(),
            summary: "Nokta bulutlarından (clouds: bulut nesnelerinin kimlikleri) arazi yüzeyinin noktalarını çıkarır. Yalnız istenen LAS sınıflarının (classes; ASPRS'de 2 zemin) ve dönüşlerin (returns: all, first, last, single) noktaları, area verilmişse kapalı çoklu çizginin ya da alanın içinde kalanlar alınır; bulut bir kez okunur. Noktalar cell metrelik plan ızgarasında seyreltilir: her hücrede merkezine en yakın nokta (eşitlikte ilk okunan), zTolerance ile kotları bundan çok yayılan hücrenin en alçağı ve en yükseği de, near ile yüzeyin kırık hatlarına bu erimdeki her nokta. Kalanlar layerId katmanına kotlarıyla çok noktalı nesneler olarak yazılır (tek geri alma adımı “Buluttan arazi”) ve katman yüzeyin nokta kaynağı olur: surface ile projedeki yüzeye eklenir, name ile yeni yüzey kurulur (breaklines ve boundary ile). Yüzeyin tanımına bulut kaydı yazılır: okunan ve kalan nokta, alanın (ya da hücre kutusunun) kapsaması ve yoğunluğu, atılan noktaların kalan noktaların yüzeyine düşey farkı (en büyük ve karesel ortalama). Değerler kullanıcının: KentOS sınıf, hücre ya da tolerans vermez. Köprü tabliyesi (17) ve üst yapı (19) zemine katılmaz. \
                      Bulut dosyalarının söylediği düşey sistem (WKT'nin VERT_CS'i ya da GeoTIFF anahtarı) kayda vertical olarak yazılır; kaynaklar ya da proje ya da yüzeyin öbür bulutları başka bir sistem söylüyorsa ret (cloud_heights_differ). heights bulutun kotlarını söyler (dosya söylemiyorsa, ör. elipsoit yüksekliği): kalan noktaların kotları cad.crs.transform gibi geoit modelleriyle projenin kotlarına çevrilir (H = h − N) ve kayda heights (from, to) yazılır; projenin kotları bilinmiyorsa heights_unknown, geoit özeti ya da ızgarası yoksa geoid_required ya da geoid_missing, iki ayrı datumda geoit yoksa vertical_unsupported, nokta ızgaranın dışındaysa invalid_cloud_terrain; dosya başka sistem söylüyorsa cloud_heights_differ. Uyarılar: layer_hidden, cloud_class_above_ground, cloud_source_unreadable. Retler: not_a_road_project, not_a_pointcloud, invalid_cloud_terrain, cloud_class_not_ground, unknown_terrain, katmanın retleri, invalid_heights, heights_unknown, geoid_required, geoid_missing, vertical_unsupported, cloud_heights_differ, too_many_cloud_points, cloud_ground_empty, invalid_terrain, terrain_unbuildable, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["buluttanarazi".into(), "bulutyuzey".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Platformu düzenle".into(),
            summary: "Yol projesinin platformunu (platform: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Platform kapalı bir sınırın (corners: köşeler, her iki yönde de) içindeki düzlemdir: base taban noktası (x, y, z), grade eğimi (oran, 0,02 %2'dir), direction yükseldiği yön (derece, +x'ten saat yönü tersine). Kazı (cut) ve dolgu (fill) şevi yatay bölü düşey; step kenar boyunca şev çizgilerinin aralığı, fan dışbükey köşedeki yelpazenin en geniş açısı (derece, en çok 90), reach şevin en uzun erimi; surface tesviye edildiği arazi yüzeyi. Değerler kullanıcının: KentOS öntanımlı şev, aralık ya da erim vermez. \
                      Yeni platformun kimliği verilen ya da ilk boş p-n. Kendini kesen ya da aynı yerde iki köşesi olan sınır reddedilir. Tek geri alma adımı “Platform”. Retler: not_a_road_project, unknown_platform, unknown_terrain, invalid_platform, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["platform".into(), "tesviye".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Platformu sorgula".into(),
            summary: "Yol projesinin platformlarını bugün tesviye eder; hiçbir şey yazmaz. Her biri için sınırı (saat yönü tersine, kotlarıyla), şev çizgileri (başı, araziyle buluştuğu yer, yanı: cut, fill ya da open; köşesi), günışığı halkası, açık çizgi sayısı, platformun ve ayak izinin plan alanı, araziye karşı kazı ve dolgu (m³) ve alanları. Açık çizgi varsa ayak izi ve hacim yok, why nedenini söyler. balance (tek platformla: low, high öteleme aralığı m, tolerance m³) kazı ile dolguyu ikiye bölmeyle eşitleyen ötelemeyi ve tabanın kotunu verir, yazmaz; adım sayısı ve yakınsayıp yakınsamadığıyla. \
                      Uyarılar: platform_open, platform_no_balance. Retler: not_a_road_project, unknown_platform, invalid_platform."
                .into(),
            aliases: vec!["platformsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Platform çiz".into(),
            summary: "Platformu planda layerId katmanına çizer: sınırı ve günışığı çizgisi kotlu kapalı çoklu çizgi, her şev çizgisi bir çizgi; labels ile ortasında tabanın kotu, kazı ve dolgu. Açık çizgiler ve (açık çizgi varken) günışığı çizgisi çizilmez. Tek geri alma adımı “Platform çiz”; yol çizimlerinin kaydına girer. \
                      Uyarılar: layer_hidden, platform_open. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_platform, invalid_platform, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["platformciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "İstinat duvarını düzenle".into(),
            summary: "Yol projesinin istinat duvarını (wall: kimliği ya da adı; yoksa yeni) yazar, koridoruna yeniden bağlar ya da kaldırır. Duvar bir koridorun (corridor) bir yanında (side: left ya da right) from ile to km'leri (aksın istasyonları) arasında yolun şev başında şevin yerine duran konsol duvardır; step her kaç metrede okunduğu (aralığın uçları da). shape: top gövdenin üst kalınlığı, batter gövdenin metrede genişlemesi (arka yüzün eğimi), footing temelin genişliği, base kalınlığı, toe yüzün önüne taşan temel, cover temelin üstündeki zemin, above yol kenarı ile zeminin yükseğinin üstünde kalan (korkuluk payı). Her km'de duvarın üstü yol kenarı ile yüzün altındaki zeminin yükseği artı above, temelin üstü alçağı eksi cover. highest istenen en yüksek gövde (aşılırsa uyarı), material tipli öznitelik. Ölçüler projenin; KentOS öntanımlı ölçü vermez. null highest ve material'ı kaldırır. \
                      Yeni duvarın kimliği verilen ya da ilk boş d-n; rebind koridorun bugünkü sürümünü alır. Tek geri alma adımı “İstinat duvarı”. Retler: not_a_road_project, unknown_retaining_wall, unknown_corridor, invalid_retaining_wall, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["istinat".into(), "retainingwall".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "İstinat duvarını sorgula".into(),
            summary: "Yol projesinin istinat duvarlarını bugün okur; hiçbir şey yazmaz. Her biri için her km'de (rows) km yazısı, yüzün ötelemesi (sağa artı) ve plandaki yeri, yol kenarının ve altındaki zeminin kotu, gövdenin üstü, temelin üstü, gövde yüksekliği, kesitin beton alanı ve dolgu tutup tutmadığı; boyunca yüz boyunca plan boyu, gövde yüzü alanı, beton hacmi (ortalama alan), en yüksek gövde ve km'si. Okunamayan duvar listede boy 0 ile gelir; tek sorulursa invalid_retaining_wall. \
                      Uyarılar: retaining_wall_stale, retaining_wall_high ve koridorun kendi uyarıları. Retler: not_a_road_project, unknown_retaining_wall, invalid_retaining_wall."
                .into(),
            aliases: vec!["istinatsor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "İstinat duvarı çiz".into(),
            summary: "İstinat duvarını planda layerId katmanına çizer: km'lerdeki yüz yerlerinden geçen açık çoklu çizgi ve temelin ön ve arka kenarlarıyla kapalı dış çizgisi; labels ile ortasında km aralığı ve en yüksek gövde. Tek geri alma adımı “İstinat duvarı çiz”. \
                      Uyarılar: layer_hidden ve okumanın uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_retaining_wall, invalid_retaining_wall, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["istinatciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Poz defterini düzenle".into(),
            summary: "Yol projesinin poz defterini yazar ya da kaldırır. Defter kurumun birim fiyat listesidir: source (listenin adı ve yılı, zorunlu), version (sürümü), currency (para birimi), items (her biri code poz numarası kurumun yazdığı gibi, name, unit birimi yazıldığı gibi, isteğe bağlı price birim fiyat) ve rules (her biri measure KentOS'un ölçüsü: guardrailLength, culvertLength, culvertPipes, culvertConcrete, wallLength, wallFace, wallConcrete, volumeCut, volumeFill, volumeFactoredCut, volumeFactoredFill; item pozun numarası; factor çarpan; isteğe bağlı material yalnız o malzemedeki menfez ve duvarlar). KentOS poz ve fiyat vermez. set verilen alanları yazar (yeni defter source, version ve items ister), remove kaldırır; null currency'yi kaldırır. \
                      Tek geri alma adımı “Poz defteri”. Retler: not_a_road_project, no_pay_book, invalid_pay_book, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["pozdefteri".into(), "payitems".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Kurumun listesinden iki poz ve kuralları".into(),
                input: json!({ "operation": "set", "source": "İdarenin birim fiyat listesi", "version": "2026",
                    "currency": "TRY", "items": [
                        { "code": "A-1", "name": "Menfez betonu", "unit": "m³" },
                        { "code": "A-2", "name": "Otokorkuluk", "unit": "m" } ],
                    "rules": [
                        { "measure": "culvertConcrete", "item": "A-1", "factor": 1.0 },
                        { "measure": "guardrailLength", "item": "A-2", "factor": 1.0 } ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_PAY_EDIT)
        },
        CommandDescriptor {
            title: "Poz metrajını sorgula".into(),
            summary: "Poz defterinin her pozunun metrajını bugün okur; hiçbir şey yazmaz. Her kural, ölçüsünü projenin her otokorkuluğundan, menfezinden, istinat duvarından ya da kübajından (malzemesi verilmişse yalnız o malzemedekiler) okur ve çarpanıyla çarpar; poz satırı kaynak satırlarının (lines: tür, kimlik, ad, ölçü, değer, çarpan, miktar, eskimiş mi) toplamıdır; birim fiyatı varsa tutar. total fiyatlı pozların tutarlarının toplamı, unpriced metrajı olup fiyatı olmayan poz sayısıdır. item ile tek poz. \
                      Uyarılar: pay_source_stale (kaynağın koridoru değişti), pay_source_unread (kaynak okunamıyor, metrajı yok). Retler: not_a_road_project, no_pay_book, invalid_pay_book."
                .into(),
            aliases: vec!["pozmetraj".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Bütün pozlar".into(),
                input: json!({}),
                output: None,
            }],
            ..types::of(crate::ROAD_PAY_QUERY)
        },
        CommandDescriptor {
            title: "Ön güzergâh bul".into(),
            summary: "Yol projesinin arazi yüzeyinde (surface: kimliği ya da adı) iki yer (from, to) arasında en düşük maliyetli ön güzergâhı bulur; hiçbir şey yazmaz. Yerlerin çevresinde margin payıyla cell aralıklı ızgaranın düğümlerinde yüzeyin kotu okunur (mikrometreye yuvarlanır); yüzeyin dışındaki ve avoid katmanlarının alanlarındaki düğümlere girilmez. Bir adım (16 komşu: düz, çapraz ve at hamlesi) plan boyu artı climb × aştığı kot farkı tutar; grade'ten (oran, 0,08 %8'dir) dik adım atılmaz. Eşit maliyette önce bulunan yol kalır. tolerance ile yol Douglas–Peucker'la sadeleşir. Cevap: noktalar (başı ve sonu sorulan yerler), plan boyu, toplam kot farkı, en dik bölüm (oran), maliyet, düğüm sayısı ve yerleşen düğümler. Sınırlar kullanıcının; KentOS sınır değeri vermez. Bulunan yol aks değildir: Aksı çizgiye oturt (road.alignments.fit) ile aks olur. \
                      Retler: not_a_road_project, unknown_terrain, invalid_route, route_blocked, route_unreached."
                .into(),
            aliases: vec!["onguzergah".into(), "routefind".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "İki köy arasında, yasak alandan kaçarak".into(),
                input: json!({ "surface": "Mevcut zemin", "from": { "x": 100.0, "y": 100.0 }, "to": { "x": 400.0, "y": 300.0 },
                    "cell": 5.0, "margin": 50.0, "grade": 0.08, "climb": 10.0, "avoid": ["yasak"], "tolerance": 2.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_ROUTES_FIND)
        },
        CommandDescriptor {
            title: "Ön güzergâh çiz".into(),
            summary: "road.routes.find'in bulduğu ön güzergâhı layerId katmanına noktalarının kotlarıyla tek çoklu çizgi olarak çizer; çizgi Aksı çizgiye oturt ile aks olur. Tek geri alma adımı “Ön güzergâh”. \
                      Uyarılar: layer_hidden. Retler: invalid_revision, revision_conflict, road.routes.find'inkiler, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["onguzergahciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ön güzergâhı çiz".into(),
                input: json!({ "surface": "Mevcut zemin", "from": { "x": 100.0, "y": 100.0 }, "to": { "x": 400.0, "y": 300.0 },
                    "cell": 5.0, "margin": 50.0, "grade": 0.08, "climb": 10.0, "layerId": "guzergah" }),
                output: None,
            }],
            ..types::of(crate::ROAD_ROUTES_DRAW)
        },
        CommandDescriptor {
            title: "Kavşağı düzenle".into(),
            summary: "Yol projesinin kavşağını (junction: kimliği ya da adı; yoksa yeni) yazar, kollarının akslarına yeniden bağlar ya da kaldırır. Kavşak iki aksın (legs: her biri alignment kimliği ya da adı, left ve right kenarların aksa uzaklığı) kesişimidir; at kaçıncı kesişim (0: birinci kolun km sırasıyla ilki), kind atGrade (hemzemin: kollar bağlı, dört çeyrekte bordür dönüş yayı) ya da separated (katlı: kollar bağlı değil, yay yok); radius her çeyreğin yarıçapı, radii dört çeyreğin kendi yarıçapları (birinci kolun sağı ile ikincinin sağı, sağ ile sol, sol ile sol, sol ile sağ). Ölçüler projenin; KentOS öntanımlı ölçü vermez. null radii'yi kaldırır. \
                      Yeni kavşağın kimliği verilen ya da ilk boş j-n; kollar aksların bugünkü sürümünü alır, rebind de. Tek geri alma adımı “Kavşak”. Retler: not_a_road_project, unknown_junction, unknown_alignment, invalid_junction, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["kavsak".into(), "junction".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana aks ile yan aksın hemzemin kavşağı".into(),
                input: json!({ "operation": "set", "name": "K-1", "kind": "atGrade", "radius": 12.0,
                    "legs": [ { "alignment": "Ana aks", "left": 5.0, "right": 5.0 },
                              { "alignment": "Yan aks", "left": 3.5, "right": 3.5 } ] }),
                output: None,
            }],
            ..types::of(crate::ROAD_JUNCTIONS_EDIT)
        },
        CommandDescriptor {
            title: "Kavşağı sorgula".into(),
            summary: "Yol projesinin kavşaklarını bugün okur; hiçbir şey yazmaz. Her biri için kesişimin yeri, kolların km'si, km yazısı ve doğrultusu, aralarındaki açı, bağlı olup olmadığı (connected: yalnız hemzemin) ve hemzeminde dört çeyreğin bordür dönüş yayı (kolların yanları, yarıçap, merkez, iki teğet noktası ve kollar boyunca km'leri, yayın açısı ve boyu). Kollar kesişimde teğetleri boyunca düz kabul edilir. Okunamayan kavşak listede kolsuz gelir; tek sorulursa invalid_junction. \
                      Uyarılar: junction_stale (bir kolun aksı değişti), junction_on_curve (bir kol yayların erimi içinde kurpta). Retler: not_a_road_project, unknown_junction, invalid_junction."
                .into(),
            aliases: vec!["kavsaksor".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Bütün kavşaklar".into(),
                input: json!({}),
                output: None,
            }],
            ..types::of(crate::ROAD_JUNCTIONS_QUERY)
        },
        CommandDescriptor {
            title: "Kavşak çiz".into(),
            summary: "Hemzemin kavşağın dört bordür dönüş yayını planda layerId katmanına yay olarak çizer; labels ile kesişimde adı ve açısı. Katlı kavşağın yayı yoktur (invalid_junction). Tek geri alma adımı “Kavşak çiz”. \
                      Uyarılar: layer_hidden ve okumanın uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_junction, invalid_junction, layer_not_found, not_a_layer, layer_locked."
                .into(),
            aliases: vec!["kavsakciz".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Kavşak yazısıyla".into(),
                input: json!({ "junction": "j-1", "layerId": "kavsak", "labels": true }),
                output: None,
            }],
            ..types::of(crate::ROAD_JUNCTIONS_DRAW)
        },
        CommandDescriptor {
            title: "Kavşağın düşey açıklığı".into(),
            summary: "Ayrı seviyeli kavşakta üst yolun altındaki düşey açıklığı okur; hiçbir şey yazmaz. Kesişimde boykesit kotu yüksek kol üst yoldur. Alt yolun genişliği ve kesişimin iki yanındaki km'leri step'ten uzun olmayan eşit aralıklarla bölünür; her ızgara noktası üst yolun aksına izdüşürülür, üst yolun genişliğine düşenler örnektir; her ızgara çizgisinde üst yolun kenarı ikiye bölmeyle bulunur. Açıklık = üst boykesit kotu − depth − alt boykesit kotu. profiles kolların sırasıyla iki boykesit (yoksa her kolun aksının tek boykesiti); depth tabliye derinliği ve minimum gerekli açıklık kullanıcınındır, KentOS sayı vermez. Cevap: üst kol, boykesitler, örnek sayısı, en küçük ve en büyük açıklık yerleriyle (x, y, iki km, iki öteleme, iki kot), aksların kesişimindeki açıklık, short. Boykesit kotu aks kotudur; enine eğim alınmaz. \
                      Uyarılar: junction_stale, profile_stale, junction_clearance_short. Retler: not_a_road_project, unknown_junction, invalid_junction, unknown_road_profile, invalid_road_profile, invalid_clearance."
                .into(),
            aliases: vec!["dusayaciklik".into(), "kopruaciklik".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Üst geçidin altı, 1,2 m tabliye".into(),
                input: json!({ "junction": "Üst geçit", "depth": 1.2, "step": 0.5, "minimum": 4.5 }),
                output: None,
            }],
            ..types::of(crate::ROAD_JUNCTIONS_CLEARANCE)
        },
        CommandDescriptor {
            title: "Kavşağa bağla".into(),
            summary: "Hemzemin kavşakta tali yolun boykesitini ana yolun sırtına bağlar; ana yolun sırtı ve boykesiti olduğu gibi kalır. Tali yol boykesitine eğrisiz üç PVI yazılır: kesişimde (ana yolun boykesit kotu) ve tali yolun ekseninin ana yolun sol ve sağ kenarını kestiği yerlerde (ana yolun o km'deki kotu + enine eğim × kenarın genişliği); iki kenar arasındaki eski PVI'lar kalkar. primary sırtı korunan kol (0 ya da 1); profiles kolların sırasıyla iki boykesit (yoksa aksların tek boykesitleri); ana yolun enine eğimi ya crossfall (sol, sağ; oran, dışa, düşen eksi) ya da superelevation (ana yolun dever çizelgesi), KentOS eğim vermez; maxGradeChange (oran) aşılırsa uyarı. Cevap: bağlar (PVI, tali ve ana km, öteleme, eğim, kot, önceki kot, fark), kaldırılan PVI'lar, bağın çevresindeki eğimler ve bağlardaki eğim değişimi. Tek geri alma adımı “Kavşağa bağla”. \
                      Uyarılar: junction_stale, profile_stale, superelevation_stale, junction_grade_change. Retler: not_a_road_project, unknown_junction, invalid_junction, unknown_road_profile, invalid_road_profile, unknown_superelevation, invalid_superelevation, invalid_tie, invalid_revision, revision_conflict."
                .into(),
            aliases: vec!["kavsakbagla".into(), "talibagla".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::Step,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana yolun sırtı korunur, %2,5 enine eğim".into(),
                input: json!({ "junction": "j-1", "primary": 0, "crossfall": [-0.025, -0.025], "maxGradeChange": 0.04 }),
                output: None,
            }],
            ..types::of(crate::ROAD_JUNCTIONS_TIE)
        },
        CommandDescriptor {
            title: "Kavşakta koridor örtüşmesi".into(),
            summary: "Kavşağın iki koridorunun planda örtüştüğü yeri ve orada iki kez sayılan hacmi okur; hiçbir şey yazmaz. İki koridorun üst yüzeyi (şevleri dahil) dünya koordinatında cell aralıklı ızgaranın hücre ortalarında örneklenir; iki yüzeyin de üstünde kalan hücre örtüşmedir. primary kavşağın alanı kendisinin sayılan kol; öbürü tali koridordur. Tali koridorun yüzeyi kendi arazisiyle karşılaştırılır: örtüşmedeki yarma ve dolgu, iki koridorun kübajı toplanınca iki kez sayılan hacimdir. Cevap: hücre sayısı, alan, yarma, dolgu, arazisiz hücreler, iki tasarım yüzeyinin farkının ortalaması ve en büyüğü yeriyle, her aksta örtüşmenin km aralığı (tali koridorun kırpılacağı yer). corridors kolların sırasıyla iki koridor (yoksa aksların tek koridorları); cell kullanıcınındır. \
                      Uyarılar: junction_stale, corridor_stale, junction_corridors_overlap. Retler: not_a_road_project, unknown_junction, invalid_junction, unknown_corridor, invalid_road_corridor, invalid_overlap."
                .into(),
            aliases: vec!["koridorortusme".into(), "kavsakhacim".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample {
                title: "Ana yol koridoru kavşağın sahibi, 1 m ızgara".into(),
                input: json!({ "junction": "j-1", "primary": 0, "cell": 1.0 }),
                output: None,
            }],
            ..types::of(crate::ROAD_JUNCTIONS_OVERLAP)
        },
        CommandDescriptor {
            title: "Yol projesini sorgula".into(),
            summary: "Yol projesinin ağacını bugün okur; hiçbir şey yazmaz: yüzeyler, akslar (altında boykesitleri, kesit takımları, deverleri, kavşakları), tip kesitler, koridorlar (altında kübajları ve Brükner'leri, korkulukları, menfezleri, duvarları), pafta takımları, poz defteri; yol komutlarının çizimleri ana kaynaklarının altında. Her satırın türü, kimliği, adı, ebeveyninin sırası, durumu (current, new, stale, unbuildable, unsolved, approved, changed, missing, edited, gone) ve nedenleri. Çizim, kaynaklarından biri çizildiğinden beri değişince stale, nesnelerinden biri silinince missing, elle değişince edited, ana kaynağı silinince gone olur. deep yüzeyleri ve koridorları kurar, onaylı kübajları ve Brükner'leri hesaplar. \
                      Harita projesinde de: yüzeyleri, platformları ve onlardan çizilenler (eş yükselti, planda platform, sıfır hattı; sıfır hattı iki yüzeyinin değişimini izler). \
                      Retler: not_a_road_project (yol ve harita projesi değil)."
                .into(),
            aliases: vec!["yolprojesi".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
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
        },
        // İş grafiği (plan/map-cad.md MAP-20, docs/adr/1940).
        CommandDescriptor {
            title: "İş grafiği".into(),
            summary: "Yol ve harita projesinin kaynaktan paftaya zincirini tek grafik olarak okur; hiçbir şey yazmaz. Düğümler: yüzeylerin nokta ve kırık çizgi katmanları (layer), proje ağacının satırları sırasıyla (road.project.query'nin; deep onunki gibi kurar) ve bir çizimi gösteren paftalar (sheet, kitabın sırasıyla). Kenarlar: katman yüzeyi kurar (builds), satır ağaçtaki ebeveyninin üstüne yapılır (basis), çizim kaynaklarından yapılır (source: her kaynağı, main ana kaynağı, kept çizildiğindeki damga, now bugünkü; kaynak yoksa now yok), paftanın sabit görünüşlü haritası çizimin bir nesnesini zemininde gösterir (shows, map haritanın adı; atlas haritası her sayfada başka zemin gösterdiği için dışarıda). \
                      Her çizimin tarifi (recipe): komut, yeniden çizen sürüm, saklanan girdi, yazılan ve bugün duran nesne sayısı, nesnelerin damgası; çizildiği katmanın tanımı (layer: adı, rengi, çizgi türü, kalınlığı, grupları, bütün stili ve adladığı proje çizgi türü; saydamlığı ve karışım kipi, maskesi değil, türü ve yazdırılmıyorsa Yazdır'ı). Güncel olmayan (stale, missing, edited, gone) bir çizimi gösteren pafta stale olur: baskı öncesi denetim onu outdated_drawing ile reddeder. Projenin sistemi (EPSG ve adı), epoku ve kot sistemi; sayılar: çizim, güncel olmayan çizim, pafta, teslim edilemeyen pafta. \
                      Retler: not_a_road_project (yol ve harita projesi değil)."
                .into(),
            aliases: vec!["isgrafigi".into(), "projegrafigi".into(), "lineage".into()],
            effect: CommandEffect::Query,
            hosts: vec![CommandHost::Desktop],
            headless: true,
            requires: vec![CommandRequirement::Document],
            permissions: vec![],
            undo: CommandUndo::None,
            cost: CommandCost::Instant,
            capabilities: None,
            examples: vec![CommandExample { title: "Kaynaktan paftaya zincir".into(), input: json!({}), output: None }],
            ..types::of(crate::ROAD_PROJECT_GRAPH)
        },
        CommandDescriptor {
            title: "Yol çizimlerini yeniden üret".into(),
            summary: "Yol ve harita projesinde yol komutlarının çizimlerini (sıfır hattı dahil) çizildikleri girdiyle yeniden yazar: eski nesneleri silinir, aynı katmana yenileri yazılır, kaydın kaynak damgaları ve nesneleri yenilenir; tek geri alma adımı “Yeniden üret”. drawings verilmezse eskiyen ve nesnesi eksik bütün çizimler; elle değişenler ve kaynağı silinenler left'te nedeniyle kalır. Adıyla verilen elle değişmiş çizim yalnız edited ile yeniden üretilir (değişiklikleri silinir). Çizim komutunun kendi retleri (katman yok ya da kilitli, kaynak çizilmiyor) bütün yazmayı geri alır. İş olarak çalıştırılınca ilerlemesi çizim çizimdir, durdurma çizimler arasında duyulur; durdurulan yeniden üretim hiçbir şey yazmaz (cancelled). regional yalnız değişeni yazar: her çizim önce projenin bir kopyasında yeniden yapılır; nesneleri aynı çıkan çizim yazılmaz (kaydı kaynaklarının bugünkü damgasını alır, nesneleri kimlikleriyle yerinde kalır); değişen çizimde komutun sırasıyla her yeni nesne tıpatıp aynı, alınmamış ilk eski nesnenin yerinde kimliğiyle kalır; yalnız sırada önündeki bir nesne yazılıyorsa ya da daha sonraki bir yerden kalıyorsa ve ikisi öbür sırada başka bir resim çizebiliyorsa yazılır (yalnız tek renk ve saydamlıktaki yazısız çizgi ve çoklu çizgiler her sırada aynı resmi çizer; maskeli yazı, nokta, dolgu sırasını korur); kalan eskiler silinir, kalan yeniler çizimin sırasıyla sona yazılır. Pafta eğrilerinde aynı çıkan eğriler kalır, bir eğri yazılınca ondan sonraki kotlar da yeniden yazılır (maskeleri eğrilerin üstünde kalır). Cevabın her çiziminde kept (yerinde kalan nesne) ve region (silinen ve yazılan nesnelerin kutusu, yazı ekleme noktasıyla: değişen bölge). \
                      Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_drawing, drawing_source_gone, drawing_edited ve çizim komutlarının retleri."
                .into(),
            aliases: vec!["yenidenuret".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        // Tariften üret (plan/map-cad.md MAP-20, docs/adr/3240).
        CommandDescriptor {
            title: "Tariften üret".into(),
            summary: "Bir tarifin (İş grafiği'nin Tarifi kaydet… ile yazdığı road.project.graph cevabı, mutlak .json yolu: path) çizimlerini bu projede çizer; tek geri alma adımı “Tariften üret”. Her çizim tarifteki komutuyla (bu KentOS'un çizdiği sürüm; başkası ret), tarifin sakladığı girdiyle çizilir; girdinin tarifin projesindeki kimlikle andığı kaynak (yüzey, aks, boykesit, koridor…) bu projede adıyla bulunur. Çizimin katmanı: layers'ın tarifin katmanına verdiği bu projenin katmanı; yoksa tarif katmanın tanımını taşıyorsa burada o adlı tek katman (Katmanları çevir gibi büyük küçük harf ayrımsız; iki tane ise sorulur) ya da tarifteki rengi, çizgi türü ve kalınlığıyla eklenen katman (hiçbir çizim ona çizilmezse geri alınır); eski tarifte katmanın kimliği. Eklenen katman tarifteki gruplarına, bütün stiliyle ve proje çizgi türüyle, saydamlığı, karışım kipi, türü ve Yazdır'ıyla eklenir; adıyla bulunan ya da verilen katman kendi görünüşünü korur. Cevabın layers'ı çizimlerin gittiği katmanları ve nasıl bulunduklarını (given, name, id, created) söyler. Projede aynı komutla, aynı ana kaynaktan, aynı katmana çizilmiş çizim varsa çizim left'te exists ile kalır (güncellemesi road.project.rebuild'in). drawings verilirse yalnız o çizimler (tarifteki kimlikleri), hepsi ya da hiçbiri: komutun reddi, tarifin çizimi iletisinde adlanarak bütün yazmayı geri alır; verilmezse bütün çizimler, burada çizilmeyen çizim left'te refused ve komutun sözüyle kalır. Her çizim bu projenin çizimi olarak kaydedilir (kaynak damgaları, nesneleri); İş grafiği'nde ve Proje ağacında görünür. İş olarak ilerleme çizim çizimdir, durdurma çizimler arasında duyulur. \
                      Eklenen katman tarifin değer bileşimlerini, kayıt kurallarını, dizinlerini ve onu düzenleyen formların taslağını da alır (form kimliği burada doluysa -2, -3 …; yayımlamak bu projenindir). addFields ile adıyla bulunan ya da verilen katman tarifin onda olmayan alanlarını kendi alanlarının sonuna alır (listeleri eklenen katmanınki gibi); kendi alanları ve öbür tanımları değişmez; cevapta fieldsAdded, eklenen katmanda formsAdded. \
                      Uyarılar: recipe_other_system (tarif başka sistemdeki projede kaydedilmiş; girdiler aynen alınır), recipe_layer_created (tarifin katmanı tanımıyla eklendi), recipe_layer_fields_added (bulunan katmana tarifin eksik alanları eklendi) ve çizim komutlarının uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, invalid_file_path, file_not_found, invalid_project_recipe, unknown_drawing, unknown_recipe_layer, ambiguous_recipe_layer, layers'ta verilen katmanın layer_not_found, not_a_layer, service_layer, layer_locked'u, çizimin yazdığı nesneyi katmanının türü tutmuyorsa layer_geometry_mismatch (plan da) ve çizim komutlarının retleri."
                .into(),
            aliases: vec!["tariftenuret".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
        CommandDescriptor {
            title: "Kendiliğinden yeniden üret".into(),
            summary: "autoRebuild açıkken bir yazma, eskittiği yol çizimlerini kendi adımında yeniden üretir (uyarı drawings_rebuilt); elle değişenler (drawing_edited) ve üretilemeyenler (drawing_not_rebuilt) kalır ve söylenir. regional: yeniden üretim, elle de kendiliğinden de, yalnız değişeni yazar (true, projenin ilk seçimi) ya da her çizimi bütün çizer (false). Tek geri alma adımı “Kendiliğinden yeniden üret”, “Yalnız değişeni yaz” ya da ikisi birden “Yeniden üretim”. \
                      Retler: invalid_revision, revision_conflict, not_a_road_project, nothing_to_set."
                .into(),
            aliases: vec!["otouret".into()],
            effect: CommandEffect::Document,
            hosts: vec![CommandHost::Desktop],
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
        },
    ]
}
