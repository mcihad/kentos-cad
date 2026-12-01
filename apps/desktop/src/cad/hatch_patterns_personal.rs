//! Kişisel desen kitaplığı (usage review G30-35, docs/adr/9389): the hatch patterns a user keeps for every project, in
//! `<kullanıcı>/desenler/kisisel.kdesen` (`kentos_launch::install::user_patterns`). The file is a
//! `kentos.hatch-patterns` file, `{ format, version: 1, patterns }`, the patterns written as a project's are. Tarama
//! desenleri lists them under Kişisel kitaplık: Projeye kopyala takes one into the project (`cad.hatchpatterns.edit
//! add`), Kişisel kitaplığa kaydet puts a project pattern in (the one of its name replaced), Kişisel kitaplıktan sil
//! takes one out. A file that does not read is said and left as it is, never written over.

use std::path::Path;

use iced::widget::{Canvas, Column, button, container, row};
use iced::{Center, Element, Fill};
use kentos_commands::{
    HatchPatternDef, HatchPatternsOperation, hatch_patterns_problem, same_hatch_pattern_name,
};
use kentos_interaction::Level;
use kentos_ui::theme::typography;
use kentos_ui::widget::Elided;
use kentos_ui::{label, style};
use serde::{Deserialize, Serialize};

use crate::app::{App, Message};
use crate::exchange::words::{self, Kind};
use crate::hatch_patterns_window::{
    Event, Sample, Window, column_of, msg, pattern_size_words, unit_words,
};

/// What the personal library's part of Tarama desenleri does.
#[derive(Debug, Clone)]
pub enum Personal {
    /// A personal pattern chosen in its list, by name.
    Choose(String),
    /// Kişisel kitaplığa kaydet: the project's chosen pattern put in, the one of its name replaced.
    Save,
    /// Projeye kopyala: the personal pattern chosen taken into the project.
    Copy,
    /// Kişisel kitaplıktan sil.
    Remove,
}

const SAVE: &str = "Kişisel kitaplığa kaydet";
const COPY: &str = "Projeye kopyala";
const REMOVE: &str = "Kişisel kitaplıktan sil";

/// The personal library's patterns from the user's file; why not when there is no user folder or it does not read.
pub fn read_personal(path: Option<&Path>) -> Result<Vec<HatchPatternDef>, String> {
    let path =
        path.ok_or_else(|| "kullanıcı klasörü bulunamadı; kişisel desen kitaplığı yok".to_owned())?;
    read(path)
}

