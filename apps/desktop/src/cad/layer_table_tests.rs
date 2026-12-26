use iced::keyboard::key::{Named, NativeCode, Physical};
use iced::keyboard::{Key, Modifiers};

use super::*;
use crate::files_testing::app_with_drawing;
use crate::keys::KeyPress;

fn rows(app: &App) -> Vec<String> {
    let doc = app.document.as_ref().expect("open");
    app.layer_table_rows(doc)
        .iter()
        .map(|n| n.id.clone())
        .collect()
}

fn press(app: &mut App, id: &str, modifiers: Modifiers) {
    app.modifiers = modifiers;
    // Presses on one row in a test are no double click.
    app.last_layer_press = None;
    let _ = app.update(Message::LayerSelected(id.to_owned()));
    app.modifiers = Modifiers::empty();
}

fn key(app: &mut App, key: Key, modifiers: Modifiers) {
    let _ = app.update(Message::Key(KeyPress {
        key,
        physical: Physical::Unidentified(NativeCode::Unidentified),
        modifiers,
        text: None,
        repeat: false,
    }));
}

fn chosen(app: &App) -> Vec<String> {
    rows(app)
        .into_iter()
        .filter(|id| app.layer_chosen(id))
        .collect()
}

fn node(app: &App, id: &str) -> LayerNode {
    let model = &app.document.as_ref().expect("open").model;
    model.layers().get(id).expect("the layer").clone()
}

#[test]
fn names_compare_as_a_person_counts_them() {
    let mut names = [
        "A-10", "Zemin", "a-2", "A-1", "İç", "ışık", "Çatı", "Cam", "Duvar", "A-02x", "10", "9",
    ];
    names.sort_by(|a, b| natural(a, b));
    assert_eq!(
        names,
        [
            "9", "10", "A-1", "a-2", "A-02x", "A-10", "Cam", "Çatı", "Duvar", "ışık", "İç", "Zemin"
        ]
    );
}

#[test]
fn the_kept_columns_are_read_back_and_nonsense_is_left() {
    let mut table = LayerTable::default();
    assert!(!table.shown(Col::Count) && table.shown(Col::Transparency));
    table.columns.retain(|(c, _)| *c != Col::Plot);
    table.columns[1].1 = 211.0;
    (table.sort, table.descending) = (Col::Color, true);
    table.fit = false;
    let mut read = LayerTable::default();
    read.read(&table.kept());
    assert_eq!(read, table);
    for nonsense in ["", "x:1 y", "on:40 lock:40", "name:NaN"] {
        let mut same = LayerTable::default();
        same.read(nonsense);
        assert_eq!(same.columns, LayerTable::default().columns, "{nonsense:?}");
    }
}

/// Within the panel the table never scrolls sideways: the columns come one by one as it widens, in the order of need,
/// each at its place, and none goes when it widens on.
#[test]
fn the_columns_fit_the_panel_and_come_as_it_widens() {
    let mut table = LayerTable::default();
    let shown = |table: &LayerTable, room: f32| -> (Vec<Col>, bool) {
        let (columns, named) = table.within(room);
        (columns.into_iter().map(|(c, _)| c).collect(), named)
    };
    let icons = [
        Col::Status,
        Col::Name,
        Col::On,
        Col::Freeze,
        Col::Lock,
        Col::Color,
        Col::Plot,
    ];
    assert_eq!(
        shown(&table, 312.0),
        (icons.to_vec(), false),
        "the dock's first width: the icons, the colour as its swatch"
    );
    assert!(shown(&table, 200.0).0.contains(&Col::Name));
    assert_eq!(shown(&table, 900.0).0.len(), 12, "wide: every one");
    let mut last = 0;
    for room in (180..1000).step_by(5) {
        let (now, named) = shown(&table, room as f32);
        assert!(now.len() >= last, "{room}: a column went");
        assert!(now.is_sorted(), "{room}: at their places");
        last = now.len();
        // What is not the name fits beside the name's least room.
        let taken: f32 = table
            .within(room as f32)
            .0
            .iter()
            .map(|&(c, w)| match c {
                Col::Name => 0.0,
                Col::Color if !named => SWATCH + TIGHT_PADS,
                c if c.tight() => w + TIGHT_PADS,
                _ => w + PADS,
            })
            .sum();
        assert!(
            now.len() == 1 || typography::scaled(taken + NAME_LEAST) <= room as f32,
            "{room}: {taken}"
        );
    }
    // Turned off, every chosen column is shown at its own width.
    table.fit = false;
    assert_eq!(table.within(312.0), (table.columns.clone(), true));
}

/// A layout kept before the columns fitted the panel gives its columns and sort; their widths are the new ones.
#[test]
fn an_older_layout_fits_the_panel_too() {
    let mut table = LayerTable::default();
    table.read("status:18 name:92 on:44 color:192 sort:-color");
    assert!(table.fit && table.descending && table.sort == Col::Color);
    let widths: Vec<f32> = table.columns.iter().map(|(_, w)| *w).collect();
    let own = [Col::Status, Col::Name, Col::On, Col::Color].map(Col::width);
    assert_eq!(widths, own);
}

