//! Structural systems, zones, building layouts, zoning and emsal counts (arch.rs re-exports it).

use super::*;

/// The building's structural system as the project declares it (docs/adr/8094): Dijital Proje Yönetmeliği EK-2 Tablo
/// 2.5's static sub-disciplines (Betonarme, Çelik, Yığma, Ahşap, Kompozit), cut stone masonry apart from the other
/// masonry as Planlı Alanlar İmar Yönetmeliği 20/8-j, 22/1-m and 28/1-d name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum StructuralSystem {
    /// Betonarme.
    ReinforcedConcrete,
    /// Çelik.
    Steel,
    /// Yığma: masonry of any unit but cut stone.
    Masonry,
    /// Kesme taş yığma.
    CutStoneMasonry,
    /// Ahşap.
    Timber,
    /// Kompozit.
    Composite,
}

impl StructuralSystem {
    pub const ALL: [StructuralSystem; 6] = [
        StructuralSystem::ReinforcedConcrete,
        StructuralSystem::Steel,
        StructuralSystem::Masonry,
        StructuralSystem::CutStoneMasonry,
        StructuralSystem::Timber,
        StructuralSystem::Composite,
    ];

    /// As the form and a finding name it.
    pub fn label(self) -> &'static str {
        match self {
            StructuralSystem::ReinforcedConcrete => "Betonarme",
            StructuralSystem::Steel => "Çelik",
            StructuralSystem::Masonry => "Yığma",
            StructuralSystem::CutStoneMasonry => "Kesme taş yığma",
            StructuralSystem::Timber => "Ahşap",
            StructuralSystem::Composite => "Kompozit",
        }
    }

    /// As the audit facts and the rules write it.
    pub fn name(self) -> &'static str {
        match self {
            StructuralSystem::ReinforcedConcrete => "reinforcedConcrete",
            StructuralSystem::Steel => "steel",
            StructuralSystem::Masonry => "masonry",
            StructuralSystem::CutStoneMasonry => "cutStoneMasonry",
            StructuralSystem::Timber => "timber",
            StructuralSystem::Composite => "composite",
        }
    }
}

/// The building's declared structure (docs/adr/8094): its structural system and whether it holds traditional
/// architectural elements (“geleneksel mimari öğeler barındıran”), which only a cut stone masonry building's reading
/// takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BuildingStructure {
    pub system: StructuralSystem,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub traditional: bool,
}

impl BuildingStructure {
    /// Whether it is the building Planlı Alanlar İmar Yönetmeliği 20/8-j, 22/1-m and 28/1-d read: “taşıyıcı sistemi
    /// kesme taş yığma bina olarak tasarlanan … geleneksel mimari öğeler barındıran”. Its storeys are the rule's.
    pub fn traditional_cut_stone(&self) -> bool {
        self.system == StructuralSystem::CutStoneMasonry && self.traditional
    }

    /// What is wrong with it: traditional elements said of a building that is not cut stone masonry.
    pub fn problem(&self) -> Option<(String, String)> {
        (self.traditional && self.system != StructuralSystem::CutStoneMasonry).then(|| {
            (
                "structure.traditional".into(),
                format!(
                    "Geleneksel mimari öğeler yalnız kesme taş yığma binada okunur; taşıyıcı sistem {}. Taşıyıcı \
                     sistemi Kesme taş yığma seçin ya da geleneksel mimari öğeleri kaldırın.",
                    self.system.label()
                ),
            )
        })
    }
}

/// The parcel's area's use in the plan, as Planlı Alanlar İmar Yönetmeliği 28/1 reads the storeys' heights by it
/// (docs/adr/8085): its a, b, c and ç, and a use 28/1 says nothing of (a school's, a hospital's …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum Zone {
    /// Konut alanı (28/1-c).
    Residential,
    /// Zemin katında ticaret yapılabilen konut alanı (28/1-ç).
    ResidentialShops,
    /// Ticaretin de yapılabildiği karma alan: ticaret + konut (28/1-b).
    Mixed,
    /// Ticaret alanı (28/1-a).
    Commercial,
    /// Another use, of which 28/1 gives no storey height (eğitim, sağlık, sanayi …).
    Other,
}