impl App {
    /// The personal library's buttons (docs/adr/9389): each writes the user's file or the project, said in the window.
    pub(crate) fn hatch_personal_event(&mut self, e: Personal) {
        let Some(w) = self.cad.hatch_patterns_window.as_mut() else {
            return;
        };
        let said = match e {
            Personal::Choose(name) => {
                w.personal_chosen = Some(name);
                None
            }
            Personal::Save => {
                let chosen = w.chosen.clone();
                let def = chosen.and_then(|n| {
                    self.hatch_patterns()
                        .into_iter()
                        .find(|d| same_hatch_pattern_name(&d.name, &n))
                });
                match (def, self.personal_path()) {
                    (None, _) => Some((Kind::Warn, "Önce projenin listesinden bir desen seçin.".to_owned())),
                    (_, None) => Some((Kind::Warn, "Kullanıcı klasörü bulunamadı; kişisel kitaplık yazılamaz.".to_owned())),
                    (Some(def), Some(path)) => self.write_personal(&path, |all| {
                        let name = def.name.clone();
                        put(all, def);
                        format!("“{name}” kişisel kitaplığa kaydedildi: her projede Kişisel kitaplık'tan kopyalanır.")
                    }),
                }
            }
            Personal::Copy => {
                let def = w.personal_chosen.clone().and_then(|n| {
                    w.personal
                        .as_ref()
                        .ok()?
                        .iter()
                        .find(|d| same_hatch_pattern_name(&d.name, &n))
                        .cloned()
                });
                match def {
                    None => Some((
                        Kind::Warn,
                        "Önce kişisel kitaplıktan bir desen seçin.".to_owned(),
                    )),
                    Some(def) => {
                        let name = def.name.clone();
                        let mut input = Self::request(HatchPatternsOperation::Add);
                        input.pattern = Some(def);
                        self.edit_hatch_patterns(input).map(|_| {
                            if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                                w.chosen = Some(name.clone());
                            }
                            (
                                Kind::Ok,
                                format!("“{name}” projeye kopyalandı: Desen menüsünde Proje'nin altında."),
                            )
                        })
                    }
                }
            }
            Personal::Remove => {
                let chosen = w.personal_chosen.clone();
                match (chosen, self.personal_path()) {
                    (Some(name), Some(path)) => {
                        let said = self.write_personal(&path, |all| {
                            all.retain(|d| !same_hatch_pattern_name(&d.name, &name));
                            format!("“{name}” kişisel kitaplıktan silindi.")
                        });
                        if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                            w.personal_chosen = None;
                        }
                        said
                    }
                    _ => None,
                }
            }
        };
        if let Some((kind, words)) = said {
            if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                w.said = Some((kind, words.clone()));
            }
            self.say(
                if kind == Kind::Ok {
                    Level::Success
                } else {
                    Level::Warn
                },
                words,
            );
        }
    }

    fn personal_path(&self) -> Option<std::path::PathBuf> {
        self.cad.personal_patterns.clone()
    }

    /// The personal library changed by `change` and written; the window's list as written. A file that did not read
    /// is not written over.
    fn write_personal(
        &mut self,
        path: &Path,
        change: impl FnOnce(&mut Vec<HatchPatternDef>) -> String,
    ) -> Option<(Kind, String)> {
        let mut all = match read(path) {
            Ok(all) => all,
            Err(why) => return Some((Kind::Warn, format!("{why}. Dosya olduğu gibi bırakıldı."))),
        };
        let words = change(&mut all);
        if let Err(why) = write(path, &all) {
            return Some((Kind::Warn, why));
        }
        if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
            w.personal = Ok(all);
        }
        Some((Kind::Ok, words))
    }

    /// Kişisel kitaplık's list and buttons in Tarama desenleri (docs/adr/9389).
    pub(crate) fn personal_section<'a>(&'a self, w: &'a Window) -> Element<'a, Message> {
        let on = |e: Personal| msg(Event::Personal(e));
        let mut list = Column::new().spacing(1).padding(2);
        match &w.personal {
            Err(why) => {
                list = list.push(container(label::caption(why.clone())).padding(10));
            }
            Ok(all) if all.is_empty() => {
                list = list.push(
                    container(label::caption(
                        "Kişisel kitaplık boş. Projenin listesinden bir desen seçip Kişisel kitaplığa kaydet ile her projede kullanılacak desenlerinize ekleyin.",
                    ))
                    .padding(10),
                );
            }
            Ok(all) => {
                for d in all {
                    let size = pattern_size_words(d);
                    let meta = [
                        d.category.as_deref().unwrap_or(""),
                        unit_words(d.unit),
                        size.as_str(),
                    ]
                    .iter()
                    .filter(|s| !s.is_empty())
                    .copied()
                    .collect::<Vec<_>>()
                    .join(" · ");
                    let picture: Element<'_, Message> = if d.tile.is_some() {
                        label::caption("karo").into()
                    } else {
                        Canvas::new(Sample::of(d))
                            .width(Fill)
                            .height(typography::scaled(28.0))
                            .into()
                    };
                    let chosen = w.personal_chosen.as_deref() == Some(d.name.as_str());
                    let face = row![
                        Elided::new(d.name.clone())
                            .size(typography::body())
                            .font(typography::ui())
                            .width(typography::scaled(110.0)),
                        column_of(d.description.clone(), meta),
                        container(picture).width(typography::scaled(120.0)),
                    ]
                    .spacing(10)
                    .align_y(Center)
                    .height(typography::scaled(40.0));
                    list = list.push(
                        button(face)
                            .on_press(on(Personal::Choose(d.name.clone())))
                            .padding([2, 8])
                            .width(Fill)
                            .style(style::button::row(chosen)),
                    );
                }
            }
        }
        let table = container(iced::widget::scrollable(list).height(typography::scaled(150.0)))
            .style(style::container::field_box)
            .width(Fill);
        let path = self.personal_path().map_or_else(
            || "kullanıcı klasörü yok".to_owned(),
            |p| p.display().to_string(),
        );
        let readable = w.personal.is_ok();
        Column::new()
            .spacing(12)
            .push(words::field(
                "Kişisel kitaplık",
                table,
                Some(format!(
                    "Her projede kullandığınız desenler; {path} dosyasında durur."
                )),
            ))
            .push(
                row![
                    words::secondary(
                        SAVE,
                        (readable && w.chosen.is_some()).then(|| on(Personal::Save))
                    ),
                    words::secondary(
                        COPY,
                        w.personal_chosen.is_some().then(|| on(Personal::Copy))
                    ),
                    words::secondary(
                        REMOVE,
                        (readable && w.personal_chosen.is_some()).then(|| on(Personal::Remove))
                    ),
                ]
                .spacing(8),
            )
            .into()
    }
}

