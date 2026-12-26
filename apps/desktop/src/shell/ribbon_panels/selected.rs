//! What Katmanlar and Özellikler show and change while objects are selected (docs/adr/9504): the selected objects' own
//! layer, colour, line type and weight, a choice going to them through the properties panel's own events (so
//! `cad.entities.set`, one undo step); with nothing selected, or while a command runs, the values new objects take.

use std::rc::Rc;

use kentos_commands::LineType;
use kentos_domain::Slot;

use crate::app::App;

/// What a field says of objects that do not share a value.
pub(super) const VARIES: &str = kentos_ui::widget::property_grid::VARIES;

/// The value the selected objects share; the outer none: they differ.
type Shared<T> = Option<T>;

/// The selected objects' look; a field is none where they differ.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Look {
    pub layer: Shared<String>,
    pub color: Shared<Option<String>>,
    pub line_type: Shared<Option<LineType>>,
    /// The project line type with a pattern they draw with (docs/adr/0313 §7).
    pub pattern: Shared<Option<String>>,
    pub weight: Shared<Option<f64>>,
    pub scale: Shared<Option<f64>>,
    pub transparency: Shared<Option<f64>>,
}

/// The drawing, its generation and the selection's the look was read at.
type Key = (u64, u64, u64);
pub(crate) type Cache = std::cell::RefCell<Option<(Key, Option<Rc<Look>>)>>;

fn keep<T: PartialEq>(shared: &mut Shared<T>, value: &T) {
    if shared.as_ref().is_some_and(|v| v != value) {
        *shared = None;
    }
}

impl App {
    /// The objects a choice of Katmanlar or Özellikler goes to; none: to the new ones.
    pub(crate) fn chosen_objects(&self) -> Option<Vec<Slot>> {
        (!self.selection.is_empty() && !self.session.is_running())
            .then(|| self.selection.ids().to_vec())
    }

    /// The selected objects' look, kept until the selection or the drawing changes (every frame asks it).
    pub(super) fn selected_look(&self) -> Option<Rc<Look>> {
        if self.selection.is_empty() || self.session.is_running() {
            return None;
        }
        let doc = self.document.as_ref()?;
        let key = (
            doc.session,
            self.selection.version(),
            doc.model.generation(),
        );
        if let Some((at, look)) = self.selected_look_cache.borrow().as_ref()
            && *at == key
        {
            return look.clone();
        }
        let mut look: Option<Look> = None;
        for e in self
            .selection
            .ids()
            .iter()
            .filter_map(|s| doc.model.get(*s))
        {
            let b = e.base();
            let Some(l) = &mut look else {
                look = Some(Look {
                    layer: Some(b.layer_id.to_string()),
                    color: Some(b.color.clone()),
                    line_type: Some(b.look.line_type),
                    pattern: Some(b.look.line_pattern.clone()),
                    weight: Some(b.line_weight),
                    scale: Some(b.look.line_type_scale),
                    transparency: Some(b.look.transparency),
                });
                continue;
            };
            if l.layer.as_deref().is_some_and(|id| id != &*b.layer_id) {
                l.layer = None;
            }
            keep(&mut l.color, &b.color);
            keep(&mut l.line_type, &b.look.line_type);
            keep(&mut l.pattern, &b.look.line_pattern);
            keep(&mut l.weight, &b.line_weight);
            keep(&mut l.scale, &b.look.line_type_scale);
            keep(&mut l.transparency, &b.look.transparency);
        }
        let look = look.map(Rc::new);
        *self.selected_look_cache.borrow_mut() = Some((key, look.clone()));
        look
    }
}
