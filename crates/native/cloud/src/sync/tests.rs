//! The autosave's rules without a server: what each edit sends, what an
//! answer or a failure does. The same rules against the real server are in
//! apps/api/src/http/native_tests.rs.

use super::*;
use kentos_contracts::{
    AccessSource, DocumentSnapshotV1, FeatureConflict, PointEntity, ProjectAccessView, ProjectInfo,
    ProjectPermission, ProjectRole, ProjectState, ProjectStorage, TenantKind,
};

use crate::open::{Opened, Source};

const SAMPLE: &str = include_str!("../../../../../fixtures/document/v1/sample.json");

pub(super) fn opened(permissions: Vec<ProjectPermission>, state: ProjectState) -> Opened {
    let s = DocumentSnapshotV1::from_json(SAMPLE).unwrap();
    let document = Document::from_snapshot(s.clone()).unwrap();
    let versions = document
        .entities()
        .map(|e| (document.uid(Slot(e.base().id)).unwrap(), "1".to_string()))
        .collect();
    Opened {
        tenant: Uuid::parse_str("0199aaaa-0000-7000-8000-000000000002").unwrap(),
        project: Uuid::parse_str("0199aaaa-0000-7000-8000-000000000001").unwrap(),
        info: ProjectInfo {
            dimension_sets: Vec::new(),
            casework: Vec::new(),
            constraints: Default::default(),
            blocks: Vec::new(),
            sheets: None,
            arrays: Vec::new(),
            id: "0199aaaa-0000-7000-8000-000000000001".into(),
            tenant_id: "0199aaaa-0000-7000-8000-000000000002".into(),
            tenant_name: "Harita Bürosu".into(),
            tenant_kind: TenantKind::Organization,
            access: ProjectAccessView {
                role: ProjectRole::Editor,
                via: AccessSource::Grant,
                permissions,
            },
            state,
            name: s.name,
            settings: s.settings,
            origin: s.origin,
            home_view: s.home_view,
            layers: s.layers,
            active_layer: s.active_layer,
            styles: s.styles,
            meta_version: "4".into(),
            data_revision: "1".into(),
            feature_count: "13".into(),
            event_cursor: "9".into(),
            storage: ProjectStorage::Database,
        },
        document,
        source: Source::Database {
            versions,
            blocks: Vec::new(),
        },
        cut: false,
    }
}

pub(super) fn editor() -> Opened {
    opened(
        vec![
            ProjectPermission::Read,
            ProjectPermission::FeatureWrite,
            ProjectPermission::Edit,
        ],
        ProjectState::Active,
    )
}

pub(super) fn point(x: f64) -> Entity {
    let mut e = DocumentSnapshotV1::from_json(SAMPLE).unwrap().entities[0].clone();
    if let Entity::Point(PointEntity { p, .. }) = &mut e {
        p.x = x;
    }
    e
}

pub(super) fn input(env: &CommandEnvelope) -> ProjectChanges {
    serde_json::from_value(env.input.clone()).unwrap()
}

/// The server's answer: every created or updated object at `revision`.
pub(super) fn committed(env: &CommandEnvelope, revision: u64) -> CommitResult {
    let changes = input(env);
    let mut versions = BTreeMap::new();
    let mut deleted = Vec::new();
    for c in changes.features {
        match c {
            FeatureChange::Create { id, .. }
            | FeatureChange::Update { id, .. }
            | FeatureChange::Edit { id, .. } => {
                versions.insert(id, revision.to_string());
            }
            FeatureChange::Delete { id } => deleted.push(id),
        }
    }
    CommitResult {
        data_revision: revision.to_string(),
        meta_version: if changes.project.is_some() { "5" } else { "4" }.into(),
        versions,
        deleted,
        event_seq: "10".into(),
        replayed: false,
        merged: Vec::new(),
    }
}

// ── Other editors' commits (remote.rs) ─────────────────────────────────────

use kentos_contracts::{EventFeature, EventPage, EventRecord, FeatureOp};

// The tests by topic (plan/bakim.md BK-40).
mod layers_and_parts;
mod receiving;
mod sending;

pub(super) fn event(
    seq: u64,
    request: Option<&str>,
    features: &[(Uuid, FeatureOp)],
    meta: bool,
) -> EventRecord {
    EventRecord {
        blocks: Vec::new(),
        seq: seq.to_string(),
        data_revision: seq.to_string(),
        kind: "project.changes".into(),
        actor: None,
        request_id: request.map(str::to_string),
        features: features
            .iter()
            .map(|(id, op)| EventFeature {
                id: id.to_string(),
                op: *op,
                version: None,
            })
            .collect(),
        meta,
    }
}

pub(super) fn page(events: Vec<EventRecord>) -> EventPage {
    let next = events.last().map_or("9".to_string(), |e| e.seq.clone());
    EventPage { events, next }
}

pub(super) fn record(id: Uuid, version: &str, entity: Entity) -> FeatureRecord {
    FeatureRecord {
        id: id.to_string(),
        version: version.into(),
        entity,
    }
}

fn x_of(doc: &Document, id: Uuid) -> Option<f64> {
    match doc.slot_of(id).and_then(|s| doc.get(s)) {
        Some(Entity::Point(p)) => Some(p.p.x),
        _ => None,
    }
}

// ── Device drafts (draft.rs) ───────────────────────────────────────────────

/// The same project opened again: a fresh sync of what the server has.
pub(super) fn reopened(o: &Opened) -> Opened {
    opened(o.info.access.permissions.clone(), o.info.state)
}

// ── What the server has, for the local copy (base.rs) ─────────────────────

