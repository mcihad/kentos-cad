//! Form controls of the windows' property forms: a row is a label over its control, a hint under it; two rows may
//! stand side by side. Numbers and texts are typed as text and each keystroke reports the value it gives; the text is
//! kept as typed by the window while it differs from the value.

use iced::widget::{Id, button, column, container, row, text_input};
use iced::{Center, Element, Fill};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::tree_view::{Check, check_box};
use kentos_ui::widget::{Choice as SelectChoice, Select};

/// A select's choices: the value written and the name shown.
pub type Choice = (&'static str, &'static str);

/// A label line's height at the default text size: the label and, after it, the ƒ switch. Every label line has it,
/// so the controls of two fields side by side start on one line whether or not one of them has ƒ.
const LABEL_LINE: f32 = 18.0;
/// The room a unit takes after a number (mm, °, %, adet): numbers under one another line up whatever their unit.
const UNIT_SLOT: f32 = 28.0;

/// A labelled row: the label on top, the control below and a hint under it (`row`).
pub fn labelled<'a, M: 'a>(
    label: impl Into<String>,
    control: impl Into<Element<'a, M>>,
    hint: Option<&str>,
) -> Element<'a, M> {
    labelled_with(label, control, hint, None)
}

/// A labelled row with a switch right after its label (the ƒ of a value that may come from each object's data):
/// it reads with its own label, not with the field beside it, and the control keeps the column's whole width, so
/// the fields beside and under it line up.
pub fn labelled_with<'a, M: 'a>(
    label: impl Into<String>,
    control: impl Into<Element<'a, M>>,
    hint: Option<&str>,
    tail: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let mut head = row![label::caption(label.into()).style(style::text::muted)]
        .spacing(6)
        .align_y(Center)
        .height(typography::scaled(LABEL_LINE));
    if let Some(t) = tail {
        head = head.push(t);
    }
    let mut parts = column![head, control.into()].spacing(4).width(Fill);
    if let Some(h) = hint {
        parts = parts.push(self::hint(h));
    }
    parts.into()
}

/// Two controls side by side, sharing the width (`pair`).
pub fn pair<'a, M: 'a>(
    a: impl Into<Element<'a, M>>,
    b: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    row![
        container(a.into()).width(Fill),
        container(b.into()).width(Fill)
    ]
    .spacing(8)
    .into()
}

/// A hint under a control, small and muted (`sdf__hint`).
pub fn hint<'a, M: 'a>(text: &str) -> Element<'a, M> {
    label::caption(text.to_owned())
        .size(typography::caption() - 1.0)
        .style(style::text::muted)
        .into()
}

/// A group's title (Genel, Dalga).
pub fn group_title<'a, M: 'a>(text: &str) -> Element<'a, M> {
    label::caption(text.to_owned())
        .font(typography::ui_strong())
        .style(style::text::muted)
        .into()
}

/// A text field in the forms' look: `id` lets the window give it the
/// keyboard and find it; `invalid` marks what does not read as a value.
pub fn input<'a, M: Clone + 'a>(
    id: Option<Id>,
    placeholder: &str,
    value: &str,
    mono: bool,
    invalid: bool,
) -> text_input::TextInput<'a, M> {
    let mut field = kentos_ui::widget::text_field(placeholder, value)
        .font(if mono {
            typography::mono()
        } else {
            typography::ui()
        })
        .style(style::field::validated(invalid))
        .width(Fill);
    if let Some(id) = id {
        field = field.id(id);
    }
    field
}

/// A unit after a field (mm, °, %, adet).
fn unit<'a, M: 'a>(text: &str) -> Element<'a, M> {
    label::caption(text.to_owned())
        .style(style::text::muted)
        .into()
}

/// A number field and its unit (`numberInput`): what is typed goes to
/// `on_input`; Enter to `on_submit` (the value's own text comes back).
pub fn number<'a, M: Clone + 'a>(
    id: Id,
    text: &str,
    unit_text: Option<&str>,
    invalid: bool,
    on_input: impl Fn(String) -> M + 'a,
    on_submit: M,
) -> Element<'a, M> {
    let field = input(Some(id), "", text, false, invalid)
        .on_input(on_input)
        .on_submit(on_submit);
    match unit_text {
        Some(u) => row![
            field,
            container(unit(u)).width(typography::scaled(UNIT_SLOT))
        ]
        .spacing(6)
        .align_y(Center)
        .into(),
        None => field.into(),
    }
}

/// A plain text field (`textInput`).
pub fn text<'a, M: Clone + 'a>(
    id: Id,
    value: &str,
    placeholder: &str,
    mono: bool,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M> {
    input(Some(id), placeholder, value, mono, false)
        .on_input(on_input)
        .into()
}

/// A drop-down of choices (`select`): the value's choice is shown, the
/// first one when the value is none of them.
pub fn select<'a, M: Clone + 'a>(
    choices: &[Choice],
    value: &str,
    on_select: impl Fn(&'static str) -> M + 'a,
) -> Element<'a, M> {
    let values: Vec<&'static str> = choices.iter().map(|(v, _)| *v).collect();
    let chosen = values.iter().position(|v| *v == value).or(Some(0));
    Select::new(
        choices.iter().map(|(_, l)| SelectChoice::new(*l)),
        chosen,
        move |i| on_select(values.get(i).copied().unwrap_or_default()),
    )
    .into()
}

/// A drop-down of choices made at run time (the library's drawings): the
/// value's choice is shown, the first one when the value is none of them.
pub fn select_owned<'a, M: Clone + 'a>(
    choices: Vec<(String, String)>,
    value: &str,
    on_select: impl Fn(String) -> M + 'a,
) -> Element<'a, M> {
    let chosen = choices.iter().position(|(v, _)| v == value).or(Some(0));
    let values: Vec<String> = choices.iter().map(|(v, _)| v.clone()).collect();
    Select::new(
        choices.into_iter().map(|(_, l)| SelectChoice::new(l)),
        chosen,
        move |i| on_select(values.get(i).cloned().unwrap_or_default()),
    )
    .into()
}

/// A check box with its words, the words pressable too (`checkbox`).
pub fn check<'a, M: Clone + 'a>(
    state: Check,
    words: impl Into<String>,
    on_toggle: Option<M>,
) -> Element<'a, M> {
    let face = row![
        check_box(state, on_toggle.clone()),
        label::body(words.into())
    ]
    .spacing(8)
    .align_y(Center);
    button(face)
        .on_press_maybe(on_toggle)
        .padding([3, 0])
        .style(style::button::ghost)
        .into()
}
