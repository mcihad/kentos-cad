//! Aplikasyon (the web's `ui/calc/StakeoutDialog.ts`, docs/adr/0070): the
//! values to set out known points from a station: the bearing (semt) and
//! horizontal distance to each (the second fundamental task) and, with a
//! back point, the angle to turn clockwise from it. Nothing is added to the
//! drawing; the report is copied for the field. With the project's grid each
//! line to a target is taken at its own height when the station and the target
//! are drawing points with heights (docs/adr/3300: the mean of their ellipsoidal
//! heights, the h column), as Kutupsal alım's shots (docs/adr/2900).

use iced::widget::{button, column, row};
use iced::{Center, Element, Fill};
use kentos_domain::Document as Model;
use kentos_interaction::ground::{stake_note, survey_grid};
use kentos_interaction::{Format, fixed, trim_white};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::widget::Dialog;

use super::grid::{self, Col, Table};
use super::read::{StakeoutRead, read_stakeout, resolve_point, unit_name};
use super::{
    Event, Field, Window, angle_text, event, footer_button, known_field, knowns, result_table,
    summary,
};
use crate::app::Message;
use crate::exchange::words::Kind as Line;

pub const TITLE: &str = "Aplikasyon";

/// What is typed, kept while the app runs; three empty rows at first.
#[derive(Clone, Debug)]
pub struct Form {
    pub station: String,
    pub back: String,
    pub rows: Vec<String>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            station: String::new(),
            back: String::new(),
            rows: vec![String::new(); 3],
        }
    }
}

/// One column: the points to set out.
impl Table for Form {
    fn columns(&self) -> usize {
        1
    }

    fn rows(&self) -> usize {
        self.rows.len()
    }

    fn get(&self, row: usize, _col: usize) -> &str {
        self.rows.get(row).map_or("", String::as_str)
    }

    fn set(&mut self, row: usize, _col: usize, text: String) {
        if let Some(cell) = self.rows.get_mut(row) {
            *cell = text;
        }
    }

    fn insert_after(&mut self, row: usize) {
        let at = (row + 1).min(self.rows.len());
        self.rows.insert(at, String::new());
    }

    /// A row goes, but the last one stays.
    fn can_remove(&self, _row: usize) -> bool {
        self.rows.len() > 1
    }

    fn remove(&mut self, row: usize) {
        if self.rows.len() > 1 && row < self.rows.len() {
            self.rows.remove(row);
        }
    }
}

impl Form {
    /// The selected points after the rows already filled (the web's
    /// `rows.filter(r => r.point?.trim())` and the picked ones).
    pub fn append(&mut self, picked: Vec<String>) {
        self.rows.retain(|r| !trim_white(r).is_empty());
        self.rows.extend(picked);
    }

    pub fn compute(&self, model: &Model) -> StakeoutRead {
        let settings = model.settings();
        read_stakeout(
            &self.station,
            &self.back,
            &self.rows,
            |t| resolve_point(model, t),
            unit_name(settings.angle_unit),
            survey_grid(settings),
            // docs/adr/3300: a drawing point's height, by the name typed.
            &|t| match super::read::point_named(model, t) {
                Some(kentos_commands::Entity::Point(p)) => p.z,
                _ => None,
            },
            &|input| {
                kentos_native_application::survey_heights::stakeout_undulations(settings, input)
            },
        )
    }

