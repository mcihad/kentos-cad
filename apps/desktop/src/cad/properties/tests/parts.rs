//! Where Özellikler's rows stand (docs/adr/9509), over the objects of the shared samples: Genel first in its usual
//! order, the kind's own values under their headings, what can only be read in its place, and no row lost.

use kentos_commands::DocumentSnapshotV2;
use kentos_commands::capabilities::KINDS;

use super::super::arrange::{FOLDED, KIND, arrange};
use super::super::rows::{Panel, Section, panel};
use super::*;
use crate::document::Document;

/// The samples' drawings, each with its file's name.
fn samples() -> impl Iterator<Item = (String, Document)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/kcad/v2");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("the samples")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files.into_iter().filter_map(move |file| {
        let text = std::fs::read_to_string(&file).expect("reads");
        let snapshot: DocumentSnapshotV2 = serde_json::from_str(&text).ok()?;
        let doc = Document::from_v2(snapshot, None).ok()?;
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        Some((name.into_owned(), doc))
    })
}

/// Every object of the samples with its panel: `each` is told the sample and the object.
fn every_object(mut each: impl FnMut(&str, &Entity, &Panel)) {
    for (name, doc) in samples() {
        for e in doc.model.entities() {
            let shown = panel(&doc, &[Slot(e.base().id)], |_| (0.0, 0.0));
            each(&name, e, &shown);
        }
    }
}

/// Several objects of the samples selected together with their panel, as [`every_object`]: all of a kind, and all a
/// sample has. `each` is told what is selected.
fn every_several(mut each: impl FnMut(String, &Panel)) {
    for (name, doc) in samples() {
        let mut kinds: BTreeMap<&'static str, Vec<Slot>> = BTreeMap::new();
        for e in doc.model.entities() {
            kinds.entry(e.kind()).or_default().push(Slot(e.base().id));
        }
        let all = kinds.values().flatten().copied().collect();
        for (what, slots) in kinds.into_iter().chain([("all", all)]) {
            if slots.len() > 1 {
                let shown = panel(&doc, &slots, |_| (1.0, 1.0));
                each(format!("{name} {what}"), &shown);
            }
        }
    }
}

/// An object of every kind selected, each in a sample that has it on an open layer.
fn every_kind() -> Vec<(&'static str, App)> {
    let mut left: Vec<&'static str> = KINDS.to_vec();
    let mut out = Vec::new();
    for (_, doc) in samples() {
        let open = |e: &&Entity| !doc.model.layers().is_locked(&e.base().layer_id);
        let found: Vec<(&'static str, Slot)> = left
            .iter()
            .filter_map(|k| {
                doc.model
                    .entities()
                    .filter(open)
                    .find(|e| e.kind() == *k)
                    .map(|e| (*k, Slot(e.base().id)))
            })
            .collect();
        for (kind, slot) in found {
            left.retain(|k| *k != kind);
            let again = Document::from_v2(doc.model.to_snapshot_v2(), None).expect("read before");
            let (mut app, _) = App::boot(None);
            let _ = app.update(Message::Opened(Some(Ok(Box::new(again)))));
            app.selection.set([slot]);
            out.push((kind, app));
        }
    }
    assert!(
        left.is_empty(),
        "the samples lack {left:?} on an open layer"
    );
    out
}

/// The rows as they are read: each with the notes under it; the notes over the first row on their own.
fn read(rows: &[Row]) -> Vec<Vec<(String, String)>> {
    let mut out: Vec<Vec<(String, String)>> = Vec::new();
    for r in rows {
        let words = (r.label.to_string(), r.value.clone());
        match out.last_mut() {
            Some(group) if r.note => group.push(words),
            _ => out.push(vec![words]),
        }
    }
    out
}

/// What the sections hold, each row with its notes, in the order they are shown.
fn all(sections: &[Section]) -> Vec<Vec<(String, String)>> {
    sections.iter().flat_map(|s| read(&s.rows)).collect()
}

/// Every row is shown once, with the notes it had; only what the object is, is said by the list over the grid instead.
fn whole(at: &str, panel: &Panel) {
    let sorted = |sections: &[Section]| {
        let mut all: Vec<_> = all(sections)
            .into_iter()
            .filter(|g| g[0].0 != KIND)
            .collect();
        all.sort();
        all
    };
    let shown = arrange(panel.sections.clone(), panel.kind);
    assert_eq!(sorted(&panel.sections), sorted(&shown), "{at}");
    for s in &shown {
        assert!(
            s.rows.iter().any(|r| !r.note),
            "{at}: {} has no row",
            s.title
        );
    }
    // A heading is met once: a section is folded by its id.
    let mut ids: Vec<&str> = shown.iter().map(|s| s.id.as_ref()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), shown.len(), "{at}: a heading twice");
}

