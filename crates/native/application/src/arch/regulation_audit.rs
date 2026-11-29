//! Mevzuat denetimi (docs/adr/8033, 8034; ADV-23, M33–M34): Planlı Alanlar İmar Yönetmeliği's rules measured on the
//! drawing, each finding saying what it measured, the limit, the article and the gazette it stands in.
//!
//! - **Piyesler (29/1):** each dwelling has a living room (narrow side 3.00 m, net 12.0 m²), a bedroom (2.50 m, 9.00
//!   m²), a kitchen (1.50 m, 3.30 m²), a bathroom (1.50 m, 3.00 m²) and a toilet (1.00 m, 1.20 m²). A room is known by
//!   its name or use (Salon, Yatak odası, Mutfak, Banyo, WC …); its net area is its inner faces' (whatever method it is
//!   measured by), its narrow side the diameter of the largest circle inside it (the program check's net width). A
//!   dwelling is a building program's independent unit whose nature is a dwelling's (Daire, Mesken, Konut) or not given;
//!   it lacking one of the five is said (29/1), a bathroom standing for the toilet in one of three rooms or fewer (29/2).
//!   Without a program the rooms are measured, no dwelling counted.
//! - **Hol ve koridor (29/3):** net width at least 1.20 m.
//! - **İç yükseklik (28/4–6, docs/adr/8040 §3):** a named room's finished floor to its ceiling (its asma tavan, its
//!   height typed, the slab over it's plastered underside; without one, floor to floor: a bound over it): an inhabited
//!   room at least 2.60 m; a wet room, a pantry or store, the room under a stair and a passage 2.20 m (28/5); a garage,
//!   a boiler room and a technical room 2.20 m (28/6). Not read: outdoor rooms, shelters, shafts, attics, rooms with
//!   no name and no use, rooms on a mezzanine (28/4: "asma katlar hariç").
//! - **Kat yüksekliği (28/1-c) ve kapılar (39/1):** both changed (12.8.2023, 13.8.2025) and are read by the
//!   application date's version: the standards package's Python (docs/adr/8083), as 34/1 and 34/8 below.
//! - **Merdivenler (31, docs/adr/8034):** a common stair's flight and landings at least 1.20 m in a dwelling building,
//!   1.50 m in another; a stair inside a dwelling unit 1.00 m. A stair is a unit's when the room it stands in is; outside
//!   every room of its level it is the building's outdoor steps, whose flight 31/1-a does not measure. The riser at most
//!   0.16 m, 0.18 m where the building has an elevator; 2a+b 0.60–0.64 m, the tread at least 0.27 m, a curved or a
//!   balanced stair's (docs/adr/8045 §1) at least 0.10 m at its narrow end (31/2-c). A common stair has railings on both
//!   sides (31/1-ç), any other of more than one step at least one (38/1).
//! - **Rampalar (30/12, 38/1):** the slope by the rise: 8 % up to 0.15 m, 7 % to 0.50 m, 6 % to 1.00 m, 5 % above;
//!   railings. A ramp 2.75 m wide or wider is a vehicle ramp (Otopark Yönetmeliği), not read.
//! - **Pencereler (38/1):** a window above the ground storey whose sill is below 0.90 m asks for a 1.10 m railing.
//! - **Işıklık ve hava bacası (32/2, 32/3):** a void named Işıklık (Aydınlık) at least 1.50 m and 4.50 m² in a building
//!   of one to six storeys, 2.00 m and 9.00 m² in a taller one; a void named Hava bacası 0.60 × 0.60 m.
//! - **Asansör (34/2, 34/5):** an elevator is a space named Asansör or KentOS's Asansör block (docs/adr/8045 §5): a
//!   shaft's net size at least the cabin's (narrow side 1.20 m, 1.80 m²), a block's cabin too and its door 0.90 m, a block
//!   in a shaft read with it; the landing its door opens to at least 1.20 m before a sliding door, 1.50 m before a hinged
//!   one. In ten storeys or more one of them a stretcher's: 1.20 m, 2.52 m², a 1.10 m door (34/5). Whether a building
//!   needs an elevator or its place (34/1) and which storeys it serves (34/8) changed on 1.7.2026 and are read by the
//!   application date's version: the standards package's Python (catalog/standards/mimari-mevzuat, docs/adr/8078).
//!
//! - **Çatılar (40, 42; docs/adr/8044 §9):** the ridge over the saçak seviyesi (40/4), the eaves (42/1), a vent over the
//!   roof (40/5) and a chimney over the ridge (BYKHY 58/2) are the standards package's rules (docs/adr/8159), on the
//!   roofs' measures ([`crate::roof_audit`]) the audit facts carry.
//!
//! **Yerel yönetmelik** (`ArchSettings::local_rules`): the municipality's values are read over these where they differ,
//! as PAİY 69/3 applies them. Sivas İmar Yönetmeliği (10.11.2022): common stairs 1.30 m and their intermediate landings
//! 1.30 m (31/1-a); an air shaft's narrow side 0.30 m and 0.36 m² (32/3); a light well by the storeys it serves
//! (32/2-a). Its roof (40/5-e, 40/5-g, 42/5), elevator, storey height and door articles (34/1, 34/8, 28/1-c, 39/1) are
//! the standards package's.
//! A stricter value binds and the other layer's is named beside it; a looser one a drawing keeps while missing the
//! national value is a conflict (`regulation_conflict`) the administration decides.
//!
//! The limits are the regulation's own where a plan says nothing more; a finding is the drawing's measure, not an
//! approval, and a plan's notes come first.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kentos_commands::{
    ArchAuditFinding, ArchLevel, Entity, LocalRules, OpeningForm, OpeningOperation, ProgramUnit,
    Railings, UnitKind, codes,
};
use kentos_domain::space_follow::SpaceSearch;
use kentos_domain::{Document, Slot};
use kentos_geometry_core::Vec2 as V;
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::geom::arch;
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::region::inside_area;
use serde_json::json;

/// The rule set's name: the regulation and its last amendment read (docs/adr/8033, 8034).
pub const RULE_SET: &str = "PAİY (3.7.2017/30113; son değişiklik 1.7.2026/33297)";

/// Sivas İmar Yönetmeliği's gazette (docs/adr/8034).
pub const SIVAS_GAZETTE: &str = "10.11.2022/32009";

/// The regulation's own gazette, for an article never amended.
const ORIGINAL: &str = "3.7.2017/30113";

/// Whose rule an article is (docs/adr/8034).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Planlı Alanlar İmar Yönetmeliği.
    Paiy,
    /// Sivas Belediyesi İmar Yönetmeliği.
    Sivas,
    /// Binaların Yangından Korunması Hakkında Yönetmelik (docs/adr/8035).
    Bykhy,
    /// Otopark Yönetmeliği (docs/adr/8036).
    Otopark,
    /// Sığınak Yönetmeliği (docs/adr/8036).
    Siginak,
    /// TS 825:2024 Binalarda ısı yalıtım kuralları, binding by Tebliğ MHGM-2025/1 (docs/adr/8038).
    Ts825,
    /// Mimarlık ve Mühendislik Projelerinin Dijital Olarak Hazırlanması Hakkında Yönetmelik (docs/adr/8047 §9).
    Dijital,
}

impl Source {
    /// Its name ending a message: “PAİY”, “Sivas”.
    pub fn short(self) -> &'static str {
        match self {
            Source::Paiy => "PAİY",
            Source::Sivas => "Sivas",
            Source::Bykhy => "BYKHY",
            Source::Otopark => "Otopark Yön.",
            Source::Siginak => "Sığınak Yön.",
            Source::Ts825 => "TS 825",
            Source::Dijital => "Dijital Proje Yön.",
        }
    }

    /// Its name in a finding's rule: “PAİY”, “Sivas İmar Yön.”.
    pub fn named(self) -> &'static str {
        match self {
            Source::Paiy => "PAİY",
            Source::Sivas => "Sivas İmar Yön.",
            Source::Bykhy => "BYKHY",
            Source::Otopark => "Otopark Yön.",
            Source::Siginak => "Sığınak Yön.",
            Source::Ts825 => "TS 825:2024",
            Source::Dijital => "Dijital Proje Yön.",
        }
    }
}

/// An article of a regulation and the gazette it stands in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Article {
    pub source: Source,
    pub article: &'static str,
    pub gazette: &'static str,
}

impl Article {
    /// Planlı Alanlar İmar Yönetmeliği's article.
    pub const fn paiy(article: &'static str, gazette: &'static str) -> Self {
        Self {
            source: Source::Paiy,
            article,
            gazette,
        }
    }

    /// Sivas İmar Yönetmeliği's article.
    pub const fn sivas(article: &'static str) -> Self {
        Self {
            source: Source::Sivas,
            article,
            gazette: SIVAS_GAZETTE,
        }
    }

    /// As a finding's `rule` names it: “PAİY 29/1 · RG 3.7.2017/30113”, “Sivas İmar Yön. 31/1-a · RG 10.11.2022/32009”.
    pub fn named(self) -> String {
        format!(
            "{} {} · RG {}",
            self.source.named(),
            self.article,
            self.gazette
        )
    }

