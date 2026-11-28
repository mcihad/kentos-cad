//! The catalog's descriptors of a road's design: alignments, profiles, templates, sections, superelevation and
//! corridors.

use super::*;
use serde_json::json;

pub(super) fn road_alignments_create() -> CommandDescriptor {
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
    }
}

pub(super) fn road_alignments_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Aksı düzenle".into(),
        summary: "Yol projesinin bir aksını (alignment: kimliği ya da adı) düzenler. set: verilen alanlar (name, pis, stationing, paralel aksta offset, designSpeed) aksınkinin yerini alır; boş stationing km'yi sıfırlar, designSpeed 0 proje hızını kaldırır; proje hızı ve PI'ların speed'i geometri değildir, aksın revizyonu artmaz. reverse: aks ters çevrilir (PI'lar ters sırada, her PI'nın giriş ve çıkış klotoidi yer değiştirir; başlangıç km'si kalır, eşitlikler gider: equations_dropped). remove: aks kalkar, onu izleyen paralel aks varken alignment_in_use. \
                  Cevabın mapping'i düzenlemenin km'lere ne yaptığıdır: her eleman kimliğiyle kept (aynı yerde aynı), moved (aynı ama km'si kaydı), changed (geometrisi değişti), added, removed ya da reversed; önceki ve sonraki km aralığıyla. dependents aksı izleyen paralel akslardır; düzenleme onlardan birini kıvırırsa offset_cusp ile reddedilir. Aksın revizyonu her değişiklikte bir artar. \
                  Tek geri alma adımı “Aksı düzenle”. Retler: not_a_road_project, unknown_alignment, invalid_alignment, alignment_spirals_long, alignment_curves_overlap, invalid_stationing, offset_cusp, alignment_in_use, invalid_revision, revision_conflict."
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
    }
}

pub(super) fn road_alignments_label() -> CommandDescriptor {
    CommandDescriptor {
        title: "Aks km yazısı".into(),
        summary: "Yol projesinin bir aksının (alignment: kimliği ya da adı) km'sini bir katmana çizgi ve yazı nesneleri olarak yazar, paftaya ve DXF'e gider: km eşitliklerinden okunan her yuvarlak every metrelik km'de (yoksa 20) aksı kesen kısa işaret, her major'da (yoksa 100; every'nin tam katı) uzun işaret ve sağında km yazısı (2+100), başlangıç ve bitişte milimetresine km, curves açıksa (varsayılan) kurpların TS, SC, CS, ST noktaları (klotoidsiz kurpta TC, CT) solda km'leriyle. \
                  Kâğıtta işaret her yana 1,5 mm (uzun 3 mm), yazı height mm (yoksa 2,5) yüksekliğinde, çizim ölçeğiyle. Cevap yazılanların aks boyunca sırasıdır: türü (tick, major, start, end ya da noktanın adı), aksın kendi km'si, km yazısı ve metni. \
                  Tek geri alma adımı “Aks km yazısı”. Retler: not_a_road_project, unknown_alignment, invalid_label, layer_not_found, not_a_layer, service_layer, layer_locked, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["kmyaz".into(), "aksyazi".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_profiles_create() -> CommandDescriptor {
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
    }
}

pub(super) fn road_profiles_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Boykesiti düzenle".into(),
        summary: "Yol projesinin bir boykesitini (profile: kimliği ya da adı) düzenler. set: verilen alanlar (name, pvis, surface; boş surface yüzeyi kaldırır) boykesitinkinin yerini alır. rebind: boykesit aksının bugünkü revizyonunu alır, eskimiş olmaktan çıkar; PVI'ler kaydırılmaz. remove: boykesit kalkar.  Kesişmeler (crossings: ad, km, side above/below, elevation alt ya da üst yüzü, clearance açıklık ya da örtü) da yazılır, boş liste kaldırır (KCAD şema 172).\
                  Boykesitin revizyonu her değişiklikte bir artar. Tek geri alma adımı “Boykesiti düzenle”. Retler: not_a_road_project, unknown_road_profile, unknown_terrain, invalid_road_profile, profile_curves_overlap, invalid_revision, revision_conflict."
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
    }
}

