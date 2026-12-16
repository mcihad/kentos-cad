//! Öznitelikler's two parts (docs/adr/9254) over the objects of the shared samples: what can be changed stays first and
//! in its order, what can only be read is under Bilgiler, and no row is lost between them.

use kentos_commands::capabilities::KINDS;
use kentos_commands::{DocumentSnapshotV2, Workspace};

use super::super::arrange::{FACTS, arrange, changes, main_measures};
use super::super::rows::{Panel, Section, Shown, panel};
use super::*;
use crate::document::Document;

/// Every row any program shows.
const ALL: Shown = Shown {
    crs: true,
    widths: true,
    mask: true,
    separators: true,
};

/// The samples' drawings as projects of `workspace`, each with its file's name.
fn samples(workspace: Workspace) -> impl Iterator<Item = (String, Document)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/kcad/v2");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("the samples")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files.into_iter().filter_map(move |file| {
        let text = std::fs::read_to_string(&file).expect("reads");
        let mut snapshot: DocumentSnapshotV2 = serde_json::from_str(&text).ok()?;
        snapshot.settings.workspace = Some(workspace);
        let doc = Document::from_v2(snapshot, None).ok()?;
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        Some((name.into_owned(), doc))
    })
}

/// Every object of the samples with its panel, as a drawing project's and as a GIS one's: `each` is told the project's
/// kind, the sample and the object.
fn every_object(mut each: impl FnMut(Workspace, &str, &Entity, &Panel)) {
    for workspace in [Workspace::Cad, Workspace::Gis] {
        for (name, doc) in samples(workspace) {
            for e in doc.model.entities() {
                let shown = panel(&doc, &[Slot(e.base().id)], |_| (0.0, 0.0), ALL);
                each(workspace, &name, e, &shown);
            }
        }
    }
}

/// Several objects of the samples selected together with their panel, as [`every_object`]: all of a kind, and all a
/// sample has. `each` is told what is selected.
fn every_several(mut each: impl FnMut(String, &Panel)) {
    for workspace in [Workspace::Cad, Workspace::Gis] {
        for (name, doc) in samples(workspace) {
            let mut kinds: BTreeMap<&'static str, Vec<Slot>> = BTreeMap::new();
            for e in doc.model.entities() {
                kinds.entry(e.kind()).or_default().push(Slot(e.base().id));
            }
            let all = kinds.values().flatten().copied().collect();
            for (what, slots) in kinds.into_iter().chain([("all", all)]) {
                if slots.len() > 1 {
                    let shown = panel(&doc, &slots, |_| (1.0, 1.0), ALL);
                    each(format!("{workspace:?} {name} {what}"), &shown);
                }
            }
        }
    }
}