    /// As a finding's message ends: “PAİY 29/1”; an amended article with its amendment's date, “PAİY 39/1-c
    /// (13.8.2025)”: the rule a drawing of last year kept may be a new one.
    pub fn short(self) -> String {
        match self.gazette.strip_suffix(" değişikliğiyle") {
            Some(g) => format!(
                "{} {} ({})",
                self.source.short(),
                self.article,
                g.split('/').next().unwrap_or(g)
            ),
            None => format!("{} {}", self.source.short(), self.article),
        }
    }
}

pub const ROOMS_ARTICLE: Article = Article::paiy("29/1", ORIGINAL);
pub const CORRIDOR_ARTICLE: Article = Article::paiy("29/3", ORIGINAL);
pub const INHABITED_HEIGHT_ARTICLE: Article = Article::paiy("28/4", ORIGINAL);
pub const SERVICE_HEIGHT_ARTICLE: Article = Article::paiy("28/5", ORIGINAL);
pub const TECHNICAL_HEIGHT_ARTICLE: Article = Article::paiy("28/6", ORIGINAL);
pub const RAMP_ARTICLE: Article = Article::paiy("30/12", ORIGINAL);
pub const STAIR_WIDTH_ARTICLE: Article = Article::paiy("31/1-a", ORIGINAL);
pub const STAIR_RAILING_ARTICLE: Article = Article::paiy("31/1-ç", ORIGINAL);
pub const RISER_ARTICLE: Article = Article::paiy("31/2-a", ORIGINAL);
pub const STEP_ARTICLE: Article = Article::paiy("31/2-b", ORIGINAL);
pub const WINDER_ARTICLE: Article = Article::paiy("31/2-c", ORIGINAL);
pub const LIGHTWELL_ARTICLE: Article = Article::paiy("32/2-a", ORIGINAL);
pub const TALL_LIGHTWELL_ARTICLE: Article = Article::paiy("32/2-b", ORIGINAL);
pub const AIR_SHAFT_ARTICLE: Article = Article::paiy("32/3", ORIGINAL);
pub const CABIN_ARTICLE: Article = Article::paiy("34/2", ORIGINAL);
pub const STRETCHER_ARTICLE: Article = Article::paiy("34/5", ORIGINAL);
pub const RAILING_ARTICLE: Article = Article::paiy("38/1", ORIGINAL);
pub const SECTIONS_ARTICLE: Article = Article::paiy("57/2-a-6", ORIGINAL);
pub const SIVAS_STAIR_ARTICLE: Article = Article::sivas("31/1-a");
pub const SIVAS_LIGHTWELL_ARTICLE: Article = Article::sivas("32/2-a");
pub const SIVAS_AIR_SHAFT_ARTICLE: Article = Article::sivas("32/3");

/// The codes the group finds, in their order: PAİY's and the local regulation's, then the fire regulation's
/// (docs/adr/8035). Only the codes this group makes: an exception on a standards package's finding (34/1's and 34/8's,
/// 28/1-c's and 39/1's, the rule set's own; catalog/standards/mimari-mevzuat, docs/adr/8078, 8083) is never stale to
/// it, nor pruned by it.
pub const CODES: [&str; 37] = [
    codes::PAIY_ROOM_MISSING,
    codes::PAIY_ROOM_AREA_BELOW,
    codes::PAIY_ROOM_WIDTH_BELOW,
    codes::PAIY_CORRIDOR_NARROW,
    codes::PAIY_INSIDE_HEIGHT_BELOW,
    codes::PAIY_STAIR_WIDTH_NARROW,
    codes::PAIY_STAIR_LANDING_SHORT,
    codes::PAIY_STAIR_RISER_HIGH,
    codes::PAIY_STAIR_STEP,
    codes::PAIY_RAILING_MISSING,
    codes::PAIY_RAMP_STEEP,
    codes::PAIY_WINDOW_RAILING,
    codes::PAIY_RAILING_LOW,
    codes::PAIY_RAILING_GAP,
    codes::PAIY_LIGHTWELL_SMALL,
    codes::PAIY_AIR_SHAFT_SMALL,
    codes::PAIY_ELEVATOR_SMALL,
    codes::PAIY_ELEVATOR_STRETCHER,
    codes::PAIY_ELEVATOR_LANDING_NARROW,
    codes::PAIY_SECTIONS_MISSING,
    codes::PAIY_SECTION_STAIR_MISSING,
    codes::PAIY_ELEVATIONS_MISSING,
    codes::REGULATION_CONFLICT,
    codes::BYKHY_ESCAPE_DISTANCE_OVER,
    codes::BYKHY_ESCAPE_NO_ROUTE,
    codes::BYKHY_EXIT_WIDTH_BELOW,
    codes::BYKHY_EXIT_COUNT_BELOW,
    codes::BYKHY_CORRIDOR_NARROW,
    codes::BYKHY_STAIR_COUNT_BELOW,
    codes::PARKING_SHORT,
    codes::PARKING_SPACE_SMALL,
    codes::PARKING_AREA_SHORT,
    codes::PARKING_DISABLED_SHORT,
    codes::PARKING_CHARGING_SHORT,
    codes::SHELTER_SHORT,
    codes::SHELTER_EXIT_COUNT,
    codes::SHELTER_HEIGHT_LOW,
];

/// A fix a finding offers (docs/adr/8034): `cad.arch.edit`'s operation on its first object (a stair, a ramp) and the
/// words its button says.
#[derive(Clone, Debug, PartialEq)]
pub struct Fix {
    pub label: String,
    /// The command's operation; `cad.blocks.parameters`' values set (docs/adr/8045 §5).
    pub operation: serde_json::Value,
    /// The command that applies it on the finding's first object; none: `cad.arch.edit` (a slab's edge is
    /// `cad.slabs.edit`'s, docs/adr/8045 §4; an elevator block's cabin `cad.blocks.parameters`', §5).
    pub command: Option<&'static str>,
}

use kentos_domain::room_names::{HeightClass, height_class};
pub use kentos_domain::room_names::{RoomKind, has, is, kind_of, words};

/// A passage's least width (docs/adr/8112, 8110) and the middle of its narrowest neck; 0 and none without a ring.
pub(crate) fn neck_of(parts: &[kentos_commands::SpacePart]) -> (f64, Option<V>) {
    match kentos_domain::room_width::least_of(parts) {
        Some(w) => (
            w.width,
            Some(V::new((w.from.x + w.to.x) / 2.0, (w.from.y + w.to.y) / 2.0)),
        ),
        None => (0.0, None),
    }
}
use kentos_domain::{CeilingFrom, RoomHeight};

/// 29/1's narrow side and net area, m and m²; a corridor's 29/3 width and no area.
pub fn limits(kind: RoomKind) -> (f64, Option<f64>) {
    match kind {
        RoomKind::Living => (3.00, Some(12.0)),
        RoomKind::Bedroom => (2.50, Some(9.00)),
        RoomKind::Kitchen => (1.50, Some(3.30)),
        RoomKind::Bath => (1.50, Some(3.00)),
        RoomKind::Toilet => (1.00, Some(1.20)),
        RoomKind::Corridor => (1.20, None),
    }
}

/// A void's or a shaft's kind by its name or use (docs/adr/8034): the domain's reading, which the building facts share.
pub use kentos_domain::room_names::{ShaftKind, shaft_of};

/// A technical room 34/1 does not count a basement by (the domain's reading, which the building facts share).
fn technical(name: Option<&str>, usage: Option<&str>) -> bool {
    kentos_domain::room_names::technical(name, usage)
}

/// Whether a unit's nature is a dwelling's (or not given): the escape routes' rule (docs/adr/8033, 8035).
fn dwelling(nature: Option<&str>) -> bool {
    kentos_domain::escape::dwelling_nature(nature)
}

pub(crate) fn m2(v: f64) -> String {
    format!("{v:.2}")
}

/// Metres, two places: “1.20 m”.
pub(crate) fn metres(v: f64) -> String {
    format!("{} m", m2(v))
}

/// Square metres, two places: “4.50 m²”.
pub(crate) fn square(v: f64) -> String {
    format!("{} m²", m2(v))
}

/// A riser, three places when the third says something: “0.175 m”, “0.17 m”.
fn riser(v: f64) -> String {
    let t = format!("{v:.3}");
    match t.strip_suffix('0') {
        Some(s) => format!("{s} m"),
        None => format!("{t} m"),
    }
}

/// Which way a limit binds a measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bound {
    AtLeast,
    AtMost,
}

impl Bound {
    fn keeps(self, v: f64, limit: f64) -> bool {
        match self {
            Bound::AtLeast => v + 1e-6 >= limit,
            Bound::AtMost => v <= limit + 1e-6,
        }
    }

    /// Whether `a` asks more than `b`.
    fn stricter(self, a: f64, b: f64) -> bool {
        match self {
            Bound::AtLeast => a > b + 1e-9,
            Bound::AtMost => a < b - 1e-9,
        }
    }

    fn sign(self) -> &'static str {
        match self {
            Bound::AtLeast => "<",
            Bound::AtMost => ">",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Bound::AtLeast => "en az",
            Bound::AtMost => "en çok",
        }
    }
}

/// A limit and the article it stands in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit {
    pub value: f64,
    pub article: Article,
}

