//! Nokta editörü's writes (docs/adr/0153 §3, §4; the web's
//! `ui/bottom/pointEdit.ts`), apart from the view: a cell given a value, with
//! the line work that follows the point, and Satır ekle's draft. Every write
//! goes through the product commands; a cell is one undo step, “Nokta
//! düzenle”. `fixtures/point-editor/v1/edits.json` holds both platforms to the
//! same drawing, messages and steps.

use kentos_num::text::shortest;
use std::collections::BTreeMap;

use kentos_commands::{
    EditOperation, EntitiesEdit, EntitiesSetProperties, Entity, EntityEdit, EntityGeometry,
    PointCreate, PointEntity, PropertiesOperation,
};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::ops::point_editor::follow_point;
use kentos_geometry_core::text::edit::increment;
use kentos_geometry_core::tools::point_text::{parse_number, trim_white};
use kentos_native_application::elevation::paths as elevated_paths;
use kentos_native_application::{ExecutionContext, edit, point, set};

/// The cells that are edited (the core's column keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditColumn {
    Name,
    East,
    North,
    Z,
    Code,
}

impl EditColumn {
    /// By the core's key: `name`, `east`, `north`, `z`, `code`.
    #[cfg(test)]
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "name" => Self::Name,
            "east" => Self::East,
            "north" => Self::North,
            "z" => Self::Z,
            "code" => Self::Code,
            _ => return None,
        })
    }

    /// What its value is called in a message: Y, X, Z, east and north as
    /// the project's type names them (docs/adr/0165 §4).
    fn word(self, format: &kentos_interaction::Format) -> &'static str {
        match self {
            Self::East => format.east_label(),
            Self::North => format.north_label(),
            _ => "Z",
        }
    }
}

/// The editor's own messages start so; the commands' refusals are said as they are.
pub const PREFIX: &str = "Nokta editörü: ";
pub const STEP: &str = "Nokta düzenle";
/// Satır ekle's step: the point command's.
pub const DRAFT_STEP: &str = "Ekle";
/// A line work that would follow the point is on a locked layer.
pub const FOLLOW_LOCKED: &str = "Nokta editörü: Bağlı çizgilerden biri kilitli katmanda; katmanın kilidini açın ya da Bağlı çizgiler izler'i kapatın.";

/// What came of a write: what to say (warnings), the undo step written
/// (none: nothing), and whether the cell stays open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub said: Vec<String>,
    pub step: Option<&'static str>,
    pub stay: bool,
}

/// Imported survey data may carry its point name only in the Ad attribute.
pub fn point_name(p: &PointEntity, map: bool) -> Option<&String> {
    p.base
        .label
        .as_ref()
        .or_else(|| if map { p.base.attrs.get("Ad") } else { None })
}

/// The text a cell's editor opens with: the name and the code as written, a
/// number whole, in a local project's unit
/// (`per_metre`, docs/adr/0165 §2) without the multiplication's last-digit noise.
pub fn cell_text(p: &PointEntity, col: EditColumn, per_metre: f64, map: bool) -> String {
    let shown = |v: f64| {
        if per_metre == 1.0 {
            shortest(v)
        } else {
            shortest(
                format!("{:.14e}", v * per_metre)
                    .parse()
                    .unwrap_or(v * per_metre),
            )
        }
    };
    match col {
        EditColumn::Name => point_name(p, map).cloned().unwrap_or_default(),
        EditColumn::Code => p.base.attrs.get("Kod").cloned().unwrap_or_default(),
        EditColumn::East => shown(p.p.x),
        EditColumn::North => shown(p.p.y),
        EditColumn::Z => p.z.map(shown).unwrap_or_default(),
    }
}

/// Typed coordinates and elevations in metres: typed in a local project's
/// unit (docs/adr/0165 §2).
fn metres_of(doc: &Document) -> impl Fn(f64) -> f64 + use<> {
    let per_metre = doc.settings().unit().per_metre();
    move |typed| typed / per_metre
}

/// Whether another point has the name (trimmed).
fn named(doc: &Document, name: &str, except: Option<u32>) -> bool {
    let map = doc.settings().cad_work() == Some(kentos_commands::CadWork::Map);
    doc.entities().any(|e| match e {
        Entity::Point(p) => {
            Some(p.base.id) != except && point_name(p, map).map(|s| trim_white(s)) == Some(name)
        }
        _ => false,
    })
}

fn same_name(name: &str) -> String {
    format!("{PREFIX}“{name}” adında başka bir nokta da var.")
}

fn wire(p: kentos_geometry_core::Vec2) -> kentos_commands::Vec2 {
    kentos_commands::Vec2 { x: p.x, y: p.y }
}

/// Line work's geometry with its paths put back: the application layer's (`cad.survey.adjust` writes with it too).
pub use kentos_native_application::elevation::with_paths;

/// A command's refusal and one undo step: the core's (document.rs), Harita uses them too.
pub use crate::document::{in_step, refusal};

