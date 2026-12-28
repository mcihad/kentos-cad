//! The settings a user types by their standard names (docs/adr/9508 §6): `LTSCALE` shows the value it has and takes a
//! new one, `LTSCALE 2` takes it at once, `SETVAR` lists them all. Each stands for a setting of the program, a tool's
//! remembered value or the drawing's line type scale; nothing is kept here.

use iced::Task;
use kentos_commands::{AnnotationKind, LineTypesEdit, LineTypesOperation};
use kentos_interaction::Level;
use kentos_interaction::ask_value::AskValue;
use serde_json::Value;

use crate::app::{App, Message};

/// What a name stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// A switch of the settings: 0 off, another number on.
    Switch(&'static str),
    /// A number of the settings.
    Number(&'static str),
    /// The running object snaps' bits.
    Snaps,
    /// Whether picks without a command add: 1 and 2 they do, 0 and 3 the last one takes the others' place.
    PickAdd,
    /// How a region is drawn: 0 a window by two clicks, 1 a lasso by dragging, 2 both, 3 a window by dragging.
    PickDrag,
    /// The drawing's line type scale.
    LineTypeScale,
    FilletRadius,
    ChamferFirst,
    ChamferSecond,
    OffsetDistance,
    TextHeight,
    PolygonSides,
    /// 1 when the mirrored texts are mirrored, 0 when they stay readable.
    MirrorTexts,
}

/// The names, what each stands for and its words; the last is another name's short form.
const VARIABLES: &[(&str, Stands, &str)] = &[
    ("LTSCALE", Stands::LineTypeScale, "Çizgi tipi ölçeği"),
    ("OSMODE", Stands::Snaps, "Açık nesne kenetleri"),
    ("ORTHOMODE", Stands::Switch("drafting.ortho"), "Orto"),
    ("GRIDMODE", Stands::Switch("drafting.grid"), "Izgara"),
    (
        "SNAPMODE",
        Stands::Switch("snap.grid"),
        "Karelaja kenetleme",
    ),
    (
        "POLARANG",
        Stands::Number("drafting.polarIncrement"),
        "Kutupsal izleme açısı",
    ),
    (
        "PICKSTYLE",
        Stands::Switch("drafting.groupSelection"),
        "Grup seçimi",
    ),
    (
        "PICKFIRST",
        Stands::Switch("drafting.pickFirst"),
        "Önce seçim, sonra komut",
    ),
    (
        "PICKADD",
        Stands::PickAdd,
        "Seçime ekle: 0 yeni seçilen öncekinin yerini alır, 1 eklenir",
    ),
    (
        "PICKDRAG",
        Stands::PickDrag,
        "Bölge seçimi: 0 iki tıkla pencere, 1 kement, 2 ikisi, 3 sürükleyerek pencere",
    ),
    (
        "PICKBOX",
        Stands::Number("drafting.pickAperture"),
        "Seçim kutusu (piksel)",
    ),
    (
        "APERTURE",
        Stands::Number("drafting.snapAperture"),
        "Kenet kutusu (piksel)",
    ),
    (
        "DYNMODE",
        Stands::Switch("drafting.cursorInput"),
        "İmleç yanında giriş",
    ),
    (
        "LWDISPLAY",
        Stands::Switch("graphics.lineWeights"),
        "Çizgi kalınlığını göster",
    ),
    (
        "FILLMODE",
        Stands::Switch("graphics.fills"),
        "Dolgular ve taramalar",
    ),
    ("FILLETRAD", Stands::FilletRadius, "Yuvarlatma yarıçapı"),
    ("CHAMFERA", Stands::ChamferFirst, "Pahın ilk uzaklığı"),
    ("CHAMFERB", Stands::ChamferSecond, "Pahın ikinci uzaklığı"),
    ("OFFSETDIST", Stands::OffsetDistance, "Öteleme uzaklığı"),
    ("TEXTSIZE", Stands::TextHeight, "Yazı yüksekliği"),
    ("POLYSIDES", Stands::PolygonSides, "Çokgenin kenar sayısı"),
    ("MIRRTEXT", Stands::MirrorTexts, "Yazıları da aynala"),
];

/// The object snaps of `OSMODE`, by their bits.
const SNAPS: [(u32, &str); 13] = [
    (1, "snap.endpoint"),
    (2, "snap.midpoint"),
    (4, "snap.center"),
    (8, "snap.node"),
    (16, "snap.quadrant"),
    (32, "snap.intersection"),
    (64, "snap.insertion"),
    (128, "snap.perpendicular"),
    (256, "snap.tangent"),
    (512, "snap.nearest"),
    (1024, "snap.centroid"),
    (4096, "snap.extension"),
    (8192, "snap.parallel"),
];
const PICK_ADD_KEY: &str = "drafting.pickAdd";
/// `PICKDRAG`'s setting and its values, in its numbers' order.
const PICK_DRAG_KEY: &str = "drafting.pickDrag";
const PICK_DRAG: [&str; 4] = ["clicks", "lasso", "both", "window"];
/// `OSMODE`'s bit that keeps the snaps but turns them off (F3).
const SNAPS_OFF: u32 = 16384;

fn find(name: &str) -> Option<(&'static str, Stands, &'static str)> {
    let name = name.to_ascii_uppercase();
    let name = if name == "LTS" { "LTSCALE" } else { &name };
    VARIABLES.iter().find(|v| v.0 == name).copied()
}

/// The setting a typed line names and the value it gives; with no name, `SETVAR` alone.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Typed<'a> {
    List,
    Unknown(&'a str),
    One(&'static str, Option<&'a str>),
}

pub(crate) fn read(text: &str) -> Option<Typed<'_>> {
    let mut words = text.split_whitespace();
    let mut name = words.next()?;
    let asked = ["SET", "SETVAR"]
        .iter()
        .any(|s| name.eq_ignore_ascii_case(s));
    if asked {
        match words.next() {
            None | Some("?") => return Some(Typed::List),
            Some(next) => name = next,
        }
    }
    let value = words.next();
    if words.next().is_some() {
        return None;
    }
    match find(name) {
        Some(v) => Some(Typed::One(v.0, value)),
        None => asked.then_some(Typed::Unknown(name)),
    }
}

