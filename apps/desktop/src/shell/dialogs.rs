//! A window of the shell's own, as the shell knows it (plan/bakim.md BK-30): what it shows, what its messages do, how
//! a usage trace answers it and what it leaves behind when it closes.
//!
//! A window used to be written into the shell's central files by hand: a variant of `Dialog`, a variant of
//! `Message`, a field of `App` and its start value, an arm of the update, of the view, of the command runner and two
//! of the traces. A window that is a [`DialogWindow`] is its own file and one row of the program's list
//! (`crate::dialog_list`, at the crate's root): the shell names none of its types. Its state is in [`DialogStates`] (`App::dialogs`), its messages are [`DialogEvent`]s
//! (`Message::Dialog`), and on screen it is `Dialog::Own`. The modules' windows are reached the same way through
//! their module's parts (module_parts.rs).

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use iced::{Element, Task};

use crate::app::{App, Dialog, Message};
use crate::traces::Control;

/// The program's windows that are a [`DialogWindow`], each once (the crate's list).
pub fn all() -> &'static [&'static dyn DialogWindow] {
    crate::dialog_list::ALL
}

/// What the shell asks a window.
pub trait DialogWindow: Sync + 'static {
    /// The window's name in the code: what tells it from the others, and what an error says of it.
    fn id(&self) -> &'static str;
    /// The window's state as the program starts it ([`DialogStates`]); none for a window whose state is still a
    /// field of `App` (one moved here before its state was).
    fn state(&self) -> Option<Box<dyn Any>> {
        None
    }
    /// The interface command that opens the window; none for one only another window opens.
    fn command(&self) -> Option<&'static str> {
        None
    }
    /// The command ran: the window opens, or says why it cannot.
    fn open(&self, _app: &mut App) -> Task<Message> {
        Task::none()
    }
    /// The window's title, as a usage trace names it.
    fn title(&self, app: &App) -> String;
    /// The window on screen.
    fn view<'a>(&self, app: &'a App) -> Element<'a, Message>;
    /// A message of the window.
    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message>;
    /// The message a usage trace's `control` on the window sends.
    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String>;
    /// The window closed by the shell (leaving the drawing on screen, another window over it): what it keeps open
    /// goes. Its own Kapat is the window's event.
    fn closed(&self, _app: &mut App) {}
    /// Whether Esc in a text box of the window closes it as Esc beside it does (DESIGN.md §7.9).
    fn escape_closes(&self) -> bool {
        false
    }
    /// Tamam on the window's question (`Message::DialogConfirmed`), the question taken off the screen.
    fn confirmed(&self, _app: &mut App) {}
}

/// What a usage trace's `control` on a [`Plain`] window sends.
type ControlFn = fn(&App, Control<'_>) -> Result<Option<Message>, String>;

/// A window said by its parts, a row of them: its name and its view, and what it has beyond them (where its messages
/// go, its title, how a trace answers it, what it does when the shell closes it). For a window whose messages are
/// its feature's own (`Message::Blocks`…) and for a feature whose several windows share one state and one kind of
/// event, whose messages go through its first window.
pub struct Plain {
    id: &'static str,
    /// What a usage trace calls the window when it has no title of its own, and what it is refused in the name of.
    name: &'static str,
    view: for<'a> fn(&'a App) -> Element<'a, Message>,
    event: Option<fn(&mut App, DialogEvent) -> Task<Message>>,
    title: Option<fn(&App) -> String>,
    control: Option<ControlFn>,
    closed: Option<fn(&mut App)>,
    confirmed: Option<fn(&mut App)>,
    escape_closes: bool,
}

impl Plain {
    /// A window whose messages come here as `Message::Dialog`.
    pub const fn new(
        id: &'static str,
        name: &'static str,
        view: for<'a> fn(&'a App) -> Element<'a, Message>,
        event: fn(&mut App, DialogEvent) -> Task<Message>,
    ) -> Self {
        Self {
            event: Some(event),
            ..Self::shown(id, name, view)
        }
    }

    /// A window whose messages are its feature's own: the shell only shows it.
    pub const fn shown(
        id: &'static str,
        name: &'static str,
        view: for<'a> fn(&'a App) -> Element<'a, Message>,
    ) -> Self {
        Self {
            id,
            name,
            view,
            event: None,
            title: None,
            control: None,
            closed: None,
            confirmed: None,
            escape_closes: false,
        }
    }

    /// With a title of its own, as a usage trace names it.
    pub const fn titled(mut self, title: fn(&App) -> String) -> Self {
        self.title = Some(title);
        self
    }

    /// With what a usage trace's `control` on the window sends.
    pub const fn answered(mut self, control: ControlFn) -> Self {
        self.control = Some(control);
        self
    }

    /// With what goes when the shell closes the window.
    pub const fn closing(mut self, closed: fn(&mut App)) -> Self {
        self.closed = Some(closed);
        self
    }

    /// With what Tamam on the window's question does.
    pub const fn confirming(mut self, confirmed: fn(&mut App)) -> Self {
        self.confirmed = Some(confirmed);
        self
    }

    /// Esc in a text box of the window closes it.
    pub const fn escapes(mut self) -> Self {
        self.escape_closes = true;
        self
    }
}

