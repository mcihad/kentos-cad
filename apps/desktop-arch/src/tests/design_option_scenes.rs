//! The pictures and the window's acceptance of docs/adr/0788 (Tasarım seçenekleri): the shared cases' flat
//! (`fixtures/commands/v1/cad.options.edit.json` `setup`); its kitchen selected in Tasarım seçenekleri with the new
//! set's name typed; the set with A and a copy B whose partition and counter moved, B chosen and compared with A; the
//! plan drawing A while A is primary and B once B is; a named view whose recipe shows B in Görünümler. `tools_screens`
//! takes them in both themes at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=secenek-tanimla,secenek-pencere,secenek-plan-a,secenek-plan-b,secenek-tarif cargo test -p kentos-desktop --lib tools_screens::screens -- --ignored --nocapture
//! ```
//!
//! And docs/adr/0808's combinations: the kitchen's and the note's options saved as two proposals in the window's
//! Bileşimler, the second applied (the plan draws B), a view's recipe showing a proposal:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=bilesim-pencere,bilesim-uygulandi,bilesim-tarif cargo test -p kentos-desktop --lib tools_screens::screens -- --ignored --nocapture
//! ```
//!
//! And docs/adr/0809's comparison of two combinations: Teklif 1 against Teklif 2 in Bileşimler, set by set:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=bilesim-karsilastir cargo test -p kentos-desktop --lib tools_screens::screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use crate::arch;
use crate::arch::ArchState;
use kentos_domain::Slot;
use serde_json::{Value, json};

use crate::app::{App, Message};
use crate::design_options_window::Event;
use crate::files_testing::make_cad;
use crate::tools_scenes::run;
use crate::tools_screens::Scene;

const CASES: &str = include_str!("../../../../fixtures/commands/v1/cad.options.edit.json");

fn open(app: &mut App) {
    let file: Value = serde_json::from_str(CASES).expect("the cases");
    let snapshot: kentos_commands::DocumentSnapshotV2 =
        serde_json::from_value(file["setup"].clone()).expect("the drawing reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    make_cad(app);
    app.draft.snap = false;
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: -0.8,
            min_y: -1.6,
            max_x: 6.8,
            max_y: 4.8,
        },
        24.0,
    );
}

fn command(app: &mut App, name: &str, input: Value) -> Value {
    let doc = app.document.as_mut().expect("a drawing");
    let answer = kentos_native_application::registry::run(
        &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
        name,
        kentos_commands::CallOp::Execute,
        input,
    )
    .expect("runs");
    assert_eq!(answer["status"], "completed", "{name}: {answer}");
    answer
}

fn event(app: &mut App, e: Event) {
    let _ = app.update(Message::from(arch::Event::DesignOptions(e)));
}

/// The kitchen's objects selected, Tasarım seçenekleri open with the name typed: Seçimden tanımla is the next press.
fn define(app: &mut App) {
    open(app);
    app.selection.set((5..=9).map(Slot));
    run(app, "arch.options");
    event(app, Event::Name("Mutfak".into()));
}

/// The set with A and B: B's partition 40 cm right (its door with it), its counter 30 cm right.
fn two(app: &mut App) -> Vec<String> {
    define(app);
    event(app, Event::Define);
    event(app, Event::Copy);
    event(app, Event::Close);
    app.selection.set(Vec::<Slot>::new());
    let set = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .arch_options()[0]
        .clone();
    let b = set.options[1].members.clone();
    for (uid, dx) in [(&b[0], 0.4), (&b[4], 0.3)] {
        command(
            app,
            "cad.entities.transform",
            json!({"uids": [uid], "transform": {"kind": "move", "dx": dx, "dy": 0.0}}),
        );
    }
    b
}

/// Tasarım seçenekleri on the set, B chosen: its facts, the comparison with A, the plan of Kabul et.
fn window(app: &mut App) {
    two(app);
    run(app, "arch.options");
    event(app, Event::Option(1));
}

