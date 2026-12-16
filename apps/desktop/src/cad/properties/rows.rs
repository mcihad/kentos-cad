//! What Öznitelikler shows, as data: the
//! summary over the grid, the header's meta, and the sections and rows for
//! no selection, one object and several, each row with its editor. The view
//! draws them (`properties::view`); the edits come back as `Event`s.

use std::borrow::Cow;

use kentos_commands::{DimensionStyle, Entity, GradientShape, HatchPatternType, TableSource};
use kentos_domain::{LayerTree, Slot};
use kentos_interaction::elevation::{self, Summary as Elevations};
use kentos_interaction::{
    Format, Vec2, angle_deg, arc_sweep, bearing_grad, dimension_layout, dist, fixed, full_ellipse,
    measures,
};
use kentos_interaction::{leader, text};
use kentos_ui::icon::Icon;

use super::{ArchField, Event, Field, Spot};

mod arch;
pub(crate) mod attachments;
mod building_sections;
pub(crate) mod casework;
pub(crate) mod cloud;
mod dimension;
mod dimension_set;
mod element_types;
mod elevations;
mod materials;
mod modules;
mod opening_types;
pub(crate) mod params;
pub(crate) mod raster;

// A kind's own rows, out of `entity_sections` (docs/adr/8054 §7).
mod opening;
mod roof_layers;
mod slab;
mod space;
mod wall;

use crate::app::Message;
use crate::document::Document;
use crate::selecting::kind_title;
pub(super) use dimension::is_y_axis;

/// The colours the panel offers.
use crate::ribbon_panels::{DRAW_COLORS, weight_text as weight_label};

