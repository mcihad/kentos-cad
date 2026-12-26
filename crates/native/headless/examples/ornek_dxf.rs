//! The shared cases' source drawings as the files a user has (docs/adr/9502): each `<name>.kcad` the independent
//! generators write (a KentOS document) written beside itself as `<name>.dxf`, the names and digests it holds of the
//! others following. Prints each file's old and new SHA-256 and size.
//!
//! `cargo run -p kentos-headless --example ornek_dxf -- fixtures/xref/v1/plan.kcad …`
use std::path::PathBuf;

use kentos_commands::encoding::sha256_hex;
use kentos_headless::cad_save::{CadFile, of_snapshot};

/// A sample's document: the inner encoding, or a plain JSON one.
fn document(bytes: &[u8]) -> kentos_commands::DocumentSnapshotV2 {
    kentos_kcad::decode(bytes).unwrap_or_else(|_| {
        let text = std::str::from_utf8(bytes).expect("text");
        let plain = kentos_commands::DocumentSnapshotV1::from_json(text).expect("a sample");
        kentos_domain::Document::from_snapshot(plain)
            .expect("a document")
            .to_snapshot_v2()
    })
}

fn main() {
    let sources: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let bytes: Vec<Vec<u8>> = sources
        .iter()
        .map(|p| std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
        .collect();
    let documents: Vec<String> = bytes
        .iter()
        .map(|b| {
            serde_json::to_string(&document(b))
                .expect("JSON")
                .replace(".kcad", ".dxf")
        })
        .collect();
    let mut made: Vec<Vec<u8>> = vec![Vec::new(); sources.len()];
    // A drawing holds its sources' digests, so a pass follows another until none changes.
    loop {
        let before = made.clone();
        for (i, source) in documents.iter().enumerate() {
            let mut text = source.clone();
            for (old, new) in bytes.iter().zip(&before).filter(|(_, new)| !new.is_empty()) {
                text = text.replace(&sha256_hex(old), &sha256_hex(new));
            }
            let document = serde_json::from_str(&text).expect("the document");
            made[i] = of_snapshot(document, CadFile::Dxf)
                .unwrap_or_else(|e| panic!("{}: {}", sources[i].display(), e.message));
        }
        if made == before {
            break;
        }
    }
    for ((path, old), new) in sources.iter().zip(&bytes).zip(&made) {
        std::fs::write(path.with_extension("dxf"), new).expect("written");
        println!(
            "{} {} {} {} {}",
            path.display(),
            sha256_hex(old),
            sha256_hex(new),
            old.len(),
            new.len()
        );
    }
}
