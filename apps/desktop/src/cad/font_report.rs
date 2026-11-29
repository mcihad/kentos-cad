//! Yazı tipleri (docs/adr/0324 §5; `text.fonts`): the drawing's text styles, the typeface each names, the face it is
//! drawn in and how, the faces a sheet's PDF embeds, and the fonts folders' files with what KentOS does with each
//! (docs/adr/9313), as `cad.fonts.report` answers them. A style drawn in a substitute is said on a warning line: the
//! change is never silent.

use iced::widget::{Column, container};
use iced::{Element, Fill, Task};
use kentos_commands::{FontFolder, FontMatch, FontRole, FontsReport};
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::widget::table::{self, Table};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("text.fonts", |app, _id| app.open_font_report())];

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Yazı tipleri";
const CLOSE: &str = "Kapat";

/// How a match reads.
pub fn how_text(how: FontMatch) -> &'static str {
    match how {
        FontMatch::Own => "Kendisi",
        FontMatch::Equivalent => "Eşdeğeri",
        FontMatch::Shx => "SHX, yerine",
        FontMatch::Missing => "Yok, yerine",
        FontMatch::Folder => "Klasörden",
    }
}

/// What KentOS does with a fonts folder's face, as the list says it.
pub fn role_text(role: FontRole) -> &'static str {
    match role {
        FontRole::Own => "KentOS'un yüzü",
        FontRole::Twin => "Eşdeğer",
        FontRole::Given => "Asıl yüz",
        FontRole::Interface => "Arayüz",
        FontRole::Fallback => "Yedek",
        FontRole::Family => "Seçilebilir",
        FontRole::Unused => "Kullanılmıyor",
    }
}

/// Where a font file was found, as the list says it.
pub fn folder_text(folder: FontFolder) -> &'static str {
    match folder {
        FontFolder::Program => "KentOS",
        FontFolder::User => "Kullanıcı",
        FontFolder::System => "İşletim sistemi",
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    Close,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct FontReportWindow;
pub static WINDOW: FontReportWindow = FontReportWindow;

impl DialogWindow for FontReportWindow {
    fn id(&self) -> &'static str {
        "font_report"
    }

    fn title(&self, _app: &App) -> String {
        "FontReport".to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> iced::Element<'a, Message> {
        app.font_report_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> iced::Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.font_report_event(event),
            None => iced::Task::none(),
        }
    }

    fn control(
        &self,
        _app: &App,
        _control: crate::traces::Control<'_>,
    ) -> Result<Option<Message>, String> {
        Err("FontReport penceresi izden yanıtlanamıyor".to_owned())
    }
}