impl Zone {
    pub const ALL: [Zone; 5] = [
        Zone::Residential,
        Zone::ResidentialShops,
        Zone::Mixed,
        Zone::Commercial,
        Zone::Other,
    ];

    /// As the form and a finding name it.
    pub fn label(self) -> &'static str {
        match self {
            Zone::Residential => "Konut alanı",
            Zone::ResidentialShops => "Zemin katında ticaret yapılabilen konut alanı",
            Zone::Mixed => "Ticaret + konut (karma) alanı",
            Zone::Commercial => "Ticaret alanı",
            Zone::Other => "Öbür kullanım (28/1 kat yüksekliği vermez)",
        }
    }

    /// As a sentence says it: “bölge konut alanı”.
    pub fn word(self) -> &'static str {
        match self {
            Zone::Residential => "konut alanı",
            Zone::ResidentialShops => "zemin katında ticaret yapılabilen konut alanı",
            Zone::Mixed => "ticaret + konut alanı",
            Zone::Commercial => "ticaret alanı",
            Zone::Other => "öbür kullanım",
        }
    }

    /// A zoning plan decision's Kullanım as the profile `imar-plani` writes it (its domain `plan-kullanim`) or that
    /// domain's label, its ends and Turkish case aside (docs/adr/8143): konut and MPYY's Gelişme and Yerleşik konut alanı
    /// a dwelling area (28/1-c), ticaret a commercial area (28/1-a), ticaret-konut a mixed one (28/1-b), every other use
    /// of the list (docs/adr/9255 §12) one 28/1 gives no storey height for; none for anything else. The profile has no
    /// code for 28/1-ç's ground storey shops: never read from a plan. The list is the profile's own, so a use it gains
    /// is read without a change here; a label it had before (“Ticaret + konut alanı”) is still read.
    pub fn from_plan(text: &str) -> Option<Zone> {
        let t = fold_tr(text.trim());
        if t.is_empty() {
            return None;
        }
        const ZONES: [(&str, Zone); 5] = [
            ("konut", Zone::Residential),
            ("gelisme-konut", Zone::Residential),
            ("yerlesik-konut", Zone::Residential),
            ("ticaret", Zone::Commercial),
            ("ticaret-konut", Zone::Mixed),
        ];
        const FORMER: [(&str, &str); 1] = [("ticaret-konut", "Ticaret + konut alanı")];
        let code = plan_uses()
            .iter()
            .map(|(c, l)| (c.as_str(), l.as_str()))
            .chain(FORMER)
            .find(|(code, label)| t == *code || t == fold_tr(label))
            .map(|(code, _)| code)?;
        Some(
            ZONES
                .iter()
                .find(|(c, _)| *c == code)
                .map_or(Zone::Other, |(_, z)| *z),
        )
    }

    /// As the audit facts and the rules write it.
    pub fn name(self) -> &'static str {
        match self {
            Zone::Residential => "residential",
            Zone::ResidentialShops => "residentialShops",
            Zone::Mixed => "mixed",
            Zone::Commercial => "commercial",
            Zone::Other => "other",
        }
    }
}

/// Yapı nizamı (docs/adr/8141; Planlı Alanlar İmar Yönetmeliği 4/1-pppp): ayrık, bitişik or blok, as the plan sets it;
/// ikiz (attached on one side, detached on the other) as the plan writes it, which the regulation reads as blok.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum BuildingLayout {
    /// Ayrık nizam (4/1-pppp-1): attached to no building on a neighbouring parcel.
    Detached,
    /// Bitişik nizam (4/1-pppp-2): attached to one or more buildings on neighbouring parcels.
    Attached,
    /// Blok nizam (4/1-pppp-3): a mass of set length, depth and height on its parcel or across parcels, with gardens.
    Block,
    /// İkiz nizam: attached on one side, detached on the other; blok nizam to the regulation (4/1-pppp-3).
    Twin,
}

