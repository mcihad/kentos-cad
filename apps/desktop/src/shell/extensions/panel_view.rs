//! The dock's Eklenti tab drawn (docs/adr/8057 §24): the panel shown, its components as KentOS draws them, the open
//! panels' tabs above it; a command's rows as a table, a tree or cards. What the panels hold and what the user does
//! with them are panels.rs's.

use iced::widget::{column, container, row, scrollable};
use iced::{Element, Fill};
use kentos_extensions::ui_panel::Component;
use kentos_ui::label;
use kentos_ui::widget::Form;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::tabs::{Tab, Tabs};
use serde_json::Value;

use super::panels::{OpenPanel, PanelEvent, SCROLLER, number_words};

/// The least and most a split panel's form may be when its sash is dragged (docs/adr/8057 §69).
const SPLIT_LEAST: f32 = 96.0;
const SPLIT_MOST: f32 = 1600.0;
use super::{Event, msg};
use crate::app::{App, Message};
use crate::exchange::words;

/// Rows a table shows a page; its pager goes through the rest (an extension's table may hold
/// tens of thousands of rows, and the 500 it drew before left the others out of reach).
pub(super) const PAGE_ROWS: usize = 200;
/// Cards a card component shows a page (each is a few rows tall), and figures a stats component shows.
pub(super) const SHOWN_CARDS: usize = 100;
/// The letters a card's value may have to stand beside its name; a longer one is a paragraph under it.
const CARD_LINE: usize = 44;
/// A tree's groups drawn and the leaves a group draws; the rest are counted. Its counts are all its rows': it grouped
/// only the first 500 before, and a group past them was counted short.
const TREE_GROUPS: usize = 300;
const TREE_LEAVES: usize = 100;

/// Page `page` of `total` rows, `per` a page: its rows' range and the page, clamped (rows may have become fewer).
fn page_range(total: usize, per: usize, page: usize) -> (usize, usize, usize) {
    let pages = total.div_ceil(per).max(1);
    let page = page.min(pages - 1);
    let start = page * per;
    (start, (start + per).min(total), page)
}

/// A count with a dot every three figures, as Turkish writes it (12.340).
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Under a table or cards with more rows than a page: the rows shown of how many, and the pages before and after.
fn pager<'a>(
    id: &str,
    page: usize,
    start: usize,
    end: usize,
    total: usize,
) -> Element<'a, Message> {
    let to = |page: usize| msg(Event::Panel(PanelEvent::Page(id.to_owned(), page)));
    let range = format!(
        "{}–{} / {}",
        thousands(start + 1),
        thousands(end),
        thousands(total)
    );
    row![
        words::ghost("‹ Önceki", (page > 0).then(|| to(page - 1))),
        container(label::caption(range)).center_x(Fill),
        words::ghost("Sonraki ›", (end < total).then(|| to(page + 1))),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .into()
}

