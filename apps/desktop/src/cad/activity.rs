//! The contextual tab of what is going on (docs/adr/9509): while a hatch or an array is being made or edited, a
//! paragraph is being written or a block is open in its editor, the ribbon shows that work's own tab with its
//! settings, and gives the ribbon back when it ends. A tool's tab holds the running step's own options: the same keys
//! and lists the command line offers, so nothing is decided twice. Another tab clicked keeps the front until the work
//! ends (`App::activity_left`).

use kentos_geometry_core::text::paragraph::{ListKind, Toggle};
use kentos_interaction::PromptOption;
use kentos_ui::widget::Tip;
use kentos_ui::widget::ribbon::{Button, Group};

use crate::app::{App, Message};
use crate::icons::from_web;

/// A work with a tab of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Activity {
    Hatch,
    Array,
    Paragraph,
    Block,
}

impl Activity {
    pub(crate) fn tab(self) -> &'static str {
        match self {
            Activity::Hatch => "act.hatch",
            Activity::Array => "act.array",
            Activity::Paragraph => "act.paragraph",
            Activity::Block => "act.block",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Activity::Hatch => "Tarama oluştur",
            Activity::Array => "Dizi",
            Activity::Paragraph => "Metin düzenleyici",
            Activity::Block => "Blok düzenleyici",
        }
    }
}

/// A panel of a tool's tab: its name, its icon and the options it holds, each with its icon.
type Part = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const HATCH: [Part; 5] = [
    (
        "Sınırlar",
        "closeArea",
        &[
            ("B", "hatchReselect"),
            ("K", "layerMatch"),
            ("G", "extentCheck"),
            ("A", "hatchIslandAdd"),
        ],
    ),
    ("Desen", "hatchPatterns", &[("D", "hatchPatterns")]),
    (
        "Özellikler",
        "hatchEdit",
        &[
            ("N", "color"),
            ("P", "hatchSwatchSolid"),
            ("M", "viewTransparency"),
            ("Ç", "measureAngle"),
            ("Ö", "scale"),
            ("R", "hatchSwatchLines"),
            ("T", "mirror"),
            ("E", "plotScale"),
        ],
    ),
    ("Başlangıç", "ucsOrigin", &[("S", "ucsOrigin")]),
    (
        "Seçenekler",
        "settings",
        &[
            ("İ", "hatchAssoc"),
            ("L", "sheetScaleBar"),
            ("Z", "matchProperties"),
            ("O", "hatchesToBack"),
            ("Y", "text"),
        ],
    ),
];

/// The arrays' options have the same words with other keys by their kind; the ones not listed stand in Seçenekler.
const ARRAY: [Part; 0] = [];

impl App {
    /// What is going on that has a tab of its own.
    pub(crate) fn activity(&self) -> Option<Activity> {
        if self.cad.paragraph.is_some() {
            return Some(Activity::Paragraph);
        }
        if self.session.is_running() {
            match self.session.tool_id() {
                "hatch" => return Some(Activity::Hatch),
                "array" | "arrayPath" | "arrayEdit" => return Some(Activity::Array),
                _ => {}
            }
        }
        self.cad.block_editor.is_some().then_some(Activity::Block)
    }

    /// The going work's tab when it is the one in front.
    pub(crate) fn activity_shown(&self) -> Option<Activity> {
        self.activity().filter(|a| {
            self.activity_left != Some(*a)
                && self.settings.effective("drafting.contextualTabs")
                    != serde_json::Value::Bool(false)
                || self.activity_opened == Some(*a)
        })
    }

    /// A tab clicked: the work's own comes back to the front, another keeps it.
    pub(crate) fn choose_activity(&mut self, id: &str) -> bool {
        let going = self.activity();
        let chosen = going.is_some_and(|a| a.tab() == id);
        self.activity_opened = going.filter(|_| chosen);
        self.activity_left = going.filter(|_| !chosen);
        chosen
    }

    /// What the user chose is of the work that is going on; the next one opens its tab again.
    pub fn follow_activity(&mut self) {
        let going = self.activity();
        if self.activity_left.is_some() && self.activity_left != going {
            self.activity_left = None;
        }
        if self.activity_opened.is_some() && self.activity_opened != going {
            self.activity_opened = None;
        }
    }

