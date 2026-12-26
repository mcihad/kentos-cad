//! The ribbon's own panels as the web's (docs/adr/0089): Giriş's Katmanlar,
//! Şablonlar (docs/adr/0176 §4c) and Özellikler, the contextual Seçim tab
//! with its panel, the current colour of new objects. The sample drawing:
//! Kadastro holds Parsel (active) and Bina (locked); Çizim is hidden.

use kentos_commands::LineType;
use kentos_domain::Slot;

use super::*;
use crate::catalog::catalog;
use crate::files_testing::app_with_drawing;

fn panel(tab: &str, label: &str) -> &'static RibbonPanel {
    catalog()
        .tabs()
        .chain(catalog().contextual())
        .find(|t| t.id == tab)
        .and_then(|t| t.panels.iter().find(|p| p.label == label))
        .unwrap_or_else(|| panic!("{tab} › {label}"))
}

/// The newest object's colour.
fn newest_color(app: &App) -> Option<String> {
    let doc = &app.document.as_ref().expect("a drawing").model;
    let newest = doc.entities().max_by_key(|e| e.base().id).expect("objects");
    newest.base().color.clone()
}

/// A point typed on the command line, as the user would.
fn typed(app: &mut App, text: &str) {
    let _ = app.update(Message::CommandInput(text.to_owned()));
    let _ = app.update(Message::CommandSubmitted);
}

#[test]
fn giris_has_the_webs_katmanlar_sablonlar_and_ozellikler_which_step_down_to_one_button() {
    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    let mut app = app_with_drawing();
    crate::files_testing::make_cad(&mut app);
    // CAD's Giriş has Katmanlar and Özellikler, Ekle Şablonlar (docs/adr/0622 §3).
    for (tab, label) in [
        ("home", "Katmanlar"),
        ("insert", "Şablonlar"),
        ("home", "Özellikler"),
    ] {
        let group = app
            .ribbon_group(tab, panel(tab, label))
            .unwrap_or_else(|| panic!("{label} on the desktop"));
        let w = group.widths();
        // The fields shorten, the buttons keep their names (no icon-only step, DESIGN.md §7.3.1), then the panel folds.
        assert!(
            w[0] >= w[1] && (w[1] - w[2]).abs() < 0.01 && w[2] > w[3],
            "{label}: {w:?}"
        );
    }
    // Seçim is the contextual tab's panel.
    let group = app
        .ribbon_group("selection", panel("selection", "Seçim"))
        .expect("Seçim");
    let w = group.widths();
    assert!(
        w[0] >= w[2] && (w[1] - w[2]).abs() < 0.01 && w[2] > w[3],
        "Seçim: {w:?}"
    );
}

/// Şablonlar's field lists the templates drawn with last, then every
/// category's, each with its tool; the one being drawn with is chosen, and
/// a choice draws with it.
#[test]
fn the_template_field_lists_the_recent_then_the_categories_the_drawn_one_chosen() {
    use super::menus::TemplateLine;
    use serde_json::json;

    let mut app = app_with_drawing();
    let template = |id: &str, name: &str, path: &[&str], tool: &str| json!({ "kind": "template", "id": id, "name": name, "path": path, "template": { "tool": tool, "layer": { "path": [], "name": "Parsel" } } });
    let styles = kentos_commands::ProjectStyles {
        items: vec![
            template("p-parsel", "Parsel sınırı", &["Kadastro"], "polygon"),
            template("p-ada", "Ada sınırı", &["Kadastro"], "polyline"),
            template("p-nokta", "Poligon noktası", &[], "point"),
        ],
        categories: vec![json!({ "path": ["Kadastro"] })],
    };
    app.document
        .as_mut()
        .expect("a drawing")
        .model
        .set_styles(styles);
    let _ = app.update(Message::Swallowed);
    let words = |app: &App| -> Vec<String> {
        app.template_menu_lines()
            .into_iter()
            .map(|line| match line {
                TemplateLine::Header(label) => format!("» {label}"),
                TemplateLine::Template {
                    name, tool, chosen, ..
                } => format!("{}{name} ({tool})", if chosen { "• " } else { "" }),
            })
            .collect()
    };
    assert_eq!(
        words(&app),
        [
            "» Kadastro",
            "Ada sınırı (Çoklu çizgi)",
            "Parsel sınırı (Kapalı alan)",
            "» Kategorisiz",
            "Poligon noktası (Nokta)"
        ]
    );
    let _ = app.update(Message::DrawTemplate("p-parsel".into()));
    assert_eq!(
        words(&app),
        [
            "» Son kullanılanlar",
            "• Parsel sınırı (Kapalı alan)",
            "» Kadastro",
            "Ada sınırı (Çoklu çizgi)",
            "• Parsel sınırı (Kapalı alan)",
            "» Kategorisiz",
            "Poligon noktası (Nokta)"
        ]
    );
}

