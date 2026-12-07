//! The heights' way of a transformation (docs/adr/0519 §2, docs/adr/0631 §1): how heights go between two sides'
//! height references, and a point moved with its height that way. Heights go only where KentOS has an engine for
//! them: ellipsoidal heights ride the datum shift, orthometric heights of one vertical system stay (or change unit),
//! an orthometric height goes through its side's geoid model, two epochs through a velocity grid. The grids are this
//! device's (`crs_models`), named by their SHA-256. `cad.crs.transform` asks it for the points it is given; each
//! command words its own refusals.

use std::sync::Arc;

use kentos_commands::{
    CommandError, HeightKind, HeightReference, ProjectSettings, ZMove, ZWay, ZsMoved,
};
use kentos_geometry_core::crs::geoid::{self, NodeGrid, Ride, Vertical};
use kentos_geometry_core::crs::operation as op;
use kentos_geometry_core::crs::{self as core, Choice, System, Unreached};
use kentos_geometry_core::vec2::Vec2;

use crate::checks::{Stop, fail};
use crate::codes;
use crate::crs_models::{self, Missing, ModelKind};

/// How heights go between two sides.
#[derive(Clone)]
pub enum Heights {
    None,
    Unchanged,
    Same,
    /// Times this.
    Unit(f64, &'static str, &'static str),
    Ellipsoidal,
    /// Through the ellipsoid, each orthometric side by its geoid (its name and SHA-256) and in its unit's metres.
    Geoid {
        from: Option<(String, String)>,
        to: Option<(String, String)>,
        from_metres: f64,
        to_metres: f64,
    },
}

/// Why two said heights have no way between them.
pub(crate) enum NoWay {
    /// An orthometric side names no geoid model with its SHA-256 (`from`: the source's).
    NoGeoid { from: bool },
    /// Two vertical datums without both sides' geoid models.
    TwoDatums,
}

/// A side's geoid model: its name and SHA-256.
fn geoid_of(h: &HeightReference, from: bool) -> Result<(String, String), NoWay> {
    h.geoid
        .as_ref()
        .and_then(|g| g.sha256.clone().map(|id| (g.name.clone(), id)))
        .ok_or(NoWay::NoGeoid { from })
}

/// How heights go between two sides whose heights are both said (neither `unknown`).
pub(crate) fn known(a: &HeightReference, b: &HeightReference) -> Result<Heights, NoWay> {
    match (a.kind, b.kind) {
        (HeightKind::Ellipsoidal, HeightKind::Ellipsoidal) => Ok(Heights::Ellipsoidal),
        (HeightKind::Orthometric, HeightKind::Orthometric) => {
            if a.vertical_srid == b.vertical_srid {
                return Ok(Heights::Same);
            }
            match (a.vertical(), b.vertical()) {
                (Some(va), Some(vb)) if va.datum == vb.datum => {
                    Ok(Heights::Unit(va.metres / vb.metres, va.unit, vb.unit))
                }
                _ => match (&a.geoid, &b.geoid) {
                    (Some(ga), Some(gb)) if ga.sha256.is_some() && gb.sha256.is_some() => {
                        Ok(Heights::Geoid {
                            from: Some(geoid_of(a, true)?),
                            to: Some(geoid_of(b, false)?),
                            from_metres: a.metres(),
                            to_metres: b.metres(),
                        })
                    }
                    _ => Err(NoWay::TwoDatums),
                },
            }
        }
        (HeightKind::Ellipsoidal, _) => Ok(Heights::Geoid {
            from: None,
            to: Some(geoid_of(b, false)?),
            from_metres: 1.0,
            to_metres: b.metres(),
        }),
        _ => Ok(Heights::Geoid {
            from: Some(geoid_of(a, true)?),
            to: None,
            from_metres: a.metres(),
            to_metres: 1.0,
        }),
    }
}

/// A grid a call names, read into the core; the refusal of one this device does not have.
pub(crate) fn grid_at_hand(id: &str, name: &str, kind: ModelKind, path: &str) -> Result<(), Stop> {
    crs_models::load(id, kind, None).map_err(|why| {
        let (code, what) = match kind {
            ModelKind::Geoid => (codes::GEOID_MISSING, "geoit modelinin"),
            ModelKind::Velocity => (codes::VELOCITY_MISSING, "hız modelinin"),
        };
        let reason = match why {
            Missing::NotHere => "bu cihazın ızgara kitaplığında yok".to_owned(),
            Missing::Changed => "kitaplıktaki dosya değişmiş (SHA-256'sı tutmuyor)".to_owned(),
            Missing::Unread(r) => format!("okunamadı: {r}"),
        };
        fail(
            code,
            format!(
                "“{name}” {what} ızgarası ({}…) {reason}. Izgarayı Proje ayarları › Izgaralar'a ekleyin; daha düşük doğruluklu bir yola geçilmez.",
                &id[..id.len().min(12)]
            ),
            path,
        )
    })
}

