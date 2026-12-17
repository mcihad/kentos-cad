//! What a zoning plan's project keeps beside its drawing (plan/map-cad.md MAP-09, docs/adr/5040; `.kcad` schema 250):
//! the user's symbol choices for a plan level and a use, which Sembolü karardan ver and the zoning check read before
//! KentOS's table, and plan change drafts. A draft names the plan it changes, the drawing's revision it was made from,
//! its reason (the plan report's justification) and, for each decision area it changes, a field's value before and
//! after; it never writes the decision areas in force, so the plan in force stays as it is until the change is made
//! elsewhere. A draft is never an approved change: approval, the plan's number and its announcement are outside KentOS.
//! The file reader checks the structure here; the commands check the drawing.
//!
//! A plan drawn from its roads (docs/adr/9255) also keeps how it is worked out (`design`): the corner rule, the layers
//! the worked out blocks and edges lie on and the assumptions its figures are made with. What each object is in the plan
//! is on the object itself (`look.planPart`); its width, kind and decision are its attributes, by the names below.

use serde::{Deserialize, Serialize};

/// The most symbol choices a project keeps.
pub const MAX_KEPT_SYMBOLS: usize = 1000;
/// The most drafts a project keeps.
pub const MAX_PLAN_DRAFTS: usize = 100;
/// The most changes a draft holds.
pub const MAX_DRAFT_CHANGES: usize = 10_000;
/// The most characters of a draft's id.
pub const MAX_DRAFT_ID: usize = 64;
/// The most characters of a level, a use, a symbol id, a plan id and a value.
pub const MAX_ZONING_LABEL: usize = 200;
/// The most characters of a draft's reason.
pub const MAX_DRAFT_REASON: usize = 4000;

/// The decision area fields a draft may change (the profile `imar-plani`'s `karar-alani`): the use, the building order
/// and the measured values.
pub const DRAFT_FIELDS: [&str; 9] = [
    "Kullanim",
    "Nizam",
    "TAKS",
    "KAKS",
    "KatAdedi",
    "Hmax",
    "OnCekme",
    "YanCekme",
    "ArkaCekme",
];

/// A road's width between the blocks' edges, m (`look.planPart` road, docs/adr/9255 §2).
pub const PLAN_ROAD_WIDTH: &str = "Genislik";
/// A road's kind: `tasit`, `servis`, `yaya` or `bisiklet`.
pub const PLAN_ROAD_KIND: &str = "Tur";
/// The radius of the turning circle at a road's free ends, m.
pub const PLAN_ROAD_TURN: &str = "DonusYaricapi";
/// A road's sidewalk on each side, m (docs/adr/9255 §46).
pub const PLAN_ROAD_SIDEWALK: &str = "Kaldirim";
/// A road's median down its middle, m.
pub const PLAN_ROAD_MEDIAN: &str = "Refuj";
/// A road's bicycle lane on each side, m.
pub const PLAN_ROAD_CYCLE: &str = "BisikletSeridi";
/// The attribute a plan's road areas carry (docs/adr/9255 §47), with what each is: what new areas take away and the
/// follower redraws.
pub const ZONING_ROAD_AREA_ATTR: &str = "Yol alanı";
/// A road area's kinds.
pub const ROAD_AREA_SIDEWALK: &str = "kaldırım";
pub const ROAD_AREA_MEDIAN: &str = "refüj";
/// The narrowest sidewalk the pedestrian ways regulation's table gives (Yaya Yolları ve Kaldırımların Tasarım Kuralları
/// Hakkında Yönetmelik, 2024, Ek-2 Tablo-1: a street in a dwelling area), m.
pub const LEAST_SIDEWALK: f64 = 2.25;
/// The narrowest one-way bicycle lane (Bisiklet Yolları Yönetmeliği m.4/8, Ek-1: 0.90 m and 0.20 m lines each side), m.
pub const LEAST_CYCLE: f64 = 1.30;
/// The kinds of road vehicles do not turn from: a block's corner at one is not set back.
pub const PLAN_FOOT_KINDS: [&str; 2] = ["yaya", "bisiklet"];
/// The widest road a plan has, m (the profile `imar-plani`'s limit).
pub const MAX_PLAN_ROAD_WIDTH: f64 = 200.0;
/// The most steps a corner rule has.
pub const MAX_PLAN_CORNER_STEPS: usize = 10;
/// The farthest a corner goes back along an edge, m.
pub const MAX_PLAN_CORNER: f64 = 100.0;

