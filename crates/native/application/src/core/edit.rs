//! `cad.entities.edit` v1 (docs/adr/0047): objects named by their persistent ids given a new geometry, replaced in
//! their place, followed by new objects made from them, or deleted, as one undo step named after the modify tool. The
//! desktop's handler over the native document. It passes the shared cases in
//! `fixtures/commands/v1/cad.entities.edit.json`.
//!
//! The edge, corner and object tools (Ötele, Buda, Uzat, Köşe yuvarla, Pah,
//! Kır, Birleştir, Patlat, Uzat-kısalt, Köşe ekle/sil) and Esnet compute the
//! geometry with the shared core and write it here (TODOS.md CMD-07);
//! nothing is computed in this module. Öznitelikler's geometry rows and the
//! text field over the drawing write the value typed (operation
//! `properties`, docs/adr/0066).
//!
//! The checks, in order (the first that fails answers):
//! 1. at least one change; every change's id lowercase UUID text with
//!    hyphens (in order);
//! 2. every geometry, in order: enough points for its kind, a text that is
//!    not blank, every number finite, a circle's or an arc's radius above
//!    zero, an insert's scale above zero; an `add`'s own line weight;
//! 3. the expected revision (every command's, `checks.rs`);
//! 4. every id names an object of the document (in order);
//! 5. no object changed twice;
//! 6. no object on a locked layer: an edit is written whole or not at all;
//! 7. a new object's own layer (an `add` that gives one): known, a layer,
//!    not locked;
//! 8. every insert's block is the drawing's (docs/adr/0144).

use std::collections::HashSet;

use kentos_commands::{
    AreaPart, CommandError, CommandResult, CommandWarning, EditOperation, EntitiesEdit,
    EntitiesEditPlan, EntitiesEdited, Entity, EntityBase, EntityEdit, EntityGeometry, HatchAssoc,
    RingGeometry, Vec2,
};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::ops::elevation::{Carry, Elevated};
use kentos_geometry_core::ops::widths::Widened;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error, is_blank};
/// The stable codes of the answers (`CommandError.code`, `CommandWarning.code`).
pub use crate::codes;
use crate::elevation;
use crate::geometry::entity_of;
use crate::widths;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "edit/resolved.rs"]
mod resolved;
use resolved::*;
#[path = "edit/geometry_checks.rs"]
mod geometry_checks;
pub(crate) use geometry_checks::*;

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &EntitiesEdit) -> CommandResult<()> {
    if input
        .changes
        .iter()
        .any(|c| matches!(c, EntityEdit::EllipseAxis { .. }))
        && updates_need_settlement(cx.doc, input)
    {
        return match plan(cx, input) {
            CommandResult::Completed { warnings, .. } => CommandResult::Completed {
                output: (),
                warnings,
            },
            CommandResult::Failed { error } => CommandResult::Failed { error },
            CommandResult::Conflict { error } => CommandResult::Conflict { error },
            CommandResult::NeedsInput { error } => CommandResult::NeedsInput { error },
            CommandResult::Cancelled => CommandResult::Cancelled,
            CommandResult::Queued { job_id } => CommandResult::Queued { job_id },
        };
    }
    checks::passed(check(cx.doc, input))
}

/// What execute would write now: the objects as they would be, and the
/// revision to expect for exactly that; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &EntitiesEdit) -> CommandResult<EntitiesEditPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over the document alone: a tool's preview reads it without a
/// context to write through (`cad.entities.offset`, docs/adr/0246).
pub fn plan_in(doc: &Document, input: &EntitiesEdit) -> CommandResult<EntitiesEditPlan> {
    let checked = check(doc, input);
    // A constrained update may reshape the edited object and move other objects. Return that actual settled
    // result, rather than only the raw requested geometry. Add/replace/delete retain their existing plan policy.
    if let Ok(checked) = &checked
        && updates_need_settlement(doc, input)
    {
        let mut copy = doc.reading_copy();
        return settled_update_plan(&mut copy, input, checked).0;
    }
    // The bonds refuse the plan as they refuse execute (docs/adr/0790 §1): a grip's drag shows them.
    if checked.is_ok() {
        let edited = input.changes.iter().filter_map(|c| match c {
            EntityEdit::Update { uid, .. }
            | EntityEdit::EllipseAxis { uid, .. }
            | EntityEdit::Replace { uid, .. } => Some(uid.as_str()),
            _ => None,
        });
        if let Some(error) =
            crate::constraint_follow::bonds_refusal(doc, edited, |cx| execute(cx, input.clone()))
        {
            return CommandResult::Failed { error };
        }
    }
    match checked {
        Ok(checked) => CommandResult::Completed {
            output: EntitiesEditPlan {
                changed: checked.changed.into_iter().map(|c| c.entity).collect(),
                created: checked.created,
                removed: checked.removed.into_iter().map(|(_, uid)| uid).collect(),
                revision: doc.revision().to_string(),
            },
            warnings: checked.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Whether an update-only edit touches a constrained object. The tool uses the same decision to avoid
/// independently drawing unsolved followers on top of a complete settled plan.
pub fn updates_need_settlement(doc: &Document, input: &EntitiesEdit) -> bool {
    // Cutting/rewriting tools run their own outer command and may deliberately drop broken bonds.
    // Keep their existing follow policy; only grip/property updates use this settled preview lane.
    if !matches!(
        input.operation,
        EditOperation::Grip | EditOperation::Properties
    ) {
        return false;
    }
    if !input.changes.iter().all(|c| {
        matches!(
            c,
            EntityEdit::Update { .. } | EntityEdit::EllipseAxis { .. }
        )
    }) {
        return false;
    }
    let uids: HashSet<_> = input
        .changes
        .iter()
        .filter_map(|c| match c {
            EntityEdit::Update { uid, .. } | EntityEdit::EllipseAxis { uid, .. } => {
                Uuid::parse_str(uid).ok()
            }
            _ => None,
        })
        .collect();
    doc.constraints().constraints.iter().any(|c| {
        c.rule
            .elements()
            .iter()
            .any(|r| uids.contains(&Uuid::from_bytes(r.uid.0)))
    })
}

/// Update preview on the tool's reusable reading copy. Every result cancels its temporary group, including
/// journal rows; repeated pointer frames start from the same baseline without cloning the whole drawing again.
pub fn preview_update_in(
    copy: &mut Document,
    input: &EntitiesEdit,
) -> (
    CommandResult<EntitiesEditPlan>,
    kentos_commands::DerivedEntitiesPlan,
) {
    if copy.is_busy() {
        return preview_update_in(&mut copy.reading_copy(), input);
    }
    if !updates_need_settlement(copy, input) {
        return (plan_in(copy, input), Default::default());
    }
    match check(copy, input) {
        Ok(checked) => settled_update_plan(copy, input, &checked),
        Err(stop) => (stop.into(), Default::default()),
    }
}

/// Run the same product command on a reading copy. A group keeps its complete net change report available
/// before cancellation, including constraint followers; neither source history nor source journal is touched.
fn settled_update_plan(
    copy: &mut Document,
    input: &EntitiesEdit,
    checked: &Checked,
) -> (
    CommandResult<EntitiesEditPlan>,
    kentos_commands::DerivedEntitiesPlan,
) {
    let revision = copy.revision().to_string();
    let mut followers = kentos_commands::DerivedEntitiesPlan::default();
    let group = copy.begin_group("Düzenleme önizlemesi");
    let result = execute(&mut ExecutionContext::new(copy), input.clone());
    let planned = match result {
        CommandResult::Completed { warnings, .. } => {
            let report = copy.group_report().unwrap_or_default();
            let changed: Vec<Entity> = checked
                .changed
                .iter()
                .filter_map(|e| copy.get(e.slot).cloned())
                .collect();
            for c in &report.objects {
                if c.changed()
                    && !changed.iter().any(|e| e.base().id == c.slot.0)
                    && let Some(after) = &c.after
                {
                    followers.updated.push((**after).clone());
                }
            }
            followers.added = report
                .objects
                .iter()
                .filter(|c| c.added())
                .filter_map(|c| c.after.as_ref())
                .map(|e| (**e).clone())
                .collect();
            followers.removed = report
                .objects
                .iter()
                .filter(|c| c.removed())
                .map(|c| c.uid.to_string())
                .collect();
            CommandResult::Completed {
                output: EntitiesEditPlan {
                    changed,
                    created: Vec::new(),
                    removed: Vec::new(),
                    revision,
                },
                warnings,
            }
        }
        CommandResult::Failed { error } => CommandResult::Failed { error },
        CommandResult::Conflict { error } => CommandResult::Conflict { error },
        CommandResult::NeedsInput { error } => CommandResult::NeedsInput { error },
        CommandResult::Cancelled => CommandResult::Cancelled,
        CommandResult::Queued { job_id } => CommandResult::Queued { job_id },
    };
    copy.cancel_group(group);
    (planned, followers)
}

/// Checks `input` again and writes it as one undo step named after the
/// tool: into the open transaction or group, if one is. Nothing is written
/// when the document has no slot left for the new objects.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: EntitiesEdit,
) -> CommandResult<EntitiesEdited> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ENTITIES_EDIT,
        kentos_commands::CAD_ENTITIES_EDIT_VERSION,
        input,
        write_execute,
    )
}