/// A measure read against the national limit and the local regulation's (docs/adr/8034).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Verdict {
    Kept,
    /// Missed: the limit that binds (the stricter where both are missed, the local where only it is) and the other
    /// layer's where it differs.
    Broken(Limit, Option<Limit>),
    /// Kept by the local regulation, not by the national: PAİY 69/3 applies the local one, the national asks more, and
    /// the administration decides.
    Conflict {
        local: Limit,
        national: Limit,
    },
}

fn judge(v: f64, bound: Bound, national: Limit, local: Option<Limit>) -> Verdict {
    let keeps = |l: &Limit| bound.keeps(v, l.value);
    let Some(local) = local else {
        return if keeps(&national) {
            Verdict::Kept
        } else {
            Verdict::Broken(national, None)
        };
    };
    match (keeps(&national), keeps(&local)) {
        (true, true) => Verdict::Kept,
        (true, false) => Verdict::Broken(local, Some(national)),
        (false, true) => Verdict::Conflict { local, national },
        (false, false) if (local.value - national.value).abs() < 1e-9 => {
            Verdict::Broken(national, None)
        }
        (false, false) if bound.stricter(local.value, national.value) => {
            Verdict::Broken(local, Some(national))
        }
        (false, false) => Verdict::Broken(national, Some(local)),
    }
}

/// A measure's finding as its words say it.
pub(crate) struct Said {
    pub(crate) code: &'static str,
    pub(crate) message: String,
    pub(crate) repair: String,
    pub(crate) rule: String,
    /// The limit that binds; none for a conflict.
    pub(crate) binding: Option<Limit>,
}

/// One measure read (docs/adr/8034): `subject` and the measure, its limit, `qual` after them and the article; the other
/// layer's limit beside it where it differs (“… < 1.30 m — Sivas 31/1-a; PAİY 31/1-a: 1.20 m”); a conflict under
/// `regulation_conflict` with both and who decides.
#[allow(clippy::too_many_arguments)]
pub(crate) fn said(
    code: &'static str,
    subject: &str,
    v: f64,
    bound: Bound,
    national: Limit,
    local: Option<Limit>,
    unit: fn(f64) -> String,
    qual: &str,
    repair: &str,
) -> Option<Said> {
    match judge(v, bound, national, local) {
        Verdict::Kept => None,
        Verdict::Broken(limit, other) => Some(Said {
            code,
            message: format!(
                "{subject} {} {} {}{qual} — {}{}",
                unit(v),
                bound.sign(),
                unit(limit.value),
                limit.article.short(),
                other.map_or_else(String::new, |o| format!(
                    "; {}: {}",
                    o.article.short(),
                    unit(o.value)
                ))
            ),
            repair: repair.to_owned(),
            rule: limit.article.named(),
            binding: Some(limit),
        }),
        Verdict::Conflict { local, national } => Some(Said {
            code: codes::REGULATION_CONFLICT,
            message: format!(
                "{subject} {}{qual}: {} {} {} ister, uyuyor; {} {} {} ister, uymuyor — çelişkide idare karar verir",
                unit(v),
                local.article.short(),
                bound.words(),
                unit(local.value),
                national.article.short(),
                bound.words(),
                unit(national.value)
            ),
            repair: format!(
                "İdareye sorun (PAİY 69/3: plan aksini demiyorsa yerel yönetmelik uygulanır); {} değerine ({}) uymak \
                 çelişkiyi ortadan kaldırır.",
                national.article.short(),
                unit(national.value)
            ),
            rule: format!("{} ↔ {}", local.article.named(), national.article.named()),
            binding: None,
        }),
    }
}

/// One room as the rules read it.
struct Room {
    slot: Slot,
    kind: RoomKind,
    /// Its own name (“Yatak odası 1”), else none: the kind's label says it.
    name: Option<String>,
    unit: Option<String>,
    number: Option<String>,
    area: Option<f64>,
    width: f64,
    at: V,
}

/// A space as the rules read it: its level, its program group, its outline and what it is beyond a room.
struct Place {
    slot: Slot,
    level: Option<String>,
    unit: Option<String>,
    areas: Vec<Area>,
    void: bool,
    outdoor: bool,
    shaft: Option<ShaftKind>,
    technical: bool,
    /// A shaft's net narrow side, net area and label point.
    measure: Option<(f64, Option<f64>, V)>,
}

impl Place {
    fn holds(&self, level: &Option<String>, p: V) -> bool {
        &self.level == level && self.areas.iter().any(|a| inside_area(a, p))
    }
}

/// A room's net outline: its inner faces found again from its seed, else its own.
pub(crate) use kentos_domain::room_width::net_parts;

/// The building's storeys as 31 and 32 read them, counted as 34/1 has since 1.7.2026: the levels at or above ±0.00 and
/// each basement holding a room that is not a technical one.
fn storeys(levels: &[&ArchLevel], places: &[Place]) -> usize {
    let above = levels.iter().filter(|l| l.elevation >= -1e-6).count();
    let basements = levels
        .iter()
        .filter(|l| {
            l.elevation < -1e-6
                && places.iter().any(|p| {
                    p.level.as_deref() == Some(l.id.as_str())
                        && !p.void
                        && !p.outdoor
                        && !p.technical
                })
        })
        .count();
    above + basements
}

/// Where a stair stands (31/1-a): in a common area (or nowhere known), inside a dwelling unit, inside another unit, or
/// outside every room of its level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StairIn {
    Common,
    Unit,
    Other,
    Outside,
}

