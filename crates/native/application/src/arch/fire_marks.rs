//! `cad.arch.escapes` v1, Kaçış yolları çizimi (docs/adr/8035 §2; M35): the walks the fire rules measure
//! (`fire_audit::walks`) drawn on the plan of a storey, each from its farthest point to its exit: a line, an arrowhead at the exit and what it measured
//! against its limit (“tek yön 28,07 m > 15,00 m”).
//!
//! - A walk that breaks its limit is red, one that keeps it green; one the regulation does not ask (a dwelling
//!   building of four storeys or fewer, BYKHY 48/1) grey.
//! - Each mark carries the attribute `Kaçış` (its walk's words); drawn again, the old marks are taken away first, every
//!   storey's: the plan shows one storey's walks at a time.
//! - The marks are plain lines and texts: they do not follow the drawing; the tool is run again after a change.
//! - Kaçış yolları writes through the command; the headless host, Python and MCP run it from the catalog. The shared
//!   cases are `fixtures/commands/v1/cad.arch.escapes.json` (`scripts/fixtures/escape_marks_cases.py`).

use kentos_commands::{
    ArchEscapes, CommandResult, CommandWarning, ESCAPE_MARK_ATTR, EntitiesCreate, EntitiesDelete,
    EntityGeometry, EscapeWalk, EscapesDrawn, EscapesPlan, NewObject, TextAlign, TextFace,
};
use kentos_domain::Document;
use kentos_geometry_core::Vec2 as V;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete};

/// The attribute the marks carry: what a new drawing takes away.
pub const MARK_ATTR: &str = ESCAPE_MARK_ATTR;
/// The undo step's name.
pub const STEP: &str = "Kaçış yolları";
/// A walk that keeps its limit.
pub const KEPT_COLOR: &str = "#2e7d32";
/// A walk that breaks it.
pub const OVER_COLOR: &str = "#d32f2f";
/// A walk the regulation does not ask.
pub const UNASKED_COLOR: &str = "#757575";

/// What a drawing wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    pub walks: usize,
    pub over: usize,
}

/// Metres with a decimal comma, as a plan writes them: “28,07”. By the display rule (docs/adr/0149).
fn comma(v: f64) -> String {
    kentos_geometry_core::display::fixed_comma(v, 2)
}

/// A walk's words on the plan: “tek yön 28,07 m > 15,00 m”, “daire içi 12,40 m ≤ 20,00 m”, “9,80 m”.
pub fn words(w: &crate::fire_audit::Walk) -> String {
    match w.limit {
        Some(limit) => format!(
            "{} {} m {} {} m",
            w.words,
            comma(w.measure),
            if w.over { ">" } else { "≤" },
            comma(limit)
        ),
        None => format!("{} m", comma(w.length)),
    }
}