#[test]
fn the_layer_field_lists_the_tree_under_its_groups_with_counts_and_locks() {
    let mut app = app_with_drawing();
    let doc = app.document.as_ref().expect("a drawing");
    let lines = app.layer_menu_items(doc);
    let seen: Vec<String> = lines
        .iter()
        .map(|line| match line {
            LayerLine::Header(path) => format!("# {path}"),
            LayerLine::Layer {
                name,
                count,
                active,
                locked,
                ..
            } => format!(
                "{name} {count}{}{}",
                if *active { " etkin" } else { "" },
                if *locked { " kilitli" } else { "" }
            ),
        })
        .collect();
    assert_eq!(
        seen,
        ["# Kadastro", "Parsel 1 etkin", "Bina 3 kilitli", "Çizim 9"]
    );
    // A choice makes the layer the active one, as the tree's double click.
    let _ = app.update(Message::Cad(crate::cad::Event::Layer(
        crate::layering::Event::Activate("cizim".to_owned()),
    )));
    let doc = app.document.as_ref().expect("a drawing");
    assert_eq!(doc.model.layers().active(), "cizim");
}

#[test]
fn a_chosen_colour_goes_into_the_next_objects_and_by_layer_leaves_it_out() {
    let mut app = app_with_drawing();
    let _ = app.update(Message::RibbonPanel(Event::Color(Some("#E5484D"))));
    // A settings change keeps the session's colour.
    app.apply_settings();
    assert_eq!(app.draft.color_text().as_deref(), Some("#E5484D"));
    let _ = app.run("tool.line");
    typed(&mut app, "487000,4420000");
    typed(&mut app, "487010,4420000");
    assert_eq!(newest_color(&app).as_deref(), Some("#E5484D"));
    let _ = app.update(Message::RibbonPanel(Event::Color(None)));
    typed(&mut app, "487010,4420010");
    assert_eq!(newest_color(&app), None, "by layer: no colour written");
}

#[test]
fn line_type_weight_and_scale_are_the_webs_fields() {
    let mut app = app_with_drawing();
    let _ = app.update(Message::RibbonPanel(Event::LineType(Some(
        LineType::Dashed,
    ))));
    let _ = app.update(Message::RibbonPanel(Event::Weight(Some(0.35))));
    assert_eq!(
        (app.draft.line_type, app.draft.line_weight),
        (Some(LineType::Dashed), Some(0.35))
    );
    assert_eq!(line_type_text(app.draft.line_type), "Kesikli");
    assert_eq!(weight_value_text(&[], app.draft.line_weight), "0.35 mm");
    assert_eq!(weight_value_text(&[], None), "Katmana göre");
    let color = |text| kentos_interaction::DraftColor::new(text);
    assert_eq!(
        color_text(
            color("#4F8EF7")
                .as_ref()
                .map(kentos_interaction::DraftColor::as_str)
        ),
        "Mavi"
    );
    // An object template's colour that is none of the drawing colours (docs/adr/0176 §3).
    assert_eq!(
        color_text(
            color("#7a5c3e")
                .as_ref()
                .map(kentos_interaction::DraftColor::as_str)
        ),
        "#7A5C3E"
    );
    // Ölçek is the project's: an edit of the drawing, no undo step.
    let _ = app.update(Message::RibbonPanel(Event::Scale(2000.0)));
    let doc = app.document.as_ref().expect("a drawing");
    assert_eq!(doc.settings().plot_scale, 2000.0);
    assert!(doc.dirty());
}