/// [`execute`]'s write inside another command's step (the neighbours' corners of a new area, `area_rules.rs`):
/// not journalled again.
pub(crate) fn write_in(
    cx: &mut ExecutionContext<'_>,
    input: EntitiesEdit,
) -> CommandResult<EntitiesEdited> {
    write_execute(cx, input)
}

/// [`execute`]'s write; `call::recorded` runs it as one step of the
/// document, all or nothing, and journals it (docs/adr/0253 §1, §3).
fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: EntitiesEdit,
) -> CommandResult<EntitiesEdited> {
    let checked = match check(cx.doc, &input) {
        Ok(checked) => checked,
        Err(stop) => return stop.into(),
    };
    let label = label(input.operation);
    if !checked.ellipse_axes.is_empty()
        || cx.call.as_ref().is_some_and(|s| !s.ellipse_axes.is_empty())
    {
        let state = cx.call.get_or_insert_with(Default::default);
        state
            .ellipse_axes
            .retain(|(uid, _)| !checked.changed.iter().any(|c| c.uid == uid.to_string()));
        state.ellipse_axes.extend(&checked.ellipse_axes);
    }
    let warnings = checked.warnings;
    let changed_uids: Vec<String> = checked.changed.iter().map(|c| c.uid.clone()).collect();
    let removed_uids: Vec<String> = checked.removed.iter().map(|(_, uid)| uid.clone()).collect();
    let written = cx.doc.transact(label, |doc| {
        let gone: Vec<Slot> = checked.removed.iter().map(|(slot, _)| *slot).collect();
        doc.remove(&gone);
        let changes = checked
            .changed
            .into_iter()
            .map(|c| (c.slot, c.entity))
            .collect();
        doc.update_many(changes, label);
        let slots = doc.add_many(checked.created, label)?;
        let records = lineage_records(doc, &checked.lineage, &changed_uids, &slots, label);
        // The records are made from the edit's own uids: none breaks the rules.
        let _ = doc.note_lineage(&records, label);
        Ok::<_, kentos_domain::SlotsExhausted>(slots)
    });
    let slots = match written {
        Ok(slots) => slots,
        Err(full) => {
            return CommandResult::Failed {
                error: CommandError {
                    code: codes::SLOTS_EXHAUSTED.into(),
                    message: full.to_string(),
                    path: None,
                    revision: None,
                    ..Default::default()
                },
            };
        }
    };
    let doc = &*cx.doc;
    let created = slots
        .iter()
        .filter_map(|slot| doc.uid(*slot))
        .map(|uid| uid.to_string())
        .collect();
    CommandResult::Completed {
        output: EntitiesEdited {
            changed: changed_uids,
            created,
            removed: removed_uids,
            revision: doc.revision().to_string(),
        },
        warnings,
    }
}