/// The grids a way reads, as the core holds them: each orthometric side's geoid, and the velocity grid with the
/// years it carries a point.
#[derive(Clone)]
pub struct Grids {
    from: Option<Arc<NodeGrid>>,
    to: Option<Arc<NodeGrid>>,
    velocity: Option<(Arc<NodeGrid>, f64)>,
}

impl Grids {
    /// The grids of `heights`, and of the velocity grid `velocity` (its SHA-256 and years).
    pub fn of(heights: &Heights, velocity: Option<(&str, f64)>) -> Grids {
        let side = |g: &Option<(String, String)>| g.as_ref().and_then(|(_, id)| geoid::get(id));
        let (from, to) = match heights {
            Heights::Geoid { from, to, .. } => (side(from), side(to)),
            _ => (None, None),
        };
        Grids {
            from,
            to,
            velocity: velocity.and_then(|(id, years)| geoid::get(id).map(|g| (g, years))),
        }
    }
}

/// `at` of `from` (its height `z`, when it has one) in `to`, the height the way `heights` says.
pub fn move_point(
    from: &System,
    to: &System,
    at: Vec2,
    z: Option<f64>,
    heights: &Heights,
    grids: &Grids,
    choices: &[Choice],
) -> Result<(Vec2, Option<f64>), Unreached> {
    let full = matches!(heights, Heights::Geoid { .. }) || grids.velocity.is_some();
    match (heights, z) {
        _ if full => {
            let (k_from, k_to) = match heights {
                Heights::Geoid {
                    from_metres,
                    to_metres,
                    ..
                } => (*from_metres, *to_metres),
                Heights::Unit(k, _, _) => (*k, 1.0),
                _ => (1.0, 1.0),
            };
            fn vertical(g: &Option<Arc<NodeGrid>>) -> Vertical<'_> {
                match g {
                    Some(g) => Vertical::Geoid(g),
                    None => Vertical::Ellipsoidal,
                }
            }
            let ride = match heights {
                Heights::Geoid { .. } | Heights::Ellipsoidal => Ride::Through {
                    from: vertical(&grids.from),
                    to: vertical(&grids.to),
                },
                _ => Ride::Aside,
            };
            geoid::transform_point(
                from,
                to,
                at,
                z.map(|z| z * k_from),
                ride,
                grids.velocity.as_ref().map(|(g, y)| (g.as_ref(), *y)),
                choices,
            )
            .map(|(v, z)| (v, z.map(|z| z / k_to)))
        }
        (Heights::Ellipsoidal, Some(z)) => {
            op::transform_height_in(from, to, at, z, choices).map(|(v, h)| (v, Some(h)))
        }
        (how, z) => core::transform_in(from, to, at, choices).map(|t| {
            let z = match how {
                Heights::Unit(k, _, _) => z.map(|z| z * k),
                _ => z,
            };
            (t.point, z)
        }),
    }
}

/// What a move of objects into the project's system does to their Zs (docs/adr/9407 decision 32).
pub enum ObjectZs {
    /// No object moved has a Z.
    None,
    /// Each Z the way of `heights`, which `ZWay` names: the vertical datum stays (`Unchanged`, `Same`), one datum in
    /// another unit (`Unit`), or turned by the answer `geoid` (`Ellipsoidal`, `Geoid`).
    Moved(Heights, ZWay),
    /// The answer `drop`: the objects are written without their Zs.
    Dropped,
}

impl ObjectZs {
    /// What the answer says: how many objects with Zs (`with`) went which way; none when none had one.
    pub fn said(&self, with: u32) -> Option<ZsMoved> {
        let how = match self {
            ObjectZs::None => return None,
            ObjectZs::Moved(_, how) => *how,
            ObjectZs::Dropped => ZWay::Dropped,
        };
        Some(ZsMoved { how, objects: with })
    }

    /// The warning of Zs dropped, as a command says it: `answer` the input that dropped them (`z`, `zMove`).
    pub fn warning(&self, with: u32, answer: &str) -> Option<kentos_commands::CommandWarning> {
        matches!(self, ObjectZs::Dropped).then(|| kentos_commands::CommandWarning {
            code: codes::Z_DROPPED.into(),
            message: format!(
                "{with} nesnenin Z'leri bırakılır ({answer}: drop); nesneler Z'siz yazılır."
            ),
            path: Some(answer.to_owned()),
        })
    }
}

/// What a command calls the rule's inputs, for its words: the objects' heights (`fromHeights`) and the answer (`z`).
pub struct Asking<'a> {
    pub heights: &'a str,
    pub answer: &'a str,
}