#[test]
fn every_row_stands_under_one_heading() {
    let mut met = std::collections::BTreeSet::new();
    every_object(|file, e, panel| {
        met.insert(e.kind());
        whole(&format!("{file} {} #{}", e.kind(), e.base().id), panel);
    });
    assert!(
        KINDS.iter().all(|k| met.contains(k)),
        "every kind was met: {met:?}"
    );
    every_several(|at, panel| whole(&at, panel));
}

/// Genel holds the general properties in their usual order, for one object and for several; what explains the values
/// comes last.
#[test]
fn the_general_properties_come_in_their_usual_order() {
    const ORDER: [&str; 6] = [
        "Renk",
        "Katman",
        "Çizgi tipi",
        "Çizgi tipi ölçeği",
        "Çizgi kalınlığı",
        "Saydamlık",
    ];
    let look = |at: &str, panel: &Panel| {
        let shown = arrange(panel.sections.clone(), panel.kind);
        let general = shown.iter().find(|s| s.id == "general").expect("Genel");
        assert_eq!(general.title, "Genel", "{at}");
        let labels: Vec<&str> = general.rows.iter().map(|r| r.label.as_ref()).collect();
        assert_eq!(labels[..2], ORDER[..2], "{at}");
        let mut rest = ORDER.iter();
        for label in labels.iter().filter(|l| ORDER.contains(l)) {
            assert!(rest.any(|o| o == label), "{at}: {labels:?}");
        }
        let last = shown
            .iter()
            .position(|s| FOLDED.contains(&s.id.as_ref()))
            .unwrap_or(shown.len());
        assert!(
            shown[last..]
                .iter()
                .all(|s| FOLDED.contains(&s.id.as_ref())),
            "{at}"
        );
    };
    every_object(|file, e, panel| look(&format!("{file} {}", e.kind()), panel));
    every_several(|at, panel| look(&at, panel));
}

/// The headings of the kinds drawn most, as their values are looked for: worked out by hand.
#[test]
fn each_kind_has_its_own_headings_after_genel() {
    let mut seen: BTreeMap<&'static str, Vec<(String, Vec<String>)>> = BTreeMap::new();
    every_object(|_, e, panel| {
        seen.entry(e.kind()).or_insert_with(|| {
            arrange(panel.sections.clone(), panel.kind)
                .iter()
                .map(|s| {
                    let labels = s.rows.iter().map(|r| r.label.to_string()).collect();
                    (s.title.to_string(), labels)
                })
                .collect()
        });
    });
    let titles = |kind: &str| -> Vec<&str> { seen[kind].iter().map(|(t, _)| t.as_str()).collect() };
    let has = |kind: &str, title: &str, label: &str| {
        seen[kind]
            .iter()
            .any(|(t, rows)| t == title && rows.iter().any(|r| r == label))
    };
    assert_eq!(titles("line")[..2], ["Genel", "Geometri"]);
    assert_eq!(titles("text")[..3], ["Genel", "Metin", "Geometri"]);
    assert_eq!(titles("hatch")[..3], ["Genel", "Desen", "Geometri"]);
    assert_eq!(titles("polyline")[..3], ["Genel", "Geometri", "Çeşitli"]);
    assert_eq!(titles("insert")[..3], ["Genel", "Geometri", "Çeşitli"]);
    assert_eq!(titles("dimension")[..2], ["Genel", "Çeşitli"]);
    for (kind, title, label) in [
        ("text", "Metin", "Metin"),
        ("text", "Metin", "Yükseklik"),
        ("text", "Geometri", "Konum X"),
        ("hatch", "Desen", "Desen"),
        ("hatch", "Geometri", "Alan"),
        ("polyline", "Çeşitli", "Kapalı"),
        ("insert", "Geometri", "Konum X"),
        ("insert", "Çeşitli", "Blok"),
        ("dimension", "Metin", "Yazı"),
        ("dimension", "Çeşitli", "Ölçü türü"),
        ("dimension", "Toleranslar", "Tolerans"),
        ("leader", "Metin", "Not"),
        ("table", "Tablo", "Satır sayısı"),
    ] {
        assert!(
            has(kind, title, label),
            "{kind}: {title} › {label}: {:?}",
            seen[kind]
        );
    }
}

