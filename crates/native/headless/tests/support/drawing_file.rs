//! The tests' sample drawings as the files KentOS opens (docs/adr/9502): the samples are kept as KentOS documents
//! (`fixtures/**/*.kcad`, a project's JSON), and a drawing's file is a DXF or a DWG. Shared by the hosts' tests.
use std::path::{Path, PathBuf};

use kentos_headless::cad_save::{CadFile, of_snapshot};

/// The document `bytes` hold: a sample's, or a saved DXF's or DWG's.
#[allow(dead_code)]
pub fn document(bytes: &[u8]) -> kentos_commands::DocumentSnapshotV2 {
    match sample(bytes) {
        Some(document) => document,
        None => kentos_native_application::cad_own::drawing(bytes, Path::new("cizim.dxf"))
            .expect("a drawing"),
    }
}

/// A sample's document; none for bytes that are no sample.
fn sample(bytes: &[u8]) -> Option<kentos_commands::DocumentSnapshotV2> {
    if let Ok(document) = kentos_kcad::decode(bytes) {
        return Some(document);
    }
    let v1 =
        kentos_commands::DocumentSnapshotV1::from_json(std::str::from_utf8(bytes).ok()?).ok()?;
    Some(
        kentos_domain::Document::from_snapshot(v1)
            .ok()?
            .to_snapshot_v2(),
    )
}

/// The folders this thread's samples were written to, removed when the test ends.
struct Mine(std::cell::RefCell<Vec<PathBuf>>);
impl Drop for Mine {
    fn drop(&mut self) {
        for folder in self.0.borrow().iter() {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}
thread_local! {
    static MINE: Mine = const { Mine(std::cell::RefCell::new(Vec::new())) };
}

/// `path` as a file KentOS opens: itself when it is one, else its sample written as a DXF: over it when it already
/// says DXF or DWG, beside it when it is a test's own, in a folder of its own when it is a shared sample.
#[allow(dead_code)]
pub fn drawing_file(path: &Path) -> PathBuf {
    let Some(document) = std::fs::read(path).ok().and_then(|b| sample(&b)) else {
        return path.to_path_buf();
    };
    let target = if CadFile::of(path).is_some() {
        path.to_path_buf()
    } else if path.starts_with(std::env::temp_dir()) {
        path.with_extension("dxf")
    } else {
        static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!(
            "kentos-ornek-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&folder).expect("a folder");
        MINE.with(|mine| mine.0.borrow_mut().push(folder.clone()));
        folder
            .join(path.file_name().expect("a name"))
            .with_extension("dxf")
    };
    let file = CadFile::of(&target).expect("a kind");
    std::fs::write(&target, of_snapshot(document, file).expect("written")).expect("a file");
    target
}

/// `document` written to `path` as the DXF or DWG its name says.
#[allow(dead_code)]
pub fn write(path: &Path, document: kentos_commands::DocumentSnapshotV2) {
    let file = CadFile::of(path).expect("a DXF or a DWG");
    std::fs::write(path, of_snapshot(document, file).expect("written")).expect("a file");
}

/// The call's paths naming a sample drawing, as the files KentOS opens.
#[allow(dead_code)]
pub fn with_files(args: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match args {
        Value::String(s) if std::path::Path::new(&s).is_absolute() => {
            let file = drawing_file(std::path::Path::new(&s));
            Value::String(file.to_string_lossy().into_owned())
        }
        Value::Array(items) => items.into_iter().map(with_files).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .map(|(k, v)| (k, with_files(v)))
            .collect(),
        other => other,
    }
}

/// A sample's `bytes` written to `path` as the drawing file its name says; its bytes as they are there.
#[allow(dead_code)]
pub fn put(path: &Path, bytes: impl AsRef<[u8]>) -> Vec<u8> {
    write(path, sample(bytes.as_ref()).expect("a sample"));
    std::fs::read(path).expect("the file")
}