impl App {
    /// The dock's Eklenti tab: the panel shown, its components as KentOS draws them; the open panels' tabs above it
    /// when there are several.
    pub(crate) fn extension_panel_view(&self) -> Element<'_, Message> {
        let Some(p) = self.extensions.panel() else {
            return container(label::muted(
                "Açık eklenti paneli yok: bir eklentinin sekmesindeki panel düğmesiyle açılır.",
            ))
            .padding(12)
            .into();
        };
        let event = |e: PanelEvent| msg(Event::Panel(e));
        // A split panel (docs/adr/8057 §69) knows the height it has: its form takes 3/5 until the sash is dragged.
        let content: Element<'_, Message> = if p.definition.split {
            iced::widget::responsive(move |size| self.panel_content(p, Some(size))).into()
        } else {
            self.panel_content(p, None)
        };
        if self.extensions.panels.len() < 2 {
            return content;
        }
        // Several open: a tab each, as the drawings' (a dot: its command runs, or it answered while another was shown).
        let tabs = Tabs::new(
            self.extensions.panels.iter().map(|p| {
                Tab::new(p.definition.title.as_str()).note(p.running.is_some() || p.unseen)
            }),
            self.extensions.active_panel,
            move |at| event(PanelEvent::Activate(at)),
        )
        .on_close(move |at| event(PanelEvent::Close(at)))
        .on_reorder(move |from, to| event(PanelEvent::Move(from, to)));
        column![tabs, content].into()
    }

    /// The panel shown, without the open panels' tabs: its header, form, run and outputs; split under a sash when
    /// it has `size`, the height it is given (docs/adr/8057 §69).
    fn panel_content<'a>(
        &'a self,
        p: &'a OpenPanel,
        size: Option<iced::Size>,
    ) -> Element<'a, Message> {
        let name = self.extension_name(&p.ext);
        let why = self
            .extensions
            .python_reasons
            .get(&p.ext)
            .and_then(Option::as_deref);
        let event = |e: PanelEvent| msg(Event::Panel(e));
        // Enter in a text or number field presses the panel's primary button, as a form's.
        let enter = p
            .default_button()
            .filter(|_| p.running.is_none() && why.is_none())
            .map(|b| event(PanelEvent::Press(b.to_owned())));
        let (form, tables) = self.panel_form(p, event, enter, why);
        let header = row![
            column![
                label::strong(p.definition.title.clone()),
                label::caption(name)
            ]
            .width(Fill),
            words::ghost(
                "Kapat",
                Some(event(PanelEvent::Close(self.extensions.active_panel))),
            ),
        ]
        .spacing(8);
        // Its buttons wait for the extension's Python: said first, with the way to get it ready (setup.rs).
        let waiting = why.map(|_| {
            let going = self
                .extensions
                .setup
                .as_ref()
                .is_some_and(|s| s.going && s.ext == p.ext);
            let (words, caption) = if going {
                ("Eklenti hazırlanıyor; bitince düğmeleri çalışır.", "Göster")
            } else {
                (
                    "Düğmelerinin çalışması için eklentinin bir kez hazırlanması gerekir.",
                    "Hazırla…",
                )
            };
            kentos_ui::widget::Banner::info(words).action(
                caption,
                msg(Event::Setup(super::setup::SetupEvent::Open(
                    p.ext.clone(),
                    None,
                ))),
            )
        });
        let mut body = column![header]
            .push(waiting)
            .push(form)
            .spacing(12)
            .padding(12)
            .width(Fill);
        // Its button's command running: the button, how far it is from its ctx.progress (moving until it says), and
        // Durdur. A change's command runs without a button.
        if let Some(run) = self
            .extensions
            .runners
            .get(&p.ext)
            .and_then(|r| r.run.as_ref())
            .filter(|run| run.origin.as_ref().is_some_and(|o| o.panel == p.local))
        {
            let button = p.definition.body.iter().find_map(|c| match c {
                Component::Button { id, label, .. } if p.running.as_deref() == Some(id) => {
                    Some(label.as_str())
                }
                _ => None,
            });
            let (share, said) = run.progress.as_ref().map_or((None, None), |progress| {
                let (share, said) = super::runner::progress_words(progress);
                (share, Some(said))
            });
            let text = match (button, said) {
                (Some(button), Some(said)) => format!("{button} · {said}"),
                (Some(button), None) => format!("“{button}” çalışıyor…"),
                (None, Some(said)) => said,
                (None, None) => "Çalışıyor…".to_owned(),
            };
            let stop: Element<'_, Message> = if run.stopping.is_some() {
                label::muted("Durduruluyor…").into()
            } else {
                words::ghost("Durdur", Some(msg(Event::StopRun(p.ext.clone()))))
            };
            body = body.push(
                column![
                    kentos_ui::widget::progress::bar(share).width(Fill),
                    row![container(label::caption(text)).width(Fill), stop]
                        .spacing(8)
                        .align_y(iced::Center),
                ]
                .spacing(6),
            );
        }
        // Split (docs/adr/8057 §69): its run's words and its outputs under a sash, in a scroller of their own; the
        // header and the form above stay in sight as long results scroll.
        let split = size.is_some() && !tables.is_empty();
        let mut outputs = column![].spacing(12).padding(12).width(Fill);
        if let Some((kind, said)) = &p.said {
            let line = words::line(*kind, label::caption(said.clone()));
            if split {
                outputs = outputs.push(line);
            } else {
                body = body.push(line);
            }
        }
        for table in tables {
            if split {
                outputs = outputs.push(table);
            } else {
                body = body.push(table);
            }
        }
        // Its own scroller (the pane's would take the tabs along), as far down as the panel was left.
        let scrolled = scrollable(body)
            .id(iced::widget::Id::new(SCROLLER))
            .on_scroll(move |v| event(PanelEvent::Scrolled(v.absolute_offset().y)));
        if split {
            // Three fifths of the height the panel has until the user drags the sash: the form first.
            let height = p
                .split
                .unwrap_or_else(|| size.map_or(SPLIT_LEAST, |s| s.height * 0.6))
                .clamp(SPLIT_LEAST, SPLIT_MOST);
            column![
                scrolled.height(iced::Length::Fixed(height)),
                kentos_ui::widget::Sash::horizontal(height, move |h| event(PanelEvent::Split(h)))
                    .range(SPLIT_LEAST..=SPLIT_MOST)
                    .on_double_click(event(PanelEvent::SplitReset)),
                scrollable(outputs)
                    .id(iced::widget::Id::new(super::panels::OUTPUTS))
                    .height(Fill)
                    .on_scroll(move |v| event(PanelEvent::ScrolledOutputs(v.absolute_offset().y))),
            ]
            .into()
        } else {
            scrolled.height(Fill).into()
        }
    }

    /// A panel's components as KentOS draws them, for the dock's panel and an extension's dialog alike: its form, and
    /// the views of its rows (tables, trees, cards, figures, charts) to go under it. `event` takes what the user does
    /// to its owner; `enter` is what Enter in a text or number field does; `why` why its buttons do not run.
    pub(super) fn panel_form<'a>(
        &'a self,
        p: &'a OpenPanel,
        event: fn(PanelEvent) -> Message,
        enter: Option<Message>,
        why: Option<&'a str>,
    ) -> (Form<'a, Message>, Vec<Element<'a, Message>>) {
        let mut form = Form::new().label_width(kentos_ui::theme::typography::scaled(110.0));
        let mut tables: Vec<Element<'_, Message>> = Vec::new();
        let field_id = |id: &str| super::panel_session::field_id(&p.ext, &p.local, id);
        // Its tabs (docs/adr/8057 §43): the bar where the first component of a listed tab is; the drawn page's
        // components and those without a tab.
        let tabs = p.tabs();
        let page = p.active_tab(&tabs);
        // A wizard's steps are its tabs: the wizard's own head shows them (dialogs.rs).
        let mut bar = !tabs.is_empty() && !p.steps;
        // Its rows (docs/adr/8057 §55): the drawn components next to each other with the same row, one line of cells.
        let mut rows = super::panel_rows::Rows::default();
        for (at, c) in p.definition.body.iter().enumerate() {
            // One its rule or its code hid is not drawn (panels.rs `shown`, docs/adr/8057 §32–33), nor one in a
            // folded section (`drawn`, §38), nor one on another tab's page (§43).
            let drawn = p.drawn(at, c) && p.on_page(at, page);
            let row = if drawn { p.row_at(at) } else { None };
            if drawn && let Some(ended) = rows.end_unless(row, form.line_count()) {
                form = ended.gather(form);
            }
            if bar && p.tab_at(at).is_some_and(|t| tabs.contains(&t)) {
                if let Some(ended) = rows.end(form.line_count()) {
                    form = ended.gather(form);
                }
                form = form.wide(super::panel_tabs::tab_bar(&tabs, page, event));
                bar = false;
            }
            if !drawn {
                continue;
            }
            rows.go_on(
                row,
                form.line_count(),
                matches!(c, Component::Button { .. }),
            );
            // One its rule or its code turned off is shown faded and takes no keys.
            let usable = p.usable(at, c);
            let on = |_: &str| usable;
            match c {
                // A text the panel's whole width: in the field column it wrapped every few words in a narrow dock.
                // A calculated text shows its calculation's words, its `text` while that gives nothing (docs/adr/8057
                // §35); else its code's words, else its own.
                Component::Text { id, text } => {
                    let text = p
                        .calculated
                        .get(&at)
                        .or_else(|| id.as_ref().and_then(|i| p.words.get(i)))
                        .unwrap_or(text);
                    form = form.wide(label::caption(text.clone()));
                }
                // A line across the form between what it separates (docs/adr/8057 §59).
                Component::Divider { .. } => {
                    form = form.wide(
                        iced::widget::rule::horizontal(1).style(kentos_ui::style::field::hairline),
                    );
                }
                // A section's heading: pressed, what it gathers folds or opens (docs/adr/8057 §38).
                Component::Section { label: words, .. } => {
                    form = form.foldable_section(
                        words.clone(),
                        !p.closed.contains(&at),
                        event(PanelEvent::Section(at)),
                    );
                }
                Component::TextField {
                    id,
                    label: words,
                    placeholder,
                    ..
                } => {
                    let value = p.texts.get(id).map_or("", String::as_str);
                    let mut field =
                        kentos_ui::widget::text_field(placeholder.as_deref().unwrap_or(""), value)
                            .id(field_id(id));
                    if on(id) {
                        let id = id.clone();
                        field = field.on_input(move |t| event(PanelEvent::Text(id.clone(), t)));
                        if let Some(press) = enter.clone() {
                            field = field.on_submit(press);
                        }
                    }
                    form = form.field(words.clone(), field);
                }
                // A file to be read: its path typed, or Seç… for the computer's file window (docs/adr/8057 §41).
                Component::FilePicker {
                    id,
                    label: words,
                    placeholder,
                    save,
                    ..
                } => {
                    let value = p.texts.get(id).map_or("", String::as_str);
                    let hint = if *save {
                        "Kaydedilecek dosyanın yolu"
                    } else {
                        "Dosyanın yolu"
                    };
                    let mut field = kentos_ui::widget::text_field(
                        placeholder.as_deref().unwrap_or(hint),
                        value,
                    )
                    .id(field_id(id));
                    let choose = iced::widget::button(label::body("Seç…"))
                        .style(kentos_ui::style::button::secondary);
                    let pick = on(id).then(|| event(PanelEvent::PickFile(id.clone())));
                    if pick.is_some() {
                        let typing = id.clone();
                        field = field.on_input(move |t| event(PanelEvent::Text(typing.clone(), t)));
                    }
                    let choose = keyed(choose.on_press_maybe(pick.clone()).into(), pick);
                    form = form.field(
                        words.clone(),
                        iced::widget::row![field, choose]
                            .spacing(6)
                            .align_y(iced::Alignment::Center),
                    );
                }
                Component::NumberField {
                    id,
                    label: words,
                    unit,
                    step,
                    ..
                } => {
                    let value = p.texts.get(id).map_or("", String::as_str);
                    // Empty, it says the units it takes (panel_units.rs, docs/adr/8057 §64).
                    let hint = p.units_hint(id);
                    let mut field = kentos_ui::widget::input_field::InputField::new(&hint, value)
                        .id(field_id(id));
                    if on(id) {
                        let id = id.clone();
                        field = field.on_input(move |t| event(PanelEvent::Text(id.clone(), t)));
                        if let Some(press) = enter.clone() {
                            field = field.on_submit(press);
                        }
                    }
                    if let Some(unit) = unit {
                        field = field.suffix(unit.clone());
                    }
                    // Its step: − and + beside it (docs/adr/8057 §59).
                    if step.is_some() {
                        let by = |glyph, sign: i8| {
                            let mut b = iced::widget::button(
                                kentos_ui::icon::icon(glyph)
                                    .size(12.0)
                                    .tone(kentos_ui::icon::Tone::Inherit),
                            )
                            .padding([6, 8])
                            .style(kentos_ui::style::button::secondary);
                            if on(id) {
                                b = b.on_press(event(PanelEvent::Step(id.clone(), sign)));
                            }
                            b
                        };
                        form = form.field(
                            words.clone(),
                            iced::widget::row![
                                field,
                                by(kentos_ui::icon::Icon::Minus, -1),
                                by(kentos_ui::icon::Icon::Plus, 1)
                            ]
                            .spacing(4)
                            .align_y(iced::Alignment::Center),
                        );
                    } else {
                        form = form.field(words.clone(), field);
                    }
                }
                Component::DateField {
                    id,
                    label: words,
                    on_change,
                    ..
                } => {
                    use kentos_ui::attribute::Date;
                    let typed = p.texts.get(id).map_or("", String::as_str);
                    let day = kentos_extensions::ui_panel::typed_date(typed)
                        .and_then(|iso| kentos_extensions::ui_panel::iso_date(&iso))
                        .and_then(|(y, m, d)| Date::new(y as i32, m as u8, d as u8));
                    let (typing, picking) = (id.clone(), id.clone());
                    let mut field =
                        kentos_ui::widget::text_field("GG.AA.YYYY", typed).id(field_id(id));
                    if !on(id) {
                        // Turned off by its code: faded, no keys, no picker.
                        form = form.field(words.clone(), field);
                        continue;
                    }
                    field = field.on_input(move |t| event(PanelEvent::Text(typing.clone(), t)));
                    // Enter applies a typed date when it runs a command on change (a panel may have no button to
                    // press: Parsel kartı's cards came only from the calendar), else presses the primary button.
                    let submit = match on_change {
                        Some(_) => Some(event(PanelEvent::Picked(id.clone(), typed.to_owned()))),
                        None => enter.clone(),
                    };
                    if let Some(message) = submit {
                        field = field.on_submit(message);
                    }
                    let picker =
                        kentos_ui::widget::DatePicker::date(day, move |d: Option<Date>| {
                            event(PanelEvent::Picked(
                                picking.clone(),
                                d.map_or_else(String::new, |d| {
                                    format!("{:02}.{:02}.{:04}", d.day(), d.month(), d.year())
                                }),
                            ))
                        })
                        .anchor(field)
                        .clearable(true)
                        .now(local_now());
                    form = form.field(words.clone(), picker);
                }
                // A time of day: typed (14:30, 14.30, 9:05) or chosen from KentOS's time picker, an hour then minutes.
                Component::TimeField {
                    id,
                    label: words,
                    on_change,
                    ..
                } => {
                    use kentos_ui::attribute::Time;
                    let typed = p.texts.get(id).map_or("", String::as_str);
                    let time = kentos_extensions::ui_panel::typed_time(typed)
                        .and_then(|t| kentos_extensions::ui_panel::iso_time(&t))
                        .and_then(|(h, m)| Time::new(h as u8, m as u8, 0));
                    let (typing, picking) = (id.clone(), id.clone());
                    let mut field = kentos_ui::widget::text_field("SS:DD", typed).id(field_id(id));
                    if !on(id) {
                        // Turned off by its code: faded, no keys, no picker.
                        form = form.field(words.clone(), field);
                        continue;
                    }
                    field = field.on_input(move |t| event(PanelEvent::Text(typing.clone(), t)));
                    // Enter as a date field's.
                    let submit = match on_change {
                        Some(_) => Some(event(PanelEvent::Picked(id.clone(), typed.to_owned()))),
                        None => enter.clone(),
                    };
                    if let Some(message) = submit {
                        field = field.on_submit(message);
                    }
                    let picker =
                        kentos_ui::widget::TimePicker::new(time, move |t: Option<Time>| {
                            event(PanelEvent::Picked(
                                picking.clone(),
                                t.map_or_else(String::new, |t| {
                                    format!("{:02}:{:02}", t.hour(), t.minute())
                                }),
                            ))
                        })
                        .anchor(field)
                        .clearable(true)
                        .now(local_now());
                    form = form.field(words.clone(), picker);
                }
                // A day and a time: typed (15.11.2026 14:30) or chosen from the calendar and the clock side by side.
                Component::DateTimeField {
                    id,
                    label: words,
                    on_change,
                    ..
                } => {
                    use kentos_ui::attribute::{Date, DateTime, Time};
                    let typed = p.texts.get(id).map_or("", String::as_str);
                    let moment = kentos_extensions::ui_panel::typed_date_time(typed)
                        .and_then(|v| kentos_extensions::ui_panel::iso_date_time(&v))
                        .and_then(|((y, mo, d), (h, mi))| {
                            Some(DateTime::new(
                                Date::new(y as i32, mo as u8, d as u8)?,
                                Time::new(h as u8, mi as u8, 0)?,
                            ))
                        });
                    let (typing, picking) = (id.clone(), id.clone());
                    let mut field =
                        kentos_ui::widget::text_field("GG.AA.YYYY SS:DD", typed).id(field_id(id));
                    if !on(id) {
                        // Turned off by its code: faded, no keys, no picker.
                        form = form.field(words.clone(), field);
                        continue;
                    }
                    field = field.on_input(move |t| event(PanelEvent::Text(typing.clone(), t)));
                    let submit = match on_change {
                        Some(_) => Some(event(PanelEvent::Picked(id.clone(), typed.to_owned()))),
                        None => enter.clone(),
                    };
                    if let Some(message) = submit {
                        field = field.on_submit(message);
                    }
                    let picker = kentos_ui::widget::DatePicker::date_time(
                        moment,
                        move |v: Option<DateTime>| {
                            event(PanelEvent::Picked(
                                picking.clone(),
                                v.map_or_else(String::new, |v| {
                                    format!(
                                        "{:02}.{:02}.{:04} {:02}:{:02}",
                                        v.date.day(),
                                        v.date.month(),
                                        v.date.year(),
                                        v.time.hour(),
                                        v.time.minute()
                                    )
                                }),
                            ))
                        },
                    )
                    .anchor(field)
                    .clearable(true)
                    .now(local_now());
                    form = form.field(words.clone(), picker);
                }
                Component::Select {
                    id,
                    label: words,
                    options,
                    ..
                } => {
                    let options = p.options_of(id, options);
                    let at = options
                        .iter()
                        .position(|o| p.choices.get(id) == Some(&o.value));
                    let (id, values): (String, Vec<String>) = (
                        id.clone(),
                        options.iter().map(|o| o.value.clone()).collect(),
                    );
                    let pick = Select::new(
                        options.iter().map(|o| Choice::new(o.label.clone())),
                        at,
                        move |i| event(PanelEvent::Choose(id.clone(), values[i].clone())),
                    );
                    form = form.field(words.clone(), pick);
                }
                // A point typed as `x, y` or picked on the drawing (panel_points.rs, docs/adr/8057 §57).
                Component::PointPicker {
                    id, label: words, ..
                } => {
                    form = form.field(
                        words.clone(),
                        super::panel_points::point_field(p, id, on(id), event, enter.clone()),
                    );
                }
                // A line or an area drawn in the drawing (panel_points.rs, docs/adr/8057 §62).
                Component::ShapePicker {
                    id, label: words, ..
                } => {
                    form = form.field(
                        words.clone(),
                        super::panel_points::shape_field(p, id, on(id), event),
                    );
                }
                // KentOS's chips, each an option that toggles.
                Component::MultiSelect {
                    id,
                    label: words,
                    options,
                    ..
                } => {
                    let chosen = p.multi.get(id);
                    let options = p.options_of(id, options);
                    let chips = kentos_ui::widget::chips::toggles(options.iter().map(|o| {
                        (
                            o.label.clone(),
                            chosen.is_some_and(|c| c.contains(&o.value)),
                            event(PanelEvent::Toggle(id.clone(), o.value.clone())),
                        )
                    }));
                    form = form.field(words.clone(), chips);
                }
                Component::LayerPicker {
                    id,
                    label: words,
                    geometry,
                    ..
                } => {
                    let layers = self.panel_layers(geometry.as_deref());
                    let at = layers
                        .iter()
                        .position(|(l, _)| p.choices.get(id) == Some(l));
                    let (id, ids): (String, Vec<String>) =
                        (id.clone(), layers.iter().map(|(l, _)| l.clone()).collect());
                    let pick = Select::new(
                        layers.into_iter().map(|(_, name)| Choice::new(name)),
                        at,
                        move |i| event(PanelEvent::Choose(id.clone(), ids[i].clone())),
                    );
                    form = form.field(words.clone(), pick);
                }
                Component::FieldPicker {
                    id,
                    label: words,
                    layer,
                    kinds,
                    ..
                } => {
                    let fields = self.panel_fields(p.layer_of(Some(layer)), kinds);
                    let at = fields
                        .iter()
                        .position(|(f, _)| p.choices.get(id) == Some(f));
                    let (id, names): (String, Vec<String>) =
                        (id.clone(), fields.iter().map(|(f, _)| f.clone()).collect());
                    let pick = Select::new(
                        fields.into_iter().map(|(_, words)| Choice::new(words)),
                        at,
                        move |i| event(PanelEvent::Choose(id.clone(), names[i].clone())),
                    );
                    form = form.field(words.clone(), pick);
                }
                Component::FeaturePicker {
                    id, label: words, ..
                } => {
                    // Two lines: beside both buttons the count had no room in a narrow dock and Temizle ran past its
                    // edge (real window, 14 November 2026).
                    let picked = p.picks.get(id).map_or(0, Vec::len);
                    let count: Element<'_, Message> = if picked == 0 {
                        label::muted("Seçilmedi").into()
                    } else {
                        label::caption(format!("{picked} nesne")).into()
                    };
                    let mut line = row![count].spacing(8).align_y(iced::Center);
                    if picked > 0 {
                        let unpick = event(PanelEvent::Unpick(id.clone()));
                        line = line.push(keyed(
                            words::ghost("Temizle", Some(unpick.clone())),
                            Some(unpick),
                        ));
                    }
                    let take = event(PanelEvent::Pick(id.clone()));
                    let cell = column![
                        line,
                        keyed(
                            words::secondary("Seçimi al", Some(take.clone())),
                            Some(take)
                        ),
                    ]
                    .spacing(4);
                    form = form.field(words.clone(), cell);
                }
                Component::Checkbox {
                    id, label: words, ..
                } => {
                    let on = p.checks.get(id).copied().unwrap_or(false);
                    form = form.row(words::check(
                        on,
                        words.clone(),
                        Some(event(PanelEvent::Check(id.clone(), !on))),
                    ));
                }
                Component::Button {
                    id,
                    label: words,
                    primary,
                    ..
                } => {
                    // Its caption stays while it runs: with "…" it broke onto two lines in a narrow dock and the form
                    // jumped (real window, 15 November 2026); the run's line under the form names it.
                    let on = (p.running.is_none() && why.is_none() && on(id))
                        .then(|| event(PanelEvent::Press(id.clone())));
                    let face = if *primary {
                        words::primary(words.clone(), on.clone())
                    } else {
                        words::secondary(words.clone(), on.clone())
                    };
                    form = form.row(keyed(face, on));
                }
                Component::Table {
                    id, label: words, ..
                } => {
                    tables.push(self.panel_table(p, id, words.as_deref()));
                }
                // The attachments of the record a picker holds, KentOS's adding (panel_attachments.rs, §68).
                Component::Attachments {
                    label: words, of, ..
                } => {
                    tables.push(super::panel_attachments::attachments_view(
                        self,
                        p,
                        words.as_deref(),
                        of,
                    ));
                }
                Component::Tree {
                    id,
                    label: words,
                    group,
                    ..
                } => {
                    tables.push(panel_tree(p, id, words.as_deref(), group));
                }
                Component::Stats {
                    id,
                    label: words,
                    title,
                    value,
                    unit,
                    note,
                    ..
                } => {
                    tables.push(panel_stats(
                        p,
                        id,
                        words.as_deref(),
                        [title, value, unit, note].map(|c| c.as_deref()),
                    ));
                }
                Component::Chart {
                    id,
                    label: words,
                    of,
                    ..
                } => {
                    tables.push(self.panel_chart(p, id, words.as_deref(), of.as_deref()));
                }
                // The picture its code gave, under the form with the other views (docs/adr/8057 §40).
                Component::Image {
                    id,
                    label: words,
                    alt,
                    height,
                } => {
                    tables.push(super::panel_image::panel_image(
                        p,
                        id,
                        words.as_deref(),
                        alt.as_deref(),
                        *height,
                    ));
                }
                Component::Card {
                    id,
                    label: words,
                    title,
                    tag,
                    ..
                } => {
                    tables.push(panel_cards(
                        p,
                        id,
                        words.as_deref(),
                        title.as_deref(),
                        tag.as_deref(),
                    ));
                }
            }
            // A field the user must give (`required`, or its `requiredWhen` holding): its star; the words of what was
            // wrong with it, under it.
            if c.is_input() {
                if p.asked(at, c) {
                    form = form.required();
                }
                let wrong = p
                    .invalid
                    .as_ref()
                    .filter(|(at, _)| c.id() == Some(at.as_str()))
                    .map(|(_, why)| why.clone());
                form = form.error(wrong);
            }
        }
        if let Some(ended) = rows.end(form.line_count()) {
            form = ended.gather(form);
        }
        (form, tables)
    }

    /// The open drawing's layers a layer picker offers: none ("—") first, then each layer (groups give their names to
    /// the path) of `geometry`'s type or untyped.
    fn panel_layers(&self, geometry: Option<&str>) -> Vec<(String, String)> {
        fn walk(
            nodes: &[kentos_commands::LayerNode],
            path: &str,
            geometry: Option<&str>,
            out: &mut Vec<(String, String)>,
        ) {
            for n in nodes {
                let name = if path.is_empty() {
                    n.name.clone()
                } else {
                    format!("{path} › {}", n.name)
                };
                if n.kind == kentos_commands::LayerNodeType::Group {
                    walk(&n.children, &name, geometry, out);
                    continue;
                }
                let fits = match (geometry, n.geometry) {
                    (None, _) | (_, None) => true,
                    (Some(want), Some(kind)) => serde_json::to_value(kind)
                        .ok()
                        .and_then(|v| v.as_str().map(|k| k == want))
                        .unwrap_or(false),
                };
                if fits {
                    out.push((n.id.clone(), name));
                }
            }
        }
        let mut out = vec![(String::new(), "—".to_owned())];
        if let Some(doc) = &self.document {
            walk(doc.model.layers().nodes(), "", geometry, &mut out);
        }
        out
    }

    /// The fields a field picker offers: none ("—") first, then the fields of `layer` (of `kinds` when given), each by
    /// its alias and name; only none while no layer is chosen.
    pub(crate) fn panel_fields(
        &self,
        layer: Option<&str>,
        kinds: &[String],
    ) -> Vec<(String, String)> {
        let mut out = vec![(String::new(), "—".to_owned())];
        let node = layer.and_then(|l| self.document.as_ref()?.model.layers().get(l));
        for f in node.into_iter().flat_map(|n| &n.fields) {
            let kind = serde_json::to_value(f.kind).ok();
            if !kinds.is_empty()
                && !kinds
                    .iter()
                    .any(|k| kind.as_ref().and_then(Value::as_str) == Some(k))
            {
                continue;
            }
            let words = match f
                .alias
                .as_deref()
                .filter(|a| !a.trim().is_empty() && *a != f.name)
            {
                Some(alias) => format!("{alias} ({})", f.name),
                None => f.name.clone(),
            };
            out.push((f.name.clone(), words));
        }
        out
    }

    /// A table's rows, a page of [`PAGE_ROWS`] with its pager; empty until its button's command answered.
    fn panel_table<'a>(
        &self,
        p: &'a OpenPanel,
        id: &str,
        words: Option<&'a str>,
    ) -> Element<'a, Message> {
        let Some((columns, rows)) = p.tables.get(id) else {
            return column![
                label::caption(words.unwrap_or("Sonuçlar").to_owned()),
                label::muted(p.waiting_words(id, "listelenir")),
            ]
            .spacing(4)
            .into();
        };
        rows_table(p, id, words, columns, rows, "Satır yok.")
    }
}

