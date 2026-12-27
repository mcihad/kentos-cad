//! The open drawing: a native document (`kentos_domain::Document`,
//! docs/adr/0020) and the file it came from.
//!
//! A drawing is a DWG or a DXF (docs/adr/9502). One KentOS saved keeps its whole document in itself and opens as it was,
//! every object with its persistent id; another program's opens as a drawing of its own, and Save asks where to write it
//! (docs/adr/9501). Every change goes through the document: undo, the dirty flag and the saved revision.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use kentos_commands::{
    DocumentSnapshotV1, DocumentSnapshotV2, LayerNode, LayerNodeType, ProjectSettings,
};

/// A drawing and where it came from.
#[derive(Debug, Clone)]
pub struct Document {
    /// What the drawing holds and every change to it.
    pub model: kentos_domain::Document,
    /// The local file it came from or was saved to.
    pub path: Option<PathBuf>,
    /// Which opened drawing this is, unique while the program runs: a save
    /// that finishes after another drawing was opened applies to its own
    /// drawing only (CLAUDE.md §21.2).
    pub session: u64,
    /// Its file as this drawing last read or wrote it (its time and size): a save over a file that changed since
    /// (another tab, another program) is refused rather than losing that work.
    pub disk: Option<DiskStamp>,
    /// Another program's DWG, DXF or NCZ this drawing was opened from (docs/adr/9501): Save asks for a file of its own,
    /// beside it.
    pub source: Option<PathBuf>,
    /// What other programs do not see of its DWG or DXF, as last said (saving.rs).
    pub unseen: Vec<String>,
}

/// The files Kaydet writes, the usual one first.
pub const SAVED_KINDS: [&str; 2] = ["dwg", "dxf"];

/// A drawing's name without the kind of its file.
pub fn stem(name: &str) -> &str {
    name.rsplit_once('.')
        .filter(|(_, kind)| SAVED_KINDS.iter().any(|k| kind.eq_ignore_ascii_case(k)))
        .map_or(name, |(stem, _)| stem)
}

/// `path` with one of the kinds Kaydet writes: a name typed without one gets `suggested`'s. One typed as the project
/// file of an earlier KentOS stays as it is, for the save to refuse in words: no “plan.kcad.dwg” behind the user's back.
pub fn with_kind(path: PathBuf, suggested: &str) -> PathBuf {
    let known = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        SAVED_KINDS
            .iter()
            .chain(&["kcad"])
            .any(|k| e.eq_ignore_ascii_case(k))
    });
    if known {
        return path;
    }
    let kind = suggested.rsplit('.').next().unwrap_or("dwg");
    let mut name = path.into_os_string();
    name.push(format!(".{kind}"));
    PathBuf::from(name)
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
    /// This opening of the drawing by a name no other run of the program gives: what an extension keeps of a drawing not
    /// saved yet is found by it, and what it kept of one saved since as another file (docs/adr/8057 §133).
    pub fn opening(&self) -> String {
        static STARTED: OnceLock<u128> = OnceLock::new();
        let started = STARTED.get_or_init(|| {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            now.map_or(0, |d| d.as_millis())
        });
        format!("{started:x}-{}-{}", std::process::id(), self.session)
    }

    /// `answer` to `method` with the drawing's files in it when it is a summary: the one it is saved to, another
    /// program's it was opened from.
    pub(crate) fn tell_files(&self, method: &str, answer: &mut serde_json::Value) {
        kentos_headless::rpc::with_file(method, answer, self.path.as_deref());
        kentos_headless::rpc::with_source(method, answer, self.source.as_deref());
    }

    /// The same for code of an extension or of the console, which may keep something of the drawing: this opening too.
    pub(crate) fn tell_code(&self, method: &str, answer: &mut serde_json::Value) {
        self.tell_files(method, answer);
        kentos_headless::rpc::with_opening(method, answer, &self.opening());
    }

    /// A drawing from a v1 snapshot; refused when the document cannot hold it
    /// (a repeated object id, an object on a layer the file does not have).
    pub fn new(snapshot: DocumentSnapshotV1, path: Option<PathBuf>) -> Result<Self, String> {
        Ok(Self {
            model: kentos_domain::Document::from_snapshot(snapshot)?,
            path,
            session: session(),
            disk: None,
            source: None,
            unseen: Vec::new(),
        })
    }

    /// A drawing from a v2 snapshot, every object with the id the file gave it.
    pub fn from_v2(snapshot: DocumentSnapshotV2, path: Option<PathBuf>) -> Result<Self, String> {
        Ok(Self {
            model: kentos_domain::Document::from_snapshot_v2(snapshot)?,
            path,
            session: session(),
            disk: None,
            source: None,
            unseen: Vec::new(),
        })
    }

    /// Reads a drawing's file at once (the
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
            session: session(),
            disk: None,
            source: None,
            unseen: Vec::new(),
        }
    }

    /// The drawing a DWG or DXF KentOS saved keeps (docs/adr/9501): on its file, saved over it.
    pub fn of_file(model: kentos_domain::Document, path: PathBuf) -> Self {
        Self {
            path: Some(path),
            ..Self::of_model(model)
        }
    }

    /// What a new file of this drawing is called and where the dialog starts: DWG, or the kind of file it has. Beside
    /// another program's drawing the name says whose it is, so the source is never what the user agrees to replace.
    pub fn suggested_file(&self) -> (Option<PathBuf>, String) {
        let kind = |p: &Path| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .filter(|e| SAVED_KINDS.contains(&e.as_str()))
        };
        if let Some(source) = self.source.as_deref().filter(|_| self.path.is_none()) {
            let stem = source.file_stem().unwrap_or_default().to_string_lossy();
            let kind = kind(source).unwrap_or_else(|| "dwg".to_owned());
            return (
                source.parent().map(Path::to_path_buf),
                format!("{stem} (KentOS).{kind}"),
            );
        }
        let name = self.name();
        let stem = stem(name);
        let kind = self
            .path
            .as_deref()
            .and_then(kind)
            .unwrap_or_else(|| "dwg".to_owned());
        (
            self.path
                .as_deref()
                .and_then(Path::parent)
                .map(Path::to_path_buf),
            format!("{stem}.{kind}"),
        )
    }

    /// A save of `revision` to `path` finished: the drawing is clean unless it
    /// changed meanwhile (CLAUDE.md §4.8), and it lives in that file now.
    pub fn saved(&mut self, path: PathBuf, revision: u64) {
        self.disk = disk_stamp(&path);
        self.path = Some(path);
        self.model.mark_saved(revision);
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

    pub fn name(&self) -> &str {
        self.model.name()
    }

    pub fn file_name(&self) -> Option<std::borrow::Cow<'_, str>> {
        self.path
            .as_deref()?
            .file_name()
            .map(|name| name.to_string_lossy())
    }

    /// The project's name as the inspector and the opening's words say it: its own, but a file whose
    /// project kept a new project's name is called by its file (docs/adr/9138).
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

