//! Read-only derived geometry for an explicit paper viewport; all records retain original model slots.
use kentos_commands::{CommandError, Entity, SheetModelScope};
use kentos_domain::Document;
use kentos_geometry_core::{Vec2, entity::Shape, store::Store};
pub use kentos_sheet::model_scope::Viewport;

pub fn resolve(doc: &Document, scope: &SheetModelScope) -> Result<Viewport, Box<CommandError>> {
    let fail = |code: &str, message: String| {
        Box::new(CommandError {
            code: code.to_owned(),
            message,
            path: Some("modelScope".into()),
            ..CommandError::default()
        })
    };
    let kept = doc
        .sheets()
        .ok_or_else(|| fail("scope_mismatch", "Projede pafta kitabı yok.".into()))?;
    let (book, _) =
        kentos_sheet::project::read_project_sheets(kept).map_err(|e| fail(&e.code, e.message))?;
    Viewport::resolve_with_views(
        &book,
        &scope.sheet,
        &scope.item,
        &doc.settings().drawn_views(),
    )
    .map_err(|e| fail(&e.code, e.message))
}

pub fn entity_at(entity: &Entity, scale: Option<f64>) -> Option<std::borrow::Cow<'_, Entity>> {
    use kentos_commands::annotative::{AtScale, at_scale};
    match scale.map(|s| at_scale(entity, s)) {
        Some(AtScale::Hidden) => None,
        Some(AtScale::Drawn(e)) => Some(std::borrow::Cow::Owned(*e)),
        _ => Some(std::borrow::Cow::Borrowed(entity)),
    }
}

/// `entity` as the store records it at `scale`: a table as its table style draws it (docs/adr/1126 §3, 1127 §1), from the
/// project's `settings`.
pub fn record_at<'a>(
    entity: &'a Entity,
    scale: Option<f64>,
    settings: &kentos_commands::ProjectSettings,
) -> Option<(f64, &'a str, bool, Shape)> {
    let base = entity.base();
    let represented = entity_at(entity, scale)?;
    let shape = match represented.as_ref() {
        Entity::Table(t) if t.table_style.is_some() => crate::geometry::styled_table(t, settings),
        Entity::Roof(r) => crate::geometry::roof_shape(r, settings),
        e => crate::geometry::shape(e),
    };
    Some((
        f64::from(base.id),
        base.layer_id.as_str(),
        base.label.as_deref().is_some_and(|s| !s.is_empty()),
        shape,
    ))
}

pub fn visible_layers(doc: &Document, scope: &Viewport) -> std::collections::HashSet<String> {
    kentos_sheet::layers::viewport_layers(
        doc.layers().nodes(),
        &doc.settings().layer_states,
        &scope.layers,
        &scope.layer_overrides,
    )
    .into_iter()
    .map(|n| n.id.clone())
    .collect()
}

/// Cache the original ids within the viewport's boundary from the spatial tree; no scan or source clone on each
/// pointer.
pub fn apply_boundary(store: &mut Store, scope: &Viewport) {
    let ring = scope
        .model_boundary()
        .into_iter()
        .map(|p| Vec2::new(p[0], p[1]))
        .collect::<Vec<_>>();
    // Whatever the view hides or draws faint now (docs/adr/0716): the viewport's level may change without the boundary.
    let inside = store.touching_ring(&ring);
    store.set_scope_visible(Some(inside));
}

/// The walls and openings the phase view `view` hides (docs/adr/8039 §2): they join no wall and cut none, as a design
/// option not shown (docs/adr/0788 §4), so a phase's plan draws its walls as they stand in it: a new door cut into an
/// existing wall leaves the existing plan's wall whole, a window closed up leaves the new plan's wall whole, a wall
/// pulled down takes its corners with it.
pub fn phase_out(doc: &Document, view: kentos_commands::PhaseView) -> Vec<f64> {
    if view == kentos_commands::PhaseView::All {
        return Vec::new();
    }
    let by_uid = |u: &str| {
        kentos_domain::Uuid::parse_str(u)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .and_then(|s| doc.get(s))
    };
    doc.entities()
        .filter(|e| matches!(e, Entity::Wall(_) | Entity::Opening(_)))
        .filter(|e| e.look_in(view, by_uid) == kentos_commands::PhaseLook::Hidden)
        .map(|e| f64::from(e.base().id))
        .collect()
}

/// The paper source's hidden construction phases and non-plotting PDF underlays are not pick/snap targets.
pub fn hidden_entities(doc: &Document) -> Vec<f64> {
    let view = doc
        .settings()
        .arch
        .as_ref()
        .and_then(|a| a.phase_view)
        .unwrap_or_default();
    let by_uid = |u: &str| {
        kentos_domain::Uuid::parse_str(u)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .and_then(|s| doc.get(s))
    };
    let no_plot: std::collections::HashSet<_> = doc
        .blocks()
        .iter()
        .filter(|b| {
            b.xref
                .as_ref()
                .and_then(|x| x.underlay.as_ref())
                .is_some_and(|u| !u.plot)
        })
        .map(|b| b.id)
        .collect();
    // The design options not shown (docs/adr/0788 §4): each set's primary is.
    let options = doc.option_out();
    doc.entities()
        .filter(|e| {
            e.look_in(view, by_uid) == kentos_commands::PhaseLook::Hidden
                || matches!(e,Entity::Insert(i) if no_plot.contains(&i.block))
                || options.contains(&kentos_domain::Slot(e.base().id))
        })
        .map(|e| f64::from(e.base().id))
        .collect()
}
