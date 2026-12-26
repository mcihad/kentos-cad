//! SHX dependencies and embedded pictures (`cad_picture_files`) beside an exported DXF/DWG. Only embedded, checked
//! bytes can be written; source filenames never authorize outside path lookups.
use crate::{
    file_commands::{Refused, refuse},
    files,
};
use kentos_commands::{ReportItem, codes, encoding::sha256_hex, shape_resource};
use kentos_domain::Document;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub(crate) struct Source {
    file: String,
    path: PathBuf,
    bytes: Option<Vec<u8>>,
    reused: bool,
    /// An embedded picture's, not a shape file's.
    picture: bool,
}

/// Equal existing resources are reused. A different file, directory or symlink
/// is never replaced by a CAD export, even when replacing the drawing itself.
fn existing(path: &Path, bytes: &[u8], picture: bool) -> Result<bool, Refused> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(refuse(codes::FILE_UNREADABLE, e.to_string(), "path")),
    };
    if meta.is_file() && !meta.file_type().is_symlink() && meta.len() == bytes.len() as u64 {
        let mut actual = Vec::new();
        fs::File::open(path)
            .and_then(|f| {
                f.take((bytes.len() as u64).saturating_add(1))
                    .read_to_end(&mut actual)
            })
            .map_err(|e| refuse(codes::FILE_UNREADABLE, e.to_string(), "path"))?;
        if actual == bytes {
            return Ok(true);
        }
    }
    if picture {
        return Err(refuse(
            "picture_file_conflict",
            format!(
                "“{}” gömülü resimle aynı dosya değil; mevcut dosya değiştirilmedi. Çizimi başka bir klasöre yazın.",
                path.display()
            ),
            "path",
        ));
    }
    Err(refuse(
        "shape_resource_conflict",
        format!(
            "“{}” SHX kaynağıyla aynı dosya değil; mevcut dosya değiştirilmedi. Çizimi başka bir klasöre aktarın.",
            path.display()
        ),
        "path",
    ))
}

/// The embedded resource with `id`.
fn resource_of<'a>(doc: &'a Document, id: &str) -> Option<&'a Value> {
    doc.styles()
        .items
        .iter()
        .find(|i| shape_resource::is_resource(i) && i["id"].as_str() == Some(id))
}

/// Every SHX file the drawing names, once, by its resource's id: its line types' shapes, then its text styles' fonts.
fn named(doc: &Document) -> Vec<(String, String)> {
    // The SHX fonts and Big Fonts of the drawing's text styles (ADR 1125 §5): every one the project embeds goes
    // beside the drawing its STYLE table names it in. One not embedded is the receiver's font, as before: not a loss
    // of this export, and not looked up on disk.
    let fonts = doc
        .settings()
        .text_styles
        .iter()
        .flat_map(|s| {
            let font = s
                .font_file
                .as_deref()
                .filter(|_| kentos_native_application::shx_text::is_shx(s));
            let big = s
                .big_font_file
                .as_deref()
                .filter(|f| f.to_ascii_lowercase().ends_with(".shx"));
            [font, big]
        })
        .flatten()
        .filter(|f| {
            resource_of(doc, &shape_resource::id(shape_resource::source_name(f))).is_some()
        });
    let shapes = doc
        .settings()
        .line_types
        .iter()
        .flat_map(|p| &p.elements)
        .filter_map(|e| e.shape.as_ref())
        .map(|s| s.file.as_str());
    let mut seen = BTreeSet::new();
    shapes
        .chain(fonts)
        .map(|f| (shape_resource::id(shape_resource::source_name(f)), f))
        .filter(|(id, _)| seen.insert(id.clone()))
        .map(|(id, f)| (id, f.to_owned()))
        .collect()
}

