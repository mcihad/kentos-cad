//! The ribbon's icons as one family (usage review G30-49, docs/adr/9394): a large button's icon lays about as much ink
//! as its neighbours', reaches about as far on its 20 grid, and no stroke is heavier than the grid's emphasis. The
//! measure is the kit's (`kentos_ui::icon::facts`), from the icons' outlines.

use std::collections::BTreeMap;

use crate::catalog::{Item, Size, catalog};

/// The icons of every large button of every module's ribbon, by their markup, with where one stands.
fn large_icons() -> BTreeMap<&'static str, String> {
    let mut out = BTreeMap::new();
    for (module, workspace, work) in crate::ribbon_grid_tests::MODULES {
        let app = crate::ribbon_grid_tests::module_app(workspace, work);
        for tab in app.ribbon_tabs() {
            for panel in &tab.panels {
                for item in &panel.items {
                    let (size, id, icon) = match item {
                        Item::Command { id, size } => (*size, *id, None),
                        Item::Split { entries, size, .. } => (*size, entries[0].id, entries[0].icon),
                        Item::Menu { ids, size, .. } => (*size, ids[0], None),
                        Item::Builtin(_) => continue,
                    };
                    if size == Size::Small {
                        continue;
                    }
                    let Some(command) = catalog().get(id) else { continue };
                    let markup = match icon.and_then(crate::icons::web_markup) {
                        Some(markup) => markup,
                        None => match command.icon {
                            kentos_ui::icon::Icon::Svg(markup) => markup,
                            _ => continue,
                        },
                    };
                    out.entry(markup)
                        .or_insert_with(|| format!("{module} › {} › {} › {}", tab.label, panel.label, command.title));
                }
            }
        }
    }
    out
}

/// The table: each large icon's ink, extent and thickest stroke.
#[test]
#[ignore = "a table: cargo test -p kentos-desktop --lib icon_family_tests::report -- --ignored --nocapture"]
fn report() {
    let mut rows: Vec<(f32, String)> = Vec::new();
    for (markup, place) in large_icons() {
        let Some(f) = kentos_ui::icon::facts(markup) else { continue };
        let [l, t, r, b] = f.extent;
        rows.push((f.ink, format!("ink {:.3}  {:4.1}×{:4.1}  thick {:.1}  {place}", f.ink, r - l, b - t, f.thickest)));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, row) in rows {
        println!("{row}");
    }
}

/// Every large button's icon is one of the family (G30-49): it lays 0.08 to 0.36 of its grid in ink, reaches 11 to 18
/// of its 20 units and stays on the grid, and no stroke is heavier than the grid's emphasis (2.4: the edge a corner
/// tool makes, DESIGN.md §6).
#[test]
fn every_large_icon_is_of_one_family() {
    let mut wrong = Vec::new();
    for (markup, place) in large_icons() {
        let Some(f) = kentos_ui::icon::facts(markup) else {
            wrong.push(format!("{place}: draws nothing"));
            continue;
        };
        let [l, t, r, b] = f.extent;
        let reach = (r - l).max(b - t);
        if !(0.08..=0.36).contains(&f.ink) {
            wrong.push(format!("{place}: ink {:.3}", f.ink));
        }
        if !(11.0..=18.0).contains(&reach) {
            wrong.push(format!("{place}: reaches {reach:.1}"));
        }
        if l < 0.5 || t < 0.5 || r > 19.5 || b > 19.5 {
            wrong.push(format!("{place}: off its grid ({l:.1}, {t:.1}, {r:.1}, {b:.1})"));
        }
        if f.thickest > 2.4 {
            wrong.push(format!("{place}: a stroke of {:.1}", f.thickest));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