impl BuildingLayout {
    pub const ALL: [BuildingLayout; 4] = [
        BuildingLayout::Detached,
        BuildingLayout::Attached,
        BuildingLayout::Block,
        BuildingLayout::Twin,
    ];

    /// As the form and a finding name it.
    pub fn label(self) -> &'static str {
        match self {
            BuildingLayout::Detached => "Ayrık",
            BuildingLayout::Attached => "Bitişik",
            BuildingLayout::Block => "Blok",
            BuildingLayout::Twin => "İkiz",
        }
    }

    /// As a sentence says it: “nizam ayrık”.
    pub fn word(self) -> &'static str {
        match self {
            BuildingLayout::Detached => "ayrık",
            BuildingLayout::Attached => "bitişik",
            BuildingLayout::Block => "blok",
            BuildingLayout::Twin => "ikiz",
        }
    }

    /// As the audit facts and the rules write it.
    pub fn name(self) -> &'static str {
        match self {
            BuildingLayout::Detached => "detached",
            BuildingLayout::Attached => "attached",
            BuildingLayout::Block => "block",
            BuildingLayout::Twin => "twin",
        }
    }

    /// A zoning plan decision's Nizam as the profile `imar-plani` writes it (its domain `yapi-nizami`: A, I, B, BL) or
    /// that domain's label (Ayrık, İkiz, Bitişik, Blok), its ends and case aside; none for anything else ("A-3" is not
    /// read as ayrık: KentOS does not guess a plan's writing).
    pub fn from_plan(text: &str) -> Option<BuildingLayout> {
        // Turkish case: İ is i's capital, I is ı's.
        let fold = |s: &str| {
            s.chars()
                .map(|c| match c {
                    'İ' => 'i',
                    'I' => 'ı',
                    c => c,
                })
                .collect::<String>()
                .to_lowercase()
        };
        let t = text.trim();
        let folded = fold(t);
        BuildingLayout::ALL.into_iter().find(|l| {
            let code = match l {
                BuildingLayout::Detached => "A",
                BuildingLayout::Attached => "B",
                BuildingLayout::Block => "BL",
                BuildingLayout::Twin => "I",
            };
            t.eq_ignore_ascii_case(code) || folded == fold(l.label())
        })
    }
}

/// A municipality's own regulation (docs/adr/8034): its values read over Planlı Alanlar İmar Yönetmeliği's, as PAİY
/// 69/3 applies it where a plan says nothing more. A stricter value binds; a looser one a drawing keeps while missing the
/// national value is said as a conflict the administration decides; both are named where they differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum LocalRules {
    /// Sivas Belediyesi İmar Yönetmeliği (RG 10.11.2022, 32009).
    Sivas,
}

impl LocalRules {
    pub const ALL: [LocalRules; 1] = [LocalRules::Sivas];

    pub fn label(self) -> &'static str {
        match self {
            LocalRules::Sivas => "Sivas Belediyesi İmar Yönetmeliği (10.11.2022)",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LocalRules::Sivas => "sivas",
        }
    }
}

/// İmar durumu (docs/adr/8030; Planlı Alanlar İmar Yönetmeliği 4 tt, cccc): the parcel's area, m², and the plan's
/// emsal (KAKS: the floors' area over the parcel's) and TAKS (the footprint over the parcel's), each when the plan
/// gives it, with where each is read from when that is said (docs/adr/8140; `.kcad` architecture data 27).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Zoning {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "area")))]
    pub parcel_area: f64,
    /// Emsal (KAKS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub far: Option<f64>,
    /// TAKS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub coverage: Option<f64>,
    /// Where the emsal is read from (docs/adr/8140): the zoning certificate, or the zoning plan's decision it was taken
    /// from (the plan, its approval, the decision); one line, at most [`MAX_ZONING_SOURCE`] characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub far_source: Option<String>,
    /// Where the TAKS is read from, as [`Zoning::far_source`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage_source: Option<String>,
}