/// A panel's button the keyboard presses too (docs/adr/8057 §71): Tab reaches it, Space or Enter presses it, as
/// KentOS's form items take the keyboard (`key_focus`); one that cannot be pressed takes no focus, but one pressed
/// keeps it while its command runs (Tab goes on from it; the real window lost it to the window's start). KentOS's
/// other windows' buttons are not in Tab's round; the panel's are, as nothing else presses a panel's second button.
pub(super) fn keyed<'a>(
    button: Element<'a, Message>,
    press: Option<Message>,
) -> Element<'a, Message> {
    kentos_ui::widget::key_focus(button)
        .on_activate_maybe(press)
        .hold()
        .into()
}

/// Row `row` of component `id` pressed (panel_chosen.rs).
fn press(id: &str, row: usize) -> Message {
    msg(Event::Panel(PanelEvent::Row(id.to_owned(), row)))
}

/// A command's rows as a table, a page of [`PAGE_ROWS`] with its pager; `empty` said when there are none. A row naming
/// an object or a place, or one whose press runs a command, is pressed (panel_chosen.rs).
fn rows_table<'a>(
    p: &OpenPanel,
    id: &str,
    words: Option<&str>,
    columns: &[String],
    rows: &[Value],
    empty: &str,
) -> Element<'a, Message> {
    use kentos_ui::widget::table::{Column as Col, Row, Table};
    // No rows: no columns either (a command's rows name them), so no empty header bar.
    if rows.is_empty() {
        return column![
            label::caption(words.unwrap_or("Sonuçlar").to_owned()),
            label::muted(empty.to_owned()),
        ]
        .spacing(4)
        .into();
    }
    let shown = p.columns_of(id, columns);
    let (start, end, page) =
        page_range(rows.len(), PAGE_ROWS, p.pages.get(id).copied().unwrap_or(0));
    let cells: Vec<Vec<String>> = rows[start..end]
        .iter()
        .map(|row| {
            shown
                .iter()
                .map(|c| cell_words(row.get(c.as_str())))
                .collect()
        })
        .collect();
    let mut table = Table::new(shown.iter().enumerate().map(|(i, c)| {
        let share = column_share(c, cells.iter().map(|row| row[i].as_str()));
        Col::new((*c).clone()).width(iced::Length::FillPortion(share))
    }))
    .empty("Satır yok.");
    let cursor = p.marked(id, rows.len());
    for ((at, row), words) in rows.iter().enumerate().skip(start).zip(cells) {
        let mut line = Row::new(words.into_iter().map(|w| label::caption(w).into()))
            .selected(cursor == Some(at));
        if p.pressable(id, row) {
            line = line.on_press(press(id, at));
        }
        table = table.push(line);
    }
    let table = keyed_rows(p, table.into(), id, rows, cursor, PAGE_ROWS);
    let mut out = column![
        label::caption(words.unwrap_or("Sonuçlar").to_owned()),
        table
    ]
    .spacing(4);
    if rows.len() > PAGE_ROWS {
        out = out.push(pager(id, page, start, end, rows.len()));
    }
    out.into()
}

