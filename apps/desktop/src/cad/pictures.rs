//! Pictures in the drawing (docs/adr/0192): their bytes kept in the project's
//! library as PNG or JPEG images, named by their content (the same picture
//! once), or read from a linked file beside the drawing; what Öznitelikler
//! says of a picture's source; Göm, which embeds a linked picture. The
//! drawing's textures come from here too (`fetch`), each decoded once and
//! kept by the atlas's `Images`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kentos_commands::Entity;
use kentos_domain::{Document as Model, Slot};
use kentos_render_wgpu::styled::Bitmap;
use serde_json::{Value, json};

/// The largest file a picture is read from (docs/adr/0192 §2).
pub const MOST_BYTES: usize = 32 * 1024 * 1024;

/// A picture's id in the project's library: `resim-` and its content's
/// SHA-256's first sixteen hex digits, so the same picture is kept once.
pub fn picture_id(bytes: &[u8]) -> String {
    let hex = kentos_sheet::template::sha256_hex(bytes);
    format!("resim-{}", &hex[..16])
}

/// A PNG or JPEG file as an image of the project's library: its id from its
/// content, its name the file's stem, under Resimler; why not when it is
/// neither or cannot be read.
pub fn library_item(name: &str, bytes: &[u8]) -> Result<(String, Value), String> {
    if bytes.len() > MOST_BYTES {
        return Err(format!(
            "“{name}” {} MB; resim en çok {} MB olabilir.",
            bytes.len() / (1024 * 1024),
            MOST_BYTES / (1024 * 1024)
        ));
    }
    let item = match crate::style::manager::files::raster_asset(name, bytes) {
        Some(Ok(item)) => item,
        Some(Err(why)) => return Err(why),
        None => {
            return Err(format!(
                "“{name}” PNG ya da JPEG değil; resim olarak eklenemez."
            ));
        }
    };
    let id = picture_id(bytes);
    let mut item = item;
    item["id"] = json!(id);
    item["path"] = json!(["Resimler"]);
    Ok((id, item))
}

/// What a picture shown in a frame of `w` × `h` metres says when its file is `pw` × `ph` pixels of another shape
/// (more than 1 % apart): it is stretched, and the height that keeps its shape; none when the shapes agree.
pub fn stretch_note(w: f64, h: f64, pw: f64, ph: f64) -> Option<String> {
    if !(w > 0.0 && h > 0.0 && pw > 0.0 && ph > 0.0) {
        return None;
    }
    let (frame, file) = (w / h, pw / ph);
    if (frame / file - 1.0).abs() <= 0.01 {
        return None;
    }
    let keep = w / file;
    Some(format!(
        "Yeni resmin en-boy oranı ({file:.2}) çerçeveninkinden ({frame:.2}) farklı: resim eski çerçeveye esnetildi. Oranını korumak için Özellikler'de yüksekliği {keep:.3} m yapın ya da geri alın."
    ))
}

/// Adds the image to the project's library unless it is there (an edit, no undo step; docs/adr/0092).
pub fn keep_in_library(model: &mut Model, id: &str, item: Value) {
    if kentos_native_application::edit::has_picture(model, id) {
        return;
    }
    let mut styles = model.styles().clone();
    styles.items.push(item);
    model.set_styles(styles);
}

/// A linked picture's or raster's file looked for as an external reference's source (docs/adr/0350 §2): as written
/// when absolute, from the drawing's folder, then in the project's search paths; where it would be when not found.
pub fn locate(file: &str, folder: Option<&Path>, search: &[String]) -> PathBuf {
    kentos_native_application::links::find_in(file, None, folder, search)
        .at
        .unwrap_or_else(|| resolve(file, folder))
}

/// A linked picture's file: as written when absolute, else beside the drawing.
pub fn resolve(file: &str, folder: Option<&Path>) -> PathBuf {
    let path = Path::new(file);
    match folder {
        Some(dir) if path.is_relative() => dir.join(path),
        _ => path.to_path_buf(),
    }
}

/// Öznitelikler's Kaynak for an embedded picture: its name and size in pixels.
pub fn asset_words(model: &Model, id: &str) -> String {
    let item = model.styles().items.iter().find(|it| {
        it.get("kind").and_then(Value::as_str) == Some("asset")
            && it.get("id").and_then(Value::as_str) == Some(id)
    });
    match item {
        Some(it) => {
            let name = it.get("name").and_then(Value::as_str).unwrap_or(id);
            let (w, h) = (
                it.get("width").and_then(Value::as_f64).unwrap_or(0.0),
                it.get("height").and_then(Value::as_f64).unwrap_or(0.0),
            );
            format!("Gömülü: {name} ({w}×{h} piksel)")
        }
        None => "Gömülü (kitaplıkta yok)".to_owned(),
    }
}

/// Öznitelikler's Kaynak for an embedded point cloud (UR2-028): its name, its format and its points, never a picture's
/// pixels (a LAZ asset has none).
pub fn cloud_asset_words(model: &Model, id: &str, format: &str, points: u64) -> String {
    let item = model.styles().items.iter().find(|it| {
        it.get("kind").and_then(Value::as_str) == Some("asset")
            && it.get("id").and_then(Value::as_str) == Some(id)
    });
    let count = crate::road_dialog::grouped(points as f64, 0);
    match item {
        Some(it) => {
            let name = it.get("name").and_then(Value::as_str).unwrap_or(id);
            format!("Gömülü: {name} ({format}, {count} nokta)")
        }
        None => "Gömülü (kitaplıkta yok)".to_owned(),
    }
}