/// The regulation group's findings (docs/adr/8033, 8034), each made by `finding(code, message, repair, slots, at, rule,
/// fix)`.
pub fn findings(
    doc: &Document,
    finding: impl Fn(&str, String, &str, Vec<Slot>, V, String, Option<Fix>) -> ArchAuditFinding,
) -> Vec<ArchAuditFinding> {
    let program = doc.program();
    let sivas = doc.settings().arch.as_ref().and_then(|a| a.local_rules) == Some(LocalRules::Sivas);
    let local = |value: f64, article: Article| sivas.then_some(Limit { value, article });
    let mut search = SpaceSearch::new(doc);
    let mut rooms: Vec<Room> = Vec::new();
    let mut places: Vec<Place> = Vec::new();
    // Inside heights (28/4–6): each named room read, its words, its class, its floor and ceiling and its label's point.
    let mut inside: Vec<(Slot, String, HeightClass, RoomHeight, V)> = Vec::new();
    let arch_levels: Vec<ArchLevel> = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.clone())
        .unwrap_or_default();
    // A mezzanine (asma kat) by its storey's name: 28/4 does not read it.
    let mezzanine = |level: Option<&str>| {
        level
            .and_then(|id| arch_levels.iter().find(|l| l.id == id))
            .is_some_and(|l| has(&words(Some(&l.name), None), "ASMA"))
    };
    for e in doc.entities() {
        let Entity::Space(s) = e else { continue };
        let x = &s.space;
        let slot = Slot(s.base.id);
        let outdoor = x
            .usage
            .as_deref()
            .and_then(|u| program.brief(u))
            .is_some_and(|b| b.outdoor);
        let (name, usage) = (x.name.as_deref(), x.usage.as_deref());
        let kind = kind_of(name, usage);
        let shaft = shaft_of(name, usage);
        let measure = (shaft.is_some() && x.broken.is_none()).then(|| {
            let parts = net_parts(&mut search, x);
            let (width, pole) = crate::program_check::width_of(&parts);
            let at = pole
                .or_else(|| {
                    kentos_geometry_core::geom::space::label_at(
                        &kentos_domain::arch_values::core_areas(&x.parts),
                    )
                })
                .unwrap_or(V::new(0.0, 0.0));
            (width, search.net_area(x), at)
        });
        places.push(Place {
            slot,
            level: e.own_level().map(str::to_owned),
            unit: x.unit.clone(),
            areas: kentos_domain::arch_values::core_areas(&x.parts),
            void: x.void,
            outdoor,
            shaft,
            technical: technical(name, usage),
            measure,
        });
        if x.void || outdoor || x.broken.is_some() || shaft.is_some() {
            continue;
        }
        // Its inside height (28/4–6, docs/adr/8040 §3): a named room, not on a mezzanine.
        if let Some(class) = height_class(name, usage)
            && !mezzanine(e.own_level())
            && let Some(h) = doc.room_height(x)
        {
            let label = x
                .name
                .clone()
                .or_else(|| x.usage.clone())
                .unwrap_or_default();
            let subject = match x.number.as_deref().filter(|n| !n.trim().is_empty()) {
                Some(n) => format!("{label} ({n})"),
                None => label,
            };
            let at = kentos_geometry_core::geom::space::label_at(
                &kentos_domain::arch_values::core_areas(&x.parts),
            )
            .unwrap_or(V::new(0.0, 0.0));
            inside.push((slot, subject, class, h, at));
        }
        let Some(kind) = kind else {
            continue;
        };
        // A room of a unit that is not a dwelling (a shop, an office) is not 29/1's.
        let unit = x.unit.clone().filter(|u| program.unit(u).is_some());
        if let Some(u) = unit.as_deref().and_then(|u| program.unit(u))
            && (u.kind == UnitKind::Unit || u.kind == UnitKind::Annex)
            && !dwelling(u.nature.as_deref())
        {
            continue;
        }
        let parts = net_parts(&mut search, x);
        let (width, pole) = if kind == RoomKind::Corridor {
            // A hall's or a corridor's width is its narrowest neck (docs/adr/8112): its largest circle is its widest
            // place, an L's corner or the lobby it joins. The finding points at the neck.
            neck_of(&parts)
        } else {
            crate::program_check::width_of(&parts)
        };
        let area = search.net_area(x);
        let at = pole
            .or_else(|| {
                kentos_geometry_core::geom::space::label_at(
                    &kentos_domain::arch_values::core_areas(&x.parts),
                )
            })
            .unwrap_or(V::new(0.0, 0.0));
        rooms.push(Room {
            slot,
            kind,
            name: x.name.clone().filter(|n| !n.trim().is_empty()),
            unit,
            number: x.number.clone().filter(|n| !n.trim().is_empty()),
            area,
            width,
            at,
        });
    }
    let mut out = Vec::new();
    let mut push = |s: Said, slots: Vec<Slot>, at: V, fix: Option<Fix>| {
        out.push(finding(
            s.code, s.message, &s.repair, slots, at, s.rule, fix,
        ));
    };
    // A room by its own name and number, as the drawing writes them; its kind's label without a name.
    let named = |r: &Room| {
        let name = r.name.clone().unwrap_or_else(|| r.kind.label().to_owned());
        match &r.number {
            Some(n) => format!("{name} ({n})"),
            None => name,
        }
    };
    for r in &rooms {
        let (least_width, least_area) = limits(r.kind);
        if r.kind == RoomKind::Corridor {
            if let Some(s) = said(
                codes::PAIY_CORRIDOR_NARROW,
                &format!("{} en dar yeri", named(r)),
                r.width,
                Bound::AtLeast,
                Limit {
                    value: least_width,
                    article: CORRIDOR_ARTICLE,
                },
                None,
                metres,
                "",
                "Holü ya da koridoru en az 1,20 m genişletin.",
            ) {
                push(s, vec![r.slot], r.at, None);
            }
            continue;
        }
        if let (Some(a), Some(least)) = (r.area, least_area)
            && let Some(s) = said(
                codes::PAIY_ROOM_AREA_BELOW,
                &format!("{} net alanı", named(r)),
                a,
                Bound::AtLeast,
                Limit {
                    value: least,
                    article: ROOMS_ARTICLE,
                },
                None,
                square,
                "",
                "Piyesi büyütün ya da kullanımını değiştirin.",
            )
        {
            push(s, vec![r.slot], r.at, None);
        }
        if r.width > 0.0
            && let Some(s) = said(
                codes::PAIY_ROOM_WIDTH_BELOW,
                &format!("{} dar kenarı", named(r)),
                r.width,
                Bound::AtLeast,
                Limit {
                    value: least_width,
                    article: ROOMS_ARTICLE,
                },
                None,
                metres,
                "",
                "Piyesin dar kenarını genişletin.",
            )
        {
            push(s, vec![r.slot], r.at, None);
        }
    }
    // Each dwelling's rooms (29/1, 29/2): a living room, a bedroom, a kitchen, a bathroom and a toilet; in three rooms or
    // fewer a bathroom stands for the toilet.
    for u in program
        .units
        .iter()
        .filter(|u| u.kind == UnitKind::Unit && dwelling(u.nature.as_deref()))
    {
        let mine: Vec<&Room> = rooms
            .iter()
            .filter(|r| {
                r.unit.as_deref() == Some(u.id.as_str())
                    || r.unit
                        .as_deref()
                        .and_then(|g| program.unit(g))
                        .is_some_and(|g| g.annex_of.as_deref() == Some(u.id.as_str()))
            })
            .collect();
        let has_rooms = places
            .iter()
            .any(|p| p.unit.as_deref() == Some(u.id.as_str()));
        if !has_rooms {
            continue;
        }
        let count = |k: RoomKind| mine.iter().filter(|r| r.kind == k).count();
        let rooms_n = count(RoomKind::Living) + count(RoomKind::Bedroom);
        let mut missing: Vec<&str> = Vec::new();
        for k in [
            RoomKind::Living,
            RoomKind::Bedroom,
            RoomKind::Kitchen,
            RoomKind::Bath,
        ] {
            if count(k) == 0 {
                missing.push(k.label());
            }
        }
        if count(RoomKind::Toilet) == 0 && !(rooms_n <= 3 && count(RoomKind::Bath) > 0) {
            missing.push(RoomKind::Toilet.label());
        }
        if !missing.is_empty() {
            let slots: Vec<Slot> = places
                .iter()
                .filter(|p| p.unit.as_deref() == Some(u.id.as_str()))
                .map(|p| p.slot)
                .collect();
            let at = mine.first().map_or(V::new(0.0, 0.0), |r| r.at);
            push(
                Said {
                    code: codes::PAIY_ROOM_MISSING,
                    message: format!(
                        "“{}” bölümünde {} yok — {}",
                        u.number,
                        missing
                            .iter()
                            .map(|m| m.to_lowercase())
                            .collect::<Vec<_>>()
                            .join(", "),
                        ROOMS_ARTICLE.short()
                    ),
                    repair: "Eksik piyesi çizin ya da mahalin adını veya kullanımını düzeltin."
                        .into(),
                    rule: ROOMS_ARTICLE.named(),
                    binding: None,
                },
                slots,
                at,
                None,
            );
        }
    }
    let mut levels: Vec<&ArchLevel> = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.iter().collect())
        .unwrap_or_default();
    levels.sort_by(|a, b| a.elevation.total_cmp(&b.elevation));
    // Storey heights (28/1-c) are the standards package's, by the application date's version (docs/adr/8083).
    // Inside heights (28/4–6, docs/adr/8040 §3): each room by its class, measured from its finished floor.
    for (slot, subject, class, h, at) in &inside {
        let (least, article, repair) = match class {
            HeightClass::Inhabited => (
                2.60,
                INHABITED_HEIGHT_ARTICLE,
                "Kat yüksekliğini artırın ya da asma tavanı yükseltin; hava maniası olan parselde plan 2,40 m'ye izin \
                 verebilir (28/4).",
            ),
            HeightClass::Service => (
                2.20,
                SERVICE_HEIGHT_ARTICLE,
                "Kat yüksekliğini artırın ya da asma tavanı yükseltin.",
            ),
            HeightClass::Technical => (
                2.20,
                TECHNICAL_HEIGHT_ARTICLE,
                "İdarenin tayin ettiği yüksekliği sağlayın; 2,20 m'nin altına inilemez.",
            ),
        };
        let qual = match h.ceiling_from {
            CeilingFrom::Suspended => " (asma tavana kadar)",
            CeilingFrom::Own => "",
            CeilingFrom::Slab => " (üst döşemenin altına kadar)",
            CeilingFrom::Storey => " (kattan kata; üst döşeme çizilmemiş)",
        };
        if let Some(s) = said(
            codes::PAIY_INSIDE_HEIGHT_BELOW,
            &format!("{subject} iç yüksekliği"),
            h.inside(),
            Bound::AtLeast,
            Limit {
                value: least,
                article,
            },
            None,
            metres,
            qual,
            repair,
        ) {
            push(s, vec![*slot], *at, None);
        }
    }
    // The building as 31, 32 and 34 read it.
    let storeys = storeys(&levels, &places);
    // An elevator is a shaft (a space named Asansör) or an Asansör block (docs/adr/8045 §5).
    let cabins = crate::elevator_cabins::cabins(doc);
    let has_elevator =
        !cabins.is_empty() || places.iter().any(|p| p.shaft == Some(ShaftKind::Elevator));
    let units: Vec<&ProgramUnit> = program
        .units
        .iter()
        .filter(|u| u.kind == UnitKind::Unit)
        .collect();
    let dwelling_building = units.is_empty() || units.iter().any(|u| dwelling(u.nature.as_deref()));
    let place_at =
        |level: &Option<String>, p: V| places.iter().find(|x| !x.void && x.holds(level, p));
    // A unit's owner: an annex's unit, else itself.
    let owner = |id: &str| {
        let u = program.unit(id)?;
        match u.kind {
            UnitKind::Annex => u
                .annex_of
                .as_deref()
                .and_then(|o| program.unit(o))
                .or(Some(u)),
            _ => Some(u),
        }
    };
    // Doors: the landing an elevator's door opens to (34/2). Their height and net clear width (39/1) are the standards
    // package's, by the application date's version (docs/adr/8083).
    let mut landing_width: HashMap<Slot, f64> = HashMap::new();
    for e in doc.entities() {
        let Entity::Opening(o) = e else { continue };
        let f = &o.opening;
        let slot = Slot(o.base.id);
        let Some((c, left, right)) = crate::opening_codes::sides(f) else {
            continue;
        };
        let level = crate::opening_types::level_of(doc, f);
        if f.form == OpeningForm::Window {
            // A window above the ground storey whose sill is below 0.90 m (38/1).
            let elevation = level
                .as_deref()
                .and_then(|id| levels.iter().find(|l| l.id == id))
                .map(|l| l.elevation);
            let sill = f.sill.unwrap_or(0.0);
            if elevation.is_some_and(|z| z > 1e-6) && sill + 1e-6 < 0.90 {
                push(
                    Said {
                        code: codes::PAIY_WINDOW_RAILING,
                        message: format!(
                            "Pencerenin denizliği {} < 0.90 m: 1.10 m korkuluk gerekir — {}",
                            metres(sill),
                            RAILING_ARTICLE.short()
                        ),
                        repair: "Denizliği 0,90 m'ye çıkarın ya da pencereye 1,10 m korkuluk çizin; korkuluk çizildiyse \
                                 bulguyu istisna olarak işaretleyin."
                            .into(),
                        rule: RAILING_ARTICLE.named(),
                        binding: None,
                    },
                    vec![slot],
                    c,
                    None,
                );
            }
            continue;
        }
        if f.form != OpeningForm::Door {
            continue;
        }
        let (l, r) = (
            places.iter().find(|p| p.holds(&level, left)),
            places.iter().find(|p| p.holds(&level, right)),
        );
        // The landing before an elevator's door (34/2): 1.20 m before a sliding door, 1.50 m before a hinged one.
        let lift = |p: Option<&Place>| p.is_some_and(|p| p.shaft == Some(ShaftKind::Elevator));
        let before = match (l, r) {
            (Some(a), Some(b)) if lift(Some(a)) && !lift(Some(b)) => Some(b),
            (Some(a), Some(b)) if lift(Some(b)) && !lift(Some(a)) => Some(a),
            _ => None,
        };
        if let Some(b) = before {
            let width = *landing_width
                .entry(b.slot)
                .or_insert_with(|| match doc.get(b.slot) {
                    Some(Entity::Space(s)) => {
                        crate::program_check::width_of(&net_parts(&mut search, &s.space)).0
                    }
                    _ => 0.0,
                });
            let sliding = matches!(
                f.operation,
                OpeningOperation::Slide | OpeningOperation::Pocket
            );
            let (least, how) = if sliding {
                (1.20, " (sürme kapı)")
            } else {
                (1.50, " (dışa açılan kapı)")
            };
            if width > 0.0
                && let Some(s) = said(
                    codes::PAIY_ELEVATOR_LANDING_NARROW,
                    "Asansör kapısının açıldığı sahanlığın net eni",
                    width,
                    Bound::AtLeast,
                    Limit {
                        value: least,
                        article: CABIN_ARTICLE,
                    },
                    None,
                    metres,
                    how,
                    "Asansörün önündeki sahanlığı genişletin ya da sürme kapılı asansör seçin.",
                )
            {
                push(s, vec![b.slot, slot], c, None);
            }
        }
    }
    // Stairs (31; 38/1).
    // The common stairs (31/1-a's), by id, for the sections (57/2-a-6).
    let mut common_stairs: Vec<(Slot, String, V)> = Vec::new();
    for e in doc.entities() {
        let Entity::Stair(st) = e else { continue };
        let x = &st.stair;
        let slot = Slot(st.base.id);
        let shape = kentos_formats::arch_elements::core_stair(x);
        let Shape::Stair { pts, stair } = &shape else {
            continue;
        };
        let walk = arch::Walk::curved(pts, stair.bulge);
        let at = pts.first().copied().unwrap_or(V::new(0.0, 0.0));
        let level = e.own_level().map(str::to_owned);
        let mid = walk.point(walk.length() / 2.0).0;
        let room_on_level = places.iter().any(|p| p.level == level && !p.void);
        let place = match place_at(&level, mid) {
            Some(p) => match p.unit.as_deref().and_then(&owner) {
                Some(u) if u.kind == UnitKind::Unit && dwelling(u.nature.as_deref()) => {
                    StairIn::Unit
                }
                Some(u) if u.kind == UnitKind::Unit => StairIn::Other,
                _ => StairIn::Common,
            },
            None if room_on_level => StairIn::Outside,
            None => StairIn::Common,
        };
        if place == StairIn::Common
            && let Some(u) = doc.uid(slot)
        {
            common_stairs.push((slot, u.to_string(), at));
        }
        // Its flight and landing (31/1-a).
        let limits = match place {
            StairIn::Common if dwelling_building => Some(("Ortak merdivenin", 1.20, 1.30, "")),
            StairIn::Common => Some(("Ortak merdivenin", 1.50, 1.50, " (konut dışı yapı)")),
            StairIn::Unit => Some(("Bağımsız bölüm içindeki merdivenin", 1.00, 1.00, "")),
            StairIn::Other | StairIn::Outside => None,
        };
        if let Some((whose, national, sivas_value, qual)) = limits {
            if let Some(s) = said(
                codes::PAIY_STAIR_WIDTH_NARROW,
                &format!("{whose} kolu"),
                x.width,
                Bound::AtLeast,
                Limit {
                    value: national,
                    article: STAIR_WIDTH_ARTICLE,
                },
                local(sivas_value, SIVAS_STAIR_ARTICLE),
                metres,
                qual,
                "Merdiveni genişletin.",
            ) {
                let fix = s.binding.map(|b| Fix {
                    label: format!("Genişliği {} m yap", m2(b.value)),
                    operation: json!({"kind": "set", "width": b.value}),
                    command: None,
                });
                push(s, vec![slot], at, fix);
            }
            if let Some(&(a, b)) = arch::stair_landings(&walk, stair).first()
                && let Some(s) = said(
                    codes::PAIY_STAIR_LANDING_SHORT,
                    &format!("{whose} ara sahanlığı"),
                    stair.landing(),
                    Bound::AtLeast,
                    Limit {
                        value: national,
                        article: STAIR_WIDTH_ARTICLE,
                    },
                    local(sivas_value, SIVAS_STAIR_ARTICLE),
                    metres,
                    qual,
                    "Ara sahanlığı derinleştirin.",
                )
            {
                let fix = s.binding.map(|b| Fix {
                    label: format!("Sahanlığı {} m yap", m2(b.value)),
                    operation: json!({"kind": "set", "landing": b.value}),
                    command: None,
                });
                push(s, vec![slot], walk.point((a + b) / 2.0).0, fix);
            }
        }
        // Its steps (31/2).
        let (most, how) = if has_elevator {
            (0.18, " (asansörlü bina)")
        } else {
            (0.16, " (asansörsüz bina)")
        };
        if let Some(s) = said(
            codes::PAIY_STAIR_RISER_HIGH,
            "Merdivenin rıhtı",
            x.riser_height,
            Bound::AtMost,
            Limit {
                value: most,
                article: RISER_ARTICLE,
            },
            None,
            riser,
            how,
            "Rıht sayısını artırın; merdiven uzar.",
        ) {
            push(s, vec![slot], at, None);
        }
        let step = 2.0 * x.riser_height + x.tread;
        if !(0.60 - 1e-6..=0.64 + 1e-6).contains(&step) {
            push(
                Said {
                    code: codes::PAIY_STAIR_STEP,
                    message: format!(
                        "Merdivenin 2a+b'si {}; 0.60–0.64 m olmalı — {}",
                        riser(step),
                        STEP_ARTICLE.short()
                    ),
                    repair: "Rıhtı ya da basamağı değiştirin.".into(),
                    rule: STEP_ARTICLE.named(),
                    binding: None,
                },
                vec![slot],
                at,
                None,
            );
        }
        if let Some(s) = said(
            codes::PAIY_STAIR_STEP,
            "Merdivenin basamağı",
            x.tread,
            Bound::AtLeast,
            Limit {
                value: 0.27,
                article: STEP_ARTICLE,
            },
            None,
            riser,
            "",
            "Basamağı derinleştirin; merdiven uzar.",
        ) {
            push(s, vec![slot], at, None);
        }
        if let Some(inner) = arch::stair_measure(pts, stair).inner_tread
            && let Some(s) = said(
                codes::PAIY_STAIR_STEP,
                "Döner merdivenin basamağı dar uçta",
                inner,
                Bound::AtLeast,
                Limit {
                    value: 0.10,
                    article: WINDER_ARTICLE,
                },
                None,
                riser,
                "",
                "Yarıçapı büyütün ya da merdiveni daraltın.",
            )
        {
            push(s, vec![slot], at, None);
        }
        // A balanced stair's (docs/adr/8045 §1; 31/2-c: "Balansmanlı (dengelenmiş) merdivenlerde basamak genişliği en
        // dar kenarda 0.10 metre, basamak ortasında 0.27 metreden az olamaz"): its narrowest tread at its inner side; in
        // their middle, on the walking line, every tread is its tread, read above. The fix: the fewest winders that
        // keep 0.10 m.
        if let Some(inner) = arch::winder_treads(pts, stair)
            .iter()
            .map(|(_, inner, _)| *inner)
            .reduce(f64::min)
            && let Some(s) = said(
                codes::PAIY_STAIR_STEP,
                "Balansmanlı merdivenin basamağı dar uçta",
                inner,
                Bound::AtLeast,
                Limit {
                    value: 0.10,
                    article: WINDER_ARTICLE,
                },
                None,
                riser,
                "",
                "Balansman basamağını artırın: dönüşün iki yanında daha çok basamak dengelensin.",
            )
        {
            let fix = arch::winders_for(pts, stair, 0.10).map(|n| Fix {
                label: format!("Balansmanı {} basamak yap", n as u32),
                operation: json!({"kind": "set", "winders": n as u32}),
                command: None,
            });
            push(s, vec![slot], at, fix);
        }
        // Its railings: a common stair's on both sides (31/1-ç), another's of more than one step at least one (38/1).
        let both = Fix {
            label: "İki yana korkuluk koy".into(),
            operation: json!({"kind": "set", "railings": "both"}),
            command: None,
        };
        let common = place == StairIn::Common;
        let railing = if common && x.railings != Some(Railings::Both) {
            let missing = match x.railings {
                Some(Railings::Left) => "Ortak merdivenin sağ yanında korkuluk yok",
                Some(Railings::Right) => "Ortak merdivenin sol yanında korkuluk yok",
                _ => "Ortak merdivenin iki yanında da korkuluk yok",
            };
            Some((
                missing,
                STAIR_RAILING_ARTICLE,
                "İki yanına korkuluk ve küpeşte koyun.",
            ))
        } else if !common && x.risers > 1 && x.railings.is_none() {
            Some((
                "Merdivende korkuluk yok",
                RAILING_ARTICLE,
                "Merdivene korkuluk koyun.",
            ))
        } else {
            None
        };
        if let Some((missing, article, repair)) = railing {
            push(
                Said {
                    code: codes::PAIY_RAILING_MISSING,
                    message: format!("{missing} — {}", article.short()),
                    repair: repair.into(),
                    rule: article.named(),
                    binding: None,
                },
                vec![slot],
                at,
                Some(both),
            );
        }
    }
    ramp_findings(doc, &mut push);
    well_findings(&mut push, &local, &places, sivas, storeys);
    elevator_findings(doc, &mut push, &places, &cabins, &levels);
    section_findings(doc, &mut push, &common_stairs);
    // Yangın kaçışı (docs/adr/8035): Binaların Yangından Korunması Hakkında Yönetmelik.
    crate::fire_audit::findings(doc, &mut |s, slots, at| push(s, slots, at, None));
    // Otopark ve sığınak (docs/adr/8036).
    crate::provisions_audit::findings(doc, &mut |s, slots, at| push(s, slots, at, None));
    // Doğramaların U değeri (docs/adr/8038): TS 825:2024.
    crate::joinery_audit::findings(doc, &mut |s, slots, at| push(s, slots, at, None));
    // Korkuluklar (docs/adr/8045 §4): PAİY 38; galeri boşlukları, balkonlar ve teraslar.
    crate::railing_audit::findings(doc, &mut |s, slots, at, fix| push(s, slots, at, fix));
    // Otopark yerleri (docs/adr/8045 §6): Otopark Yönetmeliği 4/1-ç, ı, 5/1-h, j.
    crate::parking_audit::findings(doc, &mut |s, slots, at, fix| push(s, slots, at, fix));
    out
}

