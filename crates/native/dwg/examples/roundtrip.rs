//! What the codec makes of every DXF fixture in every DWG version, one line each: the drawing written, read back and
//! its objects, layers and blocks hashed without the codec's own name. Two codec revisions are compared by their lines
//! (`cargo run -p kentos-dwg --example roundtrip -- <folder>… > lines`; docs/adr/0586). Existing DWGs are read too.
use kentos_contracts::{DwgVersion, DxfReadOptions};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash as _, Hasher as _};
use std::path::{Path, PathBuf};

fn walk(at: &Path, out: &mut Vec<PathBuf>) {
    if at.is_file() {
        out.push(at.to_path_buf());
        return;
    }
    let Ok(entries) = std::fs::read_dir(at) else {
        return;
    };
    for e in entries.flatten() {
        walk(&e.path(), out);
    }
}

fn said(bytes: &[u8]) -> String {
    match kentos_dwg::read(bytes, &DxfReadOptions::default()) {
        Ok(got) => {
            let hash = |v: serde_json::Value| {
                let mut h = DefaultHasher::new();
                v.to_string().hash(&mut h);
                format!("{:016x}", h.finish())
            };
            let json = |v: Result<serde_json::Value, serde_json::Error>| v.unwrap_or_default();
            format!(
                "{} nesne {} katman {} blok {}",
                got.entities.len(),
                hash(json(serde_json::to_value(&got.entities))),
                hash(json(serde_json::to_value(&got.layers))),
                hash(json(serde_json::to_value(&got.blocks))),
            )
        }
        Err(e) => format!("RET {}: {}", e.code, e.message),
    }
}

fn main() {
    let mut files = Vec::new();
    for root in std::env::args().skip(1) {
        walk(Path::new(&root), &mut files);
    }
    files.sort();
    for f in files {
        let kind = f
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let Ok(bytes) = std::fs::read(&f) else {
            continue;
        };
        match kind.as_str() {
            "dwg" => println!("{} oku {}", f.display(), said(&bytes)),
            "dxf" => {
                for v in [
                    DwgVersion::AC1014,
                    DwgVersion::AC1015,
                    DwgVersion::AC1018,
                    DwgVersion::AC1021,
                    DwgVersion::AC1024,
                    DwgVersion::AC1027,
                    DwgVersion::AC1032,
                ] {
                    match kentos_dwg::encode(&bytes, v) {
                        Ok(dwg) => println!("{} {v:?} {}", f.display(), said(&dwg)),
                        Err(e) => {
                            println!("{} {v:?} YAZ-RET {}: {}", f.display(), e.code, e.message)
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