/// The plan while A is primary: B is not drawn.
fn plan_a(app: &mut App) {
    two(app);
}

/// B made primary: the plan draws B's partition and counter, A's are not drawn.
fn plan_b(app: &mut App) {
    two(app);
    run(app, "arch.options");
    event(app, Event::Option(1));
    event(app, Event::Primary);
    event(app, Event::Close);
}

/// Görünümler on a view whose recipe shows B while A stays primary.
fn recipe(app: &mut App) {
    two(app);
    command(
        app,
        "cad.views.edit",
        json!({"edit": {"kind": "save", "name": "Mutfak B", "center": {"x": 3.0, "y": 2.0}, "width": 8.0, "height": 6.0}}),
    );
    command(
        app,
        "cad.views.edit",
        json!({"edit": {"kind": "recipe", "name": "Mutfak B", "recipe": {"level": {"id": "zemin"}, "options": [{"set": "mutfak", "option": "b"}]}}}),
    );
    let _ = app.update(Message::Run("view.namedViews"));
    let _ = app.update(crate::views::msg(crate::views::Event::Choose(
        "Mutfak B".into(),
    )));
}

/// The kitchen's set and a note's (the text at 1, 1 as A, its copy moved down as B), two proposals saved:
/// Teklif 1 the primaries, Teklif 2 the kitchen's B and the note's B.
fn proposals(app: &mut App) {
    two(app);
    command(
        app,
        "cad.options.edit",
        json!({"operation": {"kind": "define", "name": "Not", "uids": ["0192f5a1-7880-7000-8000-00000000000d"]}}),
    );
    let copied = command(
        app,
        "cad.options.edit",
        json!({"operation": {"kind": "copy", "set": "not", "option": "a"}}),
    );
    let b = copied["output"]["created"][0].clone();
    command(
        app,
        "cad.entities.transform",
        json!({"uids": [b], "transform": {"kind": "move", "dx": 0.0, "dy": -0.5}}),
    );
    command(
        app,
        "cad.options.edit",
        json!({"operation": {"kind": "saveCombo", "name": "Teklif 1"}}),
    );
    command(
        app,
        "cad.options.edit",
        json!({"operation": {"kind": "saveCombo", "name": "Teklif 2", "choices": [{"set": "mutfak", "option": "b"}, {"set": "not", "option": "b"}]}}),
    );
}

/// Tasarım seçenekleri's Bileşimler: the two proposals, Teklif 2 picked.
fn combos_window(app: &mut App) {
    proposals(app);
    run(app, "arch.options");
    event(app, Event::Combo(1));
}

/// Bileşimler's comparison: Teklif 1 picked, compared with Teklif 2 set by set.
fn combos_compared(app: &mut App) {
    proposals(app);
    run(app, "arch.options");
    event(app, Event::Combo(0));
    event(app, Event::Versus(1));
}

/// Teklif 2 applied: the plan draws the kitchen's B and the note's B.
fn combos_applied(app: &mut App) {
    combos_window(app);
    event(app, Event::ComboApply);
    event(app, Event::Close);
}

/// Görünümler on a view whose recipe shows Teklif 2 while the primaries stay A.
fn combos_recipe(app: &mut App) {
    proposals(app);
    command(
        app,
        "cad.views.edit",
        json!({"edit": {"kind": "save", "name": "Teklif 2", "center": {"x": 3.0, "y": 2.0}, "width": 8.0, "height": 6.0}}),
    );
    command(
        app,
        "cad.views.edit",
        json!({"edit": {"kind": "recipe", "name": "Teklif 2", "recipe": {"level": {"id": "zemin"}, "combo": "teklif-2"}}}),
    );
    let _ = app.update(Message::Run("view.namedViews"));
    let _ = app.update(crate::views::msg(crate::views::Event::Choose(
        "Teklif 2".into(),
    )));
}

pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("secenek-tanimla", define),
        ("secenek-pencere", window),
        ("secenek-plan-a", plan_a),
        ("secenek-plan-b", plan_b),
        ("secenek-tarif", recipe),
        ("bilesim-pencere", combos_window),
        ("bilesim-uygulandi", combos_applied),
        ("bilesim-tarif", combos_recipe),
        ("bilesim-karsilastir", combos_compared),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::files_testing::last_said;

    fn shown(app: &App, slot: u32) -> bool {
        app.spatial.store().view_shown(f64::from(slot))
    }

    /// docs/adr/0788 §1, §2: Seçimden tanımla makes the selection A; Seçeneği kopyala adds B; Birincil yap swaps what
    /// the plan draws; Kabul et keeps B and deletes A in one undo step; Kapat writes nothing.
    #[test]
    fn the_window_defines_copies_switches_and_accepts() {
        let mut app = crate::files_testing::app_with_drawing();
        define(&mut app);
        assert_eq!(
            app.dialog,
            Some(crate::arch::dialog(
                crate::arch::ArchDialogKind::DesignOptions
            ))
        );
        event(&mut app, Event::Define);
        let doc = &app.document.as_ref().expect("a drawing").model;
        assert_eq!(doc.arch_options().len(), 1);
        assert_eq!(doc.arch_options()[0].options[0].members.len(), 5);
        event(&mut app, Event::Copy);
        assert!(
            last_said(&app).contains("B seçeneği eklendi"),
            "{}",
            last_said(&app)
        );
        let b_wall = app
            .document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .count() as u32;
        app.spatial
            .sync(&app.document.as_ref().expect("a drawing").model);
        assert!(shown(&app, 5), "A is drawn");
        assert!(!shown(&app, b_wall - 4), "B is not");
        event(&mut app, Event::Option(1));
        event(&mut app, Event::Primary);
        app.spatial
            .sync(&app.document.as_ref().expect("a drawing").model);
        assert!(!shown(&app, 5), "A is not drawn once B is primary");
        assert!(shown(&app, b_wall - 4), "B is");
        let before = app
            .document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .count();
        event(&mut app, Event::Accept);
        let doc = &app.document.as_ref().expect("a drawing").model;
        assert!(doc.arch_options().is_empty());
        assert_eq!(doc.entities().count(), before - 5);
        let doc = &mut app.document.as_mut().expect("a drawing").model;
        doc.undo();
        assert_eq!(doc.arch_options().len(), 1);
        assert_eq!(doc.entities().count(), before);
        event(&mut app, Event::Close);
        assert_eq!(app.dialog, None);
    }

    /// docs/adr/0808: Bileşimler saves the primaries under the typed name, applies a proposal (the plan draws its
    /// options), deletes one; the recipe's Bileşim writes the proposal's id.
    #[test]
    fn the_window_saves_applies_and_deletes_combinations() {
        let mut app = crate::files_testing::app_with_drawing();
        proposals(&mut app);
        run(&mut app, "arch.options");
        event(&mut app, Event::ComboName("Teklif 3".into()));
        event(&mut app, Event::ComboSave);
        let w = app
            .modules
            .arch()
            .design_options
            .as_ref()
            .expect("the window");
        assert_eq!(
            w.combos.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            ["Teklif 1", "Teklif 2", "Teklif 3"]
        );
        assert_eq!(w.combo, 2);
        assert!(w.combos[2].current);
        event(&mut app, Event::Combo(1));
        event(&mut app, Event::ComboApply);
        let doc = &app.document.as_ref().expect("a drawing").model;
        assert_eq!(
            doc.arch_options()
                .iter()
                .map(|s| s.primary.as_str())
                .collect::<Vec<_>>(),
            ["b", "b"]
        );
        assert!(last_said(&app).contains("Teklif 2"), "{}", last_said(&app));
        app.spatial
            .sync(&app.document.as_ref().expect("a drawing").model);
        assert!(!shown(&app, 5), "the kitchen's A is not drawn");
        event(&mut app, Event::Combo(2));
        event(&mut app, Event::ComboDelete);
        let doc = &app.document.as_ref().expect("a drawing").model;
        assert_eq!(doc.option_combos().len(), 2);
        event(&mut app, Event::Close);
        command(
            &mut app,
            "cad.views.edit",
            json!({"edit": {"kind": "save", "name": "Teklif", "center": {"x": 3.0, "y": 2.0}, "width": 8.0, "height": 6.0}}),
        );
        let _ = app.update(Message::Run("view.namedViews"));
        let _ = app.update(crate::views::msg(crate::views::Event::Choose(
            "Teklif".into(),
        )));
        let _ = app.update(crate::views::msg(crate::views::Event::RecipeCombo(Some(1))));
        let _ = app.update(crate::views::msg(crate::views::Event::RecipeApply));
        assert_eq!(
            app.recipe_draft("Teklif").combo.as_deref(),
            Some("teklif-2")
        );
    }

    /// docs/adr/0809: Bileşimler compares the picked proposal with another, set by set; picking the other as the
    /// first swaps them.
    #[test]
    fn the_window_compares_two_combinations() {
        let mut app = crate::files_testing::app_with_drawing();
        proposals(&mut app);
        run(&mut app, "arch.options");
        let w = app
            .modules
            .arch()
            .design_options
            .as_ref()
            .expect("the window");
        assert_eq!((w.combo, w.versus), (0, 1));
        let c = w
            .combos_compared
            .as_ref()
            .expect("compared")
            .as_ref()
            .expect("no refusal");
        assert_eq!((c.a.as_str(), c.b.as_str()), ("teklif-1", "teklif-2"));
        assert_eq!(
            c.sets.iter().map(|s| s.set.as_str()).collect::<Vec<_>>(),
            ["mutfak", "not"]
        );
        assert!(c.sets[0].changed.len() >= 2, "{:?}", c.sets[0]);
        let words = crate::design_options_window::combos_words(c, &w.rows);
        assert!(words.contains("Mutfak A → B"), "{words}");
        event(&mut app, Event::Combo(1));
        let w = app
            .modules
            .arch()
            .design_options
            .as_ref()
            .expect("the window");
        assert_eq!((w.combo, w.versus), (1, 0));
        let c = w
            .combos_compared
            .as_ref()
            .expect("compared")
            .as_ref()
            .expect("no refusal");
        assert_eq!((c.a.as_str(), c.b.as_str()), ("teklif-2", "teklif-1"));
    }

    /// docs/adr/0788 §3: the recipe's Tasarım seçeneği chooses B for the set and Tarifi uygula writes it.
    #[test]
    fn the_recipe_chooses_an_option() {
        let mut app = crate::files_testing::app_with_drawing();
        two(&mut app);
        command(
            &mut app,
            "cad.views.edit",
            json!({"edit": {"kind": "save", "name": "Mutfak B", "center": {"x": 3.0, "y": 2.0}, "width": 8.0, "height": 6.0}}),
        );
        let _ = app.update(Message::Run("view.namedViews"));
        let _ = app.update(crate::views::msg(crate::views::Event::Choose(
            "Mutfak B".into(),
        )));
        let _ = app.update(crate::views::msg(crate::views::Event::RecipeOption(
            0,
            Some(1),
        )));
        let _ = app.update(crate::views::msg(crate::views::Event::RecipeApply));
        let r = app.recipe_draft("Mutfak B");
        assert_eq!(
            r.options,
            vec![kentos_commands::OptionChoice {
                set: "mutfak".into(),
                option: "b".into()
            }]
        );
        assert!(last_said(&app).contains("Mutfak B"), "{}", last_said(&app));
    }
}