/// The panel's content.
#[derive(Clone)]
pub struct Panel {
    pub summary: Summary,
    /// The header's meta: `#12`, `3 nesne`.
    pub meta: Option<String>,
    /// Why what is selected, or some of it, is not changed now, over the sections: its layer is locked, its data layer
    /// is not being edited.
    pub notice: Option<Cow<'static, str>>,
    pub sections: Vec<Section>,
    /// All selected types; a property-only filter never changes scene selection.
    pub types: Vec<(&'static str, usize)>,
    pub total: usize,
}

/// Over the grid: the object's kind and label and its layer, or the selection's size and kinds.
#[derive(Clone)]
pub enum Summary {
    /// Nothing selected: “Seçili nesne yok” and how to select.
    Empty,
    One {
        kind: &'static str,
        label: Option<String>,
        /// The layer's colour value and path.
        layer: Option<(String, String)>,
    },
    Many {
        count: usize,
        kinds: String,
    },
}

/// A section of the grid; its id keeps it closed while the app runs.
#[derive(Clone)]
pub struct Section {
    pub id: Cow<'static, str>,
    /// Its heading; a count in some (“Yazılar (3)”).
    pub title: Cow<'static, str>,
    pub rows: Vec<Row>,
}

/// A row: its name, its value as shown, and how it is edited, if it is.
#[derive(Clone)]
pub struct Row {
    pub label: Cow<'static, str>,
    pub value: String,
    /// Figures: tabular.
    pub numeric: bool,
    pub unit: Option<Cow<'static, str>>,
    pub editor: Option<Editor>,
    /// A note under the row above it, quiet: no name, no cell (the Z row's “(eksik
    /// kot)”, docs/adr/0142, docs/adr/9407 decision 36).
    pub note: bool,
    /// The note warns (a value its layer's field refuses, docs/adr/0199 §5):
    /// in the warning colour.
    pub warn: bool,
    /// A picture before the cell: an attachment's photo or its kind's icon,
    /// which opens it (docs/adr/0225 §2).
    pub thumb: Option<Thumb>,
    /// Where an element's value comes from (docs/adr/8106 §5): “Tipten”, its type's; “Örnekten”, its own (an
    /// exception). Written after its cell, quiet; its own in the accent colour.
    pub source: Option<&'static str>,
    /// The stored figure an edit starts from when `value` shows it rounded (a point's elevation, UR2-015).
    pub full: Option<String>,
    /// Changed here, but not now: its layer is locked, or its style or its level sets it (`source` says which). It
    /// keeps its place among what changes (docs/adr/9254).
    pub held: bool,
}

/// An attachment's picture in its row.
#[derive(Clone)]
pub struct Thumb {
    /// The photo's key in the store (`attachments::photo_key`); none: the icon.
    pub key: Option<String>,
    pub icon: &'static str,
    /// Where it is, under the pointer.
    pub title: String,
    pub open: Message,
}

/// How a row is edited.
#[derive(Clone)]
pub enum Editor {
    SurveyNavigation {
        previous: Option<Slot>,
        next: Option<Slot>,
    },
    /// A text cell: the committed text goes to the field.
    Text(Field),
    /// A number cell: its field reads the number typed.
    Number(Field),
    /// A drop-down: what it shows (a colour value for the swatch, or an
    /// icon's name before it) and its choices.
    Select {
        text: String,
        swatch: Option<String>,
        icon: Option<&'static str>,
        items: Vec<Choice>,
    },
}

/// The displayed point can be changed while the scene keeps its entire selection.
pub(super) fn survey_identity_section(
    doc: &Document,
    selected: &[Slot],
    active: Option<Slot>,
) -> Option<Section> {
    let index = active
        .and_then(|slot| selected.iter().position(|s| *s == slot))
        .unwrap_or(0);
    let slot = *selected.get(index)?;
    let Entity::Point(point) = doc.model.get(slot)? else {
        return None;
    };
    let editable = !doc.model.layers().is_locked(&point.base.layer_id);
    let mut rows = Vec::new();
    if selected.len() > 1 {
        rows.push(
            Row::text(
                "Seçili nokta",
                format!("{} / {}", index + 1, selected.len()),
            )
            .editor(Some(Editor::SurveyNavigation {
                previous: index.checked_sub(1).map(|i| selected[i]),
                next: selected.get(index + 1).copied(),
            })),
        );
    }
    use crate::points::edit::{EditColumn, cell_text};
    let unit = doc.settings().unit();
    let value = |column| cell_text(point, column, unit.per_metre(), true);
    for (column, label) in [
        (EditColumn::Name, "Nokta adı"),
        (EditColumn::Code, "Nokta kodu"),
    ] {
        rows.push(Row {
            held: !editable,
            ..Row::text(label, value(column))
                .editor(editable.then_some(Editor::Text(Field::SurveyPoint(slot, column))))
        });
    }
    let kot = if point.parts.as_ref().is_some_and(|parts| !parts.is_empty()) {
        "İlk noktanın kotu"
    } else {
        "Kot (Z)"
    };
    // Shown at the project's precision, edited from the stored figure (UR2-015: 103,82731135400061 at rest).
    let format = Format::of(doc.settings());
    let shown = point.z.map(|z| format.length_bare(z)).unwrap_or_default();
    rows.push(Row {
        held: !editable,
        ..Row::figure(kot, shown)
            .full(value(EditColumn::Z))
            .unit(format.length_unit_label())
            .editor(editable.then_some(Editor::Number(Field::SurveyPoint(slot, EditColumn::Z))))
    });
    Some(Section {
        id: "surveyIdentity".into(),
        title: "Nokta bilgileri".into(),
        rows,
    })
}

/// One entry of a drop-down.
#[derive(Clone)]
pub enum Choice {
    /// One of a group; a colour value for its swatch, or an icon's name
    /// (a text's alignment); not enabled when locked.
    Pick {
        label: String,
        swatch: Option<String>,
        icon: Option<&'static str>,
        /// The icon is a wide sample, drawn as one (a hatch pattern's,
        /// docs/adr/0186 §11): one more flag, not another name, keeps the
        /// choice small.
        wide: bool,
        chosen: bool,
        enabled: bool,
        message: Message,
    },
    Separator,
    /// A command, with its icon.
    Command {
        label: &'static str,
        icon: Icon,
        id: &'static str,
    },
    /// An item that sends its message, with an icon's name; none: not enabled.
    Action {
        label: &'static str,
        icon: &'static str,
        message: Option<Message>,
    },
}

impl Choice {
    /// A pick with a wide sample in its icon's place in the menu (a hatch
    /// pattern's, docs/adr/0186 §11).
    fn previewed(mut self, name: &'static str) -> Self {
        if let Choice::Pick { icon, wide, .. } = &mut self {
            *icon = Some(name);
            *wide = true;
        }
        self
    }
}

impl Row {
    pub(super) fn text(label: impl Into<Cow<'static, str>>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            numeric: false,
            unit: None,
            editor: None,
            note: false,
            warn: false,
            thumb: None,
            source: None,
            full: None,
            held: false,
        }
    }

