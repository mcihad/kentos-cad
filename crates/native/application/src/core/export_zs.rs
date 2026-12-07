//! The Zs of an export into WGS 84 (docs/adr/9407 decision 33): the rule of decision 32 between the project's heights
//! and the heights the format writes. GeoJSON's are WGS 84 ellipsoidal heights (RFC 7946 §4) and KML's EGM96 heights
//! (OGC KML 2.2), so the project's pass as they are only where their vertical datum stays; otherwise the export asks
//! (`vertical_datum`): turned by the heights' way (`zMove: geoid`) or dropped (`drop`). GPX's elevation is metres and
//! names no vertical datum: the project's heights are written as they are, a unit other than the metre turned into it.
//! `cad.layers.export` and the desktop's GeoJSON, KML and GPX windows ask it; the writer moves each vertex with its Z
//! the way it says (`kentos_formats::wgs84::Zs`).

use std::sync::Arc;

use kentos_commands::{
    CommandError, CommandWarning, HeightKind, HeightReference, ProjectSettings, ZMove, ZWay,
    ZsMoved,
};
use kentos_formats::wgs84::{WGS84, Zs};
use kentos_geometry_core::crs::Unreached;

use crate::checks::{Stop, fail};
use crate::codes;
use crate::crs_heights::{self, Grids, Heights, NoWay, ObjectZs, Words};

/// What an export's input calls the answer.
pub const ANSWER: &str = "zMove";

/// EGM96 height, KML's vertical system (EPSG's registry).
const EGM96: u32 = 5773;

/// A format written in WGS 84 longitude and latitude.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wgs84Format {
    Geojson,
    Kml,
    Gpx,
}

impl Wgs84Format {
    fn name(self) -> &'static str {
        match self {
            Wgs84Format::Geojson => "GeoJSON",
            Wgs84Format::Kml => "KML",
            Wgs84Format::Gpx => "GPX",
        }
    }

    /// Its heights in a sentence's words: “GeoJSON kotları … olarak yazar”.
    fn heights_words(self) -> &'static str {
        match self {
            Wgs84Format::Geojson => "WGS 84 elipsoit yüksekliği",
            Wgs84Format::Kml => "EGM96 kotu",
            Wgs84Format::Gpx => "metre",
        }
    }

    /// The heights it writes: GeoJSON's WGS 84 ellipsoidal heights, KML's EGM96 heights; none: GPX's elevation, which
    /// names no vertical datum.
    fn heights(self) -> Option<HeightReference> {
        match self {
            Wgs84Format::Geojson => Some(HeightReference {
                kind: HeightKind::Ellipsoidal,
                vertical_srid: None,
                geoid: None,
            }),
            Wgs84Format::Kml => Some(HeightReference {
                kind: HeightKind::Orthometric,
                vertical_srid: Some(EGM96),
                geoid: None,
            }),
            Wgs84Format::Gpx => None,
        }
    }
}

/// What an export into WGS 84 does with the objects' Zs: the rule's answer and the writer's way.
pub struct ExportZs {
    zs: ObjectZs,
    writer: Zs,
}

impl ExportZs {
    /// No Z asked about: each written as it is.
    pub fn kept() -> ExportZs {
        ExportZs {
            zs: ObjectZs::None,
            writer: Zs::Kept,
        }
    }

    /// The rule for `with` objects with Zs (`what`: them in words, “Katmanın 3 nesnesi Z'li”) written by `format` from
    /// the project's system, the answer `answer` that the call names `name`.
    pub(crate) fn rule(
        format: Wgs84Format,
        settings: &ProjectSettings,
        with: u32,
        what: &str,
        answer: Option<ZMove>,
        name: &str,
    ) -> Result<ExportZs, Stop> {
        // A local project is not written into WGS 84 (its writer refuses it): no Z is asked about.
        let Some(from) = kentos_project::systems::own(settings).and_then(|n| n.system) else {
            return Ok(ExportZs::kept());
        };
        let choices = kentos_project::systems::choices(settings);
        let zs = match format.heights() {
            Some(target) => crs_heights::between(
                &from,
                &WGS84,
                &choices,
                settings.heights.as_ref(),
                Some(&target),
                with,
                answer,
                &ExportWords {
                    format,
                    what,
                    answer: name,
                },
            )?,
            None => elevation(settings, with, answer),
        };
        let writer = match &zs {
            ObjectZs::None | ObjectZs::Moved(_, ZWay::Kept) => Zs::Kept,
            ObjectZs::Dropped => Zs::Dropped,
            ObjectZs::Moved(heights, _) => {
                let heights = heights.clone();
                let grids = Grids::of(&heights, None);
                Zs::Moved(Arc::new(move |p, z| {
                    crs_heights::move_point(&from, &WGS84, p, Some(z), &heights, &grids, &choices)
                        .and_then(|(q, h)| h.map(|h| (q, h)).ok_or(Unreached::Outside))
                }))
            }
        };
        Ok(ExportZs { zs, writer })
    }

    /// [`ExportZs::rule`] for `with` objects with Zs, its answer named `zMove`, as a command's error (`vertical_datum`
    /// comes back as `needs_input`): the desktop's GeoJSON, KML and GPX windows.
    pub fn of(
        format: Wgs84Format,
        settings: &ProjectSettings,
        with: u32,
        answer: Option<ZMove>,
    ) -> Result<ExportZs, Box<CommandError>> {
        let what = format!("{with} nesnenin Z'si var");
        Self::rule(format, settings, with, &what, answer, ANSWER)
            .map_err(|stop| Box::new(stop.into_error()))
    }