/// A column's share of its table's width, by the longest words it holds: a short one (a number, a state) leaves the room
/// to the one that is read. None is narrower than its heading, and a long text's grows no further: it wraps.
fn column_share<'a>(heading: &str, cells: impl Iterator<Item = &'a str>) -> u16 {
    const LEAST: usize = 5;
    const MOST: usize = 30;
    // A cell's own margins, in letters.
    const MARGINS: usize = 4;
    let longest = cells.map(|c| c.chars().count()).max().unwrap_or(0);
    (longest.max(heading.chars().count()).clamp(LEAST, MOST) + MARGINS) as u16
}

/// Rows the keyboard walks (docs/adr/8057 §71): the list one stop of Tab's round; ↑ and ↓ move its cursor (the first
/// ↓ takes the first row, the first ↑ the last), the page follows it; Enter or Space presses the cursor's row. A row a
/// stop each would make Tab walk hundreds of them.
fn keyed_rows<'a>(
    p: &OpenPanel,
    list: Element<'a, Message>,
    id: &str,
    rows: &[Value],
    cursor: Option<usize>,
    per_page: usize,
) -> Element<'a, Message> {
    let count = rows.len();
    let id = id.to_owned();
    let pressed = cursor
        .filter(|&c| rows.get(c).is_some_and(|row| p.pressable(&id, row)))
        .map(|c| press(&id, c));
    kentos_ui::widget::key_focus(list)
        .on_activate_maybe(pressed)
        .on_step(move |by| {
            let next = next_row(cursor, by, count)?;
            Some(msg(Event::Panel(PanelEvent::Cursor(
                id.clone(),
                next,
                next / per_page.max(1),
            ))))
        })
        .into()
}