    pub fn report(&self, model: &Model, format: &Format) -> Option<Vec<Vec<String>>> {
        let read = self.compute(model);
        let stakes = read.stakes?;
        // With the project's grid: the distance on the ground and the line's factors (docs/adr/0171 §4).
        let reduced = stakes.iter().any(|s| s.ground.is_some());
        let own = matches!(read.heights, Some(Ok(_)));
        let mut head = vec!["Nokta", "Semt", "Yatay uzunluk"];
        if reduced {
            head.push("Zeminde");
        }
        head.push("Açı");
        if reduced {
            head.extend(["Ölçek", "Yükseklik çarpanı"]);
        }
        if own {
            head.push("Elipsoit yüksekliği");
        }
        let mut lines = vec![
            vec![TITLE.to_owned()],
            head.into_iter().map(str::to_owned).collect(),
        ];
        for (s, name) in stakes.iter().zip(&read.names) {
            let mut row = vec![
                name.clone(),
                fixed(s.bearing, 4),
                format.length_bare(s.distance),
            ];
            if reduced {
                row.push(s.ground.map(|g| format.length_bare(g)).unwrap_or_default());
            }
            row.push(s.angle.map(|a| fixed(a, 4)).unwrap_or_default());
            if reduced {
                row.push(s.scale.map(|k| fixed(k, 8)).unwrap_or_default());
                row.push(s.height_factor.map(|k| fixed(k, 8)).unwrap_or_default());
            }
            if own {
                row.push(s.height.map(|h| fixed(h, 3)).unwrap_or_default());
            }
            lines.push(row);
        }
        Some(lines)
    }

    pub fn view<'a>(&'a self, model: &Model, format: &Format) -> Element<'a, Message> {
        let read = self.compute(model);
        let fields = knowns(vec![
            known_field(
                model,
                format,
                "Durulan nokta (istasyon)",
                Field::Station,
                &self.station,
                None,
            ),
            known_field(
                model,
                format,
                "Bakılan nokta",
                Field::Back,
                &self.back,
                Some("Verilirse ondan dönülecek açı da hesaplanır"),
            ),
        ]);
        let from_selection = button(
            row![
                icon(Icon::Select).size(14.0),
                label::body("Seçili noktaları ekle")
            ]
            .spacing(6)
            .align_y(Center),
        )
        .on_press(event(Event::FromSelection))
        .padding(kentos_ui::theme::metrics::action())
        .style(style::button::secondary);
        let head = row![
            label::caption(super::parts::axis_words(
                model,
                "Noktaları adlarıyla ya da Y,X olarak yazın; çizimde seçili noktaları da ekleyebilirsiniz.",
            ))
            .width(Fill),
            from_selection,
        ]
        .spacing(12)
        .align_y(Center);
        let table = grid::view(Window::Stakeout, &COLUMNS, self, |_, _| String::new());
        let mut body = column![fields, column![head, table].spacing(8)].spacing(16);
        let lines = match &read.stakes {
            None => read
                .errors
                .iter()
                .take(6)
                .map(|e| (Line::Warn, super::parts::axis_words(model, e)))
                .collect(),
            Some(stakes) => {
                let mut lines = vec![(
                    Line::Ok,
                    format!("{} nokta için semt ve uzunluk hesaplandı.", stakes.len()),
                )];
                if let Some(h) = model
                    .settings()
                    .ground_height()
                    .filter(|_| stakes.iter().any(|s| s.ground.is_some()))
                {
                    // Each line at its own height, or why at the mean (docs/adr/3300).
                    match &read.heights {
                        Some(Ok(geoid)) => {
                            lines.push((Line::Info, own_height_note(h, geoid.as_deref())))
                        }
                        Some(Err(why)) => {
                            lines.push((Line::Info, format!("{} {why}", stake_note(h))))
                        }
                        None => lines.push((Line::Info, stake_note(h))),
                    }
                }
                if !read.back {
                    lines.push((
                        Line::Info,
                        "Bakılan nokta verilmedi: dönülecek açılar yok, aleti semte göre yöneltin."
                            .to_owned(),
                    ));
                }
                lines
            }
        };
        if let Some(summary) = summary(lines) {
            body = body.push(summary);
        }
        if let Some(stakes) = &read.stakes {
            // With the project's grid the distance to set out on the ground comes too (docs/adr/0171 §4); each line's
            // height when it was taken at its own (docs/adr/3300).
            let reduced = stakes.iter().any(|s| s.ground.is_some());
            let own = reduced && matches!(read.heights, Some(Ok(_)));
            let rows = stakes
                .iter()
                .zip(&read.names)
                .map(|(s, name)| {
                    let mut row = vec![
                        name.clone(),
                        angle_text(format, s.bearing),
                        format.length_bare(s.distance),
                    ];
                    if reduced {
                        row.push(s.ground.map(|g| format.length_bare(g)).unwrap_or_default());
                        row.push(
                            s.scale
                                .zip(s.height_factor)
                                .map(|(k, h)| fixed(k * h, 8))
                                .unwrap_or_default(),
                        );
                    }
                    row.push(
                        s.angle
                            .map_or_else(|| "—".to_owned(), |a| angle_text(format, a)),
                    );
                    if own {
                        row.push(s.height.map(|h| format.length_bare(h)).unwrap_or_default());
                    }
                    row
                })
                .collect();
            let table = if own {
                result_table(
                    &[
                        "Nokta",
                        "Semt",
                        "Düzlemde (m)",
                        "Zeminde (m)",
                        "Çarpan",
                        "Bakılan noktadan açı",
                        "h (m)",
                    ],
                    rows,
                    &[false, true, true, true, true, true, true],
                )
            } else if reduced {
                result_table(
                    &[
                        "Nokta",
                        "Semt",
                        "Düzlemde (m)",
                        "Zeminde (m)",
                        "Çarpan",
                        "Bakılan noktadan açı",
                    ],
                    rows,
                    &[false, true, true, true, true, true],
                )
            } else {
                result_table(
                    &["Nokta", "Semt", "Yatay uzunluk (m)", "Bakılan noktadan açı"],
                    rows,
                    &[false, true, true, true],
                )
            };
            body = body.push(column![label::strong("Aplikasyon değerleri"), table].spacing(6));
        }
        let done = read.stakes.is_some();
        Dialog::new(TITLE)
            .on_close(crate::calc::event(crate::calc::Event::Close))
            .scroll(body)
            .action(footer_button(
                "Cihaza gönder…",
                Some(event(Event::SendToDevice)),
                false,
            ))
            .action(footer_button(
                "Raporu kopyala",
                done.then(|| event(Event::CopyReport)),
                true,
            ))
            .action(footer_button("Kapat", Some(event(Event::Close)), false))
            .width(860.0)
            .max_height(super::MAX_HEIGHT)
            .into()
    }
}

