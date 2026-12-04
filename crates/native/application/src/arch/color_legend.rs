//! `cad.legends.colors` v1 (Renk planı lejandı, docs/adr/8176 §3.3): the colour plan's legend of a storey's rooms,
//! drawn with its top left at a place: its title (the scheme and the storey), then for each row a swatch filled in its
//! colour (a room not filled, its outline only) and its words (“Oturma — 2 mahal, 36,40 m²”), then the total. Each
//! object carries the attribute `Renk planı`; drawn again, the old legend is taken away first: one legend in the
//! drawing, as the plan shows one storey at a time. Plain objects: they do not follow the rooms; the legend is drawn
//! again after a change. Renk planı lejandı writes through it; the headless host, Python and MCP run it from the
//! catalog. The shared cases are `fixtures/commands/v1/cad.legends.colors.json`
//! (`scripts/fixtures/color_legend_cases.py`).
//!
//! The layout in the text's height `H` (`height` mm on paper at the drawing's scale, 2.5 when none is given): the title
//! `1.2H` high, row `i`'s swatch `4H` wide and `2H` high, its top `2.4H + 3H·i` below the place, its words `5H` right of
//! the place, level with the swatch's middle.
//!
//! The old legend goes by the drawing's rules (docs/adr/9401 §10): one of its objects on a locked layer refuses the
//! whole (nothing taken away, nothing drawn); the rest is the delete command's own removal, in the same step.

use kentos_commands::{
    COLOR_LEGEND_ATTR, ColorLegendMade, ColorLegendPlan, ColorLegendRow, CommandResult,
    CommandWarning, EntitiesCreate, EntitiesDelete, EntityGeometry, HatchPattern, HatchPatternType,
    LegendsColors, NewObject, TextAlign, Vec2,
};
use kentos_domain::Document;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete};

/// The attribute the legend's objects carry: what a new legend takes away.
pub const MARK_ATTR: &str = COLOR_LEGEND_ATTR;
/// The undo step's name.
pub const STEP: &str = "Renk planı lejandı";
/// A legend's text height on paper when none is given, and the most, millimetres.
pub const HEIGHT: f64 = 2.5;
pub const MAX_HEIGHT: f64 = 50.0;

/// Metres as a legend writes an area: 36,40. By the display rule (docs/adr/0149): the room's tag writes the same
/// area the same way.
fn m2(v: f64) -> String {
    kentos_geometry_core::display::fixed_comma(v, 2)
}

/// A row's words: its label, its rooms and their area.
pub fn row_words(label: &str, rooms: usize, area: f64) -> String {
    format!("{label} — {rooms} mahal, {} m²", m2(area))
}