/// The SHX file `named` as it goes beside `target`; one the project does not embed has no bytes.
fn source(doc: &Document, target: &Path, id: &str, named: &str) -> Result<Source, Refused> {
    let parent = target
        .parent()
        .ok_or_else(|| refuse(codes::INVALID_FILE_PATH, "Çıktı klasörü yok.", "path"))?;
    let Some(resource) = resource_of(doc, id) else {
        return Ok(Source {
            file: named.to_owned(),
            path: PathBuf::new(),
            bytes: None,
            reused: false,
            picture: false,
        });
    };
    let bytes = shape_resource::read(resource)
        .map_err(|e| refuse("invalid_shape_resource", e, "styles"))?;
    let file = kentos_geometry_core::text::shx::ShapeFile::read(&bytes)
        .map_err(|e| refuse("invalid_shape_resource", e, "styles"))?;
    // Check every used name, not just the first name in this file.
    for other in doc
        .settings()
        .line_types
        .iter()
        .flat_map(|p| &p.elements)
        .filter_map(|e| e.shape.as_ref())
        .filter(|s| shape_resource::id(shape_resource::source_name(&s.file)) == id)
    {
        if file.number(&other.name).is_none() {
            return Err(refuse(
                "shape_not_found",
                format!(
                    "“{}” şekli “{}” kaynağında yok; CAD dosyası yazılmadı.",
                    other.name, other.file
                ),
                "lineTypes",
            ));
        }
    }
    let name = resource["file"].as_str().unwrap_or_default().to_owned();
    let path = parent.join(&name);
    if target
        .file_name()
        .is_some_and(|n| n.to_string_lossy().to_lowercase() == name.to_lowercase())
    {
        return Err(refuse(
            "shape_resource_conflict",
            "Çizim ve SHX kaynağı aynı dosya yoluna yazılamaz.",
            "path",
        ));
    }
    let reused = existing(&path, &bytes, false)?;
    Ok(Source {
        file: name,
        path,
        bytes: Some(bytes),
        reused,
        picture: false,
    })
}

/// An embedded picture as the file beside `target` its IMAGE names (docs/adr/9503).
fn beside(target: &Path, picture: crate::cad_picture_files::Embedded) -> Result<Source, Refused> {
    let parent = target
        .parent()
        .ok_or_else(|| refuse(codes::INVALID_FILE_PATH, "Çıktı klasörü yok.", "path"))?;
    let path = parent.join(&picture.file);
    let reused = existing(&path, &picture.bytes, true)?;
    Ok(Source {
        file: picture.file,
        path,
        bytes: Some(picture.bytes),
        reused,
        picture: true,
    })
}

/// The bytes one export may put beside its drawing.
const TOTAL: usize = 64 * 1024 * 1024;

/// An export's SHX and picture files, every one whole and usable, or the export is refused. Of the pictures only the
/// ones `shown` says the exported drawing names.
pub(crate) fn plan(
    doc: &Document,
    target: &Path,
    shown: &dyn Fn(&str) -> bool,
) -> Result<Vec<Source>, Refused> {
    let mut out = Vec::new();
    let mut total = 0usize;
    for (id, named) in named(doc) {
        let made = source(doc, target, &id, &named)?;
        total = total.saturating_add(made.bytes.as_ref().map_or(0, Vec::len));
        if total > TOTAL {
            return Err(refuse(
                "shape_resource_limit",
                "CAD aktarımındaki SHX kaynakları 64 MiB sınırını aşıyor.",
                "styles",
            ));
        }
        out.push(made);
    }
    for picture in crate::cad_picture_files::beside(doc) {
        if shown(&picture.file) {
            out.push(beside(target, picture)?);
        }
    }
    Ok(out)
}

/// A save's SHX and picture files (docs/adr/9501, 9503): the ones that can go beside the drawing, and a note for each
/// that cannot. The drawing keeps them in itself, so a damaged or conflicting one never stops the save.
pub(crate) fn plan_save(doc: &Document, target: &Path) -> (Vec<Source>, Vec<ReportItem>) {
    let mut out = Vec::new();
    let mut left = Vec::new();
    let mut take = |what: String, made: Result<Source, Refused>| {
        match made {
        Ok(made) => out.push(made),
        Err(why) => left.push(ReportItem {
            severity: None,
            details: Vec::new(),
            what,
            count: 1,
            reason: format!(
                "Çizimin yanına yazılmadı; çizim onu kendi içinde korur, başka programlar görmez. {}",
                why.message.replace("; CAD dosyası yazılmadı", "")
            ),
            lines: Vec::new(),
        }),
    }
    };
    for (id, named) in named(doc) {
        take(
            format!("SHX dosyası “{named}”"),
            source(doc, target, &id, &named),
        );
    }
    for picture in crate::cad_picture_files::beside(doc) {
        take(
            format!("Resim dosyası “{}”", picture.file),
            beside(target, picture),
        );
    }
    (out, left)
}