/// The undo step's name: the tool's (docs/adr/0047); Öznitelikler's is the document's own “Değiştir”.
pub fn label(operation: EditOperation) -> &'static str {
    match operation {
        EditOperation::Offset => "Ötele",
        EditOperation::Trim => "Buda",
        EditOperation::Extend => "Uzat",
        EditOperation::Fillet => "Köşe yuvarla",
        EditOperation::Chamfer => "Pah",
        EditOperation::Break => "Kır",
        EditOperation::Join => "Birleştir",
        EditOperation::Explode => "Patlat",
        EditOperation::Lengthen => "Uzat-kısalt",
        EditOperation::CurveEdit => "Eğriyi düzenle",
        EditOperation::MatchProperties => "Özellik kopyala",
        EditOperation::VertexAdd => "Köşe ekle",
        EditOperation::VertexRemove => "Köşe sil",
        EditOperation::Stretch => "Esnet",
        // Öznitelikler and the text field over the drawing: the document's own “Değiştir” (docs/adr/0066).
        EditOperation::Properties => "Değiştir",
        // The area tools (docs/adr/0065, 0069).
        EditOperation::AreaUnion => "Alan birleştir",
        EditOperation::AreaIntersect => "Alan kesiştir",
        EditOperation::AreaSubtract => "Alan çıkar",
        EditOperation::AreaSplit => "Alan böl",
        EditOperation::ToArea => "Alana çevir",
        EditOperation::ToPolyline => "Çizgiye çevir",
        // The grips and their menu (docs/adr/0068).
        EditOperation::Grip => "Tutamaçla düzenle",
        EditOperation::StraightEdge => "Düz kenar yap",
        EditOperation::ArcEdge => "Yaya dönüştür",
        // The drawing and editing tools of docs/adr/0140.
        EditOperation::Split => "Parçala",
        EditOperation::Reverse => "Yönü çevir",
        EditOperation::Simplify => "Sadeleştir",
        EditOperation::Cleanup => "Çizimi temizle",
        // Kot ver (docs/adr/0142).
        EditOperation::Elevation => "Kot ver",
        EditOperation::PartsJoin => "Parçaları birleştir",
        EditOperation::PartsSplit => "Parçalara ayır",
        // Okunur yap and Bul ve değiştir (docs/adr/0145).
        EditOperation::Readable => "Okunur yap",
        EditOperation::ReplaceText => "Bul ve değiştir",
        // Topolojik temizlik (docs/adr/0148).
        EditOperation::Topology => "Topolojik temizlik",
        // Kenar eşleme (docs/adr/0159).
        EditOperation::Edgematch => "Kenar eşle",
        // Biçim değiştir, Sürdür and the holes (docs/adr/0173).
        EditOperation::Reshape => "Biçim değiştir",
        EditOperation::Continue => "Sürdür",
        EditOperation::HoleAdd => "Delik ekle",
        EditOperation::HoleRemove => "Deliği sil",
        EditOperation::HoleFill => "Deliği doldur",
        EditOperation::TextStyle => "Yazı stili",
        EditOperation::DimensionStyle => "Ölçü stili",
        // Tabloyu düzenle and Tabloyu güncelle (docs/adr/0184 §6).
        EditOperation::Table => "Tablo",
        EditOperation::TableUpdate => "Tabloyu güncelle",
        EditOperation::EdgeShift => "Paralel kaydır",
        EditOperation::ImageClip => "Resmi kırp",
        // Raster stili and Raster oturt (docs/adr/0204 §9).
        EditOperation::RasterStyle => "Raster stili",
        EditOperation::RasterGeoref => "Raster oturt",
        // Nokta bulutu stili (docs/adr/0207 §10).
        EditOperation::PointCloudStyle => "Nokta bulutu stili",
        EditOperation::PointCloudPlace => "Bulutu konumla",
        // Eğri boyunca yazı (docs/adr/0196 §4).
        EditOperation::TextPath => "Eğriye oturt",
        EditOperation::TextTurn => "Doğrultuya döndür",
        EditOperation::TextStraighten => "Düzleştir",
        EditOperation::RoadJunctions => "Kavşak temizle",
        EditOperation::MedianClose => "Refüj kapat",
        // Topoloji sekmesinin düzeltmeleri (docs/adr/0202 §4).
        EditOperation::TopologyFix => "Topoloji düzelt",
        // Ağ dengelemelerinin Çizime yaz'ı (docs/adr/0203 §8).
        EditOperation::NetworkAdjust => "Yatay ağ dengelemesi",
        EditOperation::LevelAdjust => "Kot ağı dengelemesi",
        // Ölçek ya da genel yükseklik değişince izleyenler (docs/adr/0205 §3).
        EditOperation::AnnotationScale => "Yazı yüksekliklerini uydur",
        // cad.entities.vertex's width (docs/adr/0288).
        EditOperation::EdgeWidth => "Kenar genişliği",
    }
}

/// An object changed in place: its slot, its id and itself as it will be.
struct Changed {
    slot: Slot,
    uid: String,
    entity: Entity,
}

/// What may be written: the objects changed in place, the new ones (slot 0)
/// and the ones to delete, each in the input's order.
struct Checked {
    ellipse_axes: Vec<(kentos_commands::EntityId, u8)>,
    changed: Vec<Changed>,
    created: Vec<Entity>,
    removed: Vec<(Slot, String)>,
    /// That elevations were lost (docs/adr/0142).
    warnings: Vec<CommandWarning>,
    /// What the split and merged pieces came from (docs/adr/0598 §2): each piece with its parents' uids.
    lineage: Vec<(Piece, Vec<String>, kentos_commands::LineageOperation)>,
}

/// The id a change names and the field that holds it: `uid`, or `from` for an `add`.
fn named(change: &EntityEdit) -> (&str, &'static str) {
    match change {
        EntityEdit::Update { uid, .. }
        | EntityEdit::EllipseAxis { uid, .. }
        | EntityEdit::Replace { uid, .. }
        | EntityEdit::Remove { uid } => (uid, "uid"),
        EntityEdit::Add { from, .. } => (from, "from"),
    }
}

fn geometry_of(change: &EntityEdit) -> Option<&EntityGeometry> {
    match change {
        EntityEdit::Update { geometry, .. }
        | EntityEdit::Replace { geometry, .. }
        | EntityEdit::Add { geometry, .. } => Some(geometry),
        EntityEdit::Remove { .. } | EntityEdit::EllipseAxis { .. } => None,
    }
}

/// The checks in the contract's order.
fn check(doc: &Document, input: &EntitiesEdit) -> Result<Checked, Stop> {
    if input
        .changes
        .iter()
        .any(|c| matches!(c, EntityEdit::EllipseAxis { .. }))
    {
        return resolve_axes(doc, input);
    }
    check_resolved(doc, input)
}