/// Said when each line is taken at its own height (docs/adr/3300): its ends' ellipsoidal heights' mean, the drawing's
/// heights plus the geoid model's N when they are orthometric; a target without a height at the mean.
fn own_height_note(mean: f64, model: Option<&str>) -> String {
    let made = match model {
        Some(m) => format!("kotlar artı “{m}” geoit modelinin ayrımı"),
        None => "kotlar elipsoit yüksekliği".to_owned(),
    };
    format!(
        "Zemin uzunlukları da verildi, her çizgi kendi yüksekliğinde: istasyonun ve hedefin elipsoit yüksekliklerinin ortalaması ({made}, h sütunu); kotu olmayan hedefin çizgisi ortalama elipsoit yüksekliğinde ({} m). Arazide zemindekini ölçün.",
        kentos_interaction::ground::trimmed(mean)
    )
}

const COLUMNS: [Col; 1] = [Col {
    // No axis letter (UR2-017): the hint above names the order in the project's words.
    label: "Aplike edilecek nokta (ad ya da koordinat)",
    unit: None,
    numeric: false,
}];

#[cfg(test)]
mod tests {
    use super::*;

    /// A column pasted from a spreadsheet fills down from the row, adding
    /// rows; the kept rows and the selected points follow the filled ones.
    #[test]
    fn a_pasted_column_fills_down_and_adds_rows() {
        let mut form = Form::default();
        assert_eq!(grid::paste(&mut form, 1, 0, "P1\r\nP2\n\nP3\n"), Some(3));
        assert_eq!(form.rows, ["", "P1", "P2", "P3"]);
        // A single value stays as the field pasted it.
        assert_eq!(grid::paste(&mut form, 0, 0, "P9"), None);
        assert_eq!(form.rows[0], "");
        form.append(vec!["Q1".to_owned()]);
        assert_eq!(form.rows, ["P1", "P2", "P3", "Q1"]);
    }
}