/// The sample's tree without a node (another editor's removal).
fn without(nodes: &[LayerNode], id: &str) -> Vec<LayerNode> {
    nodes
        .iter()
        .filter(|n| n.id != id)
        .map(|n| LayerNode {
            children: without(&n.children, id),
            ..n.clone()
        })
        .collect()
}

// ── Objects waiting for their layer, layers given back (docs/adr/0081) ──

/// Removes the hidden “Çizim” layer here with its objects, unsent (in the
/// sample “Parsel” is the active layer and “Bina” is locked).
fn remove_cizim(o: &mut Opened) -> usize {
    o.document.remove_layer("cizim").unwrap()
}

/// A point on `layer`, as another editor made it.
fn on_layer(layer: &str, x: f64) -> Entity {
    let mut e = point(x);
    e.base_mut().layer_id = layer.into();
    e
}

/// Another editor's commit of `features`, fetched as `records`, taken in.
fn take_commit(
    sync: &mut ProjectSync,
    doc: &mut Document,
    seq: u64,
    features: &[(Uuid, FeatureOp)],
    records: Vec<FeatureRecord>,
) -> Taken {
    let incoming = sync.incoming(&page(vec![event(seq, None, features, false)]));
    sync.take_remote(
        doc,
        incoming,
        Remote {
            records,
            info: None,
            blocks: None,
        },
    )
    .unwrap()
}

/// The waiting objects whose layer the drawing has now, fetched as
/// `records` and taken in (the desktop's `fetch_arrived`).
fn take_arrived(sync: &mut ProjectSync, doc: &mut Document, records: Vec<FeatureRecord>) -> Taken {
    let incoming = Incoming {
        fetch: sync.arrived(doc),
        cursor: sync.cursor().to_owned(),
        ..Incoming::default()
    };
    sync.take_remote(
        doc,
        incoming,
        Remote {
            records,
            info: None,
            blocks: None,
        },
    )
    .unwrap()
}

/// The server's guard refusing a tree that drops a layer still holding
/// objects (docs/adr/0072): the metadata's conflict at `expected`, `actual`.
fn guard(expected: &str, actual: &str) -> ApiFailure {
    ApiFailure::new(
        409,
        "conflict",
        "“Çizim” katmanında hâlâ nesne var (başka biri eklemiş ya da taşımış olabilir); katman silinmedi. Sunucudaki hâli ile sizinkini karşılaştırın.",
    )
    .with_conflicts(vec![FeatureConflict {
        id: PROJECT_KEY.into(),
        reason: ConflictReason::Project,
        expected: Some(expected.into()),
        actual: Some(actual.into()),
        current: None,
    }])
}

/// A block and three inserts of it on the sample's first layer, made one grid array when `array`.
fn arrayed(doc: &mut Document, array: bool) -> kentos_contracts::AssocArray {
    use kentos_contracts::{
        ArrayId, ArrayItem, ArrayLayout, AssocArray, BlockDefinition, BlockId, EntityId,
        InsertEntity, Vec2,
    };
    let layer = point(0.0).base().layer_id.clone();
    let block = BlockDefinition {
        dynamic: None,
        xref: None,
        card: None,
        id: BlockId([7; 16]),
        name: "Dizi 1".into(),
        base: Vec2 { x: 0.0, y: 0.0 },
        entities: vec![point(0.0)],
        units: None,
        attributes: Vec::new(),
        description: None,
    };
    let insert = |x: f64| {
        let mut base = point(0.0).base().clone();
        base.label = None;
        Entity::Insert(InsertEntity {
            arch: Default::default(),
            clipping: None,
            parameters: Default::default(),
            attribute_places: Default::default(),
            base,
            block: block.id,
            p: Vec2 { x, y: 0.0 },
            scale: 1.0,
            y_scale: None,
            rotation: 0.0,
            mirror: false,
            annotative: None,
            z: None,
        })
    };
    doc.transact("İlişkili dizi", |doc| {
        doc.add_block(block.clone()).map_err(|r| r.to_string())?;
        let slots = doc
            .add_many(
                vec![insert(486000.0), insert(486002.0), insert(486004.0)],
                "ekle",
            )
            .map_err(|e| e.to_string())?;
        let made = AssocArray {
            id: ArrayId([9; 16]),
            block: block.id,
            layer_id: layer,
            p: Vec2 {
                x: 486000.0,
                y: 0.0,
            },
            scale: 1.0,
            rotation: 0.0,
            mirror: false,
            layout: ArrayLayout::Grid {
                rows: 1,
                cols: 3,
                dx: 2.0,
                dy: 0.0,
            },
            items: slots
                .iter()
                .map(|s| ArrayItem {
                    uid: Some(EntityId(doc.uid(*s).unwrap().into_bytes())),
                    kept: false,
                })
                .collect(),
        };
        if array {
            doc.add_array(made.clone()).map_err(|r| r.to_string())?;
        }
        Ok::<_, String>(made)
    })
    .unwrap()
}

fn dimension_model() -> kentos_contracts::DocumentSnapshotV2 {
    serde_json::from_str(include_str!(
        "../../../../../fixtures/kcad/v2/dimension-sets.json"
    ))
    .unwrap()
}

fn dimension_opened(model: kentos_contracts::DocumentSnapshotV2) -> Opened {
    let mut o = editor();
    o.document = Document::from_snapshot_v2(model).unwrap();
    o.source = Source::Database {
        versions: o
            .document
            .entities()
            .map(|e| (o.document.uid(Slot(e.base().id)).unwrap(), "1".into()))
            .collect(),
        blocks: Vec::new(),
    };
    o
}
