//! A tool's prompt as data: the step it waits for, its options, each with
//! the key that chooses it, and its notes (a current value, a hint). The web
//! builds the same thing as text, `Araç: adım [Seçenek (TUŞ) / Seçenek (TUŞ):
//! değer; not]`, and parses it back into buttons and notes;
//! [`Prompt::text`] writes exactly that
//! text, so the command line, the status bar and the traces read the same
//! words on both platforms.

use std::borrow::Cow;

/// One option of a prompt: `Geri (G)`, or with its current value
/// `Döndür (D): 30°`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptOption {
    pub label: &'static str,
    /// What typing it sends: a letter for the tool, or `Enter` (confirm).
    pub key: &'static str,
    /// The state of a toggle or a value option (`kapalı`, `6`), shown after it.
    pub value: Option<String>,
    /// The option's word in the standard command language, its short form in capitals (`Close`, `mOde`, `Ttr`): typed
    /// short or in full it chooses the option too (docs/adr/9505 §3).
    pub standard: Option<&'static str>,
}

impl PromptOption {
    /// The standard word's short form (`Close` → `C`, `mOde` → `O`), when the option has one.
    pub fn standard_key(&self) -> Option<String> {
        self.standard.map(|word| {
            word.chars()
                .filter(|c| !c.is_ascii_lowercase() && *c != ' ')
                .collect()
        })
    }

    /// Whether `text` is the standard word, short or in full; ASCII letters only, whatever their case.
    fn standard_is(&self, text: &str) -> bool {
        self.standard.is_some_and(|word| {
            let short = || word.chars().filter(|c| !c.is_ascii_lowercase());
            text.eq_ignore_ascii_case(word)
                || (text.len() == short().filter(|c| *c != ' ').count()
                    && short()
                        .filter(|c| *c != ' ')
                        .zip(text.chars())
                        .all(|(a, b)| a.eq_ignore_ascii_case(&b)))
        })
    }
}

/// A part of the bracket: an option or a note, by its place in its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Option(usize),
    Note(usize),
}

/// What the running command waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    /// The tool's name (`Kapalı alan`); none when no command runs.
    pub tool: Option<&'static str>,
    /// The object template the tool draws with (docs/adr/0176 §3), its
    /// name before the tool's: `Parsel sınırı · Kapalı alan: …`. The host's.
    pub template: Option<String>,
    /// The step: `sonraki noktayı belirtin`; some steps carry a value
    /// (`yarıçapı yazın (Enter: 12.500 m)`).
    pub step: Cow<'static, str>,
    pub options: Vec<PromptOption>,
    /// Bracketed text that is not an option: a current
    /// value (`mesafe 1.000 m`), a hint (`Shift+tık: uzat`).
    pub notes: Vec<String>,
    /// How the bracket reads, as the web writes it: groups of parts, “; ”
    /// between groups and “ / ” within one.
    groups: Vec<Vec<Part>>,
}

impl Prompt {
    /// The idle prompt: the web's select tool says `Komut`.
    pub fn idle() -> Self {
        Self {
            tool: None,
            template: None,
            step: Cow::Borrowed("Komut"),
            options: Vec::new(),
            notes: Vec::new(),
            groups: Vec::new(),
        }
    }

    /// A prompt without a tool's name: a value another window asks for
    /// (`Başlangıç noktası: çizimde …`).
    pub fn untitled(step: impl Into<Cow<'static, str>>) -> Self {
        Self {
            step: step.into(),
            ..Self::idle()
        }
    }

    pub fn new(tool: &'static str, step: impl Into<Cow<'static, str>>) -> Self {
        Self {
            tool: Some(tool),
            template: None,
            step: step.into(),
            options: Vec::new(),
            notes: Vec::new(),
            groups: Vec::new(),
        }
    }

    /// Adds a part to the bracket's last group (the first one, if none yet).
    fn part(&mut self, part: Part) {
        match self.groups.last_mut() {
            Some(group) => group.push(part),
            None => self.groups.push(vec![part]),
        }
    }

    pub fn option(mut self, label: &'static str, key: &'static str) -> Self {
        self.part(Part::Option(self.options.len()));
        self.options.push(PromptOption {
            label,
            key,
            value: None,
            standard: None,
        });
        self
    }

    /// The last option's word in the standard command language, its short form in capitals (`Close`).
    pub fn also(mut self, word: &'static str) -> Self {
        if let Some(o) = self.options.last_mut() {
            o.standard = Some(word);
        }
        self
    }

    /// The option typed text chooses by its standard word (docs/adr/9505 §3); none when the text is an option's own
    /// key, which comes first.
    pub fn option_for_standard(&self, text: &str) -> Option<&PromptOption> {
        let text = text.trim();
        let own = upper_tr(text);
        if text.is_empty() || self.options.iter().any(|o| upper_tr(o.key) == own) {
            return None;
        }
        self.options.iter().find(|o| o.standard_is(text))
    }

    /// An option with its current value: `Kenar sayısı (S): 6`.
    pub fn option_with(
        mut self,
        label: &'static str,
        key: &'static str,
        value: impl Into<String>,
    ) -> Self {
        self.part(Part::Option(self.options.len()));
        self.options.push(PromptOption {
            label,
            key,
            value: Some(value.into()),
            standard: None,
        });
        self
    }