/// Ramps (30/12, 38/1): their slope and width; a vehicle ramp's is the parking regulation's.
fn ramp_findings(doc: &Document, push: &mut impl FnMut(Said, Vec<Slot>, V, Option<Fix>)) {
    // Ramps (30/12, 38/1); a vehicle ramp's is the parking regulation's.
    for e in doc.entities() {
        let Entity::Ramp(r) = e else { continue };
        if r.ramp.width >= 2.75 - 1e-6 {
            continue;
        }
        let slot = Slot(r.base.id);
        let shape = kentos_formats::arch_elements::core_ramp(&r.ramp);
        let Shape::Ramp { pts, ramp } = &shape else {
            continue;
        };
        let walk = arch::Walk::of(pts);
        let run = arch::ramp_run(&walk, ramp);
        let rise = r.ramp.rise.abs();
        let at = pts.first().copied().unwrap_or(V::new(0.0, 0.0));
        if rise <= 1e-9 {
            continue;
        }
        if run > 1e-9 {
            let slope = rise / run * 100.0;
            let most = if rise <= 0.15 + 1e-9 {
                8.0
            } else if rise <= 0.50 + 1e-9 {
                7.0
            } else if rise <= 1.00 + 1e-9 {
                6.0
            } else {
                5.0
            };
            if slope > most + 1e-9 {
                push(
                    Said {
                        code: codes::PAIY_RAMP_STEEP,
                        message: format!(
                            "Rampanın eğimi %{:.2} > %{most} ({} kot farkı) — {}",
                            slope,
                            metres(rise),
                            RAMP_ARTICLE.short()
                        ),
                        repair: format!(
                            "Rampayı uzatın ya da kot farkını azaltın; eğim en çok %{most} olmalı."
                        ),
                        rule: RAMP_ARTICLE.named(),
                        binding: None,
                    },
                    vec![slot],
                    at,
                    None,
                );
            }
        }
        if r.ramp.railings.is_none() {
            push(
                Said {
                    code: codes::PAIY_RAILING_MISSING,
                    message: format!("Rampada korkuluk yok — {}", RAILING_ARTICLE.short()),
                    repair: "Rampaya korkuluk koyun; 30/13 kesintisiz 0,90 ve 0,70 m yükseklikte iki düzey küpeşte ister."
                        .into(),
                    rule: RAILING_ARTICLE.named(),
                    binding: None,
                },
                vec![slot],
                at,
                Some(Fix {
                    label: "İki yana korkuluk koy".into(),
                    operation: json!({"kind": "set", "railings": "both"}),
                    command: None,
                }),
            );
        }
    }
}

