//! What a save keeps of a CAD file (docs/adr/9510): each file opened and saved without an edit, or with one, then the
//! file's records compared with the source's, kind by kind. `scripts/cad/kept.py` runs it over the fixtures.
//!
//! ```text
//! cargo run -p kentos-headless --example kept -- [--whole] [--edit] [--as VERSION] [--out DIR] [--text] FILE...
//! ```
//!
//! `--whole` writes the file from the drawing alone, as a save does when the file cannot be kept. `--as AC1015` makes
//! a DWG of that version of each DXF first and measures that one: `made` says what the DWG codec lost making it. One
//! line of JSON a file: its name, the time (`steps`: opening and saving alone), what opening it said, what was lost by kind, or why it did not open or save. `--text` writes the
//! two texts compared into `--out` too.
use std::path::{Path, PathBuf};

use kentos_commands::{DwgVersion, Entity};
use kentos_domain::Document;
use kentos_formats::dxf::keep::compare::{Rows, lost, rows};
use kentos_formats::watch::Quiet;
use kentos_headless::cad_save::{CadFile, make_in};
use kentos_native_application::cad_open::{Format, open_in};

/// One object moved, one added, one removed.
fn edit(doc: &mut Document) {
    let slots: Vec<_> = doc
        .entities()
        .filter(|e| matches!(e, Entity::Line(_)))
        .map(|e| kentos_domain::Slot(e.base().id))
        .take(2)
        .collect();
    if let Some(Entity::Line(l)) = slots.first().and_then(|s| doc.get(*s)).cloned() {
        let mut moved = l.clone();
        moved.b.x += 0.5;
        doc.update(slots[0], Entity::Line(moved));
        let mut new = l;
        new.a.y += 1.0;
        new.b.y += 1.0;
        let _ = doc.add(Entity::Line(new));
    }
    doc.remove(slots.get(1..).unwrap_or_default());
}

fn text(bytes: &[u8], format: Format) -> Result<Vec<u8>, String> {
    match format {
        Format::Dwg => Ok(kentos_dwg::bridge(bytes, &mut Quiet)
            .map_err(|e| e.message)?
            .dxf()
            .to_vec()),
        _ => Ok(bytes.to_vec()),
    }
}

/// A DWG of `version` made of the DXF at `path`, in `dir`, and what of the DXF is not in it.
fn made(path: &Path, version: DwgVersion, dir: &Path) -> Result<(PathBuf, Rows), String> {
    let dxf = std::fs::read(path).map_err(|e| e.to_string())?;
    let dwg = kentos_dwg::encode(&dxf, version).map_err(|e| e.message)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let to = dir.join(format!("{name}-{version:?}.dwg"));
    std::fs::write(&to, &dwg[..]).map_err(|e| e.to_string())?;
    let rows = rows(&dxf, &text(&dwg, Format::Dwg)?)?;
    Ok((to, rows))
}