    /// An option with its value, only when `shown` (a CAD project's Stil,
    /// docs/adr/0183 §4).
    pub fn option_if(
        self,
        shown: bool,
        label: &'static str,
        key: &'static str,
        value: impl Into<String>,
    ) -> Self {
        if shown {
            self.option_with(label, key, value)
        } else {
            self
        }
    }

    /// A chip that turns something on or off, as Ötele's do: its name alone
    /// while it is off, `İki yana (I): açık` while it is on.
    pub fn toggle(self, label: &'static str, key: &'static str, on: bool) -> Self {
        if on {
            self.option_with(label, key, "açık")
        } else {
            self.option(label, key)
        }
    }

    /// A note in the bracket: `mesafe 1.000 m`, `Shift+tık: uzat`.
    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.part(Part::Note(self.notes.len()));
        self.notes.push(text.into());
        self
    }

    /// What follows starts a new group of the bracket, after a “; ”
    /// (`[mesafe 1.000 m; Noktadan geç (N): kapalı]`).
    pub fn then(mut self) -> Self {
        if self.groups.last().is_some_and(|g| !g.is_empty()) {
            self.groups.push(Vec::new());
        }
        self
    }

    /// The step with its notes, as the web's command line reads it:
    /// `silinecek parçaya tıklayın (sınır: görünen tüm kenarlar; Shift+tık: uzat)`.
    pub fn step_with_notes(&self) -> String {
        if self.notes.is_empty() {
            self.step.to_string()
        } else {
            format!("{} ({})", self.step, self.notes.join("; "))
        }
    }

    /// The web's prompt text: `Kapalı alan: sonraki noktayı belirtin [Yay (Y) / Geri (G)]`,
    /// `Dikdörtgen: karşı köşeyi belirtin [Döndür (R): 0° / Boyutlar (B)]`.
    pub fn text(&self) -> String {
        let mut text = match self.title() {
            Some(title) => format!("{title}: {}", self.step),
            None => self.step.to_string(),
        };
        let groups: Vec<String> = self
            .groups
            .iter()
            .filter(|g| !g.is_empty())
            .map(|group| {
                let parts: Vec<String> = group
                    .iter()
                    .map(|part| match *part {
                        Part::Option(i) => {
                            let o = &self.options[i];
                            match &o.value {
                                Some(value) => format!("{} ({}): {value}", o.label, o.key),
                                None => format!("{} ({})", o.label, o.key),
                            }
                        }
                        Part::Note(i) => self.notes[i].clone(),
                    })
                    .collect();
                parts.join(" / ")
            })
            .collect();
        if !groups.is_empty() {
            text.push_str(&format!(" [{}]", groups.join("; ")));
        }
        text
    }

    /// What runs, as the command line names it: the tool (`Kapalı alan`),
    /// after its object template (`Parsel sınırı · Kapalı alan`).
    pub fn title(&self) -> Option<String> {
        let tool = self.tool?;
        Some(match &self.template {
            Some(template) => format!("{template} · {tool}"),
            None => tool.to_owned(),
        })
    }

    /// The option keys in order, as the traces compare them.
    pub fn keys(&self) -> Vec<&'static str> {
        self.options.iter().map(|o| o.key).collect()
    }

    /// The option a pressed letter chooses: its key exactly (Turkish upper
    /// case), else the same letter without Turkish marks, so `Çap (Ç)` also
    /// answers to C.
    /// The option a typed word names (docs/adr/0281): its label in full, Turkish marks and case aside
    /// (`kopya`, `Olcekle`); with `starts`, also the start of one label only, two letters at least. Several
    /// labels a start fits: `Err` with them. A word that is no label: `Ok(None)`.
    pub fn option_for_word(
        &self,
        text: &str,
        starts: bool,
    ) -> Result<Option<&PromptOption>, Vec<&'static str>> {
        let word = fold_tr(text.trim());
        if word.chars().count() < 2 || !word.chars().all(|c| c.is_alphabetic() || c == ' ') {
            return Ok(None);
        }
        if let Some(o) = self.options.iter().find(|o| fold_tr(o.label) == word) {
            return Ok(Some(o));
        }
        if !starts {
            return Ok(None);
        }
        let fit: Vec<&PromptOption> = self
            .options
            .iter()
            .filter(|o| fold_tr(o.label).starts_with(&word))
            .collect();
        match fit.as_slice() {
            [] => Ok(None),
            [one] => Ok(Some(one)),
            several => Err(several.iter().map(|o| o.label).collect()),
        }
    }

    pub fn option_for_key(&self, key: &str) -> Option<&PromptOption> {
        let key = upper_tr(key);
        self.options
            .iter()
            .find(|o| upper_tr(o.key) == key)
            .or_else(|| self.options.iter().find(|o| fold(o.key) == fold(&key)))
    }
}