/// Light wells and air shafts (32/2, 32/3), Sivas's by its own rule.
fn well_findings(
    push: &mut impl FnMut(Said, Vec<Slot>, V, Option<Fix>),
    local: &impl Fn(f64, Article) -> Option<Limit>,
    places: &[Place],
    sivas: bool,
    storeys: usize,
) {
    // Light wells and air shafts (32/2, 32/3); Sivas's air shaft 0.30 m and 0.36 m², its light well by the storeys it
    // serves.
    for p in places {
        let (Some(kind), Some((width, area, at))) = (p.shaft, p.measure) else {
            continue;
        };
        match kind {
            ShaftKind::LightWell => {
                let served = places
                    .iter()
                    .filter(|q| {
                        q.shaft == Some(ShaftKind::LightWell)
                            && q.areas.iter().any(|a| inside_area(a, at))
                    })
                    .map(|q| q.level.clone())
                    .collect::<BTreeSet<_>>()
                    .len()
                    .max(1);
                let (n_width, n_area, n_article) = if storeys >= 7 {
                    (2.00, 9.00, TALL_LIGHTWELL_ARTICLE)
                } else {
                    (1.50, 4.50, LIGHTWELL_ARTICLE)
                };
                let (l_width, l_area) = if served >= 7 {
                    (2.00, 9.00)
                } else {
                    (1.50, 4.50)
                };
                let building = storeys.max(1);
                let qual = if sivas {
                    format!(" ({building} katlı bina, ışıklık {served} katta)")
                } else {
                    format!(" ({building} katlı bina)")
                };
                if let Some(s) = said(
                    codes::PAIY_LIGHTWELL_SMALL,
                    "Işıklığın dar kenarı",
                    width,
                    Bound::AtLeast,
                    Limit {
                        value: n_width,
                        article: n_article,
                    },
                    local(l_width, SIVAS_LIGHTWELL_ARTICLE),
                    metres,
                    &qual,
                    "Işıklığı genişletin.",
                ) {
                    push(s, vec![p.slot], at, None);
                }
                if let Some(a) = area
                    && let Some(s) = said(
                        codes::PAIY_LIGHTWELL_SMALL,
                        "Işıklığın net alanı",
                        a,
                        Bound::AtLeast,
                        Limit {
                            value: n_area,
                            article: n_article,
                        },
                        local(l_area, SIVAS_LIGHTWELL_ARTICLE),
                        square,
                        &qual,
                        "Işıklığı büyütün.",
                    )
                {
                    push(s, vec![p.slot], at, None);
                }
            }
            ShaftKind::AirShaft => {
                if let Some(s) = said(
                    codes::PAIY_AIR_SHAFT_SMALL,
                    "Hava bacasının dar kenarı",
                    width,
                    Bound::AtLeast,
                    Limit {
                        value: 0.60,
                        article: AIR_SHAFT_ARTICLE,
                    },
                    local(0.30, SIVAS_AIR_SHAFT_ARTICLE),
                    metres,
                    "",
                    "Hava bacasını genişletin.",
                ) {
                    push(s, vec![p.slot], at, None);
                }
                if let Some(a) = area
                    && let Some(s) = said(
                        codes::PAIY_AIR_SHAFT_SMALL,
                        "Hava bacasının net alanı",
                        a,
                        Bound::AtLeast,
                        Limit {
                            value: 0.36,
                            article: AIR_SHAFT_ARTICLE,
                        },
                        local(0.36, SIVAS_AIR_SHAFT_ARTICLE),
                        square,
                        "",
                        "Hava bacasını büyütün.",
                    )
                {
                    push(s, vec![p.slot], at, None);
                }
            }
            ShaftKind::Elevator => {}
        }
    }
}

