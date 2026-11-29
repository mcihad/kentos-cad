//! A text's readable, realigned, along, lines, layout and box answers as JSON (entity.rs re-exports it).

use super::*;

/// `textReadable` takes a text's p, height, rotation and, when it has them,
/// its alignment and width factor, and its width in metres (`width`) or its
/// `text` and the drawing typeface as `font` to measure it by.
pub(super) fn text_readable_json(v: &Json) -> Result<Option<Turned>, String> {
    let font = match v.get("font") {
        Json::Str(id) => Font::from_id(id),
        _ => Font::DEFAULT,
    };
    let text: Option<String> = json::read_field(v, "text")?;
    let runs: Option<Vec<crate::text::paragraph::Run>> = json::read_field(v, "runs")?;
    let path = curve_of(v)?;

    let flow: Option<crate::text::paragraph::Flow> = json::read_field(v, "layout")?;
    let place = TextPlace {
        p: json::read_field(v, "p")?,
        text: text.as_deref().unwrap_or(""),
        height: json::read_field(v, "height")?,
        rotation: json::read_field(v, "rotation")?,
        align: json::read_field(v, "align")?,
        width_factor: json::read_field(v, "widthFactor")?,
        box_width: json::read_field(v, "boxWidth")?,
        line_spacing: json::read_field(v, "lineSpacing")?,
        runs: runs.as_deref().unwrap_or_default(),
        flow: flow.as_ref(),
        font: None,
        bold: bold_of(v)?,
        italic: italic_of(v)?,
        lean: lean_of(v)?,
        path: path.as_ref(),
    };
    place.check_profile(font)?;
    let width: Option<f64> = json::read_field(v, "width")?;
    let turned = match width.filter(|_| !place.is_unicode()) {
        Some(w) => place.readable_at(w),
        None => place.readable(font),
    };
    Ok(turned.map(|(p, rotation)| Turned { p, rotation }))
}

/// `textRealign` takes a text as `textReadable` does, and the alignment it is to have.
pub(super) fn text_realign_json(v: &Json, to: Option<TextAlign>) -> Result<Vec2, String> {
    let font = match v.get("font") {
        Json::Str(id) => Font::from_id(id),
        _ => Font::DEFAULT,
    };
    let text: Option<String> = json::read_field(v, "text")?;
    let runs: Option<Vec<crate::text::paragraph::Run>> = json::read_field(v, "runs")?;
    let path = curve_of(v)?;

    let flow: Option<crate::text::paragraph::Flow> = json::read_field(v, "layout")?;
    let place = TextPlace {
        p: json::read_field(v, "p")?,
        text: text.as_deref().unwrap_or(""),
        height: json::read_field(v, "height")?,
        rotation: json::read_field(v, "rotation")?,
        align: json::read_field(v, "align")?,
        width_factor: json::read_field(v, "widthFactor")?,
        box_width: json::read_field(v, "boxWidth")?,
        line_spacing: json::read_field(v, "lineSpacing")?,
        runs: runs.as_deref().unwrap_or_default(),
        flow: flow.as_ref(),
        font: None,
        bold: bold_of(v)?,
        italic: italic_of(v)?,
        lean: lean_of(v)?,
        path: path.as_ref(),
    };
    place.check_profile(font)?;
    let width: Option<f64> = json::read_field(v, "width")?;
    Ok(match width.filter(|_| !place.is_unicode()) {
        Some(w) => place.realigned_at(to, w),
        None => place.realigned(to, font),
    })
}

/// A text's curve as the JSON ops read it (`path`, docs/adr/0196); none for a straight text.
pub(super) fn curve_of(v: &Json) -> Result<Option<crate::text::along::Curve>, String> {
    json::read_field(v, "path")
}