/// How a command words what the rule decides (docs/adr/9407 decisions 32 and 33): a move into the project's system
/// names the objects' heights (an input) and the project's; an export names the project's and the format's.
pub(crate) trait Words {
    /// The question when both sides' heights are said and the Zs' vertical datum changes (`turn`: “a → b”).
    fn changes(&self, with: u32, turn: &str) -> Stop;
    /// The question, or with `geoid` its refusal, when a side's heights are not said and the datum shifts.
    fn not_said(
        &self,
        with: u32,
        source: Option<&HeightReference>,
        target: Option<&HeightReference>,
        geoid: bool,
    ) -> Stop;
    /// The refusal of `geoid` when the two sides' said heights have no way between them.
    fn no_way(&self, why: NoWay, turn: &str) -> Stop;
    /// The input a refusal of a geoid grid not on this device names: the source side's (`source`) or the target's.
    fn grid_path(&self, source: bool) -> String;
    /// A side's heights in the turn's words.
    fn title(&self, h: &HeightReference, _source: bool) -> String {
        h.title()
    }
}

/// The rule of decision 32 for `with` objects with Zs moved from `from` into the project's `to`: the objects' heights
/// `objects` (none or `unknown`: not known), the project's its settings'. A Z passes as it is when its vertical datum
/// stays: one vertical system, one datum in another unit (turned exactly), or a datum that does not shift (only the
/// projection changes; an ellipsoidal height keeps its ellipsoid). Otherwise the move asks (`vertical_datum`): turned
/// by the heights' way (`geoid`, both sides' heights said, the geoid grids on this device) or dropped (`drop`).
/// The refusal is a command's error: `vertical_datum` comes back as `needs_input`.
pub fn object_zs(
    from: &System,
    to: &System,
    settings: &ProjectSettings,
    objects: Option<&HeightReference>,
    with: u32,
    answer: Option<ZMove>,
    names: &Asking<'_>,
) -> Result<ObjectZs, Box<CommandError>> {
    rule(from, to, settings, objects, with, answer, names)
        .map_err(|stop| Box::new(stop.into_error()))
}

pub(crate) fn rule(
    from: &System,
    to: &System,
    settings: &ProjectSettings,
    objects: Option<&HeightReference>,
    with: u32,
    answer: Option<ZMove>,
    names: &Asking<'_>,
) -> Result<ObjectZs, Stop> {
    // An input that does not hold is refused whether or not an object has a Z.
    if let Some((at, why)) = objects.and_then(|h| h.problem()) {
        return Err(fail(
            codes::INVALID_HEIGHTS,
            format!("Nesnelerin kotları: {why}."),
            &format!("{}.{at}", names.heights),
        ));
    }
    let choices = kentos_project::systems::choices(settings);
    between(
        from,
        to,
        &choices,
        objects,
        settings.heights.as_ref(),
        with,
        answer,
        names,
    )
}

/// The rule of decision 32 between the heights of the side the objects come from (`source`) and of the side they go
/// to (`target`), each none or `unknown` when not said, for `with` objects with Zs moved from `from` into `to`
/// (`choices`: the project's datum choices). The command words its outcomes (`words`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn between(
    from: &System,
    to: &System,
    choices: &[Choice],
    source: Option<&HeightReference>,
    target: Option<&HeightReference>,
    with: u32,
    answer: Option<ZMove>,
    words: &dyn Words,
) -> Result<ObjectZs, Stop> {
    if with == 0 {
        return Ok(ObjectZs::None);
    }
    if answer == Some(ZMove::Drop) {
        return Ok(ObjectZs::Dropped);
    }
    fn said(h: Option<&HeightReference>) -> Option<&HeightReference> {
        h.filter(|h| h.kind != HeightKind::Unknown)
    }
    let (source, target) = (said(source), said(target));
    // A way the core does not have refuses each object with its reason; the Zs are not asked about.
    let Ok(shifts) = op::shifts_datum(from, to, choices) else {
        return Ok(ObjectZs::Moved(Heights::Unchanged, ZWay::Kept));
    };
    let (Some(a), Some(b)) = (source, target) else {
        if !shifts {
            return Ok(ObjectZs::Moved(Heights::Unchanged, ZWay::Kept));
        }
        return Err(words.not_said(with, source, target, answer == Some(ZMove::Geoid)));
    };
    let way = match known(a, b) {
        Ok(Heights::Same) => return Ok(ObjectZs::Moved(Heights::Same, ZWay::Kept)),
        Ok(unit @ Heights::Unit(..)) => return Ok(ObjectZs::Moved(unit, ZWay::Unit)),
        Ok(Heights::Ellipsoidal) if !shifts => {
            return Ok(ObjectZs::Moved(Heights::Unchanged, ZWay::Kept));
        }
        way => way,
    };
    let turn = format!("{} → {}", words.title(a, true), words.title(b, false));
    if answer != Some(ZMove::Geoid) {
        return Err(words.changes(with, &turn));
    }
    let way = way.map_err(|why| words.no_way(why, &turn))?;
    if let Heights::Geoid { from: f, to: t, .. } = &way {
        if let Some((name, id)) = f {
            grid_at_hand(id, name, ModelKind::Geoid, &words.grid_path(true))?;
        }
        if let Some((name, id)) = t {
            grid_at_hand(id, name, ModelKind::Geoid, &words.grid_path(false))?;
        }
    }
    Ok(ObjectZs::Moved(way, ZWay::Geoid))
}