/// What a save says of the files it puts beside the drawing: other programs find the pictures and fonts there, so they
/// go where the drawing goes.
pub(crate) fn beside_notes(sources: &[Source]) -> Vec<ReportItem> {
    [
        (true, "Çizimin yanına yazılan resim"),
        (false, "Çizimin yanına yazılan yazı tipi ve şekil dosyası"),
    ]
    .into_iter()
    .filter_map(|(picture, what)| {
        let names: Vec<&str> = sources
            .iter()
            .filter(|s| s.picture == picture && s.bytes.is_some())
            .map(|s| s.file.as_str())
            .collect();
        let count = u32::try_from(names.len()).unwrap_or(u32::MAX);
        let said = match names.split_at_checked(5) {
            Some((first, rest)) if !rest.is_empty() => {
                format!("{} ve {} dosya daha", first.join(", "), rest.len())
            }
            _ => names.join(", "),
        };
        (count > 0).then(|| ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Info),
            details: Vec::new(),
            what: what.to_owned(),
            count,
            reason: format!(
                "Başka programlar bunları çizimin klasöründe arar; çizimi birine verirken onları da verin: {said}."
            ),
            lines: Vec::new(),
        })
    })
    .collect()
}

/// The shape files of `sources`, or its pictures.
pub(crate) fn report(sources: &[Source], pictures: bool) -> Vec<Value> {
    sources.iter().filter(|s|s.picture==pictures).map(|s|json!({"file":s.file,"available":s.bytes.is_some(),
        "path":s.bytes.as_ref().map(|_|s.path.display().to_string()),"bytes":s.bytes.as_ref().map(Vec::len),
        "sha256":s.bytes.as_ref().map(|b|sha256_hex(b)),"reused":s.reused})).collect()
}

