//! A row of an extension's panel pressed (docs/adr/8057 §127): it stays chosen, the drawing shows its object (its
//! `uid`) or its place (its `bbox`, four numbers in the drawing's unit), and the component's `onSelect` command runs
//! with the row's `key` as the component's value. Neither of the three is a column.
//!
//! The command is about the row, not the form: it is given the inputs as they stand (a field still empty or wrong is
//! none, nothing is asked), and its rows go to no table of their own (the pressed table would be emptied by them): it
//! fills what it wants with `ctx.panel.rows`.

use iced::Task;
use kentos_extensions::ui_panel::Component;
use serde_json::{Map, Value};

use super::panels::OpenPanel;
use crate::app::{App, Message};

/// A row component's chosen row: its place among all the rows and its `key`, none when it has none.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chosen {
    pub(crate) row: usize,
    pub(crate) key: Value,
}

/// The place a row names (`bbox`: x0, y0, x1, y1), its corners in order; none when it names none.
pub(super) fn place_of(row: &Value) -> Option<kentos_commands::Bounds> {
    let given = row.get("bbox")?.as_array().filter(|b| b.len() == 4)?;
    let mut n = [0.0; 4];
    for (to, from) in n.iter_mut().zip(given) {
        *to = from.as_f64().filter(|v| v.is_finite())?;
    }
    Some(kentos_commands::Bounds {
        min_x: n[0].min(n[2]),
        min_y: n[1].min(n[3]),
        max_x: n[0].max(n[2]),
        max_y: n[1].max(n[3]),
    })
}

impl OpenPanel {
    /// Whether a press on a row of component `id` runs a command.
    pub(super) fn selects(&self, id: &str) -> bool {
        self.definition
            .body
            .iter()
            .any(|c| c.id() == Some(id) && c.on_select().is_some())
    }

    /// The columns component `id` shows: its rows' own, not what a press reads of them.
    pub(super) fn columns_of<'a>(&self, id: &str, columns: &'a [String]) -> Vec<&'a String> {
        let selects = self.selects(id);
        columns
            .iter()
            .filter(|c| !matches!(c.as_str(), "uid" | "bbox") && !(selects && c.as_str() == "key"))
            .collect()
    }

    /// Whether a press on `row` of component `id` does anything (one that does not is drawn as text, not as a button).
    pub(super) fn pressable(&self, id: &str, row: &Value) -> bool {
        self.selects(id) || row.get("uid").is_some_and(Value::is_string) || place_of(row).is_some()
    }

    /// New rows in component `id`, from their first page and without a cursor; the row chosen before stays chosen when
    /// one of them has its key, on its page.
    pub(super) fn put_rows(&mut self, id: &str, columns: Vec<String>, rows: Vec<Value>) {
        self.tables.insert(id.to_owned(), (columns, rows));
        self.pages.remove(id);
        self.cursor.remove(id);
        if let Some(before) = self.chosen.remove(id) {
            self.choose_key(id, &before.key);
        }
    }

    /// The row of component `id` with `key` chosen, its page shown; false (and none chosen) when no row has it.
    pub(super) fn choose_key(&mut self, id: &str, key: &Value) -> bool {
        self.chosen.remove(id);
        let row = (!key.is_null())
            .then(|| self.tables.get(id))
            .flatten()
            .and_then(|(_, rows)| rows.iter().position(|r| r.get("key") == Some(key)));
        let Some(row) = row else { return false };
        self.choose_row(id, row);
        if let Some(per) = self.page_rows(id) {
            self.pages.insert(id.to_owned(), row / per);
        }
        true
    }

    /// Row `row` of component `id` chosen: the cursor the arrows moved gives it its place.
    pub(super) fn choose_row(&mut self, id: &str, row: usize) {
        let key = self
            .tables
            .get(id)
            .and_then(|(_, rows)| rows.get(row)?.get("key").cloned())
            .unwrap_or(Value::Null);
        self.cursor.remove(id);
        self.chosen.insert(id.to_owned(), Chosen { row, key });
    }

    /// The rows component `id` shows a page; none for one without pages.
    fn page_rows(&self, id: &str) -> Option<usize> {
        match self.definition.body.iter().find(|c| c.id() == Some(id))? {
            Component::Table { .. } => Some(super::panel_view::PAGE_ROWS),
            Component::Card { .. } => Some(super::panel_view::SHOWN_CARDS),
            _ => None,
        }
    }

    /// The row marked in component `id`: where the arrows are, else the chosen one; none past its `count` rows.
    pub(super) fn marked(&self, id: &str, count: usize) -> Option<usize> {
        self.cursor
            .get(id)
            .copied()
            .or_else(|| self.chosen.get(id).map(|c| c.row))
            .filter(|&row| row < count)
    }

    /// Each input's value as it stands and each chosen row's key, none for one left empty or wrong.
    pub(super) fn params_as_they_are(&self) -> Value {
        let mut out = Map::new();
        for c in &self.definition.body {
            if self.read_into(c, &mut out).is_err()
                && let Some(id) = c.id()
            {
                out.insert(id.to_owned(), Value::Null);
            }
        }
        Value::Object(out)
    }
}