fn resolve_axes(doc: &Document, input: &EntitiesEdit) -> Result<Checked, Stop> {
    use kentos_geometry_core::entity::Entity as CoreEntity;
    use kentos_geometry_core::ops::grips::{ellipse_axis_after_grip, move_grip};
    let mut resolved = input.clone();
    let mut axes = Vec::new();
    for (i, c) in resolved.changes.iter_mut().enumerate() {
        let EntityEdit::EllipseAxis { uid, index, at } = c else {
            continue;
        };
        let refuse = |words: &str| {
            Stop::failed(error(
                codes::EDIT_NOT_APPLICABLE,
                words.into(),
                Some(format!("changes[{i}]")),
            ))
        };
        if input.operation != EditOperation::Grip {
            return Err(refuse(
                "Elips eksen tutamacı yalnız grip düzenlemesinde kullanılır.",
            ));
        }
        if !checks::is_uid_text(uid) {
            return Err(Stop::failed(error(
                codes::INVALID_UID,
                "Geçerli bir nesne UUID'si verin.".into(),
                Some(format!("changes[{i}].uid")),
            )));
        }
        checks::point(*at, "Tutamaç hedefi", &format!("changes[{i}].at"))?;
        let uuid = Uuid::parse_str(uid).map_err(|_| refuse("Geçerli bir nesne UUID'si verin."))?;
        let entity = doc.slot_of(uuid).and_then(|s| doc.get(s)).ok_or_else(|| {
            Stop::failed(error(
                codes::ENTITY_NOT_FOUND,
                "Elips çizimde bulunamadı.".into(),
                Some(format!("changes[{i}].uid")),
            ))
        })?;
        let shape = crate::geometry::shape(entity);
        let p = kentos_geometry_core::Vec2::new(at.x, at.y);
        let axis = ellipse_axis_after_grip(&shape,*index,p).ok_or_else(||refuse("Tam elipsin dört ekseninden birini (0..3) ve sıfırdan büyük eksen üreten bir hedef verin."))?;
        let moved = move_grip(&CoreEntity::new(shape), *index as usize + 1, p)
            .ok_or_else(|| refuse("Elipsin ekseni sıfır olamaz."))?;
        let geometry = crate::geometry::edit_geometry(moved.shape)
            .ok_or_else(|| refuse("Elips eksen geometrisi oluşturulamadı."))?;
        axes.push((kentos_commands::EntityId(uuid.into_bytes()), axis));
        *c = EntityEdit::Update {
            uid: uid.clone(),
            geometry,
        };
    }
    let mut checked = check_resolved(doc, &resolved)?;
    checked.ellipse_axes = axes;
    Ok(checked)
}

/// The layer fields' split and merge policies (docs/adr/0419) on what the edit writes: a split object's
/// pieces (those that carry its data) share, empty or default its values; a merge's one piece takes
/// its fields' values from its object and the removed ones, its object first.
fn follow_policies(
    doc: &Document,
    operation: EditOperation,
    checked: &mut Checked,
    pieces: &[(Piece, Slot)],
    gone: &[(Slot, std::collections::BTreeMap<String, String>)],
    before: &std::collections::HashMap<Slot, std::collections::BTreeMap<String, String>>,
) {
    use crate::field_policy::{merge, split};
    let fields_of = |entity: &Entity| {
        doc.layers()
            .get(&entity.base().layer_id)
            .map(|n| n.fields.clone())
            .unwrap_or_default()
    };
    let weight = |entity: &Entity| {
        let shape = crate::geometry::shape(entity);
        kentos_geometry_core::entity::entity_area(&shape)
            .filter(|a| *a > 0.0)
            .or_else(|| kentos_geometry_core::entity::entity_length(&shape))
            .unwrap_or(0.0)
    };
    let entity_at = |checked: &Checked, p: Piece| match p {
        Piece::Changed(i) => checked.changed[i].entity.clone(),
        Piece::Created(i) => checked.created[i].clone(),
    };
    let write = |checked: &mut Checked, p: Piece, name: &str, value: Option<String>| {
        let entity = match p {
            Piece::Changed(i) => &mut checked.changed[i].entity,
            Piece::Created(i) => &mut checked.created[i],
        };
        let attrs = &mut entity.base_mut().attrs;
        match value.filter(|v| !v.is_empty()) {
            Some(v) => {
                attrs.insert(name.to_owned(), v);
            }
            None => {
                attrs.remove(name);
            }
        }
    };
    let splits = matches!(
        operation,
        EditOperation::AreaSplit
            | EditOperation::Split
            | EditOperation::Break
            | EditOperation::PartsSplit
    );
    let merges = matches!(
        operation,
        EditOperation::AreaUnion | EditOperation::Join | EditOperation::PartsJoin
    );
    if splits {
        let mut sources: Vec<Slot> = Vec::new();
        for (_, s) in pieces {
            if !sources.contains(s) {
                sources.push(*s);
            }
        }
        for source in sources {
            let at: Vec<Piece> = pieces
                .iter()
                .filter(|(_, s)| *s == source)
                .map(|(p, _)| *p)
                .collect();
            let (true, Some(attrs)) = (at.len() >= 2, before.get(&source)) else {
                continue;
            };
            let first = entity_at(checked, at[0]);
            let weights: Vec<f64> = at.iter().map(|p| weight(&entity_at(checked, *p))).collect();
            for field in fields_of(&first) {
                let held = attrs.get(&field.name).map(String::as_str);
                let Some(values) = split(&field, held, &weights) else {
                    continue;
                };
                for (p, value) in at.iter().zip(values) {
                    write(checked, *p, &field.name, value);
                }
            }
        }
    }
    if merges && !gone.is_empty() {
        let [(piece, source)] = pieces else {
            return;
        };
        let Some(first) = before.get(source) else {
            return;
        };
        let entity = entity_at(checked, *piece);
        for field in fields_of(&entity) {
            let values: Vec<Option<&str>> = std::iter::once(first)
                .chain(gone.iter().filter(|(s, _)| s != source).map(|(_, a)| a))
                .map(|a| a.get(&field.name).map(String::as_str))
                .collect();
            if let Some(value) = merge(&field, &values) {
                write(checked, *piece, &field.name, value);
            }
        }
    }
}

