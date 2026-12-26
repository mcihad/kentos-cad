//! Standart komut adları (docs/adr/9504): the English command names and .pgp short names a CAD user types (L, LA,
//! RECTANG, DLI …), as data in `catalog/v1/aliases-classic.json`: a name, the command it stands for, and the KentOS
//! command (with a tool's method option, DLI is Ölçülendirme as Doğrusal) it starts.
//!
//! They come first: a standard name means what it means to every CAD user even where KentOS had another use for it
//! (T is Paragraf yazısı, S is Esnet). Only the user's own names (keymap.rs) come before them. A KentOS name they
//! take is no longer listed for its command (`kept_aliases`).
//!
//! A standard name KentOS has no command for (3D solids, the old database link) is answered: the line says what to do
//! instead and starts nothing (`Answer`, docs/adr/9508).

use std::sync::OnceLock;

use iced::Task;
use kentos_ui::widget::command_line::Command as LineCommand;
use serde::Deserialize;

use crate::app::{App, Message, fold};
use crate::catalog::{Command, Entry, Item, catalog};
use crate::input::release_keyboard;

/// The profile's file, embedded.
const CLASSIC: &str = include_str!("../../../../catalog/v1/aliases-classic.json");

/// One typed name of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Name {
    /// What is typed (`RECTANG`).
    pub name: &'static str,
    /// The classic command it stands for (`RECTANG`; `LA` stands for `LAYER`).
    pub classic: &'static str,
    /// The KentOS command it starts.
    pub command: &'static str,
    /// The tool's method it starts, as the ribbon's menu gives it (`I`).
    pub option: Option<&'static str>,
}

/// A standard name no KentOS command stands for, and what the line says to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer {
    pub name: &'static str,
    pub classic: &'static str,
    /// What the user can do instead.
    pub why: &'static str,
}

/// The standard names as loaded.
#[derive(Debug)]
pub struct Profile {
    /// In the file's order.
    pub names: Vec<Name>,
    /// Those with no command.
    pub answers: Vec<Answer>,
}

impl Profile {
    /// The name `text` is, folded as command names are.
    pub fn find(&self, text: &str) -> Option<&Name> {
        let folded = fold(text);
        self.names.iter().find(|n| fold(n.name) == folded)
    }

    /// What the line says to `text`, a standard name with no command.
    pub fn answer(&self, text: &str) -> Option<&Answer> {
        let folded = fold(text);
        self.answers.iter().find(|n| fold(n.name) == folded)
    }
}

/// The classic CAD names' profile.
pub fn classic() -> &'static Profile {
    static PROFILE: OnceLock<Profile> = OnceLock::new();
    PROFILE.get_or_init(|| load(CLASSIC).expect("catalog/v1/aliases-classic.json reads"))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProfile {
    format: String,
    #[allow(dead_code)]
    id: String,
    /// The file's own heading; not shown.
    #[serde(rename = "title")]
    _title: String,
    #[allow(dead_code)]
    source: String,
    names: Vec<RawName>,
    /// The names with no command, by what is said to them.
    answers: Vec<RawAnswers>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAnswers {
    why: String,
    /// The typed name and the command it stands for.
    names: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawName {
    name: String,
    classic: String,
    command: String,
    #[serde(default)]
    option: Option<String>,
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// Reads a profile.
fn load(text: &str) -> Result<Profile, String> {
    let raw: RawProfile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if raw.format != "kentos.aliasProfile/1" {
        return Err(format!("unknown format {}", raw.format));
    }
    Ok(Profile {
        names: raw
            .names
            .into_iter()
            .map(|n| Name {
                name: leak(n.name),
                classic: leak(n.classic),
                command: leak(n.command),
                option: n.option.map(leak),
            })
            .collect(),
        answers: raw
            .answers
            .into_iter()
            .flat_map(|group| {
                let why = leak(group.why);
                group.names.into_iter().map(move |(name, classic)| Answer {
                    name: leak(name),
                    classic: leak(classic),
                    why,
                })
            })
            .collect(),
    })
}

/// The command a typed name starts, if any: the standard name's, else the command whose alias, title or id it is, or
/// the tool whose method's alias it is.
pub fn kentos_meaning(text: &str) -> Option<&'static str> {
    classic()
        .find(text)
        .map(|n| n.command)
        .or_else(|| kentos_own(text))
}

/// The command KentOS's own names give a typed name, the standard ones left out: the user's names may take a
/// standard name, not one of KentOS's.
pub fn kentos_own(text: &str) -> Option<&'static str> {
    let folded = fold(text);
    let commands = catalog().commands();
    if let Some(c) = commands.iter().find(|c| {
        c.id == text || fold(c.title) == folded || c.aliases.iter().any(|a| fold(a) == folded)
    }) {
        return Some(c.id);
    }
    catalog().method_by_alias(text).map(|e| e.id)
}

/// The ribbon's entry of a tool's method: its tool and option.
pub fn method(id: &str, option: &str) -> Option<&'static Entry> {
    catalog()
        .tabs()
        .flat_map(|tab| tab.panels.iter())
        .flat_map(|panel| panel.items.iter())
        .filter_map(|item| match item {
            Item::Split { entries, .. } => Some(entries.iter()),
            _ => None,
        })
        .flatten()
        .find(|e| e.id == id && e.option == Some(option))
}