impl App {
    /// Row `row` of component `id` pressed in the open panel at `at` (a click, or Enter on the cursor's row).
    pub(super) fn ext_panel_row(&mut self, at: usize, id: &str, row: usize) -> Task<Message> {
        let Some(panel) = self.extensions.panels.get_mut(at) else {
            return Task::none();
        };
        let Some(given) = panel.tables.get(id).and_then(|(_, rows)| rows.get(row)) else {
            return Task::none();
        };
        let uid = given.get("uid").and_then(Value::as_str).map(str::to_owned);
        let place = place_of(given);
        panel.choose_row(id, row);
        let shown = match (uid, place) {
            (Some(uid), _) => self.ext_show_object(
                &uid,
                "Satırın nesnesi çizimde yok: silinmiş ya da başka bir çizim açık.",
            ),
            (None, Some(place)) => {
                if self.document.is_some() {
                    self.zoom_to_bounds(&place);
                }
                Task::none()
            }
            _ => Task::none(),
        };
        Task::batch([shown, self.ext_panel_changed(at, id)])
    }
}

#[cfg(test)]
mod tests {
    use kentos_extensions::ui_panel;
    use kentos_ui::snapshot::Snapshot;
    use serde_json::json;

    use super::super::panels::PanelEvent;
    use super::*;

    /// A panel of a required name, a table whose rows run `goster` when pressed, a tree and cards of the same, and a
    /// table that only shows objects.
    fn panel() -> OpenPanel {
        let value = json!({ "format": ui_panel::FORMAT, "schemaVersion": ui_panel::VERSION, "title": "Bulgular",
            "body": [
                { "type": "textField", "id": "ad", "label": "Ad", "required": true },
                { "type": "numberField", "id": "adet", "label": "Adet" },
                { "type": "table", "id": "liste", "onSelect": "goster" },
                { "type": "tree", "id": "agac", "group": ["konu"], "onSelect": "goster" },
                { "type": "card", "id": "kartlar", "onSelect": "goster" },
                { "type": "table", "id": "yerler" }
            ] });
        OpenPanel::new(
            "tr.ornek.deneme",
            "bulgular",
            ui_panel::read(&value).expect("a panel"),
        )
    }

    fn rows(keys: &[&str]) -> Vec<Value> {
        keys.iter()
            .map(|k| json!({ "konu": "Merdiven", "bulgu": format!("Bulgu {k}"), "key": k, "bbox": [10, 20, 4, 8] }))
            .collect()
    }

    fn columns() -> Vec<String> {
        ["konu", "bulgu", "key", "bbox"].map(str::to_owned).to_vec()
    }

