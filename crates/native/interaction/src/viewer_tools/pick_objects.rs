//! Sahneden seç: objects picked on the drawing for a window's field (the
//! processing window's input objects, docs/adr/0088), as the KentOS UI
//! inspector picks a referenced object on the drawing. While it runs, objects
//! are picked by the rules of every step that asks for them
//! ([`crate::picking`]: clicks, boxes, lassos, typed letters, Shift takes out),
//! only objects of the field's kinds (a click on a point where only areas
//! are wanted takes the nearest area's edge instead, and away from any
//! edge the area it falls in). Enter, Space or a
//! quick right click keep what is selected; Esc leaves it. Either way the
//! host hears [`ViewChange::PickedObjects`]. The tool is not in the catalog
//! and is not repeated ([`crate::Session::run`]).
//!
//! A field's objects are read, not selected for an edit: they come from every
//! shown layer, Otomatik seçim on or off, as the edge-picking steps take
//! theirs (docs/adr/0622 §5); the selection filter still holds (docs/adr/0278
//! §2). The field's own scopes (Görünen, Tümü, Katman) take every layer too;
//! with Otomatik seçim off a wall on Duvarlar was not taken while Taslak
//! was active, and nothing said why (the owner, 19 November 2026). A click
//! that takes nothing though an object lies under it says why.
//!
//! [`PickObjects::one`] picks a single object (the expression builder's
//! preview object): a click on one takes it and ends the pick; there is no
//! box. [`PickObjects::selection`] picks
//! the selection a window works on (Çizimden seç, docs/adr/8006): a
//! selecting step, Otomatik seçim narrows it to the active layer.

use kentos_domain::Slot;

use crate::Vec2;
use crate::data_search::kind_name;
use crate::format::Format;
use crate::log::Level;
use crate::picking::{Picked, Picker, Said, Set};
use crate::prompt::Prompt;
use crate::select::SelectBox;
use crate::selectable;
use crate::tool::{Context, Cursor, Flow, Pointer, Preview, Tool, ViewChange};

/// The tool's id, as the traces would read it.
pub const ID: &str = "pickObjects";

/// Picks objects for a window's field.
#[derive(Clone, Debug)]
pub struct PickObjects {
    /// The field the objects are for (“Alanlar”), the prompt's name.
    field: String,
    /// The kinds the field takes (`polygon`, `polyline` …); none: any.
    kinds: Option<Vec<String>>,
    /// The picking gesture in progress, and what the picks did to the set.
    picker: Picker,
    set: Set,
    /// How many are selected, for the prompt.
    count: usize,
    /// One object only: a click takes it and ends the pick.
    one: bool,
    /// The selection a window works on, not a field's objects: Otomatik seçim narrows it as every selecting step.
    selects: bool,
    done: bool,
}

impl PickObjects {
    /// A field's objects of these kinds (none: any), read from every shown layer.
    pub fn new(field: impl Into<String>, kinds: Option<Vec<String>>) -> Self {
        Self {
            field: field.into(),
            kinds: kinds.filter(|k| !k.is_empty()),
            picker: Picker::default(),
            set: Set::default(),
            count: 0,
            one: false,
            selects: false,
            done: false,
        }
    }

    /// The selection a window works on (Çizimden seç, docs/adr/8006): any kind, and with Otomatik seçim off the
    /// active layer's alone (docs/adr/0622 §5).
    pub fn selection(field: impl Into<String>) -> Self {
        Self {
            selects: true,
            ..Self::new(field, None)
        }
    }

    /// A single object: the first click on one of the field's kinds takes it.
    pub fn one(field: impl Into<String>, kinds: Option<Vec<String>>) -> Self {
        Self {
            one: true,
            ..Self::new(field, kinds)
        }
    }

    /// Whether the field takes this object.
    fn takes(&self, slot: Slot, cx: &Context<'_>) -> bool {
        let Some(e) = cx.doc.get(slot) else {
            return false;
        };
        // The selection filter's kinds, as every step that picks objects (docs/adr/0278 §2); Otomatik seçim's layer
        // only for the selection a window works on (docs/adr/0622 §5).
        let allowed = if self.selects {
            selectable::entity_selectable(cx, e)
        } else {
            selectable::entity_allowed(cx.draft.select_kinds, e)
        };
        allowed
            && self
                .kinds
                .as_ref()
                .is_none_or(|kinds| kinds.iter().any(|k| k == e.kind()))
    }

    /// A click that took nothing though an object lies under it (or holds it) says why: the
    /// selection filter, Otomatik seçim's layer or a kind the field does not take (docs/adr/0278 §4,
    /// 0622 §5).
    fn say_left(&self, at: Vec2, cx: &mut Context<'_>) {
        let tol = cx.pick_tolerance();
        let Some(e) = cx
            .spatial
            .pick(at, tol)
            .or_else(|| cx.spatial.enclosing(at))
            .and_then(|s| cx.doc.get(s))
        else {
            return;
        };
        let kind = kind_name(e);
        let words = if !selectable::entity_allowed(cx.draft.select_kinds, e) {
            format!("Seçim süzgeci tıklanan nesneyi ({kind}) dışarıda bıraktı.")
        } else if self.selects && !selectable::on_selected_layer(cx.doc, e) {
            cx.view_changes.push(ViewChange::LayerLeftOut);
            selectable::other_layer_words(cx.doc)
        } else {
            format!("{}: tıklanan nesne ({kind}) bu alana alınmaz.", self.field)
        };
        cx.say(Level::Info, words);
    }

