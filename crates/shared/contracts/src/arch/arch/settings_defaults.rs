//! The architecture settings' methods and the built-in wall styles (arch.rs re-exports it).

use super::*;

impl ArchSettings {
    /// The plan's cut height, metres (docs/adr/8012): its own, else [`crate::PLAN_CUT_HEIGHT`].
    pub fn plan_cut(&self) -> f64 {
        self.cut_height.unwrap_or(crate::PLAN_CUT_HEIGHT)
    }

    /// Whether it says its own plan cut height (KCAD 217, docs/adr/8012).
    pub fn has_plan_cut(&self) -> bool {
        self.cut_height.is_some()
    }

    /// The share of its own pen a plan at 1:`scale` draws an object with (docs/adr/8013): its line group's against
    /// 1:50's while the lines go by the scale ([`LineGroups::ByScale`]), else 1.
    pub fn pens_at(&self, scale: f64) -> f64 {
        match self.line_groups {
            Some(LineGroups::ByScale) => line_group(scale) / LINE_GROUP_BASE,
            _ => 1.0,
        }
    }

    /// Whether it says how its lines are weighted (KCAD 218, docs/adr/8013).
    pub fn has_line_groups(&self) -> bool {
        self.line_groups.is_some()
    }

    /// Whether it gives the parcel's zoning (KCAD 222, docs/adr/8030).
    pub fn has_zoning(&self) -> bool {
        self.zoning.is_some()
    }

    /// Whether it gives a site plan (KCAD 224, docs/adr/8032).
    pub fn has_site(&self) -> bool {
        self.site.is_some()
    }

    /// Whether its site plan has an edge against the neighbour's building (Mimari data 29, docs/adr/8142).
    pub fn has_party_edges(&self) -> bool {
        self.site
            .as_ref()
            .is_some_and(|s| s.edges.iter().any(|e| e.kind == SiteEdgeKind::Party))
    }

    /// Whether it names a municipality's regulation (KCAD 225, docs/adr/8034).
    pub fn has_local_rules(&self) -> bool {
        self.local_rules.is_some()
    }

    /// Whether it says the building has a sprinkler system (KCAD 226, docs/adr/8035).
    pub fn has_sprinklers(&self) -> bool {
        self.sprinklers
    }

    /// Whether it keeps the parcel's plan notes (Mimari data 11, docs/adr/8084).
    pub fn has_plan_notes(&self) -> bool {
        !self.plan_notes.is_empty()
    }

    /// Whether a plan note gives the plan's building height or storey count (Mimari data 16, docs/adr/8098).
    pub fn has_plan_limits(&self) -> bool {
        self.plan_notes.iter().any(|n| n.key.is_plan_limit())
    }

    /// Whether a plan note gives the plan's subasman (Mimari data 32, docs/adr/8158).
    pub fn has_plan_plinth(&self) -> bool {
        self.plan_notes.iter().any(|n| n.key.is_plinth())
    }

    /// Whether a plan note gives the plan's roof ridge, slope or eaves (Mimari data 33, docs/adr/8160).
    pub fn has_plan_roof(&self) -> bool {
        self.plan_notes.iter().any(|n| n.key.is_roof())
    }

    /// Whether a plan note gives the plan's projection or basement limit (Mimari data 34, docs/adr/8162).
    pub fn has_plan_mass(&self) -> bool {
        self.plan_notes.iter().any(|n| n.key.is_mass())
    }

    /// Whether it says the parcel's area's use (Mimari data 12, docs/adr/8085).
    pub fn has_zone(&self) -> bool {
        self.zone.is_some()
    }

    /// Whether it says the building's layout (Mimari data 28, docs/adr/8141).
    pub fn has_layout(&self) -> bool {
        self.layout.is_some()
    }

    /// The Bölge a level's storeys are read by (docs/adr/8144): its building's own, else the project's.
    pub fn zone_on(&self, level: &str) -> Option<Zone> {
        self.program
            .building_of_level(level)
            .and_then(|b| b.zone)
            .or(self.zone)
    }

    /// The plan notes a level's storeys are read by (docs/adr/8163): its building's own, and the project's on the
    /// measures its building does not note; its building's first, each in its order.
    pub fn plan_notes_on(&self, level: &str) -> Vec<&PlanNote> {
        let own: &[PlanNote] = self
            .program
            .building_of_level(level)
            .map_or(&[], |b| b.plan_notes.as_slice());
        own.iter()
            .chain(
                self.plan_notes
                    .iter()
                    .filter(|n| own.iter().all(|o| o.key != n.key)),
            )
            .collect()
    }