/// A command's own names that still start it: one a standard name takes for another command is left out.
pub fn kept_aliases(command: &Command) -> impl Iterator<Item = &'static str> + '_ {
    command.aliases.iter().copied().filter(|a| {
        classic()
            .find(a)
            .is_none_or(|n| n.command == command.id && n.option.is_none())
    })
}

/// A command's names in the command line's list: its own that it keeps, then the standard ones, methods left out.
fn line_names(command: &Command) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = kept_aliases(command).collect();
    for n in &classic().names {
        if n.command == command.id
            && n.option.is_none()
            && !names.iter().any(|a| fold(a) == fold(n.name))
        {
            names.push(n.name);
        }
    }
    names
}

/// A command's row in the command line's list, by its names (`line_names`); one with no typed name by its id.
pub fn line_command(command: &Command, row: LineCommand<'static>) -> LineCommand<'static> {
    match line_names(command).split_first() {
        Some((first, rest)) => {
            LineCommand { name: first, ..row }.aliases(Box::leak(rest.to_vec().into_boxed_slice()))
        }
        None => LineCommand {
            name: command.id,
            ..row
        }
        .aliases(&[]),
    }
}

/// The profile's methods as rows of their own in the command line's list: a
/// row of the tool would run its name, without the method (JOG is
/// Ölçülendirme as Kırıklı yarıçap).
pub fn method_lines() -> Vec<(&'static str, LineCommand<'static>)> {
    classic()
        .names
        .iter()
        .filter_map(|n| {
            let entry = method(n.command, n.option?)?;
            let command = catalog().get(n.command)?;
            let title = leak(format!("{} › {}", command.title, entry.label));
            let description = leak(format!("Komut adı: {}", n.classic));
            Some((
                command.id,
                LineCommand::new(n.name, title)
                    .description(description)
                    .icon(command.icon),
            ))
        })
        .collect()
}

/// A row of the shortcuts window being gathered: its command and method, what it is, its names.
type Gathered = (
    (&'static str, Option<&'static str>),
    String,
    Vec<&'static str>,
);

/// The shortcuts window's rows (shortcuts.rs): what each command is and its standard names, in the file's order.
pub fn shortcut_rows() -> Vec<(String, String)> {
    let profile = classic();
    let mut rows: Vec<Gathered> = Vec::new();
    for n in &profile.names {
        let key = (n.command, n.option);
        if let Some((_, _, names)) = rows.iter_mut().find(|(k, _, _)| *k == key) {
            names.push(n.name);
            continue;
        }
        let title = catalog().get(n.command).map_or(n.command, |c| c.title);
        let what = match n.option.and_then(|option| method(n.command, option)) {
            Some(entry) => format!("{title} › {}", entry.label),
            None => title.to_owned(),
        };
        rows.push((key, what, vec![n.name]));
    }
    rows.into_iter()
        .map(|(_, what, names)| (what, names.join(", ")))
        .collect()
}

impl App {
    /// Starts what a name typed in the command line names: the user's own names first (keymap.rs, docs/adr/9308),
    /// then the standard ones, one with no command answered in words; a name that is one of the user's models is left
    /// to them. None otherwise, and the line goes on to KentOS's names.
    pub(crate) fn run_profile_name(&mut self, text: &str) -> Option<Task<Message>> {
        if let Some(id) = crate::keymap::active().command_named(text) {
            return self.run_named(text, id, None);
        }
        if let Some(name) = classic().find(text) {
            return self.run_named(text, name.command, name.option);
        }
        let answer = classic().answer(text)?;
        self.remember(text);
        self.output(if answer.name == answer.classic {
            format!("{}: {}", answer.name, answer.why)
        } else {
            format!("{} ({}): {}", answer.name, answer.classic, answer.why)
        });
        Some(Task::none())
    }

    /// Runs what a profile's name starts: its command, or the tool's method. None for a name that is one of the
    /// user's models (the line runs the model); a command this program does not offer is said.
    fn run_named(
        &mut self,
        text: &str,
        command: &'static str,
        option: Option<&'static str>,
    ) -> Option<Task<Message>> {
        self.remember(text);
        let task = match option.and_then(|option| method(command, option)) {
            Some(entry) => {
                let option = entry.option.unwrap_or_default();
                self.run_method(entry.id, option, entry.label)
            }
            None => self.run(command),
        };
        // As a tool typed by its KentOS name: the drawing takes the keyboard.
        if command.starts_with("tool.") && self.session.is_running() {
            self.line_focused = false;
            return Some(Task::batch([task, release_keyboard()]));
        }
        Some(task)
    }
}

#[cfg(test)]
#[path = "alias_profile_tests.rs"]
mod tests;