/// What the edit's pieces came from (docs/adr/0598 §2): a split's pieces other than its object itself have the
/// object as their parent; a merge's object has the others merged into it (and its object, when it is new).
fn lineage_of(
    doc: &Document,
    operation: EditOperation,
    checked: &Checked,
    pieces: &[(Piece, Slot)],
    gone: &[(Slot, std::collections::BTreeMap<String, String>)],
) -> Vec<(Piece, Vec<String>, kentos_commands::LineageOperation)> {
    use kentos_commands::LineageOperation;
    let uid_of = |slot: Slot| doc.uid(slot).map(|u| u.to_string());
    let child_uid = |p: Piece| match p {
        Piece::Changed(i) => Some(checked.changed[i].uid.clone()),
        Piece::Created(_) => None,
    };
    let mut out = Vec::new();
    if matches!(
        operation,
        EditOperation::AreaSplit
            | EditOperation::Split
            | EditOperation::Break
            | EditOperation::PartsSplit
    ) {
        let mut sources: Vec<Slot> = Vec::new();
        for (_, s) in pieces {
            if !sources.contains(s) {
                sources.push(*s);
            }
        }
        for source in sources {
            let at: Vec<Piece> = pieces
                .iter()
                .filter(|(_, s)| *s == source)
                .map(|(p, _)| *p)
                .collect();
            let Some(parent) = uid_of(source).filter(|_| at.len() >= 2) else {
                continue;
            };
            for p in at {
                if child_uid(p).as_deref() != Some(parent.as_str()) {
                    out.push((p, vec![parent.clone()], LineageOperation::Split));
                }
            }
        }
    }
    if matches!(
        operation,
        EditOperation::AreaUnion | EditOperation::Join | EditOperation::PartsJoin
    ) && !gone.is_empty()
        && let [(piece, source)] = pieces
    {
        let child = child_uid(*piece);
        let mut parents: Vec<String> = Vec::new();
        for slot in std::iter::once(*source).chain(gone.iter().map(|(s, _)| *s)) {
            if let Some(u) = uid_of(slot)
                && Some(&u) != child.as_ref()
                && !parents.contains(&u)
            {
                parents.push(u);
            }
        }
        if !parents.is_empty() {
            out.push((*piece, parents, LineageOperation::Merge));
        }
    }
    out
}

/// The records of `plan` once the edit's new pieces have their slots (`created`, in the edit's order).
fn lineage_records(
    doc: &Document,
    plan: &[(Piece, Vec<String>, kentos_commands::LineageOperation)],
    changed: &[String],
    created: &[Slot],
    label: &str,
) -> Vec<kentos_commands::LineageRecord> {
    let id = |text: &str| kentos_commands::EntityId::parse(text);
    plan.iter()
        .filter_map(|(piece, parents, operation)| {
            let child = match piece {
                Piece::Changed(i) => id(changed.get(*i)?)?,
                Piece::Created(i) => id(&doc.uid(*created.get(*i)?)?.to_string())?,
            };
            let parents: Vec<_> = parents
                .iter()
                .filter_map(|p| id(p))
                .filter(|p| *p != child)
                .collect();
            (!parents.is_empty()).then(|| kentos_commands::LineageRecord {
                child,
                parents,
                operation: *operation,
                step: label.to_owned(),
            })
        })
        .collect()
}

/// What a replacement or a new piece takes from its object: the layer, the
/// colour and its own line weight (a trimmed 0.70 mm line stays 0.70 mm,
/// docs/adr/0139), the attributes, the label and the attachments
/// (docs/adr/0225 §1) with `keep_data`; not the symbol (the web's
/// `EdgePickTool.inherit`) nor the labels' pins (they are the object's
/// place's). With `whole` (Kır, Birleştir, Yönü çevir: docs/adr/0296) the
/// symbol and the look (line type, its scale, transparency, drawing order)
/// too. `id` is its slot (0 for a new one).
fn inherited(base: &EntityBase, id: u32, keep_data: bool, whole: bool) -> EntityBase {
    EntityBase {
        look: if whole {
            base.look.clone()
        } else {
            Default::default()
        },
        id,
        layer_id: base.layer_id.clone(),
        color: base.color.clone(),
        attrs: if keep_data {
            base.attrs.clone()
        } else {
            Default::default()
        },
        label: if keep_data { base.label.clone() } else { None },
        symbol: if whole { base.symbol.clone() } else { None },
        line_weight: base.line_weight,
        label_pins: Vec::new(),
        attachments: if keep_data {
            base.attachments.clone()
        } else {
            Vec::new()
        },
    }
}

/// Whether a closed area's ring (or hole) encloses anything: 3 corners, or 2
/// when one of its two edges is an arc (a circle made an area, a lens, a
/// half-disc; docs/adr/0069). −0 is straight; NaN is an arc here and is
/// refused as not finite next.
fn ring_closes(corners: usize, bulges: Option<&[f64]>) -> bool {
    let bulge = |i: usize| bulges.and_then(|b| b.get(i)).copied().unwrap_or(0.0);
    corners >= 3 || (corners == 2 && (bulge(0) != 0.0 || bulge(1) != 0.0))
}

/// Every text's and dimension's style among the geometries is the
/// project's, in order (docs/adr/0183 §9): `unknown_style` at
/// `{list}[i].geometry.textStyle` (`.dimStyle`).
pub(crate) fn check_styles<'a>(
    doc: &Document,
    geometries: impl Iterator<Item = (usize, &'a EntityGeometry)>,
    list: &str,
) -> Result<(), Stop> {
    let settings = doc.settings();
    for (i, g) in geometries {
        // A table's style is the project's too (docs/adr/1127 §3).
        if let EntityGeometry::Table {
            table_style: Some(Some(id)),
            ..
        } = g
            && !settings.table_styles.iter().any(|s| s.id == *id)
        {
            return Err(Stop::failed(error(
                codes::UNKNOWN_STYLE,
                format!(
                    "“{id}” kimlikli tablo stili projede yok: silinmiş ya da başka bir projenin olabilir. Projenin bir tablo stilinin kimliğini verin ya da null ile stili kaldırın (Standart)."
                ),
                Some(format!("{list}[{i}].geometry.tableStyle")),
            )));
        }
        let (id, known, what, field) = match g {
            EntityGeometry::Text { face, .. } | EntityGeometry::Table { face, .. } => {
                match &face.text_style {
                    Some(id) => (
                        id,
                        settings.text_styles.iter().any(|s| s.id == *id),
                        "yazı stili",
                        "textStyle",
                    ),
                    None => continue,
                }
            }
            EntityGeometry::Dimension { look, .. } => match &look.dim_style {
                Some(id) => (
                    id,
                    settings.dimension_styles.iter().any(|s| s.id == *id),
                    "ölçü stili",
                    "dimStyle",
                ),
                None => continue,
            },
            _ => continue,
        };
        if !known {
            return Err(Stop::failed(error(
                codes::UNKNOWN_STYLE,
                format!(
                    "“{id}” kimlikli {what} projede yok: silinmiş ya da başka bir projenin olabilir. Projenin bir {what}nin kimliğini verin ya da alanı kaldırın (Standart)."
                ),
                Some(format!("{list}[{i}].geometry.{field}")),
            )));
        }
    }
    Ok(())
}