    /// A row's place is its four finite numbers, its corners in order; anything else is none.
    #[test]
    fn a_rows_place_is_its_four_numbers() {
        let b = place_of(&json!({ "bbox": [10, 20.5, 4, 8] })).expect("a place");
        assert_eq!((b.min_x, b.min_y, b.max_x, b.max_y), (4.0, 8.0, 10.0, 20.5));
        for wrong in [
            json!({}),
            json!({ "bbox": null }),
            json!({ "bbox": "1,2,3,4" }),
            json!({ "bbox": [1, 2, 3] }),
            json!({ "bbox": [1, 2, 3, "4"] }),
        ] {
            assert!(place_of(&wrong).is_none(), "{wrong}");
        }
    }

    /// What a press reads of a row is no column; `key` is one where a press runs nothing.
    #[test]
    fn what_a_press_reads_is_not_shown() {
        let p = panel();
        let all = columns();
        assert_eq!(p.columns_of("liste", &all), ["konu", "bulgu"]);
        assert_eq!(p.columns_of("yerler", &all), ["konu", "bulgu", "key"]);
        assert!(p.pressable("liste", &json!({ "bulgu": "x" })));
        assert!(!p.pressable("yerler", &json!({ "yer": "Zemin kat" })));
        assert!(p.pressable("yerler", &json!({ "yer": "x", "bbox": [0, 0, 1, 1] })));
        assert!(p.pressable("yerler", &json!({ "yer": "x", "uid": "0192f5a1" })));
    }

    /// The command gets the pressed row's key and the inputs as they stand: a required one left empty is not asked, a
    /// number typed wrong is none. A button's command is given the key too, and still asks for the name.
    #[test]
    fn a_rows_command_is_given_its_key_and_the_form_as_it_stands() {
        let mut p = panel();
        p.put_rows("liste", columns(), rows(&["a", "b"]));
        p.texts.insert("adet".into(), "on iki".into());
        assert_eq!(
            p.params_as_they_are(),
            json!({ "ad": "", "adet": null, "liste": null, "agac": null, "kartlar": null })
        );
        p.choose_row("liste", 1);
        assert_eq!(p.params_as_they_are()["liste"], "b");
        assert_eq!(p.check_params().unwrap_err().0, "ad");
        p.texts.insert("ad".into(), "Deneme".into());
        p.texts.insert("adet".into(), "12".into());
        let given = p.check_params().expect("given");
        assert_eq!(given["liste"], "b");
        assert!(given.get("yerler").is_none(), "its rows run nothing");
    }

    /// The code chooses a row by its key, on its page; a key no row has chooses none; new rows keep the chosen one while
    /// they have it.
    #[test]
    fn the_code_chooses_a_row_by_its_key_and_new_rows_keep_it() {
        let mut p = panel();
        let many: Vec<String> = (0..450).map(|i| format!("k{i}")).collect();
        let keys: Vec<&str> = many.iter().map(String::as_str).collect();
        p.put_rows("liste", columns(), rows(&keys));
        let set = |p: &mut OpenPanel, value: Value| {
            super::super::panel_session::set(p, &json!({ "id": "liste", "value": value }), None)
                .map_err(|e| e.code)
        };
        assert_eq!(set(&mut p, json!("k250")), Ok(true));
        assert_eq!((p.marked("liste", 450), p.pages["liste"]), (Some(250), 1));
        p.cursor.insert("liste".into(), 251);
        assert_eq!(p.marked("liste", 450), Some(251), "the arrows went on");
        p.put_rows("liste", columns(), rows(&["k3", "k250"]));
        assert_eq!((p.marked("liste", 2), p.pages["liste"]), (Some(1), 0));
        p.put_rows("liste", columns(), rows(&["k3"]));
        assert_eq!(p.marked("liste", 1), None, "its row went");
        assert_eq!(set(&mut p, json!("yok")), Ok(false));
        assert_eq!(set(&mut p, json!("k3")), Ok(true));
        assert_eq!(set(&mut p, Value::Null), Ok(true), "let go");
        assert_eq!(p.params_as_they_are()["liste"], Value::Null);
        assert_eq!(set(&mut p, json!(["k3"])), Err("invalid_input"));
    }