/// Each level's elevators (34/2, 34/5): a shaft's and a cabin's net size, a stretcher's elevator.
fn elevator_findings(
    doc: &Document,
    push: &mut impl FnMut(Said, Vec<Slot>, V, Option<Fix>),
    places: &[Place],
    cabins: &[crate::elevator_cabins::Cabin],
    levels: &[&ArchLevel],
) {
    // Each level's elevators (34/2): a shaft by its net size and an Asansör block standing in it by its cabin and door
    // (docs/adr/8045 §5): a cabin of the size in a shaft that cannot hold one is no elevator of the size. A block in no
    // shaft is an elevator of its own. One keeps the cabin's size; of several, half (rounded down) do.
    use crate::elevator_cabins::Cabin;
    enum Lift<'a> {
        /// A shaft and the blocks standing in it.
        Shaft(&'a Place, Vec<&'a Cabin>),
        Cabin(&'a Cabin),
    }
    let mut lifts: BTreeMap<Option<String>, Vec<Lift<'_>>> = BTreeMap::new();
    let mut housed: std::collections::HashSet<Slot> = std::collections::HashSet::new();
    for p in places
        .iter()
        .filter(|p| p.shaft == Some(ShaftKind::Elevator))
    {
        let inside: Vec<&Cabin> = cabins.iter().filter(|c| p.holds(&c.level, c.at)).collect();
        housed.extend(inside.iter().map(|c| c.slot));
        lifts
            .entry(p.level.clone())
            .or_default()
            .push(Lift::Shaft(p, inside));
    }
    for c in cabins.iter().filter(|c| !housed.contains(&c.slot)) {
        lifts
            .entry(c.level.clone())
            .or_default()
            .push(Lift::Cabin(c));
    }
    // A shaft's net size at least `narrow` on its narrow side and `area` m²; a cabin's too, its door `door` wide.
    let shaft_holds = |p: &Place, narrow: f64, area: f64| {
        p.measure
            .is_some_and(|(w, a, _)| w + 1e-6 >= narrow && a.is_none_or(|a| a + 1e-6 >= area))
    };
    let cabin_holds = |c: &Cabin, narrow: f64, area: f64, door: f64| {
        c.narrow() + 1e-6 >= narrow
            && c.area() + 1e-6 >= area
            && c.door.is_none_or(|d| d + 1e-6 >= door)
    };
    let fits = |l: &Lift<'_>| match l {
        Lift::Shaft(p, inside) => {
            shaft_holds(p, 1.20, 1.80) && inside.iter().all(|c| cabin_holds(c, 1.20, 1.80, 0.90))
        }
        Lift::Cabin(c) => cabin_holds(c, 1.20, 1.80, 0.90),
    };
    // A measure said against its least: its subject, its value (none: not known), the least, its unit and what it adds.
    type Row<'a, T> = (&'a str, Option<f64>, f64, fn(f64) -> String, T);
    for list in lifts.values() {
        let asked = if list.len() == 1 { 1 } else { list.len() / 2 };
        if list.iter().filter(|l| fits(l)).count() >= asked {
            continue;
        }
        for l in list.iter().filter(|l| !fits(l)) {
            let (shaft, inside) = match l {
                Lift::Shaft(p, inside) => (Some(*p), inside.as_slice()),
                Lift::Cabin(c) => (None, std::slice::from_ref(c)),
            };
            if let Some(p) = shaft
                && let Some((width, area, at)) = p.measure
            {
                let repair = "Asansör kuyusunu büyütün: kabin en az 1,20 m dar kenarlı ve 1,80 m² olmalı (birden çok \
                              asansörde yarısı).";
                let shaft_units: [Row<'_, &str>; 2] = [
                    (
                        "Asansör kuyusunun net dar kenarı",
                        Some(width),
                        1.20,
                        metres,
                        " (kabinin en az dar kenarı)",
                    ),
                    (
                        "Asansör kuyusunun net alanı",
                        area,
                        1.80,
                        square,
                        " (kabinin en az alanı)",
                    ),
                ];
                for (subject, v, least, unit, qual) in shaft_units {
                    let limit = Limit {
                        value: least,
                        article: CABIN_ARTICLE,
                    };
                    if let Some(v) = v
                        && let Some(s) = said(
                            codes::PAIY_ELEVATOR_SMALL,
                            subject,
                            v,
                            Bound::AtLeast,
                            limit,
                            None,
                            unit,
                            qual,
                            repair,
                        )
                    {
                        push(s, vec![p.slot], at, None);
                    }
                }
            }
            for c in inside.iter().filter(|c| !cabin_holds(c, 1.20, 1.80, 0.90)) {
                let repair = "Kabini büyütün: tek asansörde dar kenarı en az 1,20 m, alanı 1,80 m², kapısı 0,90 m \
                              olmalı (birden çok asansörde yarısı).";
                let size = crate::elevator_cabins::fix(doc, c, 1.20, 1.80, None);
                let door = crate::elevator_cabins::fix(doc, c, 0.0, 0.0, Some(0.90));
                let cabin_units: [Row<'_, &Option<Fix>>; 3] = [
                    (
                        "Asansör kabininin dar kenarı",
                        Some(c.narrow()),
                        1.20,
                        metres,
                        &size,
                    ),
                    (
                        "Asansör kabininin alanı",
                        Some(c.area()),
                        1.80,
                        square,
                        &size,
                    ),
                    (
                        "Asansör kapısının net geçiş genişliği",
                        c.door,
                        0.90,
                        metres,
                        &door,
                    ),
                ];
                for (subject, v, least, unit, fix) in cabin_units {
                    let limit = Limit {
                        value: least,
                        article: CABIN_ARTICLE,
                    };
                    if let Some(v) = v
                        && let Some(s) = said(
                            codes::PAIY_ELEVATOR_SMALL,
                            subject,
                            v,
                            Bound::AtLeast,
                            limit,
                            None,
                            unit,
                            "",
                            repair,
                        )
                    {
                        push(s, vec![c.slot], c.at, fix.clone());
                    }
                }
            }
        }
    }
    // A building of ten storeys or more (34/5), counted from ±0.00 as a plan counts them: one of its elevators a
    // stretcher's — narrow side 1.20 m, 2.52 m², its door 1.10 m (a shaft with no block by its net size). Said on the
    // largest cabin, its fix a stretcher's, else on the largest shaft; a building with no elevator is 34/1's (the
    // standards package's).
    let above = levels.iter().filter(|l| l.elevation >= -1e-6).count();
    let stretcher = |l: &Lift<'_>| match l {
        Lift::Shaft(p, inside) => {
            shaft_holds(p, 1.20, 2.52)
                && (inside.is_empty() || inside.iter().any(|c| cabin_holds(c, 1.20, 2.52, 1.10)))
        }
        Lift::Cabin(c) => cabin_holds(c, 1.20, 2.52, 1.10),
    };
    if above >= 10 && !lifts.values().flatten().any(stretcher) {
        let place = match cabins.iter().max_by(|a, b| a.area().total_cmp(&b.area())) {
            Some(c) => Some((
                c.slot,
                c.at,
                crate::elevator_cabins::fix(doc, c, 1.20, 2.52, Some(1.10)),
            )),
            None => lifts
                .values()
                .flatten()
                .filter_map(|l| match l {
                    Lift::Shaft(p, _) => p.measure.map(|(_, a, at)| (p.slot, at, a.unwrap_or(0.0))),
                    Lift::Cabin(_) => None,
                })
                .max_by(|a, b| a.2.total_cmp(&b.2))
                .map(|(slot, at, _)| (slot, at, None)),
        };
        if let Some((slot, at, fix)) = place {
            push(
                Said {
                    code: codes::PAIY_ELEVATOR_STRETCHER,
                    message: format!(
                        "Sedye asansörü yok ({above} kat): en az bir asansörün kabini 1.20 m dar kenarlı ve 2.52 m², \
                         kapısı 1.10 m olmalı — {}",
                        STRETCHER_ARTICLE.short()
                    ),
                    repair: "Asansörlerden birini sedye asansörü yapın: kabin en az 1,20 × 2,10 m, kapı 1,10 m \
                             (Asansör bloğunda Tip › Sedye 120 × 210)."
                        .into(),
                    rule: STRETCHER_ARTICLE.named(),
                    binding: None,
                },
                vec![slot],
                at,
                fix,
            );
        }
    }
}