pub(super) fn road_alignments_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Aksı denetle".into(),
        summary: "Bir aksı kullanıcının tasarım kurallarıyla denetler; hiçbir şey yazmaz. Kurallar (hepsi isteğe bağlı, verilmeyen denetlenmez; değerler tasarım standardınındır, KentOS sayı vermez): leastRadius (en küçük yarıçap), leastArc (kurbun daire boyu), leastSpiral (klotoid boyu), leastTangent (iki kurp arasındaki aliyman), leastReverse (ters dönen iki kurp arasındaki aliyman; bitişik olan 0), leastBrokenBack (aynı yöne dönen iki kurp arasındaki aliyman; bitişik olan birleşik kurptur, bu değil), mostRadiusRatio (bitişik iki kurbun büyük yarıçapının küçüğüne oranı), kinks (kurpsuz dönen PI). Cevap: ardışık kurp çiftleri (ters mi, bitişik mi, aradaki aliyman ve yeri) ve kırılan kurallar km sırasıyla: kural, PI'ler, km aralığı, bulunan değer, sınır ve sözü. \
                  Uyarılar: design_rule_broken. Retler: not_a_road_project, unknown_alignment, invalid_design_check."
            .into(),
        aliases: vec!["aksdenetle".into(), "tasarimdenetimi".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_profiles_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Boykesiti denetle".into(),
        summary: "Bir boykesiti kullanıcının tasarım kurallarıyla denetler; hiçbir şey yazmaz. Kurallar (hepsi isteğe bağlı, verilmeyen denetlenmez; değerler tasarım standardınındır, KentOS sayı vermez): mostGrade ve leastGrade (iki PVI arasındaki en dik ve en yatık eğim, oran, iki yöne), leastCrestK ve leastSagK (tepe ve çukur kurbun en küçük K'si, m/%), leastCurve (düşey kurbun yatay boyu), leastGradeLength (iki kurp arasındaki düz eğim). Cevap: kırılan kurallar km sırasıyla: kural, PVI'ler, km aralığı, bulunan değer, sınır ve sözü.  Boykesitin kesişmeleri de denetlenir: açıklığı ya da örtüsü yetmeyen her kesişme clearance kuralıyla bulgu olur; kesişmesi olan boykesit başka kural verilmeden de denetlenir.\
                  Uyarılar: design_rule_broken, profile_stale. Retler: not_a_road_project, unknown_road_profile, invalid_design_check."
            .into(),
        aliases: vec!["boykesitdenetle".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_profiles_lengths() -> CommandDescriptor {
    CommandDescriptor {
        title: "Düşey kurp boyu öner".into(),
        summary: "Bir boykesitin her düşey kurbu için verilen ölçütlerin istediği en kısa boyu ve öneriyi verir; hiçbir şey yazmaz. speed verilmezse boykesitin aksının proje hızıdır. Durma görüş mesafesi v·t + v²/(2(a + g·G)), v = speed/3,6, g 9,80665 (time ve decel; grades ile yaklaşma eğimlerinde, iki yönün uzunu). Tepe (eye, object): S ≤ L için L = A·S²/(200(√h₁ + √h₂)²), S > L için 2S − 200(√h₁ + √h₂)²/A; passing ile geçme görüşü (nesne göz yüksekliğinde). Çukur far (headlight, beam derece): L = A·S²/(200(h + S·tan β)) ya da 2S − 200(h + S·tan β)/A; konfor (accel): A·V²/(1296·a). Bisektris (external): 800·E/A. Eğimler görüşü kendi verirse 0. Değerlerin hepsi standardın ya da kullanıcının; KentOS sayı vermez. Cevap: düz yoldaki durma mesafesi; her kurbun tepe ya da çukur oluşu, A, şimdiki boyu (dairenin aynı K'li parabol boyu R·|A|/100), ölçütlerin boyları, belirleyen ölçüt, gereken ve step'e yukarı yuvarlanmış önerilen boy, kısa olup olmadığı. \
                  Uyarılar: profile_stale, vertical_curve_short. Retler: invalid_profile_lengths, not_a_road_project, unknown_road_profile."
            .into(),
        aliases: vec!["kurpboyu".into(), "dusaykurpboyu".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_profiles_sight() -> CommandDescriptor {
    CommandDescriptor {
        title: "Görüş mesafesi".into(),
        summary: "Bir boykesitte görüş mesafesini okur; hiçbir şey yazmaz. from'dan to'ya (iç km, m; yoksa boykesitin uçları) her step metrede ve to'da: profilin eye metre üstündeki gözden, profilin object metre üstündeki nesnenin ileride (forward), geride (backward) ya da ikisinde (side, öntanımlı both) reach metreye kadar ne kadar uzaktan göründüğü. Görüş çizgisi km–kot düzlemindedir; profil çizginin üstüne çıktığı yerde kapanır: her parçada kesin (eğimin uçları, parabolün ve dairenin çizgiyle aynı eğimdeki noktası). Uzaklık step adımlarıyla ilerler, ilk kapanan çizgiden sonra milimetreye ikiye bölünür; iki görünen adım arasında step'ten kısa bir kapanma görülmez (yöntemin örneklemesi, cevapta söylenir). required ile profilin nesneyi istenenden yakında kapattığı ardışık km'ler aralık olarak verilir; boykesitin ya da bakılan uzaklığın bittiği yer kısa sayılmaz (ötesi okunmaz). Yükseklikler, reach, step ve required kullanıcının (tasarım standardının); KentOS değer vermez. Yalnız boykesit: arazi, plan ve engeller değil. Cevap: her km'nin kotu ve iki yönün uzaklığı, neden durduğu (hidden, reach, end) ve kapandığı km; iki yönün profilin kapattığı en kısası; kısa aralıklar. \
                  Uyarılar: sight_short, profile_stale. Retler: not_a_road_project, unknown_road_profile, invalid_sight."
            .into(),
        aliases: vec!["gorusmesafesi".into(), "durmagorus".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_profiles_propose() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kırmızı kot önerisi".into(),
        summary: "Bir boykesitin PVI'larına araziye en yakın kırmızı kotu önerir; hiçbir şey yazmaz. PVI'ların km'si ve parabolik kurpları kalır, kotları değişir: tasarım kotları PVI kotlarında doğrusaldır, arazi boykesiti noktaları arasında doğrusal; ∫(kırmızı − siyah)² yüzeyin üstündeki aralıklarda kesin (üç noktalı Gauss–Legendre) en küçüktür. hold'daki PVI'lar kotunu korur, mostGrade (oran) hiçbir eğimin aşamayacağı sınırdır, balanced kazı alanını dolgu alanına eşitler. Dışbükey ikinci dereceden program etkin kümeyle tam çözülür (KKT koşulları tutar). Sınırlar ve kilitler kullanıcınındır; KentOS değer vermez. Öneri yazılacaksa road.profiles.create ile yeni boykesit olur. Cevap: PVI'ların önerilen ve önceki kotları, eğimler ve sınıra dayananlar, kareler toplamı, yüzeydeki boy, karesel ortalama fark, kazı ve dolgu alanları.  Boykesitin kesişmeleri kısıttır: üstteki yapının altında kırmızı kot alt yüzünden açıklık kadar aşağıda, alttakinin üstünde üst yüzünden örtü kadar yukarıda kalır; rapor her kesişmenin sınırını, önerilen kotu, payını ve çizgiyi tutup tutmadığını verir.\
                  Uyarılar: profile_stale. Retler: not_a_road_project, unknown_road_profile, invalid_profile_proposal (yüzeyi yoksa ya da kurulamıyorsa da)."
            .into(),
        aliases: vec!["kirmizikotoneri".into(), "bestfit".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_profiles_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Boykesit çiz".into(),
        summary: "Yol projesinin bir boykesitini (profile: kimliği ya da adı) bir katmana çizgi ve yazı nesneleri olarak yazar, paftaya ve DXF'e gider: ilk PVI'den son PVI'ye çerçeve (sol altı at: ilk PVI'nin km'si ve datum kotu; km'nin bir metresi bir çizim birimi, kotun bir metresi exaggeration birim, yoksa 10), kot ızgarası ve kotları, arazi (siyah; yüzeyin dışı çizilmez), proje çizgisi (kırmızı; kurp 16 parçada) ve her kurbun boyları ve K'sı. \
                  Çerçevenin altında bantlar: Km, Siyah kot, Kırmızı kot, Fark (kırmızı − siyah), her every metrelik yuvarlak km'de (yoksa 50) ve uçlarda, Eğim PVI'ler arasında. bands: kgm KGM'nin 2019 teknik şartnamesinin sırasını çizer: Kırmızı Kot, Siyah Kot, Kilometre (değerler bant boyunca dik), Yatay Geometri (aliyman eksende, kurp sağa dönüşte yukarı sola dönüşte aşağı basamak, klotoid aradaki eğik çizgi; R, grad cinsinden Δ, L, klotoidin A'sı), Düşey Geometri (eğimler +%5.241 biçiminde, tepe kurbu yukarı çukur aşağı basamak, ŞK ve K; PVI'lerin km ve kotu) ve Dever (sol yan düz, sağ yan kesikli; superelevation: boykesitin aksındaki dever çizelgesi, yoksa bant çizelge verilmedi der). Yazılar height mm (yoksa 2,5) yüksekliğinde, çizim ölçeğiyle. datum verilmezse gösterilen en alçak kotun bir metre altı (aşağı yuvarlanmış), tepe en yükseğin bir metre üstü. \
                  Cevap çerçevenin köşeleri, datum, tepe, abartma, ızgara aralığı ve bantların sütunlarıdır. Tek geri alma adımı “Boykesit çiz”. Retler: not_a_road_project, unknown_road_profile, invalid_label, unknown_superelevation, layer_not_found, not_a_layer, service_layer, layer_locked, invalid_revision, revision_conflict; uyarılar layer_hidden, profile_stale, profile_surface_gone."
            .into(),
        aliases: vec!["boykesitciz".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_profiles_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Boykesiti sorgula".into(),
        summary: "Yol projesinin boykesitlerini bugün kuruldukları gibi verir; hiçbir şey yazmaz. profile verilmezse her boykesitin raporu; verilince yalnız onunki ve soruları: stations aksın kendi km'lerinde, every her every metrelik yuvarlak km'de kırmızı kot (proje kotu), eğim, siyah kot (yüzeyden; yüzeyin dışında ya da yüzey yoksa yok) ve fark (kırmızı − siyah: dolgu artı, yarma eksi); kırmızı kot boykesitin ilk ve son PVI'si arasında vardır. \
                  terrain aksın yüzeydeki arazi boykesitini verir: aksın üçgen kenarlarını kestiği her yer (kesin, kenarın kotuyla), elemanların uçları ve aksın uçları; yüzeyin dışı gap'tir, kot uydurulmaz. Kurp boyunca iki nokta arası doğrusal okunmaz: ara km'ler stations ile sorulur. \
                  Uyarılar: profile_stale (aks boykesitten sonra değişti), profile_surface_gone (yüzey yok ya da kurulamıyor). Retler: not_a_road_project, unknown_road_profile, invalid_places, station_outside, no_terrain ve aks ya da boykesit artık kurulamıyorsa geometrinin retleri."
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
    }
}

pub(super) fn road_templates_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tip kesiti düzenle".into(),
        summary: "Yol projesinin tip kesitini (template: kimliği ya da adı; yoksa yeni) yazar ya da kaldırır. Bir yan eksenden dışa bileşenlerdir: şerit (lane) ve banket (shoulder), her biri genişlik (m) ve enine eğim (oran: −0,025 %−2,5'tir, dışa düşen eksi); uç koşulu yarma şevi cut ve dolgu şevi fill (bir düşeye yatay, 1,5 = 3/2) ve isteğe bağlı hendek (ditch: iç şev fore, derinlik depth, taban bottom) yalnız yarmada. \
                  right verilmezse ya da mirror ile sağ yan solun aynısıdır. pavement üstyapıdır (iki yanda aynı): layers yukarıdan aşağı tabakalar (ad name, kalınlık thickness m, isteğe bağlı malzeme kodu material), bitmiş yüze paralel; edge menteşede nasıl bittikleri: vertical dik, slope h ile menteşeden 1 düşeye h yatay inen çizgiye kadar (h dolgu şevi olunca kenar dolgunun yüzü). Son tabakanın tabanı formasyondur. removePavement üstyapıyı kaldırır. Değerleri KGM'nin standardından ya da projeden kullanıcı yazar; öntanımlı sayı yoktur. set: yeni tip kesitin kimliği verilen ya da ilk boş tk-n, adı ve sol yanı gerekir; var olanın verilen alanları onunkinin yerini alır, revizyonu bir artar. remove: tip kesit kalkar. \
                  Tek geri alma adımı “Tip kesit”. Retler: not_a_road_project, unknown_road_template, invalid_road_template, road_template_in_use, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["tipkesit".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_sections_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kesit takımını düzenle".into(),
        summary: "Yol projesinin kesit hattı takımını (set: kimliği ya da adı; yoksa yeni) yazar, aksına yeniden bağlar ya da kaldırır. Bir kesit hattı aksın bir km'sinde aksa diktir, sola left, sağa right metre. Km'ler: range (from, to, her every metrelik yuvarlak km, uçlar, geometry ile kurp noktaları ve boykesitin PVI'leri, curve ile kurpta ve klotoidde her curve metrede bir), breaks (yüzeyin üçgen kenarlarını aksın kestiği her kırık, iki kesit arasında doğrusal okunan arazi kesin profilden en çok tolerance metre ayrılacak kadarı, en çok most metre aralıkla; takımın yüzeyi olmalı), stations (yazılan km'ler) ya da lines (çizimdeki çizgi ve çoklu çizgilerin aksı ilk kestiği yer); 1 mm içindekiler bir. clip: iç kurpta buluşan kollar yakından uzağa buluşma noktasına kısaltılır. \
                  Takım bir aksın, isteğe bağlı boykesitinin (profile), tip kesitinin (template) ve yüzeyinin (surface) kesitleridir; adlarla da verilir, boş değer kaldırır. Yeni takımın kimliği verilen ya da ilk boş k-n; name, alignment, left, right ve stations gerekir; aksının bugünkü revizyonunu tutar. rebind: aksın bugünkü revizyonunu alır. Kesitler saklanmaz, road.sections.query ile her seferinde çıkar. \
                  Tek geri alma adımı “Kesit takımı”. Retler: not_a_road_project, unknown_section_set, unknown_alignment, unknown_road_profile, unknown_road_template, unknown_terrain, invalid_section_set, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["kesithatti".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_sections_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Enkesitleri sorgula".into(),
        summary: "Yol projesinin kesit hattı takımlarını ve enkesitlerini bugün kuruldukları gibi verir; hiçbir şey yazmaz. Bir takım sorulunca kesitlerin neyden hesaplandığını sources'ta söyler: takımın, aksının, boykesitinin, tip kesitinin ve dever çizelgesinin bugünkü sürümleri, arazinin bugünkü kaynak özeti (digest; çizim kabulden sonra değiştiyse son kabul özetinden, built, farklıdır) ve son kabul özeti. set verilmezse her takımın raporu; verilince yalnız onunki ve kesitleri (stations ile yalnız takımın o km'lerindekiler): kesit hattının uçları, arazi (yüzeyin üçgen kenarlarını kestiği her yer, kesin; yüzeyin dışı gap), boykesitin kırmızı kotunda tip kesitin platformu ve şevleri. Takım raporu iç kurpta buluşan kol çiftlerini (crossings) verir; kırpmayan takımda section_lines_cross uyarılır, kırpanda kollar buluşmada biter. \
                  Menteşede arazi üstteyse yarma (hendek, yarma şevi yukarı), değilse dolgu (dolgu şevi aşağı); şevin araziyle ilk buluştuğu yer daylight, kesin. Yarma ve dolgu alanı (m²) iki uç arasında proje ile arazi arasındaki alanın kapalı biçimde integrali. Şerit içinde araziyle buluşmayan yan open'dır, kot uydurulmaz. Tip kesitin üstyapısı varsa pavement: tabaka alanları, zeminin altında ve üstünde kalan üstyapı, formasyon ve tabaka tabanları (soldan sağa), formasyondan yarma ve dolgu alanı (Formasyon–Zemin: yolun yarması + zeminin altındaki üstyapı, dolgusu − üstündeki). \
                  Raporda km'si artık çıkmayan (çizgisi silinmiş ya da aksı kesmeyen) takımın km listesi boştur; kesitleri sorulunca neden söylenir. Her kesit şeridin yüzeyin dışında ya da boşluğunda kalan öteleme aralıklarını missing'de verir; tasarımın altına düşen aralıkta kazı ve dolgu alana katılmaz, section_ground_missing söyler. Uyarılar: section_set_stale, section_surface_gone, section_open, section_ground_missing, pavement_unbuilt. Retler: not_a_road_project, unknown_section_set, invalid_section_set, invalid_places ve aks ya da boykesit artık kurulamıyorsa geometrinin retleri."
            .into(),
        aliases: vec!["enkesitsor".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_sections_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Enkesit çiz".into(),
        summary: "Yol projesinin bir kesit takımının enkesitlerini (set: kimliği ya da adı; stations ile yalnız takımın o km'lerindekiler) bir katmana çizgi ve yazı nesneleri olarak yazar, paftaya ve DXF'e gider: görünüşler at'tan (sayfanın sol üstü) başlayarak satırlarda columns tane (yoksa 5), soldan sağa sonra aşağı. Bir görünüş şerit genişliğinde (ötelemenin bir metresi bir çizim birimi) ve takımın en uzun kot aralığı boyunda (kotun bir metresi exaggeration birim, yoksa 1); kıyas kotu en alçak kotun bir metre altı, aşağı yuvarlanmış. \
                  Her görünüşte çerçeve, kot ve öteleme ızgaraları ve sayıları, arazi (siyah; yüzeyin dışı çizilmez), platform ve şevler (kırmızı), eksen, üstünde km, altında eksen kotu ile yarma ve dolgu alanı. Yazılar height mm (yoksa 2,5) yüksekliğinde, çizim ölçeğiyle. \
                  Cevap her görünüşün km'si, çerçevesi, kıyas ve tepe kotu, alanları ile ızgara aralıklarıdır. Tek geri alma adımı “Enkesit çiz”. Retler: not_a_road_project, unknown_section_set, invalid_label, invalid_section_set, invalid_places, no_terrain, layer_not_found, not_a_layer, service_layer, layer_locked, invalid_revision, revision_conflict; uyarılar layer_hidden, section_set_stale, section_open, section_ground_missing."
            .into(),
        aliases: vec!["enkesitciz".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_superelevations_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Deveri düzenle".into(),
        summary: "Yol projesinin dever çizelgesini (superelevation: kimliği ya da adı; yoksa yeni) yazar, aksına yeniden bağlar ya da kaldırır. Enine eğim her yanda eksenden dışa orandır (−0,025 %−2,5'tir), dışa düşen eksi; normalLeft ve normalRight normal eğimdir. method curves: her kurp için oran rate (eğim oranı, 0,06 %6'dır), geçiş boyu runoff (m, düz taçtan tam devere), teğet payı onTangent (0–1, geçişin kurptan önce kalan payı) ve iç yanda genişleme widening (m); orta eksen etrafında döndürülür: dış yan normalden (NC) düz taca (LC), iç yanla aynı eğime (RC), sonra ikisi birlikte tam devere (FS). method stations: km, sol ve sağ eğim satırları; aralarında doğrusal. \
                  Değerleri KGM'nin standardından ya da projeden kullanıcı yazar; öntanımlı sayı yoktur. Kurbu olmayan PI, normal eğimden küçük oran, kurba sığmayan tam dever, binen geçişler ve aksın dışına taşan geçiş reddedilir; sessiz çözüm yoktur. Yeni çizelgenin kimliği verilen ya da ilk boş d-n. \
                  Tek geri alma adımı “Dever”. Retler: not_a_road_project, unknown_superelevation, unknown_alignment, invalid_superelevation, superelevation_in_use, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["dever".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_superelevations_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Deveri sorgula".into(),
        summary: "Yol projesinin dever çizelgelerini bugün kuruldukları gibi verir; hiçbir şey yazmaz. superelevation verilmezse her çizelgenin raporu (her yanın kırılma noktaları ve genişlemesi, kurpların kritik km'leri NC, LC, RC, FS; kurulamıyorsa nedeni); verilince yalnız onunki ve stations ile o km'lerde sol ve sağ eğim ve genişleme. \
                  Uyarı: superelevation_stale (aks çizelgeden sonra değişti). Retler: not_a_road_project, unknown_superelevation, invalid_places, station_outside, invalid_superelevation."
            .into(),
        aliases: vec!["deversor".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_superelevations_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Deveri denetle".into(),
        summary: "Bir dever çizelgesini tip kesitin şerit genişlikleriyle okur ve kullanıcının sınırlarıyla denetler; hiçbir şey yazmaz. Göreli eğim: şerit kenarının dönme eksenine (çizelgenin pivot'u: eksen, sol, sağ, iç ya da dış kenar; kenar etrafında bütün genişlik döner) göre km başına yükselmesi, eğimin ve genişlemenin kırılma noktaları arasındaki her aralıkta iki yanın en büyüğü, kesin. speed (km/sa) verilirse, verilmezse kurbun kendi proje hızında (PI'nın, yoksa aksın) her kurbun yanal sürtünme ihtiyacı: nokta kütle dengesi V²/(gR) = (e + f)/(1 − e·f), e merkeze doğru eğimi en az olan yanınki (ters eğimli dış yan eksi), g 9,80665; daire kısmında kırılma noktalarında kesin, klotoidde step metrede bir (öntanımlı 1). mostRelative (oran; 0,005 = 1:200) ve mostFriction aşılan yerleri bulgu yapar; sınırlar tasarım standardınındır, KentOS sayı vermez. Cevap: dönme ekseni, göreli eğim satırları, kurpların sürtünmesi (en çok istendiği km, yarıçap, dever), bulgular ve adım. \
                  Uyarı: superelevation_limit_broken. Retler: not_a_road_project, unknown_superelevation, unknown_road_template, invalid_superelevation_check."
            .into(),
        aliases: vec!["deverdenetle".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_superelevations_widen() -> CommandDescriptor {
    CommandDescriptor {
        title: "Genişletme öner".into(),
        summary: "Bir dever çizelgesinin aksındaki her kurp için tasarım taşıtına göre kaplama genişletmesi önerir; hiçbir şey yazmaz. AASHTO: W_c = N(U + C) + (N − 1)·F_A + Z, genişletme W_c − W_n. N ve W_n tip kesitin şerit sayısı ve teğetteki şerit genişliğidir. U = u + R − √(R² − ΣLᵢ²): taşıtın kararlı durum izi, ΣLᵢ² = L₁² − k² + L₂² (mafsal ötelemesi eksi). F_A = √(R² + A(2L + A)) − R ön çıkıntının genişliğidir, Z = 0,1·V/√R. method: standard (öntanımlı) ya da simple (N(U + C)). Taşıt road.swept.query'ninkidir; track lastiklerin dıştan dışa iz genişliğidir, yoksa taşıtın genişliği alınır. clearance (C, şerit başına), speed, step (yukarı yuvarlama) ve least (bunun altı yazılmaz) standardındır, KentOS sayı vermez; speed verilmezse her kurp kendi proje hızıyla okunur. drive: taşıt her kurpta aks üzerinde sürülür (tractrix) ve ulaştığı en büyük iz söylenir; kararlı duruma varmayan kısa kurpta formülün altında kalır. Cevap: şerit sayısı, teğet genişliği, her kurbun U, F_A, Z, W_c, genişletmesi, önerisi, çizelgedeki genişletmesi ve sürüşü; kararlı dönülemeyen kurplar. \
                  Uyarılar: widening_unturnable, superelevation_stale. Retler: invalid_widening, not_a_road_project, unknown_superelevation, unknown_road_template."
            .into(),
        aliases: vec!["genisletme".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_superelevations_transitions() -> CommandDescriptor {
    CommandDescriptor {
        title: "Geçiş öner".into(),
        summary: "Kurplardan kurulan bir dever çizelgesinin her kurbu için geçişi önerir; hiçbir şey yazmaz. Geçiş boyu (runoff) göreli eğimden: kurbun kendi geçişindeki en dik kenar eğimi G çizelgenin dönme ekseni ve genişletmesiyle okunur ve L·G/Δ en kısa geçiştir. Runout L·|n|/e. Klotoid konfordan (Shortt): v·(v²/R − g·e)/C, v = V/3,6; kaydırmadan: √(24·p·R) en az, √(24·p_max·R) en çok. Klotoidli kurpta geçiş klotoidin üstündedir: en az klotoid boyu, teğet payı 0. Klotoidsiz kurpta teğet payı onTangent'tir. Ardışık iki kurbun teğetteki geçişleri (runout + payı) aradaki teğete sığmalıdır. mostRelative, speed, comfort, shift, mostShift, onTangent ve step (yukarı yuvarlama) standardındır, KentOS sayı vermez; speed verilmezse her kurp kendi proje hızıyla okunur. Cevap: her kurbun TS, ST, yarıçap, dever, klotoidleri, şimdiki geçişi ve göreli eğimi, göreli eğimden geçiş, konfor ve kaydırma klotoidleri, önerilen geçiş ve payı, runout ve tam deverli boy; bulgular (spiralShort, spiralLong, full, tangent). \
                  Uyarılar: superelevation_transition_conflict. Retler: invalid_superelevation_transition, not_a_road_project, unknown_superelevation, unknown_road_template."
            .into(),
        aliases: vec!["gecis".into(), "runoff".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_corridors_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Koridoru düzenle".into(),
        summary: "Yol projesinin koridorunu (corridor: kimliği ya da adı; yoksa yeni) yazar, aksına yeniden bağlar ya da kaldırır. Koridor bir aksın üstündedir: boykesiti (profile) eksen kotunu, yüzeyi (surface) şevin buluştuğu araziyi verir; isteğe bağlı dever çizelgesi (superelevation) şeritlerin eğimini; left ve right her yanda arama genişliğidir (m). Bölgeler (regions: from, to aksın istasyonu, m; template tip kesit) kesişmez, boşluk bırakabilir. \
                  Km örneklemesi: bölgenin başı ve sonu, aliymanda tangent aralığının katları, kurp ve klotoidde elemanın curve aralığıyla (sag verilirse kirişin yaydan sapması en çok sag olacak adımla) eşit bölünmesi, yatay geometri noktaları; profilePoints ile boykesitin PVI'leri, düşey kurp uçları, tepe ve çukuru; critical ile dever kritik km'leri; stations ile kullanıcının km'leri. Sonuç saklanmaz, her okumada kurulur. \
                  superelevation \"\" çizelgeyi, sag 0 toleransı kaldırır. Yeni koridorun kimliği verilen ya da ilk boş c-n. Tek geri alma adımı “Koridor”. Retler: not_a_road_project, unknown_corridor, unknown_alignment, unknown_road_profile, unknown_terrain, unknown_superelevation, unknown_road_template, invalid_road_corridor, corridor_in_use (bir kübaj hesabının kullandığı koridor silinmez), invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["koridor".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_corridors_water() -> CommandDescriptor {
    CommandDescriptor {
        title: "Platform suyu".into(),
        summary: "Bir koridorun platformunda suyu okur; hiçbir şey yazmaz. Üst yüzeyin şerit ve banket üçgenlerinden eğimi least'ten (oran, kullanıcının; KentOS değer vermez) yatık olanlar: boy eğimi ve enine eğimin suyu bıraktığı yerler, dever geçişinin yatık yeri; km aralıkları, plan alanları ve en küçük eğimleriyle. Her yanın ilk şeridinin enine eğiminin sıfırdan geçtiği km'ler (eksen ile c1 noktası arasında, km'ler arasında doğrusal). Platform kenarlarında (eksen ve bileşenlerin kenarları) iki komşusundan alçak noktalar: suyun toplandığı, ızgara isteyen yerler. Üçgenin eğimi düzleminin en dik eğimidir. \
                  Uyarılar: corridor_flat ve koridorun kendi uyarıları. Retler: not_a_road_project, unknown_corridor, invalid_platform_water."
            .into(),
        aliases: vec!["platformsuyu".into(), "yatikyer".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_corridors_daylights() -> CommandDescriptor {
    CommandDescriptor {
        title: "Şev uçları".into(),
        summary: "Koridorun her kesitinde iki yanın şevinin araziye nasıl vardığını verir: şev ucu, şevin şerit boyunca araziyi kaç kez kestiği, bir sonraki kesişmenin uzaklığı ve şev ucunun arazinin her metre kot hatasıyla kaç metre kaydığı (1/|m − g|); ya da neden şev ucu olmadığı: menteşede arazi yok, şev araziye varmadan arazi bitiyor, şerit bitiyor. sensitive ile daha duyarlı şev uçları uyarılır. Yalnız okur. \
                  Uyarılar: corridor_daylight_crossings, corridor_daylight_sensitive ve koridorun uyarıları. Retler: not_a_road_project, unknown_corridor, invalid_daylight_check."
            .into(),
        aliases: vec!["sevuclari".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_corridors_preflight() -> CommandDescriptor {
    CommandDescriptor {
        title: "Koridor ön denetimi".into(),
        summary: "Bir koridoru, yüzeyine ve hacmine güvenilmeden önce denetler; hiçbir şey yazmaz. Katlanma: kesitin her noktasının payı 1 + κ·o (κ kurbun eğriliği, o ofset): kurbun iç tarafında yarıçapı aşan nokta 0'ın altına iner, koridor orada kendi üstüne katlanır; margin verilirse altındaki kesitler de söylenir. Örneklenmiş kesitlerin planda kesiştiği aralıklar. Üst yüzeyin km paylaşmayan iki parçasının planda üst üste bindiği yerler (serpantin, dar dönüş): alan ve iki yüzey arasındaki kot. Bitişik bölgelerin aynı km'deki kesitleri kod kod: kot ve plan sıçraması, yalnız birinde olan kodlar (tolerance, yoksa 1 mm). \
                  Uyarılar: corridor_tight, corridor_overlap, corridor_seam, corridor_folded, corridor_stale, corridor_unsolved, corridor_gap, corridor_surface_gone. Retler: not_a_road_project, unknown_corridor, invalid_preflight."
            .into(),
        aliases: vec!["koridordenetimi".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_corridors_protected() -> CommandDescriptor {
    CommandDescriptor {
        title: "Korunan alanlar".into(),
        summary: "Koridorun izini (üst yüzeyin plandaki üçgenleri, şev uçlarına kadar) layers katmanlarındaki alan nesneleriyle (bina parseli, sit alanı, dere yatağı; parçaları ve delikleriyle) karşılaştırır: her alanın ne kadarını kapladığı (m² ve pay), izi alana giren kesitler ve km aralığı, bir kesitin alana giren en uzun boyu. Yalnız okur. Uyarılar: corridor_protected ve koridorun uyarıları. Retler: not_a_road_project, unknown_corridor, invalid_protected_check."
            .into(),
        aliases: vec!["korunanalan".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_corridors_draw() -> CommandDescriptor {
    CommandDescriptor {
        title: "Şevli plan çiz".into(),
        summary: "Yol projesinin koridorunu (corridor: kimliği ya da adı) bir katmana şevli kotlu plan olarak çizer: eksen dışındaki öznitelik çizgileri (şerit ve banket kenarları, menteşe, hendek, şev ayağı) köşe kotlarıyla çoklu çizgi; iki ardışık km'de çözülmüş her yanda, aralarındaki tick metrenin (yoksa 5 m) her katında şevin üstünden (yarmada şev ayağı, dolguda menteşe) ayağına doğru şev taraması, çift katlar tam, tekler yarım; çözülmüş her km'de eksen kotu (kırmızı, iki basamak), yol boyunca okunur. Yazı height kâğıt mm (yoksa 2,5). \
                  Tek geri alma adımı “Şevli plan”. Uyarılar: koridorunkiler ve layer_hidden. Retler: not_a_road_project, unknown_corridor, invalid_label, invalid_road_corridor, no_terrain, layer_not_found, not_a_layer, layer_locked, invalid_revision, revision_conflict."
            .into(),
        aliases: vec!["sevliplan".into(), "şevliplan".into()],
        effect: CommandEffect::Document,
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
    }
}

pub(super) fn road_corridors_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Koridoru sorgula".into(),
        summary: "Yol projesinin koridorlarını bugün kurar ve verir; hiçbir şey yazmaz. Her koridorun km'leri (nedenleriyle), bölgeleri arasındaki boşluklar, çözülmeyen aralıklar (kesit kurulmadı ya da şev araziyle buluşmadı; sol ve sağ ayrı), kesitlerin planda kesiştiği aralıklar, öznitelik çizgileri (axis, left.c1 …, left.hinge, left.ditchToe, left.ditchBottom, left.daylight; km aralığı ve 3B uzunluk), üst yüzeyin üçgen sayısı ve plan alanı; kurulamıyorsa nedeni. corridor ile yalnız biri; points öznitelik çizgilerinin noktalarını, triangles üst yüzeyin üçgenlerini de verir. \
                  Uyarılar: corridor_stale, corridor_unsolved, corridor_folded, corridor_gap, corridor_surface_gone, corridor_superelevation_gone. Retler: not_a_road_project, unknown_corridor, invalid_road_corridor."
            .into(),
        aliases: vec!["koridorsor".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_alignments_impact() -> CommandDescriptor {
    CommandDescriptor {
        title: "Aks değişikliğinin etkisi".into(),
        summary: "Bir aksın yeni PI'ları yazılmadan km'lere bağlı her şeye ne yapacağını söyler; hiçbir şey yazmaz. Eski aksın her km'sinin yeri yeni aksa izdüşürülür: toleransın (öntanımlı 1 mm) içindeyse km yeni aksın km'sine taşınır, değilse yer aksın üstünde kalmaz. Yeni aksın dışında kalan eski aralıklar, eski aksın dışında kalan yeni aralıklar, aradaki aralıkların km kayması; boykesit PVI'ları, kesit takımlarının km'leri, koridor bölgelerinin uçları ve km'leri, dever çizelgesinin satırları ve PI'ı kalkan kurpları taşınır ya da çözülmez diye; paralel akslar ve dokunulan koridorlardaki kübaj ve taşıma planları, onaylılar. \
                  Ters çevirme (`reverse`) de sorulur: her km L − s'ye gider, boykesitler ve dever çizelgeleri onunla döner, gerisi eski yönde kalır ve söylenir. Kübaj katsayı ve sıyırma aralıkları, Brükner alanları, uygunsuz aralıkları ve engelleri, menfez, duvar ve pafta takımı km'leri de raporda. \
                  Uyarılar: alignment_impact_unresolved, alignment_impact_approved, alignment_reverse_stale. Retler: not_a_road_project, unknown_alignment, invalid_alignment, invalid_alignment_impact."
            .into(),
        aliases: vec!["aksetkisi".into()],
        effect: CommandEffect::Query,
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
    }
}

pub(super) fn road_profiles_impact() -> CommandDescriptor {
    CommandDescriptor {
        title: "Boykesit değişikliğinin etkisi".into(),
        summary: "Bir boykesitin yeni PVI'ları yazılmadan neyi eskiteceğini söyler; hiçbir şey yazmaz. Yeni kırmızı kotun kayıtlı olandan toleranstan (öntanımlı 1 mm) çok ayrıldığı km aralıkları ve en büyük kot farkı; boykesit uzayıp kısalınca yalnız bir çizginin olduğu aralıklar. Bu aralıkların üstündeki koridor bölgeleri, kesit takımlarının km'leri, o koridorlardaki kübajlar ve o kübajlardaki taşıma planları; onaylı olan söylenir, çünkü yazılınca onayı eskir. \
                  Uyarılar: profile_impact_approved. Retler: not_a_road_project, unknown_road_profile, invalid_road_profile, profile_curves_overlap, invalid_profile_impact."
            .into(),
        aliases: vec!["boykesitetkisi".into()],
        effect: CommandEffect::Query,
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
    }
}
