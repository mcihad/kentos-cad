//! Veri karşılaştır's list and a row's detail (docs/adr/9359): the rows shown (all or the differences), a cell cut to
//! its column with “…” and its whole text as a tip, the chosen row's fields by their names with the old and the new
//! value side by side, Haritada göster and Tabloda aç; in the list's place, what there is when there is no row (not
//! yet compared, could not compare, compared without a difference with Tüm kayıtları göster).

use iced::widget::{Column, button, column, container, row};
use iced::{Center, Element, Fill};
use kentos_commands::{Entity, LayerNode};
use kentos_geometry_core::geometry::Bounds;
use kentos_geometry_core::ops::compare::{Row, Status};
use kentos_ui::theme::Tokens;
use kentos_ui::widget::table::{self, Table};
use kentos_ui::widget::{Tip, tip};
use kentos_ui::{label, style};

use super::{Event, Outcome, Window, msg, path_of, row_words, status_words};
use crate::app::Message;

/// The rows the list shows: every row, or the differences only.
pub(super) fn shown_rows(o: &Outcome, only_diffs: bool) -> impl Iterator<Item = &Row> {
    o.rows
        .iter()
        .filter(move |r| !only_diffs || r.status != Status::Same)
}

/// The rows a write would copy: the added, removed and changed.
pub(super) fn writable(o: &Outcome) -> usize {
    o.rows
        .iter()
        .filter(|r| r.status != Status::Same && r.status != Status::Key)
        .count()
}

/// A record paired by location in words: “kayıt 2”, or “2 → 3” when the sides' keys differ; nothing for drawing
/// objects.
pub(super) fn record_words(old: Option<&(String, i64)>, new: Option<&(String, i64)>) -> String {
    match (old.map(|(_, k)| *k), new.map(|(_, k)| *k)) {
        (Some(a), Some(b)) if a == b => format!("kayıt {a}"),
        (Some(a), Some(b)) => format!("{a} → {b}"),
        (Some(k), None) | (None, Some(k)) => format!("kayıt {k}"),
        (None, None) => String::new(),
    }
}

/// The box around an object's coordinates, at least 20 m across so a point or a short line is framed at a scale it can
/// be seen at.
pub(super) fn bounds_of(e: &Entity) -> Option<Bounds> {
    fn take(v: &serde_json::Value, b: &mut Bounds) {
        match v {
            serde_json::Value::Array(list) => list.iter().for_each(|x| take(x, b)),
            serde_json::Value::Object(map) => match (
                map.get("x").and_then(serde_json::Value::as_f64),
                map.get("y").and_then(serde_json::Value::as_f64),
            ) {
                (Some(x), Some(y)) => {
                    b.min_x = b.min_x.min(x);
                    b.min_y = b.min_y.min(y);
                    b.max_x = b.max_x.max(x);
                    b.max_y = b.max_y.max(y);
                }
                _ => map.values().for_each(|x| take(x, b)),
            },
            _ => {}
        }
    }
    let mut b = Bounds {
        min_x: f64::INFINITY,
        min_y: f64::INFINITY,
        max_x: f64::NEG_INFINITY,
        max_y: f64::NEG_INFINITY,
    };
    take(&serde_json::to_value(e).ok()?, &mut b);
    if b.min_x > b.max_x {
        return None;
    }
    const LEAST: f64 = 20.0;
    let grow = |lo: &mut f64, hi: &mut f64| {
        let short = LEAST - (*hi - *lo);
        if short > 0.0 {
            *lo -= short / 2.0;
            *hi += short / 2.0;
        }
    };
    grow(&mut b.min_x, &mut b.max_x);
    grow(&mut b.min_y, &mut b.max_y);
    Some(b)
}

/// A field's name as the layer shows it: its alias with the name, or the name.
fn field_title(trees: [&[LayerNode]; 2], layers: [Option<&str>; 2], name: &str) -> String {
    let alias = trees.iter().zip(layers).find_map(|(tree, layer)| {
        let mut all = Vec::new();
        super::walk(tree, &[], &mut all);
        let (node, _) = all
            .into_iter()
            .find(|(n, _)| Some(n.id.as_str()) == layer)?;
        node.fields
            .iter()
            .find(|f| f.name == name)
            .and_then(|f| f.alias.clone())
            .filter(|a| a != name)
    });
    match alias {
        Some(a) => format!("{a} ({name})"),
        None => name.to_owned(),
    }
}