impl App {
    /// A typed line that names a setting; none for any other line.
    pub(crate) fn run_variable(&mut self, text: &str) -> Option<Task<Message>> {
        let typed = read(text)?;
        self.remember(text);
        let (name, value) = match typed {
            Typed::List => {
                let lines: Vec<String> = VARIABLES
                    .iter()
                    .map(|(name, stands, words)| {
                        format!("{name} = {} ({words})", self.variable_text(*stands))
                    })
                    .collect();
                for line in lines {
                    self.output(line);
                }
                return Some(Task::none());
            }
            Typed::Unknown(name) => {
                self.error(format!(
                    "“{name}” adında bir değişken yok. SETVAR yazınca hepsi listelenir."
                ));
                return Some(Task::none());
            }
            Typed::One(name, value) => (name, value),
        };
        let (name, stands, words) = find(name)?;
        if self.document.is_none() {
            self.output("Açık çizim yok. Önce bir çizim açın (Ctrl+O).");
            return Some(Task::none());
        }
        self.field = None;
        let current = self.variable_text(stands);
        self.session
            .run(Box::new(AskValue::new(name, words, current)));
        self.with_tool(|s, cx| s.activate(cx));
        if let Some(value) = value {
            let _ = self.with_tool(|s, cx| s.input(value, cx));
        }
        Some(Task::none())
    }

    /// The value a name has now, as it would be typed.
    fn variable_text(&self, stands: Stands) -> String {
        let length = |metres: f64| self.format().length(metres);
        let switch = |on: bool| if on { "1" } else { "0" }.to_owned();
        match stands {
            Stands::Switch(key) => switch(self.settings.bool(key)),
            Stands::Number(key) => self.settings.number(key).to_string(),
            Stands::PickAdd => switch(self.settings.bool(PICK_ADD_KEY)),
            Stands::PickDrag => PICK_DRAG
                .iter()
                .position(|v| *v == self.settings.text(PICK_DRAG_KEY))
                .unwrap_or(PICK_DRAG.len() - 1)
                .to_string(),
            Stands::Snaps => {
                let bits: u32 = SNAPS
                    .iter()
                    .filter(|(_, key)| self.settings.bool(key))
                    .map(|(bit, _)| bit)
                    .sum();
                let off = if self.settings.bool("drafting.snap") {
                    0
                } else {
                    SNAPS_OFF
                };
                (bits + off).to_string()
            }
            Stands::LineTypeScale => self
                .document
                .as_ref()
                .and_then(|d| d.settings().line_type_scale)
                .unwrap_or(1.0)
                .to_string(),
            Stands::FilletRadius => length(self.memory.fillet_radius.unwrap_or(0.0)),
            Stands::ChamferFirst => length(self.memory.chamfer.map_or(0.0, |c| c.0)),
            Stands::ChamferSecond => length(self.memory.chamfer.map_or(0.0, |c| c.1)),
            Stands::OffsetDistance => length(self.memory.offset_distance),
            Stands::TextHeight => length(self.text_height()),
            Stands::PolygonSides => self.memory.polygon_sides.to_string(),
            Stands::MirrorTexts => switch(self.memory.mirror_text_mirrored),
        }
    }