/// Whether every number of a picture is finite.
fn image_finite(i: &kentos_commands::ImageFields) -> bool {
    [i.p.x, i.p.y, i.width, i.height, i.rotation]
        .iter()
        .chain(i.opacity.iter())
        .chain(i.z.iter())
        .all(|v| v.is_finite())
        && i.clip
            .iter()
            .flatten()
            .all(|q| q.x.is_finite() && q.y.is_finite())
}

/// Whether every number of a raster is finite: its affine, its opacity and its look's.
pub fn raster_finite(r: &kentos_commands::RasterFields) -> bool {
    let s = &r.style;
    r.affine
        .iter()
        .chain(&r.opacity)
        .chain(&s.min)
        .chain(&s.max)
        .chain(&s.azimuth)
        .chain(&s.altitude)
        .chain(&s.z_factor)
        .chain(&s.nodata)
        .all(|v| v.is_finite())
}

/// Whether every number of a point cloud is finite: its bounds, its files', its opacity and its look's.
pub fn cloud_finite(c: &kentos_commands::PointCloudFields) -> bool {
    let s = &c.style;
    c.bounds
        .iter()
        .chain(c.sources.iter().flat_map(|f| f.bounds.iter()))
        .chain(&c.opacity)
        .chain(&s.min)
        .chain(&s.max)
        .chain(std::iter::once(&s.size))
        .all(|v| v.is_finite())
}

/// Whether the project's library has the LAS, LAZ, COPC or XYZ cloud `id` (docs/adr/0207 §3).
pub fn has_cloud(doc: &Document, id: &str) -> bool {
    doc.styles().items.iter().any(|it| {
        it.get("kind").and_then(|k| k.as_str()) == Some("asset")
            && it.get("id").and_then(|k| k.as_str()) == Some(id)
            && matches!(
                it.get("format").and_then(|k| k.as_str()),
                Some("las" | "laz" | "copc" | "xyz")
            )
    })
}

/// Whether the project's library has the GeoTIFF, PNG, JPEG or NetCDF (docs/adr/0243) raster `id` (docs/adr/0204 §2).
pub fn has_raster(doc: &Document, id: &str) -> bool {
    doc.styles().items.iter().any(|it| {
        it.get("kind").and_then(|k| k.as_str()) == Some("asset")
            && it.get("id").and_then(|k| k.as_str()) == Some(id)
            && matches!(
                it.get("format").and_then(|k| k.as_str()),
                Some("tiff" | "png" | "jpeg" | "netcdf")
            )
    })
}

/// Whether the project's library has the PNG or JPEG image `id` (docs/adr/0192 §2).
pub fn has_picture(doc: &Document, id: &str) -> bool {
    doc.styles().items.iter().any(|it| {
        it.get("kind").and_then(|k| k.as_str()) == Some("asset")
            && it.get("id").and_then(|k| k.as_str()) == Some(id)
            && matches!(
                it.get("format").and_then(|k| k.as_str()),
                Some("png" | "jpeg")
            )
    })
}

/// Every insert among the geometries names a block of the drawing, in
/// order (docs/adr/0144): `unknown_block` at `{list}[i].geometry.block`;
/// every embedded picture an image of the project's library (docs/adr/0192
/// §6): `unknown_asset` at `{list}[i].geometry.asset`.
pub(crate) fn check_blocks<'a>(
    doc: &Document,
    geometries: impl Iterator<Item = (usize, &'a EntityGeometry)>,
    list: &str,
) -> Result<(), Stop> {
    for (i, g) in geometries {
        if let EntityGeometry::PointCloud(cloud) = g
            && let Some((k, asset)) = cloud.sources.iter().enumerate().find_map(|(k, s)| {
                s.asset
                    .as_ref()
                    .filter(|a| !has_cloud(doc, a))
                    .map(|a| (k, a))
            })
        {
            return Err(Stop::failed(error(
                codes::UNKNOWN_ASSET,
                format!(
                    "“{asset}” kimlikli nokta bulutu projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir. Projenin kitaplığındaki bir LAS, LAZ, COPC ya da XYZ bulutunun kimliğini verin."
                ),
                Some(format!("{list}[{i}].geometry.sources[{k}].asset")),
            )));
        }
        if let EntityGeometry::Raster(raster) = g
            && let Some(asset) = &raster.asset
            && !has_raster(doc, asset)
        {
            return Err(Stop::failed(error(
                codes::UNKNOWN_ASSET,
                format!(
                    "“{asset}” kimlikli raster projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir. Projenin kitaplığındaki bir GeoTIFF, PNG, JPEG ya da NetCDF'in kimliğini verin."
                ),
                Some(format!("{list}[{i}].geometry.asset")),
            )));
        }
        if let EntityGeometry::Image(image) = g
            && let Some(asset) = &image.asset
            && !has_picture(doc, asset)
        {
            return Err(Stop::failed(error(
                codes::UNKNOWN_ASSET,
                format!(
                    "“{asset}” kimlikli görüntü projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir. Projenin kitaplığındaki bir PNG ya da JPEG görüntünün kimliğini verin."
                ),
                Some(format!("{list}[{i}].geometry.asset")),
            )));
        }
        if let EntityGeometry::Insert { block, .. } = g
            && doc.block(*block).is_none()
        {
            return Err(Stop::failed(error(
                codes::UNKNOWN_BLOCK,
                format!(
                    "“{block}” kimlikli blok çizimde tanımlı değil: silinmiş ya da başka bir çizimin olabilir. Çizimde tanımlı bir bloğun kimliğini verin."
                ),
                Some(format!("{list}[{i}].geometry.block")),
            )));
        }
    }
    Ok(())
}

