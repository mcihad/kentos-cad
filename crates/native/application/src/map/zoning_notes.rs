//! `cad.zoning.notes.write` v1 (Plan notları, docs/adr/9255 §27): a zoning plan's notes drawn as its notes block, a
//! title and one multi-line text, the notes kept in the text's attributes and read back from them. Written again, the
//! old block goes first, by the drawing's rules (docs/adr/9401 §10), in the same step. The headless server, Python and
//! MCP run it from the catalog; the shared cases are `fixtures/commands/v1/cad.zoning.notes.write.json`
//! (`scripts/fixtures/zoning_notes_cases.py`).

use kentos_commands::{
    CommandResult, CommandWarning, EntitiesCreate, EntitiesDelete, Entity, EntityGeometry,
    MAX_PLAN_NOTE_CHARS, MAX_PLAN_NOTES, NewObject, PLAN_NOTES_ATTR, TextAlign, Vec2,
    ZoningNotesPlan, ZoningNotesWrite, ZoningNotesWritten,
};
use kentos_domain::Document;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete, zoning_analysis, zoning_roads};

/// The undo step's name.
pub const STEP: &str = "Plan notları";
/// The block's title.
pub const TITLE: &str = "PLAN NOTLARI";
/// The text's height and the box's width on paper when none is given, mm; their limits.
pub const HEIGHT: f64 = 2.5;
pub const MAX_HEIGHT: f64 = 50.0;
pub const WIDTH: f64 = 150.0;
pub const WIDTH_RANGE: (f64, f64) = (20.0, 1000.0);
/// The title's and the text's `PLAN_NOTES_ATTR` values.
const TITLE_MARK: &str = "başlık";
const TEXT_MARK: &str = "metin";

/// A note's attribute on the notes' text: `Not 1`, `Not 2` …
fn note_key(n: usize) -> String {
    format!("Not {n}")
}

/// The plan's notes as the drawing keeps them, in order; none without a notes block.
pub fn notes(doc: &Document) -> Vec<String> {
    let Some(text) = doc
        .entities()
        .find(|e| e.base().attrs.get(PLAN_NOTES_ATTR).map(String::as_str) == Some(TEXT_MARK))
    else {
        return Vec::new();
    };
    (1..)
        .map_while(|n| text.base().attrs.get(&note_key(n)).cloned())
        .collect()
}

/// The old block's title: its place and layer.
fn old_title(doc: &Document) -> Option<(Vec2, String)> {
    doc.entities().find_map(|e| match e {
        Entity::Text(t)
            if e.base().attrs.get(PLAN_NOTES_ATTR).map(String::as_str) == Some(TITLE_MARK) =>
        {
            Some((t.p, e.base().layer_id.clone()))
        }
        _ => None,
    })
}