/// The longest source of İmar durumu's emsal or TAKS, in characters (as a plan note's, docs/adr/8084).
pub const MAX_ZONING_SOURCE: usize = 200;

impl Zoning {
    /// Whether it says where its emsal or TAKS is read from (`.kcad` architecture data 27, docs/adr/8140).
    pub fn has_sources(&self) -> bool {
        self.far_source.is_some() || self.coverage_source.is_some()
    }

    /// What is wrong with it: the field and the words.
    pub fn problem(&self) -> Option<(String, String)> {
        if !(self.parcel_area.is_finite() && self.parcel_area > 0.0 && self.parcel_area <= 1.0e8) {
            return Some((
                "zoning.parcelArea".into(),
                "Parsel alanı sıfırdan büyük bir sayı olmalı (m²).".into(),
            ));
        }
        if let Some(f) = self.far
            && !(f.is_finite() && f > 0.0 && f <= 50.0)
        {
            return Some((
                "zoning.far".into(),
                "Emsal (KAKS) sıfırdan büyük, en çok 50 olmalı.".into(),
            ));
        }
        if let Some(c) = self.coverage
            && !(c.is_finite() && c > 0.0 && c <= 1.0)
        {
            return Some((
                "zoning.coverage".into(),
                "TAKS sıfırdan büyük, en çok 1 olmalı.".into(),
            ));
        }
        self.sources_problem()
    }

    /// What is wrong with where its emsal and TAKS are read from (docs/adr/8140): a source without its value, empty,
    /// too long or with a line break.
    pub fn sources_problem(&self) -> Option<(String, String)> {
        for (source, value, path, name) in [
            (&self.far_source, self.far, "zoning.farSource", "Emsalin"),
            (
                &self.coverage_source,
                self.coverage,
                "zoning.coverageSource",
                "TAKS'ın",
            ),
        ] {
            let Some(source) = source else { continue };
            let why = if value.is_none() {
                format!(
                    "{name} kaynağı yazılmış ama kendisi yok: değeri yazın ya da kaynağı kaldırın."
                )
            } else if source.trim().is_empty() {
                format!("{name} kaynağı boş olamaz: bilinmiyorsa yazmayın.")
            } else if source.chars().count() > MAX_ZONING_SOURCE
                || source.chars().any(char::is_control)
            {
                format!(
                    "{name} kaynağı en çok {MAX_ZONING_SOURCE} karakter olur ve satır sonu içermez."
                )
            } else {
                continue;
            };
            return Some((path.into(), why));
        }
        None
    }
}

/// How a room counts for the floor area ratio (docs/adr/8030; Planlı Alanlar İmar Yönetmeliği 5/8, 21, 22).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum EmsalCount {
    /// Emsale dahil: the floors' area (katlar alanı).
    #[default]
    Included,
    /// Emsal harici (22/1): out of it, but together at most 30 % of the parcel's emsal area (5/8); what passes goes in.
    Exempt,
    /// Emsal harici, %30'a sayılmaz (5/8's own list: fire stairs and their halls, a shelter or plant room in the
    /// basement …).
    Outside,
    /// Emsal artışı (docs/adr/8125; EK-4 4.14.2, EK-6 Tablo 6.60 `DIGER`): an area the administration's own zoning rules
    /// let the emsal base grow by. Neither in nor out: its own sum, its basis said. Only a room's own state.
    Bonus,
}

impl EmsalCount {
    /// A program brief's choices.
    pub const ALL: [EmsalCount; 3] = [
        EmsalCount::Included,
        EmsalCount::Exempt,
        EmsalCount::Outside,
    ];
    /// A room's own choices (docs/adr/8125): the brief's and the emsal increase.
    pub const ROOM: [EmsalCount; 4] = [
        EmsalCount::Included,
        EmsalCount::Exempt,
        EmsalCount::Outside,
        EmsalCount::Bonus,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EmsalCount::Included => "Emsale dahil",
            EmsalCount::Exempt => "Emsal harici (%30 içinde)",
            EmsalCount::Outside => "Emsal harici (%30'a sayılmaz)",
            EmsalCount::Bonus => "Emsal artışı (DİĞER)",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EmsalCount::Included => "included",
            EmsalCount::Exempt => "exempt",
            EmsalCount::Outside => "outside",
            EmsalCount::Bonus => "bonus",
        }
    }
}

