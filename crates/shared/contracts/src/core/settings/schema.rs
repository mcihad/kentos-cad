//! The settings of this version, in the order the settings windows show
//! them. The single source is this function; `catalog/v1/settings-schema.json`
//! is its written form, held to it by a test.
//!
//! Scopes follow the web's stores as they were (docs/adr/0023): what the web
//! kept in `kentos.prefs.v1` is `user`, its status bar toggles are `session`,
//! the project's are `project`. The graphics settings are `device` (TODOS.md
//! §7: GPU backend and MSAA belong to the device).

use serde_json::{Value, json};

use super::{
    ResolveReason, ResolveReasonText, SETTINGS_SCHEMA_FORMAT, SETTINGS_SCHEMA_VERSION,
    SettingApply, SettingChoice, SettingDescriptor, SettingErrorCode, SettingErrorText,
    SettingGroup, SettingHost, SettingScope, SettingType, SettingsPreset, SettingsSchema,
};

use SettingHost::Desktop;

/// Every setting, group and preset of this version, and the messages.
pub fn settings_schema() -> SettingsSchema {
    SettingsSchema {
        format: SETTINGS_SCHEMA_FORMAT.into(),
        version: SETTINGS_SCHEMA_VERSION,
        groups: groups(),
        settings: settings(),
        presets: presets(),
        errors: SettingErrorCode::ALL
            .iter()
            .map(|&code| SettingErrorText {
                code,
                message: code.message().into(),
            })
            .collect(),
        reasons: ResolveReason::ALL
            .iter()
            .map(|&reason| ResolveReasonText {
                reason,
                message: reason.message().into(),
            })
            .collect(),
    }
}

fn groups() -> Vec<SettingGroup> {
    let group = |id: &str, title: &str, description: &str| SettingGroup {
        id: id.into(),
        title: title.into(),
        description: description.into(),
    };
    vec![
        group(
            "drafting",
            "Çizim yardımcıları",
            "Yeni noktanın nereye düşeceği ve yazılan değerin nerede açılacağı.",
        ),
        group("snap", "Kenetleme", "İmlecin hangi noktalara yapışacağı."),
        group(
            "appearance",
            "Görünüm",
            "Tema, vurgu rengi, yazı tipi ve yazı boyutu.",
        ),
        group("display", "Gösterim", "Koordinatların yazılışı."),
        group(
            "keyboard",
            "Klavye",
            "Komutların kısayolları ve komut satırına yazılan takma adlar: kişinin, her programda aynı.",
        ),
        group(
            "newProjects",
            "Yeni projeler",
            "Yeni projelerde önerilen başlangıç değerleri; açık projeyi değiştirmez.",
        ),
        group(
            "graphics",
            "Çizim motoru",
            "Çizim alanını ekran kartında çizen arka uç, kenar yumuşatma ve çözünürlük.",
        ),
        group(
            "project",
            "Proje",
            "Projeyle kaydedilen ayarlar (.kcad, bulut revizyonu); tercihler onları değiştirmez.",
        ),
        group(
            "cloud",
            "Bulut",
            "Projelerin saklandığı, paylaşıldığı KentOS sunucusu.",
        ),
    ]
}