/// An object of every kind selected, each in a sample that has it on an open layer, as a project of `workspace`.
fn every_kind(workspace: Workspace) -> Vec<(&'static str, App)> {
    let mut left: Vec<&'static str> = KINDS.to_vec();
    let mut out = Vec::new();
    for (_, doc) in samples(workspace) {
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

/// The sections whose rows keep their own order, read or changed: the layer's fields, the form's, the block's, and the
/// states that offer what to do about them.
const WHOLE: [&str; 11] = [
    "picked-piece",
    "fields",
    "attrs",
    "sharedAttrs",
    "blockAttrs",
    "casework",
    "dimension-set",
    "elevation",
    "module",
    "section",
    "topology",
];

fn whole(id: &str) -> bool {
    WHOLE.contains(&id) || (id.starts_with("blockParams") && id != "blockParams")
}

/// Among what changes a row that is not changed says why it is not, or warns of what the rows over it put right; under
/// Bilgiler nothing is changed. Every row is in one of the two, once, with the notes it had.
fn parted(at: &str, panel: &Panel) {
    let parts = arrange(panel.sections.clone());
    for s in parts.change.iter().filter(|s| !whole(&s.id)) {
        for (k, r) in s.rows.iter().enumerate() {
            let warns = s.rows[k + 1..]
                .iter()
                .take_while(|n| n.note)
                .any(|n| n.warn);
            assert!(
                r.note || changes(r) || r.source.is_some() || r.warn || warns,
                "{at}: {} / {} is only read",
                s.title,
                r.label
            );
        }
        assert!(
            s.rows.iter().any(|r| !r.note),
            "{at}: {} has no row",
            s.title
        );
    }
    let told = || parts.told.iter().flat_map(|s| &s.rows);
    for r in parts.facts.iter().chain(told()) {
        assert!(!changes(r), "{at}: {} is changed here", r.label);
    }
    let sorted = |mut all: Vec<Vec<(String, String)>>| {
        all.sort();
        all
    };
    let of = |sections: &[Section]| sections.iter().flat_map(|s| read(&s.rows)).collect();
    let after: Vec<_> = [of(&parts.change), read(&parts.facts), of(&parts.told)].concat();
    assert_eq!(sorted(of(&panel.sections)), sorted(after), "{at}");
}

#[test]
fn what_is_only_read_is_not_between_what_changes_and_no_row_is_lost() {
    let mut met = std::collections::BTreeSet::new();
    every_object(|workspace, file, e, panel| {
        let at = format!("{workspace:?} {file} {} #{}", e.kind(), e.base().id);
        met.insert(e.kind());
        assert!(
            arrange(panel.sections.clone()).tells(),
            "{at}: what it is can only be read"
        );
        parted(&at, panel);
    });
    assert!(
        KINDS.iter().all(|k| met.contains(k)),
        "every kind was met: {met:?}"
    );
    every_several(|at, panel| parted(&at, panel));
}

/// The rows keep the order they had: a section's among what changes, and under Bilgiler the object's own first.
fn in_order(at: &str, panel: &Panel) {
    /// Whether `some` is `all` with rows left out.
    fn within(some: &[Vec<(String, String)>], all: &[Vec<(String, String)>]) -> bool {
        let mut rest = all.iter();
        some.iter().all(|g| rest.any(|h| h == g))
    }
    let parts = arrange(panel.sections.clone());
    // What is read of some of the objects selected is a section of its own under Bilgiler, folded on its own.
    let of = |s: &Section| s.id.trim_end_matches(":facts").to_owned();
    let all: Vec<String> = panel.sections.iter().map(of).collect();
    for part in [&parts.change, &parts.told] {
        let mut rest = all.iter();
        for s in part {
            assert!(rest.any(|id| *id == of(s)), "{at}: {} of {all:?}", s.id);
            let was = panel.sections.iter().find(|a| of(a) == of(s));
            let was = was.expect("its section");
            assert_eq!(s.title, was.title, "{at}");
            assert!(
                within(&read(&s.rows), &read(&was.rows)),
                "{at}: {}",
                s.title
            );
        }
    }
    let (own, others): (Vec<&Section>, Vec<&Section>) =
        panel.sections.iter().partition(|s| s.id == "general");
    let rows: Vec<Vec<(String, String)>> = own
        .into_iter()
        .chain(others)
        .flat_map(|s| read(&s.rows))
        .collect();
    assert!(within(&read(&parts.facts), &rows), "{at}: Bilgiler");
}

#[test]
fn both_parts_keep_the_rows_in_their_order() {
    every_object(|workspace, file, e, panel| {
        let at = format!("{workspace:?} {file} {} #{}", e.kind(), e.base().id);
        in_order(&at, panel);
        let parts = arrange(panel.sections.clone());
        assert_eq!(
            parts.facts[0].label, "Nesne türü",
            "{at}: what it is, first"
        );
    });
    every_several(|at, panel| in_order(&at, panel));
}

/// No name of the program's stands for two things: a row right under Bilgiler is not named as one that changes (a wall's
/// Tür is Duvar or Giydirme cephe; what the object is, is its Nesne türü). The names of attributes, fields and a block's
/// parameters are their owner's.
#[test]
fn nothing_read_has_the_name_of_something_that_changes() {
    let mut twice = std::collections::BTreeSet::new();
    let mut look = |kind: &str, panel: &Panel| {
        let parts = arrange(panel.sections.clone());
        let owners = |id: &str| {
            matches!(id, "attrs" | "blockAttrs" | "fields" | "sharedAttrs")
                || id.starts_with("blockParams")
        };
        let names: Vec<&str> = parts
            .change
            .iter()
            .filter(|s| !owners(&s.id))
            .flat_map(|s| &s.rows)
            .filter(|r| !r.note)
            .map(|r| r.label.as_ref())
            .collect();
        for r in parts.facts.iter().filter(|r| !r.note) {
            if names.contains(&r.label.as_ref()) {
                twice.insert(format!("{kind}: {}", r.label));
            }
        }
    };
    every_object(|_, _, e, panel| look(e.kind(), panel));
    every_several(|at, panel| look(&at, panel));
    assert!(twice.is_empty(), "{twice:#?}");
}

/// Of several objects, what can only be read of some of them keeps their section's name under Bilgiler: “Kırmalar” is
/// the three dimensions', not the whole selection's. The totals are the selection's and need no name.
#[test]
fn what_is_read_of_some_of_the_objects_keeps_their_name_under_bilgiler() {
    let mut met = std::collections::BTreeSet::new();
    every_several(|at, panel| {
        let parts = arrange(panel.sections.clone());
        for r in parts.facts.iter().filter(|r| !r.note) {
            assert!(
                r.label.starts_with("Toplam "),
                "{at}: {} is of some, and is not said of whom",
                r.label
            );
        }
        met.extend(parts.told.into_iter().map(|s| s.title.to_string()));
    });
    for name in [
        "Ölçüler (3)",
        "Kılavuzlar (1)",
        "Yazılar (2)",
        "Ölçekli açıklama",
    ] {
        assert!(met.contains(name), "{name}: {met:?}");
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

/// A value that its style, its level, its editor or its being a room separator sets keeps its row among what changes and
/// says which; one under which a note says it, the note.
#[test]
fn a_value_set_elsewhere_keeps_its_place_and_says_by_what() {
    use serde_json::json;
    let mut said = std::collections::BTreeSet::new();
    let mut hear = |kind: &'static str, panel: &Panel| {
        for s in arrange(panel.sections.clone()).change {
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
    every_object(|_, _, e, panel| hear(e.kind(), panel));
    // Walls whose components are all of their own thickness, with a style and without one, and a roof in layers: no
    // sample has them.
    let mut app = objects();
    crate::files_testing::make_cad(&mut app);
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
        hear(kind, &panel(doc, &[Slot(slot)], |_| (0.0, 0.0), ALL));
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
    for workspace in [Workspace::Cad, Workspace::Gis] {
        for (kind, mut app) in every_kind(workspace) {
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
                arrange(panel.sections.clone())
                    .change
                    .iter()
                    .filter(|s| !whole(&s.id))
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
                "{workspace:?} {kind}: gone {gone:?}, come {come:?}"
            );
        }
    }
}

/// The main measures of what is selected: an area and its perimeter, a line's length and direction, several objects'
/// totals; nothing for a point.
#[test]
fn the_main_measures_are_one_or_two_figures_with_their_units() {
    let mut app = objects();
    let mut said = |slots: &[u32]| -> Vec<String> {
        select(&mut app, slots);
        let doc = app.document.as_ref().expect("open");
        main_measures(&arrange(app.properties_panel(doc).sections))
            .iter()
            .map(|r| {
                format!(
                    "{} {} {}",
                    r.label,
                    r.value,
                    r.unit.as_deref().unwrap_or("")
                )
            })
            .collect()
    };
    assert_eq!(said(&[4]), ["Alan 120.00 m²", "Çevre 44.000 m"]);
    assert_eq!(said(&[1]).len(), 2);
    assert!(said(&[1])[0].starts_with("Uzunluk "));
    assert_eq!(said(&[]), [""; 0]);
}

const WINDOW: iced::Size = iced::Size::new(1440.0, 1500.0);

/// The window with Öznitelikler over most of its right dock.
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

/// In the window: the main measures, then the sections that change, then Bilgiler and what is under it; its head folds
/// that and opens it again, and the measures stay in sight.
#[test]
fn bilgiler_is_under_what_changes_and_folds_by_its_head() {
    let mut app = objects();
    crate::files_testing::make_cad(&mut app);
    select(&mut app, &[4]);
    let mut snapshot = tall(&mut app);
    let order = [
        "Alan",
        "Genel",
        "Katman",
        "Geometri",
        FACTS,
        "Nesne türü",
        "Köşe sayısı",
        "Bu değer nereden geliyor?",
    ];
    let tops = order.map(|words| {
        shown(&mut snapshot, &app, words)
            .unwrap_or_else(|| panic!("{words} is not shown"))
            .y
    });
    assert!(tops.is_sorted_by(|a, b| a < b), "{order:?}: {tops:?}");
    let press = |snapshot: &mut kentos_ui::snapshot::Snapshot, app: &mut App| {
        let head = shown(snapshot, app, FACTS).expect("its head");
        let click = kentos_ui::snapshot::Input::Click(head.center());
        snapshot.input(
            app,
            App::view,
            &mut |app: &mut App, message| {
                let _ = app.update(message);
            },
            click,
        );
    };
    press(&mut snapshot, &mut app);
    for words in ["Nesne türü", "Köşe sayısı", "Bu değer nereden geliyor?"] {
        assert!(
            shown(&mut snapshot, &app, words).is_none(),
            "{words}, folded"
        );
    }
    for words in ["Alan", "Genel", "Geometri", FACTS] {
        assert!(shown(&mut snapshot, &app, words).is_some(), "{words} stays");
    }
    press(&mut snapshot, &mut app);
    assert!(
        shown(&mut snapshot, &app, "Köşe sayısı").is_some(),
        "open again"
    );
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
    let facts = shown(&mut snapshot, &app, FACTS).expect("Bilgiler").y;
    let after = shown(&mut snapshot, &app, "Katman").expect("its layer").y;
    assert!(said < after && after < facts, "{said} {after} {facts}");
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
    for workspace in [Workspace::Cad, Workspace::Gis] {
        for (kind, app) in every_kind(workspace) {
            let doc = app.document.as_ref().expect("open");
            let parts = arrange(app.properties_panel(doc).sections);
            let main: Vec<String> = main_measures(&parts)
                .iter()
                .map(|r| format!("{} {}", r.label, r.value))
                .collect();
            println!("== {kind} {workspace:?} ({})", main.join(", "));
            for s in &parts.change {
                println!("  [{}] {}: {}", s.id, s.title, words(&s.rows));
            }
            println!("  {FACTS}: {}", words(&parts.facts));
            for s in &parts.told {
                println!("  {FACTS} [{}] {}: {}", s.id, s.title, words(&s.rows));
            }
        }
    }
}

/// How often the eye goes from a row that changes to one that does not and back, over the samples' objects on open
/// layers, before and after the two parts (docs/adr/9254).
#[test]
#[ignore = "a count, run by hand"]
fn turns() {
    let turns = |rows: &mut dyn Iterator<Item = &Row>| {
        let kinds: Vec<bool> = rows
            .filter(|r| !r.note)
            .map(|r| r.editor.is_some())
            .collect();
        kinds.windows(2).filter(|w| w[0] != w[1]).count()
    };
    let mut kinds: BTreeMap<&'static str, (usize, usize, usize)> = BTreeMap::new();
    every_object(|workspace, _, e, panel| {
        if workspace != Workspace::Cad || panel.notice.is_some() {
            return;
        }
        let before = turns(&mut panel.sections.iter().flat_map(|s| &s.rows));
        let parts = arrange(panel.sections.clone());
        let after = turns(
            &mut parts
                .change
                .iter()
                .flat_map(|s| &s.rows)
                .chain(&parts.facts)
                .chain(parts.told.iter().flat_map(|s| &s.rows)),
        );
        let all = kinds.entry(e.kind()).or_default();
        *all = (all.0 + 1, all.1 + before, all.2 + after);
    });
    let (mut objects, mut before, mut after) = (0, 0, 0);
    for (kind, (n, b, a)) in &kinds {
        println!(
            "{kind}: {n} nesne, {:.1} → {:.1}",
            *b as f64 / *n as f64,
            *a as f64 / *n as f64
        );
        (objects, before, after) = (objects + n, before + b, after + a);
    }
    println!(
        "toplam: {objects} nesne, {:.2} → {:.2}",
        before as f64 / objects as f64,
        after as f64 / objects as f64
    );
}

/// The right dock of the window, Öznitelikler over most of its height: the kinds whose rows mixed the most, a locked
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
    let mut scenes: Vec<(String, App)> = every_kind(Workspace::Cad)
        .into_iter()
        .filter(|(kind, _)| SHOWN.contains(kind))
        .map(|(kind, app)| (kind.to_owned(), app))
        .collect();
    let drawing = || {
        let mut app = objects();
        crate::files_testing::make_cad(&mut app);
        app
    };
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
    // Dimensions and leaders together, the sections of what changes folded: Bilgiler, with what is read of each.
    let (_, notes) = samples(Workspace::Cad)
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