/// What is not as it was, by kind: the source's count, the other file's, and those the same.
fn said(rows: &Rows) -> serde_json::Value {
    lost(rows)
        .iter()
        .map(|(k, r)| (k.clone(), serde_json::json!([r.source, r.other, r.same])))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// `out`: where the saved file is written, if anywhere; with `texts` what was compared stands beside it as DXF text.
fn one(
    path: &Path,
    whole: bool,
    change: bool,
    out: Option<&Path>,
    texts: bool,
) -> Result<(Rows, usize, serde_json::Value, serde_json::Value), String> {
    let format = Format::of(path).ok_or("DWG ya da DXF değil")?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let clock = std::time::Instant::now();
    let opened = open_in(path, &bytes, format, None, &mut Quiet).map_err(|e| e.message)?;
    let open_ms = clock.elapsed().as_millis() as u64;
    let notes = opened.report.skipped.iter().chain(&opened.report.notes);
    let notes = notes
        .map(|n| serde_json::json!([n.what, n.count, n.reason]))
        .collect::<Vec<_>>()
        .into();
    let mut doc = opened.document;
    if !whole && doc.file_base().is_none() {
        let why = kentos_formats::dxf::keep::check(&text(&bytes, format)?);
        return Err(match why {
            Err(why) => format!("dosyanın üzerine yazılamaz: {}", why.0),
            Ok(()) => "KentOS'un kendi dosyası, kaynağı yok: bütün yazılır".into(),
        });
    }
    if whole {
        doc.set_file_base(None);
    }
    if change {
        edit(&mut doc);
    }
    let clock = std::time::Instant::now();
    let kcad = kentos_kcad::encode(&doc.to_snapshot_v2()).map_err(|e| e.to_string())?;
    let file = CadFile::for_drawing(&doc, path).ok_or("DWG ya da DXF değil")?;
    let made = make_in(&doc, kcad, file, path.parent(), &mut Quiet).map_err(|e| e.message)?;
    let steps = serde_json::json!({"open": open_ms, "save": clock.elapsed().as_millis() as u64});
    for n in &made.report.notes {
        if n.what == "Dosyanın öbür verileri" {
            return Err(n.reason.clone());
        }
    }
    let (was, now) = (text(&bytes, format)?, text(&made.bytes, format)?);
    if let Some(out) = out {
        std::fs::write(out, &made.bytes[..]).map_err(|e| e.to_string())?;
        if texts {
            std::fs::write(out.with_extension("source.txt"), &was).map_err(|e| e.to_string())?;
            std::fs::write(out.with_extension("saved.txt"), &now).map_err(|e| e.to_string())?;
        }
    }
    let rows = rows(&was, &now)?;
    Ok((rows, doc.entities().count(), notes, steps))
}

fn main() {
    let mut texts = false;
    let (mut whole, mut change, mut out, mut version) = (false, false, None, None);
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--whole" => whole = true,
            "--edit" => change = true,
            "--text" => texts = true,
            "--out" => out = args.next().map(PathBuf::from),
            "--as" => {
                let name = args.next().unwrap_or_default();
                version = Some(
                    serde_json::from_value::<DwgVersion>(name.clone().into())
                        .unwrap_or_else(|_| panic!("{name} is not a DWG version")),
                );
            }
            _ => files.push(PathBuf::from(a)),
        }
    }
    for (i, mut path) in files.into_iter().enumerate() {
        let mut codec = None;
        if let (Some(version), Some(dir)) = (version, &out) {
            match made(&path, version, dir) {
                Ok((dwg, rows)) => {
                    path = dwg;
                    codec = Some(said(&rows));
                }
                Err(why) => {
                    println!(
                        "{}",
                        serde_json::json!({"file": path.display().to_string(), "refused": why})
                    );
                    continue;
                }
            }
        }
        let started = std::time::Instant::now();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let saved = out.as_ref().map(|dir| dir.join(format!("{i}-{name}")));
        let made = std::panic::catch_unwind(|| one(&path, whole, change, saved.as_deref(), texts))
            .unwrap_or_else(|_| Err("durdu (panic)".into()));
        let mut line = serde_json::json!({
            "file": path.display().to_string(),
            "ms": started.elapsed().as_millis() as u64,
        });
        match made {
            Ok((rows, objects, notes, steps)) => {
                line["steps"] = steps;
                line["opening"] = notes;
                line["saved"] = saved.map(|s| s.display().to_string()).into();
                let total: usize = rows.values().map(|r| r.source).sum();
                let same: usize = rows.values().map(|r| r.same).sum();
                line["objects"] = objects.into();
                line["records"] = total.into();
                line["same"] = same.into();
                line["kinds"] = rows
                    .iter()
                    .map(|(k, r)| (k.clone(), serde_json::json!([r.source, r.other, r.same])))
                    .collect::<serde_json::Map<_, _>>()
                    .into();
                line["lost"] = said(&rows);
            }
            Err(why) => line["refused"] = why.into(),
        }
        if let Some(codec) = codec {
            line["made"] = codec;
        }
        println!("{line}");
    }
}