pub const FORMAT: &str = "kentos.hatch-patterns";
pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct File {
    format: String,
    version: u32,
    #[serde(default)]
    patterns: Vec<HatchPatternDef>,
}

/// The patterns of a personal library's text, or why it does not read.
pub fn parse(text: &str) -> Result<Vec<HatchPatternDef>, String> {
    let file: File = serde_json::from_str(text)
        .map_err(|e| format!("kişisel desen kitaplığı okunamadı: {e}"))?;
    if file.format != FORMAT {
        return Err(format!(
            "kişisel desen kitaplığının biçimi {FORMAT} değil, “{}”",
            file.format
        ));
    }
    if file.version != VERSION {
        return Err(format!(
            "kişisel desen kitaplığının sürümü {}; bu KentOS {VERSION}. sürümü okur",
            file.version
        ));
    }
    if let Some(why) = hatch_patterns_problem(&file.patterns) {
        return Err(format!("kişisel desen kitaplığında {why}"));
    }
    Ok(file.patterns)
}

/// A personal library's text.
pub fn text(patterns: &[HatchPatternDef]) -> String {
    let file = File {
        format: FORMAT.to_owned(),
        version: VERSION,
        patterns: patterns.to_vec(),
    };
    serde_json::to_string_pretty(&file).unwrap_or_default() + "\n"
}

/// The patterns at `path`: none while there is no file.
pub fn read(path: &Path) -> Result<Vec<HatchPatternDef>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("kişisel desen kitaplığı okunamadı: {e}")),
    }
}

/// Writes `patterns` to `path`, its folder made when it is not there.
pub fn write(path: &Path, patterns: &[HatchPatternDef]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("kişisel desen kitaplığının klasörü açılamadı: {e}"))?;
    }
    std::fs::write(path, text(patterns))
        .map_err(|e| format!("kişisel desen kitaplığı yazılamadı: {e}"))
}

/// `patterns` with `def` in its place: the one of its name replaced, else added at the end.
pub fn put(patterns: &mut Vec<HatchPatternDef>, def: HatchPatternDef) {
    match patterns
        .iter()
        .position(|p| same_hatch_pattern_name(&p.name, &def.name))
    {
        Some(at) => patterns[at] = def,
        None => patterns.push(def),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(name: &str, category: Option<&str>) -> HatchPatternDef {
        HatchPatternDef {
            name: name.to_owned(),
            description: String::new(),
            unit: kentos_commands::HatchPatternUnit::Mm,
            lines: vec![kentos_commands::PatternLine {
                angle: 45.0,
                origin: [0.0, 0.0],
                offset: [0.0, 3.0],
                dashes: Vec::new(),
            }],
            source: None,
            tile: None,
            category: category.map(str::to_owned),
        }
    }

    #[test]
    fn a_personal_library_reads_back_and_refuses_what_is_not_one() {
        let mut all = vec![def("SAZLIK", Some("Arazi/Sulak alan"))];
        put(&mut all, def("sazlik", None));
        put(&mut all, def("DUZ", None));
        assert_eq!(all.len(), 2, "a name once, case aside");
        assert_eq!(parse(&text(&all)).expect("reads"), all);
        assert!(
            parse("{\"format\":\"kentos.style\",\"version\":1}")
                .unwrap_err()
                .contains("biçimi")
        );
        assert!(
            parse("{\"format\":\"kentos.hatch-patterns\",\"version\":2}")
                .unwrap_err()
                .contains("sürümü")
        );
        let bad = text(&[def("A", Some("Arazi//Bitki"))]);
        assert!(parse(&bad).unwrap_err().contains("kategorisinin"));
        let dir = std::env::temp_dir().join(format!("kentos-desenler-{}", std::process::id()));
        let path = dir.join("desenler").join("kisisel.kdesen");
        assert_eq!(read(&path).expect("no file yet"), Vec::new());
        write(&path, &all).expect("writes");
        assert_eq!(read(&path).expect("reads"), all);
        let _ = std::fs::remove_dir_all(dir);
    }
}