/// Whether the geometry carries its Zs (docs/adr/0142, 9407 decision 11): its own list, a hole's, a part's or a
/// part's hole's (docs/adr/0143, 0174), a spline's or a NURBS curve's, a dimension's points' (a block's dimension
/// raised by its insert's plane, decision 19), or a kind's in a plane its plane's (decision 18). A geometry that
/// carries them is written as it is.
fn written(g: &EntityGeometry) -> bool {
    let holes = |h: &Option<Vec<RingGeometry>>| h.iter().flatten().any(|r| r.zs.is_some());
    let parts = |p: &Option<Vec<AreaPart>>| {
        p.iter()
            .flatten()
            .any(|p| p.zs.is_some() || holes(&p.holes))
    };
    match g {
        EntityGeometry::Line { zs, .. } => zs.is_some(),
        EntityGeometry::Polyline { zs, parts: p, .. } => zs.is_some() || parts(p),
        EntityGeometry::Polygon {
            zs,
            holes: h,
            parts: p,
            ..
        } => zs.is_some() || holes(h) || parts(p),
        EntityGeometry::Spline { zs, .. } => zs.is_some(),
        EntityGeometry::Nurbs { zs, fit_zs, .. } => zs.is_some() || fit_zs.is_some(),
        EntityGeometry::Dimension { za, zb, .. } => za.is_some() || zb.is_some(),
        _ => g.plane_z().is_some(),
    }
}

/// Whether a polyline's widths are written with the geometry (docs/adr/0258 §2).
fn written_w(g: &EntityGeometry) -> bool {
    matches!(
        g,
        EntityGeometry::Polyline {
            widths: Some(_),
            ..
        }
    )
}

/// Whether measures are written with the geometry (docs/adr/0224 §2): a
/// line's or a polyline's own or a part's list.
fn written_m(g: &EntityGeometry) -> bool {
    match g {
        EntityGeometry::Line { ms, .. } => ms.is_some(),
        EntityGeometry::Polyline { ms, parts, .. } => {
            ms.is_some() || parts.iter().flatten().any(|p| p.ms.is_some())
        }
        _ => false,
    }
}

/// A geometry's written measures (docs/adr/0224 §2): each list with its
/// vertex count and its path.
fn written_measures(g: &EntityGeometry) -> Vec<(&[Option<f64>], usize, String)> {
    let mut out: Vec<(&[Option<f64>], usize, String)> = Vec::new();
    match g {
        EntityGeometry::Line { ms: Some(ms), .. } => out.push((ms, 2, ".ms".into())),
        EntityGeometry::Polyline { pts, ms, parts, .. } => {
            if let Some(ms) = ms {
                out.push((ms, pts.len(), ".ms".into()));
            }
            for (k, part) in parts.iter().flatten().enumerate() {
                if let Some(ms) = &part.ms {
                    out.push((ms, part.pts.len(), format!(".parts[{k}].ms")));
                }
            }
        }
        _ => {}
    }
    out
}

/// A geometry's written elevations (docs/adr/0142): each list with its
/// vertex count and its path.
fn written_elevations(g: &EntityGeometry) -> Vec<(&[Option<f64>], usize, String)> {
    let mut out: Vec<(&[Option<f64>], usize, String)> = Vec::new();
    match g {
        EntityGeometry::Line { zs: Some(zs), .. } => out.push((zs, 2, ".zs".into())),
        EntityGeometry::Polyline { pts, zs, parts, .. } => {
            if let Some(zs) = zs {
                out.push((zs, pts.len(), ".zs".into()));
            }
            // A multi-part polyline's other parts (docs/adr/0174).
            for (k, part) in parts.iter().flatten().enumerate() {
                if let Some(zs) = &part.zs {
                    out.push((zs, part.pts.len(), format!(".parts[{k}].zs")));
                }
            }
        }
        EntityGeometry::Polygon {
            pts,
            zs,
            holes,
            parts,
            ..
        } => {
            if let Some(zs) = zs {
                out.push((zs, pts.len(), ".zs".into()));
            }
            for (h, ring) in holes.iter().flatten().enumerate() {
                if let Some(zs) = &ring.zs {
                    out.push((zs, ring.pts.len(), format!(".holes[{h}].zs")));
                }
            }
            // A multi-part area's other parts (docs/adr/0143).
            for (k, part) in parts.iter().flatten().enumerate() {
                if let Some(zs) = &part.zs {
                    out.push((zs, part.pts.len(), format!(".parts[{k}].zs")));
                }
                for (h, ring) in part.holes.iter().flatten().enumerate() {
                    if let Some(zs) = &ring.zs {
                        out.push((zs, ring.pts.len(), format!(".parts[{k}].holes[{h}].zs")));
                    }
                }
            }
        }
        EntityGeometry::Spline {
            pts, zs: Some(zs), ..
        } => out.push((zs, pts.len(), ".zs".into())),
        // A NURBS curve's control points' and fit points' (docs/adr/9407 decision 18).
        EntityGeometry::Nurbs {
            ctrl,
            fit,
            zs,
            fit_zs,
            ..
        } => {
            if let Some(zs) = zs {
                out.push((zs, ctrl.len(), ".zs".into()));
            }
            if let Some(zs) = fit_zs {
                out.push((zs, fit.as_ref().map_or(0, Vec::len), ".fitZs".into()));
            }
        }
        _ => {}
    }
    out
}

