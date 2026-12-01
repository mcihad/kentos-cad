//! A long menu (usage review G30-45, docs/adr/9391): more than twelve commands read in two or three columns, their
//! sections whole, under a search row of the menu's own. What is typed while it is open narrows it to the rows that
//! say the letters: Turkish letters fold (ı and i, ş and s …), and a command's typed names count (`CIZGI`, `L`).
//! The app puts the commands last run first, under their own title; they stay in their sections too.

use super::*;

/// More commands than this make a menu long.
pub const LONG: usize = 12;
/// The most letters a search keeps.
const QUERY_MAX: usize = 32;
/// The gap between a long menu's columns.
pub(super) const COLUMN_GAP: f32 = 8.0;

/// The letters typed into a long menu's search: in the menu's state, which is copied, so a fixed buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Query {
    letters: [char; QUERY_MAX],
    len: u8,
}

impl Default for Query {
    fn default() -> Self {
        Self {
            letters: [' '; QUERY_MAX],
            len: 0,
        }
    }
}

impl Query {
    pub(super) fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds the letters typed; false when nothing went in (no room, a control key).
    pub(super) fn push(&mut self, text: &str) -> bool {
        let mut taken = false;
        for c in text.chars().filter(|c| !c.is_control()) {
            if usize::from(self.len) == QUERY_MAX {
                break;
            }
            self.letters[usize::from(self.len)] = c;
            self.len += 1;
            taken = true;
        }
        taken
    }

    /// Takes the last letter off; false when there was none.
    pub(super) fn pop(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        self.len -= 1;
        true
    }

    pub(super) fn text(&self) -> String {
        self.letters[..usize::from(self.len)].iter().collect()
    }
}

/// Lower case with Turkish letters folded to their plain ones, so “cizgi”, “ÇİZGİ” and “Çizgi” are one.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' | 'î' | 'i' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' | 'û' => 'u',
            'â' => 'a',
            c => c,
        })
        // The combining dot İ leaves after lower-casing.
        .filter(|c| *c != '\u{307}')
        .collect()
}

impl<Message: Clone> Menu<Message> {
    /// How many rows can be chosen: its commands and submenus.
    pub(super) fn commands(&self) -> usize {
        self.items
            .iter()
            .filter(|item| matches!(item, Item::Command(_) | Item::Submenu { .. }))
            .count()
    }

    /// Whether it starts with a section's title (a group's seldom used tools with their own sections).
    pub(crate) fn starts_with_header(&self) -> bool {
        matches!(self.items.first(), Some(Item::Header(_)))
    }

    /// More than twelve commands: it opens in columns under its search row.
    pub(crate) fn is_long(&self) -> bool {
        self.commands() > LONG
    }

    /// The rows that say `query` (folded): a command by its label or a typed name, a submenu by its label or its
    /// rows; a section's title over what it keeps, one line between sections. None left: one row saying so.
    pub(super) fn filtered(self, query: &str) -> Self {
        let wanted = fold(query.trim());
        if wanted.is_empty() {
            return self;
        }
        let says = |label: &str, words: &[String]| {
            fold(label).contains(&wanted) || words.iter().any(|w| fold(w).starts_with(&wanted))
        };
        let mut items: Vec<Item<Message>> = Vec::new();
        let mut header: Option<Item<Message>> = None;
        let mut parted = false;
        for item in self.items {
            match item {
                Item::Header(_) => header = Some(item),
                Item::Separator => {
                    header = None;
                    parted = true;
                }
                Item::Command(ref command) if !says(&command.label, &command.keywords) => {}
                Item::Submenu {
                    icon,
                    label,
                    menu,
                    hint,
                } => {
                    let inner = if says(&label, &[]) {
                        menu
                    } else {
                        menu.filtered(query)
                    };
                    if inner.commands() == 0 || inner.items.iter().all(Item::is_none_row) {
                        continue;
                    }
                    Self::section(&mut items, &mut header, &mut parted);
                    items.push(Item::Submenu {
                        icon,
                        label,
                        menu: inner,
                        hint,
                    });
                }
                item => {
                    Self::section(&mut items, &mut header, &mut parted);
                    items.push(item);
                }
            }
        }
        if items.is_empty() {
            items.push(Item::Command(Command::muted(format!(
                "“{}” bu listede yok",
                query.trim()
            ))));
        }
        Self {
            items,
            unhighlight: self.unhighlight,
        }
    }

