//! The open drawing: a native document (`kentos_domain::Document`,
//! docs/adr/0020) and the file it came from.
//!
//! Opening tells the file's kind by its content (docs/specs/kcad-v2.md §8):
//! a `.kcad` v2 (binary, `kentos-kcad`) opens with every object's persistent
//! id; a v1 (JSON, `DocumentSnapshotV1`) opens with ids derived from its
//! content (docs/adr/0014) and is kept read-only: Save asks where to write the
//! v2 file and never replaces the v1 original by itself (docs/adr/0025).
//! Saving writes v2 as the web does, so the desktop reads what the web saves
//! and the other way round. Every change goes through the document, with the
//! web's rules: undo, the dirty flag and the saved revision.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use kentos_commands::{
    DocumentSnapshotV1, DocumentSnapshotV2, LayerNode, LayerNodeType, ProjectInfo,
    ProjectPermission, ProjectSettings, ProjectState, ProjectStorage,
};
use kentos_domain::Uuid;

/// Where a drawing lives (docs/adr/0041).
#[derive(Debug, Clone, Default)]
pub enum Source {
    /// On this computer: its file is [`Document::path`], if it has one.
    #[default]
    Local,
    /// A cloud project; saving goes to the server.
    Cloud(Box<CloudSource>),
    /// A project kept in a data source with its data (docs/adr/9107); saving writes it there again.
    Stored(Box<StoredSource>),
    /// A project made of a GeoPackage's tables and kept nowhere yet (docs/adr/9122): opening wrote nothing into the
    /// file. Kaydet offers to keep it there, under this name, and shows where before it writes.
    Offered(Box<StoredSource>),
}

/// A project kept in a GeoPackage file or a PostgreSQL schema (docs/adr/9107).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSource {
    /// The source: a GeoPackage's path, a database's `postgresql://user@host:port/db` (no password).
    pub address: String,
    /// A database's schema; none for a file.
    pub schema: Option<String>,
    /// The project's name there.
    pub name: String,
}

impl StoredSource {
    /// A GeoPackage's file: where its layers' relative paths start from; none for a database.
    pub fn file(&self) -> Option<PathBuf> {
        (!self.address.starts_with("postgres"))
            .then(|| PathBuf::from(self.address.strip_prefix("gpkg:").unwrap_or(&self.address)))
    }

    /// Where it is kept, as the interface says it: “sivas.gpkg”, “kentos_veri › public”.
    pub fn place(&self) -> String {
        match self.file() {
            Some(f) => f.file_name().map_or_else(
                || self.address.clone(),
                |n| n.to_string_lossy().into_owned(),
            ),
            None => {
                let db = self.address.rsplit('/').next().unwrap_or(&self.address);
                let db = db.split('?').next().unwrap_or(db);
                format!("{db} › {}", self.schema.as_deref().unwrap_or("public"))
            }
        }
    }
}

/// The cloud project a drawing is.
#[derive(Debug, Clone)]
pub struct CloudSource {
    pub tenant: Uuid,
    pub project: Uuid,
    /// The project as the server gave it when it was opened: its name,
    /// workspace, this account's access and how it is kept.
    pub info: ProjectInfo,
    /// Its workspace as the interface names it (an organisation, “Kişisel”).
    pub workspace: String,
    /// A file project's revision the drawing stands on: a save is based on
    /// it. None for a database project and before a file project's first save.
    pub revision: Option<kentos_cloud::Revision>,
    /// The revision came cut for this account: fields the forms keep from copies and particulars it may not read
    /// are out. It is read-only: a save from it would drop them from the project.
    pub cut: bool,
}

impl CloudSource {
    pub fn storage(&self) -> ProjectStorage {
        self.info.storage
    }

    /// Archived: read-only until it is unarchived and opened again (docs/adr/0028).
    pub fn archived(&self) -> bool {
        self.info.state == ProjectState::Archived
    }

    /// Whether this account may change its objects (a file project: save revisions).
    pub fn can_write(&self) -> bool {
        !self.archived()
            && !self.cut
            && self
                .info
                .access
                .permissions
                .contains(&ProjectPermission::FeatureWrite)
    }
}