/// What may be written: the walks, the marks and the old marks.
struct Checked {
    walks: Vec<crate::fire_audit::Walk>,
    objects: Vec<NewObject>,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn check(doc: &Document, input: &ArchEscapes) -> Result<Checked, Stop> {
    checks::revision(doc, input.expected_revision.as_deref())?;
    let level = input.level.as_deref();
    if let Some(id) = level {
        let known = doc
            .settings()
            .arch
            .as_ref()
            .is_some_and(|a| a.levels.iter().any(|l| l.id == id));
        if !known {
            return Err(checks::fail(
                codes::LEVEL_NOT_FOUND,
                format!("Projede “{id}” kimlikli kat yok; projenin katlarından birini verin."),
                "level",
            ));
        }
    }
    let warnings = checks::layer(doc, &input.layer_id)?;
    let removed = crate::marks::marked(doc, MARK_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski kaçış yolları", &name),
            None,
        ))
    })?;
    let walks: Vec<crate::fire_audit::Walk> = crate::fire_audit::walks(doc)
        .into_iter()
        .filter(|w| level.is_none() || w.level.as_deref() == level)
        .filter(|w| w.path.len() >= 2)
        .collect();
    let height = 2.5 / 1000.0 * doc.settings().plot_scale;
    let point = |v: V| kentos_commands::Vec2 { x: v.x, y: v.y };
    let mut objects = Vec::new();
    for w in &walks {
        let color = match (w.limit, w.over) {
            (None, _) => UNASKED_COLOR,
            (Some(_), true) => OVER_COLOR,
            (Some(_), false) => KEPT_COLOR,
        };
        let object = |geometry: EntityGeometry| NewObject {
            geometry,
            color: Some(color.to_owned()),
            line_weight: None,
            line_type: None,
            line_pattern: None,
            attrs: Some(std::iter::once((MARK_ATTR.to_owned(), w.words.to_owned())).collect()),
            label: None,
            label_of: None,
            label_scale: None,
            symbol: None,
            order: None,
            transparency: None,
            background: None,
        };
        let polyline = |pts: Vec<V>| EntityGeometry::Polyline {
            pts: pts.into_iter().map(point).collect(),
            bulges: None,
            zs: None,
            ms: None,
            parts: None,
            closed: false,
            widths: None,
        };
        objects.push(object(polyline(w.path.clone())));
        // The arrowhead at the exit: two strokes 25° off the last leg, as long as the text is high.
        let (a, b) = (w.path[w.path.len() - 2], w.path[w.path.len() - 1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = kentos_num::hypot(dx, dy);
        if len > 1e-9 {
            let (ux, uy) = (dx / len, dy / len);
            let s = height * 1.4;
            let side = |k: f64| {
                let (c, n) = (
                    kentos_num::cos(25f64.to_radians()),
                    kentos_num::sin(25f64.to_radians()) * k,
                );
                V::new(b.x - s * (ux * c - uy * n), b.y - s * (uy * c + ux * n))
            };
            objects.push(object(polyline(vec![side(1.0), b, side(-1.0)])));
        }
        // What it measured, over its start, running the way the walk leaves it: into the room, not over the
        // neighbour's words beyond the wall.
        let p = w.path[0];
        let align = if w.path[1].x < p.x - 1e-9 {
            TextAlign::BottomRight
        } else {
            TextAlign::BottomLeft
        };
        objects.push(object(EntityGeometry::Text {
            layout: None,
            annotative: None,
            p: kentos_commands::Vec2 {
                x: p.x,
                y: p.y + height * 0.5,
            },
            text: words(w),
            height,
            rotation: 0.0,
            align: Some(align),
            width_factor: None,
            mask: true,
            box_width: None,
            line_spacing: None,
            runs: Vec::new(),
            face: TextFace::default(),
            path: None,
            z: None,
        }));
    }
    Ok(Checked {
        walks,
        objects,
        removed,
        warnings,
    })
}

fn walks_of(walks: &[crate::fire_audit::Walk]) -> Vec<EscapeWalk> {
    walks
        .iter()
        .map(|w| EscapeWalk {
            level: w.level.clone(),
            kind: w.words.to_owned(),
            text: words(w),
            length: w.length,
            measure: w.measure,
            limit: w.limit,
            over: w.over,
        })
        .collect()
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ArchEscapes) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &ArchEscapes) -> CommandResult<EscapesPlan> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: EscapesPlan {
                walks: walks_of(&c.walks),
                objects: c.objects,
                removed: c.removed,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old marks away and draws the walks as one undo step.
pub fn execute(cx: &mut ExecutionContext<'_>, input: ArchEscapes) -> CommandResult<EscapesDrawn> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ARCH_ESCAPES,
        kentos_commands::CAD_ARCH_ESCAPES_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(cx: &mut ExecutionContext<'_>, input: ArchEscapes) -> CommandResult<EscapesDrawn> {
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
    let created = if c.objects.is_empty() {
        Vec::new()
    } else {
        match create::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesCreate {
                layer_id: input.layer_id,
                objects: c.objects,
                operation: None,
                expected_revision: None,
            },
        ) {
            CommandResult::Completed { output, .. } => output.created,
            other => return crate::trim::relay(other),
        }
    };
    CommandResult::Completed {
        output: EscapesDrawn {
            walks: walks_of(&c.walks),
            created,
            removed: c.removed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}

/// Draws `level`'s walks (every storey's when none) on the active layer through the command; what was drawn, or why
/// not.
pub fn draw(doc: &mut Document, level: Option<&str>) -> Result<Drawn, String> {
    let input = ArchEscapes {
        layer_id: doc.layers().active().to_owned(),
        level: level.map(str::to_owned),
        expected_revision: None,
    };
    match execute(&mut ExecutionContext::new(doc), input) {
        CommandResult::Completed { output, .. } => Ok(Drawn {
            walks: output.walks.len(),
            over: output.walks.iter().filter(|w| w.over).count(),
        }),
        other => Err(crate::said_of(other)
            .into_iter()
            .next()
            .unwrap_or_else(|| "Kaçış yolları yazılamadı.".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_says_its_measure_against_its_limit() {
        let w = crate::fire_audit::Walk {
            level: None,
            path: vec![V::new(0.0, 0.0), V::new(28.07, 0.0)],
            length: 28.07,
            measure: 28.07,
            limit: Some(15.0),
            words: "tek yön",
            over: true,
        };
        assert_eq!(words(&w), "tek yön 28,07 m > 15,00 m");
        let kept = crate::fire_audit::Walk {
            over: false,
            measure: 12.4,
            limit: Some(20.0),
            words: "daire içi",
            ..w.clone()
        };
        assert_eq!(words(&kept), "daire içi 12,40 m ≤ 20,00 m");
        let unasked = crate::fire_audit::Walk {
            limit: None,
            length: 9.8,
            ..w
        };
        assert_eq!(words(&unasked), "9,80 m");
    }

    /// A measure that is a half at the digits shown is written as the display rule writes it everywhere else
    /// (docs/adr/0149, docs/adr/9401 §9): a half away from zero, not to the even digit.
    #[test]
    fn a_half_is_written_by_the_display_rule() {
        let w = crate::fire_audit::Walk {
            level: None,
            path: vec![V::new(0.0, 0.0), V::new(28.125, 0.0)],
            length: 28.125,
            measure: 28.125,
            limit: Some(15.125),
            words: "tek yön",
            over: true,
        };
        assert_eq!(words(&w), "tek yön 28,13 m > 15,13 m");
    }
}