#[test]
fn a_selection_brings_its_kinds_tab_and_gives_the_ribbon_back_when_it_empties() {
    let mut app = app_with_drawing();
    app.tab = "extras";
    assert_eq!(app.shown_tab(), "extras");
    // Nothing selected: no contextual tab to open.
    let _ = app.update(Message::RibbonTab("selection"));
    assert_eq!(app.shown_tab(), "extras");
    // A point and a parcel over Ek araçlar, a tab the user opened (UR-010): it keeps the front, so its buttons stay
    // where they were; Seçim shows beside it and opens with a click.
    app.selection.set(vec![Slot(1), Slot(4)]);
    let _ = app.update(Message::RibbonPanel(Event::Color(None)));
    assert_eq!(app.shown_tab(), "extras");
    assert_eq!(app.selection_tab().map(|t| t.id), Some("selection"));
    let _ = app.update(Message::RibbonTab("selection"));
    assert_eq!(app.shown_tab(), "selection");
    // Over Giriş too the tools stay where they were (docs/adr/9504).
    let _ = app.update(Message::Run("edit.deselect"));
    let _ = app.update(Message::RibbonTab("home"));
    app.selection.set(vec![Slot(1), Slot(4)]);
    let _ = app.update(Message::RibbonPanel(Event::Color(None)));
    assert_eq!(app.shown_tab(), "home");
    let _ = app.update(Message::RibbonTab("selection"));
    assert_eq!(app.shown_tab(), "selection");
    // The summary: how many, of which kinds, the most first.
    assert_eq!(app.selection_kinds().len(), 2);
    // Another tab keeps the selection; its tab again, then the selection goes.
    let _ = app.update(Message::RibbonTab("home"));
    assert_eq!(app.shown_tab(), "home");
    let _ = app.update(Message::RibbonTab("selection"));
    assert_eq!(app.shown_tab(), "selection");
    let _ = app.update(Message::Run("edit.deselect"));
    assert_eq!(app.shown_tab(), "home", "back to the tab before it");
    // One kind: its own tab, beside Giriş; the hatch's comes to the front, its tools are only there. The parcel's Alan, the line and the polyline's Çizgi, the point's Nokta, the
    // hatch's Tarama.
    for (slots, tab) in [
        (vec![Slot(4)], "ctx.area"),
        (vec![Slot(2), Slot(3)], "ctx.line"),
        (vec![Slot(1)], "ctx.point"),
        (vec![Slot(11)], "ctx.text"),
        (vec![Slot(13)], "ctx.hatch"),
    ] {
        app.selection.set(slots);
        let _ = app.update(Message::RibbonPanel(Event::Color(None)));
        assert_eq!(app.selection_tab().map(|t| t.id), Some(tab));
        let front = if tab == "ctx.hatch" { tab } else { "home" };
        assert_eq!(app.shown_tab(), front);
    }
    // With the preference off its tab shows but stays behind (Uygulama ayarları).
    let _ = app.update(Message::Run("edit.deselect"));
    let _ = app
        .settings
        .choose(&[("drafting.contextualTabs", serde_json::Value::Bool(false))]);
    app.selection.set(vec![Slot(13)]);
    let _ = app.update(Message::RibbonPanel(Event::Color(None)));
    assert_eq!(app.shown_tab(), "home");
    assert_eq!(app.selection_tab().map(|t| t.id), Some("ctx.hatch"));
    let _ = app.update(Message::RibbonTab("ctx.hatch"));
    assert_eq!(app.shown_tab(), "ctx.hatch");
}

