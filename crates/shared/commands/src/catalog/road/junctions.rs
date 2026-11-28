//! The catalog's descriptors of junctions, routes and swept paths.

use super::*;
use serde_json::json;

pub(super) fn road_swept_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Araç izini sorgula".into(),
        summary: "Bir tasarım aracının (vehicle: dingil aralığı wheelbase, ön dingilin önündeki gövde front, arka dingilin arkasındaki gövde rear, genişlik width; isteğe bağlı trailer: mafsalın arka dingilden geriliği kingpin, mafsaldan römork dingiline wheelbase, römorkun front, rear, width) ön dingilini bir yol boyunca sürer ve izini okur; hiçbir şey yazmaz. Yol path (noktalar), uid (çizimdeki çizgi, açık tek parçalı çoklu çizgi ya da yay) ya da junction (kavşağın çeyreği: junction, quadrant 0–3, bordürden offset uzaklıkta, kollarda approach boyunca düz) olur; reverse sondan sürer. Ön dingil kirişler boyunca her step metrede, yaylar step'ten uzun olmayan kirişlerle; arka dingil ve römork her kirişte kesin traktrisle izler (düşük hız, kaymasız). Cevap: yolun boyu, örnek sayısı, ön, arka ve römork dingilinin izleri, gövdelerin dört köşesinin izleri, arka dingilin ve römorkun en büyük iç kayması, engellere (obstacles: çizimin çizgileri, çoklu çizgileri, yayları, daireleri; kavşakta çeyreğin bordürü de) en az açıklık. Aracın ölçüleri kurumun; KentOS araç vermez. \
                  Uyarılar: swept_touches. Retler: invalid_swept, not_a_road_project, unknown_junction, invalid_junction, entity_not_found."
            .into(),
        aliases: vec!["aracizi".into(), "donusizi".into(), "sweptpath".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_swept_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Araç izini çiz".into(),
        summary: "Bir araç izi sorusunun (query: road.swept.query'nin girdisi) izlerini katmana çizer: ön dingilin yolu ve gövdelerin köşelerinin izleri çoklu çizgi, every ile her every'inci örnekte (ilk ve son her zaman) gövdeler kapalı çoklu çizgi; labels ile yolun sonunda iç kayma ve açıklık. Tek geri alma adımı “Araç izi çiz”. \
                  Uyarılar: sorgunun, layer_hidden. Retler: sorgunun, invalid_swept (every sıfır), katmanın retleri, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["aracizician".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_routes_find() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ön güzergâh bul".into(),
        summary: "Yol projesinin arazi yüzeyinde (surface: kimliği ya da adı) iki yer (from, to) arasında en düşük maliyetli ön güzergâhı bulur; hiçbir şey yazmaz. Yerlerin çevresinde margin payıyla cell aralıklı ızgaranın düğümlerinde yüzeyin kotu okunur (mikrometreye yuvarlanır); yüzeyin dışındaki ve avoid katmanlarının alanlarındaki düğümlere girilmez. Bir adım (16 komşu: düz, çapraz ve at hamlesi) plan boyu artı climb × aştığı kot farkı tutar; grade'ten (oran, 0,08 %8'dir) dik adım atılmaz. Eşit maliyette önce bulunan yol kalır. tolerance ile yol Douglas–Peucker'la sadeleşir. Cevap: noktalar (başı ve sonu sorulan yerler), plan boyu, toplam kot farkı, en dik bölüm (oran), maliyet, düğüm sayısı ve yerleşen düğümler. Sınırlar kullanıcının; KentOS sınır değeri vermez. Bulunan yol aks değildir: Aksı çizgiye oturt (road.alignments.fit) ile aks olur. \
                  Retler: not_a_road_project, unknown_terrain, invalid_route, route_blocked, route_unreached."
            .into(),
        aliases: vec!["onguzergah".into(), "routefind".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_routes_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ön güzergâh çiz".into(),
        summary: "road.routes.find'in bulduğu ön güzergâhı layerId katmanına noktalarının kotlarıyla tek çoklu çizgi olarak çizer; çizgi Aksı çizgiye oturt ile aks olur. Tek geri alma adımı “Ön güzergâh”. \
                  Uyarılar: layer_hidden. Retler: invalid_revision, revision_conflict, road.routes.find'inkiler, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["onguzergahciz".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_junctions_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kavşağı düzenle".into(),
        summary: "Yol projesinin kavşağını (junction: kimliği ya da adı; yoksa yeni) yazar, kollarının akslarına yeniden bağlar ya da kaldırır. Kavşak iki aksın (legs: her biri alignment kimliği ya da adı, left ve right kenarların aksa uzaklığı) kesişimidir; at kaçıncı kesişim (0: birinci kolun km sırasıyla ilki), kind atGrade (hemzemin: kollar bağlı, dört çeyrekte bordür dönüş yayı) ya da separated (katlı: kollar bağlı değil, yay yok); radius her çeyreğin yarıçapı, radii dört çeyreğin kendi yarıçapları (birinci kolun sağı ile ikincinin sağı, sağ ile sol, sol ile sol, sol ile sağ). Ölçüler projenin; KentOS öntanımlı ölçü vermez. null radii'yi kaldırır. \
                  Yeni kavşağın kimliği verilen ya da ilk boş j-n; kollar aksların bugünkü sürümünü alır, rebind de. Tek geri alma adımı “Kavşak”. Retler: not_a_road_project, unknown_junction, unknown_alignment, invalid_junction, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["kavsak".into(), "junction".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_junctions_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kavşağı sorgula".into(),
        summary: "Yol projesinin kavşaklarını bugün okur; hiçbir şey yazmaz. Her biri için kesişimin yeri, kolların km'si, km yazısı ve doğrultusu, aralarındaki açı, bağlı olup olmadığı (connected: yalnız hemzemin) ve hemzeminde dört çeyreğin bordür dönüş yayı (kolların yanları, yarıçap, merkez, iki teğet noktası ve kollar boyunca km'leri, yayın açısı ve boyu). Kollar kesişimde teğetleri boyunca düz kabul edilir. Okunamayan kavşak listede kolsuz gelir; tek sorulursa invalid_junction. \
                  Uyarılar: junction_stale (bir kolun aksı değişti), junction_on_curve (bir kol yayların erimi içinde kurpta). Retler: not_a_road_project, unknown_junction, invalid_junction."
            .into(),
        aliases: vec!["kavsaksor".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_junctions_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kavşak çiz".into(),
        summary: "Hemzemin kavşağın dört bordür dönüş yayını planda layerId katmanına yay olarak çizer; labels ile kesişimde adı ve açısı. Katlı kavşağın yayı yoktur (invalid_junction). Tek geri alma adımı “Kavşak çiz”. \
                  Uyarılar: layer_hidden ve okumanın uyarıları. Retler: invalid_revision, revision_conflict, not_a_road_project, unknown_junction, invalid_junction, layer_not_found, not_a_layer, layer_locked."
            .into(),
        aliases: vec!["kavsakciz".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_junctions_clearance() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kavşağın düşey açıklığı".into(),
        summary: "Ayrı seviyeli kavşakta üst yolun altındaki düşey açıklığı okur; hiçbir şey yazmaz. Kesişimde boykesit kotu yüksek kol üst yoldur. Alt yolun genişliği ve kesişimin iki yanındaki km'leri step'ten uzun olmayan eşit aralıklarla bölünür; her ızgara noktası üst yolun aksına izdüşürülür, üst yolun genişliğine düşenler örnektir; her ızgara çizgisinde üst yolun kenarı ikiye bölmeyle bulunur. Açıklık = üst boykesit kotu − depth − alt boykesit kotu. profiles kolların sırasıyla iki boykesit (yoksa her kolun aksının tek boykesiti); depth tabliye derinliği ve minimum gerekli açıklık kullanıcınındır, KentOS sayı vermez. Cevap: üst kol, boykesitler, örnek sayısı, en küçük ve en büyük açıklık yerleriyle (x, y, iki km, iki öteleme, iki kot), aksların kesişimindeki açıklık, short. Boykesit kotu aks kotudur; enine eğim alınmaz. \
                  Uyarılar: junction_stale, profile_stale, junction_clearance_short. Retler: not_a_road_project, unknown_junction, invalid_junction, unknown_road_profile, invalid_road_profile, invalid_clearance."
            .into(),
        aliases: vec!["dusayaciklik".into(), "kopruaciklik".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_junctions_tie() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kavşağa bağla".into(),
        summary: "Hemzemin kavşakta tali yolun boykesitini ana yolun sırtına bağlar; ana yolun sırtı ve boykesiti olduğu gibi kalır. Tali yol boykesitine eğrisiz üç PVI yazılır: kesişimde (ana yolun boykesit kotu) ve tali yolun ekseninin ana yolun sol ve sağ kenarını kestiği yerlerde (ana yolun o km'deki kotu + enine eğim × kenarın genişliği); iki kenar arasındaki eski PVI'lar kalkar. primary sırtı korunan kol (0 ya da 1); profiles kolların sırasıyla iki boykesit (yoksa aksların tek boykesitleri); ana yolun enine eğimi ya crossfall (sol, sağ; oran, dışa, düşen eksi) ya da superelevation (ana yolun dever çizelgesi), KentOS eğim vermez; maxGradeChange (oran) aşılırsa uyarı. Cevap: bağlar (PVI, tali ve ana km, öteleme, eğim, kot, önceki kot, fark), kaldırılan PVI'lar, bağın çevresindeki eğimler ve bağlardaki eğim değişimi. Tek geri alma adımı “Kavşağa bağla”. \
                  Uyarılar: junction_stale, profile_stale, superelevation_stale, junction_grade_change. Retler: not_a_road_project, unknown_junction, invalid_junction, unknown_road_profile, invalid_road_profile, unknown_superelevation, invalid_superelevation, invalid_tie, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["kavsakbagla".into(), "talibagla".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_junctions_overlap() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kavşakta koridor örtüşmesi".into(),
        summary: "Kavşağın iki koridorunun planda örtüştüğü yeri ve orada iki kez sayılan hacmi okur; hiçbir şey yazmaz. İki koridorun üst yüzeyi (şevleri dahil) dünya koordinatında cell aralıklı ızgaranın hücre ortalarında örneklenir; iki yüzeyin de üstünde kalan hücre örtüşmedir. primary kavşağın alanı kendisinin sayılan kol; öbürü tali koridordur. Tali koridorun yüzeyi kendi arazisiyle karşılaştırılır: örtüşmedeki yarma ve dolgu, iki koridorun kübajı toplanınca iki kez sayılan hacimdir. Cevap: hücre sayısı, alan, yarma, dolgu, arazisiz hücreler, iki tasarım yüzeyinin farkının ortalaması ve en büyüğü yeriyle, her aksta örtüşmenin km aralığı (tali koridorun kırpılacağı yer). corridors kolların sırasıyla iki koridor (yoksa aksların tek koridorları); cell kullanıcınındır. \
                  Uyarılar: junction_stale, corridor_stale, junction_corridors_overlap. Retler: not_a_road_project, unknown_junction, invalid_junction, unknown_corridor, invalid_road_corridor, invalid_overlap."
            .into(),
        aliases: vec!["koridorortusme".into(), "kavsakhacim".into()],
        effect: CommandEffect::Query,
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
    }
}