/// Öznitelikler's Kaynak for a linked picture: its file's name, and whether it was found (with the project's search
/// paths, `search`).
pub fn file_words(file: &str, drawing: Option<&Path>, search: &[String]) -> String {
    let path = locate(file, drawing.and_then(Path::parent), search);
    let name = path
        .file_name()
        .map_or_else(|| file.to_owned(), |n| n.to_string_lossy().into_owned());
    if path.is_file() {
        format!("Bağlı: {name}")
    } else {
        format!("Bağlı: {name} (bulunamadı)")
    }
}

/// Göm: the linked picture at `slot` read and kept in the project's library, the picture made embedded in one step
/// “Göm” by `cad.images.edit` (docs/adr/0350 §1); why not otherwise.
pub fn embed(model: &mut Model, slot: Slot, drawing: Option<&Path>) -> Vec<String> {
    let Some(uid) = model.uid(slot) else {
        return Vec::new();
    };
    edit(
        model,
        kentos_commands::ImagesOperation::Embed {
            uids: Some(vec![uid.to_string()]),
        },
        drawing,
    )
}

/// Runs `cad.images.edit`: its refusal or warnings, said.
pub fn edit(
    model: &mut Model,
    operation: kentos_commands::ImagesOperation,
    drawing: Option<&Path>,
) -> Vec<String> {
    use kentos_commands::CommandResult;
    let input = kentos_commands::ImagesEdit {
        operation,
        drawing: drawing.map(|p| p.display().to_string()),
        expected_revision: None,
    };
    let mut cx = kentos_native_application::ExecutionContext::new(model);
    match kentos_native_application::images_edit::execute(&mut cx, input) {
        CommandResult::Completed { warnings, .. } => {
            warnings.into_iter().map(|w| w.message).collect()
        }
        CommandResult::Failed { error }
        | CommandResult::Conflict { error }
        | CommandResult::NeedsInput { error } => {
            vec![error.message]
        }
        _ => Vec::new(),
    }
}

/// A PNG's or a JPEG's pixels for the drawing.
pub fn decode(bytes: &[u8]) -> Option<Bitmap> {
    use kentos_render_wgpu::styled::picture::Picture;
    let picture = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        crate::style::images::png(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        crate::style::images::jpeg(bytes)
    } else {
        None
    }?;
    match picture {
        Picture::Bitmap {
            width,
            height,
            rgba,
        } => Some(Bitmap {
            width,
            height,
            rgba,
        }),
        Picture::Vector { .. } => None,
    }
}

/// A `data:` address's bytes.
fn data_bytes(url: &str) -> Option<Vec<u8>> {
    let (_, data) = url.split_once(";base64,")?;
    kentos_sheet::template::base64_decode(data)
}

/// The pixels of the picture `key` names (docs/adr/0192 §3): an embedded
/// one from the project's library, a linked one from its file beside the
/// drawing (`folder`); none when it cannot be read.
pub fn fetch(key: &str, model: &Model, folder: Option<&Path>) -> Option<Arc<Bitmap>> {
    let bytes = if let Some(id) = key.strip_prefix("asset:") {
        model
            .styles()
            .items
            .iter()
            .find(|it| {
                it.get("kind").and_then(Value::as_str) == Some("asset")
                    && it.get("id").and_then(Value::as_str) == Some(id)
            })
            .and_then(|it| it.get("data").and_then(Value::as_str))
            .and_then(data_bytes)
    } else if let Some(file) = key.strip_prefix("file:") {
        std::fs::read(locate(file, folder, &model.settings().xref_paths))
            .ok()
            .filter(|b| b.len() <= MOST_BYTES)
    } else {
        None
    };
    bytes.as_deref().and_then(decode).map(Arc::new)
}

impl crate::app::App {
    /// The frames of the linked pictures whose file was not read (docs/adr/0350 §3), for their marks: the drawing's
    /// objects are walked only while some picture is unread.
    pub(crate) fn missing_pictures(&self) -> Vec<[kentos_interaction::Vec2; 4]> {
        let unread: std::collections::HashSet<String> = self
            .cad
            .styles
            .images
            .files()
            .into_iter()
            .filter(|(_, read)| !read)
            .map(|(f, _)| f)
            .collect();
        let Some(doc) = self.document.as_ref().filter(|_| !unread.is_empty()) else {
            return Vec::new();
        };
        let layers = doc.model.layers();
        doc.model
            .entities()
            .filter_map(|e| match e {
                Entity::Image(im)
                    if im.image.file.as_ref().is_some_and(|f| unread.contains(f))
                        && layers.is_visible(&im.base.layer_id) =>
                {
                    let i = &im.image;
                    let (c, s) = (kentos_num::cos(i.rotation), kentos_num::sin(i.rotation));
                    let at = |u: f64, v: f64| {
                        kentos_interaction::Vec2::new(i.p.x + u * c - v * s, i.p.y + u * s + v * c)
                    };
                    Some([
                        at(0.0, 0.0),
                        at(i.width, 0.0),
                        at(i.width, i.height),
                        at(0.0, i.height),
                    ])
                }
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod stretch_tests {
    /// UR-096: a square file in a 4 × 2.828 m frame is said stretched, with the height that keeps it square; a file of
    /// the frame's shape says nothing.
    #[test]
    fn another_shape_in_the_frame_is_said() {
        let note = super::stretch_note(4.0, 2.828, 1254.0, 1254.0).expect("said");
        assert!(
            note.contains("(1.00)") && note.contains("(1.41)") && note.contains("4.000 m"),
            "{note}"
        );
        assert_eq!(super::stretch_note(4.0, 2.828, 2977.0, 2105.0), None);
    }
}