/// A drawing and where it came from.
#[derive(Debug, Clone)]
pub struct Document {
    /// What the drawing holds and every change to it.
    pub model: kentos_domain::Document,
    /// The local file it came from or was saved to; none for a cloud project.
    pub path: Option<PathBuf>,
    /// On this computer, or a cloud project.
    pub source: Source,
    /// Which opened drawing this is, unique while the program runs: a save
    /// that finishes after another drawing was opened applies to its own
    /// drawing only (CLAUDE.md §21.2).
    pub session: u64,
    /// Opened from a `.kcad` v1 file: Save asks where to write the v2 file
    /// instead of replacing the old one (docs/adr/0025).
    pub legacy: bool,
    /// Its file as this drawing last read or wrote it (its time and size): a save over a file that changed since
    /// (another tab, another program) is refused rather than losing that work.
    pub disk: Option<DiskStamp>,
    /// Its project's pending data edits as kept on this device beside its place (data_journal.rs, docs/adr/9111 §3).
    pub kept: Option<crate::data_journal::Kept>,
}

/// A file's last change and size.
pub type DiskStamp = (std::time::SystemTime, u64);

/// The file at `path` as it is now; none when it cannot be read (gone, no access).
pub fn disk_stamp(path: &Path) -> Option<DiskStamp> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

fn session() -> u64 {
    static OPENED: AtomicU64 = AtomicU64::new(0);
    OPENED.fetch_add(1, Ordering::Relaxed) + 1
}

impl Document {
    /// A drawing from a v1 snapshot; refused when the document cannot hold it
    /// (a repeated object id, an object on a layer the file does not have).
    /// With a path it came from a v1 file, which Save does not write over.
    pub fn new(snapshot: DocumentSnapshotV1, path: Option<PathBuf>) -> Result<Self, String> {
        Ok(Self {
            model: kentos_domain::Document::from_snapshot(snapshot)?,
            legacy: path.is_some(),
            path,
            source: Source::Local,
            session: session(),
            disk: None,
            kept: None,
        })
    }

    /// A drawing from a v2 snapshot, every object with the id the file gave it.
    pub fn from_v2(snapshot: DocumentSnapshotV2, path: Option<PathBuf>) -> Result<Self, String> {
        Ok(Self {
            model: kentos_domain::Document::from_snapshot_v2(snapshot)?,
            legacy: false,
            path,
            source: Source::Local,
            session: session(),
            disk: None,
            kept: None,
        })
    }

    /// Reads a `.kcad` file, v2 or v1, whatever its name says, at once (the
    /// app opens in stages, opening.rs); anything else is refused with the reason.
    pub fn read(path: &Path) -> Result<Self, String> {
        crate::opening::read(path, &AtomicBool::new(false), &mut |_| {})?
            .ok_or_else(|| format!("{}: açılış durduruldu.", path.display()))
    }

    /// A drawing of its own from a model: a state of another drawing's history, shown and never written
    /// (docs/adr/0576 §3). On no file.
    pub fn of_model(model: kentos_domain::Document) -> Self {
        Self {
            model,
            path: None,
            source: Source::Local,
            session: session(),
            legacy: false,
            disk: None,
            kept: None,
        }
    }

    /// A cloud project just read from the server (docs/adr/0041): clean,
    /// without a file, a new opening.
    pub fn cloud(model: kentos_domain::Document, source: CloudSource) -> Self {
        Self {
            model,
            path: None,
            source: Source::Cloud(Box::new(source)),
            session: session(),
            legacy: false,
            disk: None,
            kept: None,
        }
    }

    /// A save of `revision` to `path` finished: the drawing is clean unless it
    /// changed meanwhile (CLAUDE.md §4.8), and it lives in a v2 file now: a
    /// cloud project saved to a file is a local drawing from then on.
    pub fn saved(&mut self, path: PathBuf, revision: u64) {
        self.disk = disk_stamp(&path);
        self.path = Some(path);
        self.legacy = false;
        self.source = Source::Local;
        self.model.mark_saved(revision);
    }

    /// Written into a data source (docs/adr/9107): it is that project now, and has no file of its own.
    pub fn stored(&mut self, at: StoredSource, revision: u64) {
        self.disk = None;
        self.path = None;
        self.legacy = false;
        self.source = Source::Stored(Box::new(at));
        self.model.mark_saved(revision);
    }

    /// The data source it is kept in, if it is kept in one.
    pub fn stored_source(&self) -> Option<&StoredSource> {
        match &self.source {
            Source::Stored(s) => Some(s),
            _ => None,
        }
    }