/// The row an arrow takes a cursor to among `count` rows: the first ↓ the first row, the first ↑ the last, then a step
/// at a time, stopping at the ends; none when it does not move.
pub(super) fn next_row(cursor: Option<usize>, by: i32, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let next = match cursor {
        None if by > 0 => 0,
        None => last,
        Some(c) => (c as i64 + i64::from(by)).clamp(0, last as i64) as usize,
    };
    (cursor != Some(next)).then_some(next)
}

/// A row with its place among all the component's rows.
type Placed<'a> = (usize, &'a Value);

/// A cell's words.
fn cell_words(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "—".to_owned(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => if *b { "evet" } else { "hayır" }.to_owned(),
        Some(Value::Number(n)) => n.as_f64().map_or_else(|| n.to_string(), number_words),
        Some(other) => other.to_string(),
    }
}

/// Rows (each with its place among all of them) grouped by a column's words, each group in the order its first row came.
fn group_rows<'a>(rows: &[(usize, &'a Value)], column: &str) -> Vec<(String, Vec<Placed<'a>>)> {
    // Found by a map, not a search of the groups so far: the view groups every frame, and thousands of rows of
    // thousands of values made that a row times the groups.
    let mut out: Vec<(String, Vec<Placed<'a>>)> = Vec::new();
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for row in rows {
        let value = cell_words(row.1.get(column));
        match at.get(&value) {
            Some(&i) => out[i].1.push(*row),
            None => {
                at.insert(value.clone(), out.len());
                out.push((value, vec![*row]));
            }
        }
    }
    out
}

/// A tree's rows grouped by `group`'s columns (KentOS's tree view): each group in the order its first row came, its
/// count beside it, open unless the user closed it; a leaf the row's first other column, pressed as a table's row. Its
/// counts are all its rows'; groups past [`TREE_GROUPS`] and a group's leaves past [`TREE_LEAVES`] are counted, not
/// drawn.
fn panel_tree<'a>(
    p: &'a OpenPanel,
    id: &str,
    words: Option<&'a str>,
    group: &'a [String],
) -> Element<'a, Message> {
    use kentos_ui::widget::tree_view::{Column as Col, Node, TreeView};
    let title = label::caption(words.unwrap_or("Sonuçlar").to_owned());
    let Some((columns, rows)) = p.tables.get(id) else {
        return column![title, label::muted(p.waiting_words(id, "gruplanır")),]
            .spacing(4)
            .into();
    };
    if rows.is_empty() {
        return column![title, label::muted("Satır yok.")].spacing(4).into();
    }
    // A leaf's columns: the rows' own but the grouped ones; the first names the leaf.
    let leaf: Vec<&String> = p
        .columns_of(id, columns)
        .into_iter()
        .filter(|c| !group.contains(c))
        .collect();
    // What names a row takes twice another column's room: it stands inside its groups, and it is what is read first.
    let mut cols = vec![Col::new(group[0].clone()).width(iced::FillPortion(2))];
    cols.extend(
        leaf.iter()
            .skip(1)
            .map(|c| Col::new((*c).clone()).width(iced::FillPortion(1))),
    );
    cols.push(Col::new("Sayı").width(40).align_right());
    let all: Vec<Placed<'a>> = rows.iter().enumerate().collect();
    /// A row of the tree as it is drawn, in order: what Enter and the side arrows do on it (docs/adr/8057 §71); a leaf's
    /// place among all the rows, and whether it is pressed.
    enum Seen {
        Group(String, bool),
        Leaf(usize, bool),
        More,
    }
    #[allow(clippy::too_many_arguments)]
    fn nodes<'a>(
        p: &OpenPanel,
        tree: &str,
        rows: &[Placed<'a>],
        group: &'a [String],
        leaf: &[&'a String],
        depth: usize,
        path: &str,
        folded: &std::collections::BTreeSet<String>,
        cursor: Option<usize>,
        seen: &mut Vec<Seen>,
    ) -> Vec<Node<'a, Message>> {
        if depth == group.len() {
            let more = rows.len().saturating_sub(TREE_LEAVES);
            // The arrows' place marked, else the row pressed last.
            let chosen = p
                .chosen
                .get(tree)
                .map(|c| c.row)
                .filter(|_| cursor.is_none());
            let mut leaves: Vec<Node<'a, Message>> = rows
                .iter()
                .take(TREE_LEAVES)
                .map(|&(place, row)| {
                    let name = leaf
                        .first()
                        .map_or_else(|| "—".to_owned(), |c| cell_words(row.get(c.as_str())));
                    let mut cells: Vec<Element<'a, Message>> = leaf
                        .iter()
                        .skip(1)
                        .map(|c| label::caption(cell_words(row.get(c.as_str()))).into())
                        .collect();
                    cells.push(iced::widget::space::horizontal().width(0).into());
                    let at = seen.len();
                    let pressed = p.pressable(tree, row);
                    seen.push(Seen::Leaf(place, pressed));
                    let mut node = Node::new(name)
                        .cells(cells)
                        .selected(cursor == Some(at) || chosen == Some(place));
                    if pressed {
                        node = node.on_press(press(tree, place));
                    }
                    node
                })
                .collect();
            if more > 0 {
                let at = seen.len();
                seen.push(Seen::More);
                leaves.push(
                    Node::new(format!("… {} daha", thousands(more))).selected(cursor == Some(at)),
                );
            }
            return leaves;
        }
        group_rows(rows, group[depth].as_str())
            .into_iter()
            .take(TREE_GROUPS)
            .map(|(value, members)| {
                let key = format!("{tree}/{path}{value}");
                let open = !folded.contains(&key);
                let mut cells: Vec<Element<'a, Message>> = (1..leaf.len().max(1))
                    .map(|_| iced::widget::space::horizontal().width(0).into())
                    .collect();
                cells.push(label::caption(members.len().to_string()).into());
                let at = seen.len();
                seen.push(Seen::Group(key.clone(), open));
                let mut node = Node::new(value.clone())
                    .folder()
                    .cells(cells)
                    .selected(cursor == Some(at))
                    .expanded(open, msg(Event::Panel(PanelEvent::Fold(key))));
                if open {
                    node = node.extend(nodes(
                        p,
                        tree,
                        &members,
                        group,
                        leaf,
                        depth + 1,
                        &format!("{path}{value}/"),
                        folded,
                        cursor,
                        seen,
                    ));
                }
                node
            })
            .collect()
    }
    let cursor = p.cursor.get(id).copied();
    let mut seen = Vec::new();
    let tree = TreeView::new(cols).header(leaf.len() > 1).extend(nodes(
        p, id, &all, group, &leaf, 0, "", &p.folded, cursor, &mut seen,
    ));
    // One Tab stop (docs/adr/8057 §71): ↑↓ move among the rows as drawn, from the row pressed last when the arrows have
    // not moved yet; Enter presses a leaf or opens and closes a group, → opens a closed group and ← closes an open one.
    let count = seen.len();
    let cursor = cursor.filter(|&c| c < count).or_else(|| {
        let row = p.chosen.get(id)?.row;
        seen.iter()
            .position(|s| matches!(s, Seen::Leaf(place, _) if *place == row))
    });
    let here = cursor.and_then(|c| seen.into_iter().nth(c));
    let enter = match &here {
        Some(Seen::Group(key, _)) => Some(msg(Event::Panel(PanelEvent::Fold(key.clone())))),
        Some(Seen::Leaf(place, true)) => Some(press(id, *place)),
        _ => None,
    };
    let group_here = match here {
        Some(Seen::Group(key, open)) => Some((key, open)),
        _ => None,
    };
    let owner = id.to_owned();
    let tree = kentos_ui::widget::key_focus(tree)
        .on_activate_maybe(enter)
        .on_step(move |by| {
            let next = next_row(cursor, by, count)?;
            Some(msg(Event::Panel(PanelEvent::Cursor(
                owner.clone(),
                next,
                0,
            ))))
        })
        .on_side(move |side| {
            let (key, open) = group_here.as_ref()?;
            ((side < 0) == *open).then(|| msg(Event::Panel(PanelEvent::Fold(key.clone()))))
        });
    let mut out = column![title, tree].spacing(4);
    let groups = group_rows(&all, group[0].as_str()).len();
    if groups > TREE_GROUPS {
        out = out.push(label::muted(format!(
            "… {} grup daha",
            thousands(groups - TREE_GROUPS)
        )));
    }
    out.into()
}

