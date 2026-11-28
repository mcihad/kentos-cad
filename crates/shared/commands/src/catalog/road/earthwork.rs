//! The catalog's descriptors of earthwork: volumes, hauls and pay items.

use super::*;
use serde_json::json;

pub(super) fn road_volumes_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kübaj hesabını düzenle".into(),
        summary: "Yol projesinin kübaj hesabını (volume: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Kübaj bir koridorun (corridor) hacmidir; yöntem (method): endArea ardışık iki kesit arasında ortalama alan L·(A₀ + A₁)/2 (curve ile kurpta kesitlerin momentleriyle etkin alan A + κQ, Pappus; yalnız endArea), prismoidal iki kesitin ortasında kurulan kesitle L·(A₀ + 4Aₘ + A₁)/6, surfaces koridorun üst yüzeyiyle arazisi arasındaki hacim (üçgenler planda üst üste konur). Kazı ve dolgu ayrıdır. \
                  factors km aralıklarına (from, to aksın istasyonu, m) kazının kabarma (cut) ve dolgunun sıkışma (fill) çarpanını verir; artan, birbirine binmeyen satırlar, çarpan 0'dan büyük, en çok 10; KentOS öntanımlı katsayı vermez. Kesit yöntemlerinde strip km aralıklarına bitkisel toprak kalınlığı (depth, m) verir: kübaj zeminin kalınlık kadar indirilmiş hâline göre, bitkisel toprak hacmi ayrı kalem; bench diş kazısıdır (slope: arazinin enine eğimi bu orandan dikken; 0,2 %20'dir dolgunun altında, height: basamak yüksekliği; hacmi genişlik × yükseklik/2), ayrı kalem, kazı ve dolguya katılmaz; bench null kaldırır. rule kübajın kuralıdır: roadGround Yol–Zemin, formationGround Formasyon–Zemin, roadTopsoil Yol–Bitkisel Toprak, formationTopsoil Formasyon–Bitkisel Toprak; bitkisel topraklı kural strip ister, formasyon kuralı kesit yöntemi ve koridorun her tip kesitinde üstyapı ister; rule yoksa sıyırma varsa Yol–Bitkisel Toprak, yoksa Yol–Zemin. Sıyırma kazısı her kuralda ayrı kalemdir. Kübaj koridorunu izler, başka koridora bağlanmaz, yeniden bağlanmaz. Sonuç saklanmaz, her okumada hesaplanır. \
                  Yeni hesabın kimliği verilen ya da ilk boş v-n. Tek geri alma adımı “Kübaj”. Onaylı kübaj değiştirilmez ve silinmez (volume_approved); önce road.volumes.approve revoke. Bir Brüknerin kullandığı kübaj silinmez (volume_in_use). Retler: not_a_road_project, unknown_volume, volume_approved, volume_in_use, unknown_corridor, invalid_volume, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["kubaj".into(), "kübaj".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_volumes_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kübajı sorgula".into(),
        summary: "Yol projesinin kübaj hesaplarını bugün hesaplar ve kübaj cetvelini verir; hiçbir şey yazmaz. Her hesap ne ölçtüğünü basis'te söyler: kuralı (kuralsızda yol üstü ile zemin, sıyırmada sıyrılmış zemin) ve kendisinin mi olduğu, kuralın anlamının sürümü (kentos.volume-rule/1), üst ve alt çizgi (road, formation; ground, topsoil), yanlar (kesit yöntemlerinde şev uçları, yüzey ve ızgara yönteminde koridor yüzeyi), km aralığı, kazının yerinde ve dolgunun sıkışmış olduğu ve yöntemin algoritması adı ve sürümüyle (kentos.end-area/1, kurp düzeltmeli kentos.end-area-curved/1, kentos.prismoidal/1, kentos.tin-overlay/1, kentos.grid-midpoint/1; toplamlar satırların km sırasıyla binary64 toplamıdır). Hesaplanan her kübaj neyden hesaplandığını sources'ta söyler: koridorun, aksının, boykesitinin, bölgelerinin tip kesitlerinin ve dever çizelgesinin bugünkü sürümleri, arazinin bugünkü kaynak özeti (digest) ve son kabul özeti (built). Onaylı kübajın approval'ı, onay kaynaklarını saklıyorsa onaydan beri değişenleri moved'da sayar: her biri türü (corridor, alignment, profile, template, superelevation, surface, algorithm), kimliği (algoritmada adı), onaydaki ve bugünkü sürümü (arazide özeti) ile; onaydan önce saklanmayan kaynaklarda liste yoktur. Kurp düzeltmeli hesapta kazı ve dolgu düzeltilmiş olanlardır, curve düzeltmenin etkisini ve merkezi geçen kesit yüzünden düz kalan aralıkları söyler (volume_curve_past_centre). Her hesabın satırları ardışık iki kesit arasıdır: km'ler, kazı ve dolgu (m³; kesiti çözülmeyen aralıkta yok), aralığın ortasının katsayıları, kabarma ve sıkışmayla düzeltilmiş kazı ve dolgunun birikimli toplamları ve farkı (kütle ordinatı). Toplamlar ham ve düzeltilmiş; surfaces yönteminde kazı ve dolgu plan alanları ve arazinin örtmediği alan; hacmi olmayan aralıklar; sıyırma ve diş kazısı varsa bitkisel toprak ve diş kazısı hacimleri (satırda ve toplamda); kural (rule) varsa adı; tip kesitlerin üstyapısı varsa tabaka hacimleri (layers: ad, malzeme, toplam; satırda tabaka sırasıyla); hesaplanamıyorsa nedeni. volume ile yalnız biri. \
                  Onaylı kübajda onay (approval): onaylı toplamlar, bugünkü toplamların farkı ve değişen, eklenen ya da kalkan aralıklar. Uyarılar: corridor_stale, volume_gap, pavement_unbuilt, volume_uncovered, volume_unfactored, volume_changed. Retler: not_a_road_project, unknown_volume, invalid_volume."
            .into(),
        aliases: vec!["kubajsor".into(), "kübajsor".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_volumes_approve() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kübajı onayla".into(),
        summary: "Yol projesinin kübaj hesabını (volume: kimliği ya da adı) bugün hesaplandığı gibi onaylar: toplamlar ve ardışık iki kesit arası her aralığın kazı ve dolgusu, onay günü (at, YYYY-AA-GG) ve isteğe bağlı not (note) kübajın tanımına yazılır; onay hesabın kaynaklarını (sources: koridor, aks, boykesit, tip kesitler, dever sürümleri, arazinin o anki özeti ve son kabul özeti) ve yöntemin algoritmasını (algorithm, ör. kentos.end-area/1) da saklar (KCAD şema 197). Onaylı kübajın tanımı değişmez ve silinmez; kaynakları (koridor, aks, boykesit, arazi) değişirse road.volumes.query bugünkü hacmi onaylı hâliyle karşılaştırır ve onaydan beri değişen kaynakları approval.moved'da sayar (source, id, then, now). revoke onayı kaldırır. \
                  Tek geri alma adımı “Kübaj onayı”. Retler: not_a_road_project, unknown_volume, volume_not_approved, invalid_volume, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["kubajonayla".into(), "kübajonayla".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_volumes_uncertainty() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kübajın belirsizliği".into(),
        summary: "Bir kübaj hesabının (volume) belirsizlik bütçesini okur; hiçbir şey yazmaz. Arazi kotlarının rastgele hatası sigma (m) ve isteğe bağlı sistematik kayması systematic (m) koridorun üst yüzeyi ile arazi arasında her arazi noktasının hacimdeki ağırlığıyla yayılır: ∂V/∂zⱼ = ∫φⱼ dA (kazıda artı, dolguda eksi), σ_V = σ·√Σwⱼ², kayma β·A. Net hacim (kazı − dolgu) kotlara doğrusal: σ'sı kesin; kazı ve dolgunun ayrı σ'sı alanın yarıdan çoğu sıfır çizgisinin 2σ yakınındaysa yaklaşıktır (nearShare). %95 sınırı |β·A| + 1,96σ; accept (yüzde) verilirse her hacmin sınırı payın içinde mi. Yöntemin payı öbür yöntemin hacmidir (ortalama alana prizmoidal, ötekilere ortalama alan); aritmetiğin payı binary64 toplama sınırı n·u·Σ|v|. Her aralığın kendi σ'sı da verilir (aralıklar arazi noktalarını paylaştığından toplanmaz). sigma, systematic ve accept ölçmenin ve sözleşmenindir, KentOS sayı vermez. \
                  Uyarılar: volume_uncertainty_near_zero, volume_uncertainty_over ve kübajın kendi uyarıları (corridor_stale, volume_uncovered, volume_unfactored). Retler: invalid_volume_uncertainty, not_a_road_project, unknown_volume, invalid_volume."
            .into(),
        aliases: vec!["belirsizlik".into(), "kubajbelirsizligi".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_volumes_progress() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dönem metrajı".into(),
        summary: "Bir kübaj hesabının (volume) işinin bir ara ölçüye (survey: arazi yüzeyinin kimliği ya da adı) göre ne kadarının yapıldığını okur; hiçbir şey yazmaz. Tasarım koridorun üst yüzeyi, ilk arazi koridorun yüzeyidir; üçü kesin bindirilir. Yarmada (z_o > z_d) yapılan max(0, z_o − max(z_n, z_d)), kalan max(0, min(z_n, z_o) − z_d), fazla kazı max(0, z_d − z_n); dolguda yapılan max(0, min(z_n, z_d) − z_o), kalan max(0, z_d − max(z_n, z_o)), fazla dolgu max(0, z_n − z_d). Ölçünün örttüğü her yerde yapılan + kalan tasarımın kendi kazısı ve dolgusudur; yarmanın üstüne yığılan ya da dolgu yerinden kazılan malzeme tasarımın işi değildir. previous (önceki ölçü) verilirse onun işi ve dönemin işi (şimdiki eksi önceki: hakedişin kümülatif farkı) de verilir. Yüzeylerin kaynak özetleri (digest), yapılan payı (yüzde), örtülen ve örtülmeyen alan ve her aralığın kendi işi ile örtülmeyen alanı raporlanır. Hacimler yerindedir (kabarma ve sıkışma katsayısı uygulanmaz). \
                  Kotlar: karşılaştırılan yüzeylerin kaynakları (çizimin kendi kotları projenin ayarındaki düşey sistemde, buluttan alınan zemin dosyasının söylediğinde) tek düşey sistemde gösterilmeli; biri bilinmiyorsa ret, assumeHeights: true ile aynı sayılır ve sonuç taslaktır (heights_assumed); bilinen iki ayrı sistem her durumda ret, sıfır ayrım ya da geoit tahmini yapılmaz. Uyarılar: heights_assumed (kotlar varsayımla aynı sayıldı), volume_progress_uncovered (ölçü ilk arazinin örttüğü bir yeri örtmüyor), volume_progress_backward (dönemde yapılan iş eksi). Retler: invalid_volume_progress (ölçü ilk arazi ya da önceki ölçüyle aynı, ya da kurulamıyor), not_a_road_project, unknown_volume, unknown_terrain, unproven_heights (kotların düşey sistemi gösterilemiyor), invalid_volume."
            .into(),
        aliases: vec!["donemmetraji".into(), "arametraj".into(), "hakedismetraji".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_volumes_compare() -> CommandDescriptor {
    CommandDescriptor {
        title: "Alternatifleri karşılaştır".into(),
        summary: "İkiden altıya kadar kübaj hesabını (volumes; ilki taban) yan yana koyar; hiçbir şey yazmaz. Her alternatif için koridor, aks, boykesit ve yüzey revizyonlarıyla, yüzeyin kaynak özeti (digest), aksın uzunluğu, kazı ve dolgu (doğal ve düzeltilmiş) ve onaylıysa onaydan bu yana değişimi; tabana göre uzunluk ve hacim farkı, aksın planda tabandan tolerance (m, öntanımlı 0,01) uzaklaştığı ve kırmızı kotun height (m, öntanımlı 0,01) farklılaştığı km aralıkları, en büyük ayrılmayla. Ayrılma, uzaklığın 1-Lipschitz olmasından yararlanan, kaçırmayan bir yürüyüşle bulunur; 1 cm'den kısa ayrılmalar görünmeyebilir. Kot yalnız iki aksın birlikte gittiği yerde karşılaştırılır. \
                  Uyarı: volume_compare_broken (bir kübaj hesaplanamıyor; hacmi yok). Retler: invalid_volume_compare (ikiden az ya da altıdan çok kübaj, aynı kübaj iki kez, tolerans 0 ya da 10 m'den büyük), not_a_road_project, unknown_volume."
            .into(),
        aliases: vec!["alternatifkarsilastir".into(), "kubajkarsilastir".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_volumes_states() -> CommandDescriptor {
    CommandDescriptor {
        title: "Hacim halleri".into(),
        summary: "Bir kübajın toprağını katsayı satırı satırı üç halde verir; hiçbir şey yazmaz. Kütle korunur: yerinde V m³ kazı ρ_yerinde·V ton tartar, gevşeyince V·ρ_yerinde/ρ_gevşek, sıkışınca V·ρ_yerinde/ρ_sıkışık m³ olur; sıkışık V m³ dolgu yerinde V·ρ_sıkışık/ρ_yerinde, gevşek V·ρ_sıkışık/ρ_gevşek m³ ister. Kütle ordinatı kazıyı ve dolgunun istediğini gevşek hacimle karşılaştırır (katsayılar ya da yoğunluklardan çıkan yerinde/gevşek ve sıkışık/gevşek). Her satırın kaynağı, ölçülen kazı ve dolgu, gevşek hâlleri; yoğunluk verilmişse dolgunun istediği yerinde hacim, kazının yapacağı sıkışık hacim ve iki kütle. 1'den küçük katsayı ve zeminin yapamayacağı yoğunluklar söylenir. \
                  Uyarılar: volume_factor_physics, volume_unfactored, corridor_stale, volume_gap, volume_uncovered. Retler: not_a_road_project, unknown_volume, invalid_volume."
            .into(),
        aliases: vec!["hacimhalleri".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_volumes_ledger() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kübaj defteri".into(),
        summary: "Kübajın toplamını parçalarına ayırır: aralıkları km'ye (by.step metrelik dilimler) ya da koridorun bölgelerine göre, ortalarından, bütün olarak toplar; gruplar toplamı tam verir. Her malzeme (kazı, dolgu, düzeltilmişleri, bitkisel toprak, diş kazısı, üstyapı tabakaları) bir sütundur. Kazının ve dolgunun en büyük top aralığı payları, boyları ve ortalama alanlarıyla (medyana oranla: büyüklük kesitten mi boydan mı); hacmin yol boyunca yoğunlaşması (Gini, hacmin yarısını ve beşte dördünü taşıyan boy payı); decimals basamağa yuvarlanmış aralıkların toplamı ile yuvarlanmış toplamın farkı. Yalnız okur. \
                  Uyarılar: kübajın kendi uyarıları. Retler: not_a_road_project, unknown_volume, invalid_volume_ledger, invalid_volume."
            .into(),
        aliases: vec!["kubajdefteri".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_volumes_history() -> CommandDescriptor {
    CommandDescriptor {
        title: "Onay geçmişi".into(),
        summary: "Kübajın onaylarını eskiden yeniye verir: biten onaylar onaylandıkları hâliyle, bitiş günü ve nedeniyle (kaldırıldı ya da yeni onay yerine geçti), geçerli onay ayrıca; her onay bir öncekine göre (toplamların farkı, değişen, yeni ve kalkan aralıklar); bugünkü hesap son onaya göre. Onaylı miktar hiç değişmez, silinmez: yeni onay ya da kaldırılan onay geçmişe geçer. Hesaplanamayan kübajın geçmişi yine verilir, nedeniyle. Yalnız okur. Retler: not_a_road_project, unknown_volume."
            .into(),
        aliases: vec!["onaygecmisi".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_hauls_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Brükneri düzenle".into(),
        summary: "Yol projesinin Brüknerini (haul: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Brükner bir kübaj hesabının (volume) kütle ordinatıdır (birikimli düzeltilmiş kazı eksi dolgu): denge çizgisi balance (m³, öntanımlı 0), serbest taşıma uzaklığı free (m; null kaldırır, yoksa bütün taşıma fazla taşımadır), ödünç ve döküm alanları sites (name, kind borrow ya da waste, station aksın istasyonu, volume m³; ödünç eğriyi yükseltir, döküm düşürür). cost birim fiyatlar: currency para birimi, overhaul fazla taşımanın para/(m³·km)'si, waste ve borrow döküm ve ödüncün para/m³'ü, payload kamyon yükü (m³); null kaldırır. KentOS öntanımlı serbest taşıma ya da fiyat vermez. Brükner kübajını izler, yeniden bağlanmaz ve başka kübaja geçmez.  Uygunsuz malzeme (unsuitable: km aralıklarıyla kazının dolguya konamayan yüzde payı) ve engeller (barriers: ad, km, isteğe bağlı dolaşma m; yoksa kapalı) da yazılır, boş liste kaldırır (KCAD şema 171). \
                  Yeni Brüknerin kimliği verilen ya da ilk boş h-n. Tek geri alma adımı “Brükner”. Retler: not_a_road_project, unknown_haul, unknown_volume, invalid_haul, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["bruckner".into(), "brükner".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_hauls_plan() -> CommandDescriptor {
    CommandDescriptor {
        title: "Taşıma planı".into(),
        summary: "Bir Brüknerin kübajındaki toprağı en küçük taşıma momentiyle (m³·m) taşır; hiçbir şey yazmaz. Her aralığın net hacmi (yarmanın dolgudan fazlası ya da eksiği) ortasına, ödünç ve döküm alanları km'lerine konur; alanın hacmi kapasitesidir. Bütün yarma yerleşir, bütün dolgu karşılanır; ödünç alanı en çok kapasitesi kadar verir, döküm alanı alır. En küçük maliyetli akış ardışık en kısa yollarla kesin bulunur; yol bir doğru olduğundan parçaların akışı her yerin verdiği ve aldığıyla belirlidir. Cevap: yerleşiyor mu, yarma ve dolgu fazlası, taşınan, moment ve ortalama uzaklık, alanların kullanımı, parçaların akışı (ileri artı); yerleşmiyorsa karşılanmayan dolgu ve yerleşmeyen yarma. `objective: cost` en düşük maliyeti arar: her yarma–dolgu, yarma–döküm ve ödünç–dolgu çifti bir yay, fiyatı fazla taşıma birim fiyatı × serbest taşımanın ötesindeki uzaklık ve alanın birim fiyatı; aynı maliyette en küçük moment. Cevabın `cost`'u fazla taşıma momenti, kalemler, toplam ve ekonomik taşıma sınırı.  Brüknerde uygunsuz malzeme ya da engel varsa plan malzemeyi ayırır: uygunsuz kazı yalnız döküm alanlarına gider ve döküm yetmezse önce o yerleşir, açık engeli geçen taşıma dolaşmayı da yürür, kapalısını geçemez; rapor uygunsuz kazıyı, dökülemeyeni, momentteki payını, alanların uygunsuz kısmını ve engellerden geçeni verir; ekonomik amaçla birlikte reddedilir. \
                  Uyarılar: haul_plan_infeasible, corridor_stale, volume_gap. Retler: not_a_road_project, unknown_haul, invalid_haul (maliyette fiyat yoksa da)."
            .into(),
        aliases: vec!["tasimaplani".into(), "enkisatasima".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_hauls_approve() -> CommandDescriptor {
    CommandDescriptor {
        title: "Taşıma planını onayla".into(),
        summary: "Brüknerin taşıma planını objective amacıyla bugün kurulduğu gibi onaylar (at günü, note notu): momenti, taşınan hacmi, maliyeti, her alanın kapasitesi ve kullanılanı, Brüknerin ve kübajın sürümü, kübajın onayı. revoke ile onayı kaldırır. Biten onay geçmişe geçer, silinmez. Sonra okunan plan onaylıyla karşılaştırılır; kapasite, tanım, kübaj ya da plan değişince eskidi der. Tek geri alma adımı “Taşıma planı onayı”. Retler: not_a_road_project, unknown_haul, haul_not_approved, invalid_haul, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["tasimaplanionayla".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_hauls_network() -> CommandDescriptor {
    CommandDescriptor {
        title: "Taşıma ağı".into(),
        summary: "Bir Brüknerin taşıma ağını okur; hiçbir şey yazmaz. Ağın katmanlarındaki çizgi ve çoklu çizgiler yoldur (yaylar düzleştirilir). İki yol yalnız birinin ucu ötekine bağlantı toleransı (connect) içinde değdiğinde birleşir: ucuna ya da gövdesine (T, öteki orada bölünür); gövdeleri yalnız ekranda kesişen yollar birleşmez ve söylenir. Yol, ucu aksa erişim uzaklığı (reach) içinde olduğu yerde o km'de aksa bağlanır; aksı gövdesiyle kesmek bağlamaz. Konumu verilen alan en yakın yola toleransla bağlanır; aksa en kısa yol (Dijkstra) erişim boyudur. Yolların uzunlukları ve noktaları, aksa bağlandıkları km'ler, birleşmeler, birleşmeyen yerler (kesişme, aksı kesme, boşta uç ve ne kadar açık olduğu), her alanın erişimi ya da neden bağlanmadığı. \
                  Uyarılar: haul_network_gap, haul_site_unconnected. Retler: not_a_road_project, unknown_haul, invalid_haul."
            .into(),
        aliases: vec!["tasimaagi".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_hauls_trucks() -> CommandDescriptor {
    CommandDescriptor {
        title: "Taşıma filosu".into(),
        summary: "Bir Brüknerin taşıma planını kamyonlarla yürütür; hiçbir şey yazmaz. Planın akışları taşımalara bölünür (ilk giren ilk çıkar), her taşımayı kullanıcının kamyonu yolun kendi kotlarında (track: profile koridorun boykesiti, ground arazi) yüklü gider, boş döner: Newton'un ikinci yasasıyla, çekiş tekerleğe varan güç ile tahrik tekerleklerinin tutunmasının küçüğü, direnç yuvarlanma ve eğim, hız en yüksek hızın, inişte iniş hızının ve sonda durduran fren eğrisinin altında. Her taşımanın km'leri, hacmi, uzaklığı, kot farkı, yüklü ve boş süresi, çevrimi (yükleme, boşaltma, manevra dahil), seferi (hacim bölü load, yukarı yuvarlanmış) ve denge sayısı (çevrim bölü yükleme: yükleyiciyi boş bırakmayan kamyon sayısı). trucks verilirse tek yükleyicide filo: uyum katsayısı, üretim belirlenimci ve sonlu kaynaklı kuyrukla (süreler üstel; gerçek ikisinin arasında), yükleyicinin meşguliyeti, kamyonun yükleyicide beklemesi, çalışma saatleri (hour: saatte çalışılan dakika). fuel (motorda L/kWh) yakıtı, idle (L/sa) motorun çekmediği süreyi, co2 (kg/L) karbonu katar; trace bir taşımanın hızlarını verir. Değerlerin hiçbiri KentOS'tan gelmez. \
                  Uyarılar: haul_plan_infeasible, corridor_stale, volume_gap. Retler: not_a_road_project, unknown_haul, invalid_haul, invalid_haul_trucks, haul_truck_stalls."
            .into(),
        aliases: vec!["kamyonfilosu".into(), "tasimafilosu".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_hauls_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Brükneri sorgula".into(),
        summary: "Yol projesinin Brüknerlerini bugün okur; hiçbir şey yazmaz. Kütle eğrisi denge çizgisine göre katman katman okunur: denge noktaları, döngüler (ileri ya da geri; km'ler, dengelenen hacim, taşıma momenti m³·m, ortalama taşıma uzaklığı, serbest taşımayı aşan hacim ve moment, ucunda varacak yeri olmayan hacim), toplamlar, döküm ve ödünç; yöntem (method: layers, katman okuması; en iyileme değil); fiyatlıysa maliyet (fazla taşıma, döküm, ödünç, toplam, kamyon seferi); okunamıyorsa nedeni. haul ile yalnız biri; points kütle eğrisinin noktalarını (km, m³; ödünç ve döküm alanında basamak) da verir. \
                  Uyarılar: corridor_stale, volume_gap, haul_unbalanced. Retler: not_a_road_project, unknown_haul, invalid_haul."
            .into(),
        aliases: vec!["brucknersor".into(), "brüknersor".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_pay_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Poz defterini düzenle".into(),
        summary: "Yol projesinin poz defterini yazar ya da kaldırır. Defter kurumun birim fiyat listesidir: source (listenin adı ve yılı, zorunlu), version (sürümü), currency (para birimi), items (her biri code poz numarası kurumun yazdığı gibi, name, unit birimi yazıldığı gibi, isteğe bağlı price birim fiyat) ve rules (her biri measure KentOS'un ölçüsü: guardrailLength, culvertLength, culvertPipes, culvertConcrete, wallLength, wallFace, wallConcrete, volumeCut, volumeFill, volumeFactoredCut, volumeFactoredFill; item pozun numarası; factor çarpan; isteğe bağlı material yalnız o malzemedeki menfez ve duvarlar). KentOS poz ve fiyat vermez. set verilen alanları yazar (yeni defter source, version ve items ister), remove kaldırır; null currency'yi kaldırır. \
                  Tek geri alma adımı “Poz defteri”. Retler: not_a_road_project, no_pay_book, invalid_pay_book, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["pozdefteri".into(), "payitems".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_pay_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Poz metrajını sorgula".into(),
        summary: "Poz defterinin her pozunun metrajını bugün okur; hiçbir şey yazmaz. Her kural, ölçüsünü projenin her otokorkuluğundan, menfezinden, istinat duvarından ya da kübajından (malzemesi verilmişse yalnız o malzemedekiler) okur ve çarpanıyla çarpar; poz satırı kaynak satırlarının (lines: tür, kimlik, ad, ölçü, değer, çarpan, miktar, eskimiş mi) toplamıdır; birim fiyatı varsa tutar. total fiyatlı pozların tutarlarının toplamı, unpriced metrajı olup fiyatı olmayan poz sayısıdır. item ile tek poz. \
                  Uyarılar: pay_source_stale (kaynağın koridoru değişti), pay_source_unread (kaynak okunamıyor, metrajı yok). Retler: not_a_road_project, no_pay_book, invalid_pay_book."
            .into(),
        aliases: vec!["pozmetraj".into()],
        effect: CommandEffect::Query,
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
    }
}