    /// A quiet line under the row above it, with no name of its own.
    pub(super) fn note(text: &str) -> Self {
        Self {
            note: true,
            ..Self::text("", text)
        }
    }

    pub(crate) fn figure(label: impl Into<Cow<'static, str>>, value: impl Into<String>) -> Self {
        Self {
            numeric: true,
            ..Self::text(label, value)
        }
    }

    /// The stored figure an edit starts from, `value` being its display.
    fn full(mut self, text: String) -> Self {
        self.full = Some(text);
        self
    }

    fn unit(mut self, unit: impl Into<Cow<'static, str>>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Changed here as a rule, now set by what `by` names (“Stilden”): said after its value.
    fn held_by(mut self, by: &'static str) -> Self {
        self.held = true;
        self.source = Some(by);
        self
    }

    /// Its editor kept only when `editable` (a row on a locked layer shows its value only).
    fn editor_if(mut self, editable: bool) -> Self {
        if !editable {
            self.editor = None;
        }
        self
    }

    fn editor(mut self, editor: Option<Editor>) -> Self {
        self.editor = editor;
        self
    }
}

/// A layer's path from the top of the tree: `Yapılar / Bina`.
pub(crate) fn layer_path(layers: &LayerTree, id: &str) -> String {
    let mut names = Vec::new();
    let mut at = layers.get(id);
    while let Some(node) = at {
        names.push(node.name.clone());
        at = layers.parent(&node.id);
    }
    if names.is_empty() {
        return id.to_owned();
    }
    names.reverse();
    names.join(" / ")
}

/// The rows only some programs show (module_surfaces.rs; kentos-cad every one).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shown {
    /// The drawing's coordinate system with nothing selected: a map's programs'.
    pub crs: bool,
    /// A polyline's Genişlik (docs/adr/0258): not a GIS's.
    pub widths: bool,
    /// An area's Maske (docs/adr/0310 §5): not a GIS's.
    pub mask: bool,
    /// A polyline's Mahal ayırıcı (docs/adr/0679): KentOS Mimari's.
    pub separators: bool,
}

/// What a kind's rows read besides the object (`entity_sections`' measures and editors): the kinds whose rows have
/// their own file (wall.rs, space.rs, slab.rs, opening.rs) take it.
#[derive(Clone, Copy)]
pub(super) struct Kit<'a> {
    pub(super) doc: &'a Document,
    pub(super) slot: Slot,
    pub(super) locked: bool,
    pub(super) e: &'a Entity,
    pub(super) f: Format,
    pub(super) decimals: usize,
    /// The object's area and length (`measures`).
    pub(super) area_of: Option<f64>,
    pub(super) length_of: Option<f64>,
}

impl Kit<'_> {
    /// `editor` unless the object's layer is locked.
    pub(super) fn edit(&self, editor: Editor) -> Option<Editor> {
        (!self.locked).then_some(editor)
    }

    pub(super) fn number(&self, field: Field) -> Option<Editor> {
        self.edit(Editor::Number(field))
    }

    pub(super) fn len(&self, label: &'static str, value: f64) -> Row {
        Row::figure(axis_named(label, self.f.axes), self.f.length_bare(value))
    }

    /// Lengths in the project's unit: a local project's millimetres (docs/adr/0165 §2).
    pub(super) fn metres(&self, label: &'static str, value: f64) -> Row {
        self.len(label, value).unit(self.f.length_unit_label())
    }

    /// A kind in a plane's or a curve's Z row (docs/adr/9407 decisions 20 and 36): its plane's Z, or its points'
    /// together, written as Kot ver writes it; `kot yok` without one.
    pub(super) fn plane_elevation(&self) -> Vec<Row> {
        entity::elevation_row(
            "Z",
            Elevations::of_object(self.e),
            &self.f,
            self.number(Field::Elevation(self.slot, Spot::All)),
        )
    }

    /// An area: one row in m² (or a local project's unit squared), or m² and the project's unit.
    pub(super) fn area(&self, m2: f64) -> Vec<Row> {
        let f = self.f;
        if f.area_unit_label() == "m²" || f.unit != kentos_commands::DrawingUnit::M {
            vec![Row::figure("Alan", f.area_bare(m2)).unit(f.area_unit_label())]
        } else {
            vec![
                Row::figure("Alan", fixed(m2, self.decimals)).unit("m²"),
                Row::figure("Alan", f.area_bare(m2)).unit(f.area_unit_label()),
            ]
        }
    }
}