/// How a block's corner between two roads is drawn (köşe kırığı, docs/adr/9255 §4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum PlanCornerShape {
    /// Cut straight (kırık), each edge set back by the width of the road it faces.
    #[default]
    Cut,
    /// Rounded (yay) by the larger of the two measures.
    Round,
}

/// A corner's measure on an edge that faces a road narrower than `below`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanCornerStep {
    /// Roads narrower than this, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub below: f64,
    /// How far the corner goes back along the edge, or its radius, m; 0: no corner.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub size: f64,
}

/// The plan's corner rule: by the width of the road an edge faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanCorners {
    #[serde(default)]
    pub shape: PlanCornerShape,
    /// The narrowest roads first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<PlanCornerStep>,
    /// The measure on the roads no step names, m.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub beyond: f64,
}

/// A development area's corners: 5 m where the road is narrower than 20 m, else 7 m (the measures of İstanbul's
/// metropolitan municipality, 2012; docs/adr/9255 §4).
impl Default for PlanCorners {
    fn default() -> Self {
        PlanCorners {
            shape: PlanCornerShape::Cut,
            steps: vec![PlanCornerStep {
                below: 20.0,
                size: 5.0,
            }],
            beyond: 7.0,
        }
    }
}

/// A ready corner rule (docs/adr/9255 §25): the rows of the same decision as the default (İstanbul's metropolitan
/// municipality, transport department, 07.06.2012), by the kind of area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum PlanCornerPreset {
    /// Tarihî alan: 3 m on a road narrower than 20 m, else 5 m.
    #[serde(rename = "tarihi")]
    Historic,
    /// Yerleşik alan: 3 m on a road narrower than 15 m, else 5 m.
    #[serde(rename = "yerlesik")]
    Settled,
    /// Gelişme alanı and kentsel dönüşüm: 5 m on a road narrower than 20 m, else 7 m (the default).
    #[serde(rename = "gelisme")]
    Development,
    /// Konut dışı çalışma alanı: 12 m on every road.
    #[serde(rename = "calisma")]
    Work,
}

impl PlanCornerPreset {
    pub const ALL: [PlanCornerPreset; 4] = [
        PlanCornerPreset::Historic,
        PlanCornerPreset::Settled,
        PlanCornerPreset::Development,
        PlanCornerPreset::Work,
    ];

    /// The rule, cut straight.
    pub fn corners(self) -> PlanCorners {
        let (steps, beyond) = match self {
            PlanCornerPreset::Historic => (vec![(20.0, 3.0)], 5.0),
            PlanCornerPreset::Settled => (vec![(15.0, 3.0)], 5.0),
            PlanCornerPreset::Development => (vec![(20.0, 5.0)], 7.0),
            PlanCornerPreset::Work => (Vec::new(), 12.0),
        };
        PlanCorners {
            shape: PlanCornerShape::Cut,
            steps: steps
                .into_iter()
                .map(|(below, size)| PlanCornerStep { below, size })
                .collect(),
            beyond,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PlanCornerPreset::Historic => "Tarihî alan",
            PlanCornerPreset::Settled => "Yerleşik alan",
            PlanCornerPreset::Development => "Gelişme alanı",
            PlanCornerPreset::Work => "Konut dışı çalışma alanı",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            PlanCornerPreset::Historic => "tarihi",
            PlanCornerPreset::Settled => "yerlesik",
            PlanCornerPreset::Development => "gelisme",
            PlanCornerPreset::Work => "calisma",
        }
    }

    /// The preset whose rule `c` is, if any.
    pub fn of(c: &PlanCorners) -> Option<PlanCornerPreset> {
        Self::ALL.into_iter().find(|p| p.corners() == *c)
    }
}