/// A wall of the parcel's layer whose style gives every component its thickness, and the style in the project.
fn styled_wall(app: &mut App) -> u32 {
    use serde_json::json;
    let components = json!([
        {"name": "Sıva", "material": "Sıva", "thickness": 0.05},
        {"name": "Tuğla", "material": "Tuğla", "thickness": 0.2}]);
    let style = "0192f5a1-4444-7000-8000-0000000000aa";
    let model = &mut app.document.as_mut().expect("open").model;
    let mut settings = model.settings().clone();
    settings.wall_styles.push(
        serde_json::from_value(
            json!({"id": style, "name": "Sıvalı tuğla 25", "components": components.clone()}),
        )
        .expect("a style"),
    );
    model.set_settings(settings);
    let wall = json!({"kind": "wall", "id": 0, "layerId": "parsel", "attrs": {}, "width": 0.25,
        "pts": [{"x": E, "y": N}, {"x": E + 6.0, "y": N}], "style": style, "components": components});
    add(app, serde_json::from_value(wall).expect("a wall"))
}

/// A value that its style, its level, its editor or its being a room separator sets keeps its row and
/// says which; one under which a note says it, the note.
#[test]
fn a_value_set_elsewhere_keeps_its_place_and_says_by_what() {
    use serde_json::json;
    let mut said = std::collections::BTreeSet::new();
    let mut hear = |kind: &'static str, panel: &Panel| {
        for s in arrange(panel.sections.clone(), panel.kind) {
            for (k, r) in s.rows.iter().enumerate().filter(|(_, r)| r.held) {
                assert!(r.editor.is_none(), "{kind} {}: held, yet edited", r.label);
                let note = s
                    .rows
                    .get(k + 1)
                    .filter(|n| n.note)
                    .map(|n| n.value.clone());
                if let Some(by) = r.source.map(str::to_owned).or(note) {
                    said.insert((kind, r.label.to_string(), by));
                }
            }
        }
    };
    every_object(|_, e, panel| hear(e.kind(), panel));
    // Walls whose components are all of their own thickness, with a style and without one, and a roof in layers: no
    // sample has them.
    let mut app = objects();
    let styled = styled_wall(&mut app);
    let plain = match entity(&app, styled) {
        Entity::Wall(mut w) => {
            w.wall.style = None;
            add(&mut app, Entity::Wall(w))
        }
        other => panic!("a wall, not {}", other.kind()),
    };
    let roof = add(
        &mut app,
        serde_json::from_value(json!({
            "kind": "roof", "id": 0, "layerId": "parsel", "attrs": {}, "slopes": [33., null, 33., null],
            "pts": [{"x": 0., "y": 0.}, {"x": 12., "y": 0.}, {"x": 12., "y": 9.}, {"x": 0., "y": 9.}],
            "layers": [{"kind": "covering", "thickness": 0.03}, {"kind": "rafters", "thickness": 0.12}]
        }))
        .expect("a roof"),
    );
    let doc = app.document.as_ref().expect("open");
    for (kind, slot) in [("wall", styled), ("wall", plain), ("roof", roof)] {
        hear(kind, &panel(doc, &[Slot(slot)], |_| (0.0, 0.0)));
    }
    for (kind, label, by) in [
        ("wall", "Kalınlık", "Stilden"),
        ("wall", "Kalınlık", "Bileşenlerden"),
        ("dimension", "Kot", "Kattan"),
        ("text", "Metin", "Düzenleyicide"),
        ("polyline", "Z", "Ayırıcıdan"),
        ("polyline", "Genişlik", "Ayırıcıdan"),
        ("roof", "Kalınlık", "Katmanlarının toplamı, çatı yüzüne dik"),
    ] {
        assert!(
            said.contains(&(kind, label.to_owned(), by.to_owned())),
            "{kind} {label} {by}: {said:?}"
        );
    }
}

