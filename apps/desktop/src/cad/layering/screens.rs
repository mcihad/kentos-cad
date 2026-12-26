//! The layer tree's pictures for the owner, run by hand.

use super::*;

/// Pictures for the owner: the layer tree following the selection, one
/// layer (its group opened) and several; `.run/shots/katman-secimi-*`. The
/// last two show the tree after the panel's own changes went through the
/// layer commands (docs/adr/0248 §6): a layer added beside Bina, coloured,
/// dashed, locked and renamed, a group added; and Katman durumları with a
/// state saved and one applied.
/// `cargo test -p kentos-desktop layering::screens -- --ignored --nocapture`
#[cfg(test)]
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for name in [
                "tek", "cok", "menu", "renk", "ad", "sil", "komutlar", "durumlar",
            ]
            .into_iter()
            .filter(|n| {
                std::env::var("KENTOS_SHOTS_ONLY")
                    .map_or(true, |o| o.split(',').any(|w| n.contains(w)))
            }) {
                let mut app = crate::files_testing::app_with_drawing();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                // The rows are pressed by their place in the tree.
                app.cad.layer_table.tree = true;
                let model = &app.document.as_ref().expect("open").model;
                let slot_on = |layer: &str| {
                    model
                        .entities()
                        .find(|e| e.base().layer_id == layer)
                        .map(|e| kentos_domain::Slot(e.base().id))
                };
                let picked: Vec<_> = match name {
                    "cok" => ["parsel", "bina", "cizim"]
                        .iter()
                        .filter_map(|layer| slot_on(layer))
                        .collect(),
                    _ => slot_on("bina").into_iter().collect(),
                };
                // The group closed first: following the selection opens it.
                app.document
                    .as_mut()
                    .expect("open")
                    .model
                    .set_layer_expanded("layer-g", false);
                app.selection.set(picked);
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                // The Bina row: the panel's third row (below Kadastro and Parsel), its swatch after the caret and indent.
                let panel = width - app.docks.size(kentos_ui::widget::docking::Side::Right);
                let bina = iced::Point::new(panel + 120.0, 303.0);
                let swatch = iced::Point::new(panel + 21.0, 303.0);
                use kentos_ui::snapshot::Input;
                match name {
                    "menu" => {
                        snapshot.input(&mut app, App::view, &mut update, Input::RightClick(bina))
                    }
                    "renk" => {
                        snapshot.input(&mut app, App::view, &mut update, Input::Click(swatch))
                    }
                    "ad" => {
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(Event::Rename(
                            "bina".into(),
                        ))));
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(
                            Event::RenameInput("Bina ve yapılar".into()),
                        )));
                    }
                    "sil" => {
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(Event::Remove(
                            "cizim".into(),
                        ))));
                    }
                    "komutlar" => {
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(
                            Event::AddBeside("bina".into()),
                        )));
                        let id = app
                            .document
                            .as_ref()
                            .expect("open")
                            .model
                            .layers()
                            .active()
                            .to_owned();
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(Event::Color(
                            id.clone(),
                            "#E5484D".into(),
                        ))));
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(
                            Event::LineType(id.clone(), LineType::Dashed),
                        )));
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(
                            Event::LineWeight(id.clone(), 0.5),
                        )));
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(Event::Rename(
                            id.clone(),
                        ))));
                        let _ = app.update(Message::Cad(crate::cad::Event::Layer(
                            Event::RenameInput("Duvar".into()),
                        )));
                        let _ =
                            app.update(Message::Cad(crate::cad::Event::Layer(Event::RenameDone)));
                        let _ = app.update(Message::LayerLocked(id));
                        let _ = app.update(Message::Run("layer.newGroup"));
                        app.selection.set(Vec::new());
                    }
                    "durumlar" => {
                        let parts = kentos_domain::layer_states::LayerStateParts {
                            locks: true,
                            styles: true,
                        };
                        // The sample drawing's Çizim is hidden: the first state keeps it so.
                        app.save_layer_state("Çizim gizli", parts);
                        let _ = app.update(Message::LayerVisible("cizim".into()));
                        app.save_layer_state("Çizim açık", parts);
                        app.apply_layer_state("durum-1");
                        let _ = app.update(Message::Run("layer.states"));
                    }
                    _ => {}
                }
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("katman-secimi-{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
