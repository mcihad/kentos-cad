//! Katmanları gez and Katmanı pencerede yalıt (docs/adr/9507 §13).
//!
//! - Katmanları gez (`layer.walk`): a list of the drawing's layers; the drawing area shows only those chosen in it (a
//!   click one, Ctrl a click more or less, Shift a run, Tümü every one). While the window is open the drawing itself is
//!   untouched: the view has a theme of its own (docs/adr/0523 §1). Closing puts the view back; with Çıkışta geri yükle
//!   off the layers not chosen are hidden through `cad.layers.set`'s `isolate`, one undo step.
//! - Katmanı pencerede yalıt (`layer.viewportIsolate`): with the model edited through a sheet's viewport, the selected
//!   objects' layers are frozen in the sheet's other viewports.

use std::collections::BTreeSet;

use iced::widget::{Column, container};
use iced::{Element, Fill, Task};
use kentos_commands::{
    CommandResult, LayerNode, LayerNodeType, LayerSetOperation, LayerState, LayerStateNode,
    LayersSet,
};
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, layers_set};
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::widget::Switch;
use kentos_ui::widget::table::{self, Table};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    command_row!("layer.walk", |app, _id| app.open_layer_walk()),
    command_row!("layer.viewportIsolate", |app, _id| app
        .isolate_in_viewport()),
];

/// The id of the view's theme while the window is open: no state of the project has it.
pub(crate) const THEME: &str = "kentos.layer-walk";
/// The window's title, which a trace names it by.
pub const TITLE: &str = "Katmanları gez";
const ALL: &str = "Tümü";
const CLOSE: &str = "Kapat";
const RESTORE: &str = "Çıkışta geri yükle";

/// The open window.
#[derive(Debug, Clone)]
pub struct Walk {
    /// The layers shown, by their ids.
    chosen: BTreeSet<String>,
    /// Where a Shift click's run starts.
    from: Option<usize>,
    /// Whether closing puts the view back as it was.
    restore: bool,
    /// The theme the view had.
    before: Option<LayerState>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Pick(usize),
    All,
    Restore(bool),
    Close,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct LayerWalkWindow;
pub static WINDOW: LayerWalkWindow = LayerWalkWindow;

impl DialogWindow for LayerWalkWindow {
    fn id(&self) -> &'static str {
        "layer_walk"
    }

    fn title(&self, _app: &App) -> String {
        TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.layer_walk_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        if let Some(event) = event.take::<Event>() {
            app.layer_walk_event(event);
        }
        Task::none()
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.layer_walk_control(control)
    }

    fn closed(&self, app: &mut App) {
        app.end_layer_walk();
    }
}

/// The layers in the tree's order as (id, name), and the groups' ids.
fn layers_of(nodes: &[LayerNode]) -> (Vec<(String, String)>, Vec<String>) {
    fn go(nodes: &[LayerNode], layers: &mut Vec<(String, String)>, groups: &mut Vec<String>) {
        for n in nodes {
            match n.kind {
                LayerNodeType::Layer => layers.push((n.id.clone(), n.name.clone())),
                LayerNodeType::Group => groups.push(n.id.clone()),
            }
            go(&n.children, layers, groups);
        }
    }
    let (mut layers, mut groups) = (Vec::new(), Vec::new());
    go(nodes, &mut layers, &mut groups);
    (layers, groups)
}

/// The theme that shows only `chosen`: a hidden or frozen layer among them shows too.
fn theme(nodes: &[LayerNode], chosen: &BTreeSet<String>) -> LayerState {
    let (layers, groups) = layers_of(nodes);
    let node = |id: String, visible: bool| LayerStateNode {
        node: id,
        visible,
        locked: None,
        style: None,
        frozen: visible.then_some(false),
        plot: None,
        path: None,
    };
    LayerState {
        id: THEME.to_owned(),
        name: TITLE.to_owned(),
        nodes: groups
            .into_iter()
            .map(|id| node(id, true))
            .chain(layers.into_iter().map(|(id, _)| {
                let on = chosen.contains(&id);
                node(id, on)
            }))
            .collect(),
    }
}