    /// Before the first row a section keeps: a line from the one before, and its title.
    fn section(
        items: &mut Vec<Item<Message>>,
        header: &mut Option<Item<Message>>,
        parted: &mut bool,
    ) {
        if std::mem::take(parted) && !items.is_empty() {
            items.push(Item::Separator);
        }
        if let Some(title) = header.take() {
            if !items.is_empty() && !matches!(items.last(), Some(Item::Separator)) {
                items.push(Item::Separator);
            }
            items.push(title);
        }
    }

    /// Where each column starts (item indices): one column for a short menu; two, or three past 24 commands, for a
    /// long one, each about as tall, a section never cut (a section: a title or a line, and the rows after it).
    pub(super) fn column_starts(&self) -> Vec<usize> {
        if !self.is_long() {
            return vec![0];
        }
        let count = if self.commands() > 2 * LONG { 3 } else { 2 };
        // The sections: where each starts and how tall it is.
        let mut sections: Vec<(usize, f32)> = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let starts = index == 0 || matches!(item, Item::Header(_) | Item::Separator);
            // A title right after a line or another title starts with them (Diğer araçlar over its first section).
            let joined =
                index > 0 && matches!(self.items[index - 1], Item::Separator | Item::Header(_));
            if starts && !(matches!(item, Item::Header(_)) && joined) {
                sections.push((index, 0.0));
            }
            if let Some(last) = sections.last_mut() {
                last.1 += item.height();
            }
        }
        // A list of one section splits by its rows.
        if sections.len() < count {
            let per = self.items.len().div_ceil(count);
            return (0..count)
                .map(|k| k * per)
                .filter(|&i| i < self.items.len())
                .collect();
        }
        let total: f32 = sections.iter().map(|(_, h)| h).sum();
        let target = total / count as f32;
        let mut starts = vec![0];
        let mut height = 0.0;
        for (k, (index, h)) in sections.iter().enumerate() {
            // A new column once this one has its share and enough sections are left for the rest.
            let left = sections.len() - k;
            let needed = count - starts.len();
            if k > 0 && starts.len() < count && (height + h / 2.0 > target || left <= needed) {
                starts.push(*index);
                height = 0.0;
            }
            height += h;
        }
        starts
    }
}

impl<Message> Item<Message> {
    /// The row a search with nothing found leaves.
    fn is_none_row(&self) -> bool {
        matches!(self, Item::Command(command) if command.on_press.is_none() && command.muted)
    }
}

impl<Message> Command<Message> {
    /// A row that only says something (nothing found).
    fn muted(label: String) -> Self {
        Self {
            icon: Some(Icon::Search),
            label,
            detail: None,
            shortcut: None,
            on_press: None,
            checked: None,
            radio: false,
            swatch: None,
            preview: None,
            highlight: None,
            danger: false,
            hint: None,
            stay: false,
            keywords: Vec::new(),
            muted: true,
        }
    }
}