    /// Yazı's height on the ground, metres.
    fn text_height(&self) -> f64 {
        let scale = self
            .document
            .as_ref()
            .map_or(1000.0, |d| d.settings().plot_scale);
        let mm = self
            .memory
            .heights
            .get(AnnotationKind::Text)
            .or_else(|| {
                self.document
                    .as_ref()
                    .map(|d| d.settings().annotation_mm(AnnotationKind::Text))
            })
            .unwrap_or(2.5);
        mm * scale / 1000.0
    }

    /// The value typed for a name.
    pub(crate) fn set_variable(&mut self, name: &str, number: f64, metres: f64) {
        let Some((name, stands, words)) = find(name) else {
            return;
        };
        if let Err(why) = self.write_variable(stands, number, metres) {
            self.warn(format!("{name}: {why}"));
            return;
        }
        let now = self.variable_text(stands);
        self.say(Level::Success, format!("{name} = {now} ({words})."));
    }

    fn write_variable(&mut self, stands: Stands, number: f64, metres: f64) -> Result<(), String> {
        let not_negative = |v: f64| {
            (v >= 0.0)
                .then_some(v)
                .ok_or_else(|| "değer eksi olamaz.".to_owned())
        };
        let positive = |v: f64| {
            (v > 0.0)
                .then_some(v)
                .ok_or_else(|| "değer sıfırdan büyük olmalı.".to_owned())
        };
        match stands {
            Stands::Switch(key) => self.choose_values(&[(key, Value::Bool(number != 0.0))])?,
            Stands::Number(key) => self.choose_values(&[(key, Value::from(number))])?,
            Stands::PickAdd => {
                let add = [1.0, 2.0].contains(&number);
                if !add && ![0.0, 3.0].contains(&number) {
                    return Err("0, 1, 2 ya da 3 olmalı.".into());
                }
                self.choose_values(&[(PICK_ADD_KEY, Value::Bool(add))])?;
            }
            Stands::PickDrag => {
                let Some(way) = PICK_DRAG
                    .iter()
                    .enumerate()
                    .find(|(i, _)| *i as f64 == number)
                    .map(|(_, way)| *way)
                else {
                    return Err("0, 1, 2 ya da 3 olmalı.".into());
                };
                self.choose_values(&[(PICK_DRAG_KEY, Value::from(way))])?;
            }
            Stands::Snaps => {
                if number.fract() != 0.0 || !(0.0..=32767.0).contains(&number) {
                    return Err("0 ile 32767 arasında tam sayı olmalı.".into());
                }
                let bits = number as u32;
                let mut values: Vec<(&str, Value)> = SNAPS
                    .iter()
                    .map(|(bit, key)| (*key, Value::Bool(bits & bit != 0)))
                    .collect();
                values.push(("drafting.snap", Value::Bool(bits & SNAPS_OFF == 0)));
                self.choose_values(&values)?;
            }
            Stands::LineTypeScale => {
                let input = LineTypesEdit {
                    operation: LineTypesOperation::Scale,
                    lin: None,
                    source: None,
                    names: None,
                    replace: false,
                    line_type: None,
                    name: None,
                    scale: Some(positive(number)?),
                    expected_revision: None,
                };
                if self.edit_line_types(input).is_none() {
                    return Err("çizgi tipi ölçeği değişmedi.".into());
                }
            }
            Stands::FilletRadius => self.memory.fillet_radius = Some(not_negative(metres)?),
            Stands::ChamferFirst => {
                let b = self.memory.chamfer.map_or(metres, |c| c.1);
                self.memory.chamfer = Some((not_negative(metres)?, b));
            }
            Stands::ChamferSecond => {
                let a = self.memory.chamfer.map_or(metres, |c| c.0);
                self.memory.chamfer = Some((a, not_negative(metres)?));
            }
            Stands::OffsetDistance => self.memory.offset_distance = positive(metres)?,
            Stands::TextHeight => {
                let scale = self
                    .document
                    .as_ref()
                    .map_or(1000.0, |d| d.settings().plot_scale);
                let mm = positive(metres)? * 1000.0 / scale;
                self.memory.heights.set(AnnotationKind::Text, Some(mm));
            }
            Stands::PolygonSides => {
                if number.fract() != 0.0 || !(3.0..=1024.0).contains(&number) {
                    return Err("3 ile 1024 arasında tam sayı olmalı.".into());
                }
                self.memory.polygon_sides = number as u32;
            }
            Stands::MirrorTexts => self.memory.mirror_text_mirrored = number != 0.0,
        }
        Ok(())
    }

