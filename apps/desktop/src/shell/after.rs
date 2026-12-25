//! What follows every message (plan/bakim.md BK-33): the program's features look at what the message changed, one
//! after another. The order is the program's list (after_list.rs at the crate's root), a row a hook; the update
//! walks it and names none of them.
//!
//! A hook that must come after another says so on its row ([`Hook::after`]); the list's test holds every row to
//! what it says, so the order is kept by the list and not by a comment beside a call.

use iced::Task;
use kentos_interaction::{Toward, Viewpoint};

use crate::app::{App, Message};

/// What a hook is told of the program as it stood before the message.
pub(crate) struct Pass {
    /// Where the camera stood (navigation.rs).
    pub view: Viewpoint,
    /// The pointer locks' length and direction; none after the drawing area's own events, which move the pointer
    /// themselves (locks.rs).
    pub locks: Option<(Option<f64>, Option<Toward>)>,
    /// The message was the pointer moving over the drawing and nothing else.
    #[cfg(target_os = "macos")]
    pub pointer_only: bool,
}

impl Pass {
    pub(crate) fn before(app: &App, message: &Message) -> Self {
        Self {
            view: app.viewpoint(),
            locks: (!matches!(message, Message::Viewport(_)))
                .then_some((app.locks.length, app.locks.toward)),
            #[cfg(target_os = "macos")]
            pointer_only: matches!(message, Message::Viewport(crate::viewport::Event::Moved(_))),
        }
    }
}

/// One thing done after every message.
pub(crate) struct Hook {
    /// Its name in the list: what another row's `after` names and what the list's measurement prints.
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    /// The hooks that must have run before this one.
    pub after: &'static [&'static str],
    /// Its task is batched with everything gathered before it as one task, not beside the others. Kept from the
    /// update as it was written (two of its hooks were batched so), so that moving the hooks into a list changes
    /// nothing in the order their messages come back.
    pub apart: bool,
    pub run: fn(&mut App, &Pass) -> Task<Message>,
}

impl Hook {
    pub(crate) const fn new(name: &'static str, run: fn(&mut App, &Pass) -> Task<Message>) -> Self {
        Self {
            name,
            after: &[],
            apart: false,
            run,
        }
    }

    /// The hooks this one must come after.
    pub(crate) const fn after(mut self, names: &'static [&'static str]) -> Self {
        self.after = names;
        self
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) const fn apart(mut self) -> Self {
        self.apart = true;
        self
    }
}

/// What a hook's work comes to: nothing more, or a task.
pub(crate) trait Followed {
    fn into_task(self) -> Task<Message>;
}

impl Followed for () {
    fn into_task(self) -> Task<Message> {
        Task::none()
    }
}

impl Followed for Task<Message> {
    fn into_task(self) -> Task<Message> {
        self
    }
}

/// A row of the list: `hook!(name)` runs `App::name`; `hook!(name, |app, pass| …)` runs what it says.
macro_rules! hook {
    ($name:ident) => {
        $crate::after::hook!($name, |app, _pass| app.$name())
    };
    ($name:ident, |$app:ident, $pass:pat_param| $body:expr) => {
        $crate::after::Hook::new(
            stringify!($name),
            |$app: &mut $crate::app::App, $pass: &$crate::after::Pass| {
                $crate::after::Followed::into_task($body)
            },
        )
    };
}
pub(crate) use hook;

impl App {
    /// Runs the list after a message, whose own task is `first`; the tasks the hooks start run beside it.
    pub(crate) fn after(&mut self, first: Task<Message>, pass: &Pass) -> Task<Message> {
        let hooks = crate::after_list::AFTER;
        let mut task = first;
        let mut from = 0;
        while from < hooks.len() {
            // Up to the next hook whose task is batched apart.
            let to = hooks[from + 1..]
                .iter()
                .position(|hook| hook.apart)
                .map_or(hooks.len(), |next| from + 1 + next);
            task = Task::batch(
                std::iter::once(task)
                    .chain(hooks[from..to].iter().map(|hook| (hook.run)(self, pass))),
            );
            from = to;
        }
        task
    }
}