/// A text along its curve from JSON, as `textBox` reads a text, in the
/// typeface it names; none when it has no curve. The ops of docs/adr/0196.
pub(crate) fn along_json<T>(
    v: &Json,
    with: impl FnOnce(crate::text::along::Along<'_>) -> T,
) -> Result<Option<T>, String> {
    let (text, runs, font) = text_place_json(v)?;
    let path = curve_of(v)?;
    let flow: Option<crate::text::paragraph::Flow> = json::read_field(v, "layout")?;
    let place = TextPlace {
        p: json::read_field(v, "p")?,
        text: &text,
        height: json::read_field(v, "height")?,
        rotation: json::read_field(v, "rotation")?,
        align: json::read_field(v, "align")?,
        width_factor: json::read_field(v, "widthFactor")?,
        box_width: None,
        line_spacing: None,
        runs: &runs,
        flow: flow.as_ref(),
        font: None,
        bold: bold_of(v)?,
        italic: italic_of(v)?,
        lean: lean_of(v)?,
        path: path.as_ref(),
    };
    Ok(place.along(font).map(with))
}

/// A text's own bold as the JSON ops read it (docs/adr/0183 §2): with the
/// typeface they measure it in (`font`, the text's own or the drawing's).
pub(super) fn bold_of(v: &Json) -> Result<bool, String> {
    use crate::api::json::Flat;
    Ok(crate::text::face::Face::read_flat(v)?.is_bold())
}

pub(super) fn italic_of(v: &Json) -> Result<bool, String> {
    use crate::api::json::Flat;
    let f = crate::text::face::Face::read_flat(v)?;
    Ok(f.font.is_some() && f.italic)
}

/// A text's slant's tangent as the JSON ops read it: 0 without one.
pub(super) fn lean_of(v: &Json) -> Result<f64, String> {
    use crate::api::json::Flat;
    Ok(crate::text::face::Face::read_flat(v)?.lean())
}

/// A text place from JSON as `textBox` reads it, and the typeface it names.
pub(super) fn text_place_json(
    v: &Json,
) -> Result<(String, Vec<crate::text::paragraph::Run>, Font), String> {
    let font = match v.get("font") {
        Json::Str(id) => Font::from_id(id),
        _ => Font::DEFAULT,
    };
    let text: String = json::read_field(v, "text")?;
    let runs: Option<Vec<crate::text::paragraph::Run>> = json::read_field(v, "runs")?;
    Ok((text, runs.unwrap_or_default(), font))
}

/// `textLines` takes a text as `textBox` does, and `mask` when it has one.
pub(super) fn text_lines_json(v: &Json) -> Result<Vec<f64>, String> {
    let (text, runs, font) = text_place_json(v)?;
    let path = curve_of(v)?;

    let flow: Option<crate::text::paragraph::Flow> = json::read_field(v, "layout")?;
    let place = TextPlace {
        p: json::read_field(v, "p")?,
        text: &text,
        height: json::read_field(v, "height")?,
        rotation: json::read_field(v, "rotation")?,
        align: json::read_field(v, "align")?,
        width_factor: json::read_field(v, "widthFactor")?,
        box_width: json::read_field(v, "boxWidth")?,
        line_spacing: json::read_field(v, "lineSpacing")?,
        runs: &runs,
        flow: flow.as_ref(),
        font: None,
        bold: bold_of(v)?,
        italic: italic_of(v)?,
        lean: lean_of(v)?,
        path: path.as_ref(),
    };
    place.check_profile(font)?;
    let mask: Option<bool> = json::read_field(v, "mask")?;
    let mut out = Vec::new();
    crate::store::labels::paragraph_records(&place, font, mask == Some(true), 0.0, None, &mut out);
    Ok(out)
}

/// Çok satırlı yazı's box (`textCornerBox`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerBox {
    pub corner: Vec2,
    pub width: Option<f64>,
}

crate::json_struct!(out CornerBox { corner, width });

/// A text's lines and box as the shared cases write them.
#[derive(Clone, Debug, PartialEq)]
pub struct LaidOut {
    pub lines: Vec<crate::text::paragraph::Line>,
    pub width: f64,
    pub pitch: f64,
    /// Where `p` stands from the origin: along the box and up from the first baseline.
    pub shares: [f64; 2],
}

crate::json_struct!(out LaidOut { lines, width, pitch, shares });

/// `textLayout` takes a text as `textBox` does.
pub(super) fn text_layout_json(v: &Json) -> Result<LaidOut, String> {
    let (text, runs, font) = text_place_json(v)?;
    let path = curve_of(v)?;

    let flow: Option<crate::text::paragraph::Flow> = json::read_field(v, "layout")?;
    let place = TextPlace {
        p: json::read_field(v, "p")?,
        text: &text,
        height: json::read_field(v, "height")?,
        rotation: json::read_field(v, "rotation")?,
        align: json::read_field(v, "align")?,
        width_factor: json::read_field(v, "widthFactor")?,
        box_width: json::read_field(v, "boxWidth")?,
        line_spacing: json::read_field(v, "lineSpacing")?,
        runs: &runs,
        flow: flow.as_ref(),
        font: None,
        bold: bold_of(v)?,
        italic: italic_of(v)?,
        lean: lean_of(v)?,
        path: path.as_ref(),
    };
    place.check_profile(font)?;
    let laid = place.layout(font);
    let (along, up) = place.shares(place.align, font);
    Ok(LaidOut {
        lines: laid.lines,
        width: laid.width,
        pitch: laid.pitch,
        shares: [along, up],
    })
}

/// `textBox` takes any object with p, text, height and rotation, and an alignment and width factor
/// when it has them (a text entity or a draft), and the drawing typeface as `font` (a `DrawingFont`
/// id; Barlow without one).
pub(super) fn text_box_json(v: &Json) -> Result<Vec<Vec2>, String> {
    let font = match v.get("font") {
        Json::Str(id) => Font::from_id(id),
        _ => Font::DEFAULT,
    };
    let text: String = json::read_field(v, "text")?;
    let runs: Option<Vec<crate::text::paragraph::Run>> = json::read_field(v, "runs")?;
    let path = curve_of(v)?;

    let flow: Option<crate::text::paragraph::Flow> = json::read_field(v, "layout")?;
    let place = TextPlace {
        p: json::read_field(v, "p")?,
        text: &text,
        height: json::read_field(v, "height")?,
        rotation: json::read_field(v, "rotation")?,
        align: json::read_field(v, "align")?,
        width_factor: json::read_field(v, "widthFactor")?,
        box_width: json::read_field(v, "boxWidth")?,
        line_spacing: json::read_field(v, "lineSpacing")?,
        runs: runs.as_deref().unwrap_or_default(),
        flow: flow.as_ref(),
        font: None,
        bold: bold_of(v)?,
        italic: italic_of(v)?,
        lean: lean_of(v)?,
        path: path.as_ref(),
    };
    place.check_profile(font)?;
    Ok(place.outline(font))
}

impl FromJson for Json {
    fn from_json(v: &Json) -> Result<Json, String> {
        Ok(v.clone())
    }
}