/// The sample's layers: Parsel and Bina in the group Kadastro, and Çizim.
#[test]
fn the_rows_are_the_layers_sorted_by_the_pressed_head() {
    let mut app = app_with_drawing();
    let _ = app.layer_table_event(Event::Defaults);
    assert_eq!(rows(&app), ["bina", "cizim", "parsel"], "by name, no group");
    let _ = app.layer_table_event(Event::Sort(Col::Name));
    assert_eq!(rows(&app), ["parsel", "cizim", "bina"], "pressed again");
    let _ = app.layer_table_event(Event::Group(Some("layer-g".to_owned())));
    assert_eq!(rows(&app), ["parsel", "bina"], "one group's");
    let _ = app.layer_table_event(Event::Group(None));
    let _ = app.update(Message::LayerSearch("BİN".to_owned()));
    assert_eq!(rows(&app), ["bina"]);
}

#[test]
fn ctrl_and_shift_choose_several_and_one_change_reaches_them_all_as_one_step() {
    let mut app = app_with_drawing();
    let _ = app.layer_table_event(Event::Defaults);
    press(&mut app, "bina", Modifiers::empty());
    press(&mut app, "parsel", Modifiers::SHIFT);
    assert_eq!(chosen(&app), ["bina", "cizim", "parsel"]);
    press(&mut app, "cizim", Modifiers::COMMAND);
    assert_eq!(chosen(&app), ["bina", "parsel"]);

    // Bina is locked in the sample, Parsel is not: both are as they were once undone.
    assert!(node(&app, "bina").locked && !node(&app, "parsel").locked);
    let _ = app.update(Message::LayerLocked("bina".to_owned()));
    assert!(!node(&app, "bina").locked && !node(&app, "parsel").locked);
    let _ = app.update(Message::LayerLocked("parsel".to_owned()));
    assert!(node(&app, "bina").locked && node(&app, "parsel").locked);
    assert!(!node(&app, "cizim").locked);
    let _ = app.layer_event(crate::layering::Event::Color(
        "bina".to_owned(),
        "aci:3".to_owned(),
    ));
    assert_eq!(node(&app, "parsel").style.color, "aci:3");
    let _ = app.update(Message::Run("edit.undo"));
    assert_ne!(node(&app, "bina").style.color, "aci:3");
    assert_ne!(node(&app, "parsel").style.color, "aci:3");
    let _ = app.update(Message::Run("edit.undo"));
    assert!(!node(&app, "bina").locked && !node(&app, "parsel").locked);
    let _ = app.update(Message::Run("edit.undo"));
    assert!(node(&app, "bina").locked && !node(&app, "parsel").locked);

    // A row out of the choice is changed alone (Çizim is hidden in the sample).
    let _ = app.update(Message::LayerVisible("cizim".to_owned()));
    assert!(node(&app, "cizim").visible && node(&app, "bina").visible);
}