    /// What the writer does with the Zs.
    pub fn writer(&self) -> Zs {
        self.writer.clone()
    }

    /// Whether the rule was asked: some object is written with a Z (kept, turned or dropped).
    pub fn asked(&self) -> bool {
        !matches!(self.zs, ObjectZs::None)
    }

    /// Whether the Zs are dropped (`zMove: drop`).
    pub fn drops(&self) -> bool {
        matches!(self.zs, ObjectZs::Dropped)
    }

    /// What became of the Zs of `with` objects written with one; none when none had.
    pub fn said(&self, with: u32) -> Option<ZsMoved> {
        self.zs.said(with).filter(|s| s.objects > 0)
    }

    /// The warning of the Zs of `with` objects dropped, the answer named `answer`.
    pub fn warning(&self, with: u32, answer: &str) -> Option<CommandWarning> {
        (with > 0).then(|| self.zs.warning(with, answer)).flatten()
    }
}

/// GPX's elevation (metres, no vertical datum named): the project's heights as they are, a unit other than the metre
/// turned into it; `drop` leaves them out.
fn elevation(settings: &ProjectSettings, with: u32, answer: Option<ZMove>) -> ObjectZs {
    if with == 0 {
        return ObjectZs::None;
    }
    if answer == Some(ZMove::Drop) {
        return ObjectZs::Dropped;
    }
    match settings
        .heights
        .as_ref()
        .and_then(HeightReference::vertical)
    {
        Some(v) if v.unit != "m" => {
            ObjectZs::Moved(Heights::Unit(v.metres, v.unit, "m"), ZWay::Unit)
        }
        _ => ObjectZs::Moved(Heights::Unchanged, ZWay::Kept),
    }
}

/// How an export words the rule: the project's heights against the format's, the answer `answer`.
struct ExportWords<'a> {
    format: Wgs84Format,
    /// The objects written with Zs, in words.
    what: &'a str,
    answer: &'a str,
}

impl Words for ExportWords<'_> {
    fn changes(&self, _with: u32, turn: &str) -> Stop {
        fail(
            codes::VERTICAL_DATUM,
            format!(
                "{}; {} kotları {} olarak yazar ve Z'lerin düşey datumu değişiyor: {turn}. Z'ler sessizce yazılmaz: çevrilsin ({a}: geoid; ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla) ya da bırakılsın ({a}: drop).",
                self.what,
                self.format.name(),
                self.format.heights_words(),
                a = self.answer
            ),
            self.answer,
        )
    }

    // The format's heights are always said: what is not is the project's.
    fn not_said(
        &self,
        _with: u32,
        _project: Option<&HeightReference>,
        _format: Option<&HeightReference>,
        geoid: bool,
    ) -> Stop {
        if geoid {
            return fail(
                codes::HEIGHTS_UNKNOWN,
                format!(
                    "Z'ler çevrilemiyor: projenin kotlarının ne olduğu söylenmedi. Projenin kotlarını Proje ayarları › Kotlar ve epok'ta söyleyin ya da Z'leri bırakın ({}: drop).",
                    self.answer
                ),
                self.answer,
            );
        }
        fail(
            codes::VERTICAL_DATUM,
            format!(
                "{}; projenin datumu WGS 84'e kaydırılıyor ve kotlarının ne olduğu söylenmedi ({} kotları {} olarak yazar). Projenin kotlarını Proje ayarları › Kotlar ve epok'ta söyleyin ya da Z'leri bırakın ({}: drop). Z'ler bir varsayımla yazılmaz.",
                self.what,
                self.format.name(),
                self.format.heights_words(),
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
                    "Z'ler çevrilemiyor ({turn}): projenin ortometrik kotlarının geoit modeli SHA-256'sıyla söylenmedi. Geoit modelini Proje ayarları › Kotlar ve epok'ta seçin ya da Z'leri bırakın ({}: drop).",
                    self.answer
                ),
                self.answer,
            ),
            // The format's vertical datum has no geoid model KentOS holds (KML's EGM96).
            NoWay::NoGeoid { from: false } | NoWay::TwoDatums => fail(
                codes::VERTICAL_UNSUPPORTED,
                format!(
                    "Z'ler çevrilemiyor ({turn}): {} kotları {} olarak yazar ve KentOS'ta bu düşey datuma çeviren bir geoit modeli yok; kotlar yaklaşık bir yolla çevrilmez. Z'leri bırakın ({}: drop) ya da kotları WGS 84 elipsoit yüksekliği olarak yazan GeoJSON'a aktarın.",
                    self.format.name(),
                    self.format.heights_words(),
                    self.answer
                ),
                self.answer,
            ),
        }
    }

    // The project's grid is not an input: the answer is what the call changes.
    fn grid_path(&self, _source: bool) -> String {
        self.answer.to_owned()
    }

    fn title(&self, h: &HeightReference, source: bool) -> String {
        match (source, h.kind) {
            (true, HeightKind::Ellipsoidal) => "projenin datumunda elipsoit yüksekliği".into(),
            (false, HeightKind::Ellipsoidal) => "WGS 84 elipsoit yüksekliği".into(),
            _ => h.title(),
        }
    }
}
