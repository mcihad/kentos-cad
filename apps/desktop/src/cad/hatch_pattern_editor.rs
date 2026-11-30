//! Tarama desenleri › Yeni desen… and Düzenle… (usage review G30-35, docs/adr/9373): a project pattern designed without
//! writing PAT text: its name, description and unit, and its line families row by row (açı, başlangıç x/y, öteleme
//! x/y, kesikler), drawn as they are typed. Kaydet writes it through `cad.hatchpatterns.edit` (`add`, the old one
//! replaced; a renamed one added and the old name taken away); Tarama offers it under Proje at once.

use iced::Element;
use iced::widget::{Column, column, container, row, text};
use kentos_commands::{HatchPatternDef, HatchPatternUnit, PatternLine, hatch_patterns_problem};
use kentos_ui::theme::typography;
use kentos_ui::widget::Segmented;
use kentos_ui::{label, style};

use crate::app::Message;
use crate::exchange::words;

/// A family's row as typed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Family {
    pub angle: String,
    pub origin: [String; 2],
    pub offset: [String; 2],
    /// Dashes and gaps, in the pattern's unit: a dash positive, a gap negative, a dot 0; empty a solid line.
    pub dashes: String,
}

/// The editor while it is open.
#[derive(Debug, Clone, PartialEq)]
pub struct Editor {
    /// The project pattern edited, by its name; none for a new one (or a library pattern's copy).
    pub original: Option<String>,
    pub name: String,
    pub description: String,
    pub unit: HatchPatternUnit,
    pub families: Vec<Family>,
}

/// An edit of the editor.
#[derive(Debug, Clone)]
pub enum Edit {
    Name(String),
    Description(String),
    Unit(HatchPatternUnit),
    Angle(usize, String),
    Origin(usize, usize, String),
    Offset(usize, usize, String),
    Dashes(usize, String),
    Add,
    Remove(usize),
}

fn number_text(v: f64) -> String {
    kentos_commands::table_formula::shortest(v)
}

impl Editor {
    /// A new pattern: one family of 45° lines 3 mm apart, as Çizgili starts.
    pub fn new() -> Self {
        Self {
            original: None,
            name: String::new(),
            description: String::new(),
            unit: HatchPatternUnit::Mm,
            families: vec![Family {
                angle: "45".into(),
                origin: ["0".into(), "0".into()],
                offset: ["0".into(), "3".into()],
                dashes: String::new(),
            }],
        }
    }

    /// The editor of `def`; `original` the project pattern it changes (none: a copy becomes a new one).
    pub fn of(def: &HatchPatternDef, original: Option<String>) -> Self {
        Self {
            original,
            name: def.name.clone(),
            description: def.description.clone(),
            unit: def.unit,
            families: def
                .lines
                .iter()
                .map(|l| Family {
                    angle: number_text(l.angle),
                    origin: [number_text(l.origin[0]), number_text(l.origin[1])],
                    offset: [number_text(l.offset[0]), number_text(l.offset[1])],
                    dashes: l
                        .dashes
                        .iter()
                        .map(|d| number_text(*d))
                        .collect::<Vec<_>>()
                        .join(" "),
                })
                .collect(),
        }
    }

    pub fn edit(&mut self, edit: Edit) {
        match edit {
            Edit::Name(t) => self.name = t,
            Edit::Description(t) => self.description = t,
            Edit::Unit(u) => self.unit = u,
            Edit::Angle(i, t) => {
                if let Some(r) = self.families.get_mut(i) {
                    r.angle = t;
                }
            }
            Edit::Origin(i, k, t) => {
                if let Some(r) = self.families.get_mut(i) {
                    r.origin[k.min(1)] = t;
                }
            }
            Edit::Offset(i, k, t) => {
                if let Some(r) = self.families.get_mut(i) {
                    r.offset[k.min(1)] = t;
                }
            }
            Edit::Dashes(i, t) => {
                if let Some(r) = self.families.get_mut(i) {
                    r.dashes = t;
                }
            }
            Edit::Add => {
                let last = self.families.last().cloned().unwrap_or_default();
                self.families.push(last);
            }
            Edit::Remove(i) => {
                if self.families.len() > 1 && i < self.families.len() {
                    self.families.remove(i);
                }
            }
        }
    }