/// The plan boundary's top right corner.
fn boundary_corner(doc: &Document) -> Option<Vec2> {
    let areas = zoning_analysis::boundary(doc);
    let pts = areas.iter().flat_map(|a| a.outer.pts.iter());
    let (mut x, mut y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in pts {
        x = x.max(p.x);
        y = y.max(p.y);
    }
    (x.is_finite() && y.is_finite()).then_some(Vec2 { x, y })
}

fn object(
    geometry: EntityGeometry,
    attrs: std::collections::BTreeMap<String, String>,
) -> NewObject {
    NewObject {
        geometry,
        color: None,
        line_weight: None,
        line_type: None,
        line_pattern: None,
        attrs: Some(attrs),
        label: None,
        label_of: None,
        label_scale: None,
        symbol: None,
        order: None,
        transparency: None,
        background: None,
    }
}

fn text(at: Vec2, words: String, height: f64, box_width: Option<f64>) -> EntityGeometry {
    EntityGeometry::Text {
        layout: None,
        annotative: None,
        p: at,
        text: words,
        height,
        rotation: 0.0,
        align: Some(TextAlign::TopLeft),
        width_factor: None,
        mask: false,
        box_width,
        line_spacing: None,
        runs: Vec::new(),
        face: Default::default(),
        path: None,
        z: None,
    }
}

/// What may be written: the objects, their layer and the old block's objects.
struct Checked {
    objects: Vec<NewObject>,
    layer: String,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn invalid(message: String, path: Option<String>) -> Stop {
    Stop::failed(error(codes::INVALID_INPUT, message, path))
}

fn check(doc: &Document, input: &ZoningNotesWrite) -> Result<Checked, Stop> {
    if input.notes.len() > MAX_PLAN_NOTES {
        return Err(invalid(
            format!(
                "Plan notları en çok {MAX_PLAN_NOTES} nottur; {} verildi.",
                input.notes.len()
            ),
            Some("notes".into()),
        ));
    }
    for (i, note) in input.notes.iter().enumerate() {
        if note.trim().is_empty() {
            return Err(invalid(
                format!("{}. not boş; boş notu listeden çıkarın.", i + 1),
                Some(format!("notes[{i}]")),
            ));
        }
        if note.chars().count() > MAX_PLAN_NOTE_CHARS {
            return Err(invalid(
                format!(
                    "{}. not {MAX_PLAN_NOTE_CHARS} karakterden uzun; iki nota bölün.",
                    i + 1
                ),
                Some(format!("notes[{i}]")),
            ));
        }
    }
    let old = old_title(doc);
    let height = input.height.unwrap_or(HEIGHT);
    let h = height / 1000.0 * doc.settings().plot_scale;
    let at = match (input.at, &old) {
        (Some(at), _) => Some(at),
        (None, Some((p, _))) => Some(*p),
        (None, None) => boundary_corner(doc).map(|c| Vec2 {
            x: c.x + 2.0 * h,
            y: c.y,
        }),
    };
    let Some(at) = at.or((input.notes.is_empty()).then_some(Vec2 { x: 0.0, y: 0.0 })) else {
        return Err(invalid(
            "Plan notlarının yeri yok: planın sınırı da eski notlar da yok. Yerini (at) verin."
                .into(),
            Some("at".into()),
        ));
    };
    if let Some(p) = input.at {
        checks::point(p, "Plan notlarının yerinin", "at")?;
    }
    checks::finite(
        height,
        "Plan notlarının yazı yüksekliği",
        "Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
        "height",
    )?;
    let width = input.width.unwrap_or(WIDTH);
    checks::finite(
        width,
        "Plan notlarının genişliği",
        "Genişliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
        "width",
    )?;
    if !(height > 0.0 && height <= MAX_HEIGHT) {
        return Err(Stop::failed(error(
            codes::INVALID_HEIGHT,
            format!(
                "Plan notlarının yazı yüksekliği sıfırdan büyük, en çok {MAX_HEIGHT} mm olmalı; {height} verildi."
            ),
            Some("height".into()),
        )));
    }
    if !(WIDTH_RANGE.0..=WIDTH_RANGE.1).contains(&width) {
        return Err(invalid(
            format!(
                "Plan notlarının genişliği {} ile {} mm arasında olmalı; {width} verildi.",
                WIDTH_RANGE.0, WIDTH_RANGE.1
            ),
            Some("width".into()),
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let layer = input
        .layer_id
        .clone()
        .or_else(|| old.as_ref().map(|(_, l)| l.clone()))
        .or_else(|| zoning_roads::class_layer(doc, "plan-notu"))
        .unwrap_or_else(|| doc.layers().active().to_owned());
    let warnings = if input.notes.is_empty() {
        Vec::new()
    } else {
        checks::layer(doc, &layer)?
    };
    let removed = crate::marks::marked(doc, PLAN_NOTES_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski plan notları", &name),
            None,
        ))
    })?;
    let mut objects = Vec::new();
    if !input.notes.is_empty() {
        let mark = |what: &str| {
            std::iter::once((PLAN_NOTES_ATTR.to_owned(), what.to_owned()))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        objects.push(object(
            text(at, TITLE.into(), 1.2 * h, None),
            mark(TITLE_MARK),
        ));
        let mut attrs = mark(TEXT_MARK);
        let mut lines = Vec::with_capacity(input.notes.len());
        for (i, note) in input.notes.iter().enumerate() {
            let note = note.trim();
            attrs.insert(note_key(i + 1), note.to_owned());
            lines.push(format!("{}. {note}", i + 1));
        }
        let body = Vec2 {
            x: at.x,
            y: at.y - 2.4 * h,
        };
        let box_width = width / 1000.0 * doc.settings().plot_scale;
        objects.push(object(
            text(body, lines.join("\n"), h, Some(box_width)),
            attrs,
        ));
    }
    Ok(Checked {
        objects,
        layer,
        removed,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningNotesWrite) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &ZoningNotesWrite) -> CommandResult<ZoningNotesPlan> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningNotesPlan {
                objects: c.objects,
                removed: c.removed,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old block away and draws the new one as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningNotesWrite,
) -> CommandResult<ZoningNotesWritten> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_NOTES_WRITE,
        kentos_commands::CAD_ZONING_NOTES_WRITE_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningNotesWrite,
) -> CommandResult<ZoningNotesWritten> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    let count = u32::try_from(input.notes.len()).unwrap_or(u32::MAX);
    if c.objects.is_empty() && c.removed.is_empty() {
        return CommandResult::Completed {
            output: ZoningNotesWritten {
                notes: 0,
                created: Vec::new(),
                removed: Vec::new(),
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        };
    }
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
    let mut created = Vec::new();
    if !c.objects.is_empty() {
        let made = create::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesCreate {
                layer_id: c.layer,
                objects: c.objects,
                operation: None,
                expected_revision: None,
            },
        );
        match made {
            CommandResult::Completed { output, .. } => created = output.created,
            other => return crate::trim::relay(other),
        }
    }
    CommandResult::Completed {
        output: ZoningNotesWritten {
            notes: count,
            created,
            removed: c.removed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
