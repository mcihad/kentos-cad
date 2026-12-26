//! `cad.layers.set` v1 (docs/adr/0248 §2, 0311 §1–§2, 9507 §11): the layers'
//! flags, as the Katmanlar panel's eye, lock, freeze, name, Etkin katman yap
//! make them: each change one undo step; the active layer is kept in the
//! file but is no edit. The shared cases are in
//! `fixtures/commands/v1/cad.layers.set.json`.

use kentos_commands::{CommandResult, LayerNodeType, LayerSetOperation, LayersChanged, LayersSet};
use kentos_domain::Document;

use crate::ExecutionContext;
use crate::checks::{self, Stop, fail};
use crate::codes;

fn check(doc: &Document, input: &LayersSet) -> Result<(), Stop> {
    use LayerSetOperation as Op;
    let op = input.operation;
    if matches!(
        op,
        Op::Rename | Op::Visible | Op::Locked | Op::Plot | Op::Frozen | Op::Active
    ) && input.layer.is_none()
    {
        return Err(fail(
            codes::NO_LAYER,
            "Katmanı ya da grubu kimliğiyle verin (layer).".into(),
            "layer",
        ));
    }
    if op == Op::Isolate && input.layers.as_ref().is_none_or(Vec::is_empty) {
        return Err(fail(
            codes::NO_LAYERS,
            "Görünecek katmanları ya da grupları kimlikleriyle verin (layers).".into(),
            "layers",
        ));
    }
    if op == Op::Rename && input.name.as_deref().is_none_or(checks::is_blank) {
        return Err(fail(
            codes::EMPTY_NAME,
            "Katmanın adı boş olamaz; bir ad yazın.".into(),
            "name",
        ));
    }
    if matches!(
        op,
        Op::Visible | Op::Locked | Op::Plot | Op::Frozen | Op::ViewportFrozen
    ) && input.value.is_none()
    {
        return Err(fail(
            codes::NO_VALUE,
            "Açık mı kapalı mı olduğunu value ile verin (true ya da false).".into(),
            "value",
        ));
    }
    if op == Op::Describe
        && let Some(text) = described(input)
        && let Some(problem) = kentos_commands::layer_description_problem(text)
    {
        return Err(fail(
            codes::INVALID_DESCRIPTION,
            format!("Açıklama yazılamadı: {problem}."),
            "description",
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let known = |id: &str, path: &str| {
        doc.layers().get(id).ok_or_else(|| {
            fail(
                codes::LAYER_NOT_FOUND,
                format!(
                    "“{id}” kimlikli katman ya da grup çizimde yok. Var olan bir düğümün kimliğini verin."
                ),
                path,
            )
        })
    };
    if let Some(id) = input.layer.as_deref().filter(|_| {
        !matches!(
            op,
            Op::Isolate | Op::ShowAll | Op::ThawAll | Op::Unisolate | Op::Previous
        )
    }) {
        let n = known(id, "layer")?;
        if op == Op::Rename
            && n.kind == LayerNodeType::Layer
            && let Some(problem) = input
                .name
                .as_deref()
                .and_then(|name| doc.layers().name_refused(Some(id), name))
        {
            return Err(fail(codes::INVALID_LAYER_NAME, problem, "name"));
        }
        if op == Op::Plot
            && input.value == Some(true)
            && n.kind == LayerNodeType::Layer
            && kentos_commands::layer_name::is_defpoints(&n.name)
        {
            return Err(fail(
                codes::LAYER_REFUSED,
                format!(
                    "“{}” katmanı hiç yazdırılmaz: ölçülerin tanım noktaları onun üstündedir. Yazdırılacak nesneleri başka bir katmana taşıyın.",
                    n.name
                ),
                "layer",
            ));
        }
        if op == Op::Active {
            if n.kind == LayerNodeType::Group {
                return Err(fail(
                    codes::NOT_A_LAYER,
                    format!(
                        "“{}” bir katman grubu; etkin katman yalnız bir katman olur. Grubun bir katmanını verin.",
                        n.name
                    ),
                    "layer",
                ));
            }
            if doc.layers().is_frozen(id) {
                return Err(fail(
                    codes::LAYER_FROZEN,
                    format!(
                        "“{}” dondurulmuş; etkin katman olamaz. Önce katmanı ya da grubunu çözün.",
                        n.name
                    ),
                    "layer",
                ));
            }
        }
        if op == Op::Frozen && input.value == Some(true) {
            let active = doc.layers().active();
            let holds = doc.layers().leaves_of(id).iter().any(|l| l.id == active);
            if holds {
                let what = match n.kind {
                    LayerNodeType::Group => format!("“{}” grubu etkin katmanı içeriyor", n.name),
                    LayerNodeType::Layer => format!("“{}” etkin katman", n.name),
                };
                return Err(fail(
                    codes::ACTIVE_FROZEN,
                    format!(
                        "{what}; etkin katman dondurulamaz. Önce başka bir katmanı etkin yapın."
                    ),
                    "layer",
                ));
            }
        }
    }
    if op == Op::Isolate {
        for (i, id) in input.layers.iter().flatten().enumerate() {
            known(id, &format!("layers[{i}]"))?;
        }
    }
    Ok(())
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &LayersSet) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would do, on a reading copy; the drawing is left as it is.
pub fn plan(cx: &ExecutionContext<'_>, input: &LayersSet) -> CommandResult<LayersChanged> {
    if let Err(stop) = check(cx.doc, input) {
        return stop.into();
    }
    let mut copy = cx.doc.reading_copy();
    let mut output = write(&mut copy, input);
    // A reading copy has no history of its own.
    if input.operation == LayerSetOperation::Previous {
        output.changed = cx.doc.has_previous_layers();
    }
    output.revision = cx.doc.revision().to_string();
    CommandResult::Completed {
        output,
        warnings: Vec::new(),
    }
}

/// Makes the change: one undo step when it changes the tree.
pub fn execute(cx: &mut ExecutionContext<'_>, input: LayersSet) -> CommandResult<LayersChanged> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_LAYERS_SET,
        kentos_commands::CAD_LAYERS_SET_VERSION,
        input,
        write_execute,
    )
}

/// [`execute`]'s write; `call::recorded` runs it as one step of the
/// document, all or nothing, and journals it (docs/adr/0253 §1, §3).
fn write_execute(cx: &mut ExecutionContext<'_>, input: LayersSet) -> CommandResult<LayersChanged> {
    if let Err(stop) = check(cx.doc, &input) {
        return stop.into();
    }
    CommandResult::Completed {
        output: write(cx.doc, &input),
        warnings: Vec::new(),
    }
}

/// The description given, trimmed; none when it is empty.
fn described(input: &LayersSet) -> Option<&str> {
    input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

fn write(doc: &mut Document, input: &LayersSet) -> LayersChanged {
    use LayerSetOperation as Op;
    let id = input.layer.as_deref().unwrap_or_default();
    let value = input.value.unwrap_or(false);
    let changed = match input.operation {
        Op::Rename => doc.rename_layer(id, input.name.as_deref().unwrap_or_default()),
        Op::Visible => doc.set_layer_visible(id, value),
        Op::Locked => doc.set_layer_locked(id, value),
        Op::Plot => doc.set_layer_plot(id, value),
        Op::Frozen => doc.set_layer_frozen(id, value),
        Op::ViewportFrozen => doc.set_layer_viewport_frozen(id, value),
        Op::Describe => doc.describe_layer(id, described(input)),
        Op::ThawAll => doc.thaw_all_layers(),
        Op::Unisolate => doc.unisolate_layers(),
        Op::Active => {
            let before = doc.layers().active() != id;
            doc.set_active_layer(id) && before
        }
        Op::Isolate => doc.isolate_layers(input.layers.as_deref().unwrap_or_default()),
        Op::ShowAll => doc.show_all_layers(),
        Op::Previous => doc.previous_layers(),
    };
    LayersChanged {
        changed,
        active: doc.layers().active().to_owned(),
        revision: doc.revision().to_string(),
    }
}