/// A move into the project's system: the objects' heights are the input's (`heights`), the answer `answer`.
impl Words for Asking<'_> {
    fn changes(&self, with: u32, turn: &str) -> Stop {
        fail(
            codes::VERTICAL_DATUM,
            format!(
                "{with} nesnenin Z'si var ve Z'lerin düşey datumu değişiyor: {turn}. Z'ler sessizce taşınmaz: çevrilsin ({answer}: geoid; ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla) ya da bırakılsın ({answer}: drop).",
                answer = self.answer
            ),
            self.answer,
        )
    }

    fn not_said(
        &self,
        with: u32,
        objects: Option<&HeightReference>,
        project: Option<&HeightReference>,
        geoid: bool,
    ) -> Stop {
        let what = match (objects, project) {
            (None, Some(b)) => format!(
                "nesnelerin Z'lerinin ne olduğu söylenmedi (projenin kotları: {}). Z'lerin ne olduğunu söyleyin ({}; projeninkiyle aynıysa olduğu gibi geçer, değilse çevrilir)",
                b.title(),
                self.heights
            ),
            (Some(_), None) => {
                "projenin kotlarının ne olduğu söylenmedi. Projenin kotlarını Proje ayarları › Kotlar ve epok'ta söyleyin"
                    .to_owned()
            }
            _ => format!(
                "ne nesnelerin Z'lerinin ne de projenin kotlarının ne olduğu söylenmedi. Projenin kotlarını Proje ayarları › Kotlar ve epok'ta, nesnelerinkini {} ile söyleyin",
                self.heights
            ),
        };
        if geoid {
            return fail(
                codes::HEIGHTS_UNKNOWN,
                format!(
                    "Z'ler çevrilemiyor: {what} ya da Z'leri bırakın ({}: drop).",
                    self.answer
                ),
                if objects.is_none() {
                    self.heights
                } else {
                    self.answer
                },
            );
        }
        fail(
            codes::VERTICAL_DATUM,
            format!(
                "{with} nesnenin Z'si var ve datum değişiyor; {what} ya da Z'leri bırakın ({}: drop). Z'ler bir varsayımla taşınmaz.",
                self.answer
            ),
            self.answer,
        )
    }

    fn no_way(&self, why: NoWay, turn: &str) -> Stop {
        match why {
            NoWay::NoGeoid { from: true } => fail(
                codes::GEOID_REQUIRED,
                format!(
                    "Z'ler çevrilemiyor ({turn}): nesnelerin ortometrik kotlarının geoit modeli SHA-256'sıyla söylenmedi. Geoit ızgarasını Proje ayarları › Izgaralar'a ekleyip adını ve özetini verin ya da Z'leri bırakın ({}: drop).",
                    self.answer
                ),
                &format!("{}.geoid", self.heights),
            ),
            NoWay::NoGeoid { from: false } => fail(
                codes::GEOID_REQUIRED,
                format!(
                    "Z'ler çevrilemiyor ({turn}): projenin ortometrik kotlarının geoit modeli söylenmedi. Geoit modelini Proje ayarları › Kotlar ve epok'ta seçin ya da Z'leri bırakın ({}: drop).",
                    self.answer
                ),
                self.answer,
            ),
            NoWay::TwoDatums => fail(
                codes::VERTICAL_UNSUPPORTED,
                format!(
                    "Z'ler iki ayrı düşey datum arasında çevrilmeli ({turn}): bunun için iki yanın da geoit modeli SHA-256'sıyla gerekir. Kotlar yaklaşık bir yolla çevrilmez; geoit modellerini söyleyin ya da Z'leri bırakın ({}: drop).",
                    self.answer
                ),
                &format!("{}.geoid", self.heights),
            ),
        }
    }

    fn grid_path(&self, source: bool) -> String {
        if source {
            format!("{}.geoid", self.heights)
        } else {
            self.answer.to_owned()
        }
    }
}