    /// The GeoPackage it was made of and the name Kaydet offers to keep it under there (docs/adr/9122); none once it
    /// is kept somewhere.
    pub fn offered_source(&self) -> Option<&StoredSource> {
        match &self.source {
            Source::Offered(s) => Some(s),
            _ => None,
        }
    }

    /// Why saving over its own file would lose another's work: the file changed since this drawing read or wrote it.
    pub fn changed_on_disk(&self) -> Option<String> {
        let path = self.path.as_ref()?;
        let (Some(was), Some(now)) = (self.disk, disk_stamp(path)) else {
            return None;
        };
        (was != now).then(|| {
            format!(
                "“{}” bu çizim açıldıktan sonra diskte değişti (başka bir sekme ya da program kaydetti). Üzerine yazmak o kaydı silerdi: Farklı kaydet ile başka bir dosyaya yazın ya da dosyayı yeniden açın.",
                path.display()
            )
        })
    }

    /// The cloud project this drawing is, if it is one.
    pub fn cloud_source(&self) -> Option<&CloudSource> {
        match &self.source {
            Source::Cloud(c) => Some(c),
            Source::Local | Source::Stored(_) | Source::Offered(_) => None,
        }
    }

    pub fn cloud_source_mut(&mut self) -> Option<&mut CloudSource> {
        match &mut self.source {
            Source::Cloud(c) => Some(c),
            Source::Local | Source::Stored(_) | Source::Offered(_) => None,
        }
    }

    /// A cloud project kept object by object: its changes go as they happen.
    pub fn is_database(&self) -> bool {
        self.cloud_source()
            .is_some_and(|c| c.storage() == ProjectStorage::Database)
    }

    pub fn name(&self) -> &str {
        self.model.name()
    }

    pub fn file_name(&self) -> Option<std::borrow::Cow<'_, str>> {
        self.path
            .as_deref()?
            .file_name()
            .map(|name| name.to_string_lossy())
    }

    /// The project's name as the inspector and the opening's words say it: its own, but a file of an older KentOS
    /// whose project kept a new project's name is called by its file (docs/adr/9138).
    pub(crate) fn shown_name(&self) -> std::borrow::Cow<'_, str> {
        let stem = self
            .path
            .as_deref()
            .and_then(std::path::Path::file_stem)
            .map(|s| s.to_string_lossy());
        match stem {
            Some(stem)
                if self.name() == kentos_project::new_project::NEW_PROJECT_NAME
                    && !stem.trim().is_empty() =>
            {
                stem
            }
            _ => std::borrow::Cow::Borrowed(self.name()),
        }
    }

    pub(crate) fn display_name(&self) -> std::borrow::Cow<'_, str> {
        self.file_name()
            .unwrap_or_else(|| std::borrow::Cow::Borrowed(self.name()))
    }

    /// Whether the drawing has changes no save has written.
    pub fn dirty(&self) -> bool {
        self.model.is_dirty()
    }

    pub fn entity_count(&self) -> usize {
        self.model.len()
    }

    /// The top of the layer tree.
    pub fn layers(&self) -> &[LayerNode] {
        self.model.layers().nodes()
    }

    pub fn settings(&self) -> &ProjectSettings {
        self.model.settings()
    }

    pub fn count(&self, layer: &str) -> usize {
        self.model.count(layer)
    }

    /// Objects under a layer or group, its children included.
    pub fn count_below(&self, node: &LayerNode) -> usize {
        match node.kind {
            LayerNodeType::Layer => self.count(&node.id),
            LayerNodeType::Group => node.children.iter().map(|c| self.count_below(c)).sum(),
        }
    }

    pub fn layer_count(&self) -> usize {
        self.model.layers().leaves().len()
    }

    pub fn find(&self, id: &str) -> Option<&LayerNode> {
        self.model.layers().get(id)
    }
}

/// Writes a drawing as a `.kcad` v2 file, as the web does (TODOS.md FILE-16):
/// the bytes are read back to the same drawing before anything touches the
/// disk (`encode_verified`); they go to a new temporary file beside the
/// target, which is flushed to the disk and read back, and only then renamed
/// over the target in one step. A save that fails anywhere leaves the
/// previous file as it was and removes the temporary one. At once; the app
/// saves off its UI thread with a panel and a stop (saving.rs); tests and
/// measurements write with this.
#[cfg(any(test, feature = "testing"))]
pub fn write(snapshot: &DocumentSnapshotV2, path: &Path) -> Result<(), String> {
    use crate::saving::{self, SaveError};
    saving::write_watched(
        snapshot,
        path,
        &AtomicBool::new(false),
        &mut |_| {},
        &saving::Faults::NONE,
    )
    .map_err(|e| match e {
        SaveError::Failed(why) => why,
        SaveError::Stopped => format!("{}: kayıt durduruldu.", path.display()),
    })
}

