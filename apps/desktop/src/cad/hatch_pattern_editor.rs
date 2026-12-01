//! Tarama desenleri › Yeni desen… and Düzenle… (usage review G30-35, docs/adr/9373): a project pattern designed without
//! writing PAT text: its name, description and unit, and its line families row by row (açı, başlangıç x/y, öteleme
//! x/y, kesikler), drawn as they are typed; or a tile pattern (docs/adr/9388): a style library's SVG drawing in rows
//! (its size, spacing and stagger) or its raster image edge to edge. Kaydet writes it through `cad.hatchpatterns.edit`
//! (`add`, the old one replaced; a renamed one added and the old name taken away); Tarama offers it under Proje at once.

use iced::Element;
use iced::widget::{Column, column, container, row, text};
use kentos_commands::{
    HatchPatternDef, HatchPatternUnit, PatternLine, PatternTile, PatternTileKind,
    hatch_patterns_problem,
};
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

/// What a pattern is made of (docs/adr/9388).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Lines,
    Svg,
    Raster,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Kind::Lines => "Çizgi aileleri",
            Kind::Svg => "SVG karo",
            Kind::Raster => "Görüntü karo",
        })
    }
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
    /// Line families, or a tile's drawing (docs/adr/9388).
    pub kind: Kind,
    /// A tile's drawing: the style library's item, by its id.
    pub asset: String,
    /// A tile's width, an SVG's marks' spacing (x, y; empty: as wide as the tile) and every other row shifted half.
    pub size: String,
    pub spacing: [String; 2],
    pub stagger: bool,
    /// Its category, a path by `/` (docs/adr/9389); empty: none.
    pub category: String,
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
    Kind(Kind),
    Asset(String),
    Size(String),
    Spacing(usize, String),
    Stagger(bool),
    Category(String),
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
            kind: Kind::Lines,
            asset: String::new(),
            size: "4".into(),
            spacing: [String::new(), String::new()],
            stagger: false,
            category: String::new(),
        }
    }

    /// The editor of `def`; `original` the project pattern it changes (none: a copy becomes a new one).
    pub fn of(def: &HatchPatternDef, original: Option<String>) -> Self {
        let tile = def.tile.as_ref();
        let spacing = tile.and_then(|t| t.spacing).map_or_else(
            || [String::new(), String::new()],
            |[x, y]| [number_text(x), number_text(y)],
        );
        Self {
            kind: match tile.map(|t| t.kind) {
                None => Kind::Lines,
                Some(PatternTileKind::Svg) => Kind::Svg,
                Some(PatternTileKind::Raster) => Kind::Raster,
            },
            asset: tile.map(|t| t.asset.clone()).unwrap_or_default(),
            size: tile.map_or_else(|| "4".to_owned(), |t| number_text(t.size)),
            spacing,
            stagger: tile.is_some_and(|t| t.stagger),
            category: def.category.clone().unwrap_or_default(),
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
            Edit::Kind(k) => {
                if k != self.kind {
                    // Another kind's drawing is not this one's.
                    self.asset.clear();
                }
                self.kind = k;
                if k == Kind::Lines && self.families.is_empty() {
                    self.families = Self::new().families;
                }
            }
            Edit::Asset(t) => self.asset = t,
            Edit::Size(t) => self.size = t,
            Edit::Spacing(k, t) => self.spacing[k.min(1)] = t,
            Edit::Stagger(on) => self.stagger = on,
            Edit::Category(t) => self.category = t,
        }
    }

    /// The category typed, its parts trimmed; none when empty (docs/adr/9389).
    fn category_value(&self) -> Option<String> {
        let parts: Vec<&str> = self.category.split('/').map(str::trim).collect();
        let joined = parts.join("/");
        (!joined.trim_matches('/').is_empty()).then_some(joined)
    }

    /// The tile the fields give (docs/adr/9388), or what to put right first.
    fn tile(&self) -> Result<PatternTile, String> {
        let number = |t: &str, what: &str| -> Result<f64, String> {
            crate::numbers::field_number_named(t, what)?.ok_or_else(|| format!("{what} boş."))
        };
        if self.asset.trim().is_empty() {
            return Err("Karonun çizimini kitaplıktan seçin.".to_owned());
        }
        let spacing = match (self.spacing[0].trim(), self.spacing[1].trim()) {
            ("", "") => None,
            (x, y) => Some([
                number(x, "Karoların x aralığı")?,
                number(y, "Karoların y aralığı")?,
            ]),
        };
        Ok(PatternTile {
            kind: if self.kind == Kind::Raster {
                PatternTileKind::Raster
            } else {
                PatternTileKind::Svg
            },
            asset: self.asset.trim().to_owned(),
            size: number(&self.size, "Karonun boyu")?,
            spacing: spacing.filter(|_| self.kind == Kind::Svg),
            stagger: self.stagger && self.kind == Kind::Svg,
        })
    }

    /// The pattern the rows give, or what to put right first.
    pub fn read(&self) -> Result<HatchPatternDef, String> {
        if self.kind != Kind::Lines {
            let def = HatchPatternDef {
                name: self.name.trim().to_owned(),
                description: self.description.trim().to_owned(),
                unit: self.unit,
                lines: Vec::new(),
                source: None,
                tile: Some(self.tile()?),
                category: self.category_value(),
            };
            return match hatch_patterns_problem(std::slice::from_ref(&def)) {
                Some(why) => Err(format!("Desen: {why}.")),
                None => Ok(def),
            };
        }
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
            tile: None,
            category: self.category_value(),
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

/// A library drawing a tile may be made of, as the list offers it: its name and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetChoice {
    pub id: String,
    pub label: String,
}