    /// The structural system a level's storeys are read by (docs/adr/8145): its building's own, else the project's.
    pub fn structure_on(&self, level: &str) -> Option<BuildingStructure> {
        self.program
            .building_of_level(level)
            .and_then(|b| b.structure)
            .or(self.structure)
    }

    /// Whether a level's storey is of a traditional cut stone masonry building (docs/adr/8094, 8145): its building's own
    /// declaration, else the project's; a room on no level, the project's.
    pub fn traditional_cut_stone_on(&self, level: Option<&str>) -> bool {
        match level {
            Some(l) => self
                .structure_on(l)
                .is_some_and(|s| s.traditional_cut_stone()),
            None => self.traditional_cut_stone(),
        }
    }

    /// Whether any building is traditional cut stone masonry: the project, or a program building of its own.
    pub fn any_traditional_cut_stone(&self) -> bool {
        self.traditional_cut_stone()
            || self
                .program
                .buildings
                .iter()
                .any(|b| b.structure.is_some_and(|s| s.traditional_cut_stone()))
    }

    /// Whether it keeps a delivery record (Mimari data 17, docs/adr/8099).
    pub fn has_deliveries(&self) -> bool {
        !self.deliveries.is_empty()
    }

    /// Whether it shows underlay models (Mimari data 18, docs/adr/8101).
    pub fn has_underlays(&self) -> bool {
        !self.underlays.is_empty()
    }

    /// Whether it keeps element types (Mimari data 19, docs/adr/8106).
    pub fn has_element_types(&self) -> bool {
        !self.element_types.is_empty()
    }

    /// The element type `key` names: by id, then by name (case aside) among `kind`'s when given.
    pub fn element_type(
        &self,
        key: &str,
        kind: Option<crate::ElementTypeKind>,
    ) -> Option<&crate::ElementType> {
        let folded = key.trim().to_lowercase();
        let of = |t: &&crate::ElementType| kind.is_none_or(|k| t.kind == k);
        self.element_types
            .iter()
            .filter(of)
            .find(|t| t.id == key)
            .or_else(|| {
                self.element_types
                    .iter()
                    .filter(of)
                    .find(|t| t.name.to_lowercase() == folded)
            })
    }

    /// Whether it says the building's structural system (Mimari data 15, docs/adr/8094).
    pub fn has_structure(&self) -> bool {
        self.structure.is_some()
    }

    /// Whether the building is a traditional cut stone masonry one (docs/adr/8094; PAİY 20/8-j, 22/1-m, 28/1-d).
    pub fn traditional_cut_stone(&self) -> bool {
        self.structure.is_some_and(|s| s.traditional_cut_stone())
    }

    /// Whether it keeps building materials (KCAD 150, docs/adr/0785).
    pub fn has_materials(&self) -> bool {
        !self.materials.is_empty()
    }

    /// The project's material of this id, or else of this name (case aside).
    pub fn material(&self, key: &str) -> Option<&crate::ArchMaterial> {
        self.materials.iter().find(|m| m.id == key).or_else(|| {
            let folded = key.to_lowercase();
            self.materials
                .iter()
                .find(|m| m.name.to_lowercase() == folded)
        })
    }

    pub fn is_empty(&self) -> bool {
        self == &ArchSettings::default()
    }

    /// Whether it says the level and view the drawing opens with (KCAD 120, docs/adr/0720 §1).
    pub fn has_level_state(&self) -> bool {
        self.active_level.is_some() || self.level_view.is_some()
    }

    /// Whether it keeps Mimari denetim's exceptions (KCAD 130, docs/adr/0732 §3).
    pub fn has_audit_exceptions(&self) -> bool {
        !self.audit_exceptions.is_empty()
    }

    /// Whether it keeps door and window types (KCAD 137, docs/adr/0772).
    pub fn has_opening_types(&self) -> bool {
        !self.opening_types.is_empty()
    }

    /// Whether a door or window type has a joinery code (KCAD 220, docs/adr/8028).
    pub fn has_opening_codes(&self) -> bool {
        self.opening_types.iter().any(|t| t.code.is_some())
    }

    /// Whether a door or window type says its frame and leaves or its U value (KCAD 229, docs/adr/8038).
    pub fn has_opening_specs(&self) -> bool {
        self.opening_types.iter().any(crate::OpeningType::has_specs)
    }

    /// Whether it keeps combinations of design options (KCAD 154, docs/adr/0808).
    pub fn has_option_combos(&self) -> bool {
        !self.option_combos.is_empty()
    }