#[test]
fn the_selections_kinds_read_as_the_webs_lower_case_names() {
    let mut app = app_with_drawing();
    let doc = &app.document.as_ref().expect("a drawing").model;
    let slots: Vec<Slot> = doc
        .entities()
        .filter(|e| matches!(e.kind(), "ray" | "line" | "point"))
        .map(|e| Slot(e.base().id))
        .collect();
    app.selection.set(slots);
    let kinds: Vec<String> = app
        .selection_kinds()
        .into_iter()
        .map(|(n, kind)| format!("{n} {kind}"))
        .collect();
    // “Işın” is “ışın” in Turkish, not “işın”.
    assert!(kinds.contains(&"1 ışın".to_owned()), "{kinds:?}");
    assert!(kinds.contains(&"1 çizgi".to_owned()), "{kinds:?}");
}

/// Pictures of the panels for the owner, in `.run/shots/serit-panel-*`:
///
/// ```text
/// cargo test -p kentos-desktop ribbon_panels::tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let _typography = crate::appearance::tests::TYPOGRAPHY.lock();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let picture = |app: &mut App, name: &str, width: f32| {
        let mut snapshot = Snapshot::new(Size::new(width, 900.0)).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(app, App::view, &mut update);
        let file = out.join(format!("{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    };
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        let mut app = app_with_drawing();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
        app.apply_settings();
        app.tab = "home";
        for width in [1440.0, 1100.0] {
            picture(
                &mut app,
                &format!("serit-panel-giris-{width}{suffix}"),
                width,
            );
        }
        // Chosen values: a colour with its swatch, a line type, a weight, another scale.
        let _ = app.update(Message::RibbonPanel(Event::Color(Some("#E5484D"))));
        let _ = app.update(Message::RibbonPanel(Event::LineType(Some(
            LineType::Dashdot,
        ))));
        let _ = app.update(Message::RibbonPanel(Event::Weight(Some(0.35))));
        let _ = app.update(Message::RibbonPanel(Event::Scale(2000.0)));
        picture(
            &mut app,
            &format!("serit-panel-giris-secimli-1440{suffix}"),
            1440.0,
        );
        // Seçim, with four kinds selected (two shown and “2 tür daha”), then one kind.
        let doc = &app.document.as_ref().expect("a drawing").model;
        let slots: Vec<Slot> = doc
            .entities()
            .filter(|e| matches!(e.kind(), "ray" | "line" | "point" | "polygon"))
            .map(|e| Slot(e.base().id))
            .collect();
        app.selection.set(slots);
        let _ = app.update(Message::RibbonTab("selection"));
        for width in [1440.0, 1100.0] {
            picture(
                &mut app,
                &format!("serit-panel-secim-{width}{suffix}"),
                width,
            );
        }
        // Back on Giriş with the selection kept: the contextual tab waits beside the others.
        let _ = app.update(Message::RibbonTab("home"));
        picture(
            &mut app,
            &format!("serit-panel-secim-bekliyor-1440{suffix}"),
            1440.0,
        );
    }
}