/// What may be written: the rows, the objects and the old legend's objects.
struct Checked {
    rows: Vec<ColorLegendRow>,
    objects: Vec<NewObject>,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn object(geometry: EntityGeometry, color: Option<&str>, what: &str) -> NewObject {
    NewObject {
        geometry,
        color: color.map(str::to_owned),
        line_weight: None,
        line_type: None,
        line_pattern: None,
        attrs: Some(std::iter::once((MARK_ATTR.to_owned(), what.to_owned())).collect()),
        label: None,
        label_of: None,
        label_scale: None,
        symbol: None,
        order: None,
        transparency: None,
        background: None,
    }
}

fn text(at: Vec2, words: String, height: f64, align: TextAlign) -> EntityGeometry {
    EntityGeometry::Text {
        layout: None,
        annotative: None,
        p: at,
        text: words,
        height,
        rotation: 0.0,
        align: Some(align),
        width_factor: None,
        mask: false,
        box_width: None,
        line_spacing: None,
        runs: Vec::new(),
        face: Default::default(),
        path: None,
        z: None,
    }
}

fn check(doc: &Document, input: &LegendsColors) -> Result<Checked, Stop> {
    checks::point(input.at, "Lejandın yerinin", "at")?;
    let height = input.height.unwrap_or(HEIGHT);
    checks::finite(
        height,
        "Lejandın yazı yüksekliği",
        "Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
        "height",
    )?;
    if !(height > 0.0 && height <= MAX_HEIGHT) {
        return Err(Stop::failed(error(
            codes::INVALID_HEIGHT,
            format!(
                "Lejandın yazı yüksekliği sıfırdan büyük, en çok {MAX_HEIGHT} mm olmalı; {height} verildi."
            ),
            Some("height".into()),
        )));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let Some(scheme) = doc.color_plan() else {
        return Err(Stop::failed(error(
            codes::NO_COLOR_PLAN,
            "Renk planı kapalı: önce Mahal ▸ Renk planı'ndan bir şema seçin.".into(),
            None,
        )));
    };
    let level = input.level.as_deref();
    let level_name = match level {
        Some(id) => {
            let found = doc
                .settings()
                .arch
                .as_ref()
                .and_then(|a| a.levels.iter().find(|l| l.id == id));
            match found {
                Some(l) => Some(l.name.clone()),
                None => {
                    return Err(checks::fail(
                        codes::LEVEL_NOT_FOUND,
                        format!(
                            "Projede “{id}” kimlikli kat yok; projenin katlarından birini verin."
                        ),
                        "level",
                    ));
                }
            }
        }
        None => None,
    };
    let rows = doc.color_legend(level);
    if rows.is_empty() {
        return Err(Stop::failed(error(
            codes::NO_SPACES,
            "Bu katta mahal yok: renk planının lejandı mahallerden yapılır.".into(),
            None,
        )));
    }
    let warnings = checks::layer(doc, &input.layer_id)?;
    let removed = crate::marks::marked(doc, MARK_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski lejant", &name),
            None,
        ))
    })?;
    let h = height / 1000.0 * doc.settings().plot_scale;
    let at = input.at;
    let p = |x: f64, y: f64| Vec2 {
        x: at.x + x,
        y: at.y + y,
    };
    let title = match &level_name {
        Some(name) => format!("Mahal renk planı: {} ({name})", scheme.label()),
        None => format!("Mahal renk planı: {}", scheme.label()),
    };
    let mut objects = vec![object(
        text(p(0.0, 0.0), title, 1.2 * h, TextAlign::TopLeft),
        None,
        "başlık",
    )];
    let (mut rooms, mut area) = (0, 0.0);
    for (i, r) in rows.iter().enumerate() {
        let top = -(2.4 * h + 3.0 * h * i as f64);
        let ring = vec![
            p(0.0, top - 2.0 * h),
            p(4.0 * h, top - 2.0 * h),
            p(4.0 * h, top),
            p(0.0, top),
        ];
        if let Some(color) = r.color {
            let fill = EntityGeometry::Hatch {
                ring: ring.clone(),
                holes: None,
                pattern: HatchPattern::user(HatchPatternType::Solid, 0.0, 1.0),
                assoc: None,
                boundary: None,
                annotative: None,
                z: None,
            };
            objects.push(object(fill, Some(color), &r.label));
        }
        let outline = EntityGeometry::Polyline {
            pts: ring,
            bulges: None,
            zs: None,
            ms: None,
            parts: None,
            closed: true,
            widths: None,
        };
        objects.push(object(outline, None, &r.label));
        objects.push(object(
            text(
                p(5.0 * h, top - h),
                row_words(&r.label, r.rooms, r.area),
                h,
                TextAlign::MiddleLeft,
            ),
            None,
            &r.label,
        ));
        rooms += r.rooms;
        area += r.area;
    }
    let total_top = -(2.4 * h + 3.0 * rows.len() as f64 * h);
    objects.push(object(
        text(
            p(5.0 * h, total_top - h),
            row_words("Toplam", rooms, area),
            h,
            TextAlign::MiddleLeft,
        ),
        None,
        "toplam",
    ));
    Ok(Checked {
        rows: rows
            .iter()
            .map(|r| ColorLegendRow {
                label: r.label.clone(),
                color: r.color.map(str::to_owned),
                rooms: r.rooms.min(u32::MAX as usize) as u32,
                area: r.area,
            })
            .collect(),
        objects,
        removed,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &LegendsColors) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &LegendsColors) -> CommandResult<ColorLegendPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (Renk planı lejandı's preview).
pub fn plan_in(doc: &Document, input: &LegendsColors) -> CommandResult<ColorLegendPlan> {
    match check(doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ColorLegendPlan {
                rows: c.rows,
                objects: c.objects,
                removed: c.removed,
                revision: doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old legend away and draws the new one as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: LegendsColors,
) -> CommandResult<ColorLegendMade> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_LEGENDS_COLORS,
        kentos_commands::CAD_LEGENDS_COLORS_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: LegendsColors,
) -> CommandResult<ColorLegendMade> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    if !c.removed.is_empty() {
        let gone = delete::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesDelete {
                uids: c.removed.clone(),
                expected_revision: None,
            },
        );
        if !matches!(gone, CommandResult::Completed { .. }) {
            return crate::trim::relay(gone);
        }
    }
    let made = create::execute(
        &mut ExecutionContext::new(cx.doc),
        EntitiesCreate {
            layer_id: input.layer_id,
            objects: c.objects,
            operation: None,
            expected_revision: None,
        },
    );
    match made {
        CommandResult::Completed { output, .. } => CommandResult::Completed {
            output: ColorLegendMade {
                rows: c.rows,
                created: output.created,
                removed: c.removed,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        other => crate::trim::relay(other),
    }
}

/// Draws the legend of the rooms on `level` (every room's: none) with its top left at `at`, on `layer`, through the
/// command; how many rows it has, or why not.
pub fn draw(
    doc: &mut Document,
    level: Option<&str>,
    at: Vec2,
    layer: &str,
) -> Result<usize, String> {
    let input = LegendsColors {
        at,
        layer_id: layer.to_owned(),
        level: level.map(str::to_owned),
        height: None,
        expected_revision: None,
    };
    match execute(&mut ExecutionContext::new(doc), input) {
        CommandResult::Completed { output, .. } => Ok(output.rows.len()),
        other => Err(crate::said_of(other)
            .into_iter()
            .next()
            .unwrap_or_else(|| "Renk planının lejandı yazılamadı.".into())),
    }
}

#[cfg(test)]
mod tests {
    /// A room area that is a half at the digits shown is written as the room's own tag writes it (docs/adr/0149,
    /// docs/adr/9401 §9): 12.125 m² is 12,13, not 12,12.
    #[test]
    fn a_half_is_written_by_the_display_rule() {
        assert_eq!(
            super::row_words("Konut", 3, 12.125),
            "Konut — 3 mahal, 12,13 m²"
        );
        assert_eq!(
            super::row_words("Konut", 1, 36.4),
            "Konut — 1 mahal, 36,40 m²"
        );
    }
}