    /// A row pressed: its place fills the drawing area, it is marked, and its command is asked for (no environment in a
    /// test: the panel says why it cannot run). The tree's leaf and the card likewise; drawn with the row marked.
    #[test]
    fn a_pressed_row_shows_its_place_and_asks_for_its_command() {
        let mut app = crate::files_testing::app_with_drawing();
        let area = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(800.0, 600.0));
        app.viewport
            .update(crate::viewport::Event::Resized(area), app.document.as_ref());
        let mut p = panel();
        for id in ["liste", "agac", "kartlar", "yerler"] {
            p.put_rows(id, columns(), rows(&["a", "b"]));
        }
        p.running = Some("liste".into());
        app.extensions.panels.push(p);
        let press = |app: &mut App, id: &str, row: usize| {
            let _ = app.ext_panel_event(PanelEvent::Row(id.into(), row));
        };
        // While a command runs the press waits for it, the place shown at once.
        press(&mut app, "liste", 1);
        let c = app.viewport.camera.center;
        assert!(
            (c.x - 7.0).abs() < 1e-9 && (c.y - 14.0).abs() < 1e-9,
            "{c:?}"
        );
        let p = &app.extensions.panels[0];
        assert_eq!(
            p.chosen["liste"],
            Chosen {
                row: 1,
                key: json!("b")
            }
        );
        assert_eq!(p.rerun.as_deref(), Some("liste"), "its command waits");
        // A row whose press runs nothing only shows its place.
        app.extensions.panels[0].rerun = None;
        press(&mut app, "yerler", 0);
        assert_eq!(app.extensions.panels[0].rerun, None);
        press(&mut app, "agac", 1);
        press(&mut app, "kartlar", 0);
        press(&mut app, "kartlar", 99);
        assert_eq!(
            app.extensions.panels[0].chosen["kartlar"].row, 0,
            "no such row"
        );
        let mut window = Snapshot::software(iced::Size::new(420.0, 1200.0)).expect("a renderer");
        let _ = window.render(app.extension_panel_view(), &app.theme());
        // Nothing running: asked for, and why not said in the panel; the name left empty is not asked.
        app.extensions.panels[0].running = None;
        press(&mut app, "liste", 0);
        let said = app.extensions.panels[0].said.clone().map(|(_, s)| s);
        assert!(app.extensions.panels[0].invalid.is_none());
        assert!(said.is_some_and(|s| !s.contains("“Ad”")));
    }

    /// `ctx.panel.show`: the component's tab brought up and its folded section opened; a component the panel has not is
    /// the code's mistake.
    #[test]
    fn the_code_brings_a_components_page_up() {
        let value = json!({ "format": ui_panel::FORMAT, "schemaVersion": ui_panel::VERSION, "title": "Sekmeler",
            "body": [
                { "type": "textField", "id": "ad", "label": "Ad", "tab": "Denetim" },
                { "type": "section", "id": "liste-basligi", "label": "Liste", "collapsed": true, "tab": "Sonuçlar" },
                { "type": "table", "id": "liste", "tab": "Sonuçlar" }
            ] });
        let mut p = OpenPanel::new("x", "y", ui_panel::read(&value).expect("a panel"));
        assert_eq!(p.active_tab(&p.tabs()), Some("Denetim"));
        super::super::panel_session::show(&mut p, &json!({ "id": "liste" })).expect("shown");
        assert_eq!(p.active_tab(&p.tabs()), Some("Sonuçlar"));
        assert!(p.closed.is_empty(), "its section opened");
        let wrong = super::super::panel_session::show(&mut p, &json!({ "id": "yok" }));
        assert_eq!(wrong.unwrap_err().code, "unknown_component");
    }
}