/// An object's layer locked: the values changed before keep their places, without their editors, and the panel says
/// why. What was only an action (Ekle) is not offered.
#[test]
fn a_locked_object_keeps_its_rows_where_they_were() {
    for (kind, mut app) in every_kind() {
        let of = |app: &App| {
            let doc = app.document.as_ref().expect("open");
            app.properties_panel(doc)
        };
        let open = of(&app);
        assert_eq!(open.notice, None, "{kind}");
        let model = &mut app.document.as_mut().expect("open").model;
        let slot = app.selection.ids()[0];
        let layer = model.get(slot).expect("an object").base().layer_id.clone();
        model.set_layer_locked(&layer, true);
        let locked = of(&app);
        assert!(
            locked
                .notice
                .as_ref()
                .is_some_and(|n| n.contains("Kilidini")),
            "{kind}: says why and how"
        );
        let places = |panel: &Panel| -> Vec<(String, String)> {
            arrange(panel.sections.clone(), panel.kind)
                .iter()
                .flat_map(|s| {
                    let rows = s.rows.iter().filter(|r| !r.note && !r.warn);
                    rows.map(|r| (s.id.to_string(), r.label.to_string()))
                        .collect::<Vec<_>>()
                })
                .collect()
        };
        let (before, after) = (places(&open), places(&locked));
        let there = |(id, label): &(String, String)| {
            let mut rows = locked.sections.iter().filter(|s| s.id == *id);
            rows.any(|s| s.rows.iter().any(|r| r.label == *label))
        };
        let gone: Vec<_> = before
            .iter()
            .filter(|p| there(p) && !after.contains(p))
            .collect();
        let come: Vec<_> = after.iter().filter(|p| !before.contains(p)).collect();
        assert!(
            gone.is_empty() && come.is_empty(),
            "{kind}: gone {gone:?}, come {come:?}"
        );
    }
}

const WINDOW: iced::Size = iced::Size::new(1440.0, 1500.0);