    /// Whether it keeps design option sets (KCAD 153, docs/adr/0788).
    pub fn has_options(&self) -> bool {
        !self.options.is_empty()
    }

    /// Whether it keeps room modules (KCAD 142, docs/adr/0775).
    pub fn has_modules(&self) -> bool {
        !self.modules.is_empty()
    }

    /// The project's module of this id, or else of this name (case aside).
    pub fn module(&self, key: &str) -> Option<&crate::ArchModule> {
        let folded = key.trim().to_lowercase();
        self.modules.iter().find(|m| m.id == key).or_else(|| {
            self.modules
                .iter()
                .find(|m| m.name.to_lowercase() == folded)
        })
    }

    /// Whether a type of the project is a revolving, pocket or folding door or has their construction (docs/adr/0777):
    /// only schema 144 knows it.
    pub fn has_special_doors(&self) -> bool {
        self.opening_types.iter().any(|t| {
            t.operation.is_special()
                || t.build
                    .as_ref()
                    .is_some_and(crate::OpeningBuild::is_special)
        })
    }

    /// Whether a type of the project is a three- or four-leaf sliding door or window or has its tracks (docs/adr/0792):
    /// only schema 157 knows it.
    pub fn has_multi_slide(&self) -> bool {
        self.opening_types.iter().any(|t| {
            (t.operation == crate::OpeningOperation::Slide && t.leaves > 2)
                || t.build
                    .as_ref()
                    .is_some_and(crate::OpeningBuild::is_multi_slide)
        })
    }

    /// Whether a type of the project is an XOX slide or has two unequal sliding leaves (docs/adr/0807): only schema 153
    /// knows it.
    pub fn has_slide_more(&self) -> bool {
        self.opening_types.iter().any(|t| {
            let b = t.build.as_ref();
            t.operation == crate::OpeningOperation::Slide
                && ((t.leaves == 3 && b.is_some_and(|b| b.both_sides == Some(true)))
                    || (t.leaves == 2 && b.is_some_and(|b| b.split.is_some())))
        })
    }

    /// Whether a type of the project is an XOX slide (docs/adr/0807 §1).
    pub fn has_xox(&self) -> bool {
        self.opening_types.iter().any(|t| {
            t.operation == crate::OpeningOperation::Slide
                && t.leaves == 3
                && t.build.as_ref().is_some_and(|b| b.both_sides == Some(true))
        })
    }

    /// The project's type of this id, or else of this name (case aside).
    pub fn opening_type(&self, key: &str) -> Option<&crate::OpeningType> {
        let folded = key.trim().to_lowercase();
        self.opening_types.iter().find(|t| t.id == key).or_else(|| {
            self.opening_types
                .iter()
                .find(|t| t.name.to_lowercase() == folded)
        })
    }

    /// The detail walls are drawn at in a drawing at 1:`scale`.
    pub fn detail_at(&self, scale: f64) -> WallDetail {
        self.detail.unwrap_or_else(|| WallDetail::at_scale(scale))
    }

    /// Whether this project uses the optional room dictionaries (KCAD107).
    pub fn has_space_choices(&self) -> bool {
        !self.space_names.is_empty()
            || !self.space_usages.is_empty()
            || !self.space_number_prefixes.is_empty()
    }

    /// An explicit starting suggestion; no room or user draft is changed by reading it.
    pub fn space_first_number(&self, level: &str) -> Option<String> {
        self.space_number_prefixes
            .get(level)
            .map(|p| format!("{p}001"))
    }