    /// The object of the field's kinds under the pointer: the most specific
    /// one, else the nearest edge of one it takes, else the smallest closed
    /// shape the click falls in when the field takes its kind (a spot height
    /// inside a parcel gives the parcel; the web's `pickedAt`, docs/adr/0088).
    fn hit(&self, at: Vec2, cx: &Context<'_>) -> Option<Slot> {
        let tol = cx.pick_tolerance();
        match cx.spatial.pick(at, tol) {
            Some(hit) if self.takes(hit, cx) => Some(hit),
            _ => cx
                .spatial
                .pick_edge(at, tol, |s| self.takes(s, cx))
                .or_else(|| cx.spatial.enclosing(at).filter(|s| self.takes(*s, cx))),
        }
    }

    /// What a gesture or a typed point ended.
    fn picked(&mut self, picked: Picked, shift: bool, cx: &mut Context<'_>) {
        match picked {
            Picked::Nothing => {}
            Picked::Click(at) => match self.hit(at, cx) {
                // One object: a click on it takes it.
                Some(hit) if self.one => {
                    cx.selection.set([hit]);
                    self.count = 1;
                    self.finish(true, cx);
                    return;
                }
                Some(hit) => self.set.take(vec![hit], shift, cx),
                None => {
                    self.say_left(at, cx);
                    if !self.one {
                        self.picker.open(at, cx);
                    }
                }
            },
            // One object is not taken by a region.
            Picked::Region(_) | Picked::Group(_) | Picked::Empty if self.one => {}
            Picked::Empty => self.set.take(Vec::new(), shift, cx),
            Picked::Group(mut found) => {
                found.retain(|s| self.takes(*s, cx));
                self.set.take(found, shift, cx);
            }
            Picked::Region(region) => {
                let mut found = if self.selects {
                    selectable::query(cx, region)
                } else {
                    selectable::query_read(cx, region)
                };
                found.retain(|s| self.takes(*s, cx));
                self.set.take(found, shift, cx);
            }
        }
        self.count = cx.selection.len();
    }

    fn finish(&mut self, keep: bool, cx: &mut Context<'_>) {
        if !self.done {
            cx.selection.set_hover(None);
            cx.view_changes.push(ViewChange::PickedObjects(keep));
            self.done = true;
        }
    }
}

impl Tool for PickObjects {
    /// An object is picked.
    fn cursor(&self) -> Cursor {
        self.picker.cursor()
    }

    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        "Sahneden seç"
    }

    /// “Alanlar: nesneleri tıklayın ya da pencereyle seçin (3 seçili) [Bitti
    /// (Enter) / Vazgeç (Esc)]”.
    fn prompt(&self) -> Prompt {
        if self.one {
            return Prompt::untitled(format!("{}: bir nesne tıklayın", self.field))
                .option("Vazgeç", "Esc");
        }
        if let Some(prompt) = self.picker.prompt(None) {
            return prompt;
        }
        if self.set.removing {
            return Prompt::untitled(format!(
                "{}: çıkarılacak nesneleri tıklayın ya da pencereyle seçin ({} seçili)",
                self.field, self.count
            ))
            .option("Ekle", "A")
            .option("Bitti", "Enter")
            .option("Vazgeç", "Esc");
        }
        Prompt::untitled(format!(
            "{}: nesneleri tıklayın ya da pencereyle seçin ({} seçili)",
            self.field, self.count
        ))
        .option("Bitti", "Enter")
        .option("Vazgeç", "Esc")
    }

    fn point_count(&self) -> usize {
        0
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.count = cx.selection.len();
        Flow::Stay
    }

    /// Objects are picked, not points: no object snaps.
    fn snaps(&self) -> bool {
        false
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.picker.moved(p, cx);
        if self.one {
            // There is no region to draw for one object.
            self.picker.cancel();
        }
        let hit = (!self.picker.busy()).then(|| self.hit(p.raw, cx)).flatten();
        cx.selection.set_hover(hit);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let picked = self.picker.down(p, cx);
        self.picked(picked, p.shift, cx);
    }

    fn pointer_cancel(&mut self, _cx: &mut Context<'_>) {
        self.picker.release();
    }

    fn pointer_up(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let picked = self.picker.up(p, cx);
        self.picked(picked, p.shift, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if self.one {
            return false;
        }
        match self.picker.typed(text, cx) {
            Said::Unknown => return false,
            Said::Taken => cx.selection.set_hover(None),
            Said::Ended(picked) => self.picked(picked, cx.shift, cx),
            Said::Word(word) => {
                let mut set = std::mem::take(&mut self.set);
                let query = if self.selects {
                    selectable::query
                } else {
                    selectable::query_read
                };
                set.word(word, cx, query, |s, cx| self.takes(s, cx));
                self.set = set;
            }
        }
        self.count = cx.selection.len();
        true
    }

    /// Enter, Space or a quick right click: what is selected goes to the field.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if let Some(picked) = self.picker.confirm(cx) {
            self.picked(picked, cx.shift, cx);
            return Flow::Stay;
        }
        self.finish(true, cx);
        Flow::Exit
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        let taken = self.picker.undo() || self.set.undo(cx);
        self.count = cx.selection.len();
        taken
    }

    /// Esc: a region being drawn is dropped; else the field stays as it was.
    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.picker.cancel() {
            return true;
        }
        self.finish(false, cx);
        false
    }

    fn finished(&self) -> bool {
        self.done
    }

    fn select_box(&self) -> Option<SelectBox> {
        self.picker.select_box()
    }

    fn preview(&self, _format: &Format) -> Preview {
        self.picker.preview()
    }
}
