//! How Öznitelikler and the text field over the drawing write (the web's
//! `ui/properties/write.ts`, docs/adr/0066): through product commands, with
//! the objects by persistent id and the value explicit in the input
//! (TODOS.md CMD-07). A layer, colour, symbol, attribute or label goes
//! through `cad.entities.set`; a value of the geometry (a point's Y, a text,
//! a hatch's spacing) through `cad.entities.edit`, operation `properties`,
//! the step “Değiştir”. The command's refusal or warnings are what the host
//! says, as warnings; the undo steps are named as before. The Kot rows
//! (docs/adr/0142) write the vertices' elevations through the same command's
//! operation `elevation`, the step “Kot ver”.

use kentos_commands::{
    CommandResult, DimensionEntity, EditOperation, EntitiesEdit, EntitiesSetProperties, Entity,
    EntityEdit, EntityGeometry, LeaderEntity, TextAlign, TextEntity,
};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::entity::TextPlace;
use kentos_geometry_core::text::Font;
use kentos_native_application::geometry::{drawing_font, edit_geometry, shape};
use kentos_native_application::{ExecutionContext, edit, set};

use crate::elevation::{self, Change};

/// The persistent ids of the objects in these slots, as the commands name them.
pub fn uids_of(doc: &Document, slots: &[Slot]) -> Vec<String> {
    slots
        .iter()
        .filter_map(|&slot| doc.uid(slot))
        .map(|uid| uid.to_string())
        .collect()
}