/// Writes a drawing as the DWG or DXF `path` names, at once: the app saves off its UI thread with a panel and a stop
/// (saving.rs), and tests and measurements write with this.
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
    use crate::files_testing::{fixture, scratch};

    const DEMO: &str = include_str!("../../../../fixtures/document/v1/sample.json");
    const KCAD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/kcad/v2/");

    // ── Drawings another writer of the format made ──

    /// The persistent id the other writer gave its new point.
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

    /// The other writer's edits, applied by hand to the drawing before them: what its document must hold.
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

    /// A document another writer edited is read with its edits and nothing else changed; edited here and saved as a
    /// DXF, it comes back from the file the same, and its bytes are the committed ones.
    #[test]
    fn another_writers_edits_are_read_without_loss_and_saved_with_ours() {
        use kentos_commands::Entity;
        let dir = scratch("exchange");
        let mut doc = fixture(format!("{KCAD}exchange/web-edited.kcad"));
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

        let out = dir.join("duzenlenen.dxf");
        write(&doc.model.to_snapshot_v2(), &out).expect("writes");
        let back = Document::read(&out).expect("reads back");
        assert_eq!(back.path.as_deref(), Some(out.as_path()), "its own file");
        let back = back.model.to_snapshot_v2();
        assert_eq!(
            without_slots(&back),
            without_slots(&desktop_edits(decode_fixture("exchange/web-edited.kcad")))
        );
        let bytes = kentos_kcad::encode_verified(&back).expect("encodes");
        let committed = format!("{KCAD}exchange/desktop-edited.kcad");
        assert!(bytes == std::fs::read(&committed).expect("fixture"));
        // No temporary file is left beside the saved one.
        assert_eq!(names(&dir), ["duzenlenen.dxf"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The files in `dir`, sorted.
    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .expect("lists")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_failed_save_leaves_the_previous_file_as_it_was() {
        let dir = scratch("failed");
        let path = dir.join("cizim.dxf");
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
        let blocked = dir.join("dolu.dxf");
        std::fs::create_dir_all(blocked.join("içerik")).expect("a directory in the way");
        let error = write(&doc.model.to_snapshot_v2(), &blocked).expect_err("refused");
        assert!(
            error.contains("Önceki dosya olduğu gibi duruyor"),
            "{error}"
        );
        assert!(blocked.join("içerik").is_dir());
        let left = names(&dir);
        assert!(!left.iter().any(|n| n.ends_with(".yaziliyor")), "{left:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_not_a_drawing_is_refused_with_the_reason() {
        let dir = scratch("foreign");
        // The project file of an earlier KentOS, whole or damaged, and a project's JSON are no drawings any more.
        let not_opened = "açılabilir bir DWG, DXF ya da NCZ çizimi değil";
        let sample = |name: &str| std::fs::read(format!("{KCAD}{name}")).expect("fixture");
        let cases = [
            ("bos.dwg", Vec::new(), "dosya boş"),
            ("cizim.kcad", sample("blocks.kcad"), not_opened),
            ("bozuk.kcad", sample("broken/bad-hash.kcad"), not_opened),
            ("eski.kcad", DEMO.as_bytes().to_vec(), not_opened),
            (
                "cizim.dxf.txt",
                b"  0\nSECTION\n".to_vec(),
                "İçe aktar kullanın",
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

    /// As the shared cases say (fixtures/document-ops/v1/layers.json): showing every
    /// layer is one undo step, and nothing when none was hidden.
    #[test]
    fn showing_all_layers_is_an_undo_step() {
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
        assert_eq!(doc.model.undo().as_deref(), Some("Bütün katmanları aç"));
        assert!(doc.find(&hidden).is_some_and(|n| !n.visible));
        doc.model.redo();

        let revision = doc.model.revision();
        doc.saved(PathBuf::from("cizim.dxf"), revision);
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
        doc.saved(PathBuf::from("cizim.dxf"), writing);
        assert!(
            doc.dirty(),
            "the change made while saving is not in the file"
        );
        assert_eq!(doc.path.as_deref(), Some(Path::new("cizim.dxf")));
        let current = doc.model.revision();
        doc.saved(PathBuf::from("cizim.dxf"), current);
        assert!(!doc.dirty());
    }
}