/// A card component's rows, a card each, a page of [`SHOWN_CARDS`] (KentOS's info card, on the card surface):
/// `title`'s column heads it (none: the first column), `tag`'s beside it, the other columns under it by name, a
/// number in figures, a value longer than [`CARD_LINE`] a paragraph of its own under its name; a card is pressed as a
/// table's row.
fn panel_cards<'a>(
    p: &'a OpenPanel,
    id: &str,
    words: Option<&'a str>,
    title: Option<&'a str>,
    tag: Option<&'a str>,
) -> Element<'a, Message> {
    use iced::widget::button;
    use iced::widget::text::Wrapping;
    use kentos_ui::style;
    use kentos_ui::widget::InfoCard;
    let heading = label::caption(words.unwrap_or("Sonuçlar").to_owned());
    let Some((columns, rows)) = p.tables.get(id) else {
        return column![
            heading,
            label::muted(p.waiting_words(id, "kart kart listelenir")),
        ]
        .spacing(4)
        .into();
    };
    if rows.is_empty() {
        return column![heading, label::muted("Kart yok.")]
            .spacing(4)
            .into();
    }
    let shown: Vec<&str> = p
        .columns_of(id, columns)
        .into_iter()
        .map(String::as_str)
        .collect();
    let head = title.or_else(|| shown.first().copied());
    let lines: Vec<&str> = shown
        .iter()
        .copied()
        .filter(|c| Some(*c) != head && Some(*c) != tag)
        .collect();
    let mut cards = column![].spacing(6);
    let (start, end, page) = page_range(
        rows.len(),
        SHOWN_CARDS,
        p.pages.get(id).copied().unwrap_or(0),
    );
    let cursor = p.marked(id, rows.len());
    for (at, row) in rows.iter().enumerate().take(end).skip(start) {
        let name = head.map_or_else(|| "—".to_owned(), |c| cell_words(row.get(c)));
        // As wide as the panel, every card the same.
        let mut card = InfoCard::new(label::strong(name).wrapping(Wrapping::WordOrGlyph))
            .min_width(f32::INFINITY);
        if let Some(tag) = tag {
            card =
                card.tag(label::caption(cell_words(row.get(tag))).wrapping(Wrapping::WordOrGlyph));
        }
        if !lines.is_empty() {
            card = card.body(card_lines(&lines, row));
        }
        let inside = container(card).padding([8, 10]).width(Fill);
        cards = cards.push(if p.pressable(id, row) {
            Element::from(
                button(inside)
                    .on_press(press(id, at))
                    .padding(0)
                    .width(Fill)
                    .style(style::button::card(cursor == Some(at))),
            )
        } else {
            inside.style(style::container::bordered).into()
        });
    }
    let mut out = column![
        heading,
        keyed_rows(p, cards.into(), id, rows, cursor, SHOWN_CARDS)
    ]
    .spacing(6);
    if rows.len() > SHOWN_CARDS {
        out = out.push(pager(id, page, start, end, rows.len()));
    }
    out.into()
}

