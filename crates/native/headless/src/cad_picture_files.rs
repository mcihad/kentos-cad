//! The pictures of a DXF or DWG (docs/adr/9503): each IMAGE names a file and says its size in pixels. A linked
//! picture keeps its path; an embedded one is written as a file beside the drawing (`cad_shape_files` plans and
//! commits it with the drawing), named by its name and content, so the same picture is always the same file.
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::Path;

use kentos_commands::encoding::{base64_decode, sha256_hex};
use kentos_commands::{
    DxfPicture, DxfWriteInput, Entity, ImageFields, MAX_IMAGE_BYTES, ReportItem, ReportSeverity,
};
use kentos_domain::Document;
use kentos_native_application::images_edit::picture_size;
use serde_json::Value;

/// An embedded picture as the file it is written as.
pub(crate) struct Embedded {
    /// Its name, which is also its path in the drawing.
    pub file: String,
    pub bytes: Vec<u8>,
}

fn asset<'a>(doc: &'a Document, id: &str) -> Option<&'a Value> {
    doc.styles()
        .items
        .iter()
        .find(|i| i["kind"].as_str() == Some("asset") && i["id"].as_str() == Some(id))
}

/// A picture of the project's library as a file, and its size; none for one that is no PNG or JPEG.
fn embedded(item: &Value) -> Option<(Embedded, (u32, u32))> {
    let (_, text) = item["data"].as_str()?.split_once(";base64,")?;
    let bytes = base64_decode(text)?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return None;
    }
    let (format, w, h) = picture_size(&bytes)?;
    let name = item["name"]
        .as_str()
        .or_else(|| item["id"].as_str())
        .unwrap_or_default();
    let ending = if format == "png" { "png" } else { "jpg" };
    let file = format!("{}-{}.{ending}", stem(name), &sha256_hex(&bytes)[..8]);
    Some((Embedded { file, bytes }, (w, h)))
}

/// A picture's name as a file's: without its own ending and what a file's name cannot hold on some system.
fn stem(name: &str) -> String {
    let lower = name.to_lowercase();
    let cut = [".png", ".jpg", ".jpeg"]
        .iter()
        .find(|e| lower.ends_with(*e))
        .and_then(|e| name.get(..name.len().checked_sub(e.len())?))
        .unwrap_or(name);
    let safe: String = cut
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .take(60)
        .collect();
    match safe.trim_matches([' ', '.']) {
        "" => "resim".to_owned(),
        s => s.to_owned(),
    }
}

/// The size of the picture file at `path`, from its header.
fn size_of(path: &Path) -> Option<(u32, u32)> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_IMAGE_BYTES).read_to_end(&mut bytes).ok()?;
    picture_size(&bytes).map(|(_, w, h)| (w, h))
}

fn images(entities: &[Entity]) -> impl Iterator<Item = (String, &ImageFields)> {
    entities.iter().filter_map(|e| match e {
        Entity::Image(i) => DxfPicture::key(&i.image).map(|k| (k, &i.image)),
        _ => None,
    })
}

