//! `cad.photos.edit` v1 (docs/adr/0887 §4): an object's photo edited by the shared editor
//! (`kentos-image-edit`) and kept: the edited copy enters the project's library under Ekler, named by its content, and
//! the attachment names it, its name and note kept. The photo it was (a library picture or a file) is not changed. The
//! shared cases are `fixtures/commands/v1/cad.photos.edit.json`.
//!
//! The checks, in order: the revision; the object (its id, found, its layer not locked); the attachment (there, a
//! photo, not the cloud's); its bytes (the library's picture, or the file beside the drawing or in the project's search
//! paths); the edits (1 to 64, each possible on the photo as the ones before left it) and the quality.

use kentos_commands::encoding::{base64_decode, sha256_hex};
use kentos_commands::{
    Attachment, CommandResult, Entity, MAX_IMAGE_BYTES, MOST_PHOTO_EDITS, PhotoAxis, PhotoEdit,
    PhotoEdited, PhotosEdit, codes, is_photo_link,
};
use kentos_domain::{Document, Slot};
use kentos_image_edit::{Axis, Edit, ImageError};
use serde_json::{Value, json};

use crate::ExecutionContext;
use crate::checks::{self, Stop, is_uid_text};

/// Where an edited photo is kept in the library: beside the photos embedded from objects (the desktop's Ekler).
const PHOTO_PATH: &str = "Ekler";

/// The undo step's name.
const LABEL: &str = "Fotoğrafı düzenle";

fn refuse(code: &str, message: String, path: &str) -> Stop {
    Stop::failed(checks::error(code, message, Some(path.into())))
}

/// The shared editor's edit of a command's.
fn edit_of(e: &PhotoEdit) -> Edit {
    match e {
        PhotoEdit::Turn { quarters } => Edit::Turn {
            quarters: *quarters,
        },
        PhotoEdit::Mirror { axis } => Edit::Mirror {
            axis: match axis {
                PhotoAxis::Horizontal => Axis::Horizontal,
                PhotoAxis::Vertical => Axis::Vertical,
            },
        },
        PhotoEdit::Crop {
            x,
            y,
            width,
            height,
        } => Edit::Crop {
            x: *x,
            y: *y,
            width: *width,
            height: *height,
        },
        PhotoEdit::Adjust {
            brightness,
            contrast,
        } => Edit::Adjust {
            brightness: *brightness,
            contrast: *contrast,
        },
    }
}

/// A library picture's bytes, from its data URL.
fn asset_bytes(doc: &Document, id: &str) -> Option<Vec<u8>> {
    let item = doc.styles().items.iter().find(|it| {
        it.get("kind").and_then(Value::as_str) == Some("asset")
            && it.get("id").and_then(Value::as_str) == Some(id)
    })?;
    let data = item.get("data")?.as_str()?;
    let (_, b64) = data.split_once(";base64,")?;
    base64_decode(b64)
}

/// What the command writes: the object as it will be, the library's new picture (none when the library has it), and
/// the answer without its revision.
struct Planned {
    slot: Slot,
    entity: Entity,
    asset: Option<Value>,
    answer: PhotoEdited,
}

/// What the shared editor's refusal is as a command's.
fn refusal_of(e: ImageError, name: &str) -> Stop {
    match e {
        ImageError::NotAPhoto => refuse(
            codes::NOT_A_PHOTO,
            format!("“{name}” bir fotoğraf değil: yalnız PNG ve JPEG düzenlenir."),
            "index",
        ),
        ImageError::Broken(_) => {
            refuse(codes::IMPORT_UNREADABLE, format!("“{name}”: {e}"), "index")
        }
        ImageError::TooLarge { .. } | ImageError::BadEdit(_) => {
            refuse(codes::INVALID_PHOTO_EDIT, e.to_string(), "edits")
        }
    }
}