/// Resources commit first, then the drawing. On failure only newly created,
/// still matching resources are removed; prior resources are never touched.
pub(crate) fn commit(
    sources: &[Source],
    drawing: impl FnOnce() -> Result<(), Refused>,
) -> Result<(), Refused> {
    let mut created: Vec<&Source> = Vec::new();
    let result = (|| {
        for source in sources {
            let Some(bytes) = &source.bytes else {
                continue;
            };
            if existing(&source.path, bytes, source.picture)? {
                continue;
            }
            match files::write_bytes_with_overwrite(bytes, &source.path, false) {
                Ok(_) => created.push(source),
                Err(e) => {
                    if !existing(&source.path, bytes, source.picture)? {
                        return Err(refuse(e.code, e.message, "path"));
                    }
                }
            }
        }
        drawing()
    })();
    if result.is_err() {
        for source in created {
            if let Some(bytes) = &source.bytes
                && existing(&source.path, bytes, source.picture).unwrap_or(false)
            {
                let _ = fs::remove_file(&source.path);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn doc() -> Document {
        let mut snap: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
            "../../../../fixtures/kcad/v2/shape-resources.json"
        ))
        .unwrap();
        snap.settings.line_types=serde_json::from_value(json!([{"name":"P","unit":"paper","elements":[{"length":5.},{"length":-1.},{"length":0.,"shape":{"name":"FENCE","file":"FENCE.SHX"}},{"length":-2.}]}])).unwrap();
        Document::from_snapshot_v2(snap).unwrap()
    }
    /// ADR 1125 §5: a text style's embedded SHX font and Big Font go beside the drawing, byte for byte; a style
    /// naming a font the project does not embed adds nothing (the receiver's font, never a disk lookup).
    #[test]
    fn a_text_styles_embedded_shx_fonts_are_written_beside_the_drawing() {
        let mut snap: kentos_commands::DocumentSnapshotV2 =
            serde_json::from_str(include_str!("../../../../fixtures/kcad/v2/shx-fonts.json"))
                .unwrap();
        snap.settings.text_styles.push(
            serde_json::from_value(
                json!({"id":"rom","name":"Romans","font":"barlow","fontFile":"romans.shx"}),
            )
            .unwrap(),
        );
        let doc = Document::from_snapshot_v2(snap).unwrap();
        let root = std::env::temp_dir().join(format!(
            "kentos-shx-fonts-{}",
            kentos_domain::Uuid::now_v7()
        ));
        fs::create_dir(&root).unwrap();
        let target = root.join("out.dxf");
        let sources = plan(&doc, &target, &|_| true).unwrap();
        let report = report(&sources, false);
        let files: Vec<_> = report.iter().map(|s| s["file"].as_str().unwrap()).collect();
        assert_eq!(files, ["kentos-uni.shx", "kentos-big.shx"], "{report:?}");
        assert!(
            report
                .iter()
                .all(|s| s["available"] == true && s["reused"] == false)
        );
        assert_eq!(
            fs::read_dir(&root).unwrap().count(),
            0,
            "a plan writes nothing"
        );
        commit(&sources, || {
            files::write_bytes_with_overwrite(b"CAD", &target, false)
                .map(|_| ())
                .map_err(|e| refuse(e.code, e.message, "path"))
        })
        .unwrap();
        for name in ["kentos-uni.shx", "kentos-big.shx"] {
            let want = std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../../fixtures/shx/v1")
                    .join(name),
            )
            .unwrap();
            assert_eq!(fs::read(root.join(name)).unwrap(), want, "{name}");
        }
        assert!(!root.join("romans.shx").exists());
        fs::remove_dir_all(root).unwrap();
    }

    /// docs/adr/9501: a save never stops for a shape file. A name its SHX lacks, a damaged SHX and another file by its
    /// name in the folder are each said and left out; the drawing is written and opens again whole.
    #[test]
    fn a_save_leaves_out_a_shape_file_it_cannot_write_and_says_so() {
        let root =
            std::env::temp_dir().join(format!("kentos-shx-save-{}", kentos_domain::Uuid::now_v7()));
        fs::create_dir(&root).unwrap();
        let save = |doc: &Document, name: &str| {
            let path = root.join(name);
            let file = crate::cad_save::CadFile::of(&path).unwrap();
            let report = crate::cad_save::write(doc, &path, file)
                .map(|w| w.report)
                .unwrap();
            assert!(
                plan(doc, &path, &|_| true).is_err(),
                "an export is still refused"
            );
            let bytes = fs::read(&path).unwrap();
            let back = kentos_native_application::cad_own::drawing(&bytes, &path).unwrap();
            assert_eq!(back, doc.to_snapshot_v2(), "{name}");
            report
                .notes
                .iter()
                .filter(|n| n.what.contains("SHX dosyası"))
                .map(|n| n.reason.clone())
                .collect::<Vec<_>>()
        };
        let mut snap = doc().to_snapshot_v2();
        for element in &mut snap.settings.line_types[0].elements {
            if let Some(shape) = &mut element.shape {
                shape.name = "YOK".into();
            }
        }
        let missing = Document::from_snapshot_v2(snap).unwrap();
        for name in ["a.dxf", "a.dwg"] {
            let notes = save(&missing, name);
            assert_eq!(notes.len(), 1, "{notes:?}");
            assert!(notes[0].contains("“YOK” şekli"), "{notes:?}");
        }
        assert!(!root.join("fence.shx").exists());
        // Another file by its name is left as it is.
        fs::write(root.join("fence.shx"), b"Other user's source").unwrap();
        assert_eq!(save(&doc(), "b.dxf").len(), 1);
        assert_eq!(
            fs::read(root.join("fence.shx")).unwrap(),
            b"Other user's source"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_transaction_is_read_only_until_commit_and_rolls_back_only_new_files() {
        let root = std::env::temp_dir().join(format!(
            "kentos-shx-files-{}",
            kentos_domain::Uuid::now_v7()
        ));
        fs::create_dir(&root).unwrap();
        let target = root.join("out.dxf");
        let doc = doc();
        let sources = plan(&doc, &target, &|_| true).unwrap();
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        assert!(commit(&sources, || Err(refuse("test", "test", "path"))).is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        commit(&sources, || {
            files::write_bytes_with_overwrite(b"CAD", &target, false)
                .map(|_| ())
                .map_err(|e| refuse(e.code, e.message, "path"))
        })
        .unwrap();
        let saved = fs::read(root.join("fence.shx")).unwrap();
        assert_eq!(saved, *sources[0].bytes.as_ref().unwrap());
        let sources = plan(&doc, &target, &|_| true).unwrap();
        assert!(sources[0].reused);
        assert!(commit(&sources, || Err(refuse("test", "test", "path"))).is_err());
        assert_eq!(fs::read(root.join("fence.shx")).unwrap(), saved);
        fs::write(root.join("fence.shx"), b"Other user's source").unwrap();
        assert!(
            commit(&sources, || {
                panic!("conflicting source must prevent drawing commit")
            })
            .is_err()
        );
        assert_eq!(
            fs::read(root.join("fence.shx")).unwrap(),
            b"Other user's source"
        );
        assert_eq!(fs::read(&target).unwrap(), b"CAD");
        assert!(plan(&doc, &root.join("fence.shx"), &|_| true).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