impl App {
    /// Yazı tipleri (`text.fonts`): the window.
    pub(crate) fn open_font_report(&mut self) {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return;
        }
        self.show(&WINDOW);
    }

    pub(crate) fn font_report_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Close => self.dialog = None,
        }
        Task::none()
    }

    pub(crate) fn font_report_view(&self) -> Element<'_, Message> {
        let Some(doc) = &self.document else {
            return container(label::caption("Açık çizim yok.")).into();
        };
        let (report, warnings) =
            kentos_native_application::fonts_report::report(&doc.model, &FontsReport::default());
        let header = [
            "Stil",
            "Adlandırdığı dosya",
            "Çizildiği yazı tipi",
            "Nasıl",
            "Yazı",
        ];
        let widths: [f32; 5] = [150.0, 170.0, 150.0, 100.0, 56.0];
        let columns = header.iter().zip(widths).enumerate().map(|(i, (h, w))| {
            let c = table::Column::new(*h).width(w);
            if i == 4 { c.align_right() } else { c }
        });
        let body: Vec<table::Row<'_, Message>> = report
            .styles
            .iter()
            .map(|s| {
                table::Row::new(
                    [
                        s.name.clone(),
                        s.file.clone().unwrap_or_else(|| "—".to_owned()),
                        s.face.label().to_owned(),
                        how_text(s.how).to_owned(),
                        s.texts.to_string(),
                    ]
                    .into_iter()
                    .map(|c| label::caption(c).into()),
                )
            })
            .collect();
        let list = container(
            Table::new(columns)
                .extend(body)
                .min_width(widths.iter().sum::<f32>() + 8.0 * 5.0 + 20.0)
                .height(220.0),
        )
        .style(style::container::field_box)
        .width(Fill);
        let faces: Vec<&str> = report.faces.iter().map(|f| f.label()).collect();
        let user = kentos_launch::install::user_root().map(|u| u.join("fonts"));
        let mut lines = vec![
            words::text_line(
                Kind::Info,
                format!(
                    "Projenin yazı tipi {}. KentOS kendi yüzleriyle ve yazı tipi klasörlerindeki ailelerle çizer; klasörde olmayan bir aile Arial'la çizilir.",
                    report.project.label()
                ),
            ),
            words::text_line(
                Kind::Info,
                if faces.is_empty() {
                    "Çizimde yazı yok: paftanın PDF'i yazı tipi gömmez.".to_owned()
                } else {
                    format!(
                        "Paftanın PDF'i bu yazı tiplerinin kullanılan harflerini gömer: {}.",
                        faces.join(", ")
                    )
                },
            ),
        ];
        lines.extend(
            warnings
                .into_iter()
                .map(|w| words::text_line(Kind::Warn, w.message)),
        );
        if report.styles.is_empty() {
            lines.push(words::text_line(Kind::Info, "Çizimde yazı stili yok."));
        }
        // The fonts folders (docs/adr/9313): every file, what KentOS does with it.
        let folder_header = [
            "Aile",
            "Biçem",
            "Dosya",
            "Yer",
            "Kullanımı",
            "Türkçe",
            "Not",
        ];
        let folder_widths: [f32; 7] = [130.0, 90.0, 190.0, 80.0, 100.0, 50.0, 220.0];
        let folder_columns = folder_header
            .iter()
            .zip(folder_widths)
            .map(|(h, w)| table::Column::new(*h).width(w));
        let folder_body: Vec<table::Row<'_, Message>> = report
            .files
            .iter()
            .map(|f| {
                let style = if f.style.is_empty() {
                    f.weight.to_string()
                } else {
                    f.style.clone()
                };
                table::Row::new(
                    [
                        if f.family.is_empty() {
                            "—".to_owned()
                        } else {
                            f.family.clone()
                        },
                        style,
                        f.file.clone(),
                        folder_text(f.folder).to_owned(),
                        role_text(f.role).to_owned(),
                        if f.turkish { "Var" } else { "Eksik" }.to_owned(),
                        f.note.clone().unwrap_or_default(),
                    ]
                    .into_iter()
                    .map(|c| label::caption(c).into()),
                )
            })
            .collect();
        let folders = container(
            Table::new(folder_columns)
                .extend(folder_body)
                .min_width(folder_widths.iter().sum::<f32>() + 8.0 * 7.0 + 20.0)
                .height(240.0),
        )
        .style(style::container::field_box)
        .width(Fill);
        let families = report
            .choices
            .iter()
            .filter(|f| f.family().is_some())
            .count();
        let mut folder_lines = vec![words::text_line(
            Kind::Info,
            format!(
                "Yazı tipi klasörlerinde {} dosya var; {families} aile listelerde KentOS'un yüzlerinin ardından seçilebilir.",
                report.files.len()
            ),
        )];
        if let Some(user) = user {
            folder_lines.push(words::text_line(
                Kind::Info,
                format!(
                    "Kendi yazı tiplerinizi (.ttf, .otf) {} klasörüne koyup programı yeniden başlatın.",
                    user.display()
                ),
            ));
        }
        // The styles' table only when the drawing has styles: a line says when it has none.
        let mut body = Column::new().spacing(12).push(words::summary(lines));
        if !report.styles.is_empty() {
            body = body.push(list);
        }
        Frame::new(TITLE)
            .push(
                body.push(label::heading("Yazı tipi klasörleri"))
                    .push(words::summary(folder_lines))
                    .push(folders),
            )
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(960.0)
            .modal(msg(Event::Close))
    }
}