#[test]
fn a_double_press_and_enter_make_the_layer_current_and_ctrl_a_chooses_every_row() {
    let mut app = app_with_drawing();
    let _ = app.layer_table_event(Event::Defaults);
    let active = |app: &App| {
        let model = &app.document.as_ref().expect("open").model;
        model.layers().active().to_owned()
    };
    press(&mut app, "bina", Modifiers::empty());
    let _ = app.update(Message::LayerSelected("bina".to_owned()));
    assert_eq!(active(&app), "bina");
    key(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    assert_eq!(chosen(&app), ["cizim"]);
    key(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(active(&app), "cizim");
    key(&mut app, Key::Named(Named::ArrowDown), Modifiers::SHIFT);
    assert_eq!(chosen(&app), ["cizim", "parsel"]);
    key(&mut app, Key::Character("a".into()), Modifiers::COMMAND);
    assert_eq!(chosen(&app), ["bina", "cizim", "parsel"]);
}

/// A description is written in its cell or under the table, on every chosen layer, and taken away by an empty one.
#[test]
fn a_description_is_written_and_taken_away() {
    let mut app = app_with_drawing();
    let said = |app: &App, id: &str| node(app, id).description;
    press(&mut app, "bina", Modifiers::empty());
    press(&mut app, "parsel", Modifiers::COMMAND);
    for text in ["Dış duvarlar", ""] {
        let _ = app.layer_table_event(Event::Describe("bina".to_owned(), false));
        let _ = app.layer_table_event(Event::DescribeInput(text.to_owned()));
        let _ = app.layer_table_event(Event::DescribeDone);
        let wanted = (!text.is_empty()).then(|| text.to_owned());
        assert_eq!(said(&app, "bina"), wanted);
        assert_eq!(said(&app, "parsel"), wanted);
    }
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(said(&app, "bina").as_deref(), Some("Dış duvarlar"));
    let _ = app.layer_table_event(Event::Describe("bina".to_owned(), true));
    let _ = app.layer_table_event(Event::DescribeInput("başka".to_owned()));
    let _ = app.layer_table_event(Event::DescribeCancel);
    assert_eq!(said(&app, "bina").as_deref(), Some("Dış duvarlar"));
}

/// Of the chosen layers only one can go: the question names that one, not the row that was asked.
#[test]
fn the_question_names_the_layer_that_goes() {
    let mut app = app_with_drawing();
    let _ = app.layer_table_event(Event::Defaults);
    // Parsel is the active layer, which stays.
    press(&mut app, "cizim", Modifiers::empty());
    press(&mut app, "parsel", Modifiers::COMMAND);
    let _ = app.layer_event(crate::layering::Event::Remove("parsel".to_owned()));
    assert_eq!(app.removing_layer.as_deref(), Some("cizim"));
}

/// The columns shown, hidden and put back, each at its place in the standard's order.
#[test]
fn the_head_s_menu_shows_and_hides_columns() {
    let mut app = app_with_drawing();
    let _ = app.layer_table_event(Event::Defaults);
    let _ = app.layer_table_event(Event::Show(Col::Lock));
    let _ = app.layer_table_event(Event::Show(Col::Count));
    let _ = app.layer_table_event(Event::Show(Col::Name));
    let cols = |app: &App| -> Vec<Col> {
        let table = &app.cad.layer_table;
        table.columns.iter().map(|(c, _)| *c).collect()
    };
    assert!(!cols(&app).contains(&Col::Lock));
    assert!(cols(&app).contains(&Col::Name), "the name always shows");
    assert_eq!(cols(&app).last(), Some(&Col::Count));
    let _ = app.layer_table_event(Event::Show(Col::Lock));
    assert_eq!(cols(&app)[4], Col::Lock);
}

/// Pictures for the owner: the table in the dock at its usual width and wide, a group's filter, several chosen, the
/// head's menu, and the tree in its place; `.run/gui-evidence/katman-tablosu/`.
/// `cargo test -p kentos-desktop --lib layer_table::tests::screens -- --ignored --nocapture`
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/katman-tablosu");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for mode in ["dark", "light"] {
        for name in [
            "dar", "enaz", "orta", "kaydir", "genis", "coklu", "ad", "kilitli", "agac", "sutunlar",
            "satir", "renk", "gez", "aciklama",
        ] {
            let mut app = app_with_drawing();
            crate::files_testing::themed(&mut app, mode);
            let _ = app.layer_table_event(Event::Defaults);
            let set = |app: &mut App, id: &str, input: LayersEdit| {
                let _ = app.edit_layers(LayersEdit {
                    layer: Some(id.to_owned()),
                    ..input
                });
            };
            let mut dashed = LayersEdit::new(LayerEditOperation::Style);
            dashed.line_type = Some(kentos_commands::LineType::Dashed);
            dashed.color = Some("aci:1".to_owned());
            dashed.transparency = Some(0.4);
            set(&mut app, "bina", dashed);
            let mut size = Size::new(1440.0, 900.0);
            let dock = |app: &mut App, width: f32| {
                app.docks
                    .set_size(kentos_ui::widget::docking::Side::Right, width);
            };
            match name {
                "enaz" => dock(&mut app, 240.0),
                "orta" => dock(&mut app, 480.0),
                "kaydir" => app.cad.layer_table.fit = false,
                "genis" => {
                    app.docks
                        .set_size(kentos_ui::widget::docking::Side::Right, 900.0);
                    size = Size::new(1760.0, 900.0);
                }
                "coklu" => {
                    press(&mut app, "bina", Modifiers::empty());
                    press(&mut app, "cizim", Modifiers::SHIFT);
                }
                "ad" => {
                    press(&mut app, "bina", Modifiers::empty());
                    key(&mut app, Key::Named(Named::F2), Modifiers::empty());
                }
                "kilitli" => {
                    let _ = app.update(Message::LayerLocked("bina".to_owned()));
                    let _ = app.update(Message::LayerFrozen("cizim".to_owned()));
                }
                "agac" => app.cad.layer_table.tree = true,
                _ => {}
            }
            let mut snapshot = Snapshot::new(size).expect("a renderer");
            snapshot.settle(&mut app, App::view, &mut |app: &mut App, message| {
                let _ = app.update(message);
            });
            // The head's menu, a row's, Renk seç and Katmanları gez.
            let panel = size.width - app.docks.size(kentos_ui::widget::docking::Side::Right);
            let right =
                |y: f32| kentos_ui::snapshot::Input::RightClick(iced::Point::new(panel + 90.0, y));
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            match name {
                "sutunlar" => snapshot.input(&mut app, App::view, &mut update, right(225.0)),
                "satir" => snapshot.input(&mut app, App::view, &mut update, right(250.0)),
                "renk" => update(&mut app, Message::Run("edit.color")),
                "aciklama" => {
                    update(&mut app, msg(Event::Describe("bina".to_owned(), false)));
                    let text = "Taşıyıcı duvarlar".to_owned();
                    update(&mut app, msg(Event::DescribeInput(text)));
                }
                "gez" => update(&mut app, Message::Run("layer.walk")),
                _ => {}
            }
            snapshot.settle(&mut app, App::view, &mut update);
            let path = out.join(format!("{name}-{mode}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&path)
                .expect("saved");
            println!("{}", path.display());
        }
    }
}