/// Kesitler (57/2-a-6): at least two sections, one through the common stair.
fn section_findings(
    doc: &Document,
    push: &mut impl FnMut(Said, Vec<Slot>, V, Option<Fix>),
    common_stairs: &[(Slot, String, V)],
) {
    // Kesitler (57/2-a-6, docs/adr/8042 §7): "bir tanesi ortak merdivenden geçmek üzere en az iki adet kesit", read
    // from the sections Kesit çıkar drew (a mark with no section is not one); a drawing without walls is no project.
    if doc.entities().any(|e| matches!(e, Entity::Wall(_))) {
        let drawn: Vec<(Slot, kentos_commands::ViewMarkFields)> = doc
            .entities_with_uids()
            .filter_map(|(u, e)| match e {
                Entity::ViewMark(v)
                    if v.mark.form == kentos_commands::ViewMarkForm::Section
                        && doc.block(crate::sections::block_id(u)).is_some() =>
                {
                    Some((Slot(e.base().id), (*v.mark).clone()))
                }
                _ => None,
            })
            .collect();
        let at_of = |f: &kentos_commands::ViewMarkFields| {
            f.points
                .first()
                .map_or(V::new(0.0, 0.0), |p| V::new(p.x, p.y))
        };
        let building = doc
            .entities()
            .find_map(|e| match e {
                Entity::Wall(w) => w.wall.pts.first().map(|p| V::new(p.x, p.y)),
                _ => None,
            })
            .unwrap_or(V::new(0.0, 0.0));
        if drawn.len() < 2 {
            push(
                Said {
                    code: codes::PAIY_SECTIONS_MISSING,
                    message: format!(
                        "Mimari projede en az iki kesit gerekir, çizimde {} kesit çıkarılmış — {}",
                        drawn.len(),
                        SECTIONS_ARTICLE.short()
                    ),
                    repair: "Planda kesit işareti çizin ve Mimari › İşaret ▾ › Kesit çıkar ile kesitini çıkarın; biri \
                             ortak merdivenden geçsin."
                        .into(),
                    rule: SECTIONS_ARTICLE.named(),
                    binding: None,
                },
                drawn.iter().map(|(s, _)| *s).collect(),
                drawn.first().map_or(building, |(_, f)| at_of(f)),
                None,
            );
        }
        if !drawn.is_empty() && !common_stairs.is_empty() {
            let model = crate::sections::model(doc);
            let through = drawn.iter().any(|(_, f)| {
                let cut = crate::sections::cut_owners(&model, f);
                common_stairs.iter().any(|(_, u, _)| cut.contains(u))
            });
            if !through {
                push(
                    Said {
                        code: codes::PAIY_SECTION_STAIR_MISSING,
                        message: format!(
                            "Çıkarılmış {} kesitin hiçbiri ortak merdivenden geçmiyor — {}",
                            drawn.len(),
                            SECTIONS_ARTICLE.short()
                        ),
                        repair: "Ortak merdivenin kollarından geçen bir kesit işareti çizip kesitini çıkarın.".into(),
                        rule: SECTIONS_ARTICLE.named(),
                        binding: None,
                    },
                    common_stairs.iter().map(|(s, _, _)| *s).collect(),
                    common_stairs[0].2,
                    None,
                );
            }
        }
        // Görünüşler (57/2-a-6: "yeteri sayıda görünüş"; Mimarlar Odası: "Bütün görünüşler çizilir"; docs/adr/8043 §9):
        // every side the building's outline shows wants a drawn elevation facing there.
        let sides = crate::sections::building_facings(doc);
        let elevations: Vec<(Slot, usize)> = doc
            .entities_with_uids()
            .filter_map(|(u, e)| match e {
                Entity::ViewMark(v)
                    if v.mark.form == kentos_commands::ViewMarkForm::Elevation
                        && doc.block(crate::sections::block_id(u)).is_some() =>
                {
                    Some((
                        Slot(e.base().id),
                        crate::sections::facing_rank(doc, &v.mark),
                    ))
                }
                _ => None,
            })
            .collect();
        let missing: Vec<&str> = sides
            .iter()
            .filter(|(k, _)| !elevations.iter().any(|(_, r)| r == k))
            .map(|(k, _)| crate::sections::FACINGS[*k].word)
            .collect();
        if !missing.is_empty() {
            let which = match missing.as_slice() {
                [one] => format!("{one} cephesinin"),
                [rest @ .., last] => format!("{} ve {last} cephelerinin", rest.join(", ")),
                [] => String::new(),
            };
            push(
                Said {
                    code: codes::PAIY_ELEVATIONS_MISSING,
                    message: format!(
                        "{which} görünüşü çıkarılmamış (binanın {} cephesi, {} görünüşü var) — {}",
                        sides.len(),
                        elevations.len(),
                        SECTIONS_ARTICLE.short()
                    ),
                    repair: "O cepheye bakan bir görünüş işareti çizip Mimari › İşaret ▾ › Görünüş çıkar ile çıkarın; \
                             çizimde hiç görünüş işareti yoksa Görünüş çıkar › Tümü (T) dördünü birden koyup çıkarır. \
                             Mimarlar Odası: bütün görünüşler çizilir."
                        .into(),
                    rule: SECTIONS_ARTICLE.named(),
                    binding: None,
                },
                elevations.iter().map(|(s, _)| *s).collect(),
                building,
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_are_known_by_their_names_wet_rooms_first() {
        assert_eq!(kind_of(Some("Ebeveyn banyosu"), None), Some(RoomKind::Bath));
        assert_eq!(kind_of(Some("WC"), None), Some(RoomKind::Toilet));
        assert_eq!(kind_of(Some("Salon"), None), Some(RoomKind::Living));
        assert_eq!(
            kind_of(Some("Yatak odası 2"), None),
            Some(RoomKind::Bedroom)
        );
        assert_eq!(kind_of(Some("Oda 1"), None), Some(RoomKind::Bedroom));
        assert_eq!(kind_of(Some("Çocuk odası"), None), Some(RoomKind::Bedroom));
        assert_eq!(kind_of(Some("Giriş holü"), None), Some(RoomKind::Corridor));
        assert_eq!(kind_of(Some("MUTFAK"), None), Some(RoomKind::Kitchen));
        assert_eq!(kind_of(Some("Depo"), None), None);
        assert_eq!(
            kind_of(Some("Çalışma odası"), None),
            None,
            "a study is no bedroom"
        );
        assert_eq!(kind_of(None, Some("Duş")), Some(RoomKind::Bath));
    }

    #[test]
    fn shafts_are_known_by_their_names_an_elevator_s_lobby_is_none() {
        assert_eq!(shaft_of(Some("Asansör"), None), Some(ShaftKind::Elevator));
        assert_eq!(
            shaft_of(Some("Asansör kuyusu"), None),
            Some(ShaftKind::Elevator)
        );
        assert_eq!(shaft_of(Some("Asansör holü"), None), None);
        assert_eq!(shaft_of(Some("Asansör önü"), None), None);
        assert_eq!(shaft_of(Some("Işıklık"), None), Some(ShaftKind::LightWell));
        assert_eq!(shaft_of(Some("AYDINLIK"), None), Some(ShaftKind::LightWell));
        assert_eq!(
            shaft_of(Some("Hava bacası"), None),
            Some(ShaftKind::AirShaft)
        );
        assert_eq!(
            shaft_of(None, Some("Havalandırma bacası")),
            Some(ShaftKind::AirShaft)
        );
        assert_eq!(shaft_of(Some("Tesisat şaftı"), None), None);
        assert!(technical(Some("Kazan dairesi"), None));
        assert!(technical(Some("Isı merkezi"), None));
        assert!(technical(Some("Su deposu"), None));
        assert!(
            !technical(Some("Işıklık"), None),
            "a light well is no heat centre"
        );
        assert!(!technical(Some("Sığınak"), None));
    }

    /// The layers (docs/adr/8034): a stricter local value binds with the national beside it; a looser one kept while
    /// the national is missed is a conflict; equal values say the national alone.
    #[test]
    fn a_local_value_binds_when_stricter_and_conflicts_when_looser() {
        let n = |value| Limit {
            value,
            article: STAIR_WIDTH_ARTICLE,
        };
        let l = |value| Limit {
            value,
            article: SIVAS_STAIR_ARTICLE,
        };
        assert_eq!(judge(1.25, Bound::AtLeast, n(1.20), None), Verdict::Kept);
        assert_eq!(
            judge(1.25, Bound::AtLeast, n(1.20), Some(l(1.30))),
            Verdict::Broken(l(1.30), Some(n(1.20)))
        );
        assert_eq!(
            judge(1.10, Bound::AtLeast, n(1.20), Some(l(1.30))),
            Verdict::Broken(l(1.30), Some(n(1.20)))
        );
        assert_eq!(
            judge(0.40, Bound::AtLeast, n(0.60), Some(l(0.30))),
            Verdict::Conflict {
                local: l(0.30),
                national: n(0.60)
            }
        );
        assert_eq!(
            judge(0.20, Bound::AtLeast, n(0.60), Some(l(0.30))),
            Verdict::Broken(n(0.60), Some(l(0.30)))
        );
        assert_eq!(
            judge(0.20, Bound::AtLeast, n(0.36), Some(l(0.36))),
            Verdict::Broken(n(0.36), None)
        );
        assert_eq!(
            judge(3.80, Bound::AtMost, n(4.00), Some(l(3.60))),
            Verdict::Broken(l(3.60), Some(n(4.00)))
        );
        let s = said(
            codes::PAIY_STAIR_WIDTH_NARROW,
            "Ortak merdivenin kolu",
            1.25,
            Bound::AtLeast,
            n(1.20),
            Some(l(1.30)),
            metres,
            "",
            "",
        )
        .expect("said");
        assert_eq!(
            s.message,
            "Ortak merdivenin kolu 1.25 m < 1.30 m — Sivas 31/1-a; PAİY 31/1-a: 1.20 m"
        );
        assert_eq!(s.rule, "Sivas İmar Yön. 31/1-a · RG 10.11.2022/32009");
        assert_eq!(riser(0.175), "0.175 m");
        assert_eq!(riser(0.17), "0.17 m");
    }
}