/// How the project's zoning plan is worked out from its roads (docs/adr/9255 §6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanDesign {
    #[serde(default)]
    pub corners: PlanCorners,
    /// The layer a new block lies on, by its id.
    pub block_layer: String,
    /// The layer the roads' outer edge lies on, by its id.
    pub edge_layer: String,
    /// The floor area a person is given, m²: an assumption of the plan, said wherever a population is.
    #[serde(default = "default_person_area")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m2")))]
    pub person_area: f64,
    /// The district's projected population, which chooses the standards' column (EK-2 note 1); absent: the plan's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub district_population: Option<u32>,
}

/// 35 m² a person: within the 30 to 50 m² approved plans' reports use (docs/adr/9255 §7).
pub const PLAN_PERSON_AREA: f64 = 35.0;

fn default_person_area() -> f64 {
    PLAN_PERSON_AREA
}

impl PlanDesign {
    /// A new plan's, its blocks and edges on the layers of these ids.
    pub fn on(block_layer: &str, edge_layer: &str) -> PlanDesign {
        PlanDesign {
            corners: PlanCorners::default(),
            block_layer: block_layer.to_owned(),
            edge_layer: edge_layer.to_owned(),
            person_area: PLAN_PERSON_AREA,
            district_population: None,
        }
    }
}

/// What is wrong with how a plan is worked out, or none.
pub fn plan_design_problem(d: &PlanDesign) -> Option<String> {
    if d.corners.steps.len() > MAX_PLAN_CORNER_STEPS {
        return Some(format!(
            "design.corners.steps: köşe kuralında en çok {MAX_PLAN_CORNER_STEPS} basamak olur"
        ));
    }
    let size_ok = |v: f64| v.is_finite() && (0.0..=MAX_PLAN_CORNER).contains(&v);
    for (i, s) in d.corners.steps.iter().enumerate() {
        if !(s.below.is_finite() && s.below > 0.0 && s.below <= MAX_PLAN_ROAD_WIDTH)
            || (i > 0 && s.below <= d.corners.steps[i - 1].below)
        {
            return Some(format!(
                "design.corners.steps[{i}].below: yol genişliği 0 ile {MAX_PLAN_ROAD_WIDTH} m arasında ve öncekinden büyük olmalı"
            ));
        }
        if !size_ok(s.size) {
            return Some(format!(
                "design.corners.steps[{i}].size: köşe ölçüsü 0 ile {MAX_PLAN_CORNER} m arasında olmalı"
            ));
        }
    }
    if !size_ok(d.corners.beyond) {
        return Some(format!(
            "design.corners.beyond: köşe ölçüsü 0 ile {MAX_PLAN_CORNER} m arasında olmalı"
        ));
    }
    for (name, layer) in [("blockLayer", &d.block_layer), ("edgeLayer", &d.edge_layer)] {
        if layer.trim().is_empty() || layer.chars().count() > MAX_ZONING_LABEL {
            return Some(format!(
                "design.{name}: katmanın kimliği 1–{MAX_ZONING_LABEL} karakterdir"
            ));
        }
    }
    if !(d.person_area.is_finite() && (5.0..=500.0).contains(&d.person_area)) {
        return Some(
            "design.personArea: kişi başına inşaat alanı 5 ile 500 m² arasında olmalı".into(),
        );
    }
    None
}

/// The user's symbol for a use at a level: a library id among the level's choices.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningSymbolPick {
    pub level: String,
    #[serde(rename = "use")]
    pub usage: String,
    pub symbol: String,
}

/// A change a draft makes to a decision area: the field and its value before (empty: the area had none) and after.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanDraftChange {
    /// The decision area's persistent id.
    pub area: String,
    pub field: String,
    #[serde(default)]
    pub before: String,
    pub after: String,
}

/// A plan change draft: its id, the plan (`PlanKimlik`) it changes, the drawing's revision it was made from, its
/// reason and its changes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanDraft {
    pub id: String,
    pub plan: String,
    pub revision: String,
    pub reason: String,
    pub changes: Vec<PlanDraftChange>,
}