    /// The panels of a work's tab.
    pub(crate) fn activity_groups(&self, activity: Activity) -> Vec<Group<'static, Message>> {
        match activity {
            Activity::Hatch => self.option_groups(&HATCH),
            Activity::Array => self.option_groups(&ARRAY),
            Activity::Paragraph => paragraph_groups(),
            Activity::Block => self.block_groups(),
        }
    }

    /// The running step's options in `parts`' panels, the rest in Seçenekler, Kapat last.
    fn option_groups(&self, parts: &[Part]) -> Vec<Group<'static, Message>> {
        let options = self.prompt().options;
        let mut left: Vec<&PromptOption> = options
            .iter()
            .filter(|o| !matches!(o.key, "Enter" | "Esc"))
            .collect();
        let mut groups = Vec::new();
        let mut rest = None;
        for (name, icon, keys) in parts {
            let mut buttons = Vec::new();
            for (key, icon) in *keys {
                if let Some(at) = left.iter().position(|o| o.key == *key) {
                    buttons.push(self.option_button(left.remove(at), icon, keys.len() == 1));
                }
            }
            if *name == "Seçenekler" {
                rest = Some(buttons);
            } else if !buttons.is_empty() {
                groups.push(group(name, icon, buttons));
            }
        }
        let mut others = rest.unwrap_or_default();
        others.extend(
            left.into_iter()
                .map(|o| self.option_button(o, "settings", false)),
        );
        if !others.is_empty() {
            groups.push(group("Seçenekler", "settings", others));
        }
        let finish = Button::large(from_web(Some("check")), "Bitir")
            .on_press(Message::Run("tool.confirm"))
            .tip(Tip::new("Bitir").body("Komutu yapılanlarla bitirir (Enter)."));
        let cancel = Button::large(from_web(Some("close")), "İptal")
            .on_press(Message::Run("tool.cancel"))
            .tip(Tip::new("İptal").body("Komuttan çıkar (Esc)."));
        groups.push(group("Kapat", "close", vec![finish, cancel]));
        groups
    }

    /// An option as a button: a toggle shows its state, a list opens it, any other says its value and asks for it.
    fn option_button(
        &self,
        option: &PromptOption,
        icon: &str,
        large: bool,
    ) -> Button<'static, Message> {
        let key = option.key;
        let toggle = match option.value.as_deref() {
            Some("açık") => Some(true),
            Some("kapalı") => Some(false),
            _ => None,
        };
        let words = match &option.value {
            Some(value) if toggle.is_none() && !large => format!("{}: {value}", option.label),
            _ => option.label.to_owned(),
        };
        let button = if large {
            Button::large(from_web(Some(icon)), words)
                .subline(option.value.clone().filter(|_| toggle.is_none()))
        } else {
            Button::small(from_web(Some(icon)), words)
        };
        let tip = match &option.value {
            Some(value) => format!("Şimdi: {value}. Komut satırında {key}."),
            None => format!("Komut satırında {key}."),
        };
        let button = button.tip(Tip::new(option.label).body(tip));
        match self.choice_menu(key) {
            Some(menu) => button.menu(move || menu.clone()),
            None => button
                .on_press(Message::PromptOption(key))
                .on(toggle == Some(true)),
        }
    }

    fn block_groups(&self) -> Vec<Group<'static, Message>> {
        use crate::block_editor::Event;
        let press = |e: Event| Message::Cad(crate::cad::Event::BlockEditor(e));
        let testing = self.cad.block_editor.as_ref().is_some_and(|e| e.testing());
        if testing {
            let back = Button::large(from_web(Some("blockEdit")), "Düzenleyiciye dön")
                .on_press(press(Event::BackToEditor))
                .tip(
                    Tip::new("Düzenleyiciye dön")
                        .body("Denemeyi kapatır; deneme değişiklikleri kaydedilmez."),
                );
            return vec![group("Deneme", "blockEdit", vec![back])];
        }
        let tool = |label: &'static str, icon: &str, body: &'static str, event: Event| {
            Button::large(from_web(Some(icon)), label)
                .on_press(press(event))
                .tip(Tip::new(label).body(body))
        };
        vec![
            group(
                "Aç ve kaydet",
                "blockEdit",
                vec![
                    tool(
                        "Bloğu kaydet",
                        "check",
                        "Bloğu kaydeder ve çizime döner; bütün yerleştirmeleri değişir.",
                        Event::Save,
                    ),
                    tool(
                        "Bloğu dene",
                        "blockInsert",
                        "Bloğu geçici bir çizime yerleştirir; deneme kaydedilmez.",
                        Event::Test,
                    ),
                    tool(
                        "Etkiyi gör",
                        "eye",
                        "Kaydedilince çizimdeki hangi yerleştirmelerin değişeceğini gösterir.",
                        Event::Review,
                    ),
                ],
            ),
            group(
                "Kapat",
                "close",
                vec![tool(
                    "Düzenleyiciyi kapat",
                    "close",
                    "Değişiklikleri kaydetmeden çizime döner.",
                    Event::Discard,
                )],
            ),
        ]
    }
}