    /// The pattern the rows give, or what to put right first.
    pub fn read(&self) -> Result<HatchPatternDef, String> {
        let mut lines = Vec::with_capacity(self.families.len());
        for (i, f) in self.families.iter().enumerate() {
            let n = i + 1;
            let num = |t: &str, what: &str| -> Result<f64, String> {
                crate::numbers::field_number_named(t, &format!("{n}. ailenin {what}"))?
                    .ok_or_else(|| format!("{n}. ailenin {what} boş."))
            };
            let dashes = f
                .dashes
                .split(|c: char| c.is_whitespace() || c == ';')
                .filter(|t| !t.is_empty())
                .map(|t| {
                    crate::numbers::field_number_named(t, &format!("{n}. ailenin kesiği"))
                        .and_then(|v| v.ok_or_else(|| format!("{n}. ailenin kesiği boş.")))
                })
                .collect::<Result<Vec<_>, _>>()?;
            lines.push(PatternLine {
                angle: num(&f.angle, "açısı")?,
                origin: [
                    num(&f.origin[0], "başlangıcı (x)")?,
                    num(&f.origin[1], "başlangıcı (y)")?,
                ],
                offset: [
                    num(&f.offset[0], "ötelemesi (x)")?,
                    num(&f.offset[1], "çizgiler arası (y)")?,
                ],
                dashes,
            });
        }
        let def = HatchPatternDef {
            name: self.name.trim().to_owned(),
            description: self.description.trim().to_owned(),
            unit: self.unit,
            lines,
            source: None,
        };
        match hatch_patterns_problem(std::slice::from_ref(&def)) {
            Some(why) => Err(format!("Desen: {why}.")),
            None => Ok(def),
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

/// The unit a family's numbers are in, as the editor offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit(pub HatchPatternUnit);

impl std::fmt::Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.0 {
            HatchPatternUnit::Mm => "mm (kâğıtta)",
            HatchPatternUnit::Inch => "inç (kâğıtta)",
            HatchPatternUnit::Drawing => "çizim birimi",
        })
    }
}