/// The project's zoning plan data (schema 250): the kept symbol choices and the plan change drafts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningPlanData {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<ZoningSymbolPick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drafts: Vec<PlanDraft>,
    /// How the plan is worked out from its roads (docs/adr/9255; the `.kcad`'s named extension `kentos.plan-parts`);
    /// absent: no plan was drawn so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<PlanDesign>,
}

impl ZoningPlanData {
    /// Neither a choice, a draft nor a plan's design: a project keeps none then.
    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty() && self.drafts.is_empty() && self.design.is_none()
    }
}

/// A short text: not empty, no space at its ends, no control character, at most `most` characters.
fn label_ok(t: &str, most: usize) -> bool {
    !t.is_empty() && t.trim() == t && t.chars().count() <= most && !t.chars().any(char::is_control)
}

/// A persistent id as the drawing writes it: a lowercase, hyphenated UUID.
fn uid_ok(t: &str) -> bool {
    t.len() == 36
        && t.char_indices().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == '-'
            } else {
                c.is_ascii_digit() || ('a'..='f').contains(&c)
            }
        })
}

/// Why the data cannot be kept: the field and what is wrong, or none.
pub fn zoning_plan_problem(d: &ZoningPlanData) -> Option<String> {
    if let Some(problem) = d.design.as_ref().and_then(plan_design_problem) {
        return Some(problem);
    }
    if d.symbols.len() > MAX_KEPT_SYMBOLS {
        return Some(format!(
            "symbols: en çok {MAX_KEPT_SYMBOLS} sembol seçimi saklanır"
        ));
    }
    for (i, s) in d.symbols.iter().enumerate() {
        if ![&s.level, &s.usage, &s.symbol]
            .iter()
            .all(|t| label_ok(t, MAX_ZONING_LABEL))
        {
            return Some(format!(
                "symbols[{i}]: kademe, kullanım ve sembol boşluksuz başlayıp biten 1–{MAX_ZONING_LABEL} karakterdir"
            ));
        }
        if d.symbols[..i]
            .iter()
            .any(|o| o.level == s.level && o.usage == s.usage)
        {
            return Some(format!(
                "symbols[{i}]: aynı kademe ve kullanımın sembolü iki kez yazılmış"
            ));
        }
    }
    if d.drafts.len() > MAX_PLAN_DRAFTS {
        return Some(format!(
            "drafts: en çok {MAX_PLAN_DRAFTS} plan değişikliği taslağı saklanır"
        ));
    }
    for (i, t) in d.drafts.iter().enumerate() {
        let at = |f: &str| format!("drafts[{i}].{f}");
        if !label_ok(&t.id, MAX_DRAFT_ID) {
            return Some(format!(
                "{}: taslağın kimliği boşluksuz başlayıp biten 1–{MAX_DRAFT_ID} karakterdir",
                at("id")
            ));
        }
        if d.drafts[..i].iter().any(|o| o.id == t.id) {
            return Some(format!("{}: “{}” kimlikli iki taslak var", at("id"), t.id));
        }
        if !label_ok(&t.plan, MAX_ZONING_LABEL) {
            return Some(format!(
                "{}: planın kimliği boşluksuz başlayıp biten 1–{MAX_ZONING_LABEL} karakterdir",
                at("plan")
            ));
        }
        if t.revision.is_empty() || !t.revision.chars().all(|c| c.is_ascii_digit()) {
            return Some(format!(
                "{}: taslağın yapıldığı çizim sürümü bir tamsayı yazısıdır",
                at("revision")
            ));
        }
        if t.reason.trim() != t.reason
            || t.reason.is_empty()
            || t.reason.chars().count() > MAX_DRAFT_REASON
        {
            return Some(format!(
                "{}: gerekçe boşluksuz başlayıp biten 1–{MAX_DRAFT_REASON} karakterdir",
                at("reason")
            ));
        }
        if t.changes.is_empty() || t.changes.len() > MAX_DRAFT_CHANGES {
            return Some(format!(
                "{}: taslakta 1–{MAX_DRAFT_CHANGES} değişiklik olur",
                at("changes")
            ));
        }
        for (k, c) in t.changes.iter().enumerate() {
            let at = format!("drafts[{i}].changes[{k}]");
            if !uid_ok(&c.area) {
                return Some(format!(
                    "{at}.area: karar alanının kimliği küçük harfli, tireli bir UUID'dir"
                ));
            }
            if !DRAFT_FIELDS.contains(&c.field.as_str()) {
                return Some(format!(
                    "{at}.field: taslak yalnız {} alanlarını değiştirir",
                    DRAFT_FIELDS.join(", ")
                ));
            }
            if t.changes[..k]
                .iter()
                .any(|o| o.area == c.area && o.field == c.field)
            {
                return Some(format!(
                    "{at}: aynı karar alanının aynı alanı iki kez değişiyor"
                ));
            }
            if !(c.before.is_empty() || label_ok(&c.before, MAX_ZONING_LABEL))
                || !label_ok(&c.after, MAX_ZONING_LABEL)
            {
                return Some(format!(
                    "{at}: önceki ve sonraki değer boşluksuz başlayıp biten en çok {MAX_ZONING_LABEL} karakterdir; sonraki boş olmaz"
                ));
            }
            if c.before == c.after {
                return Some(format!("{at}: önceki ve sonraki değer aynı"));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> ZoningPlanData {
        ZoningPlanData {
            symbols: vec![ZoningSymbolPick {
                level: "uip".into(),
                usage: "konut".into(),
                symbol: "a".into(),
            }],
            drafts: vec![PlanDraft {
                id: "T1".into(),
                plan: "UİP-1".into(),
                revision: "0".into(),
                reason: "Gerekçe".into(),
                changes: vec![PlanDraftChange {
                    area: "0192f5c0-5040-7000-8000-000000000001".into(),
                    field: "Kullanim".into(),
                    before: "park".into(),
                    after: "ticaret".into(),
                }],
            }],
            design: None,
        }
    }

    #[test]
    fn a_plan_s_design_is_kept_and_each_rule_refuses() {
        let with = |change: fn(&mut PlanDesign)| {
            let mut design = PlanDesign::on("ada", "yol");
            change(&mut design);
            ZoningPlanData {
                design: Some(design),
                ..ZoningPlanData::default()
            }
        };
        let whole = with(|_| ());
        assert!(!whole.is_empty());
        assert_eq!(zoning_plan_problem(&whole), None);
        let json = serde_json::to_value(&whole).expect("json");
        assert_eq!(
            json["design"],
            serde_json::json!({"corners": {"shape": "cut", "steps": [{"below": 20.0, "size": 5.0}], "beyond": 7.0},
                "blockLayer": "ada", "edgeLayer": "yol", "personArea": 35.0})
        );
        assert_eq!(
            serde_json::from_value::<ZoningPlanData>(json).expect("read"),
            whole
        );
        let refused = |change| zoning_plan_problem(&with(change)).is_some();
        assert!(refused(|d| d.corners.beyond = f64::NAN));
        assert!(refused(|d| d.corners.steps[0].size = -1.0));
        assert!(refused(|d| d.corners.steps[0].below = 0.0));
        assert!(refused(|d| {
            let s = d.corners.steps[0];
            d.corners.steps.push(s);
        }));
        assert!(refused(|d| d.block_layer = " ".into()));
        assert!(refused(|d| d.person_area = 0.0));
    }

    #[test]
    fn a_draft_and_a_choice_are_kept_and_each_rule_refuses() {
        assert_eq!(zoning_plan_problem(&draft()), None);
        let refused = |change: fn(&mut ZoningPlanData)| {
            let mut d = draft();
            change(&mut d);
            zoning_plan_problem(&d).is_some()
        };
        assert!(refused(|d| d.symbols.push(d.symbols[0].clone())));
        assert!(refused(|d| d.drafts[0].reason = String::new()));
        assert!(refused(|d| d.drafts[0].revision = "x".into()));
        assert!(refused(|d| d.drafts[0].changes.clear()));
        assert!(refused(|d| d.drafts[0].changes[0].field = "Plan".into()));
        assert!(refused(|d| d.drafts[0].changes[0].after = "park".into()));
        assert!(refused(|d| d.drafts[0].changes[0].area = "X".into()));
        assert!(refused(|d| d.drafts.push(d.drafts[0].clone())));
    }
}