/// What the locks do to the `total` objects shown, `locked` of them on locked layers; nothing while none is.
pub(super) fn locked_words(total: usize, locked: usize) -> Option<Cow<'static, str>> {
    Some(match locked {
        0 => return None,
        1 if total == 1 => "Kilitli katmanda: değişmez. Kilidini Katmanlar panelinden açın.".into(),
        n if n == total => format!(
            "{n} nesnenin hepsi kilitli katmanda: değişmez. Kilidini Katmanlar panelinden açın."
        )
        .into(),
        n => format!("{n} nesne kilitli katmanda: atlanır.").into(),
    })
}

/// What the panel shows for this selection, the rows `shown` says.
/// A data layer's row Bilgi shows that the drawing does not hold: its layer's fields with the row's values, first;
/// written while the layer is being edited (the row taken into its session, then the value written), else only shown,
/// with how to start over them. Where the row is under them: its layer, its source, its key. The role's unread fields
/// are left out and named.
pub(crate) fn data_row_panel(
    doc: &Document,
    layer: &kentos_commands::LayerNode,
    key: i64,
    row: &Entity,
    editing: bool,
    withheld: &[String],
) -> Panel {
    let fields: Vec<kentos_commands::LayerField> = layer
        .fields
        .iter()
        .filter(|f| !withheld.contains(&f.name))
        .cloned()
        .collect();
    let labels = crate::features::lookup_labels(&doc.model, &layer.id, &fields);
    let lists = if editing && !labels.is_empty() {
        crate::features::record_lists(
            &doc.model,
            &layer.id,
            &fields,
            crate::features::ListsOf::Row(key, row),
        )
    } else {
        Vec::new()
    };
    let mut values = field_rows(
        &|name| Field::DataRow(layer.id.clone(), key, name.to_owned()),
        row.base(),
        &fields,
        layer.subtypes.as_ref(),
        &layer.contingents,
        !editing,
        &labels,
        &lists,
    );
    if !withheld.is_empty() {
        values.push(Row::text("Rolünüz okumuyor", withheld.join(", ")));
    }
    let mut place = vec![Row::text("Katman", layer.name.clone())];
    if let Some(data) = &layer.data {
        place.push(Row::text("Kaynak", data.place_words()));
        place.push(Row::text(data.key.clone(), key.to_string()));
    }
    Panel {
        summary: Summary::One {
            kind: kind_title(row.kind()),
            label: None,
            layer: Some((layer.style.color.clone(), layer.name.clone())),
        },
        meta: Some(format!(
            "{} {key}",
            layer.data.as_ref().map_or("", |d| d.key.as_str())
        )),
        notice: (!editing)
            .then_some("Değiştirmek için katmanda Düzenlemeyi başlat'ı seçin.".into()),
        sections: vec![
            Section {
                id: "fields".into(),
                title: "Alanlar".into(),
                rows: values,
            },
            Section {
                id: "general".into(),
                title: "Genel".into(),
                rows: place,
            },
        ],
        types: vec![(kind_title(row.kind()), 1)],
        total: 1,
    }
}