/// A card's lines in their order: a short value beside its name, those together a table of two columns; a long one a
/// paragraph under its name, from the left. A regulation's article set to the right in half a panel could not be read.
fn card_lines<'a>(lines: &[&'a str], row: &'a Value) -> Element<'a, Message> {
    use iced::widget::text::Wrapping;
    use kentos_ui::theme::typography;
    use kentos_ui::widget::Pairs;
    let size = typography::caption();
    let pairs = || {
        Pairs::new()
            .spacing_x(12.0)
            .spacing_y(2.0)
            .align_values(iced::Right)
    };
    let mut out = column![].spacing(4).width(Fill);
    let mut short = pairs();
    for name in lines {
        let value = row.get(*name);
        let words = cell_words(value);
        let title = label::caption((*name).to_owned()).wrapping(Wrapping::None);
        if words.chars().count() <= CARD_LINE && !words.contains('\n') {
            let text = if value.is_some_and(Value::is_number) {
                label::mono(words)
            } else {
                label::body(words)
            };
            short = short.push(
                title,
                text.size(size)
                    .align_x(iced::Right)
                    .wrapping(Wrapping::WordOrGlyph),
            );
            continue;
        }
        if !short.is_empty() {
            out = out.push(std::mem::replace(&mut short, pairs()));
        }
        out = out.push(
            column![
                title,
                label::body(words)
                    .size(size)
                    .width(Fill)
                    .wrapping(Wrapping::WordOrGlyph)
            ]
            .spacing(1),
        );
    }
    if !short.is_empty() {
        out = out.push(short);
    }
    out.into()
}

/// A stats component's rows, a figure each (KentOS's stat card), side by side as the panel's width allows: `columns`
/// names its title (none: the first column), its figure (none: the second), its unit and its note; a figure is pressed
/// as a table's row. The first [`SHOWN_CARDS`].
fn panel_stats<'a>(
    p: &'a OpenPanel,
    id: &str,
    words: Option<&'a str>,
    columns: [Option<&'a str>; 4],
) -> Element<'a, Message> {
    use kentos_ui::widget::StatCard;
    let heading = label::caption(words.unwrap_or("Sonuçlar").to_owned());
    let Some((names, rows)) = p.tables.get(id) else {
        return column![
            heading,
            label::muted(p.waiting_words(id, "gösterge kartı olur"))
        ]
        .spacing(4)
        .into();
    };
    if rows.is_empty() {
        return column![heading, label::muted("Gösterge yok.")]
            .spacing(4)
            .into();
    }
    let shown: Vec<&str> = p
        .columns_of(id, names)
        .into_iter()
        .map(String::as_str)
        .collect();
    let [title, value, unit, note] = columns;
    let title = title.or_else(|| shown.first().copied());
    let value = value.or_else(|| shown.get(1).copied());
    // A cell the row gives: a unit or a note it leaves out is not written as "—".
    let given = |row: &'a Value, column: Option<&str>| {
        column
            .and_then(|c| row.get(c))
            .filter(|v| !v.is_null())
            .map(|v| cell_words(Some(v)))
    };
    let mut tiles = iced::widget::Row::new().spacing(8);
    let shown_rows = rows.len().min(SHOWN_CARDS);
    let cursor = p.marked(id, shown_rows);
    for (at, row) in rows.iter().take(SHOWN_CARDS).enumerate() {
        let mut card = StatCard::new(
            given(row, title).unwrap_or_else(|| "—".to_owned()),
            given(row, value).unwrap_or_else(|| "—".to_owned()),
        )
        // Two side by side in a side panel of 300 px (at 132 one card took each line, real window).
        .width(iced::Length::Fixed(kentos_ui::theme::typography::scaled(
            124.0,
        )));
        if let Some(unit) = given(row, unit) {
            card = card.unit(unit);
        }
        if let Some(note) = given(row, note) {
            card = card.note(note);
        }
        if p.pressable(id, row) {
            card = card.on_press(press(id, at));
        }
        tiles = tiles.push(card.selected(cursor == Some(at)));
    }
    // One Tab stop (docs/adr/8057 §71): the arrows move among the cards, Enter presses the card.
    let tiles = keyed_rows(
        p,
        tiles.wrap().vertical_spacing(8).into(),
        id,
        &rows[..shown_rows],
        cursor,
        SHOWN_CARDS,
    );
    column![heading, tiles].spacing(6).into()
}