/// The chosen row's lines: Alan, Eski, Yeni and whether it changed, every field of either side in name order.
pub(super) fn detail_lines(o: &Outcome, r: &Row) -> Vec<(String, String, String, bool)> {
    let a = r.old.map(|i| &o.old[i]);
    let b = r.new.map(|i| &o.new[i]);
    let mut names: std::collections::BTreeSet<&String> = Default::default();
    for e in [a, b].into_iter().flatten() {
        names.extend(e.base().attrs.keys());
    }
    let trees: [&[LayerNode]; 2] = [&o.new_tree, &o.old_tree];
    let layers = [
        b.map(|e| e.base().layer_id.as_str()),
        a.map(|e| e.base().layer_id.as_str()),
    ];
    names
        .into_iter()
        .map(|n| {
            let old = a
                .and_then(|e| e.base().attrs.get(n))
                .cloned()
                .unwrap_or_default();
            let new = b
                .and_then(|e| e.base().attrs.get(n))
                .cloned()
                .unwrap_or_default();
            let changed = r.fields.iter().any(|f| f == n);
            (field_title(trees, layers, n), old, new, changed)
        })
        .collect()
}

/// A side's record in words: its layer's whole path and its key.
fn side_words(tree: &[LayerNode], e: Option<&Entity>, key: Option<&(String, i64)>) -> String {
    match (e, key) {
        (Some(e), Some((_, k))) => format!("{} · kayıt {k}", path_of(tree, &e.base().layer_id)),
        (Some(e), None) => path_of(tree, &e.base().layer_id),
        (None, _) => "—".to_owned(),
    }
}

/// What stands in the list's place when there is no row to show; none when there are rows.
pub(super) fn empty_words(w: &Window) -> Option<(String, bool)> {
    if let Some(why) = &w.failed {
        return Some((format!("Karşılaştırılamadı: {why}"), false));
    }
    let Some(o) = &w.outcome else {
        return Some((
            "Henüz karşılaştırılmadı: Eski ve Yeni veriyi seçip Karşılaştır'a basın.".to_owned(),
            false,
        ));
    };
    if o.rows.is_empty() {
        return Some((
            "Karşılaştırılacak nesne yok: iki tarafta da seçilen katmanlarda nesne ya da satır bulunmadı.".to_owned(),
            false,
        ));
    }
    if shown_rows(o, w.only_diffs).next().is_none() {
        let same = o.rows.iter().filter(|r| r.status == Status::Same).count();
        return Some((format!("Fark bulunmadı · {same} kayıt aynı."), true));
    }
    None
}

/// The list: its rows, or what stands in their place.
pub(super) fn list<'a>(w: &'a Window, shown: Vec<Vec<String>>) -> Element<'a, Message> {
    if let Some((words, all)) = empty_words(w) {
        let mut out = column![label::body(words)].spacing(10).align_x(Center);
        if all {
            out = out.push(
                button(label::caption("Tüm kayıtları göster"))
                    .padding(kentos_ui::theme::metrics::action_small())
                    .style(style::button::secondary)
                    .on_press(msg(Event::OnlyDiffs(false))),
            );
        }
        return container(out)
            .center_x(Fill)
            .center_y(240.0)
            .style(style::container::field_box)
            .into();
    }
    let statuses: Vec<Status> = w
        .outcome
        .as_ref()
        .map(|o| shown_rows(o, w.only_diffs).map(|r| r.status).collect())
        .unwrap_or_default();
    let chosen = w.chosen;
    let widths: [f32; 7] = [200.0, 90.0, 80.0, 160.0, 160.0, 80.0, 140.0];
    let heads = [
        "Durum",
        "Tür",
        "Anahtar",
        "Eski katman",
        "Yeni katman",
        "Konum farkı",
        "Değişen alanlar",
    ];
    let columns = heads
        .iter()
        .zip(widths)
        .map(|(h, wd)| table::Column::new(*h).width(wd));
    let body = Table::new(columns)
        .virtualized(shown.len(), move |i| {
            let words = &shown[i];
            let status = statuses[i];
            let cells = words.iter().enumerate().map(move |(c, t)| {
                let cell = table::text(t.clone());
                let cell: Element<'_, Message> = if c == 0 {
                    cell.style(move |theme: &iced::Theme| {
                        let tk = Tokens::of(theme);
                        iced::widget::text::Style {
                            color: Some(match status {
                                Status::Added => tk.success,
                                Status::Removed => tk.danger,
                                Status::Geometry | Status::Attributes | Status::Both => tk.warning,
                                _ => tk.muted,
                            }),
                        }
                    })
                    .into()
                } else {
                    cell.into()
                };
                // A path or a list of fields may be cut: its whole text as the tip (the row's detail says it too).
                if matches!(c, 3 | 4 | 6) && !t.is_empty() {
                    tip(
                        cell,
                        Tip::new(t.clone()).when_cut(),
                        iced::widget::tooltip::Position::Top,
                    )
                } else {
                    cell
                }
            });
            table::Row::new(cells)
                .selected(chosen == Some(i))
                .on_press(msg(Event::Show(i)))
        })
        .horizontal()
        .height(240.0);
    container(body)
        .style(style::container::field_box)
        .width(Fill)
        .into()
}