impl std::fmt::Display for AssetChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

/// The editor's body: the name, description, unit and kind, the families' table or the tile's fields, its preview and
/// what to put right. `on` turns an edit into the window's message; `sample` draws a pattern; `assets` are the library
/// drawings the tile's kind may take.
pub fn view<'a>(
    e: &'a Editor,
    on: impl Fn(Edit) -> Message + Copy + 'a,
    sample: impl Fn(&HatchPatternDef) -> Element<'a, Message>,
    assets: Vec<AssetChoice>,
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
        // Its category (docs/adr/9389): Desen's menu groups the project's patterns by it.
        row![
            label::caption("Kategori").width(typography::scaled(90.0)),
            field(
                "Örneğin Arazi/Bitki örtüsü",
                &e.category,
                260.0,
                Box::new(move |t| on(Edit::Category(t)))
            ),
        ]
        .spacing(8)
        .align_y(iced::Center),
        // Line families or a tile (docs/adr/9388).
        row![
            label::caption("Tür").width(typography::scaled(90.0)),
            Element::from(Segmented::new(
                [Kind::Lines, Kind::Svg, Kind::Raster],
                e.kind,
                move |k: Kind| on(Edit::Kind(k)),
            )),
        ]
        .spacing(8)
        .align_y(iced::Center),
    ]
    .spacing(8);
    if e.kind != Kind::Lines {
        return tile_view(e, on, sample, assets, head);
    }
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

/// A tile pattern's fields (docs/adr/9388): its drawing from the library, its size, an SVG's spacing and stagger, and
/// the preview.
fn tile_view<'a>(
    e: &'a Editor,
    on: impl Fn(Edit) -> Message + Copy + 'a,
    sample: impl Fn(&HatchPatternDef) -> Element<'a, Message>,
    assets: Vec<AssetChoice>,
    head: Column<'a, Message>,
) -> Element<'a, Message> {
    let w = |v: f32| typography::scaled(v);
    let chosen = assets.iter().find(|a| a.id == e.asset).cloned();
    let none = assets.is_empty();
    let picker =
        iced::widget::pick_list(assets, chosen, move |a: AssetChoice| on(Edit::Asset(a.id)))
            .placeholder(if none {
                "Kitaplıkta bu türden çizim yok"
            } else {
                "Kitaplıktan bir çizim seçin"
            })
            .text_size(typography::body())
            .style(kentos_ui::style::field::pick_list)
            .menu_style(kentos_ui::style::field::menu)
            .width(w(360.0));
    let input = |placeholder: &'a str,
                 value: &'a str,
                 width: f32,
                 f: Box<dyn Fn(String) -> Message + 'a>| {
        container(kentos_ui::widget::text_field(placeholder, value).on_input(f)).width(w(width))
    };
    let mut fields = Column::new().spacing(8).push(
        row![label::caption("Çizim").width(w(90.0)), picker]
            .spacing(8)
            .align_y(iced::Center),
    );
    fields = fields.push(
        row![
            label::caption("Boyu").width(w(90.0)),
            input("4", &e.size, 100.0, Box::new(move |t| on(Edit::Size(t)))),
            label::caption("desenin biriminde, çizimin eni"),
        ]
        .spacing(8)
        .align_y(iced::Center),
    );
    if e.kind == Kind::Svg {
        fields = fields.push(
            row![
                label::caption("Aralık").width(w(90.0)),
                input(
                    "x",
                    &e.spacing[0],
                    100.0,
                    Box::new(move |t| on(Edit::Spacing(0, t)))
                ),
                input(
                    "y",
                    &e.spacing[1],
                    100.0,
                    Box::new(move |t| on(Edit::Spacing(1, t)))
                ),
                label::caption("boş: boyu kadar"),
            ]
            .spacing(8)
            .align_y(iced::Center),
        );
        fields = fields.push(
            row![
                text("").width(w(90.0)),
                Element::from(
                    kentos_ui::widget::Switch::new(e.stagger, move |v| on(Edit::Stagger(v)))
                        .label("Her ikinci sırayı yarım aralık kaydır"),
                ),
            ]
            .spacing(8)
            .align_y(iced::Center),
        );
    } else {
        fields = fields.push(label::caption(
            "Görüntü kenar kenara dizilir, en-boy oranı korunur; renk görüntünün kendisidir.",
        ));
    }
    let preview: Element<'a, Message> = match e.read() {
        Ok(def) => column![
            label::caption("Önizleme"),
            container(sample(&def))
                .height(typography::scaled(120.0))
                .width(typography::scaled(420.0))
                .style(style::container::field_box),
        ]
        .spacing(4)
        .into(),
        Err(why) => kentos_ui::widget::Banner::error(why).into(),
    };
    column![head, fields, preview, text("")].spacing(12).into()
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