/// Now as this computer's clock has it: the pickers' today and Şimdi (the forms' too).
fn local_now() -> kentos_ui::attribute::DateTime {
    kentos_ui::attribute::DateTime::now(crate::local_time::offset_minutes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A split panel (docs/adr/8057 §69): its view is drawn with the sash; the sash dragged keeps the form's height,
    /// double-clicked lets it go; its outputs' scroll is its own.
    #[test]
    fn a_split_panels_sash_keeps_the_forms_height() {
        use kentos_extensions::ui_panel;
        let value = json!({ "format": ui_panel::FORMAT, "schemaVersion": ui_panel::VERSION, "title": "Ara",
            "split": true,
            "body": [
                { "type": "textField", "id": "q", "label": "Ara" },
                { "type": "table", "id": "sonuc", "label": "Sonuç" }
            ] });
        let mut app = crate::files_testing::app_with_drawing();
        app.extensions.panels.push(OpenPanel::new(
            "tr.ornek.deneme",
            "ara",
            ui_panel::read(&value).expect("a panel"),
        ));
        let _ = app.extension_panel_view();
        let _ = app.ext_panel_event(PanelEvent::Split(240.0));
        let _ = app.ext_panel_event(PanelEvent::ScrolledOutputs(30.0));
        assert_eq!(
            (
                app.extensions.panels[0].split,
                app.extensions.panels[0].out_scroll
            ),
            (Some(240.0), 30.0)
        );
        let _ = app.extension_panel_view();
        let _ = app.ext_panel_event(PanelEvent::SplitReset);
        assert_eq!(app.extensions.panels[0].split, None);
    }

    /// Paging: a page's rows and the page clamped when the rows became fewer; counts written
    /// as Turkish writes them.
    #[test]
    fn a_columns_width_follows_what_it_holds() {
        let share = |heading, cells: &[&'static str]| column_share(heading, cells.iter().copied());
        let number = share("Madde", &["1", "12"]);
        let words = share(
            "Kural",
            &["Yan bahçe mesafesi (4 kata kadar): en az 3,50 m"],
        );
        assert!(words > 3 * number, "{words} {number}");
        assert_eq!(number, share("Madde", &[]), "its heading is always read");
        assert_eq!(
            words,
            share("Kural", &["x".repeat(400).leak()]),
            "a long text wraps"
        );
    }

    #[test]
    fn pages_go_through_every_row_and_counts_read_as_turkish() {
        assert_eq!(page_range(1234, 200, 0), (0, 200, 0));
        assert_eq!(
            page_range(1234, 200, 6),
            (1200, 1234, 6),
            "the last page, short"
        );
        assert_eq!(
            page_range(1234, 200, 99),
            (1200, 1234, 6),
            "past the end: the last"
        );
        assert_eq!(page_range(0, 200, 3), (0, 0, 0));
        assert_eq!(
            [0, 999, 1000, 12_340, 1_234_567].map(thousands),
            ["0", "999", "1.000", "12.340", "1.234.567"]
        );
    }

    /// A tree counts all its rows, not the first ones drawn: 700 rows of 7 values, each 100.
    #[test]
    fn a_trees_counts_are_all_its_rows() {
        let rows: Vec<Value> = (0..700)
            .map(|i| json!({ "uid": format!("u{i}"), "Değer": format!("{}", i % 7), "Nesne": i }))
            .collect();
        let refs: Vec<Placed<'_>> = rows.iter().enumerate().collect();
        let groups = group_rows(&refs, "Değer");
        assert_eq!(groups.len(), 7);
        assert!(
            groups.iter().all(|(_, m)| m.len() == 100),
            "{:?}",
            groups.iter().map(|(v, m)| (v, m.len())).collect::<Vec<_>>()
        );
    }

    /// The pager moves a table's page; new rows from a command show from their first page.
    #[test]
    fn a_tables_pager_moves_and_new_rows_start_at_its_first_page() {
        use super::super::panels::{OpenPanel, PanelEvent, PanelOrigin};
        let value = json!({
            "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Liste",
            "body": [
                { "type": "button", "id": "ara", "label": "Ara", "command": "ara", "table": "liste" },
                { "type": "table", "id": "liste" },
                { "type": "card", "id": "kartlar" }
            ]
        });
        let mut app = crate::files_testing::app_with_drawing();
        let definition = kentos_extensions::ui_panel::read(&value).expect("a panel");
        let mut panel = OpenPanel::new("tr.ornek.deneme", "liste", definition);
        let rows: Vec<Value> = (0..1234).map(|i| json!({ "no": i })).collect();
        panel
            .tables
            .insert("liste".into(), (vec!["no".into()], rows.clone()));
        panel
            .tables
            .insert("kartlar".into(), (vec!["no".into()], rows));
        app.extensions.panels.push(panel);
        let _ = app.extension_panel_view();
        let _ = app.ext_panel_event(PanelEvent::Page("liste".into(), 6));
        let _ = app.ext_panel_event(PanelEvent::Page("kartlar".into(), 12));
        assert_eq!(app.extensions.panels[0].pages["liste"], 6);
        let _ = app.extension_panel_view();
        let origin = PanelOrigin {
            ext: "tr.ornek.deneme".into(),
            panel: "liste".into(),
            button: "ara".into(),
            table: Some("liste".into()),
            instance: app.extensions.panels[0].instance,
        };
        app.extensions.panels[0].running = Some("ara".into());
        app.ext_panel_answer(
            &origin,
            Ok(json!({ "rows": [{ "no": 1 }], "columns": ["no"] })),
        );
        let panel = &app.extensions.panels[0];
        assert!(
            !panel.pages.contains_key("liste"),
            "its new rows from their first page"
        );
        assert_eq!(panel.pages["kartlar"], 12, "another component's page stays");
    }

    #[test]
    fn a_trees_groups_keep_the_order_of_their_first_row_and_count_them() {
        let rows = [
            json!({ "uid": "a", "Değer": "102", "Nesne": "parsel=1" }),
            json!({ "uid": "b", "Değer": "101", "Nesne": "parsel=1" }),
            json!({ "uid": "c", "Değer": "102", "Nesne": "parsel=2" }),
            json!({ "uid": "d", "Nesne": "parsel=3" }),
        ];
        let refs: Vec<Placed<'_>> = rows.iter().enumerate().collect();
        let groups = group_rows(&refs, "Değer");
        let summary: Vec<(&str, usize)> =
            groups.iter().map(|(v, m)| (v.as_str(), m.len())).collect();
        assert_eq!(
            summary,
            [("102", 2), ("101", 1), ("—", 1)],
            "no value: its own group"
        );
        // A tree's group closed and opened again.
        let value = json!({
            "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Ağaç",
            "body": [
                { "type": "button", "id": "say", "label": "Say", "command": "deger-say" },
                { "type": "tree", "id": "agac", "group": ["Değer"] }
            ]
        });
        let p = OpenPanel::new("x", "y", kentos_extensions::ui_panel::read(&value).unwrap());
        assert_eq!(
            p.table_of(None).as_deref(),
            Some("agac"),
            "a button's rows go to the tree"
        );
    }
}