/// `toLocaleUpperCase('tr-TR')`: i is İ and ı is I; everything else as Unicode says.
pub fn upper_tr(text: &str) -> String {
    text.chars()
        .flat_map(|c| match c {
            'i' => vec!['İ'],
            'ı' => vec!['I'],
            c => c.to_uppercase().collect(),
        })
        .collect()
}

/// `toLocaleLowerCase('tr-TR')`: I is ı and İ is i; everything else as Unicode says.
pub fn lower_tr(text: &str) -> String {
    text.chars()
        .flat_map(|c| match c {
            'I' => vec!['ı'],
            'İ' => vec!['i'],
            c => c.to_lowercase().collect(),
        })
        .collect()
}

/// A text in Turkish upper case, its letters without their Turkish marks
/// (`eğim` → `EGIM`): a typed name matched with an ASCII one.
pub fn fold_tr(text: &str) -> String {
    upper_tr(text)
        .chars()
        .map(|c| match c {
            'Ç' => 'C',
            'Ş' => 'S',
            'Ğ' => 'G',
            'Ö' => 'O',
            'Ü' => 'U',
            'İ' => 'I',
            c => c,
        })
        .collect()
}

/// A key without its Turkish mark (`Ç` → `C`), after upper-casing.
fn fold(key: &str) -> String {
    let upper = upper_tr(key);
    match upper.as_str() {
        "Ç" => "C".to_owned(),
        "Ş" => "S".to_owned(),
        "Ğ" => "G".to_owned(),
        "Ö" => "O".to_owned(),
        "Ü" => "U".to_owned(),
        "İ" => "I".to_owned(),
        _ => upper,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc() -> Prompt {
        Prompt::new("Kapalı alan", "yayın bitiş noktasını belirtin")
            .option("Düz", "D")
            .option("İkinci nokta", "İ")
            .option("Bitir", "Enter")
    }

    #[test]
    fn the_text_is_the_web_s() {
        assert_eq!(Prompt::idle().text(), "Komut");
        assert_eq!(
            Prompt::new("Kapalı alan", "ilk noktayı belirtin").text(),
            "Kapalı alan: ilk noktayı belirtin"
        );
        assert_eq!(
            arc().text(),
            "Kapalı alan: yayın bitiş noktasını belirtin [Düz (D) / İkinci nokta (İ) / Bitir (Enter)]"
        );
        assert_eq!(arc().keys(), ["D", "İ", "Enter"]);
    }

    #[test]
    fn notes_and_groups_read_as_the_web_writes_them() {
        let trim = Prompt::new("Buda", "silinecek parçaya tıklayın")
            .note("sınır: seçilen 2 nesne")
            .then()
            .option("Tüm kenarlar", "T")
            .option("Sınır seç", "S")
            .then()
            .note("Shift+tık: uzat");
        assert_eq!(
            trim.text(),
            "Buda: silinecek parçaya tıklayın [sınır: seçilen 2 nesne; Tüm kenarlar (T) / Sınır seç (S); Shift+tık: uzat]"
        );
        assert_eq!(trim.keys(), ["T", "S"]);
        assert_eq!(
            trim.step_with_notes(),
            "silinecek parçaya tıklayın (sınır: seçilen 2 nesne; Shift+tık: uzat)"
        );
        // A note and an option in one group, as the fillet writes its last radius.
        let fillet = Prompt::new("Köşe yuvarla", "köşeye tıklayın")
            .note("son yarıçap 2.000 m")
            .option_with("Kırp", "K", "evet");
        assert_eq!(
            fillet.text(),
            "Köşe yuvarla: köşeye tıklayın [son yarıçap 2.000 m / Kırp (K): evet]"
        );
        assert_eq!(Prompt::new("Kır", "adım").then().text(), "Kır: adım");
    }

    #[test]
    fn a_standard_word_chooses_too_after_the_own_keys() {
        let p = Prompt::new("Çizgi", "sonraki noktayı belirtin")
            .option("Geri", "G")
            .also("Undo")
            .option("Kapat", "K")
            .also("Close")
            .option("Kip", "P")
            .also("mOde")
            .option("Uzunluk", "U")
            .also("chord Length");
        let key = |t: &str| p.option_for_standard(t).map(|o| o.key);
        assert_eq!(key("c"), Some("K"));
        assert_eq!(key("CLOSE"), Some("K"));
        assert_eq!(key("o"), Some("P"));
        assert_eq!(key("l"), Some("U"));
        assert_eq!(key("undo"), Some("G"));
        // An option's own key comes first.
        assert_eq!(key("u"), None);
        assert_eq!(key("k"), None);
        for none in ["", "clo", "x", "12,5"] {
            assert_eq!(key(none), None, "{none}");
        }
    }

    #[test]
    fn letters_choose_options_the_turkish_way() {
        let p = arc();
        assert_eq!(p.option_for_key("d").map(|o| o.key), Some("D"));
        // i is İ in Turkish; I without the dot reaches İ through the folding.
        assert_eq!(p.option_for_key("i").map(|o| o.key), Some("İ"));
        assert_eq!(p.option_for_key("I").map(|o| o.key), Some("İ"));
        assert_eq!(p.option_for_key("x"), None);
        assert_eq!(upper_tr("ıi"), "Iİ");
    }
}