/// A long menu's search row: the magnifier, what is typed (or what typing does) and how to clear it.
pub(super) fn search_row<'a, Message: 'a>(query: &Query) -> Element<'a, Message> {
    let typed = query.text();
    let words: Element<'a, Message> = if typed.is_empty() {
        label::caption("Bu listede aramak için yazın").into()
    } else {
        label::body(format!("{typed}▏")).into()
    };
    let mut line = row![
        icon(Icon::Search).size(13.0),
        words,
        space::horizontal().width(Fill)
    ]
    .spacing(8)
    .align_y(Center);
    if !typed.is_empty() {
        line = line.push(label::caption("Esc temizler"));
    }
    Column::new()
        .push(
            container(line)
                .height(item_height())
                .padding([0.0, 8.0])
                .align_y(Center),
        )
        .push(rule::horizontal(1))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three sections of five commands: Çizim, Değiştir, Açıklama.
    fn long() -> Menu<u8> {
        let mut menu = Menu::new();
        for (title, names) in [
            ("Çizim", ["Çizgi", "Daire", "Yay", "Elips", "Eğri"]),
            (
                "Değiştir",
                ["Taşı", "Döndür", "Kopyala", "Ölçekle", "Aynala"],
            ),
            ("Açıklama", ["Yazı", "Ölçü", "Kılavuz", "Tarama", "Tablo"]),
        ] {
            menu = menu.separator().header(title);
            for name in names {
                menu = menu.item(name, 1_u8);
            }
        }
        menu.trimmed()
    }

    fn labels(menu: &Menu<u8>) -> Vec<String> {
        menu.items
            .iter()
            .map(|item| match item {
                Item::Command(c) => c.label.clone(),
                Item::Header(t) => format!("# {t}"),
                Item::Separator => "—".to_owned(),
                Item::Submenu { label, .. } => format!("{label} ›"),
            })
            .collect()
    }

    #[test]
    fn turkish_letters_fold_to_plain_ones() {
        assert_eq!(fold("ÇİZGİ"), "cizgi");
        assert_eq!(fold("Işın"), "isin");
        assert_eq!(fold("Ölçülendirme"), "olculendirme");
        assert_eq!(fold("Aşağı Ğ"), "asagi g");
    }

    #[test]
    fn a_search_keeps_its_letters_and_takes_them_back() {
        let mut q = Query::default();
        assert!(q.is_empty() && !q.pop());
        assert!(q.push("yaz"));
        assert!(q.push("ı"));
        assert_eq!(q.text(), "yazı");
        assert!(q.pop());
        assert_eq!(q.text(), "yaz");
        assert!(!q.push("\u{8}"), "a control key is no letter");
    }

    /// More than twelve commands is long: two columns, three past 24, each section whole.
    #[test]
    fn a_long_menu_takes_columns_by_its_sections() {
        let short = Menu::new().item("Çizgi", 1_u8).item("Daire", 1_u8);
        assert!(!short.is_long());
        assert_eq!(short.column_starts(), [0]);
        let menu = long();
        assert!(menu.is_long());
        let starts = menu.column_starts();
        assert_eq!(starts.len(), 2, "{starts:?}");
        // The second column starts at a section: a line before Değiştir or Açıklama.
        assert!(
            matches!(menu.items[starts[1]], Item::Separator),
            "{:?}",
            labels(&menu)
        );
        // Past 24 commands: three columns.
        let mut big = long();
        for k in 0..10 {
            big = big.item(format!("Ek {k}"), 1_u8);
        }
        assert_eq!(big.column_starts().len(), 3);
    }

    /// Typing narrows the menu: a row by its label (letters folded) or a typed name, its section's title over it; a
    /// section with nothing left goes, and nothing found says so.
    #[test]
    fn a_search_keeps_the_rows_that_say_it_under_their_titles() {
        let menu = long().item("Gizli", 1_u8).keywords(["CIZGI2"]);
        assert_eq!(
            labels(&menu.clone().filtered("ÖLÇ")),
            ["# Değiştir", "Ölçekle", "—", "# Açıklama", "Ölçü"]
        );
        assert_eq!(
            labels(&menu.clone().filtered("cizgi")),
            ["# Çizim", "Çizgi", "—", "# Açıklama", "Gizli"]
        );
        let none = menu.filtered("xyz");
        assert_eq!(labels(&none), ["“xyz” bu listede yok"]);
        assert!(!none.items[0].is_selectable());
    }
}