/// The editor's body: the name, description and unit, the families' table, its preview and what to put right. `on`
/// turns an edit into the window's message; `sample` draws a pattern.
pub fn view<'a>(
    e: &'a Editor,
    on: impl Fn(Edit) -> Message + Copy + 'a,
    sample: impl Fn(&HatchPatternDef) -> Element<'a, Message>,
) -> Element<'a, Message> {
    let field = |placeholder: &'a str,
                 value: &'a str,
                 width: f32,
                 f: Box<dyn Fn(String) -> Message + 'a>| {
        container(kentos_ui::widget::text_field(placeholder, value).on_input(f))
            .width(typography::scaled(width))
    };
    let head = column![
        row![
            label::caption("Ad").width(typography::scaled(90.0)),
            field(
                "Örneğin MEZARLIK",
                &e.name,
                220.0,
                Box::new(move |t| on(Edit::Name(t)))
            ),
        ]
        .spacing(8)
        .align_y(iced::Center),
        row![
            label::caption("Açıklama").width(typography::scaled(90.0)),
            field(
                "Ne için çizildiği",
                &e.description,
                360.0,
                Box::new(move |t| on(Edit::Description(t)))
            ),
        ]
        .spacing(8)
        .align_y(iced::Center),
        row![
            label::caption("Birim").width(typography::scaled(90.0)),
            Element::from(Segmented::new(
                [
                    Unit(HatchPatternUnit::Mm),
                    Unit(HatchPatternUnit::Inch),
                    Unit(HatchPatternUnit::Drawing)
                ],
                Unit(e.unit),
                move |u: Unit| on(Edit::Unit(u.0)),
            )),
        ]
        .spacing(8)
        .align_y(iced::Center),
    ]
    .spacing(8);
    let w = |v: f32| typography::scaled(v);
    let mut table = Column::new().spacing(6).push(
        row![
            label::caption("Açı (°)").width(w(70.0)),
            label::caption("Başlangıç x").width(w(80.0)),
            label::caption("y").width(w(70.0)),
            label::caption("Öteleme x").width(w(80.0)),
            label::caption("Çizgiler arası y").width(w(100.0)),
            label::caption("Kesikler (çizgi + , boşluk −, nokta 0)").width(w(240.0)),
        ]
        .spacing(6),
    );
    for (i, f) in e.families.iter().enumerate() {
        table = table.push(
            row![
                field(
                    "45",
                    &f.angle,
                    70.0,
                    Box::new(move |t| on(Edit::Angle(i, t)))
                ),
                field(
                    "0",
                    &f.origin[0],
                    80.0,
                    Box::new(move |t| on(Edit::Origin(i, 0, t)))
                ),
                field(
                    "0",
                    &f.origin[1],
                    70.0,
                    Box::new(move |t| on(Edit::Origin(i, 1, t)))
                ),
                field(
                    "0",
                    &f.offset[0],
                    80.0,
                    Box::new(move |t| on(Edit::Offset(i, 0, t)))
                ),
                field(
                    "3",
                    &f.offset[1],
                    100.0,
                    Box::new(move |t| on(Edit::Offset(i, 1, t)))
                ),
                field(
                    "boş: sürekli çizgi",
                    &f.dashes,
                    240.0,
                    Box::new(move |t| on(Edit::Dashes(i, t)))
                ),
                words::secondary(
                    "Kaldır",
                    (e.families.len() > 1).then(|| on(Edit::Remove(i)))
                ),
            ]
            .spacing(6)
            .align_y(iced::Center),
        );
    }
    table = table.push(words::secondary("Aile ekle", Some(on(Edit::Add))));
    let preview: Element<'a, Message> = match e.read() {
        Ok(def) => column![
            label::caption("Önizleme"),
            // A box of a few hundred pixels: the core draws a pattern's pieces up to a number (dots most of all).
            container(sample(&def))
                .height(typography::scaled(96.0))
                .width(typography::scaled(420.0))
                .style(style::container::field_box),
        ]
        .spacing(4)
        .into(),
        Err(why) => kentos_ui::widget::Banner::error(why).into(),
    };
    column![head, table, preview, text("")].spacing(12).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_families_read_as_a_pattern_or_say_what_is_wrong() {
        let mut e = Editor::new();
        e.edit(Edit::Name("BATAKLIK".into()));
        e.edit(Edit::Add);
        e.edit(Edit::Angle(1, "0".into()));
        e.edit(Edit::Dashes(1, "2 -1 0 -1".into()));
        let def = e.read().expect("a pattern");
        assert_eq!(def.name, "BATAKLIK");
        assert_eq!(def.lines.len(), 2);
        assert_eq!(def.lines[1].dashes, vec![2.0, -1.0, 0.0, -1.0]);
        e.edit(Edit::Offset(0, 1, "0".into()));
        assert!(e.read().unwrap_err().contains("çizgiler arası (dy) 0"));
        e.edit(Edit::Offset(0, 1, "x".into()));
        assert!(
            e.read()
                .unwrap_err()
                .contains("1. ailenin çizgiler arası (y)")
        );
        let back = Editor::of(&def, Some("BATAKLIK".into()));
        assert_eq!(back.families[1].dashes, "2 -1 0 -1");
        assert_eq!(back.original.as_deref(), Some("BATAKLIK"));
    }
}