fn group(
    name: &'static str,
    icon: &str,
    buttons: Vec<Button<'static, Message>>,
) -> Group<'static, Message> {
    buttons
        .into_iter()
        .fold(Group::new(name).icon(from_web(Some(icon))), Group::tool)
}

fn paragraph_groups() -> Vec<Group<'static, Message>> {
    use crate::paragraph_editor::Event;
    let press = |e: Event| Message::Cad(crate::cad::Event::Paragraph(e));
    let format = |icon: &str, label: &'static str, toggle: Toggle| {
        Button::small(from_web(Some(icon)), label)
            .on_press(press(Event::Format(toggle)))
            .tip(Tip::new(label).body("Seçili harflere uygulanır."))
    };
    let list = |icon: &str, label: &'static str, kind: ListKind| {
        Button::small(from_web(Some(icon)), label)
            .on_press(press(Event::List(kind)))
            .tip(Tip::new(label).body("İmlecin ya da seçimin satırlarına uygulanır."))
    };
    vec![
        group(
            "Biçim",
            "textBold",
            vec![
                format("textBold", "Kalın", Toggle::Bold),
                format("textItalic", "Eğik", Toggle::Italic),
                format("textUnderline", "Altı çizili", Toggle::Underline),
                format("textSuperscript", "Üst simge", Toggle::Super),
                format("textSubscript", "Alt simge", Toggle::Sub),
            ],
        ),
        group(
            "Paragraf",
            "textList",
            vec![
                list("textList", "Madde işaretli", ListKind::Bullets),
                list("textNumbered", "Numaralı", ListKind::Numbers),
                list("textListOff", "Listeyi kaldır", ListKind::Plain),
            ],
        ),
        group(
            "Kapat",
            "check",
            vec![
                Button::large(from_web(Some("check")), "Bitir")
                    .on_press(press(Event::Keep))
                    .tip(Tip::new("Bitir").body("Yazıyı çizime yazar ve düzenleyiciyi kapatır.")),
                Button::large(from_web(Some("close")), "Vazgeç")
                    .on_press(press(Event::Drop))
                    .tip(Tip::new("Vazgeç").body("Yazıyı değiştirmeden kapatır.")),
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::Activity;
    use crate::app::Message;
    use crate::files_testing::app_with_drawing;

    #[test]
    fn a_running_hatch_brings_its_tab_and_gives_the_ribbon_back() {
        let mut app = app_with_drawing();
        let before = app.shown_tab();
        let _ = app.update(Message::Run("tool.hatch"));
        assert_eq!(app.activity(), Some(Activity::Hatch));
        assert_eq!(app.shown_tab(), "act.hatch");
        // Every option of the step has a button: none is lost when a new one is added to the tool.
        let options = app
            .prompt()
            .options
            .iter()
            .filter(|o| !matches!(o.key, "Enter" | "Esc"))
            .count();
        assert!(options > 5, "{options}");
        assert!(app.activity_groups(Activity::Hatch).len() >= 4);
        // Another tab clicked keeps the front while the tool runs; the work's own comes back by a click.
        let _ = app.update(Message::RibbonTab(before));
        assert_eq!(app.shown_tab(), before);
        let _ = app.update(Message::RibbonTab("act.hatch"));
        assert_eq!(app.shown_tab(), "act.hatch");
        let _ = app.update(Message::Run("tool.cancel"));
        assert_eq!(app.activity(), None);
        assert_eq!(app.shown_tab(), before);
        // The next one opens its tab again.
        let _ = app.update(Message::RibbonTab(before));
        let _ = app.update(Message::Run("tool.hatch"));
        assert_eq!(app.shown_tab(), "act.hatch");
    }

    #[test]
    fn the_chosen_setting_keeps_the_work_s_tab_behind() {
        let mut app = app_with_drawing();
        let _ = app
            .settings
            .choose(&[("drafting.contextualTabs", serde_json::Value::Bool(false))]);
        let before = app.shown_tab();
        let _ = app.update(Message::Run("tool.hatch"));
        assert_eq!(app.shown_tab(), before, "it does not come by itself");
        let _ = app.update(Message::RibbonTab("act.hatch"));
        assert_eq!(app.shown_tab(), "act.hatch", "a click opens it");
    }
}