/// The longest basis a room's emsal state gives, in letters.
pub const MAX_EMSAL_BASIS: usize = 200;

/// A room's own emsal state (docs/adr/8125; plan/bim-plan.md BIM-08 "elle düzeltilir"): over what its brief and its
/// words say, with the basis it rests on (an article, a plan note, the administration's decision). An emsal increase
/// (`bonus`, EK-6's `DIGER`) needs its basis: the model writes it as the zone's description.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpaceEmsal {
    pub count: EmsalCount,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub basis: Option<String>,
}

impl SpaceEmsal {
    /// What is wrong with it: an increase without its basis, a basis empty, too long or with a line break.
    pub fn problem(&self) -> Option<String> {
        match self.basis.as_deref() {
            None if self.count == EmsalCount::Bonus => Some(
                "Emsal artışının (DİĞER) dayanağı yazılmalı: idarenin düzenlemesi, plan notu ya da kararı (Sivas İmar \
                 Yönetmeliği 22/k gibi)."
                    .into(),
            ),
            Some(b) if b.trim().is_empty() => Some("Emsal durumunun dayanağı boş olamaz: bilinmiyorsa yazmayın.".into()),
            Some(b) if b.chars().count() > MAX_EMSAL_BASIS || b.chars().any(char::is_control) => Some(format!(
                "Emsal durumunun dayanağı en çok {MAX_EMSAL_BASIS} harf olur ve satır sonu içermez."
            )),
            _ => None,
        }
    }
}

/// A room's name and use folded as the words are read (Turkish letters to their bare capitals: “Otopark” → OTOPARK).
pub(super) fn folded_words(name: Option<&str>, usage: Option<&str>) -> Vec<String> {
    let fold = |t: &str| {
        t.chars()
            .map(|c| match c {
                'ç' | 'Ç' => 'C',
                'ğ' | 'Ğ' => 'G',
                'ı' | 'I' | 'İ' | 'i' => 'I',
                'ö' | 'Ö' => 'O',
                'ş' | 'Ş' => 'S',
                'ü' | 'Ü' => 'U',
                c => c.to_ascii_uppercase(),
            })
            .collect::<String>()
    };
    [name, usage].into_iter().flatten().map(fold).collect()
}

/// Whether a room is a car park by its name or use (docs/adr/8125; IFC 4.3 `IfcSpaceTypeEnum.PARKING`: "a parking spot
/// for vehicles, including access, such as a parking aisle"): Otopark, Kapalı otopark, Garaj.
pub fn is_parking(name: Option<&str>, usage: Option<&str>) -> bool {
    folded_words(name, usage)
        .iter()
        .any(|t| t.contains("OTOPARK") || t.contains("GARAJ"))
}

/// How a room counts for the floor area ratio by its name and use when its brief does not say (docs/adr/8030): the
/// words of Planlı Alanlar İmar Yönetmeliği 22/1's rooms (otopark, sığınak, mescit, galeri, kapıcı, tesisat, kazan,
/// depo …) exempt; 5/8's fire stairs and halls outside the 30 %; every other room in.
pub fn emsal_by_use(name: Option<&str>, usage: Option<&str>) -> EmsalCount {
    let words = folded_words(name, usage);
    let has = |w: &str| words.iter().any(|t| t.contains(w));
    if has("YANGIN MERDIVEN") || has("YANGIN GUVENLIK") || has("KORUNUMLU") {
        return EmsalCount::Outside;
    }
    const EXEMPT: [&str; 17] = [
        "OTOPARK",
        "SIGINAK",
        "MESCIT",
        "GALERI",
        "ATRIUM",
        "KAPICI",
        "TESISAT",
        "KAZAN",
        "ISI MERKEZI",
        "SU DEPOSU",
        "JENERATOR",
        "TRAFO",
        "ENERJI ODASI",
        "KOMURLUK",
        "HIDROFOR",
        "COCUK OYUN",
        "KUTUPHANE",
    ];
    if EXEMPT.iter().any(|w| has(w)) {
        EmsalCount::Exempt
    } else {
        EmsalCount::Included
    }
}