/// A point's cell given `text` (docs/adr/0153 §3).
pub fn write_cell(
    doc: &mut Document,
    slot: Slot,
    col: EditColumn,
    text: &str,
    follow: bool,
) -> Outcome {
    let (Some(Entity::Point(p)), Some(uid)) = (doc.get(slot).cloned(), doc.uid(slot)) else {
        return Outcome::default();
    };
    let uid = uid.to_string();
    if matches!(col, EditColumn::Name | EditColumn::Code) {
        let v = Some(trim_white(text).to_owned()).filter(|v| !v.is_empty());
        let map = doc.settings().cad_work() == Some(kentos_commands::CadWork::Map);
        let old = match col {
            EditColumn::Name => point_name(&p, map)
                .map(String::as_str)
                .map(trim_white)
                .filter(|v| !v.is_empty())
                .map(str::to_owned),
            _ => p.base.attrs.get("Kod").cloned(),
        };
        if v == old {
            return Outcome::default();
        }
        let attr = match col {
            EditColumn::Code => Some("Kod"),
            EditColumn::Name
                if map
                    && p.base.attrs.get("Ad").is_some_and(|ad| {
                        p.base.label.as_ref().is_none_or(|label| ad == label)
                    }) =>
            {
                Some("Ad")
            }
            _ => None,
        };
        // A name given in a map or a road is written as a text too, when none writes it yet (docs/adr/9316).
        let name_text = col == EditColumn::Name && point::names_as_texts(doc);
        let refused = in_step(doc, STEP, |doc| {
            let input = EntitiesSetProperties {
                line_pattern: None,
                line_type: None,
                line_type_scale: None,
                transparency: None,
                wipeout: None,
                uids: vec![uid.clone()],
                layer_id: None,
                color: None,
                line_weight: None,
                symbol: None,
                attrs: attr.map(|key| BTreeMap::from([(key.to_owned(), v.clone())])),
                label: (col == EditColumn::Name).then(|| v.clone()),
                operation: if col == EditColumn::Name {
                    PropertiesOperation::Label
                } else {
                    PropertiesOperation::Attributes
                },
                expected_revision: None,
                unlink: false,
                name_text,
                attachments: None,
            };
            refusal(set::execute(&mut ExecutionContext::new(doc), input)).map(|e| e.message)
        });
        if let Some(refused) = refused {
            return Outcome {
                said: vec![refused],
                ..Outcome::default()
            };
        }
        let said = match (&v, col) {
            (Some(name), EditColumn::Name) if named(doc, name, Some(p.base.id)) => {
                vec![same_name(name)]
            }
            _ => Vec::new(),
        };
        return Outcome {
            said,
            step: Some(STEP),
            stay: false,
        };
    }
    let blank = trim_white(text).is_empty();
    let metres = metres_of(doc);
    let v = if col == EditColumn::Z && blank {
        None
    } else {
        match parse_number(text) {
            Some(v) => Some(metres(v)),
            None => {
                return Outcome {
                    said: vec![format!(
                        "{PREFIX}{} bir sayı olmalı.",
                        col.word(&kentos_interaction::Format::of(doc.settings()))
                    )],
                    step: None,
                    stay: true,
                };
            }
        }
    };
    let from = kentos_geometry_core::Vec2::new(p.p.x, p.p.y);
    let to = match col {
        EditColumn::East => kentos_geometry_core::Vec2::new(v.unwrap_or(from.x), from.y),
        EditColumn::North => kentos_geometry_core::Vec2::new(from.x, v.unwrap_or(from.y)),
        _ => from,
    };
    let unchanged = match col {
        EditColumn::Z => v == p.z,
        _ => to == from,
    };
    if unchanged {
        return Outcome::default();
    }
    let z = if col == EditColumn::Z { v } else { p.z };
    let mut changes = vec![EntityEdit::Update {
        uid,
        // A multi-point object keeps its other points (docs/adr/0174).
        geometry: EntityGeometry::Point {
            p: wire(to),
            z,
            parts: p.parts.clone(),
        },
    }];
    if follow {
        for other in doc.entities() {
            if !matches!(
                other,
                Entity::Line(_) | Entity::Polyline(_) | Entity::Polygon(_)
            ) {
                continue;
            }
            let set_z = col == EditColumn::Z;
            let Some(moved) = follow_point(
                &elevated_paths(other),
                from,
                to,
                set_z,
                if set_z { v } else { None },
            ) else {
                continue;
            };
            if let (Some(geometry), Some(uid)) =
                (with_paths(other, &moved), doc.uid(Slot(other.base().id)))
            {
                changes.push(EntityEdit::Update {
                    uid: uid.to_string(),
                    geometry,
                });
            }
        }
    }
    let operation = if col == EditColumn::Z {
        EditOperation::Elevation
    } else {
        EditOperation::Properties
    };
    let refused = in_step(doc, STEP, |doc| {
        let input = EntitiesEdit {
            operation,
            changes,
            mixed_dimensions: None,
            expected_revision: None,
        };
        refusal(edit::execute(&mut ExecutionContext::new(doc), input)).map(|e| {
            // The point is the first change: a refusal of another is a line work's lock.
            let other = !e.path.as_deref().unwrap_or("").starts_with("changes[0]");
            if e.code == "layer_locked" && other {
                FOLLOW_LOCKED.to_owned()
            } else {
                e.message
            }
        })
    });
    match refused {
        Some(refused) => Outcome {
            said: vec![refused],
            ..Outcome::default()
        },
        None => Outcome {
            said: Vec::new(),
            step: Some(STEP),
            stay: false,
        },
    }
}

