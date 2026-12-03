//! Proje ayarları › Genel › Kot › Çalışma kotu (docs/adr/9407 §4, decision 12): the elevation a vertex without a Z
//! takes when a command asks about vertices with Zs and vertices without in one object and the answer is “Çalışma
//! kotunu ver”. Kaydet writes it through `cad.settings.set`, as Python and MCP do; no object changes. 0 is the default
//! and is not written.

use kentos_ui::widget::number::{Unit, units};

use super::*;

/// What the row says under its name.
const NOTE: &str = "Z'li ve Z'siz köşe bir nesnede birleşince komut sorar; “Çalışma kotunu ver” Z'siz köşelere bu \
                    kotu verir. Nesneleri değiştirmez; öntanımı 0'dır.";

/// A centimetre drawing's units, an inch drawing's and a foot drawing's: the field's first, the others may be typed
/// (`1 m + 20 cm`).
const CM: &[Unit] = &[
    Unit::new("cm", 0.01),
    Unit::new("mm", 0.001),
    Unit::new("m", 1.0),
];
const IN: &[Unit] = &[Unit::new("in", 0.0254), Unit::new("ft", 0.3048)];
const FT: &[Unit] = &[Unit::new("ft", 0.3048), Unit::new("in", 0.0254)];

/// The field's units, the drawing's first, and its arrows' step in that unit. The elevation is kept in metres as the
/// geometry is; the unit is where it is typed and read (docs/adr/0165 §2).
fn units_of(unit: DrawingUnit) -> (&'static [Unit], f64) {
    match unit {
        DrawingUnit::M => (units::LENGTH, 0.1),
        DrawingUnit::Cm => (CM, 10.0),
        DrawingUnit::Mm => (units::MILLIMETRE, 100.0),
        DrawingUnit::In => (IN, 1.0),
        DrawingUnit::Ft => (FT, 0.1),
    }
}

/// The row: the draft's elevation in the drawing's unit.
pub(super) fn view(s: &State) -> Element<'_, Message> {
    let (units, step) = units_of(Format::of(&s.settings).unit);
    group(
        "Kot",
        setting(
            "Çalışma kotu",
            Some(NOTE),
            NumberInput::new(s.settings.working_elevation(), |z| {
                event(Event::WorkingElevation(z))
            })
            .units(units)
            .step(step)
            // The field rounds what it takes to its decimals: six, its most, so that an elevation typed to the
            // tenth of a millimetre is kept, not rounded to the drawing's shown decimals (CLAUDE.md §5).
            .decimals(6)
            .point()
            .width(180),
        ),
    )
}

/// The draft as the elevation typed leaves it: 0 is none, a number that is not finite is not taken.
pub(super) fn typed(d: &mut ProjectSettings, z: f64) {
    if z.is_finite() {
        d.working_elevation = (z != 0.0).then_some(z);
    }
}

/// Kaydet's write: the draft's elevation through `cad.settings.set` when it is not the drawing's; the command's words
/// when it refuses it.
pub(super) fn save(model: &mut kentos_domain::Document, draft: Option<f64>) -> Result<(), String> {
    if draft == model.settings().working_elevation {
        return Ok(());
    }
    match kentos_native_application::settings_set::execute(
        &mut kentos_native_application::ExecutionContext::new(model),
        kentos_commands::SettingsSet {
            working_elevation: Some(draft.unwrap_or(0.0)),
            ..Default::default()
        },
    ) {
        kentos_commands::CommandResult::Failed { error }
        | kentos_commands::CommandResult::Conflict { error }
        | kentos_commands::CommandResult::NeedsInput { error } => Err(error.message),
        // A local command is never queued nor cancelled.
        kentos_commands::CommandResult::Completed { .. }
        | kentos_commands::CommandResult::Queued { .. }
        | kentos_commands::CommandResult::Cancelled => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_elevation_is_the_drafts_and_zero_takes_it_away() {
        let mut d = crate::files_testing::empty_drawing().settings().clone();
        d.working_elevation = None;
        typed(&mut d, -3.5);
        assert_eq!(d.working_elevation, Some(-3.5));
        typed(&mut d, f64::NAN);
        assert_eq!(
            d.working_elevation,
            Some(-3.5),
            "a number that is not finite is not taken"
        );
        typed(&mut d, 0.0);
        assert_eq!(d.working_elevation, None);
        assert_eq!(d.working_elevation(), 0.0);
    }
}