/// The pictures `entities` show that need no folder: embedded ones, and linked ones by a whole path. The notes say
/// how many embedded ones could not be read.
pub(crate) fn of(
    doc: &Document,
    entities: &[Entity],
) -> (BTreeMap<String, DxfPicture>, Vec<ReportItem>) {
    let mut out = BTreeMap::new();
    let mut lost = 0;
    for (key, image) in images(entities) {
        if out.contains_key(&key) {
            continue;
        }
        let made = if let Some(id) = &image.asset {
            let Some(item) = asset(doc, id) else {
                continue;
            };
            match embedded(item) {
                Some((file, size)) => Some((file.file, size)),
                None => {
                    // Its size may still be known: the picture's place is right, its file is not there.
                    let side = |k: &str| item[k].as_u64().and_then(|n| u32::try_from(n).ok());
                    let ending = match item["format"].as_str() {
                        Some("png") => Some("png"),
                        Some("jpeg") => Some("jpg"),
                        _ => None,
                    };
                    match (ending, side("width"), side("height")) {
                        (Some(ending), Some(w), Some(h)) if w > 0 && h > 0 => {
                            lost += 1;
                            let name = item["name"].as_str().unwrap_or(id);
                            Some((format!("{}.{ending}", stem(name)), (w, h)))
                        }
                        _ => None,
                    }
                }
            }
        } else {
            image
                .file
                .as_deref()
                .filter(|f| Path::new(f).is_absolute())
                .and_then(|f| Some((f.to_owned(), size_of(Path::new(f))?)))
        };
        if let Some((path, (width, height))) = made {
            out.insert(
                key,
                DxfPicture {
                    path,
                    width,
                    height,
                },
            );
        }
    }
    let mut notes = Vec::new();
    if lost > 0 {
        notes.push(ReportItem {
            severity: Some(ReportSeverity::Warning),
            details: Vec::new(),
            what: "Gömülü resim".into(),
            count: lost,
            reason:
                "projedeki dosyası okunamadı; resmin yeri yazıldı, dosyası çizimin yanına yazılamadı"
                    .into(),
            lines: Vec::new(),
        });
    }
    (out, notes)
}

/// Adds the linked pictures of `input` whose path is relative, found from `own`, the drawing's folder, else from `to`,
/// the folder of the file being written: what others find the picture by is the path in that file, so one found from
/// another folder is named from `to`. The project's own search folders are looked in as well.
pub fn link_from(doc: &Document, input: &mut DxfWriteInput, own: Option<&Path>, to: Option<&Path>) {
    let given = |f: Option<&Path>| {
        f.filter(|f| !f.as_os_str().is_empty())
            .map(Path::to_path_buf)
    };
    let (own, to) = (given(own), given(to));
    let Some(folder) = own.as_deref().or(to.as_deref()) else {
        return;
    };
    let named = |file: &str, at: &Path| -> String {
        let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        match &to {
            Some(to) if real(to) != real(folder) => {
                kentos_native_application::source_places::relative_path(&real(to), &real(at))
                    .unwrap_or_else(|| real(at).display().to_string())
            }
            _ => file.to_owned(),
        }
    };
    let mut found = BTreeMap::new();
    for (key, image) in images(&input.entities) {
        if input.pictures.contains_key(&key) || found.contains_key(&key) {
            continue;
        }
        let Some(file) = image.file.as_deref() else {
            continue;
        };
        let at = kentos_native_application::links::find_in(
            file,
            None,
            Some(folder),
            &doc.settings().xref_paths,
        )
        .at;
        if let Some((at, (width, height))) = at
            .and_then(|p| Some((size_of(&p)?, p)))
            .map(|(s, p)| (p, s))
        {
            let picture = DxfPicture {
                path: named(file, &at),
                width,
                height,
            };
            found.insert(key, picture);
        }
    }
    input.pictures.extend(found);
}

/// The embedded pictures the drawing shows, each once.
pub(crate) fn beside(doc: &Document) -> Vec<Embedded> {
    let shown: BTreeSet<&str> = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Image(i) => i.image.asset.as_deref(),
            _ => None,
        })
        .collect();
    let mut names = BTreeSet::new();
    shown
        .into_iter()
        .filter_map(|id| embedded(asset(doc, id)?))
        .map(|(file, _)| file)
        .filter(|f| names.insert(f.file.to_lowercase()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::stem;

    #[test]
    fn a_name_is_one_every_system_can_write() {
        assert_eq!(stem("Cephe fotoğrafı.PNG"), "Cephe fotoğrafı");
        assert_eq!(stem("a/b:c.jpeg"), "a_b_c");
        assert_eq!(stem("../.."), "_");
        assert_eq!(stem(" . "), "resim");
        assert_eq!(stem("İ.png"), "İ");
    }
}