/// The chosen row's detail: what it is, each side's record, the fields side by side, Haritada göster and Tabloda aç.
pub(super) fn detail(w: &Window) -> Option<Element<'_, Message>> {
    let o = w.outcome.as_ref()?;
    let r = shown_rows(o, w.only_diffs).nth(w.chosen?)?;
    let a = r.old.map(|i| &o.old[i]);
    let b = r.new.map(|i| &o.new[i]);
    let mut pairs = kentos_ui::widget::Pairs::new()
        .spacing_x(10.0)
        .spacing_y(2.0)
        .push(
            label::caption("Eski").style(style::text::muted),
            label::caption(side_words(
                &o.old_tree,
                a,
                r.old.and_then(|i| o.old_keys[i].as_ref()),
            )),
        )
        .push(
            label::caption("Yeni").style(style::text::muted),
            label::caption(side_words(
                &o.new_tree,
                b,
                r.new.and_then(|i| o.new_keys[i].as_ref()),
            )),
        );
    if let Some(d) = r.distance.filter(|d| *d > 0.0) {
        pairs = pairs.push(
            label::caption("Konum farkı").style(style::text::muted),
            label::caption(format!(
                "{} m",
                kentos_geometry_core::display::fixed_comma(d, 3)
            )),
        );
    }
    let lines = detail_lines(o, r);
    let mut fields = Column::new().spacing(2).push(
        row![
            label::caption("Alan").style(style::text::muted).width(Fill),
            label::caption("Eski").style(style::text::muted).width(Fill),
            label::caption("Yeni").style(style::text::muted).width(Fill),
        ]
        .spacing(10),
    );
    for (name, old, new, changed) in lines {
        let mark = move |t: String| {
            label::caption(t)
                .width(Fill)
                .style(move |theme: &iced::Theme| {
                    let tk = Tokens::of(theme);
                    iced::widget::text::Style {
                        color: Some(if changed { tk.warning } else { tk.text }),
                    }
                })
        };
        fields = fields.push(row![mark(name), mark(old), mark(new)].spacing(10));
    }
    let action = |t: &'static str, e: Event| {
        button(label::caption(t))
            .padding(kentos_ui::theme::metrics::action_small())
            .style(style::button::secondary)
            .on_press(msg(e))
    };
    Some(
        container(
            column![
                label::caption(format!("Ayrıntı · {}", status_words(r.status)))
                    .font(kentos_ui::theme::typography::ui_strong()),
                pairs,
                fields,
                row![
                    action("Haritada göster", Event::Map),
                    action("Tabloda aç", Event::Table)
                ]
                .spacing(6),
            ]
            .spacing(8),
        )
        .padding(10)
        .width(Fill)
        .style(style::container::tile)
        .into(),
    )
}

/// The rows' words as the list shows them.
pub(super) fn shown_words(w: &Window, metres: &dyn Fn(f64) -> String) -> Vec<Vec<String>> {
    w.outcome.as_ref().map_or_else(Vec::new, |o| {
        shown_rows(o, w.only_diffs)
            .map(|r| row_words(o, r, metres))
            .collect()
    })
}