/// Every number of a geometry is finite.
fn finite(g: &EntityGeometry) -> bool {
    fn pt(p: &Vec2) -> bool {
        p.x.is_finite() && p.y.is_finite()
    }
    fn pts(ps: &[Vec2]) -> bool {
        ps.iter().all(pt)
    }
    fn values(vs: &Option<Vec<f64>>) -> bool {
        vs.iter().flatten().all(|v| v.is_finite())
    }
    fn heights(zs: &Option<Vec<Option<f64>>>) -> bool {
        zs.iter().flatten().flatten().all(|z| z.is_finite())
    }
    // A kind in a plane: its plane's Z (docs/adr/9407 decision 18).
    fn level(z: &Option<f64>) -> bool {
        z.is_none_or(f64::is_finite)
    }
    match g {
        EntityGeometry::Point { p, z, parts } => {
            pt(p)
                && z.is_none_or(f64::is_finite)
                && parts
                    .iter()
                    .flatten()
                    .all(|q| pt(&q.p) && q.z.is_none_or(f64::is_finite))
        }
        EntityGeometry::Line { a, b, zs, ms } => pt(a) && pt(b) && heights(zs) && heights(ms),
        EntityGeometry::Wall(w) => {
            pts(&w.pts) && values(&w.bulges) && w.width.is_finite() && w.offset.is_finite()
        }
        EntityGeometry::Polyline {
            pts: p,
            bulges,
            zs,
            ms,
            parts,
            widths,
            ..
        } => {
            pts(p)
                && values(bulges)
                && heights(zs)
                && heights(ms)
                && widths
                    .iter()
                    .flatten()
                    .all(|[a, b]| a.is_finite() && b.is_finite())
                && parts
                    .iter()
                    .flatten()
                    .all(|q| pts(&q.pts) && values(&q.bulges) && heights(&q.zs) && heights(&q.ms))
        }
        EntityGeometry::Polygon {
            pts: p,
            bulges,
            holes,
            zs,
            parts,
        } => {
            let holes_ok = |holes: &Option<Vec<RingGeometry>>| {
                holes
                    .iter()
                    .flatten()
                    .all(|h| pts(&h.pts) && values(&h.bulges) && heights(&h.zs))
            };
            pts(p)
                && values(bulges)
                && heights(zs)
                && holes_ok(holes)
                && parts.iter().flatten().all(|q| {
                    pts(&q.pts) && values(&q.bulges) && heights(&q.zs) && holes_ok(&q.holes)
                })
        }
        EntityGeometry::Circle { c, r, z } => pt(c) && r.is_finite() && level(z),
        EntityGeometry::Arc { c, r, a0, a1, z } => {
            pt(c) && r.is_finite() && a0.is_finite() && a1.is_finite() && level(z)
        }
        EntityGeometry::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            z,
        } => {
            pt(c) && pt(major) && ratio.is_finite() && t0.is_finite() && t1.is_finite() && level(z)
        }
        EntityGeometry::Spline { pts: p, zs, .. } => pts(p) && heights(zs),
        EntityGeometry::Nurbs {
            ctrl,
            knots,
            weights,
            fit,
            tangents,
            fit_tolerance,
            zs,
            fit_zs,
            ..
        } => {
            pts(ctrl)
                && knots.iter().all(|k| k.is_finite())
                && weights.iter().flatten().all(|w| w.is_finite())
                && fit.as_deref().is_none_or(pts)
                && tangents.iter().flatten().flatten().all(pt)
                && fit_tolerance.is_none_or(f64::is_finite)
                && heights(zs)
                && heights(fit_zs)
        }
        EntityGeometry::Xline { p, dir } | EntityGeometry::Ray { p, dir } => pt(p) && pt(dir),
        EntityGeometry::Text {
            p,
            height,
            rotation,
            width_factor,
            box_width,
            line_spacing,
            face,
            path,
            z,
            ..
        } => {
            pt(p)
                && height.is_finite()
                && rotation.is_finite()
                && width_factor.is_none_or(f64::is_finite)
                && box_width.is_none_or(f64::is_finite)
                && line_spacing.is_none_or(f64::is_finite)
                && face.oblique.is_none_or(f64::is_finite)
                && path
                    .as_ref()
                    .is_none_or(|c| pts(&c.pts) && values(&c.bulges))
                && level(z)
        }
        EntityGeometry::Dimension {
            a,
            b,
            offset,
            height,
            angle,
            c,
            za,
            zb,
            look,
            ..
        } => {
            pt(a)
                && pt(b)
                && offset.is_finite()
                && height.is_finite()
                && angle.is_none_or(f64::is_finite)
                && c.as_ref().is_none_or(pt)
                && za.is_none_or(f64::is_finite)
                && zb.is_none_or(f64::is_finite)
                && [
                    look.arrow_size,
                    look.ext_offset,
                    look.ext_beyond,
                    look.text_gap,
                ]
                .iter()
                .all(|x| x.is_none_or(f64::is_finite))
        }
        EntityGeometry::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            z,
            ..
        } => {
            level(z)
                && pts(ring)
                && holes.iter().flatten().all(|h| pts(h))
                && pattern.angle.is_finite()
                && pattern.spacing.is_finite()
                && pattern.scale.is_none_or(f64::is_finite)
                && pattern
                    .origin
                    .is_none_or(|o| o.x.is_finite() && o.y.is_finite())
                && pattern.lines.iter().flatten().all(|l| {
                    [l.angle, l.origin[0], l.origin[1], l.offset[0], l.offset[1]]
                        .iter()
                        .chain(&l.dashes)
                        .all(|v| v.is_finite())
                })
                && assoc.as_ref().is_none_or(|a| pt(&a.seed))
        }
        EntityGeometry::Insert {
            p,
            scale,
            y_scale,
            rotation,
            z,
            ..
        } => {
            pt(p)
                && scale.is_finite()
                && y_scale.is_none_or(f64::is_finite)
                && rotation.is_finite()
                && level(z)
        }
        EntityGeometry::Table {
            p,
            rotation,
            height,
            rows,
            columns,
            frame,
            face,
            z,
            ..
        } => {
            pt(p)
                && rotation.is_finite()
                && height.is_finite()
                && rows.iter().chain(columns).all(|x| x.is_finite())
                && frame.is_none_or(f64::is_finite)
                && face.oblique.is_none_or(f64::is_finite)
                && level(z)
        }
        EntityGeometry::Leader {
            pts: p,
            height,
            rotation,
            z,
            ..
        } => pts(p) && height.is_finite() && rotation.is_finite() && level(z),
        EntityGeometry::Image(image) => image_finite(image),
        EntityGeometry::Raster(raster) => raster_finite(raster),
        EntityGeometry::PointCloud(cloud) => cloud_finite(cloud),
    }
}