    /// What is wrong with it; none when it holds.
    pub fn problem(&self) -> Option<(String, String)> {
        if let Some(p) = crate::FormAnswer::list_problem(&self.form_answers) {
            return Some((format!("formAnswers.{}", p.0), p.1));
        }
        if let Some(p) = PlanNote::list_problem(&self.plan_notes) {
            return Some(p);
        }
        if let Some(p) = self.structure.as_ref().and_then(BuildingStructure::problem) {
            return Some(p);
        }
        if let Some(p) = crate::Delivery::list_problem(&self.deliveries) {
            return Some(p);
        }
        if let Some(p) = crate::ModelUnderlay::list_problem(&self.underlays) {
            return Some(p);
        }
        if let Some(z) = &self.zoning
            && let Some(p) = z.problem()
        {
            return Some(p);
        }
        if let Some(s) = &self.site
            && let Some(p) = s.problem()
        {
            return Some(p);
        }
        if let Some(h) = self.cut_height {
            let (low, high) = CUT_HEIGHT_RANGE;
            if !(h.is_finite() && (low..=high).contains(&h)) {
                return Some((
                    "cutHeight".into(),
                    format!(
                        "Planın kesme yüksekliği {} ile {} m arasında olmalı; {} verildi.",
                        format!("{low:.2}").replace('.', ","),
                        format!("{high:.2}").replace('.', ","),
                        h.to_string().replace('.', ",")
                    ),
                ));
            }
        }
        if let Some(problem) = audit_exceptions_problem(&self.audit_exceptions) {
            return Some(problem);
        }
        if let Some(problem) = crate::opening_types_problem(&self.opening_types) {
            return Some(problem);
        }
        if let Some(problem) = crate::element_types_problem(&self.element_types) {
            return Some(problem);
        }
        if let Some((at, why)) = self.program.problem() {
            return Some((format!("program.{at}"), why));
        }
        if let Some(problem) = crate::arch_modules_problem(&self.modules) {
            return Some(problem);
        }
        if let Some(problem) = crate::materials_problem(&self.materials) {
            return Some(problem);
        }
        if let Some(problem) = crate::option_sets_problem(&self.options) {
            return Some(problem);
        }
        if let Some(problem) = crate::option_combos_problem(&self.options, &self.option_combos) {
            return Some(problem);
        }
        if let Some(why) = crate::annotation::names_problem(
            "kat",
            self.levels.iter().map(|l| (l.id.as_str(), l.name.as_str())),
        ) {
            return Some((
                "levels".into(),
                format!("Katlar geçersiz: {why}. Her katın kimliği ve adı ayrı olmalı."),
            ));
        }
        for (i, l) in self.levels.iter().enumerate() {
            if !(l.elevation.is_finite() && l.elevation.abs() <= 1.0e5) {
                return Some((
                    format!("levels[{i}].elevation"),
                    format!("“{}” katının kotu sonlu olmalı.", l.name),
                ));
            }
            if l.height.is_some_and(|h| !(h.is_finite() && h > 0.0)) {
                return Some((
                    format!("levels[{i}].height"),
                    format!("“{}” katının yüksekliği sıfırdan büyük olmalı.", l.name),
                ));
            }
        }
        for (key, label, values) in [
            ("spaceNames", "Mahal adı", &self.space_names),
            ("spaceUsages", "Mahal kullanımı", &self.space_usages),
        ] {
            if values.len() > 256 {
                return Some((
                    key.into(),
                    format!("{label} listesi en çok 256 değer içerir."),
                ));
            }
            let mut seen = std::collections::BTreeSet::new();
            for (i, value) in values.iter().enumerate() {
                if value.is_empty()
                    || value.trim() != value
                    || value.chars().count() > 256
                    || value.chars().any(char::is_control)
                {
                    return Some((
                        format!("{key}[{i}]"),
                        format!(
                            "{label} boş, başında/sonunda boşluklu veya kontrol karakterli olamaz; en çok 256 karakterdir."
                        ),
                    ));
                }
                if !seen.insert(value) {
                    return Some((
                        format!("{key}[{i}]"),
                        format!("“{value}” {} listesinde iki kez var.", label.to_lowercase()),
                    ));
                }
            }
        }
        // Build once only for opted-in projects; do not scan all floors for every prefix.
        let prefix_levels: std::collections::BTreeSet<_> = if self.space_number_prefixes.is_empty()
        {
            Default::default()
        } else {
            self.levels.iter().map(|l| l.id.as_str()).collect()
        };
        for (level, prefix) in &self.space_number_prefixes {
            let path = format!("spaceNumberPrefixes.{level}");
            if !prefix_levels.contains(level.as_str()) {
                return Some((
                    path,
                    format!("Mahal numara önekinin “{level}” katı projede yok."),
                ));
            }
            if prefix.is_empty()
                || prefix.trim() != prefix
                || prefix.chars().count() > 253
                || prefix.chars().any(char::is_control)
            {
                return Some((path, "Mahal numara öneki boş, başında/sonunda boşluklu veya kontrol karakterli olamaz; en çok 253 karakterdir.".into()));
            }
        }
        // Etkin kat and Kat görünümü the drawing opens with (docs/adr/0720 §1): a project's level, Katsız or none.
        if self.levels.is_empty() && self.has_level_state() {
            let path = if self.active_level.is_some() {
                "activeLevel"
            } else {
                "levelView"
            };
            return Some((
                path.into(),
                "Katı olmayan projenin etkin katı ve kat görünümü olmaz; önce kat ekleyin.".into(),
            ));
        }
        if let Some(Some(id)) = &self.active_level
            && !self.levels.iter().any(|l| l.id == *id)
        {
            return Some((
                "activeLevel".into(),
                format!(
                    "Etkin kat olarak verilen “{id}” kimlikli kat projede yok; var olan bir katın kimliğini verin ya da null (Katsız) yazın."
                ),
            ));
        }
        None
    }
}

