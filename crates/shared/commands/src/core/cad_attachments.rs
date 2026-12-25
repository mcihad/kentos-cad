//! `cad.attachments.inspect` (docs/adr/0442 §7): what each attachment of some objects is, read from its
//! bytes, writing nothing: its media type, size and SHA-256, and for a photo the moment and place its
//! EXIF says; an embedded photo from the project's library, a linked file from the disk (a relative path
//! from the folder given), a web address by its name only (it is not fetched).

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};

pub const CAD_ATTACHMENTS_INSPECT: &str = "cad.attachments.inspect";
pub const CAD_ATTACHMENTS_INSPECT_VERSION: u32 = 1;

/// The most objects one call inspects.
pub const MOST_INSPECTED: usize = 1_000;

/// Input of `cad.attachments.inspect` v1.
///
/// Refusals: `invalid_count` (no object or more than 1 000), `invalid_uid`, `entity_not_found`,
/// `invalid_folder` (a folder that is not an absolute path).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttachmentsInspect {
    /// The objects (lowercase UUID texts with hyphens), in the answer's order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// The drawing's folder, an absolute path: where a relative file path is read from. None: a
    /// relative path is not read (`missing`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

/// Where an attachment's bytes are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum AttachmentSource {
    /// An image of the project's library.
    Asset,
    /// A file on the disk.
    File,
    /// A web address.
    Url,
}

/// What an attachment is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttachmentFacts {
    pub name: String,
    pub source: AttachmentSource,
    /// The media type by the bytes (PNG, JPEG, GIF, TIFF, PDF, ZIP), else by the name's extension, else
    /// `application/octet-stream`; none for a web address whose name says nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    /// Bytes; none when they were not read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub size: Option<u64>,
    /// The bytes' SHA-256, lowercase hex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// When a photo was taken, as its EXIF says (ISO 8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<String>,
    /// Where it was taken, WGS 84 degrees, as its EXIF says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub latitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub longitude: Option<f64>,
    /// An embedded photo not in the library, or a file not found or not read (a relative path without
    /// a folder too); written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub missing: bool,
}

/// An object's attachments, in their order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct InspectedObject {
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    pub attachments: Vec<AttachmentFacts>,
}

/// Output of `cad.attachments.inspect` v1, and what plan says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttachmentsInspected {
    pub objects: Vec<InspectedObject>,
}

pub const CAD_PHOTOS_EDIT: &str = "cad.photos.edit";
pub const CAD_PHOTOS_EDIT_VERSION: u32 = 1;

/// The most edits one call makes.
pub const MOST_PHOTO_EDITS: usize = 64;

/// Which way a photo is mirrored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum PhotoAxis {
    /// Left and right swapped.
    Horizontal,
    /// Top and bottom swapped.
    Vertical,
}

/// One edit of a photo (docs/adr/0887 §1), made on the photo as the edits before it left it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum PhotoEdit {
    /// Turned clockwise by quarter turns, -3 to 3 (-1: a quarter to the left).
    Turn {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
        quarters: i32,
    },
    Mirror {
        axis: PhotoAxis,
    },
    /// The part kept, in pixels from the top left.
    Crop {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
        x: u32,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
        y: u32,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
        width: u32,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
        height: u32,
    },
    /// Brightness and contrast, each -100 to 100 (0 leaves it).
    Adjust {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "percent")))]
        brightness: i32,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "percent")))]
        contrast: i32,
    },
}

/// Input of `cad.photos.edit` v1 (docs/adr/0887 §4): an object's photo edited and kept: the edited copy goes
/// into the project's library (Ekler) and the attachment names it, its name and note kept; the photo it was (embedded
/// or a file) is not changed. One undo step “Fotoğrafı düzenle”; the library's new picture stays after an undo, as a
/// picture embedded does (docs/adr/0092).
///
/// Refusals: `invalid_uid`, `entity_not_found`, `layer_locked`, `attachment_not_found`, `not_a_photo` (an address, a
/// document), `photo_in_cloud` (a cloud project's photo, docs/adr/0883), `unknown_asset` (an embedded photo the library
/// has not), `invalid_file_path`, `file_not_found`, `import_unreadable` (a file or picture that does not read),
/// `invalid_count` (no edit or more than 64), `invalid_photo_edit`, `invalid_revision`, `revision_conflict`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PhotosEdit {
    /// The object (a lowercase UUID text with hyphens).
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    /// The attachment's place among the object's, from 0.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: u32,
    /// The edits, in order: 1 to 64.
    pub edits: Vec<PhotoEdit>,
    /// The drawing's file, an absolute path: a linked photo's relative path is read beside it (and in the project's
    /// search paths).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing: Option<String>,
    /// A JPEG's quality, 1–100; none: 92. A PNG is written whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "value")))]
    pub quality: Option<u8>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.photos.edit` v1, and what plan says (plan writes nothing: its `asset` is the id the
/// picture will have).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PhotoEdited {
    #[cfg_attr(feature = "schema", schemars(regex(pattern = UID_TEXT)))]
    pub uid: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: u32,
    /// The attachment as written: the edited picture embedded, its name and note kept.
    pub attachment: crate::Attachment,
    /// The library picture's id (its content's).
    pub asset: String,
    /// `png` or `jpeg`: the photo's own.
    pub format: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
    pub width: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
    pub height: u32,
    /// The written bytes.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "bytes")))]
    pub size: u64,
    /// The edited pixels' SHA-256 (RGBA, row by row from the top), lowercase hex: what the edits made, before the
    /// photo's own format wrote them.
    pub pixels: String,
    /// The document revision after it (plan: before it).
    pub revision: String,
}