fn settings() -> Vec<SettingDescriptor> {
    vec![
        // ── Drafting aids ───────────────────────────────────────────────
        boolean("drafting.ortho", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Orto",
                "Yeni nokta son noktanın tam yatayına ya da dikeyine düşer. Shift basılıyken tersine döner (F8).",
            ),
        boolean("drafting.rightAngle", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Dik açı",
                "Aracın ikinci kenarından başlayarak her kenar öncekine dik çizilir; hangi yöne gideceğini imleç seçer. Elle kilitlenen doğrultu önce gelir.",
            ),
        boolean("drafting.polar", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Kutupsal izleme",
                "Son noktadan açı adımlarında kılavuz çıkar; imleç yaklaşınca yapışır (F10). Orto açıksa önceliklidir.",
            ),
        number("drafting.polarIncrement", 45)
            .steps(&[
                (json!(15), "15°"),
                (json!(30), "30°"),
                (json!(45), "45°"),
                (json!(90), "90°"),
            ])
            .unit("deg")
            .hosts(&[Desktop])
            .text(
                "Kutupsal izleme açı adımı",
                "Kutupsal izleme açıkken imleç bu açının katlarına kilitlenir.",
            ),
        integer("drafting.snapAperture", 11)
            .range(4.0, 30.0)
            .unit("px")
            .hosts(&[Desktop])
            .text(
                "Kenet yarıçapı",
                "İmlecin bir noktaya yapışması için gereken yakınlık; kapalı alanın ilk köşesine tıklayıp kapatmak da bu yakınlıktadır.",
            ),
        integer("drafting.pickAperture", 5)
            .range(2.0, 15.0)
            .unit("px")
            .hosts(&[Desktop])
            .text(
                "Seçim yarıçapı",
                "Tıklamanın bir çizgiyi yakalaması için gereken yakınlık.",
            ),
        // Z ile çiz (docs/adr/9407 decision 35, 49): the person's choice, kept between runs; the tools' Z option turns
        // it over. Shown where the program offers the option (a map's and a road's).
        boolean("drafting.drawZ", false)
            .hosts(&[Desktop])
            .text(
                "Z ile çiz",
                "Çizim araçları yeni nesneleri Z'li yazar: her köşe kenetlendiği noktanın Z'sini, kenet Z vermezse çalışma kotunu alır. Araçtaki Z seçeneği bu ayarı değiştirir ve program kapanınca da kalır. Veri katmanında katmanın geometri sütunu karar verir.",
            ),
        boolean("drafting.cursorInput", true)
            .hosts(&[Desktop])
            .text(
                "İmleç yanında değer girişi",
                "Komut sırasında yazılan mesafe ve koordinatlar imlecin yanında açılır; kapalıyken komut satırına gider.",
            ),
        // Off by default (the owner, 26 Sep 2026): the command line shows the same step and
        // options more neatly; the strip stays a choice.
        boolean("drafting.commandBar", false)
            .hosts(&[Desktop])
            .text(
                "Komut şeridi",
                "Komut çalışırken çizim alanının üstünde de aracın adı, beklediği adım ve seçenekleri (kenar sayısı, yöntem, kopya…) düğme olarak gösterilir. Kapalıyken (varsayılan) bunların hepsi, nokta hesabı ve tek seferlik kenet alttaki komut satırındadır.",
            ),
        boolean("drafting.hoverInfo", true)
            .hosts(&[Desktop])
            .text(
                "Nesne bilgi kartı",
                "Seçim aracında bir nesnenin üzerinde durunca türü, katmanı, uzunluğu ya da alanı gösterilir.",
            ),
        // Off by default (docs/adr/0282): the classic English CAD command names typed in the
        // command line, beside KentOS's own; the desktop only while the web waits (ADR 0228).
        boolean("drafting.autocadAliases", false)
            .hosts(&[Desktop])
            .text(
                "Klasik CAD komut adları",
                "Komut satırına klasik İngilizce CAD komut adları ve kısaltmaları da yazılabilir (RECTANG, LA, JOG, DT…). KentOS'un kendi adları ve tek harf kısayolları her zaman önce gelir: KentOS'ta başka bir işi olan ad (T, S, P, CP, POLYGON…) eklenmez.",
            ),
        // Off by default (docs/adr/0622 §6): the right button opens the menu of what is going on, as
        // the classic CAD programs do by default; on, a quick click is Enter (a time-sensitive right click).
        boolean("drafting.rightClickEnter", false)
            .hosts(&[Desktop])
            .text(
                "Hızlı sağ tık Enter",
                "Açıkken sağ tuşa kısaca basmak çalışan komutu onaylar (Enter), basılı tutmak menüyü açar. Kapalıyken sağ tık her zaman o anki işin menüsünü açar. Tutamaçla taşırken sağ tık hiçbir zaman noktayı imlecin yerine bırakmaz.",
            ),
        // Off by default (docs/adr/0622 §7): on, every product command the drawing runs, and every selection
        // made, is written to the Python console as the SDK's code; the console's own runs are not.
        boolean("drafting.pythonEcho", false)
            .hosts(&[Desktop])
            .text(
                "İşlemlerin Python kodunu konsola yaz",
                "Açıkken çizilen, düzenlenen, taşınan ve seçilen her şeyin Python karşılığı alttaki Python konsoluna yazılır; kod kopyalanıp betikte yeniden çalıştırılabilir. Konsolun kendi çalıştırmaları yazılmaz.",
            ),
        // On by default (docs/adr/0622 §4): a selection brings its kind's ribbon tab to the front,
        // as a contextual tab does; the desktop only while the web waits (ADR 0228).
        boolean("drafting.contextualTabs", true)
            .hosts(&[Desktop])
            .text(
                "Seçimde bağlamsal sekme",
                "Bir nesne seçilince şeritte türünün sekmesi (Çizgi, Alan, Raster, Nokta bulutu…) eklenir; şerit başlangıç sekmesindeyse öne gelir, başka bir sekme açıksa o sekme yerinde kalır. Seçim kalkınca önceki sekmeye dönülür. Kapalıyken sekme yalnız gösterilir.",
            ),
        // On by default (docs/adr/0403 §4): a drawing tool's new object on a layer with a
        // published form opens its form; the desktop only while the web waits (ADR 0228).
        boolean("drafting.formOnCreate", true)
            .hosts(&[Desktop])
            .text(
                "Çizilen nesnenin formu",
                "Formu yayınlanmış bir katmana çizim aracıyla tek nesne çizilince formu açılır. Nesne çizilmiş kalır; formun Vazgeç'i yalnız kaydı bırakır.",
            ),
        boolean("drafting.snap", true)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Kenetleme",
                "Seçili kenet türlerinin tümünü birlikte açıp kapatır (F3).",
            ),
        boolean("drafting.grid", true)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text("Izgara", "Çizim alanında ızgarayı gösterir (F7)."),
        boolean("drafting.tracking", true)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Nesne izleme",
                "Bir kenet noktasının üzerinde kısa süre beklenince o noktadan yatay ve dikey kılavuzlar çıkar (Shift+F3).",
            ),
        // Topological editing (docs/adr/0160 §1): off at the start of every session.
        boolean("drafting.topology", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Topolojik düzenleme",
                "Tutamaçla taşınan köşe, kenar ortasından eklenen köşe ve biçimlenen yay, görünen ve kilitsiz katmanlardaki komşu nesnelerin ortak köşe ve kenarlarında da birlikte değişir.",
            ),
        boolean("drafting.topologyPoints", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Noktalar da",
                "Topolojik düzenlemede nokta nesneleri de ortak köşe sayılır ve köşeyle birlikte taşınır; kapalıyken ölçü noktaları yerinde kalır.",
            ),
        // docs/adr/1261: a locked neighbour stops the edit instead of the boundary splitting.
        boolean("drafting.topologyStopOnLocked", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Kilitli komşuda durdur",
                "Ortak köşe ya da kenar kilitli katmandaki bir nesneyle paylaşılıyorsa düzenleme yapılmaz ve nedeni söylenir; kapalıyken kilitli komşu yerinde kalır, ortak sınır ayrılır.",
            ),
        // The overlap control (docs/adr/0162 §1): Serbest at the start of every session.
        choice(
            "drafting.overlap",
            "allow",
            &[
                ("allow", "Serbest"),
                ("layer", "Kendi katmanında önle"),
                ("layers", "Seçili katmanlarda önle"),
            ],
        )
        .scope(SettingScope::Session)
        .hosts(&[Desktop])
        .text(
            "Çakışma denetimi",
            "Çizilen yeni alanın komşu alanlarla örtüşen kısmı: serbest bırakılır ya da yeni alanın katmanındaki veya seçilen katmanlardaki görünen alanlarla örtüşen kısmı çıkarılarak yazılır.",
        ),
        // The selection filter (docs/adr/0187 §5): off at the start of every session; its kinds are the session's.
        boolean("drafting.selectFilter", false)
            .scope(SettingScope::Session)
            .hosts(&[Desktop])
            .text(
                "Seçim süzgeci",
                "Açıkken yalnız süzgeçte işaretli türlerin nesneleri seçilir: tıklama, pencere ve kesişim, seçim araçları, Tümünü seç, Ters çevir ve komutların nesne seçme adımı.",
            ),
        // ── Snap kinds ──────────────────────────────────────────────────
        snap_kind(
            "snap.endpoint",
            true,
            "Uç nokta",
            "Çizgi, parsel ve bina köşeleri; dairelerin çeyrek noktaları.",
        ),
        snap_kind(
            "snap.midpoint",
            true,
            "Orta nokta",
            "Kenarların ve yayların tam ortası.",
        ),
        snap_kind("snap.center", true, "Merkez", "Daire ve yay merkezleri."),
        snap_kind(
            "snap.node",
            true,
            "Nokta",
            "Poligon, kot ve tekil noktalar.",
        ),
        // docs/adr/0269 §1: the desktop's.
        snap_kind(
            "snap.insertion",
            true,
            "Ekleme noktası",
            "Yazının, blok yerleştirmesinin ve tablonun ekleme noktası.",
        )
        .hosts(&[Desktop]),
        snap_kind(
            "snap.intersection",
            true,
            "Kesişim",
            "İki kenarın kesiştiği nokta.",
        ),
        snap_kind(
            "snap.perpendicular",
            true,
            "Dik",
            "Son noktadan kenara inen dikmenin ayağı.",
        ),
        snap_kind(
            "snap.tangent",
            true,
            "Teğet",
            "Son noktadan daire ya da yaya çizilen teğetin değme noktası.",
        ),
        snap_kind(
            "snap.nearest",
            false,
            "En yakın",
            "Kenar üzerindeki en yakın nokta; başka kenet yoksa devreye girer.",
        ),
        // The snap additions (docs/adr/0163 §1): off at first.
        snap_kind(
            "snap.centroid",
            false,
            "Ağırlık merkezi",
            "Kapalı alanın ve kapalı çoklu çizginin ağırlık merkezi; delikler çıkarılır, parçalar alanlarıyla sayılır.",
        ),
        snap_kind(
            "snap.extension",
            false,
            "Uzantı",
            "Bir uçta durunca o kenarın devamı: düz kenarın doğrultusu, yayın çemberi; başka kenarlarla kesişimleri de.",
        ),
        snap_kind(
            "snap.parallel",
            false,
            "Paralel",
            "Bir kenarda durunca son noktadan o kenara paralel doğru.",
        ),
        snap_kind(
            "snap.grid",
            false,
            "Karelaj",
            "İmleç karelaj aralığındaki ızgaranın en yakın düğümüne gider; yakında başka kenet yoksa.",
        ),
        number("snap.gridEast", 1)
            .range(0.001, 100_000.0)
            .unit("m")
            .hosts(&[Desktop])
            .text(
                "Karelaj aralığı Y",
                "Karelaj düğümleri arasındaki doğu (Y) uzaklığı; düğümler bu aralığın katı olan koordinatlardadır.",
            ),
        number("snap.gridNorth", 1)
            .range(0.001, 100_000.0)
            .unit("m")
            .hosts(&[Desktop])
            .text(
                "Karelaj aralığı X",
                "Karelaj düğümleri arasındaki kuzey (X) uzaklığı; düğümler bu aralığın katı olan koordinatlardadır.",
            ),
        boolean("snap.self", true)
            .hosts(&[Desktop])
            .text(
                "Çizilmekte olan nesneye",
                "Çizilen yolun önceki köşelerine ve kenarlarına da kenetlenir.",
            ),
        integer("snap.scaleMin", 0)
            .range(0.0, 100_000_000.0)
            .hosts(&[Desktop])
            .text(
                "Kenedin en yakın ölçeği",
                "Görünüm 1:N'den yakınken kenet kapalı (N bu değer); 0: sınır yok.",
            ),
        integer("snap.scaleMax", 0)
            .range(0.0, 100_000_000.0)
            .hosts(&[Desktop])
            .text(
                "Kenedin en uzak ölçeği",
                "Görünüm 1:N'den uzakken kenet kapalı (N bu değer); 0: sınır yok.",
            ),
        // ── Appearance ──────────────────────────────────────────────────
        // The same keys on both platforms (docs/adr/0126): the settings file
        // carries the look from one to the other. Older keys are read into
        // these ([`super::renamed_setting`]).
        choice(
            "appearance.theme",
            "dark",
            &[
                ("dark", "Koyu grafit"),
                ("light", "Açık pafta"),
                ("night", "Gece"),
                ("highContrast", "Yüksek karşıtlık"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Tema",
            "Arayüzün renkleri: koyu grafit, açık pafta, karanlık odada parlamayan gece ya da siyah zeminli yüksek karşıtlık.",
        ),
        // A preset or #rrggbb: the web's four and the desktop's eight, near
        // twins joined (turkuaz → teal, kehribar → amber), in hue order.
        text("appearance.accent", "navy", 16)
            .steps(&[
                (json!("navy"), "Lacivert"),
                (json!("blue"), "Mavi"),
                (json!("teal"), "Petrol yeşili"),
                (json!("green"), "Yeşil"),
                (json!("amber"), "Amber"),
                (json!("orange"), "Turuncu"),
                (json!("bordeaux"), "Bordo"),
                (json!("pink"), "Pembe"),
                (json!("violet"), "Mor"),
                (json!("gray"), "Gri"),
            ])
            .color()
            .version(2)
            .hosts(&[Desktop])
            .text(
                "Vurgu rengi",
                "Çalışan araç, seçim, odak ve seçili öğeler bu renkle gösterilir; çizimdeki seçim rengi de ona uyar. Hazır renklerden biri ya da #RRGGBB; renk temanın zemininde okunur kalacak kadar ayarlanır.",
            ),
        choice(
            "appearance.uiFont",
            "jakarta",
            &[
                ("jakarta", "Plus Jakarta Sans"),
                ("inter", "Inter"),
                ("plex", "IBM Plex Sans"),
                ("source", "Source Sans 3"),
                ("noto", "Noto Sans"),
                ("roboto", "Roboto"),
                ("system", "Sistem yazı tipi"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Yazı tipi",
            "Menüler, paneller, pencereler ve çizim alanındaki işaret yazıları; çizimdeki yazı nesneleri etkilenmez.",
        ),
        choice(
            "appearance.monoFont",
            "plexMono",
            &[("plexMono", "IBM Plex Mono"), ("jetbrains", "JetBrains Mono")],
        )
        .hosts(&[Desktop])
        .text(
            "Eş aralıklı yazı",
            "Komut satırının, koordinatların ve ifade alanlarının yazısı.",
        ),
        integer("appearance.textSize", 13)
            .range(11.0, 18.0)
            .unit("px")
            .version(2)
            .hosts(&[Desktop])
            .text(
                "Yazı boyutu",
                "Menüler, paneller ve komut satırı; arayüz onunla büyür. Çizim etiketleri etkilenmez.",
            ),
        // The shape of the chrome (docs/adr/0127): every radius together, and
        // the shadow of what floats; docked panels stay flat.
        choice(
            "appearance.corners",
            "soft",
            &[
                ("sharp", "Keskin"),
                ("soft", "Yumuşak"),
                ("round", "Yuvarlak"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Köşeler",
            "Düğmelerin, alanların, menülerin ve pencerelerin köşeleri: klasik CAD gibi keskin, yumuşak ya da yuvarlak.",
        ),
        choice(
            "appearance.shadows",
            "soft",
            &[("off", "Kapalı"), ("soft", "Hafif"), ("strong", "Belirgin")],
        )
        .hosts(&[Desktop])
        .text(
            "Gölgeler",
            "Menülerin, açılır listelerin, ipuçlarının ve pencerelerin gölgesi; yerleşik paneller her zaman düzdür.",
        ),
        choice(
            "appearance.drawingBackground",
            "mode",
            &[
                ("mode", "Türe göre"),
                ("theme", "Temaya uy"),
                ("slate", "Arduvaz"),
                ("black", "Siyah"),
                ("paper", "Kâğıt"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Çizim zemini",
            "Çizim alanının zemini, arayüzün temasından bağımsız: projenin türüne göre (CAD'de arduvaz, CBS'de tema), temaya uyar, arduvaz, siyah ya da kâğıt.",
        ),
        choice(
            "appearance.crosshair",
            "medium",
            &[
                ("small", "Küçük"),
                ("medium", "Orta"),
                ("full", "Tam ekran"),
            ],
        )
        .hosts(&[Desktop])
        .text("Artı imleç", "Çizim alanındaki imlecin kol uzunluğu."),
        boolean("appearance.startScreen", true)
            .hosts(&[Desktop])
            .text(
                "Başlangıç ekranı",
                "Uygulama açılınca yeni proje, dosya aç, bulut ve son dosyalar gösterilir.",
            ),
        // A read-only health check of an opened CAD drawing (docs/adr/1009): off unless asked.
        boolean("appearance.openHealthCheck", false)
            .hosts(&[Desktop])
            .text(
                "Açılışta sağlık denetimi",
                "Bir CAD çizimi açılınca T birleşimi, eğik kenar, uzak nesne ve yinelenen blok adaylarını arka planda, en çok 2 saniye arar; çizimi değiştirmez. Sonuç CAD denetimi sekmesindedir.",
            ),
        // ── Display ─────────────────────────────────────────────────────
        // How a geographic second system's latitude and longitude are written
        // (docs/adr/0167 §1): fixed digits, not the project's angle digits.
        choice(
            "display.geographic",
            "dms",
            &[("dms", "Derece, dakika, saniye"), ("dd", "Ondalık derece")],
        )
        .hosts(&[Desktop])
        .text(
            "Coğrafi koordinatlar",
            "İkinci koordinat sistemi coğrafiyken enlem ve boylamın yazılışı: 40°45′12.3456″K ya da 40.7534293°K.",
        ),
        // ── Keyboard ────────────────────────────────────────────────────
        // The user's keys and typed names (docs/adr/9308): the person's, every program and module alike; what an
        // entry means is read where it is used, so one this version cannot read is kept, not lost.
        map("keyboard.shortcuts", 2000)
            .hosts(&[Desktop])
            .text(
                "Kısayollar",
                "Komutlara verdiğiniz tuşlar: komut ve tuşları. Listede olmayan komut kendi tuşlarını kullanır; boş liste komutun tuşlarını kaldırır. Bir komuta verilen tuş başka hiçbir komutun olmaz.",
            ),
        map("keyboard.aliases", 500)
            .hosts(&[Desktop])
            .text(
                "Takma adlar",
                "Komut satırına yazdığınız adlar: ad ve başlattığı komut. KentOS'un kendi adları değişmez; sizin adlarınız klasik CAD komut adlarından önce gelir.",
            ),
        // ── New projects ────────────────────────────────────────────────
        integer("newProjects.srid", 5256)
            .range(1.0, 999_999.0)
            .hosts(&[Desktop])
            .text(
                "Koordinat sistemi (EPSG)",
                "Yeni projelerde önerilen koordinat sistemi; açık projenin sistemi değişmez.",
            ),
        choice(
            "newProjects.workspace",
            "gis",
            &[("cad", "CAD"), ("gis", "CBS")],
        )
        .hosts(&[Desktop])
        .text(
            "Proje türü",
            "Yeni proje sihirbazında önce seçili gelen tür: proje kendi türünü saklar.",
        ),
        choice(
            "newProjects.drawingUnit",
            "m",
            &[
                ("mm", "Milimetre"),
                ("cm", "Santimetre"),
                ("m", "Metre"),
                ("in", "İnç"),
                ("ft", "Ayak"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Çizim birimi",
            "Kendi koordinatlı yeni CAD projesinin birimi: metre bir bina, milimetre bir parça; proje kendi birimini saklar.",
        ),
        choice("newProjects.drawingFont", "arial", DRAWING_FONTS)
            .font()
            .hosts(&[Desktop])
            .text(
                "Çizim yazı tipi",
                "Yeni projelerin çizim yazı tipi; proje kendi yazı tipini saklar.",
            ),
        // A new CBS project's first view: a point (Y, X in the system above) and a scale; 0 leaves it to the province or
        // the zone's work area.
        integer("newProjects.startScale", 0)
            .range(0.0, 100_000_000.0)
            .hosts(&[Desktop])
            .text(
                "CBS başlangıç ölçeği (1:N)",
                "Yeni CBS projesi bu ölçekte, aşağıdaki noktanın çevresinde açılır. 0: sihirbazda seçilen ilin ya da koordinat sisteminin çalışma alanının ortasında, çizim ölçeğinde. Sihirbazda il seçilirse il önce gelir.",
            ),
        number("newProjects.startEast", 0)
            .range(-100_000_000.0, 100_000_000.0)
            .unit("m")
            .hosts(&[Desktop])
            .text(
                "CBS başlangıç noktası Y",
                "Yeni CBS projesinin açıldığı noktanın Y'si (sağa), yukarıdaki koordinat sisteminde. Proje başka bir sistemde açılırsa nokta o sisteme çevrilir.",
            ),
        number("newProjects.startNorth", 0)
            .range(-100_000_000.0, 100_000_000.0)
            .unit("m")
            .hosts(&[Desktop])
            .text(
                "CBS başlangıç noktası X",
                "Yeni CBS projesinin açıldığı noktanın X'i (yukarı), yukarıdaki koordinat sisteminde.",
            ),
        // ── Graphics ────────────────────────────────────────────────────
        integer("graphics.msaa", 4)
            .steps(&[
                (json!(1), "Kapalı"),
                (json!(2), "2×"),
                (json!(4), "4×"),
                (json!(8), "8×"),
                (json!(16), "16×"),
            ])
            .unit("sample")
            .scope(SettingScope::Device)
            .hosts(&[Desktop])
            .apply(SettingApply::Recreate)
            .text(
                "Kenar yumuşatma (MSAA)",
                "Çizimin pikseldeki örnek sayısı. Aygıtın desteklemediği bir değer istenirse desteklediği en yakın alt değer kullanılır ve nedeni gösterilir. Arayüz ve çizim alanındaki araç önizlemeleri, etiket kutuları ve işaretler bu ayardan etkilenmez.",
            ),
        boolean("graphics.hiDpi", true)
            .scope(SettingScope::Device)
            .hosts(&[Desktop])
            .apply(SettingApply::Recreate)
            .text(
                "Tam çözünürlük (HiDPI)",
                "Retina ve 4K ekranda çizim ekranın tam çözünürlüğünde çizilir. Kapalıyken çizim mantıksal piksel başına bir piksel çizilir: 2× ekranda dörtte bir piksel, daha akıcı kaydırma. Arayüz ve çizim alanındaki araç önizlemeleri, etiket kutuları ve işaretler her zaman tam çözünürlüktedir.",
            ),
        // The desktop's scaled picture while the wheel turns (docs/adr/1068), the owner's choice of 7 November: off,
        // every wheel step drawn whole, unless asked.
        boolean("graphics.wheelZoomScaled", false)
            .scope(SettingScope::Device)
            .hosts(&[Desktop])
            .text(
                "Tekerlek durunca yeniden çiz",
                "Açıkken tekerlek dönerken son keskin resim büyütülüp küçültülerek gösterilir, tekerlek bırakılınca çizim baştan, keskin çizilir: çok büyük çizimlerde akıcı yakınlaştırma için. Kapalıyken her tekerlek adımında çizim gerçek zamanlı çizilir.",
            ),
        // The 3D views' quality (docs/adr/8120): the owner's ask of 18 November, the best by default; a slower device
        // chooses less here.
        choice(
            "graphics.scene3dQuality",
            "high",
            &[("fast", "Hızlı"), ("balanced", "Dengeli"), ("high", "Kaliteli")],
        )
        .scope(SettingScope::Device)
        .hosts(&[Desktop])
        .text(
            "3B görünüm kalitesi",
            "3B görünümün ve IFC modelinin çizimi. Hızlı: yüzeyler, pikselde tek örnek. Dengeli: kenarları yumuşatılmış yüzeyler (4×) ve gövdelerin kenar çizgileri. Kaliteli: bunlara ek olarak köşelerde ve birleşimlerde ortam gölgesi. Yavaş bir aygıtta bir alt düzey seçin; modelin kendisi değişmez.",
        ),
        choice(
            "graphics.symbolSize",
            "plot",
            &[("plot", "Çizim ölçeğinde"), ("screen", "Ekranda sabit")],
        )
        // The desktop draws styled layers too (docs/adr/0090).
        .hosts(&[Desktop])
        .text(
            "Semboller",
            "Çizim ölçeğinde: basılı paftadaki boyları, harita ile büyür ve küçülür. Ekranda sabit: her yakınlıkta aynı boy.",
        ),
        boolean("graphics.lineWeights", true)
            .hosts(&[Desktop])
            .text(
                "Çizgi kalınlığı",
                "Katman çizgileri kalınlıklarıyla çizilir. Kapalıyken hepsi ince çizilir. Kalınlığın ekrandaki boyunu Çizgi kalınlığının boyu söyler.",
            ),
        // How a line's paper width is drawn on the model screen (docs/adr/9367): never what it holds.
        choice(
            "graphics.lineWeightSize",
            "paper",
            &[
                ("paper", "Kâğıt kalınlığı"),
                ("true", "Gerçek boy"),
                ("screen", "Ekranda sabit"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Çizgi kalınlığının boyu",
            "Kâğıt kalınlığı: çizim ölçeğinde kâğıttaki genişliğiyle çizilir; daha yakında büyümez, uzakta incelir ama ince, orta ve kalın çizgiler 1, 1.5 ve 2.5 pikselden aşağı inmez. Gerçek boy: kalınlık çizimin bir parçasıdır (0.70 mm 1:1000'de 0.70 m), yakınlaştıkça büyür, en az 1 piksel. Ekranda sabit: her yakınlıkta kâğıttaki genişliği. Pafta ve çıktılar kâğıt genişliğini kullanır.",
        ),
        // How wide a held width is drawn on the model screen (docs/adr/9369): never what it holds.
        choice(
            "graphics.lineWeightScale",
            "1",
            &[
                ("0.5", "×0.5"),
                ("1", "×1"),
                ("1.5", "×1.5"),
                ("2", "×2"),
                ("3", "×3"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Ekrandaki kalınlık çarpanı",
            "Kâğıt kalınlığında ve Ekranda sabit'te çizgiler ekranda bu kadar kat kalın çizilir; ince ve kalın kalemleri ayırmak için büyütün. Gerçek boyu, paftayı, çıktıyı ve kayıtlı kalınlığı değiştirmez.",
        ),
        // How the drawing's text is sized on the screen (docs/adr/0205 §5): never what it holds.
        choice(
            "graphics.annotationSize",
            "type",
            &[
                ("type", "Türe göre"),
                ("legible", "Kaybolmasın"),
                ("true", "Gerçek boy"),
                ("screen", "Ekranda sabit"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Yazıların boyu",
            "Türe göre: CAD projesinde gerçek boy, CBS projesinde kaybolmasın. Gerçek boy: her yazı çizimdeki boyunda, çizgilerle birlikte büyür ve küçülür; okunamayacak kadar küçük kalan ince bir şerit olarak görünür. Kaybolmasın: ekranda 8 pikselden küçük kalan yazı bu boyda ve birbirinin üstüne binmeden çizilir. Ekranda sabit: her yazı kâğıttaki boyunda çizilir. Pafta ve çıktılar gerçek boyu kullanır.",
        ),
        // Görünüm kipleri (docs/adr/0195): how the drawing is shown, never what it holds.
        choice(
            "graphics.colorMode",
            "color",
            &[("color", "Renkli"), ("mono", "Tek renk"), ("gray", "Gri")],
        )
        .hosts(&[Desktop])
        .text(
            "Renk kipi",
            "Renkli: nesnelerin kendi renkleri. Tek renk: her şey zeminin karşıt renginde. Gri: her renk kendi parlaklığında. Resimler kendi renkleriyle kalır.",
        ),
        boolean("graphics.fills", true)
            .hosts(&[Desktop])
            .text(
                "Dolgular ve taramalar",
                "Alan dolguları ve taramalar çizilir. Kapalıyken yalnız çizgiler görünür; resimler görünür kalır.",
            ),
        boolean("graphics.areaEdges", true)
            .hosts(&[Desktop])
            .text(
                "Alan sınırları",
                "Kapalı alanların çizgileri çizilir. Kapalıyken yalnız dolguları görünür.",
            ),
        // The coordinate axes as ghost lines through 0,0 (docs/adr/9396).
        boolean("graphics.originAxes", true)
            .hosts(&[Desktop])
            .text(
                "Eksenler",
                "Koordinat eksenleri sıfır noktasından geçen soluk çizgilerle çizilir: artı yönleri düz, eksi yönleri noktalı, adları artı uçlarında. Kullanıcı koordinat sistemi varsa onun eksenleri çizilir; derece birimli haritada çizilmez.",
            ),
        // Every point labelled with its name, and its code (docs/adr/1540, 9316): labels are a CBS's, a CAD drawing
        // writes its points' names as texts.
        boolean("graphics.pointLabels", false)
            .hosts(&[Desktop])
            .text(
                "Nokta etiketleri",
                "Her nokta adıyla etiketlenir: etiketleri açık katmanda katmanın etiketiyle, kapalı katmanda noktanın öntanımlı etiketiyle. Kapalıyken etiketleri katmanların ayarları belirler; çizim değişmez.",
            ),
        boolean("graphics.pointCodes", false)
            .hosts(&[Desktop])
            .text(
                "Nokta kodları",
                "Noktaların etiketlerine kodları (Kod özniteliği) adlarından sonra yazılır; etiketi olmayan noktaya yazılmaz. Çizim değişmez.",
            ),
        boolean("graphics.transparency", true)
            .hosts(&[Desktop])
            .text(
                "Saydamlık",
                "Yarı saydam dolgular ve resimler saydamlıklarıyla çizilir. Kapalıyken tam örtücü çizilir.",
            ),
        // The label engine's views (docs/adr/0212 §4): what was moved or pinned by hand, what found no place.
        boolean("graphics.pinnedLabels", false)
            .hosts(&[Desktop])
            .text(
                "Sabit etiketleri vurgula",
                "Elle taşınan, döndürülen ya da sabitlenen etiketlerin çevresi vurgu rengiyle çizilir. Çizim değişmez.",
            ),
        boolean("graphics.unplacedLabels", false)
            .hosts(&[Desktop])
            .text(
                "Yerleşmeyen etiketleri göster",
                "Başka etiketlerle ya da engellerle çakıştığı için yer bulamayan etiketler en iyi yerlerinde kırmızı çizilir. Çizim değişmez.",
            ),
        choice(
            "graphics.highlightColor",
            "accent",
            &[
                ("accent", "Tema vurgusu"),
                ("orange", "Turuncu"),
                ("red", "Kırmızı"),
                ("green", "Yeşil"),
                ("cyan", "Camgöbeği"),
                ("magenta", "Eflatun"),
            ],
        )
        .hosts(&[Desktop])
        .text(
            "Vurgu rengi",
            "Seçilen ve üzerine gelinen nesnenin vurgusunun rengi.",
        ),
        integer("graphics.highlightWidth", 1)
            .range(1.0, 5.0)
            .hosts(&[Desktop])
            .text(
                "Vurgu kalınlığı",
                "Seçilen ve üzerine gelinen nesnenin vurgusunun çizgi kalınlığı, piksel.",
            ),
        // ── Project ─────────────────────────────────────────────────────
        // Read from the open project (`ProjectSettings`); never from a preference.
        integer("project.srid", 5256)
            .range(1.0, 999_999.0)
            .scope(SettingScope::Project)
            .hosts(&[Desktop])
            .text(
                "Koordinat sistemi (EPSG)",
                "Projenin koordinat sistemi. Atamak koordinatları dönüştürmez.",
            ),
        integer("project.lengthDecimals", 3)
            .range(0.0, 4.0)
            .scope(SettingScope::Project)
            .hosts(&[Desktop])
            .text(
                "Uzunluk basamağı",
                "Koordinatlar, kenar uzunlukları ve mesafeler kaç ondalıkla gösterilir; kaynak koordinat değişmez.",
            ),
        integer("project.areaDecimals", 2)
            .range(0.0, 4.0)
            .scope(SettingScope::Project)
            .hosts(&[Desktop])
            .text(
                "Alan basamağı",
                "Alanlar kaç ondalıkla gösterilir; kaynak geometri değişmez.",
            ),
        choice(
            "project.areaUnit",
            "m2",
            &[
                ("m2", "m²"),
                ("donum", "dönüm (1000 m²)"),
                ("ha", "hektar (10 000 m²)"),
            ],
        )
        .scope(SettingScope::Project)
        .hosts(&[Desktop])
        .text("Alan birimi", "Alanların gösterildiği birim."),
        choice(
            "project.angleUnit",
            "grad",
            &[("grad", "Grad"), ("deg", "Derece")],
        )
        .scope(SettingScope::Project)
        .hosts(&[Desktop])
        .text("Açı birimi", "Semt ve açıların gösterildiği birim."),
        number("project.plotScale", 1000)
            .range(1.0, 1_000_000.0)
            .scope(SettingScope::Project)
            .hosts(&[Desktop])
            .text(
                "Pafta ölçeği",
                "Çizim ölçeğindeki sembollerin ve yazıların basılı boyunu belirler (1:1000 → 1000).",
            ),
        // Any finite number, as `cad.settings.set` takes it (docs/adr/9407 §4).
        number("project.workingElevation", 0)
            .scope(SettingScope::Project)
            .hosts(&[Desktop])
            .text(
                "Çalışma kotu",
                "Z'li ve Z'siz köşeler bir nesnede birleşince, istenirse Z'siz köşelerin aldığı kot (çizimin biriminde).",
            ),
        choice(
            "project.workspace",
            "gis",
            &[
                ("cad", "CAD"),
                ("gis", "CBS"),
                ("plan3d", "3D Plan"),
                ("disaster", "Afet analizi"),
            ],
        )
        .scope(SettingScope::Project)
        .hosts(&[Desktop])
        .text(
            "Proje türü",
            "CAD ya da CBS: sahnesi, eksen ve açı düzeni ve şeridi türe göredir.",
        ),
        choice("project.drawingFont", "barlow", DRAWING_FONTS)
            .font()
            .scope(SettingScope::Project)
            .hosts(&[Desktop])
            .text(
                "Çizim yazı tipi",
                "Çizimin kendi yazıları: yazı nesneleri, ölçü değerleri, etiketler. Projeyi açan herkes aynı harfleri görür.",
            ),
        // ── Cloud ───────────────────────────────────────────────────────
        // The web talks to the server it was loaded from; the desktop is told
        // which (docs/adr/0041). Plain http only to this computer (kentos-cloud).
        text("cloud.server", "http://127.0.0.1:8787", 2048)
            .hosts(&[Desktop])
            .text(
                "Sunucu adresi",
                "Bulut projelerinin saklandığı KentOS sunucusu. Bu bilgisayardaki sunucuya http, başka her sunucuya https ile bağlanılır.",
            ),
        // The last signed-in account's id (not a secret; the session never is kept): the
        // projects this device keeps for it open without a connection (docs/adr/0043).
        text("cloud.account", "", 64)
            .hosts(&[Desktop])
            .text(
                "Son hesap",
                "Bu bilgisayarda son giriş yapan hesabın kimliği; bağlantı yokken o hesabın bu cihazdaki projeleri açılır. Oturum ve parola saklanmaz.",
            ),
    ]
    .into_iter()
    .map(|s| s.0)
    .collect()
}

const DRAWING_FONTS: &[(&str, &str)] = &[
    ("arial", "Arial"),
    ("times-new-roman", "Times New Roman"),
    ("barlow", "Barlow"),
    ("arimo", "Arimo"),
    ("overpass", "Overpass"),
    ("quicksand", "Quicksand"),
    ("architects-daughter", "Architects Daughter"),
    ("courier-prime", "Courier Prime"),
    ("plex-mono", "IBM Plex Mono"),
];

fn presets() -> Vec<SettingsPreset> {
    let preset =
        |id: &str, title: &str, description: &str, msaa: i64, hi_dpi: bool| SettingsPreset {
            id: id.into(),
            group: "graphics".into(),
            title: title.into(),
            description: description.into(),
            values: [
                ("graphics.msaa".to_owned(), json!(msaa)),
                ("graphics.hiDpi".to_owned(), json!(hi_dpi)),
            ]
            .into_iter()
            .collect(),
        };
    // Display only: no preset changes what is saved or how precisely (TODOS.md §8.2).
    vec![
        preset(
            "fast",
            "Hızlı",
            "Çizimde kenar yumuşatma yok, mantıksal piksel başına bir piksel: çok büyük çizimlerde en akıcı kaydırma. Arayüz tam kalitede kalır.",
            1,
            false,
        ),
        preset(
            "balanced",
            "Dengeli",
            "Ekranın tam çözünürlüğü, kenar yumuşatma yok; ince çizgiler biraz basamaklı.",
            1,
            true,
        ),
        preset(
            "quality",
            "Kaliteli",
            "4× kenar yumuşatma ve ekranın tam çözünürlüğü.",
            4,
            true,
        ),
    ]
}

/// A descriptor being built: user scope, applied live, version 1 unless said.
struct Build(SettingDescriptor);

fn build(key: &str, kind: SettingType, default: Value) -> Build {
    let group = key.split('.').next().unwrap_or(key).to_owned();
    Build(SettingDescriptor {
        key: key.into(),
        kind,
        default,
        min: None,
        max: None,
        choices: Vec::new(),
        color: false,
        font: false,
        unit: None,
        scope: SettingScope::User,
        hosts: Vec::new(),
        version: 1,
        group,
        title: String::new(),
        description: String::new(),
        sensitive: false,
        apply: SettingApply::Live,
    })
}

fn boolean(key: &str, default: bool) -> Build {
    build(key, SettingType::Boolean, json!(default))
}

fn integer(key: &str, default: i64) -> Build {
    build(key, SettingType::Integer, json!(default))
}

fn number(key: &str, default: i64) -> Build {
    build(key, SettingType::Number, json!(default))
}

/// Free text of at most `max` characters.
fn text(key: &str, default: &str, max: u32) -> Build {
    let mut b = build(key, SettingType::Text, json!(default));
    b.0.max = Some(f64::from(max));
    b
}

/// Texts by text, at most `max` entries, empty at first (docs/adr/9308).
fn map(key: &str, max: u32) -> Build {
    let mut b = build(key, SettingType::Map, json!({}));
    b.0.max = Some(f64::from(max));
    b
}

fn choice(key: &str, default: &str, choices: &[(&str, &str)]) -> Build {
    let mut b = build(key, SettingType::Enum, json!(default));
    b.0.choices = choices
        .iter()
        .map(|(value, label)| SettingChoice {
            value: json!(value),
            label: (*label).into(),
        })
        .collect();
    b
}

fn snap_kind(key: &str, default: bool, title: &str, description: &str) -> Build {
    // The desktop's tools snap by the same kinds (docs/adr/0029).
    boolean(key, default)
        .hosts(&[Desktop])
        .text(title, description)
}

impl Build {
    fn range(mut self, min: f64, max: f64) -> Self {
        self.0.min = Some(min);
        self.0.max = Some(max);
        self
    }

    fn steps(mut self, steps: &[(Value, &str)]) -> Self {
        self.0.choices = steps
            .iter()
            .map(|(value, label)| SettingChoice {
                value: value.clone(),
                label: (*label).into(),
            })
            .collect();
        self
    }

    /// A text that may also be `#rrggbb` besides its choices.
    fn color(mut self) -> Self {
        self.0.color = true;
        self
    }

    /// A typeface: KentOS's own faces, or a fonts folder's family by its name (docs/adr/9313).
    fn font(mut self) -> Self {
        self.0.font = true;
        self
    }

    /// A change of meaning or domain: a new version (docs/adr/0023).
    fn version(mut self, version: u32) -> Self {
        self.0.version = version;
        self
    }

    fn unit(mut self, unit: &str) -> Self {
        self.0.unit = Some(unit.into());
        self
    }

    fn scope(mut self, scope: SettingScope) -> Self {
        self.0.scope = scope;
        self
    }

    fn hosts(mut self, hosts: &[SettingHost]) -> Self {
        self.0.hosts = hosts.to_vec();
        self
    }

    fn apply(mut self, apply: SettingApply) -> Self {
        self.0.apply = apply;
        self
    }

    fn text(mut self, title: &str, description: &str) -> Self {
        self.0.title = title.into();
        self.0.description = description.into();
        self
    }
}
