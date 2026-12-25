//! A picture file as an item of the library: a `data:` address and its size in pixels.

use kentos_native_style::library::new_item_id;
use serde_json::{Value, json};

/// A picture file as a raster asset of Kitaplığım: a `data:` address and
/// its size in pixels (`rasterAsset`). None when the bytes are not a PNG or
/// a JPEG; why not when they claim to be one and cannot be read.
pub fn raster_asset(name: &str, bytes: &[u8]) -> Option<Result<Value, String>> {
    let (format, size) = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let size = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .ok()
            .map(|reader| (reader.info().width, reader.info().height));
        ("png", size)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        ("jpeg", jpeg_size(bytes))
    } else {
        return None;
    };
    let Some((w, h)) = size.filter(|(w, h)| *w > 0 && *h > 0) else {
        return Some(Err(format!(
            "“{name}” okunamadı: {} dosyası bozuk görünüyor.",
            format.to_uppercase()
        )));
    };
    let stem = name
        .rsplit_once('.')
        .map_or(name, |(stem, ext)| {
            if matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg") {
                stem
            } else {
                name
            }
        })
        .to_owned();
    Some(Ok(json!({
        "kind": "asset",
        "id": new_item_id("a"),
        "name": stem,
        "path": ["Görüntülerim"],
        "format": format,
        "data": format!("data:image/{format};base64,{}", base64(bytes)),
        "width": w,
        "height": h,
    })))
}

/// A JPEG's width and height, when the whole file decodes as the drawing will decode it.
fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    match crate::style::images::jpeg(bytes)? {
        kentos_render_wgpu::styled::picture::Picture::Bitmap { width, height, .. } => {
            Some((width, height))
        }
        kentos_render_wgpu::styled::picture::Picture::Vector { .. } => None,
    }
}

/// Base64 of bytes (the standard alphabet, padded), for `data:` addresses.
pub fn base64(bytes: &[u8]) -> String {
    kentos_codec::base64::encode(bytes)
}