pub(crate) fn panel(
    doc: &Document,
    selected: &[Slot],
    totals: impl Fn(&[Slot]) -> (f64, f64),
    shown: Shown,
) -> Panel {
    let objects: Vec<&Entity> = selected.iter().filter_map(|s| doc.model.get(*s)).collect();
    let layers = doc.model.layers();
    match objects.as_slice() {
        [] => Panel {
            summary: Summary::Empty,
            meta: None,
            notice: None,
            sections: std::iter::once(document_section(doc, shown.crs))
                .chain(zoning_section(doc))
                .collect(),
            types: Vec::new(),
            total: 0,
        },
        [one] => {
            let base = one.base();
            let locked = layers.is_locked(&base.layer_id);
            let mut sections = entity_sections(doc, one, shown, locked);
            if locked {
                super::arrange::hold(&mut sections, &entity_sections(doc, one, shown, false));
            }
            Panel {
                summary: Summary::One {
                    kind: kind_title(one.kind()),
                    label: base.label.clone().filter(|l| !l.is_empty()),
                    layer: layers
                        .get(&base.layer_id)
                        .map(|n| (n.style.color.clone(), layer_path(layers, &n.id))),
                },
                meta: Some(format!("#{}", base.id)),
                notice: locked_words(1, usize::from(locked)),
                sections,
                types: Vec::new(),
                total: 1,
            }
        }
        many => {
            // Kinds in the order first met, lower case.
            let mut kinds: Vec<(&'static str, usize)> = Vec::new();
            for e in many {
                let title = kind_title(e.kind());
                match kinds.iter_mut().find(|(k, _)| *k == title) {
                    Some((_, n)) => *n += 1,
                    None => kinds.push((title, 1)),
                }
            }
            let kinds = kinds
                .iter()
                .map(|(k, n)| format!("{n} {}", kind_lower(k)))
                .collect::<Vec<_>>()
                .join(", ");
            let totals = totals(selected);
            let locked = many
                .iter()
                .filter(|e| layers.is_locked(&e.base().layer_id))
                .count();
            let mut sections = many_sections(doc, many, totals, shown, true);
            if locked == many.len() {
                super::arrange::hold(
                    &mut sections,
                    &many_sections(doc, many, totals, shown, false),
                );
            }
            Panel {
                summary: Summary::Many {
                    count: many.len(),
                    kinds,
                },
                meta: Some(format!("{} nesne", many.len())),
                notice: locked_words(many.len(), locked),
                sections,
                types: Vec::new(),
                total: many.len(),
            }
        }
    }
}

/// A kind's title in lower case, as Turkish writes it (`toLocaleLowerCase('tr-TR')`).
pub(crate) fn kind_lower(title: &str) -> String {
    title
        .chars()
        .flat_map(|c| match c {
            'I' => vec!['ı'],
            'İ' => vec!['i'],
            c => c.to_lowercase().collect(),
        })
        .collect()
}

/// A number rounded to `places` decimals as the panel shows it ([`kentos_interaction::fixed`]), read back.
fn fixed_number(n: f64, places: usize) -> f64 {
    kentos_interaction::fixed(n, places)
        .parse::<f64>()
        .unwrap_or(n)
}

mod document;
pub(crate) use document::*;

mod look;
pub(crate) use look::*;

mod entity;
use entity::*;

mod fields;
use fields::*;

mod annotation;
use annotation::*;

mod many;
use many::*;

/// A row's name for a point's east or north value in the project's axes (UR-009): the rows are written in a CBS
/// project's (`Başlangıç Y` the east value); a CAD project names the east value X and the north Y.
fn axis_named(label: &'static str, axes: kentos_interaction::Axes) -> &'static str {
    if axes != kentos_interaction::Axes::Cad {
        return label;
    }
    match label {
        "Başlangıç Y" => "Başlangıç X",
        "Başlangıç X" => "Başlangıç Y",
        "Bitiş Y" => "Bitiş X",
        "Bitiş X" => "Bitiş Y",
        "Merkez Y" => "Merkez X",
        "Merkez X" => "Merkez Y",
        "Geçtiği nokta Y" => "Geçtiği nokta X",
        "Geçtiği nokta X" => "Geçtiği nokta Y",
        "Ölçülen Y" => "Ölçülen X",
        "Ölçülen X" => "Ölçülen Y",
        "Konum Y" => "Konum X",
        "Konum X" => "Konum Y",
        other => other,
    }
}