    fn choose_values(&mut self, values: &[(&str, Value)]) -> Result<(), String> {
        let refused = self.settings.choose(values);
        self.apply_settings();
        if refused.is_empty() {
            Ok(())
        } else {
            Err("değer bu ayarın sınırları dışında.".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files_testing::app_with_drawing;

    #[test]
    fn a_line_names_a_setting_with_or_without_its_value() {
        assert_eq!(read("ltscale"), Some(Typed::One("LTSCALE", None)));
        assert_eq!(read("LTS 2.5"), Some(Typed::One("LTSCALE", Some("2.5"))));
        assert_eq!(
            read("setvar osmode 35"),
            Some(Typed::One("OSMODE", Some("35")))
        );
        assert_eq!(read("SETVAR"), Some(Typed::List));
        assert_eq!(read("SET ?"), Some(Typed::List));
        assert_eq!(read("SETVAR YOK"), Some(Typed::Unknown("YOK")));
        assert_eq!(read("LINE"), None);
        assert_eq!(read("LTSCALE 1 2"), None);
    }

    #[test]
    fn a_typed_name_shows_its_value_and_takes_a_new_one() {
        let mut app = app_with_drawing();
        let _ = app.run_typed("LTSCALE");
        assert!(app.session.is_running());
        assert!(
            app.prompt().text().contains("<1>"),
            "{}",
            app.prompt().text()
        );
        let _ = app.submit_line("2.5");
        assert!(!app.session.is_running());
        let scale = |app: &App| {
            app.document
                .as_ref()
                .and_then(|d| d.settings().line_type_scale)
        };
        assert_eq!(scale(&app), Some(2.5));
        let _ = app.run_typed("FILLETRAD 0.5");
        assert_eq!(app.memory.fillet_radius, Some(0.5));
        let _ = app.run_typed("OSMODE 3");
        assert!(app.settings.bool("snap.endpoint") && app.settings.bool("snap.midpoint"));
        assert!(!app.settings.bool("snap.center") && app.settings.bool("drafting.snap"));
        let _ = app.run_typed("OSMODE 20");
        assert!(app.settings.bool("snap.center") && app.settings.bool("snap.quadrant"));
        assert!(!app.settings.bool("snap.endpoint"));
        let _ = app.run_typed("OSMODE 16387");
        assert!(!app.settings.bool("drafting.snap"));
        for (typed, way) in ["clicks", "lasso", "both", "window"].iter().enumerate() {
            let _ = app.run_typed(&format!("PICKDRAG {typed}"));
            assert_eq!(app.settings.text("drafting.pickDrag"), *way);
        }
        let _ = app.run_typed("PICKDRAG 4");
        assert_eq!(app.settings.text("drafting.pickDrag"), "window");
        for (typed, add) in [(2, true), (3, false), (1, true), (0, false)] {
            let _ = app.run_typed(&format!("PICKADD {typed}"));
            assert_eq!(
                app.settings.bool("drafting.pickAdd"),
                add,
                "PICKADD {typed}"
            );
        }
        let _ = app.run_typed("PICKADD 7");
        assert!(!app.settings.bool("drafting.pickAdd"));
        // A refused value leaves the setting.
        let _ = app.run_typed("POLYSIDES 2");
        assert_ne!(app.memory.polygon_sides, 2);
        // Enter alone keeps it.
        let _ = app.run_typed("ORTHOMODE");
        let before = app.settings.bool("drafting.ortho");
        let _ = app.submit_line("");
        assert!(!app.session.is_running());
        assert_eq!(app.settings.bool("drafting.ortho"), before);
    }
}