/// What a click on row `at` chooses: that one; with Ctrl it joins or leaves; with Shift the run from `from`.
fn pick(
    ids: &[String],
    chosen: &BTreeSet<String>,
    from: Option<usize>,
    at: usize,
    ctrl: bool,
    shift: bool,
) -> BTreeSet<String> {
    let Some(id) = ids.get(at) else {
        return chosen.clone();
    };
    if shift && let Some(from) = from {
        let (a, b) = (from.min(at), from.max(at));
        let run = ids.iter().take(b + 1).skip(a).cloned();
        return if ctrl {
            chosen.iter().cloned().chain(run).collect()
        } else {
            run.collect()
        };
    }
    if ctrl {
        let mut next = chosen.clone();
        if !next.remove(id) {
            next.insert(id.clone());
        }
        return next;
    }
    BTreeSet::from([id.clone()])
}

impl App {
    /// Katmanları gez (`layer.walk`): the window, the layers seen now chosen.
    pub(crate) fn open_layer_walk(&mut self) {
        let Some(doc) = &self.document else {
            self.output("Açık çizim yok.");
            return;
        };
        let layers = doc.model.layers();
        let chosen = layers_of(layers.nodes())
            .0
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| layers.is_visible(id) && !layers.is_frozen(id))
            .collect();
        self.cad.layer_walk = Some(Walk {
            chosen,
            from: None,
            restore: true,
            before: self.viewport.theme.clone(),
        });
        self.show_walked();
        self.show(&WINDOW);
    }

    /// The view shows what the window has chosen.
    fn show_walked(&mut self) {
        let (Some(walk), Some(doc)) = (&self.cad.layer_walk, &self.document) else {
            return;
        };
        self.viewport.theme = Some(theme(doc.model.layers().nodes(), &walk.chosen));
        self.follow_split();
    }

    fn layer_walk_event(&mut self, event: Event) {
        let Some(doc) = &self.document else { return };
        let ids: Vec<String> = layers_of(doc.model.layers().nodes())
            .0
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let (ctrl, shift) = (self.modifiers.command(), self.modifiers.shift());
        let Some(walk) = &mut self.cad.layer_walk else {
            return;
        };
        match event {
            Event::Pick(at) => {
                walk.chosen = pick(&ids, &walk.chosen, walk.from, at, ctrl, shift);
                if !shift {
                    walk.from = Some(at);
                }
            }
            Event::All => walk.chosen = ids.into_iter().collect(),
            Event::Restore(on) => {
                walk.restore = on;
                return;
            }
            Event::Close => {
                self.dialog = None;
                self.end_layer_walk();
                return;
            }
        }
        self.show_walked();
    }

    /// The window closed: the view as it was, or the layers not chosen hidden in the drawing.
    fn end_layer_walk(&mut self) {
        let Some(walk) = self.cad.layer_walk.take() else {
            return;
        };
        self.viewport.theme = walk.before;
        if !walk.restore && !walk.chosen.is_empty() {
            let shown = walk.chosen.len();
            let mut input = LayersSet::new(LayerSetOperation::Isolate, None);
            input.layers = Some(walk.chosen.into_iter().collect());
            if let Some(doc) = &mut self.document {
                let answer = layers_set::execute(&mut ExecutionContext::new(&mut doc.model), input);
                match answer {
                    CommandResult::Completed { output, .. } if output.changed => self.say(
                        Level::Success,
                        format!(
                            "{shown} katman açık kaldı, öbürleri gizlendi. Yalıtımı kaldır onları geri getirir."
                        ),
                    ),
                    CommandResult::Failed { error } => self.warn(error.message),
                    _ => {}
                }
            }
        }
        self.follow_split();
    }

    fn layer_walk_view(&self) -> Element<'_, Message> {
        let (Some(walk), Some(doc)) = (&self.cad.layer_walk, &self.document) else {
            return iced::widget::text("").into();
        };
        let (layers, _) = layers_of(doc.model.layers().nodes());
        let total = layers.len();
        let rows: Vec<table::Row<'_, Message>> = layers
            .into_iter()
            .enumerate()
            .map(|(i, (id, name))| {
                let count = doc.model.count(&id);
                table::Row::new([
                    table::text(name).into(),
                    table::number(count.to_string()).into(),
                ])
                .selected(walk.chosen.contains(&id))
                .on_press(msg(Event::Pick(i)))
            })
            .collect();
        let list = container(
            Table::new([
                table::Column::new("Katman").width(Fill),
                table::Column::new("Nesne").width(72.0).align_right(),
            ])
            .extend(rows)
            .height(320.0),
        )
        .style(style::container::field_box)
        .width(Fill);
        Frame::new(TITLE)
            .push(
                Column::new()
                    .spacing(12)
                    .push(label::caption(
                        "Seçilen katmanlar çizim alanında görünür. Ctrl ile katmanı ekleyin ya da çıkarın, Shift ile aralık seçin.",
                    ))
                    .push(list)
                    .push(words::summary(vec![words::text_line(
                        Kind::Info,
                        format!("{total} katmanın {} tanesi gösteriliyor.", walk.chosen.len()),
                    )]))
                    .push(
                        Switch::new(walk.restore, |on| msg(Event::Restore(on))).label(RESTORE),
                    ),
            )
            .action(words::secondary(ALL, Some(msg(Event::All))))
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(420.0)
            .modal(msg(Event::Close))
    }

    /// The window's buttons by their words (a trace's `dialog` step).
    fn layer_walk_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        if self.cad.layer_walk.is_none() {
            return Err(format!("{TITLE} penceresi açık değil"));
        }
        Ok(match control {
            Control::Press(ALL) => Some(msg(Event::All)),
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }

    /// Katmanı pencerede yalıt (`layer.viewportIsolate`).
    pub(crate) fn isolate_in_viewport(&mut self) -> Task<Message> {
        let Some(others) = self.sheets.other_viewports() else {
            self.warn(
                "Katmanı pencerede yalıt bir paftanın görünüm penceresinde çalışır: paftada pencereye çift tıklayın, nesneyi seçip komutu yeniden verin.",
            );
            return Task::none();
        };
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let mut layers: Vec<String> = Vec::new();
        for slot in self.selection.ids() {
            if let Some(e) = doc.model.get(*slot)
                && !layers.contains(&e.base().layer_id)
            {
                layers.push(e.base().layer_id.clone());
            }
        }
        if layers.is_empty() {
            self.warn("Önce katmanı yalıtılacak nesneleri seçin, sonra komutu yeniden verin.");
            return Task::none();
        }
        if others == 0 {
            self.output("Paftada başka görünüm penceresi yok; dondurulacak yer olmadı.");
            return Task::none();
        }
        let names: Vec<String> = layers
            .iter()
            .filter_map(|id| doc.model.layers().get(id).map(|n| format!("“{}”", n.name)))
            .collect();
        let task = self.sheet_message(kentos_sheet_ui::Message::FreezeElsewhere(layers));
        self.say(
            Level::Success,
            format!(
                "{} yalnız bu pencerede görünüyor: paftanın öbür {others} penceresinde donduruldu.",
                names.join(", ")
            ),
        );
        task
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_click_chooses_one_ctrl_adds_and_shift_takes_a_run() {
        let all = ids(&["a", "b", "c", "d"]);
        let set = |list: &[&str]| ids(list).into_iter().collect::<BTreeSet<_>>();
        let every = set(&["a", "b", "c", "d"]);
        assert_eq!(pick(&all, &every, None, 1, false, false), set(&["b"]));
        assert_eq!(
            pick(&all, &set(&["b"]), Some(1), 3, true, false),
            set(&["b", "d"])
        );
        assert_eq!(
            pick(&all, &set(&["b", "d"]), Some(3), 3, true, false),
            set(&["b"])
        );
        assert_eq!(
            pick(&all, &set(&["b"]), Some(1), 3, false, true),
            set(&["b", "c", "d"])
        );
        assert_eq!(
            pick(&all, &set(&["a"]), Some(3), 2, true, true),
            set(&["a", "c", "d"])
        );
        // A row past the list changes nothing.
        assert_eq!(pick(&all, &set(&["a"]), None, 9, false, false), set(&["a"]));
    }
}