impl DialogWindow for Plain {
    fn id(&self) -> &'static str {
        self.id
    }

    fn title(&self, app: &App) -> String {
        match self.title {
            Some(title) => title(app),
            None => self.name.to_owned(),
        }
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        (self.view)(app)
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match self.event {
            Some(to) => to(app, event),
            None => Task::none(),
        }
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        match self.control {
            Some(answer) => answer(app, control),
            None => Err(format!("{} penceresi izden yanıtlanamıyor", self.name)),
        }
    }

    fn closed(&self, app: &mut App) {
        if let Some(closed) = self.closed {
            closed(app);
        }
    }

    fn escape_closes(&self) -> bool {
        self.escape_closes
    }

    fn confirmed(&self, app: &mut App) {
        if let Some(confirmed) = self.confirmed {
            confirmed(app);
        }
    }
}

/// A window on screen (`Dialog::Own`): which window it is.
#[derive(Clone, Copy)]
pub struct Shown(pub &'static dyn DialogWindow);

impl PartialEq for Shown {
    fn eq(&self, other: &Self) -> bool {
        self.0.id() == other.0.id()
    }
}

impl Eq for Shown {}

impl fmt::Debug for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.id())
    }
}

/// A window's message (`Message::Dialog`): the window and its own event, shared as the shell's messages are cloned.
#[derive(Clone)]
pub struct DialogEvent {
    window: &'static dyn DialogWindow,
    event: Arc<dyn Any + Send + Sync>,
    debug: fn(&(dyn Any + Send + Sync), &mut fmt::Formatter<'_>) -> fmt::Result,
}

impl DialogEvent {
    /// `event` of `window`.
    pub fn new<E: Any + Send + Sync + fmt::Debug>(
        window: &'static dyn DialogWindow,
        event: E,
    ) -> Self {
        fn debug<E: Any + fmt::Debug>(
            e: &(dyn Any + Send + Sync),
            f: &mut fmt::Formatter<'_>,
        ) -> fmt::Result {
            match e.downcast_ref::<E>() {
                Some(e) => e.fmt(f),
                None => f.write_str("?"),
            }
        }
        Self {
            window,
            event: Arc::new(event),
            debug: debug::<E>,
        }
    }

    /// The event as its window's type, taken out (cloned when the message was cloned before).
    pub fn take<E: Any + Send + Sync + Clone>(self) -> Option<E> {
        let event = Arc::downcast::<E>(self.event).ok()?;
        Some(Arc::try_unwrap(event).unwrap_or_else(|shared| (*shared).clone()))
    }
}

impl fmt::Debug for DialogEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.window.id())?;
        (self.debug)(self.event.as_ref(), f)?;
        f.write_str(")")
    }
}

/// Every window's state in this program (`App::windows`), each as its window keeps it.
pub struct DialogStates(HashMap<TypeId, Box<dyn Any>>);

impl DialogStates {
    /// The windows' states as the program starts them.
    pub fn start() -> Self {
        Self(
            all()
                .iter()
                .filter_map(|w| w.state())
                .map(|state| ((*state).type_id(), state))
                .collect(),
        )
    }

    /// The state of type `T`; none when no window keeps one.
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.0.get(&TypeId::of::<T>())?.downcast_ref()
    }

    /// The state of type `T`, to change; none when no window keeps one.
    pub fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.0.get_mut(&TypeId::of::<T>())?.downcast_mut()
    }
}

/// The window an interface command opens; none when the command is no window's.
pub fn by_command(id: &str) -> Option<&'static dyn DialogWindow> {
    all().iter().copied().find(|w| w.command() == Some(id))
}

impl App {
    /// Puts a window on screen.
    pub fn show(&mut self, window: &'static dyn DialogWindow) {
        self.dialog = Some(Dialog::Own(Shown(window)));
    }

    /// Whether `window` is the one on screen.
    pub fn shows(&self, window: &'static dyn DialogWindow) -> bool {
        self.dialog == Some(Dialog::Own(Shown(window)))
    }

    /// A message of a window, to its window.
    pub(crate) fn dialog_event(&mut self, event: DialogEvent) -> Task<Message> {
        event.window.event(self, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each window has a name and a state of its own, and a command opens one window.
    #[test]
    fn the_windows_are_told_apart() {
        let mut ids = std::collections::BTreeSet::new();
        let mut states = std::collections::BTreeSet::new();
        let mut commands = std::collections::BTreeSet::new();
        for window in all() {
            assert!(ids.insert(window.id()), "{} twice", window.id());
            if let Some(state) = window.state() {
                assert!(
                    states.insert((*state).type_id()),
                    "{}: its state's type is another window's too",
                    window.id()
                );
            }
            if let Some(command) = window.command() {
                assert!(commands.insert(command), "{command} opens two windows");
                assert!(
                    crate::catalog::catalog().get(command).is_some(),
                    "{}: {command} is not a command of the catalog",
                    window.id()
                );
                assert_eq!(by_command(command).map(|w| w.id()), Some(window.id()));
            }
        }
        assert_eq!(DialogStates::start().0.len(), states.len());
    }
}