/// Real model height, through the same semantic command used by Python and MCP.
pub fn set_text_heights(doc: &mut Document, slots: &[Slot], height: f64) -> Vec<String> {
    let input = kentos_commands::TextsEdit {
        edit: kentos_commands::TextEdit::Height {
            uids: uids_of(doc, slots),
            height,
        },
        expected_revision: None,
    };
    said(kentos_native_application::texts_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Sets objects' layer, colour, symbol, attributes or label; what to say:
/// the command's refusal, or its warnings (a hidden layer).
pub fn set_properties(doc: &mut Document, input: EntitiesSetProperties) -> Vec<String> {
    said(set::execute(&mut ExecutionContext::new(doc), input))
}

/// A dynamic block's insert's values (docs/adr/0319 §3): `values` set, or `reset` the names given (none: all),
/// through `cad.blocks.parameters`, one undo step “Blok parametreleri”; what to say: the command's refusal (an
/// unknown or computed parameter, a value its rule refuses, a locked layer).
pub fn set_parameters(
    doc: &mut Document,
    slot: Slot,
    values: Option<std::collections::BTreeMap<String, kentos_commands::ParamValue>>,
    reset: Option<Vec<String>>,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let operation = if values.is_some() {
        kentos_commands::ParametersOperation::Set
    } else {
        kentos_commands::ParametersOperation::Reset
    };
    let input = kentos_commands::BlocksParameters {
        operation,
        uids: vec![uid.to_string()],
        values,
        names: reset,
        expected_revision: None,
    };
    said(kentos_native_application::block_params::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Change only this insert's definition through the semantic replacement command, preserving compatible
/// instance parameters and applying the same attribute/field rules as the block panel, Python and MCP.
pub fn replace_block(doc: &mut Document, slot: Slot, to: kentos_commands::BlockId) -> Vec<String> {
    let Some(kentos_commands::Entity::Insert(insert)) = doc.get(slot) else {
        return Vec::new();
    };
    if insert.block == to {
        return Vec::new();
    }
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::BlocksReplace {
        library: None,
        from: Some(insert.block),
        to: Some(to),
        uids: Some(vec![uid.to_string()]),
        purge: None,
        expected_revision: None,
    };
    said(kentos_native_application::blocks_replace::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A wall's own fields from Öznitelikler (docs/adr/0339 §6) through `cad.walls.edit`'s `set`, one undo step “Duvarı
/// düzenle”; what to say: the command's warnings or refusal.
pub fn edit_wall(
    doc: &mut Document,
    slot: Slot,
    change: kentos_commands::WallChange,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::WallsEdit {
        uids: vec![uid.to_string()],
        operation: kentos_commands::WallsOperation::Set(change),
        expected_revision: None,
    };
    said(kentos_native_application::walls_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A space's field, or its boundary found again, from Öznitelikler (docs/adr/0342 §5): `operation` through
/// `cad.spaces.edit`; what to say.
pub fn edit_space(
    doc: &mut Document,
    slot: Slot,
    operation: kentos_commands::SpacesOperation,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::SpacesEdit {
        uids: vec![uid.to_string()],
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::spaces_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A slab's own field from Öznitelikler (docs/adr/0722 §6): through `cad.slabs.edit`; what to say.
pub fn edit_slab(
    doc: &mut Document,
    slot: Slot,
    operation: kentos_commands::SlabsOperation,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::SlabsEdit {
        uids: vec![uid.to_string()],
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::slabs_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A tag's template, frame, words' height or leader from Öznitelikler (docs/adr/0344 §5): through `cad.tags.edit`;
/// what to say.
pub fn edit_tag(doc: &mut Document, slot: Slot, change: kentos_commands::TagChange) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::TagsEdit {
        uids: vec![uid.to_string()],
        change,
        expected_revision: None,
    };
    said(kentos_native_application::tags_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A view mark's field or target from Öznitelikler (docs/adr/0345 §5): `operation` through `cad.viewmarks.edit`; what
/// to say.
pub fn edit_viewmark(
    doc: &mut Document,
    slot: Slot,
    operation: kentos_commands::ViewMarksOperation,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::ViewMarksEdit {
        uids: vec![uid.to_string()],
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::viewmarks_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A grid's, column's, stair's or ramp's field from Öznitelikler (docs/adr/0343 §5): `operation` through
/// `cad.arch.edit`; what to say.
pub fn edit_arch(
    doc: &mut Document,
    slot: Slot,
    operation: kentos_commands::ArchOperation,
) -> Vec<String> {
    if let Some(mut info) = doc
        .get(slot)
        .and_then(kentos_domain::space_follow::separator_path)
        .and_then(|p| p.space_separator.clone())
    {
        let kentos_commands::ArchOperation::Set(change) = operation else {
            return vec!["Mahal ayırıcıda yalnız kat ve tadilat durumu bu menüden değişir.".into()];
        };
        let allowed = kentos_commands::ArchChange {
            level: change.level.clone(),
            phase: change.phase,
            ..Default::default()
        };
        if *change != allowed {
            return vec!["Bu mimari alan mahal ayırıcıda yok.".into()];
        }
        if let Some(level) = change.level {
            info.level = level;
        }
        if let Some(phase) = change.phase {
            info.phase = phase;
        }
        return set_space_separator(doc, slot, Some(*info));
    }
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::ArchEdit {
        uids: vec![uid.to_string()],
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::arch_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Yangın dayanımı, Acil çıkış (a roof's Kaçış yolu), a wall's or a column's Taşıyıcı and a wall's or a slab's
/// Dışarıda of one object (docs/adr/8068, 8090, 8124): through `cad.arch.performance`, one step “Yangın ve performans”;
/// a field absent stays, an inner none takes the object's own away. What to say.
pub fn edit_performance(
    doc: &mut Document,
    slot: Slot,
    fire_rating: Option<Option<kentos_commands::Declared>>,
    exit: Option<Option<kentos_commands::DeclaredExit>>,
    load_bearing: Option<Option<kentos_commands::DeclaredBearing>>,
    external: Option<Option<kentos_commands::DeclaredExternal>>,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::ArchPerformance {
        operation: kentos_commands::PerformanceOperation::Objects {
            uids: vec![uid.to_string()],
            fire_rating,
            exit,
            load_bearing,
            external,
            shaft_vent: None,
            protected: None,
            fire_stop: None,
        },
        expected_revision: None,
    };
    said(kentos_native_application::arch_performance::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Baca alanı and Basınçlandırılır of a lift shaft room (docs/adr/8135, BYKHY 62/4): through
/// `cad.arch.performance`, one step “Yangın ve performans”; none takes the room's declaration away. What to say.
pub fn edit_shaft_vent(
    doc: &mut Document,
    slot: Slot,
    vent: Option<kentos_commands::DeclaredShaftVent>,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::ArchPerformance {
        operation: kentos_commands::PerformanceOperation::Objects {
            uids: vec![uid.to_string()],
            fire_rating: None,
            exit: None,
            load_bearing: None,
            external: None,
            shaft_vent: Some(vent),
            protected: None,
            fire_stop: None,
        },
        expected_revision: None,
    };
    said(kentos_native_application::arch_performance::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Korunumlu of a shaft room and Yangın kesici of a wall or a slab (docs/adr/8136; BYKHY Ek-3/B 8, 10): through
/// `cad.arch.performance`, one step “Yangın ve performans”, the author's statement; a field absent stays, an inner none
/// takes the declaration away. What to say.
pub fn edit_roles(
    doc: &mut Document,
    slot: Slot,
    protected: Option<Option<bool>>,
    fire_stop: Option<Option<bool>>,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let author = || kentos_commands::DeclaredBasis::Author;
    let input = kentos_commands::ArchPerformance {
        operation: kentos_commands::PerformanceOperation::Objects {
            uids: vec![uid.to_string()],
            fire_rating: None,
            exit: None,
            load_bearing: None,
            external: None,
            shaft_vent: None,
            protected: protected.map(|v| {
                v.map(|protected| kentos_commands::DeclaredProtected {
                    protected,
                    basis: author(),
                })
            }),
            fire_stop: fire_stop.map(|v| {
                v.map(|fire_stop| kentos_commands::DeclaredFireStop {
                    fire_stop,
                    basis: author(),
                })
            }),
        },
        expected_revision: None,
    };
    said(kentos_native_application::arch_performance::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Kat ▾ of several architectural objects (docs/adr/0717 §2): `level` given to them all through
/// `cad.levels.assign`, one step “Kat ver” (the locked ones left out and counted); what to say.
pub fn assign_level(doc: &mut Document, slots: &[Slot], level: &str) -> Vec<String> {
    let uids: Vec<String> = slots
        .iter()
        .filter_map(|s| doc.uid(*s))
        .map(|u| u.to_string())
        .collect();
    if uids.is_empty() {
        return Vec::new();
    }
    let input = kentos_commands::LevelsAssign {
        level: level.to_owned(),
        uids: Some(uids),
        expected_revision: None,
    };
    said(kentos_native_application::levels_assign::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

pub fn set_space_separator(
    doc: &mut Document,
    slot: Slot,
    arch: Option<kentos_commands::ArchInfo>,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let operation = match arch {
        Some(arch) => kentos_commands::SpaceSeparatorOperation::Set {
            uids: vec![uid.to_string()],
            arch: Some(arch),
        },
        None => kentos_commands::SpaceSeparatorOperation::Clear {
            uids: vec![uid.to_string()],
        },
    };
    said(kentos_native_application::spaces_separators::execute(
        &mut ExecutionContext::new(doc),
        kentos_commands::SpacesSeparators {
            operation,
            expected_revision: None,
        },
    ))
}

/// An opening's field or type from Öznitelikler (docs/adr/0341 §5): `operation` through `cad.openings.edit`; what to say.
pub fn edit_opening(
    doc: &mut Document,
    slot: Slot,
    operation: kentos_commands::OpeningsOperation,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::OpeningsEdit {
        uids: vec![uid.to_string()],
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::openings_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Take a KentOS preset into the project and bind the selected opening to
/// it together. A clearance or lock refusal rolls back both writes.
pub fn take_opening_type(doc: &mut Document, slot: Slot, preset: &str) -> Vec<String> {
    use kentos_commands::{
        OpeningTypesEdit, OpeningTypesOperation, OpeningsEdit, OpeningsOperation,
    };
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let Some(ready) = kentos_commands::builtin_opening_types()
        .into_iter()
        .find(|kind| kind.id == preset)
    else {
        return vec!["Hazır tür bulunamadı.".into()];
    };
    let name = std::iter::once(ready.name.clone())
        .chain((2..).map(|i| format!("{} {i}", ready.name)))
        .find(|name| {
            !doc.opening_types()
                .iter()
                .any(|kind| kind.name.to_lowercase() == name.to_lowercase())
        })
        .unwrap_or_else(|| ready.name.clone());
    let group = doc.begin_group("Proje tipi ata");
    let made = kentos_native_application::opening_types_edit::execute(
        &mut ExecutionContext::new(doc),
        OpeningTypesEdit {
            operation: OpeningTypesOperation::Define {
                name: name.clone(),
                id: None,
                copy_of: Some(preset.to_owned()),
                form: None,
                change: Default::default(),
            },
            expected_revision: None,
            on_refused: Default::default(),
        },
    );
    if !matches!(made, CommandResult::Completed { .. }) {
        doc.cancel_group(group);
        return said(made);
    }
    let bound = kentos_native_application::openings_edit::execute(
        &mut ExecutionContext::new(doc),
        OpeningsEdit {
            uids: vec![uid.to_string()],
            operation: OpeningsOperation::ReplaceType {
                from: None,
                to: name,
                level: None,
            },
            expected_revision: None,
        },
    );
    if matches!(bound, CommandResult::Completed { .. }) {
        doc.end_group(group);
    } else {
        doc.cancel_group(group);
    }
    said(bound)
}

/// A component's or a slab's project material from Öznitelikler (docs/adr/0785): `operation` through
/// `cad.materials.edit`; what to say.
pub fn edit_material(
    doc: &mut Document,
    operation: kentos_commands::MaterialsOperation,
) -> Vec<String> {
    let input = kentos_commands::MaterialsEdit {
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::materials_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A room module's action from Öznitelikler (docs/adr/0775 §3): `operation` through `cad.modules.edit`; what to say.
pub fn edit_module(
    doc: &mut Document,
    operation: kentos_commands::ModulesOperation,
) -> Vec<String> {
    let input = kentos_commands::ModulesEdit {
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::modules_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A derived interior elevation's action from Öznitelikler (docs/adr/0799 §5): Yeniden üret or Bağı kopar through
/// `cad.elevations.edit`; what to say.
pub fn edit_elevation(
    doc: &mut Document,
    operation: kentos_commands::ElevationsOperation,
) -> Vec<String> {
    let input = kentos_commands::ElevationsEdit {
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::elevations_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A section's Yeniden çiz from Öznitelikler (docs/adr/8042 §5): `operation` through `cad.sections.edit`; what to say.
pub fn edit_section(
    doc: &mut Document,
    operation: kentos_commands::BuildingSectionsOperation,
) -> Vec<String> {
    let input = kentos_commands::BuildingSectionsEdit {
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::sections_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A wall's joins from Öznitelikler (docs/adr/0340 §6): `operation` through `cad.walls.edit`; what to say.
pub fn edit_wall_op(
    doc: &mut Document,
    slot: Slot,
    operation: kentos_commands::WallsOperation,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::WallsEdit {
        uids: vec![uid.to_string()],
        operation,
        expected_revision: None,
    };
    said(kentos_native_application::walls_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// Sınırı yeniden oluştur from Öznitelikler (docs/adr/0329 §4): the hatch's boundary written as `form` on its layer,
/// the hatch then following it, through `cad.hatches.edit`; what to say: the command's warnings or refusal.
pub fn recreate_boundary(
    doc: &mut Document,
    slot: Slot,
    form: kentos_commands::BoundaryForm,
) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::HatchesEdit {
        edit: kentos_commands::HatchEdit::Recreate {
            uid: uid.to_string(),
            form: Some(form),
            layer_id: None,
            associative: Some(true),
        },
        expected_revision: None,
    };
    said(kentos_native_application::hatches_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A hatch's background (Arka plan, docs/adr/9382) through `cad.hatches.edit`: `#RRGGBB`, or none to take it away;
/// what to say: the command's refusal (a locked layer).
pub fn set_hatch_background(doc: &mut Document, slot: Slot, colour: Option<String>) -> Vec<String> {
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    let input = kentos_commands::HatchesEdit {
        edit: kentos_commands::HatchEdit::Background {
            uids: vec![uid.to_string()],
            background: colour,
        },
        expected_revision: None,
    };
    said(kentos_native_application::hatches_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// The object at `slot` given `entity`'s geometry in its place, as the step
/// “Değiştir” (its layer, colour, attributes, label and symbol stay); what
/// to say: the command's refusal (a locked layer, an empty text).
pub fn set_geometry(doc: &mut Document, slot: Slot, entity: &Entity) -> Vec<String> {
    let (Some(uid), Some(geometry)) = (doc.uid(slot), edit_geometry(shape(entity))) else {
        return Vec::new();
    };
    let input = EntitiesEdit {
        operation: EditOperation::Properties,
        changes: vec![EntityEdit::Update {
            uid: uid.to_string(),
            geometry,
        }],
        mixed_dimensions: None,
        expected_revision: None,
    };
    said(edit::execute(&mut ExecutionContext::new(doc), input))
}

/// The vertices' elevations of the lines, polylines, areas and points in
/// `slots` as `change` says (docs/adr/0142), through `cad.entities.edit`'s operation
/// `elevation`: each object's own geometry with its elevations explicit, one
/// undo step, “Kot ver”. What the change would leave as it is is not written
/// (no step for it), and nothing is written when nothing changes; what to say:
/// the command's refusal (a locked layer), or its warnings.
pub fn set_elevations(doc: &mut Document, slots: &[Slot], change: Change) -> Vec<String> {
    let changes: Vec<EntityEdit> = slots
        .iter()
        .filter_map(|&slot| {
            let e = doc.get(slot).filter(|e| elevation::takes(e))?;
            if elevation::leaves(e, change) {
                return None;
            }
            Some(EntityEdit::Update {
                uid: doc.uid(slot)?.to_string(),
                geometry: elevation::geometry_with(e, change)?,
            })
        })
        .collect();
    if changes.is_empty() {
        return Vec::new();
    }
    let input = EntitiesEdit {
        operation: EditOperation::Elevation,
        changes,
        mixed_dimensions: None,
        expected_revision: None,
    };
    said(edit::execute(&mut ExecutionContext::new(doc), input))
}

/// Several objects, each given its entity's geometry in its place, in one
/// step “Değiştir” (Öznitelikler's rows over a selection, docs/adr/0145 §6);
/// nothing when none is given. What to say: the command's refusal.
pub fn set_geometries(doc: &mut Document, changes: &[(Slot, Entity)]) -> Vec<String> {
    let changes: Vec<EntityEdit> = changes
        .iter()
        .filter_map(|(slot, entity)| {
            Some(EntityEdit::Update {
                uid: doc.uid(*slot)?.to_string(),
                geometry: edit_geometry(shape(entity))?,
            })
        })
        .collect();
    if changes.is_empty() {
        return Vec::new();
    }
    let input = EntitiesEdit {
        operation: EditOperation::Properties,
        changes,
        mixed_dimensions: None,
        expected_revision: None,
    };
    said(edit::execute(&mut ExecutionContext::new(doc), input))
}

/// Tablo stili ▾ (docs/adr/1127 §3): the tables among `slots` made to follow the project's table style `id` (none:
/// no style, their own look), in one step “Değiştir” through `cad.entities.edit`'s `tableStyle`; a table that already
/// follows it is left. What to say: the command's refusal (a locked layer refuses them all).
pub fn apply_table_style(doc: &mut Document, slots: &[Slot], id: Option<&str>) -> Vec<String> {
    let changes: Vec<EntityEdit> = slots
        .iter()
        .filter_map(|&slot| {
            let entity = doc.get(slot)?;
            let Entity::Table(t) = entity else {
                return None;
            };
            if t.table_style.as_deref() == id {
                return None;
            }
            let mut geometry = edit_geometry(shape(entity))?;
            if let kentos_commands::EntityGeometry::Table { table_style, .. } = &mut geometry {
                *table_style = Some(id.map(str::to_owned));
            }
            Some(EntityEdit::Update {
                uid: doc.uid(slot)?.to_string(),
                geometry,
            })
        })
        .collect();
    if changes.is_empty() {
        return Vec::new();
    }
    let input = EntitiesEdit {
        operation: EditOperation::Properties,
        changes,
        mixed_dimensions: None,
        expected_revision: None,
    };
    said(edit::execute(&mut ExecutionContext::new(doc), input))
}

/// Texts given new words in one step “Bul ve değiştir” (`cad.entities.edit`'s
/// `replaceText`, docs/adr/0145 §6), each keeping the rest of its geometry;
/// what to say: the command's refusal.
pub fn replace_texts(doc: &mut Document, words: &[(Slot, String)]) -> Vec<String> {
    let changes: Vec<EntityEdit> = words
        .iter()
        .filter_map(|(slot, text)| {
            let Some(Entity::Text(t)) = doc.get(*slot) else {
                return None;
            };
            // A multi-line text's letter formats follow its letters (docs/adr/0182 §4).
            let mut renamed = TextEntity {
                text: text.clone(),
                ..t.clone()
            };
            if !t.paragraph.runs.is_empty() {
                let runs = kentos_native_application::geometry::core_runs(&t.paragraph.runs)
                    .unwrap_or_default();
                renamed.paragraph.runs = kentos_native_application::geometry::contract_runs(Some(
                    kentos_geometry_core::text::paragraph::retext(&runs, &t.text, text),
                ));
            }
            let renamed = Entity::Text(renamed);
            Some(EntityEdit::Update {
                uid: doc.uid(*slot)?.to_string(),
                geometry: edit_geometry(shape(&renamed))?,
            })
        })
        .collect();
    if changes.is_empty() {
        return Vec::new();
    }
    let input = EntitiesEdit {
        operation: EditOperation::ReplaceText,
        changes,
        mixed_dimensions: None,
        expected_revision: None,
    };
    said(edit::execute(&mut ExecutionContext::new(doc), input))
}

/// The texts in `slots` changed by `change`, those it changes, in one step
/// “Değiştir” (Öznitelikler's Hiza, Genişlik çarpanı and Zemin, docs/adr/0145
/// §6); what to say: the command's refusal.
pub(crate) fn change_texts(
    doc: &mut Document,
    slots: &[Slot],
    change: impl Fn(&TextEntity, Font) -> Option<TextEntity>,
) -> Vec<String> {
    let font = drawing_font(doc.settings().drawing_font);
    let changes: Vec<(Slot, Entity)> = slots
        .iter()
        .filter_map(|&slot| match doc.get(slot) {
            Some(Entity::Text(t)) => Some((slot, Entity::Text(change(t, font)?))),
            _ => None,
        })
        .collect();
    set_geometries(doc, &changes)
}

/// The texts in `slots` given the alignment `to` (none: the left of the
/// baseline), each where it is: its point moves to that alignment's point of
/// its box (the core's `TextPlace::realigned`). The web's `textRows` Hiza.
pub fn realign_texts(doc: &mut Document, slots: &[Slot], to: Option<TextAlign>) -> Vec<String> {
    change_texts(doc, slots, |t, font| {
        if t.align == to {
            return None;
        }
        // A multi-line text by its box and lines (docs/adr/0182).
        let s = shape(&Entity::Text(t.clone()));
        let p = TextPlace::of(&s)?.realigned(to.and_then(core_align), font);
        Some(TextEntity {
            p: kentos_commands::Vec2 { x: p.x, y: p.y },
            align: to,
            ..t.clone()
        })
    })
}

/// The texts in `slots` with the width factor `factor` about their points
/// (1: none); the command refuses one out of its range and says why.
pub fn set_text_width(doc: &mut Document, slots: &[Slot], factor: f64) -> Vec<String> {
    change_texts(doc, slots, |t, _| {
        (t.width_factor.unwrap_or(1.0) != factor).then(|| TextEntity {
            width_factor: Some(factor),
            ..t.clone()
        })
    })
}

/// The texts in `slots` with the box width `width` (none: no box; docs/adr/0182
/// §4); the command refuses one not over 0 and says why.
pub fn set_text_box(doc: &mut Document, slots: &[Slot], width: Option<f64>) -> Vec<String> {
    change_texts(doc, slots, |t, _| {
        (t.paragraph.box_width != width).then(|| {
            let mut t = t.clone();
            t.paragraph.box_width = width;
            t
        })
    })
}

/// The texts in `slots` with the line spacing `spacing` (1: none; docs/adr/0182
/// §4); the command refuses one out of 0.25 … 4 and says why.
pub fn set_text_spacing(doc: &mut Document, slots: &[Slot], spacing: f64) -> Vec<String> {
    let to = (spacing != 1.0).then_some(spacing);
    change_texts(doc, slots, |t, _| {
        (t.paragraph.line_spacing != to).then(|| {
            let mut t = t.clone();
            t.paragraph.line_spacing = to;
            t
        })
    })
}

/// The texts in `slots` with their mask on or off.
pub fn set_text_mask(doc: &mut Document, slots: &[Slot], mask: bool) -> Vec<String> {
    change_texts(doc, slots, |t, _| {
        (t.mask != mask).then(|| TextEntity { mask, ..t.clone() })
    })
}

/// The one-part polylines in `slots` closed or opened (docs/adr/0258 §1), in
/// one step “Değiştir”: a closed one's closing edge is straight, its widths
/// from its last edge's end to its first edge's start; an opened one's
/// closing edge goes, with its bulge and widths. Elevations and measures stay
/// with their vertices. What to say: the command's refusal.
pub fn set_polyline_closed(doc: &mut Document, slots: &[Slot], closed: bool) -> Vec<String> {
    let changes: Vec<EntityEdit> = slots
        .iter()
        .filter_map(|&slot| {
            let Some(Entity::Polyline(p)) = doc.get(slot) else {
                return None;
            };
            if p.closed == closed || p.parts.is_some() || p.pts.len() < 2 {
                return None;
            }
            let n = p.pts.len();
            let bulges = p.bulges.clone().map(|mut b| {
                b.resize(n, 0.0);
                b[n - 1] = 0.0;
                b
            });
            let widths = p.widths.clone().map(|mut w| {
                w.resize(n, [0.0, 0.0]);
                w[n - 1] = if closed {
                    [w[n - 2][1], w[0][0]]
                } else {
                    [0.0, 0.0]
                };
                w
            });
            Some(EntityEdit::Update {
                uid: doc.uid(slot)?.to_string(),
                geometry: EntityGeometry::Polyline {
                    pts: p.pts.clone(),
                    bulges,
                    zs: None,
                    ms: None,
                    parts: None,
                    closed,
                    widths,
                },
            })
        })
        .collect();
    write_properties(doc, changes)
}

/// The one-part polylines in `slots` with every edge's start and end width
/// `width`, metres (0: none; docs/adr/0258 §2), in one step “Değiştir”; the
/// command refuses one below 0 and says why.
pub fn set_polyline_width(doc: &mut Document, slots: &[Slot], width: f64) -> Vec<String> {
    let changes: Vec<EntityEdit> = slots
        .iter()
        .filter_map(|&slot| {
            let Some(Entity::Polyline(p)) = doc.get(slot) else {
                return None;
            };
            if p.parts.is_some() {
                return None;
            }
            let n = p.pts.len();
            let edges = if p.closed { n } else { n.saturating_sub(1) };
            let widths: Vec<[f64; 2]> = (0..n)
                .map(|i| {
                    if i < edges {
                        [width, width]
                    } else {
                        [0.0, 0.0]
                    }
                })
                .collect();
            let now = p.widths.clone().unwrap_or_else(|| vec![[0.0, 0.0]; n]);
            if now == widths {
                return None;
            }
            Some(EntityEdit::Update {
                uid: doc.uid(slot)?.to_string(),
                geometry: EntityGeometry::Polyline {
                    pts: p.pts.clone(),
                    bulges: p.bulges.clone(),
                    zs: None,
                    ms: None,
                    parts: None,
                    closed: p.closed,
                    widths: Some(widths),
                },
            })
        })
        .collect();
    write_properties(doc, changes)
}

/// `changes` written as Öznitelikler writes: `cad.entities.edit`'s `properties`, one step “Değiştir”.
fn write_properties(doc: &mut Document, changes: Vec<EntityEdit>) -> Vec<String> {
    if changes.is_empty() {
        return Vec::new();
    }
    let input = EntitiesEdit {
        operation: EditOperation::Properties,
        changes,
        mixed_dimensions: None,
        expected_revision: None,
    };
    said(edit::execute(&mut ExecutionContext::new(doc), input))
}

/// The leaders in `slots`, each changed by `change` (none: it has the value
/// already and is left out), in one step “Değiştir” (Öznitelikler's Kılavuz
/// rows, docs/adr/0146 §7); what to say: the
/// command's refusal.
pub fn change_leaders(
    doc: &mut Document,
    slots: &[Slot],
    change: impl Fn(&LeaderEntity) -> Option<LeaderEntity>,
) -> Vec<String> {
    let changes: Vec<(Slot, Entity)> = slots
        .iter()
        .filter_map(|&slot| match doc.get(slot) {
            Some(Entity::Leader(l)) => Some((slot, Entity::Leader(change(l)?))),
            _ => None,
        })
        .collect();
    set_geometries(doc, &changes)
}

/// The dimensions in `slots`, each changed by `change` (none: it has the
/// value already and is left out), in one step “Değiştir” (Öznitelikler's
/// Ölçü rows, docs/adr/0147 §7); what to say: the
/// command's refusal.
pub fn change_dimensions(
    doc: &mut Document,
    slots: &[Slot],
    change: impl Fn(&DimensionEntity) -> Option<DimensionEntity>,
) -> Vec<String> {
    let changes: Vec<(Slot, Entity)> = slots
        .iter()
        .filter_map(|&slot| match doc.get(slot) {
            Some(Entity::Dimension(d)) => Some((slot, Entity::Dimension(Box::new(change(d)?)))),
            _ => None,
        })
        .collect();
    set_geometries(doc, &changes)
}

/// The contract's alignment as the geometry core names it (the same names).
fn core_align(a: TextAlign) -> Option<kentos_geometry_core::text::TextAlign> {
    kentos_geometry_core::text::TextAlign::from_name(a.name())
}

/// A command's answer as the host says it: nothing but its warnings when it
/// completed, else why not.
/// The texts and tables in `slots` given the project's text style `id`
/// (none: Standart) in one step “Değiştir” (docs/adr/0183 §6, 0184 §6): its
/// face and a text's width factor, the text height when it fixes one
/// (`apply_text_style`); those already in it left out. What to say: the
/// command's refusal.
pub fn apply_text_style(doc: &mut Document, slots: &[Slot], id: Option<&str>) -> Vec<String> {
    let settings = doc.settings();
    let style = id
        .and_then(|id| settings.text_styles.iter().find(|s| s.id == id))
        .cloned();
    let scale = settings.plot_scale;
    let same = |face: &kentos_commands::TextFace| match &style {
        Some(s) => face.text_style.as_deref() == Some(s.id.as_str()),
        None => face.is_plain(),
    };
    let look_of = |face: &kentos_commands::TextFace, width_factor, height| {
        kentos_commands::apply_text_style(
            style.as_ref(),
            &kentos_commands::TextLook {
                face: face.clone(),
                width_factor,
                height,
            },
            scale,
        )
    };
    let changes: Vec<(Slot, Entity)> = slots
        .iter()
        .filter_map(|&slot| match doc.get(slot)? {
            Entity::Text(t) if !same(&t.face) => {
                let look = look_of(&t.face, t.width_factor, t.height);
                let mut t = t.clone();
                t.face = look.face.into();
                t.width_factor = look.width_factor;
                t.height = look.height;
                Some((slot, Entity::Text(t)))
            }
            // A table's cells are drawn at its text height, without a width factor.
            Entity::Table(t) if !same(&t.face) => {
                let look = look_of(&t.face, None, t.height);
                let mut t = t.clone();
                t.face = look.face;
                t.height = look.height;
                Some((slot, Entity::Table(t)))
            }
            _ => None,
        })
        .collect();
    set_geometries(doc, &changes)
}

/// The dimensions in `slots` given the project's dimension style `id`
/// (none: Standart) in one step “Değiştir”: its look and value height
/// (`apply_dimension_style`); those already in it left out.
pub fn apply_dimension_style(doc: &mut Document, slots: &[Slot], id: Option<&str>) -> Vec<String> {
    let settings = doc.settings();
    let style = id
        .and_then(|id| settings.dimension_styles.iter().find(|s| s.id == id))
        .cloned();
    let (look, height) = kentos_commands::apply_dimension_style(
        style.as_ref(),
        settings.plot_scale,
        settings.annotation_mm(kentos_commands::AnnotationKind::Dimension),
    );
    let changes: Vec<(Slot, Entity)> = slots
        .iter()
        .filter_map(|&slot| {
            let Some(Entity::Dimension(d)) = doc.get(slot) else {
                return None;
            };
            let same = match &style {
                Some(s) => d.look.dim_style.as_deref() == Some(s.id.as_str()),
                None => d.look.is_plain(),
            };
            if same {
                return None;
            }
            let mut d = d.clone();
            d.look = look.clone();
            d.height = height;
            Some((slot, Entity::Dimension(d)))
        })
        .collect();
    set_geometries(doc, &changes)
}

/// Stile döndür (docs/adr/0322 §5): the texts and dimensions in `slots` that set fields of their style apart take its
/// values again, their overrides cleared, in one step “Değiştir”; those without overrides left out.
pub fn restore_styles(doc: &mut Document, slots: &[Slot]) -> Vec<String> {
    let settings = doc.settings();
    let scale = settings.plot_scale;
    let changes: Vec<(Slot, Entity)> = slots
        .iter()
        .filter_map(|&slot| match doc.get(slot)? {
            Entity::Text(t) if !t.face.overrides.is_empty() => {
                let style = t
                    .face
                    .text_style
                    .as_ref()
                    .and_then(|id| settings.text_styles.iter().find(|s| &s.id == id))?;
                let look = kentos_commands::apply_text_style(
                    Some(style),
                    &kentos_commands::TextLook {
                        face: t.face.clone().into_inner(),
                        width_factor: t.width_factor,
                        height: t.height,
                    },
                    scale,
                );
                let mut t = t.clone();
                t.face = look.face.into();
                t.width_factor = look.width_factor;
                t.height = look.height;
                Some((slot, Entity::Text(t)))
            }
            Entity::Dimension(d) if !d.look.overrides.is_empty() => {
                let style = d
                    .look
                    .dim_style
                    .as_ref()
                    .and_then(|id| settings.dimension_styles.iter().find(|s| &s.id == id))?;
                let mut d = d.clone();
                d.look = style.look();
                d.height = style.height_at(scale);
                Some((slot, Entity::Dimension(d)))
            }
            _ => None,
        })
        .collect();
    set_geometries(doc, &changes)
}

/// The Turkish names of a text's or a dimension's overrides (docs/adr/0322 §5), in their order.
pub fn override_names(overrides: &[String]) -> Vec<&'static str> {
    overrides
        .iter()
        .map(|n| match n.as_str() {
            "font" => "Yazı tipi",
            "bold" => "Kalın",
            "italic" => "İtalik",
            "oblique" => "Eğiklik",
            "widthFactor" => "Genişlik",
            "height" => "Yükseklik",
            "arrow" => "Uçlar",
            "arrowSize" => "Uç boyu",
            "extOffset" => "Uzatma boşluğu",
            "extBeyond" => "Uzatma aşması",
            "textGap" => "Değerin yüksekliği",
            "textPlace" => "Değerin yeri",
            "decimals" => "Basamak",
            "unit" => "Birim",
            "prefix" => "Önek",
            "suffix" => "Sonek",
            "dimLineColor" => "Çizgi rengi",
            "dimLineWeight" => "Çizgi kalınlığı",
            "dimLineType" => "Çizgi tipi",
            "extColor" => "Uzatma rengi",
            "extWeight" => "Uzatma kalınlığı",
            "extLineType" => "Uzatma tipi",
            "textColor" => "Değer rengi",
            "options" => "Seçenekler",
            _ => "?",
        })
        .collect()
}

pub(crate) fn said<T>(result: CommandResult<T>) -> Vec<String> {
    match result {
        CommandResult::Completed { warnings, .. } => {
            REFUSED.with(|r| *r.borrow_mut() = Some(None));
            warnings.into_iter().map(|w| w.message).collect()
        }
        CommandResult::Failed { error }
        | CommandResult::Conflict { error }
        | CommandResult::NeedsInput { error } => {
            // The bonds in the way stay for the host's card (docs/adr/0797): as a drag's refusal does (ADR 0790 §2).
            if !error.bonds.is_empty() {
                REFUSED.with(|r| *r.borrow_mut() = Some(Some(error.clone())));
            }
            vec![error.message]
        }
        CommandResult::Queued { .. } | CommandResult::Cancelled => Vec::new(),
    }
}

thread_local! {
    /// The last Öznitelikler write the architectural bonds refused, with its bonds; taken by the host after the write.
    static REFUSED: std::cell::RefCell<Option<Option<kentos_commands::CommandError>>> =
        const { std::cell::RefCell::new(None) };
}

/// The bonds' refusal of the last Öznitelikler write (docs/adr/0797), taken once: the host opens its card (ADR 0790
/// §2's “Bağı kaldır”). `Some(None)` when the last write went through, so an open card closes; none when no write ran.
pub fn take_bonds_refused() -> Option<Option<kentos_commands::CommandError>> {
    REFUSED.with(|r| r.borrow_mut().take())
}

/// İlişki ▾'s Serbest bırak (docs/adr/0249 §3): the dimensions in `slots` let every point go through
/// `cad.dimensions.reassociate`, as one step “Ölçüyü yeniden bağla”; those without references left out. What to say:
/// the command's refusal.
pub fn free_dimensions(doc: &mut Document, slots: &[Slot]) -> Vec<String> {
    use kentos_commands::{DimensionPoint, DimensionsReassociate, PointBinding};
    use kentos_native_application::dimensions_reassociate;
    let sets: std::collections::BTreeSet<_> = slots
        .iter()
        .filter_map(|slot| {
            doc.uid(*slot)
                .and_then(|uid| doc.dimension_set_of_item(uid))
                .map(|(set, _)| set.id)
        })
        .collect();
    let inputs: Vec<DimensionsReassociate> = slots
        .iter()
        .filter(|slot| {
            doc.uid(**slot)
                .is_none_or(|uid| doc.dimension_set_of_item(uid).is_none())
        })
        .filter_map(|&slot| match doc.get(slot) {
            Some(Entity::Dimension(d)) => {
                let refs = d.refs.as_ref()?;
                let points = refs
                    .each()
                    .map(|(k, _)| PointBinding {
                        point: match k {
                            "a" => DimensionPoint::A,
                            "b" => DimensionPoint::B,
                            _ => DimensionPoint::C,
                        },
                        to: None,
                    })
                    .collect();
                Some(DimensionsReassociate {
                    uid: doc.uid(slot)?.to_string(),
                    points,
                    expected_revision: None,
                })
            }
            _ => None,
        })
        .collect();
    let group = doc.begin_group(dimensions_reassociate::LABEL);
    let mut out = Vec::new();
    for id in sets {
        // Recipe ownership must be removed explicitly before a source follower can run again.
        let input = kentos_commands::DimensionSetsEditInput {
            id,
            operation: kentos_commands::DimensionSetEdit::Detach,
            expected_revision: None,
        };
        out.extend(said(
            kentos_native_application::dimension_sets_edit::execute(
                &mut ExecutionContext::new(doc),
                input,
            ),
        ));
    }
    for input in inputs {
        out.extend(said(dimensions_reassociate::execute(
            &mut ExecutionContext::new(doc),
            input,
        )));
    }
    doc.end_group(group);
    out
}

/// One `cad.dimensions.edit` on the dimensions at `slots` (docs/adr/0321 §4): Öznitelikler's options, written value,
/// moved value and breaks, and the ribbon's Ölçü aralığı, Ölçüyü kır and Kırmayı kaldır. `make` builds the edit from
/// the dimensions' persistent ids (the first the base for spacing). What to say.
pub fn edit_dimensions(
    doc: &mut Document,
    slots: &[Slot],
    make: impl FnOnce(Vec<String>) -> kentos_commands::DimensionEdit,
) -> Vec<String> {
    use kentos_commands::DimensionsEdit;
    use kentos_native_application::dimensions_edit;
    let uids: Vec<String> = slots
        .iter()
        .filter(|s| matches!(doc.get(**s), Some(Entity::Dimension(_))))
        .filter_map(|s| doc.uid(*s).map(|u| u.to_string()))
        .collect();
    if uids.is_empty() {
        return vec!["Seçimde ölçü yok; önce ölçüleri seçin.".into()];
    }
    let input = DimensionsEdit {
        edit: make(uids),
        expected_revision: None,
    };
    said(dimensions_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    ))
}

/// A wall's width or style changed from Öznitelikler with the line `keep` staying where it is (docs/adr/0771 §2):
/// `cad.walls.edit`'s plan first says what it does round it (the spaces' areas, the openings' depths), then the change
/// is written; what to say: that, and the command's warnings or refusal. With the path kept, as [`edit_wall`].
pub fn edit_wall_kept(
    doc: &mut Document,
    slot: Slot,
    mut change: kentos_commands::WallChange,
    keep: kentos_commands::WallReference,
) -> Vec<String> {
    let resized = change.width.is_some() || change.style.is_some();
    if keep == kentos_commands::WallReference::Path || !resized {
        return edit_wall(doc, slot, change);
    }
    let Some(uid) = doc.uid(slot) else {
        return Vec::new();
    };
    change.keep = Some(keep);
    let input = kentos_commands::WallsEdit {
        uids: vec![uid.to_string()],
        operation: kentos_commands::WallsOperation::Set(change),
        expected_revision: None,
    };
    let mut out = Vec::new();
    if let CommandResult::Completed { output, .. } =
        kentos_native_application::walls_edit::plan(&ExecutionContext::new(doc), &input)
        && let Some(e) = output.effects
    {
        out.extend(effects_words(&e, keep));
    }
    out.extend(said(kentos_native_application::walls_edit::execute(
        &mut ExecutionContext::new(doc),
        input,
    )));
    out
}

/// What a wall change kept at `keep` does round it, in words: each space's area and the openings' depth.
pub fn effects_words(
    e: &kentos_commands::WallEffects,
    keep: kentos_commands::WallReference,
) -> Vec<String> {
    let mut out = Vec::new();
    let n = |x: f64| kentos_num::text::comma(x, 2);
    if e.spaces.is_empty() {
        out.push(format!(
            "{} sabit: hiçbir mahalin alanı değişmedi.",
            keep.label()
        ));
    }
    for s in &e.spaces {
        out.push(format!(
            "{} sabit: mahalin alanı {} → {} m².",
            keep.label(),
            n(s.before),
            n(s.after)
        ));
    }
    if let Some(o) = e.depths.first() {
        out.push(format!(
            "{} açıklığın kasa derinliği {} → {} m.",
            e.depths.len(),
            n(o.before),
            n(o.after)
        ));
    }
    out
}