/// A command's refusal: its error, when it wrote nothing.
pub fn refusal<T>(
    result: kentos_commands::CommandResult<T>,
) -> Option<kentos_commands::CommandError> {
    match result {
        kentos_commands::CommandResult::Failed { error }
        | kentos_commands::CommandResult::Conflict { error }
        | kentos_commands::CommandResult::NeedsInput { error } => Some(error),
        _ => None,
    }
}

/// Runs `write` as one undo step named `label`; a refusal is rolled back and returned.
pub fn in_step(
    doc: &mut kentos_domain::Document,
    label: &str,
    write: impl FnOnce(&mut kentos_domain::Document) -> Option<String>,
) -> Option<String> {
    doc.transact(label, |doc| match write(doc) {
        Some(refused) => Err(refused),
        None => Ok(()),
    })
    .err()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = include_str!("../../../../fixtures/document/v1/sample.json");
    const KCAD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/kcad/v2/");

    /// A fresh directory under the system's temporary one; never the user's files.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("kentos-desktop-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temporary directory");
        dir
    }

    fn uids(doc: &Document) -> Vec<kentos_domain::Uuid> {
        doc.model
            .entities()
            .map(|e| {
                doc.model
                    .uid(kentos_domain::Slot(e.base().id))
                    .expect("an id")
            })
            .collect()
    }

    // ── TODOS.md §9 acceptance: the desktop's part of the exchange with the web ──

    /// The persistent id the web gave its new point.
    const NEW_POINT: &str = "0192f5a0-7c3e-7000-8000-00000000e001";

    fn decode_fixture(name: &str) -> DocumentSnapshotV2 {
        let bytes = std::fs::read(format!("{KCAD}{name}")).expect("fixture");
        kentos_kcad::decode(&bytes).expect("reads")
    }

    /// A drawing as JSON without the objects' slots, which a file does not keep: equal means bit for bit.
    fn without_slots(doc: &DocumentSnapshotV2) -> serde_json::Value {
        let mut v = serde_json::to_value(doc).expect("serializes");
        for e in v["entities"].as_array_mut().expect("entities") {
            e.as_object_mut().expect("an object").remove("id");
        }
        v
    }

    fn index_of(s: &DocumentSnapshotV2, kind: &str) -> usize {
        s.entities
            .iter()
            .position(|e| e.kind() == kind)
            .expect("the kind")
    }

    fn layer_mut<'a>(nodes: &'a mut [LayerNode], id: &str) -> Option<&'a mut LayerNode> {
        for n in nodes {
            if n.id == id {
                return Some(n);
            }
            if let Some(found) = layer_mut(&mut n.children, id) {
                return Some(found);
            }
        }
        None
    }

    fn remove_at(s: &mut DocumentSnapshotV2, i: usize) {
        s.entities.remove(i);
        s.uids.remove(i);
    }

    /// The web's edits, applied by hand to the drawing before them: what the web must have saved.
    fn web_edits(mut s: DocumentSnapshotV2) -> DocumentSnapshotV2 {
        use kentos_commands::{Entity, EntityBase, EntityId, PointEntity, Vec2};
        let i = index_of(&s, "point");
        if let Entity::Point(p) = &mut s.entities[i] {
            p.base.attrs = [("Ad".to_owned(), "P1-web".to_owned())].into();
        }
        let i = index_of(&s, "line");
        if let Entity::Line(l) = &mut s.entities[i] {
            l.b.x += 1.5;
        }
        let i = index_of(&s, "ellipse");
        remove_at(&mut s, i);
        s.entities.push(Entity::Point(PointEntity {
            base: EntityBase {
                look: Default::default(),
                id: 0,
                layer_id: "cizim".into(),
                color: None,
                attrs: [("Ad".to_owned(), "P2-web".to_owned())].into(),
                label: None,
                symbol: None,
                line_weight: None,
                label_pins: Vec::new(),
                attachments: Vec::new(),
            },
            p: Vec2 {
                x: 486_520.125,
                y: 4_420_195.75,
            },
            z: None,
            parts: None,
        }));
        s.uids.push(EntityId::parse(NEW_POINT).expect("a UUID"));
        if let Some(n) = layer_mut(&mut s.layers, "bina") {
            n.locked = false;
        }
        s
    }

    /// The desktop's edits, applied by hand: what the desktop must have saved.
    fn desktop_edits(mut s: DocumentSnapshotV2) -> DocumentSnapshotV2 {
        use kentos_commands::Entity;
        let i = index_of(&s, "polygon");
        if let Entity::Polygon(p) = &mut s.entities[i] {
            p.base.attrs.insert("Nitelik".into(), "Arsa".into());
        }
        let i = index_of(&s, "text");
        remove_at(&mut s, i);
        if let Some(n) = layer_mut(&mut s.layers, "cizim") {
            n.visible = true;
        }
        s
    }

    /// The desktop opens what the web saved of the desktop's drawing
    /// (`exchange/web-edited.kcad`), finds the web's edits and nothing else
    /// changed, edits it and saves it: `exchange/desktop-edited.kcad`, which the
    /// web reads back. `KENTOS_WRITE_EXCHANGE=1` writes that file instead of
    /// comparing it.
    #[test]
    fn the_desktop_reads_the_webs_edits_without_loss_and_saves_its_own() {
        use kentos_commands::Entity;
        let dir = scratch("exchange");
        let from_web = dir.join("web-edited.kcad");
        std::fs::copy(format!("{KCAD}exchange/web-edited.kcad"), &from_web).expect("copies");
        let mut doc = Document::read(&from_web).expect("the web's file reads");
        assert!(!doc.legacy);
        let want = web_edits(decode_fixture("migrated.kcad"));
        assert_eq!(
            without_slots(&doc.model.to_snapshot_v2()),
            without_slots(&want)
        );

        let snapshot = doc.model.to_snapshot_v2();
        let slot = |kind: &str| {
            kentos_domain::Slot(snapshot.entities[index_of(&snapshot, kind)].base().id)
        };
        let parcel = slot("polygon");
        let mut polygon = doc.model.get(parcel).cloned().expect("the parcel");
        if let Entity::Polygon(p) = &mut polygon {
            p.base.attrs.insert("Nitelik".into(), "Arsa".into());
        }
        assert!(doc.model.update(parcel, polygon));
        assert_eq!(doc.model.remove(&[slot("text")]), 1);
        doc.model.toggle_layer_visible("cizim");

        let out = dir.join("desktop-edited.kcad");
        write(&doc.model.to_snapshot_v2(), &out).expect("writes");
        let bytes = std::fs::read(&out).expect("written");
        let back = kentos_kcad::decode(&bytes).expect("reads back");
        assert_eq!(
            without_slots(&back),
            without_slots(&desktop_edits(decode_fixture("exchange/web-edited.kcad")))
        );
        let committed = format!("{KCAD}exchange/desktop-edited.kcad");
        if std::env::var_os("KENTOS_WRITE_EXCHANGE").is_some() {
            std::fs::write(&committed, &bytes).expect("writes the fixture");
        }
        assert!(bytes == std::fs::read(&committed).expect("fixture"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_web_v1_file_opens_read_only_and_saves_as_the_reference_v2() {
        let dir = scratch("v1");
        let old = dir.join("örnek.kcad");
        std::fs::write(&old, DEMO).expect("a v1 file");
        let doc = Document::read(&old).expect("the web's v1 file reads");
        assert!(doc.legacy, "a v1 file is not written over");
        assert!(doc.layer_count() > 0);
        assert_eq!(doc.entity_count(), 13);

        // Saved as v2: exactly the bytes the independent writer made of the same file
        // (fixtures/kcad/v2/migrated.kcad): ids, project id and source record included.
        let new = dir.join("örnek-v2.kcad");
        write(&doc.model.to_snapshot_v2(), &new).expect("writes");
        let bytes = std::fs::read(&new).expect("written");
        assert!(bytes == std::fs::read(format!("{KCAD}migrated.kcad")).expect("fixture"));
        assert_eq!(std::fs::read_to_string(&old).expect("still there"), DEMO);

        let again = Document::read(&new).expect("reads back");
        assert!(!again.legacy);
        assert_eq!(uids(&again), uids(&doc));
        assert_eq!(again.model.project_id(), doc.model.project_id());
        assert_eq!(again.model.migrated_from(), doc.model.migrated_from());
        assert_eq!(again.model.to_snapshot(), doc.model.to_snapshot());
        // No temporary file is left beside the saved one.
        let names: Vec<String> = std::fs::read_dir(&dir)
            .expect("lists")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_save_leaves_the_previous_file_as_it_was() {
        let dir = scratch("failed");
        let path = dir.join("cizim.kcad");
        let doc = Document::new(DocumentSnapshotV1::from_json(DEMO).expect("reads"), None)
            .expect("opens");
        write(&doc.model.to_snapshot_v2(), &path).expect("writes");
        let good = std::fs::read(&path).expect("written");

        // The drawing cannot be encoded: nothing is written.
        let mut broken = doc.model.to_snapshot_v2();
        broken.origin.x = f64::NAN;
        let error = write(&broken, &path).expect_err("refused");
        assert!(error.contains("NaN"), "{error}");
        assert!(std::fs::read(&path).expect("still there") == good);

        // The disk refuses the last step (the target is a directory now): the temporary file
        // goes, the target stays.
        let blocked = dir.join("dolu.kcad");
        std::fs::create_dir_all(blocked.join("içerik")).expect("a directory in the way");
        let error = write(&doc.model.to_snapshot_v2(), &blocked).expect_err("refused");
        assert!(
            error.contains("Önceki dosya olduğu gibi duruyor"),
            "{error}"
        );
        assert!(blocked.join("içerik").is_dir());
        let left: Vec<String> = std::fs::read_dir(&dir)
            .expect("lists")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".yaziliyor"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_not_a_drawing_is_refused_with_the_reason() {
        let dir = scratch("foreign");
        let cases = [
            ("bos.kcad", Vec::new(), "dosya boş"),
            (
                "cizim.dxf.kcad",
                b"  0\nSECTION\n".to_vec(),
                "İçe aktar kullanın",
            ),
            (
                "bozuk.kcad",
                std::fs::read(format!("{KCAD}broken/bad-hash.kcad")).expect("fixture"),
                "SHA-256",
            ),
            (
                "stil.kcad",
                br#"{"format":"kentos-style","version":1}"#.to_vec(),
                "KentOS çizim dosyası değil",
            ),
        ];
        for (name, data, says) in cases {
            let path = dir.join(name);
            std::fs::write(&path, data).expect("written");
            let error = Document::read(&path).expect_err(name);
            assert!(error.contains(says), "{name}: {error}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// As on the web (fixtures/document-ops/v1/layers.json): showing every
    /// layer is an edit even when all were shown, and not an undo step.
    #[test]
    fn showing_all_layers_is_an_edit_but_not_undoable() {
        let snapshot = DocumentSnapshotV1::from_json(DEMO).expect("reads");
        let mut doc = Document::new(snapshot, None).expect("opens");
        let hidden = doc
            .layers()
            .iter()
            .find(|n| !n.visible)
            .map(|n| n.id.clone())
            .expect("the demo has a hidden layer");
        doc.model.show_all_layers();
        assert!(doc.dirty());
        assert!(doc.find(&hidden).is_some_and(|n| n.visible));
        assert!(!doc.model.can_undo());

        let revision = doc.model.revision();
        doc.saved(PathBuf::from("cizim.kcad"), revision);
        assert!(!doc.dirty());
        doc.model.show_all_layers();
        assert!(
            !doc.dirty(),
            "nothing was hidden: not an edit (docs/adr/0020)"
        );
    }

    #[test]
    fn a_save_of_an_older_revision_leaves_the_drawing_unsaved() {
        let snapshot = DocumentSnapshotV1::from_json(DEMO).expect("reads");
        let mut doc = Document::new(snapshot, None).expect("opens");
        let layer = doc.layers()[0].id.clone();
        doc.model.toggle_layer_locked(&layer);
        let writing = doc.model.revision();
        doc.model.toggle_layer_locked(&layer);
        doc.saved(PathBuf::from("cizim.kcad"), writing);
        assert!(
            doc.dirty(),
            "the change made while saving is not in the file"
        );
        assert_eq!(doc.path.as_deref(), Some(Path::new("cizim.kcad")));
        let current = doc.model.revision();
        doc.saved(PathBuf::from("cizim.kcad"), current);
        assert!(!doc.dirty());
    }
}