/// Satır ekle's row: its cells as typed, and the layer chosen for it above the table (none: found as `target.rs` says).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub name: String,
    pub east: String,
    pub north: String,
    pub z: String,
    pub code: String,
    pub layer: Option<String>,
}

/// A draft written: what came of it, and the next draft's name (Artır's;
/// empty when the name does not end with a number); none when not written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DraftOutcome {
    pub outcome: Outcome,
    pub next: Option<String>,
}

/// Satır ekle's row written (docs/adr/0153 §4).
pub fn write_draft(
    doc: &mut Document,
    d: &Draft,
    layer_id: &str,
    color: Option<&str>,
) -> DraftOutcome {
    let fail = |said: String| DraftOutcome {
        outcome: Outcome {
            said: vec![said],
            step: None,
            stay: true,
        },
        next: None,
    };
    let (east, north) = (trim_white(&d.east), trim_white(&d.north));
    if east.is_empty() && north.is_empty() {
        return fail(format!("{PREFIX}Y ve X yazılmalı."));
    }
    if east.is_empty() {
        return fail(format!("{PREFIX}Y yazılmalı."));
    }
    if north.is_empty() {
        return fail(format!("{PREFIX}X yazılmalı."));
    }
    let metres = metres_of(doc);
    let Some(x) = parse_number(east).map(&metres) else {
        return fail(format!("{PREFIX}Y bir sayı olmalı."));
    };
    let Some(y) = parse_number(north).map(&metres) else {
        return fail(format!("{PREFIX}X bir sayı olmalı."));
    };
    let z = if trim_white(&d.z).is_empty() {
        None
    } else {
        match parse_number(&d.z) {
            Some(z) => Some(metres(z)),
            None => return fail(format!("{PREFIX}Z bir sayı olmalı.")),
        }
    };
    let name = trim_white(&d.name).to_owned();
    let code = trim_white(&d.code).to_owned();
    let mut said = if !name.is_empty() && named(doc, &name, None) {
        vec![same_name(&name)]
    } else {
        Vec::new()
    };
    let mut attrs = BTreeMap::new();
    if !code.is_empty() {
        attrs.insert("Kod".to_owned(), code.clone());
    }
    // A data layer's table keeps the name and the code in its columns of those names and the elevation in its
    // geometry's Z (docs/adr/9320); what it has no place for is said once the row is written: a name or a code is
    // not written, a Z makes the save refuse the point.
    if let Some(node) = doc.layers().get(layer_id).filter(|n| n.data.is_some()) {
        let (name_column, code_column) = super::target::columns(&node.fields);
        let mut lost = Vec::new();
        for (value, column, words) in [
            (&name, name_column, "ad sütunu"),
            (&code, code_column, "kod sütunu"),
        ] {
            match column {
                _ if value.is_empty() => {}
                Some(column) => {
                    attrs.insert(column, value.clone());
                }
                None => lost.push(words),
            }
        }
        // A Z its geometry takes none of is never dropped: the save refuses the point (docs/adr/9407 decision 28).
        let no_z = z.is_some()
            && !node
                .data
                .as_ref()
                .and_then(|d| d.geometry.as_ref())
                .is_some_and(|g| g.z);
        if !lost.is_empty() {
            said.push(format!(
                "{PREFIX}“{}” tablosunda {} yok; değişiklikler kaydedilince bunlar tabloya yazılmaz. Sütunu \
                 Alanlar'da ekleyebilirsiniz.",
                node.name,
                lost.join(", "),
            ));
        }
        if no_z {
            said.push(format!(
                "{PREFIX}“{}” tablosunun geometrisi kot (Z) almaz; kotlu nokta kaydedilemez: Z'yi silin ya da Z'li \
                 bir tabloya yazın.",
                node.name
            ));
        }
    }
    let input = PointCreate {
        layer_id: layer_id.to_owned(),
        p: kentos_commands::Vec2 { x, y },
        z,
        label: (!name.is_empty()).then(|| name.clone()),
        color: color.map(str::to_owned),
        attrs: (!attrs.is_empty()).then_some(attrs),
        expected_revision: None,
        symbol: None,
        // A survey's new row writes its name as a text that follows the point, as the point tool does (docs/adr/9314).
        name_text: point::names_as_texts(doc),
    };
    if let Some(e) = refusal(point::execute(&mut ExecutionContext::new(doc), input)) {
        return fail(e.message);
    }
    DraftOutcome {
        outcome: Outcome {
            said,
            step: Some(DRAFT_STEP),
            stay: false,
        },
        next: Some(if name.is_empty() {
            String::new()
        } else {
            increment(&name).unwrap_or_default()
        }),
    }
}