/// The plan's cut height a new Mimari project starts with, metres (docs/adr/8012).
pub const NEW_PROJECT_CUT_HEIGHT: f64 = 1.2;

/// The room names a new Mimari project offers (docs/adr/8052 §2): the rooms Planlı Alanlar İmar Yönetmeliği 29/1–3 asks
/// of a dwelling (oturma odası, yatak odası, mutfak, banyo, tuvalet; hol and koridor) by the words its audit reads them by
/// (`room_names::kind_of`), and the other rooms of a dwelling's plan. Oda and Mahal offered only Adsız in a new project,
/// so every name was typed.
pub const NEW_PROJECT_SPACE_NAMES: [&str; 20] = [
    "Salon",
    "Oturma odası",
    "Yatak odası",
    "Ebeveyn yatak odası",
    "Çocuk odası",
    "Çalışma odası",
    "Mutfak",
    "Banyo",
    "Ebeveyn banyosu",
    "Duş",
    "WC",
    "Antre",
    "Hol",
    "Koridor",
    "Giyinme odası",
    "Kiler",
    "Çamaşırlık",
    "Depo",
    "Balkon",
    "Teras",
];

/// How the plan's lines are weighted (docs/adr/8013).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum LineGroups {
    /// Every object at its own pen, whatever the scale (absent: the same).
    #[default]
    Own,
    /// The line group of the scale the plan is drawn at ([`line_group`]).
    ByScale,
}

/// TS 88-23 / ISO 128-23's line groups (Tablo 2) by the scale a plan is drawn at, as the owner chose them
/// (docs/adr/8013): up to 1:`scale`, the group's wide line, mm; its narrow line is half. A scale between two takes
/// the group of the next smaller one up to it (a range holds from its scale until the next): 1:75 draws as 1:100,
/// 1:150 and 1:500 as 1:200.
pub const LINE_GROUPS: [(f64, f64); 4] = [
    (20.0, 0.7),
    (50.0, 0.5),
    (100.0, 0.35),
    (f64::INFINITY, 0.25),
];

/// The group an object's own pen is read in (docs/adr/8013): its width on a 1:50 plan, the tools' 0.5 mm wall and
/// 0.25 mm opening.
pub const LINE_GROUP_BASE: f64 = 0.5;

/// The wide line of 1:`scale`'s line group, mm ([`LINE_GROUPS`]).
pub fn line_group(scale: f64) -> f64 {
    LINE_GROUPS
        .iter()
        .find(|(upto, _)| scale <= *upto)
        .map_or(LINE_GROUP_BASE, |(_, wide)| *wide)
}

/// The lowest and highest plan cut height, metres: under a window's sill and over a door's head.
pub const CUT_HEIGHT_RANGE: (f64, f64) = (0.3, 3.0);

/// Text as the zoning plan's uses are compared: Turkish lower case.
fn fold_tr(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'İ' => 'i',
            'I' => 'ı',
            c => c,
        })
        .collect::<String>()
        .to_lowercase()
}

/// The profile `imar-plani`'s uses (`plan-kullanim`), code and label, read once from the catalog the program is built
/// with (the commands crate reads the same file as the built-in profile).
fn plan_uses() -> &'static [(String, String)] {
    static USES: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    USES.get_or_init(|| {
        let profile: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../../catalog/v1/profiles/imar-plani.json"
        ))
        .unwrap_or_default();
        profile["domains"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["id"] == "plan-kullanim")
            .flat_map(|d| d["values"].as_array().into_iter().flatten())
            .filter_map(|v| {
                Some((
                    v["code"].as_str()?.to_owned(),
                    v["label"].as_str()?.to_owned(),
                ))
            })
            .collect()
    })
}