/// Özellikler's lists hold the web's values (fixtures/shell/v1/ribbon.json
/// `fields`, moved there from the classic shell's file: docs/adr/0155): the
/// colours by name, the line types' names, the weights and the scales as
/// written.
#[test]
fn ozellikler_offers_the_webs_values() {
    let file: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../fixtures/shell/v1/ribbon.json"))
            .expect("ribbon.json reads");
    let fields = &file["fields"];
    let colors: Vec<serde_json::Value> = DRAW_COLORS
        .iter()
        .map(|(name, value)| serde_json::json!({ "name": name, "value": value }))
        .collect();
    assert_eq!(serde_json::Value::from(colors), fields["colors"]);
    let types: serde_json::Map<String, serde_json::Value> = LINE_TYPES
        .iter()
        .map(|(t, name)| {
            let id = serde_json::to_value(t).expect("a line type's id");
            (
                id.as_str().unwrap_or_default().to_owned(),
                serde_json::Value::from(*name),
            )
        })
        .collect();
    assert_eq!(serde_json::Value::from(types), fields["lineTypes"]);
    // docs/adr/9369: the ISO 128 series first, DXF's others under Diğer kalınlıklar.
    let listed =
        |ws: &[f64]| -> Vec<(f64, String)> { ws.iter().map(|&w| (w, weight_text(w))).collect() };
    let read = |v: &serde_json::Value| -> Vec<(f64, String)> {
        v.as_array()
            .expect("weights")
            .iter()
            .map(|w| {
                let mm = w["mm"].as_f64().expect("mm");
                (mm, w["text"].as_str().expect("text").to_owned())
            })
            .collect()
    };
    let choices = super::weights::WeightChoices::of(&[], None);
    assert_eq!(listed(&choices.series), read(&fields["weights"]));
    assert_eq!(listed(&choices.more), read(&fields["moreWeights"]));
    // Ölçek: the project's type's scales with the current one (docs/adr/0205 §4).
    for c in fields["scales"].as_array().expect("scale cases") {
        let (cad, current) = (
            c["cad"].as_bool().unwrap_or(false),
            c["current"].as_f64().unwrap_or(0.0),
        );
        if !cad {
            continue;
        }
        // A CAD drawing in metres is a plan with its own scales (docs/adr/0622 §2); the
        // web's cases are drawings in millimetres.
        let unit = c.get("unit").map_or(kentos_commands::DrawingUnit::Mm, |u| {
            serde_json::from_value(u.clone()).expect("a unit")
        });
        let offered: Vec<serde_json::Value> = kentos_project::scales::project_scales(unit, current)
            .into_iter()
            .map(|s| {
                serde_json::json!({
                    "denominator": s as u64,
                    "text": kentos_project::scales::scale_text(s)
                })
            })
            .collect();
        assert_eq!(serde_json::Value::from(offered), c["offered"], "{current}");
    }
}

/// UR-076's pictures: a CAD drawing with a line selected, the look panel titled for the new objects,
/// `.run/gui-evidence/kullanim-076/`.
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn look_panel_screens() {
    crate::files_testing::usage_shots("076", "secimle-yeni-nesneler", || {
        let mut app = app_with_drawing();
        crate::files_testing::make_cad(&mut app);
        app.selection.set([Slot(1)]);
        app.ribbon_context = false;
        let tab = app
            .ribbon_tabs()
            .find(|t| {
                t.panels.iter().any(|p| {
                    p.items.iter().any(
                        |i| matches!(i, crate::catalog::Item::Builtin(b) if *b == "properties"),
                    )
                })
            })
            .map(|t| t.id)
            .expect("the look panel's tab");
        let _ = app.update(Message::RibbonTab(tab));
        app.tab = tab;
        app.ribbon_context = false;
        app
    });
}

/// With objects selected the fields show theirs and a choice goes to them, in one undo step; new objects' values stay.
#[test]
fn the_fields_show_and_change_the_selected_objects() {
    let mut app = app_with_drawing();
    app.selection.set(vec![Slot(2), Slot(3)]);
    let own = |app: &App| {
        let doc = app.document.as_ref().expect("a drawing");
        doc.model.get(Slot(2)).expect("there").base().color.clone()
    };
    let before = own(&app);
    let _ = app.update(Message::RibbonPanel(Event::Color(Some("#E5484D"))));
    let look = app.selected_look().expect("a selection");
    assert_eq!(look.color, Some(Some("#E5484D".to_owned())), "both took it");
    assert_eq!(app.draft.color, None, "the next object's colour stays");
    let _ = app.update(Message::RibbonPanel(Event::Weight(Some(0.5))));
    app.selection.set(vec![Slot(2), Slot(4)]);
    let look = app.selected_look().expect("a selection");
    assert_eq!(
        (look.color.clone(), look.weight),
        (None, None),
        "they differ"
    );
    // One undo step a choice.
    for _ in 0..2 {
        let _ = app.update(Message::Run("edit.undo"));
    }
    assert_eq!(own(&app), before, "two undos bring its own colour back");
    // Nothing selected: the active layer and the next objects' values.
    let _ = app.update(Message::Run("edit.deselect"));
    assert!(app.selected_look().is_none());
    let _ = app.update(Message::RibbonPanel(Event::Layer("cizim".into())));
    let doc = app.document.as_ref().expect("a drawing");
    assert_eq!(doc.model.layers().active(), "cizim");
}