/// The settings' problems a wall's level reference meets: none when it names one of `levels`.
pub fn level_problem(level: Option<&str>, levels: &[ArchLevel]) -> Option<String> {
    let id = level?;
    (!levels.iter().any(|l| l.id == id)).then(|| {
        format!("Projede “{id}” kimlikli kat yok. Katı Proje ayarları › Mimari'de ekleyin ya da var olan bir katı seçin.")
    })
}

pub(super) fn component(
    name: &str,
    thickness: Option<f64>,
    detail: WallDetail,
    hatch: Option<(&str, f64, Option<&str>)>,
    priority: u8,
) -> WallComponent {
    WallComponent {
        priority: Some(priority),
        name: name.into(),
        material: Some(name.into()),
        material_id: None,
        thickness,
        edge: None,
        hatch: hatch.map(|(pattern, scale, color)| ComponentHatch {
            pattern: pattern.into(),
            scale,
            angle: 0.0,
            color: color.map(str::to_owned),
        }),
        detail,
        wrap: false,
    }
}

/// KentOS's own wall styles (`CAD-ARCH-04`'s office template): a wall made with one takes it into the project, under
/// the same id. Thicknesses metres.
pub fn builtin_wall_styles() -> Vec<WallStyleDef> {
    use WallDetail::{Detailed, Standard};
    // Plaster and boards are finishes (5), insulation between (3), the masonry and concrete the core (1).
    let plaster = |t: f64, name: &str| component(name, Some(t), Detailed, None, 5);
    vec![
        WallStyleDef {
            id: "kentos-dis-duvar-25".into(),
            name: "Dış duvar 25".into(),
            components: vec![
                plaster(0.02, "İç sıva"),
                component("Tuğla", None, Standard, Some(("ANSI31", 1.0, None)), 1),
                // TS 5319's SN55 fitted to the layer: a zigzag between its sides (docs/adr/8014).
                component(
                    "Isı yalıtımı",
                    Some(0.05),
                    Standard,
                    Some(("SN55", 1.0, None)),
                    3,
                ),
                plaster(0.03, "Dış sıva"),
            ],
            caps: WallCaps::Closed,
            fill: Some("#5A5A5A".into()),
            width: Some(0.25),
            fire_rating: None,
            load_bearing: None,
        },
        WallStyleDef {
            id: "kentos-ic-duvar-15".into(),
            name: "İç duvar 15".into(),
            components: vec![
                plaster(0.02, "Sıva"),
                component("Tuğla", None, Standard, Some(("ANSI31", 1.0, None)), 1),
                plaster(0.02, "Sıva"),
            ],
            caps: WallCaps::Closed,
            fill: Some("#5A5A5A".into()),
            width: Some(0.15),
            fire_rating: None,
            load_bearing: None,
        },
        WallStyleDef {
            id: "kentos-gazbeton-20".into(),
            name: "Gazbeton 20".into(),
            components: vec![
                plaster(0.02, "Sıva"),
                // TS 5319's SN48, lightweight concrete (docs/adr/8014).
                component("Gazbeton", None, Standard, Some(("SN48", 1.0, None)), 1),
                plaster(0.02, "Sıva"),
            ],
            caps: WallCaps::Closed,
            fill: Some("#5A5A5A".into()),
            width: Some(0.20),
            fire_rating: None,
            load_bearing: None,
        },
        WallStyleDef {
            id: "kentos-betonarme-25".into(),
            name: "Betonarme perde 25".into(),
            components: vec![component(
                "Betonarme",
                None,
                Standard,
                Some(("SOLID", 1.0, Some("#A6A6A6"))),
                1,
            )],
            caps: WallCaps::Closed,
            fill: Some("#3C3C3C".into()),
            width: Some(0.25),
            fire_rating: None,
            load_bearing: None,
        },
        WallStyleDef {
            id: "kentos-bolme-10".into(),
            name: "Bölme duvar 10".into(),
            components: vec![
                plaster(0.0125, "Alçı levha"),
                component("Yalıtım", None, Detailed, Some(("SN55", 1.0, None)), 2),
                plaster(0.0125, "Alçı levha"),
            ],
            caps: WallCaps::Closed,
            fill: None,
            width: Some(0.10),
            fire_rating: None,
            load_bearing: None,
        },
    ]
}