/// The window with Özellikler over most of its right dock.
fn tall(app: &mut App) -> kentos_ui::snapshot::Snapshot {
    use kentos_ui::widget::docking::{Event, Side};
    app.docks
        .update(Event::Shared(Side::Right, vec![0.12, 0.88]));
    let mut snapshot = kentos_ui::snapshot::Snapshot::software(WINDOW).expect("a renderer");
    snapshot.settle(app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    snapshot
}

/// Under the ribbon, whose words may be the panel's too (Geometri).
const RIBBON: f32 = 200.0;

/// Where the panel first shows `words`: in the right dock, under the ribbon.
fn shown(
    snapshot: &mut kentos_ui::snapshot::Snapshot,
    app: &App,
    words: &str,
) -> Option<iced::Rectangle> {
    let left = WINDOW.width - app.docks.size(kentos_ui::widget::docking::Side::Right) - 24.0;
    crate::files_testing::find_texts(snapshot, app, words)
        .into_iter()
        .find(|r| r.x >= left && r.y > RIBBON)
}

/// In the window: Genel, then Geometri with what is measured in its place, then what explains the values, folded until
/// its head is pressed.
#[test]
fn the_headings_fold_and_the_explanations_start_folded() {
    let mut app = objects();
    select(&mut app, &[4]);
    let mut snapshot = tall(&mut app);
    let order = [
        "Genel",
        "Katman",
        // “Renk” and “Çizgi tipi” are columns of the layer table too.
        "Çizgi tipi ölçeği",
        "Geometri",
        "Köşe sayısı",
        "Bu değer nereden geliyor?",
    ];
    let tops = order.map(|words| {
        shown(&mut snapshot, &app, words)
            .unwrap_or_else(|| panic!("{words} is not shown"))
            .y
    });
    assert!(tops.is_sorted_by(|a, b| a < b), "{order:?}: {tops:?}");
    assert!(app.props_closed.contains("valueOrigin"));
    let head = shown(&mut snapshot, &app, "Geometri").expect("its head");
    let click = kentos_ui::snapshot::Input::Click(head.center());
    snapshot.input(
        &mut app,
        App::view,
        &mut |app: &mut App, message| {
            let _ = app.update(message);
        },
        click,
    );
    assert!(
        shown(&mut snapshot, &app, "Köşe sayısı").is_none(),
        "folded with its heading"
    );
    assert!(
        shown(&mut snapshot, &app, "Katman").is_some(),
        "Genel stays"
    );
}

/// Nothing selected: Genel says what new objects take, and a choice there sets it, as the ribbon's lists do.
#[test]
fn with_nothing_selected_the_current_values_are_shown_and_set() {
    let mut app = objects();
    select(&mut app, &[]);
    assert_eq!(value(&app, "Genel", "Renk"), "Katmana göre");
    assert_eq!(value(&app, "Genel", "Çizgi tipi"), "Katmana göre");
    event(&mut app, Event::Color(Vec::new(), Some("#E5484D".into())));
    event(
        &mut app,
        Event::LineType(Vec::new(), Some(kentos_commands::LineType::Dashed)),
    );
    event(&mut app, Event::Weight(Vec::new(), Some(0.35)));
    event(&mut app, Event::Layer(Vec::new(), "nokta".to_owned()));
    assert_eq!(value(&app, "Genel", "Renk"), "Kırmızı");
    assert_eq!(value(&app, "Genel", "Çizgi tipi"), "Kesikli");
    assert_eq!(value(&app, "Genel", "Çizgi kalınlığı"), "0.35 mm");
    assert_eq!(app.draft.color_text().as_deref(), Some("#E5484D"));
    assert_eq!(app.draft.line_weight, Some(0.35));
    let model = &app.document.as_ref().expect("open").model;
    assert_eq!(model.layers().active(), "nokta");
}

/// In the window: a locked object's values are where they were, and over them why they do not change.
#[test]
fn a_locked_object_says_so_over_its_values() {
    let mut app = objects();
    select(&mut app, &[4]);
    let mut snapshot = tall(&mut app);
    let before = shown(&mut snapshot, &app, "Katman").expect("its layer").y;
    let notice = "Kilitli katmanda: değişmez. Kilidini Katmanlar panelinden açın.";
    assert!(shown(&mut snapshot, &app, notice).is_none());
    app.document
        .as_mut()
        .expect("open")
        .model
        .set_layer_locked("parsel", true);
    snapshot.settle(&mut app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    let said = shown(&mut snapshot, &app, notice).expect("the notice").y;
    let after = shown(&mut snapshot, &app, "Katman").expect("its layer").y;
    assert!(said < after, "{said} {after}");
    assert!(after > before, "the notice took its line over them");
}

#[test]
#[ignore = "a listing, run by hand"]
fn listing() {
    let words = |rows: &[Row]| -> String {
        let all: Vec<String> = rows
            .iter()
            .map(|r| {
                let mark = match (r.editor.is_some(), r.held, r.note) {
                    (true, _, _) => "+",
                    (_, true, _) => "=",
                    (_, _, true) => "note ",
                    _ => "-",
                };
                let warn = if r.warn { "!" } else { "" };
                let source = r.source.map(|s| format!(" <{s}>")).unwrap_or_default();
                let value: String = r.value.chars().take(28).collect();
                format!("{warn}{mark}{}={value}{source}", r.label)
            })
            .collect();
        all.join(" | ")
    };
    for (kind, app) in every_kind() {
        let doc = app.document.as_ref().expect("open");
        let panel = app.properties_panel(doc);
        println!("== {kind}");
        for s in arrange(panel.sections, panel.kind) {
            println!("  [{}] {}: {}", s.id, s.title, words(&s.rows));
        }
    }
}

/// The right dock of the window, Özellikler over most of its height: the kinds whose rows mixed the most, a locked
/// object, a wall whose style sets its thickness, several objects one of them locked, and a narrow dock; the dark and
/// the light theme; in `.run/gui-evidence/denetci/`.
///
/// ```text
/// cargo test -p kentos-desktop --lib properties::tests::parts::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use kentos_ui::snapshot::Image;
    use kentos_ui::widget::docking::{Event as Dock, Side};

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/denetci");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    const SHOWN: [&str; 10] = [
        "polygon",
        "line",
        "dimension",
        "wall",
        "opening",
        "space",
        "stair",
        "insert",
        "text",
        "arc",
    ];
    let mut scenes: Vec<(String, App)> = every_kind()
        .into_iter()
        .filter(|(kind, _)| SHOWN.contains(kind))
        .map(|(kind, app)| (kind.to_owned(), app))
        .collect();
    let drawing = objects;
    let mut locked = drawing();
    select(&mut locked, &[4]);
    let model = &mut locked.document.as_mut().expect("open").model;
    model.set_layer_locked("parsel", true);
    scenes.push(("kilitli".into(), locked));
    let mut styled = drawing();
    let wall = styled_wall(&mut styled);
    select(&mut styled, &[wall]);
    scenes.push(("duvar-stilden".into(), styled));
    let mut several = drawing();
    select(&mut several, &[4, 1, 6]);
    scenes.push(("coklu-biri-kilitli".into(), several));
    // Dimensions and leaders together, some of their sections folded.
    let (_, notes) = samples()
        .find(|(name, _)| name == "annotation")
        .expect("the sample of dimensions and leaders");
    let all: Vec<Slot> = notes
        .model
        .entities()
        .filter(|e| matches!(e.kind(), "dimension" | "leader"))
        .map(|e| Slot(e.base().id))
        .collect();
    let (mut mixed, _) = App::boot(None);
    let _ = mixed.update(Message::Opened(Some(Ok(Box::new(notes)))));
    mixed.selection.set(all);
    for id in ["general", "sharedAttrs", "leaders", "dimensions"] {
        let _ = mixed.update(Message::Cad(crate::cad::Event::Properties(Event::Toggle(
            id,
        ))));
    }
    scenes.push(("coklu-karisik".into(), mixed));
    let mut narrow = drawing();
    select(&mut narrow, &[4]);
    narrow.docks.update(Dock::Resized(Side::Right, 200.0));
    scenes.push(("dar-yuva".into(), narrow));
    for (name, mut app) in scenes {
        for (mode, suffix) in [("dark", "koyu"), ("light", "acik")] {
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            let mut snapshot = tall(&mut app);
            let image = snapshot.render(app.view(), &app.theme());
            // The panel's edge is a little left of the dock's own width.
            let x0 = (WINDOW.width - app.docks.size(Side::Right) - 24.0) as u32;
            let y0 = (WINDOW.height * 0.16) as u32;
            let (w, h) = (image.width - x0, image.height - y0);
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in y0..image.height {
                let start = ((y * image.width + x0) * 4) as usize;
                rgba.extend_from_slice(&image.rgba[start..start + (w * 4) as usize]);
            }
            let file = out.join(format!("{name}-{suffix}.png"));
            Image {
                width: w,
                height: h,
                rgba,
            }
            .save(&file)
            .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}

/// How a dimension's number is written stands under one heading, an angle's decimals too (docs/adr/9517).
#[test]
fn a_dimension_s_number_stands_under_its_units() {
    let mut met = std::collections::BTreeSet::new();
    every_object(|file, e, panel| {
        if e.kind() != "dimension" {
            return;
        }
        for s in arrange(panel.sections.clone(), panel.kind) {
            for r in &s.rows {
                if ["Yuvarlama", "Sıfırlar", "Ondalık işareti", "Açı basamağı"]
                    .contains(&r.label.as_ref())
                {
                    assert_eq!(s.title, "Birincil birimler", "{file} {}", r.label);
                    met.insert(r.label.to_string());
                }
            }
        }
    });
    assert_eq!(met.len(), 4, "{met:?}");
}