fn check(doc: &Document, input: &PhotosEdit) -> Result<Planned, Stop> {
    checks::revision(doc, input.expected_revision.as_deref())?;
    let uid = &input.uid;
    if !is_uid_text(uid) {
        return Err(refuse(
            codes::INVALID_UID,
            format!(
                "“{uid}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi)."
            ),
            "uid",
        ));
    }
    let Some((slot, e)) = kentos_domain::Uuid::parse_str(uid)
        .ok()
        .and_then(|u| doc.slot_of(u))
        .and_then(|s| Some((s, doc.get(s)?)))
    else {
        return Err(refuse(
            codes::ENTITY_NOT_FOUND,
            format!(
                "“{uid}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin."
            ),
            "uid",
        ));
    };
    let layers = doc.layers();
    let layer = &e.base().layer_id;
    if layers.is_locked(layer) {
        let name = layers
            .get(layer)
            .map_or(layer.as_str(), |n| n.name.as_str());
        return Err(refuse(
            codes::LAYER_LOCKED,
            format!(
                "Nesne kilitli “{name}” katmanında; kilitli katmandaki nesnenin fotoğrafı değişmez. Katmanın kilidini açın."
            ),
            "uid",
        ));
    }
    let list = &e.base().attachments;
    let Some(a) = list.get(input.index as usize) else {
        return Err(refuse(
            codes::ATTACHMENT_NOT_FOUND,
            format!(
                "Nesnenin {}. eki yok: {} eki var (sıra 0'dan başlar).",
                input.index + 1,
                list.len()
            ),
            "index",
        ));
    };
    if a.cloud_id().is_some() {
        return Err(refuse(
            codes::PHOTO_IN_CLOUD,
            format!(
                "“{}” bulutta saklanan bir fotoğraf; düzenlenen hâli bulut projesinin içinden, fotoğrafın penceresinden gönderilir.",
                a.name
            ),
            "index",
        ));
    }
    let bytes = if let Some(id) = &a.asset {
        asset_bytes(doc, id).ok_or_else(|| {
            refuse(
                codes::UNKNOWN_ASSET,
                format!(
                    "“{}” fotoğrafı projenin kitaplığında yok ({id}); eki yeniden ekleyin.",
                    a.name
                ),
                "index",
            )
        })?
    } else if let Some(file) = &a.file {
        if !is_photo_link(file) {
            return Err(refuse(
                codes::NOT_A_PHOTO,
                format!(
                    "“{}” bir belge; yalnız PNG ve JPEG fotoğraflar düzenlenir.",
                    a.name
                ),
                "index",
            ));
        }
        let search = doc.settings().xref_paths.clone();
        crate::images_edit::read(file, input.drawing.as_deref(), &search, "index")?.bytes
    } else {
        return Err(refuse(
            codes::NOT_A_PHOTO,
            format!(
                "“{}” bir adres; yalnız PNG ve JPEG fotoğraflar düzenlenir.",
                a.name
            ),
            "index",
        ));
    };
    if input.edits.is_empty() || input.edits.len() > MOST_PHOTO_EDITS {
        return Err(refuse(
            codes::INVALID_COUNT,
            format!(
                "Bir çağrıda 1 ile {MOST_PHOTO_EDITS} arasında düzenleme yapılır; {} verildi.",
                input.edits.len()
            ),
            "edits",
        ));
    }
    let quality = input.quality.unwrap_or(kentos_image_edit::QUALITY);
    if !(1..=100).contains(&quality) {
        return Err(refuse(
            codes::INVALID_PHOTO_EDIT,
            format!("JPEG kalitesi 1 ile 100 arasında olmalı; {quality} verildi."),
            "quality",
        ));
    }
    let edits: Vec<Edit> = input.edits.iter().map(edit_of).collect();
    let photo = kentos_image_edit::decode(&bytes).map_err(|e| refusal_of(e, &a.name))?;
    let raster =
        kentos_image_edit::apply(photo.raster, &edits).map_err(|e| refusal_of(e, &a.name))?;
    let written = kentos_image_edit::encode(&raster, photo.format, photo.exif.as_deref(), quality)
        .map_err(|e| refusal_of(e, &a.name))?;
    if written.len() as u64 > MAX_IMAGE_BYTES {
        return Err(refuse(
            codes::INVALID_PHOTO_EDIT,
            format!(
                "Düzenlenen fotoğraf {} MB; kitaplıktaki resim en çok {} MB olabilir. Fotoğrafı kırpın ya da kaliteyi düşürün.",
                written.len() / (1024 * 1024),
                MAX_IMAGE_BYTES / (1024 * 1024)
            ),
            "edits",
        ));
    }
    let format = match photo.format {
        kentos_image_edit::Format::Png => "png",
        kentos_image_edit::Format::Jpeg => "jpeg",
    };
    let (id, mut item) =
        crate::images_edit::library_item(&a.name, &written, format, raster.width, raster.height);
    item["path"] = json!([PHOTO_PATH]);
    let attachment = Attachment {
        name: a.name.clone(),
        asset: Some(id.clone()),
        file: None,
        url: None,
        note: a.note.clone(),
    };
    let mut entity = e.clone();
    entity.base_mut().attachments[input.index as usize] = attachment.clone();
    Ok(Planned {
        slot,
        entity,
        asset: (!crate::edit::has_picture(doc, &id)).then_some(item),
        answer: PhotoEdited {
            uid: uid.clone(),
            index: input.index,
            attachment,
            asset: id,
            format: format.into(),
            width: raster.width,
            height: raster.height,
            size: written.len() as u64,
            pixels: sha256_hex(&raster.rgba),
            revision: String::new(),
        },
    })
}

pub fn validate(cx: &ExecutionContext<'_>, input: &PhotosEdit) -> CommandResult<()> {
    match check(cx.doc, input) {
        Ok(_) => CommandResult::Completed {
            output: (),
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

pub fn plan(cx: &ExecutionContext<'_>, input: &PhotosEdit) -> CommandResult<PhotoEdited> {
    match check(cx.doc, input) {
        Ok(p) => CommandResult::Completed {
            output: PhotoEdited {
                revision: cx.doc.revision().to_string(),
                ..p.answer
            },
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

pub fn execute(cx: &mut ExecutionContext<'_>, input: PhotosEdit) -> CommandResult<PhotoEdited> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_PHOTOS_EDIT,
        kentos_commands::CAD_PHOTOS_EDIT_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(cx: &mut ExecutionContext<'_>, input: PhotosEdit) -> CommandResult<PhotoEdited> {
    let Planned {
        slot,
        entity,
        asset,
        answer,
    } = match check(cx.doc, &input) {
        Ok(p) => p,
        Err(stop) => return stop.into(),
    };
    // The library's picture outside the undo step, as an embedded picture is (docs/adr/0092).
    if let Some(item) = asset {
        let mut styles = cx.doc.styles().clone();
        styles.items.push(item);
        cx.doc.set_styles(styles);
    }
    let _ = cx.doc.transact(LABEL, |doc| -> Result<(), ()> {
        doc.update(slot, entity);
        Ok(())
    });
    CommandResult::Completed {
        output: PhotoEdited {
            revision: cx.doc.revision().to_string(),
            ..answer
        },
        warnings: Vec::new(),
    }
}
