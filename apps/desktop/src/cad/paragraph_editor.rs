//! The paragraph editor over the drawing (docs/adr/0182 §4; the web's
//! `ui/shell/ParagraphEditor.ts`), for two things:
//!
//! - Çok satırlı yazı: the tool asks for it at the box
//!   (`ViewChange::Paragraph`); Tamam gives the text and its letter formats
//!   back (`Tool::paragraph_typed`), Vazgeç drops them;
//! - a double click on a multi-line text (a line break, a box, a spacing or
//!   letter formats), no command running, edits it in place, its drawn text
//!   hidden meanwhile; Tamam writes it as Öznitelikler does
//!   (`cad.entities.edit`, the step “Değiştir”).
//!
//! Enter starts a new line, Command/Ctrl+Enter or Tamam keeps the text, Esc or
//! Vazgeç drops it. Above the text: Kalın, Eğik, Altı çizili, Üst simge and
//! Alt simge over the chosen letters (none chosen: the word at the cursor),
//! Renk ▾ and Simge ▾. The editor shows the bold, italic and coloured
//! letters; the drawing shows the text as it will be, lines, box and all.

use std::cell::RefCell;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use unicode_segmentation::UnicodeSegmentation;

use iced::advanced::text::Highlighter;
use iced::advanced::text::highlighter::Format;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::widget::text_editor::{self, Action, Binding, Content, Edit, KeyPress};
use iced::widget::{button, column, container, pin, row, text_editor as editor};
use iced::{Center, Color, Element, Fill, Font, Length, Padding, Task, Theme};
use kentos_commands::{Entity, TextAlign, TextEntity};
use kentos_domain::Slot;
use kentos_geometry_core::entity::TextPlace;
use kentos_geometry_core::store::labels::paragraph_records;
use kentos_geometry_core::text::paragraph::{
    LIST_INDENT, ListKind, Run, Toggle, list_lines, retext, toggle,
};
use kentos_interaction::{ParagraphField, Vec2};
use kentos_native_application::geometry::{contract_runs, core_face, core_runs, drawing_font};
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{Tip, tip};
use kentos_ui::{label, style};

use crate::app::{App, Message};

/// The editor's widget id: focused when it opens.
pub const ID: &str = "cizim-paragraf";
static NEXT_PREVIEW: AtomicU64 = AtomicU64::new(1);

/// What Simge ▾ puts at the cursor.
pub const SYMBOLS: [(char, &str); 9] = [
    ('°', "Derece"),
    ('±', "Artı eksi"),
    ('⌀', "Çap"),
    ('²', "Kare"),
    ('³', "Küp"),
    ('‰', "Binde"),
    ('×', "Çarpı"),
    ('≤', "Küçük eşit"),
    ('≥', "Büyük eşit"),
];

/// The open menu above the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Color,
    Symbol,
    /// Liste ▾ (docs/adr/0324 §3).
    List,
}

/// An open editor.
#[derive(Debug)]
pub struct Open {
    /// Where the text stands and how it looks.
    pub p: Vec2,
    pub align: Option<TextAlign>,
    pub height: f64,
    pub rotation: f64,
    pub width_factor: Option<f64>,
    pub box_width: Option<f64>,
    pub line_spacing: Option<f64>,
    pub mask: bool,
    /// Its style and face (docs/adr/0183 §2): the letters are measured and drawn in them.
    pub face: kentos_commands::TextFace,
    pub content: Content,
    /// The content's text as last seen, and its letters' formats.
    pub text: String,
    pub runs: Vec<Run>,
    /// Its indents, tabs and columns (docs/adr/0324): the preview lays it out with them; the text keeps its own.
    pub flow: Option<Box<kentos_geometry_core::text::paragraph::Flow>>,
    /// Preserve the actual curved baseline in the scene preview.
    pub path: Option<kentos_geometry_core::text::along::Curve>,
    /// The text being edited; none for Çok satırlı yazı's new text.
    pub editing: Option<Slot>,
    pub menu: Option<Menu>,
    apply_error: Option<String>,
    source: Option<(u64, kentos_domain::Uuid, String)>,
    preview_id: u64,
    preview_revision: u64,
    preview_cache: RefCell<Option<(u64, kentos_commands::DrawingFont, crate::labels::Preview)>>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Edit(Action),
    /// The letters `start..end` chosen (the traces' and tests' way to select).
    Select(usize, usize),
    Format(Toggle),
    Symbol(char),
    /// The chosen lines (the cursor's) made a list of a kind, or their marks taken away (docs/adr/0324 §3).
    List(ListKind),
    Menu(Option<Menu>),
    /// An explicit draft choice; the document changes only on Keep.
    Layout(Option<kentos_geometry_core::text::paragraph::Engine>),
    Keep,
    Drop,
}

/// Whether a text is laid out in lines (docs/adr/0182): a line break, a box,
/// a line spacing or letter formats.
pub fn is_paragraph(t: &TextEntity) -> bool {
    t.text.contains('\n') || !t.paragraph.is_plain()
}

/// The letter (Unicode scalar value) a line and byte column of the text is at.
fn letter_at(text: &str, line: usize, column: usize) -> usize {
    let mut letters = 0;
    for (i, l) in text.split('\n').enumerate() {
        if i == line {
            let column = column.min(l.len());
            let column = (0..=column)
                .rev()
                .find(|&c| l.is_char_boundary(c))
                .unwrap_or(0);
            return letters + l[..column].chars().count();
        }
        letters += l.chars().count() + 1;
    }
    letters.saturating_sub(1)
}

/// Where letter `letter` of the text is: its line and byte column.
fn position_of(text: &str, letter: usize) -> text_editor::Position {
    let mut left = letter;
    for (line, l) in text.split('\n').enumerate() {
        let n = l.chars().count();
        if left <= n {
            let column = l.char_indices().nth(left).map_or(l.len(), |(b, _)| b);
            return text_editor::Position { line, column };
        }
        left -= n + 1;
    }
    let lines: Vec<&str> = text.split('\n').collect();
    text_editor::Position {
        line: lines.len().saturating_sub(1),
        column: lines.last().map_or(0, |l| l.len()),
    }
}

/// Delete a visible character, including its accents/joiners. The underlying
/// editor backspaces one scalar; our stored run/field offsets still use scalars.
fn perform_edit(content: &mut Content, action: Action) {
    if matches!(action, Action::Edit(Edit::Backspace | Edit::Delete)) {
        let text = content.text();
        let cursor = content.cursor();
        let byte_at = |p: text_editor::Position| {
            let scalar = letter_at(&text, p.line, p.column);
            text.char_indices()
                .nth(scalar)
                .map_or(text.len(), |(b, _)| b)
        };
        let at = byte_at(cursor.position);
        let other = cursor.selection.map_or(at, byte_at);
        let (low, high) = (at.min(other), at.max(other));
        let backwards = matches!(action, Action::Edit(Edit::Backspace));
        let mut span: Option<Range<usize>> = None;
        for (start, cluster) in text.grapheme_indices(true) {
            let end = start + cluster.len();
            let chosen = if low < high {
                start < high && end > low
            } else if backwards {
                start < at && end >= at
            } else {
                start <= at && end > at
            };
            if chosen {
                match &mut span {
                    Some(span) => span.end = end,
                    None => span = Some(start..end),
                }
            }
        }
        if let Some(span) = span {
            content.move_to(text_editor::Cursor {
                position: position_of(&text, text[..span.end].chars().count()),
                selection: Some(position_of(&text, text[..span.start].chars().count())),
            });
        }
    }
    content.perform(action);
}

/// The letters the cursor chooses, `start..end`: the selection, or the word
/// at the cursor (letters that are not white space), or none.
fn chosen(open: &Open) -> Option<(usize, usize)> {
    let c = open.content.cursor();
    let at = letter_at(&open.text, c.position.line, c.position.column);
    if let Some(s) = c.selection {
        let other = letter_at(&open.text, s.line, s.column);
        let (a, b) = (at.min(other), at.max(other));
        return (a < b).then_some((a, b));
    }
    let letters: Vec<char> = open.text.chars().collect();
    let word = |i: usize| letters.get(i).is_some_and(|c| !c.is_whitespace());
    let mut a = at;
    while a > 0 && word(a - 1) {
        a -= 1;
    }
    let mut b = at;
    while word(b) {
        b += 1;
    }
    (a < b).then_some((a, b))
}

/// One line's looks: its byte ranges and how each is drawn.
type LineLooks = Vec<(Range<usize>, Look)>;

/// The editor's look of the letters by line, in bytes: bold and italic in
/// the drawing's face, a run's own colour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Looks(Arc<Vec<LineLooks>>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    font: Option<Font>,
    color: Option<Color>,
}

impl Looks {
    fn of(text: &str, runs: &[Run], face: kentos_commands::DrawingFont, theme: &Theme) -> Looks {
        let palette = crate::viewport::palette(crate::viewport::Canvas::Slate);
        let mut lines: Vec<LineLooks> = Vec::new();
        let mut letter = 0usize;
        for l in text.split('\n') {
            let mut spans = Vec::new();
            for (byte, ch) in l.char_indices() {
                if let Some(r) = runs
                    .iter()
                    .find(|r| (r.start as usize) <= letter && letter < r.end as usize)
                {
                    let font = (r.bold || r.italic).then(|| {
                        crate::drawing_fonts::font(face, if r.bold { 600 } else { 400 }, r.italic)
                    });
                    let color = r.color.as_deref().map(|name| match name {
                        "ink" => Tokens::of(theme).text,
                        _ => palette.resolve(name).map_or(Tokens::of(theme).text, |c| {
                            Color::from_rgba8(c.0[0], c.0[1], c.0[2], 1.0)
                        }),
                    });
                    spans.push((byte..byte + ch.len_utf8(), Look { font, color }));
                }
                letter += 1;
            }
            letter += 1;
            lines.push(spans);
        }
        Looks(Arc::new(lines))
    }
}

/// The text editor's highlighter over [`Looks`].
pub struct Painter {
    looks: Looks,
    current: usize,
}

impl Highlighter for Painter {
    type Settings = Looks;
    type Highlight = Look;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Look)>;

    fn new(settings: &Looks) -> Self {
        Painter {
            looks: settings.clone(),
            current: 0,
        }
    }

    fn update(&mut self, settings: &Looks) {
        self.looks = settings.clone();
        self.current = 0;
    }

    fn change_line(&mut self, line: usize) {
        self.current = self.current.min(line);
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let spans: Vec<(Range<usize>, Look)> = self
            .looks
            .0
            .get(self.current)
            .map(|spans| {
                spans
                    .iter()
                    .filter(|(r, _)| {
                        r.end <= line.len()
                            && line.is_char_boundary(r.start)
                            && line.is_char_boundary(r.end)
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        self.current += 1;
        spans.into_iter()
    }

    fn current_line(&self) -> usize {
        self.current
    }
}

fn format(look: &Look, _theme: &Theme) -> Format<Font> {
    Format {
        color: look.color,
        font: look.font,
    }
}

/// Enter a new line; platform Command/Ctrl+Enter keeps, Esc drops; the rest as the editor's own.
fn keys(press: KeyPress) -> Option<Binding<Message>> {
    match press.key.as_ref() {
        Key::Named(Named::Enter) if press.modifiers.command() => Some(Binding::Custom(
            Message::Cad(crate::cad::Event::Paragraph(Event::Keep)),
        )),
        Key::Named(Named::Escape) => Some(Binding::Custom(Message::Cad(
            crate::cad::Event::Paragraph(Event::Drop),
        ))),
        _ => Binding::from_key_press(press),
    }
}

impl Open {
    /// The text as it will be drawn: its label records (`paragraph_records`),
    /// its words and runs (labels.rs draws them over the drawing). `font` is
    /// the project's; a text with a typeface of its own is measured in that.
    pub fn preview(&self, font: kentos_commands::DrawingFont) -> crate::labels::Preview {
        let font = self.face.font.unwrap_or(font);
        if let Some((revision, cached_font, preview)) = &*self.preview_cache.borrow()
            && *revision == self.preview_revision
            && *cached_font == font
        {
            return preview.clone();
        }
        let place = TextPlace {
            flow: self.flow.as_deref(),
            p: kentos_geometry_core::vec2::Vec2::new(self.p.x, self.p.y),
            text: &self.text,
            height: self.height,
            rotation: self.rotation,
            align: self
                .align
                .and_then(|a| kentos_geometry_core::text::TextAlign::from_name(a.name())),
            width_factor: self.width_factor,
            box_width: self.box_width,
            line_spacing: self.line_spacing,
            runs: &self.runs,
            font: None,
            bold: self.face.font.is_some() && self.face.bold,
            italic: self.face.font.is_some() && self.face.italic,
            lean: core_face(&self.face).lean(),
            path: self.path.as_ref(),
        };
        let mut records = Vec::new();
        paragraph_records(
            &place,
            drawing_font(Some(font)),
            self.mask,
            0.0,
            None,
            &mut records,
        );
        let preview = crate::labels::Preview {
            revision: Some((self.preview_id, self.preview_revision, font)),
            text: self.text.clone(),
            runs: self.runs.clone(),
            records,
            unicode: kentos_interaction::spatial::UnicodeText::of_place(
                &place,
                drawing_font(Some(font)),
                self.mask,
            ),
            face: self.face.clone(),
        };
        *self.preview_cache.borrow_mut() = Some((self.preview_revision, font, preview.clone()));
        preview
    }

    fn engine(&self) -> Option<kentos_geometry_core::text::paragraph::Engine> {
        self.flow.as_deref().and_then(|flow| flow.engine)
    }

    fn layout_error(&self, font: kentos_commands::DrawingFont) -> Option<String> {
        self.engine()?;
        self.preview(font)
            .unicode
            .as_ref()?
            .plan
            .as_ref()
            .err()
            .map(|error| {
                format!(
                    "{} Önizlemeyi düzeltin veya eski yerleşimi koruyun.",
                    error.message(&self.text)
                )
            })
    }

    /// How many lines the text has and how far apart they are, metres.
    fn lines(&self, font: kentos_commands::DrawingFont) -> (usize, f64) {
        let font = self.face.font.unwrap_or(font);
        let place = TextPlace {
            flow: self.flow.as_deref(),
            p: kentos_geometry_core::vec2::Vec2::new(self.p.x, self.p.y),
            text: &self.text,
            height: self.height,
            rotation: self.rotation,
            align: None,
            width_factor: self.width_factor,
            box_width: self.box_width,
            line_spacing: self.line_spacing,
            runs: &self.runs,
            font: None,
            bold: self.face.font.is_some() && self.face.bold,
            italic: self.face.font.is_some() && self.face.italic,
            lean: core_face(&self.face).lean(),
            path: self.path.as_ref(),
        };
        let laid = place.layout(drawing_font(Some(font)));
        (laid.depth, laid.pitch)
    }

    /// Where the box's top left is on the drawing: the first line's top at
    /// the box's left (the text's origin a height up).
    fn top_left(&self, font: kentos_commands::DrawingFont) -> Vec2 {
        let font = self.face.font.unwrap_or(font);
        let place = TextPlace {
            flow: self.flow.as_deref(),
            p: kentos_geometry_core::vec2::Vec2::new(self.p.x, self.p.y),
            text: &self.text,
            height: self.height,
            rotation: self.rotation,
            align: self
                .align
                .and_then(|a| kentos_geometry_core::text::TextAlign::from_name(a.name())),
            width_factor: self.width_factor,
            box_width: self.box_width,
            line_spacing: self.line_spacing,
            runs: &self.runs,
            font: None,
            bold: self.face.font.is_some() && self.face.bold,
            italic: self.face.font.is_some() && self.face.italic,
            lean: core_face(&self.face).lean(),
            path: self.path.as_ref(),
        };
        let o = place.origin(drawing_font(Some(font)));
        let r = self.rotation.to_radians();
        Vec2::new(
            o.x - kentos_num::sin(r) * self.height,
            o.y + kentos_num::cos(r) * self.height,
        )
    }
}

impl App {
    /// Çok satırlı yazı asked for the editor at its box.
    pub(crate) fn open_paragraph(&mut self, field: ParagraphField) {
        self.cad.paragraph = Some(Open {
            p: field.at,
            align: Some(TextAlign::TopLeft),
            height: field.height,
            rotation: field.rotation,
            width_factor: field.width_factor,
            box_width: field.box_width,
            line_spacing: field.line_spacing,
            mask: field.mask,
            face: field.face,
            content: Content::new(),
            text: String::new(),
            runs: Vec::new(),
            flow: None,
            path: None,
            editing: None,
            menu: None,
            apply_error: None,
            source: None,
            preview_id: NEXT_PREVIEW.fetch_add(1, Ordering::Relaxed),
            preview_revision: 0,
            preview_cache: RefCell::new(None),
        });
        self.paragraph_focus = true;
    }

    /// A double click on a multi-line text: its editor, the text in it.
    pub(crate) fn edit_paragraph(&mut self, slot: Slot, t: &TextEntity) {
        self.cad.paragraph = Some(Open {
            p: Vec2::new(t.p.x, t.p.y),
            align: t.align,
            height: t.height,
            rotation: t.rotation,
            width_factor: t.width_factor,
            box_width: t.paragraph.box_width,
            line_spacing: t.paragraph.line_spacing,
            mask: t.mask,
            face: t.face.clone().into_inner(),
            content: Content::with_text(&t.text),
            text: t.text.clone(),
            runs: core_runs(&t.paragraph.runs).unwrap_or_default(),
            flow: kentos_native_application::geometry::core_layout(t.paragraph.layout.as_deref()),
            path: t
                .path
                .as_deref()
                .map(kentos_native_application::geometry::core_curve),
            editing: Some(slot),
            menu: None,
            apply_error: None,
            source: self.document.as_ref().and_then(|doc| {
                Some((
                    doc.session,
                    doc.model.uid(slot)?,
                    doc.model.revision().to_string(),
                ))
            }),
            preview_id: NEXT_PREVIEW.fetch_add(1, Ordering::Relaxed),
            preview_revision: 0,
            preview_cache: RefCell::new(None),
        });
        self.paragraph_focus = true;
    }

    pub(crate) fn paragraph_event(&mut self, event: Event) {
        let Some(open) = &mut self.cad.paragraph else {
            return;
        };
        let changes_preview = match &event {
            Event::Edit(action) => action.is_edit(),
            Event::Format(_) | Event::Symbol(_) | Event::List(_) | Event::Layout(_) => true,
            _ => false,
        };
        if changes_preview {
            open.preview_revision = open.preview_revision.wrapping_add(1);
            open.apply_error = None;
        }
        match event {
            Event::Edit(action) => {
                let editing = action.is_edit();
                perform_edit(&mut open.content, action);
                if editing {
                    let text = open.content.text();
                    open.runs = retext(&open.runs, &open.text, &text);
                    open.text = text;
                }
                open.menu = None;
            }
            Event::Select(start, end) => {
                let at = |letter: usize| position_of(&open.text, letter);
                open.content.move_to(text_editor::Cursor {
                    position: at(end),
                    selection: Some(at(start)),
                });
            }
            Event::Format(t) => {
                match chosen(open) {
                    Some((a, b)) => {
                        open.runs = toggle(&open.runs, open.text.chars().count(), a, b, &t);
                    }
                    None => self.say(
                        kentos_interaction::Level::Info,
                        "Biçim için harfleri seçin ya da imleci bir sözcüğe koyun.",
                    ),
                }
                if let Some(open) = &mut self.cad.paragraph {
                    open.menu = None;
                }
                self.paragraph_focus = true;
            }
            Event::Symbol(ch) => {
                open.content.perform(Action::Edit(Edit::Insert(ch)));
                let text = open.content.text();
                open.runs = retext(&open.runs, &open.text, &text);
                open.text = text;
                open.menu = None;
                self.paragraph_focus = true;
            }
            Event::List(kind) => {
                let c = open.content.cursor();
                let at = letter_at(&open.text, c.position.line, c.position.column);
                let other = c
                    .selection
                    .map_or(at, |s| letter_at(&open.text, s.line, s.column));
                let (text, runs, marked) =
                    list_lines(&open.text, &open.runs, at.min(other), at.max(other), kind);
                open.content = Content::with_text(&text);
                open.text = text;
                open.runs = runs;
                // A list hangs its words a tab past its mark; none left, the indents go.
                let mut flow = open.flow.as_deref().cloned().unwrap_or_default();
                if marked {
                    flow.left = LIST_INDENT;
                    flow.first = -LIST_INDENT;
                } else if flow.left == LIST_INDENT && flow.first == -LIST_INDENT {
                    flow.left = 0.0;
                    flow.first = 0.0;
                }
                open.flow = Some(Box::new(flow));
                open.menu = None;
                self.paragraph_focus = true;
            }
            Event::Layout(engine) => {
                let mut flow = open.flow.as_deref().cloned().unwrap_or_default();
                flow.engine = engine;
                open.flow = Some(Box::new(flow));
                open.menu = None;
            }
            Event::Menu(menu) => {
                open.menu = if open.menu == menu { None } else { menu };
            }
            Event::Keep => self.close_paragraph(true),
            Event::Drop => self.close_paragraph(false),
        }
    }

    fn paragraph_refused(&mut self, message: impl Into<String>) {
        let message = message.into();
        if let Some(open) = &mut self.cad.paragraph {
            open.apply_error = Some(message.clone());
        }
        self.warn(message);
    }

    /// Closes the editor: `keep`, the text goes where it belongs; otherwise
    /// nothing changes.
    pub(crate) fn close_paragraph(&mut self, keep: bool) {
        if keep && let (Some(open), Some(doc)) = (&self.cad.paragraph, &self.document) {
            if let Some(slot) = open.editing {
                let current = doc.model.get(slot);
                let source_matches =
                    open.source
                        .as_ref()
                        .is_some_and(|(session, uid, revision)| {
                            *session == doc.session
                                && doc.model.uid(slot) == Some(*uid)
                                && *revision == doc.model.revision().to_string()
                        });
                if !source_matches {
                    self.paragraph_refused("Yazı önizlenirken çizim değişti; eski taslak uygulanmadı. Esc ile çıkıp güncel yazıyı yeniden açın.");
                    return;
                }
                if current
                    .is_some_and(|entity| doc.model.layers().is_locked(&entity.base().layer_id))
                {
                    self.paragraph_refused("Kilitli katmandaki yazı düzenlenemez.");
                    return;
                }
                if let Some(Entity::Text(original)) = current {
                    let old = original
                        .paragraph
                        .layout
                        .as_deref()
                        .and_then(|layout| layout.engine);
                    if old.is_some() != open.engine().is_some()
                        && !original.paragraph.fields.is_empty()
                    {
                        let uid = doc.model.uid(slot).expect("verified target");
                        if kentos_native_application::drawing_inspect::annotations::findings(
                            &doc.model,
                            uid,
                            &Entity::Text(original.clone()),
                        )
                        .iter()
                        .any(|finding| {
                            matches!(
                                finding.code.as_str(),
                                "text_field_stale" | "text_field_unverified"
                            )
                        }) {
                            self.paragraph_refused("Yerleşimi değiştirmeden önce yazının alanlarını açıkça yenileyip denetleyin. Eski değer önizleme sırasında değiştirilmedi.");
                            return;
                        }
                    }
                }
            }
            let font = doc
                .model
                .settings()
                .drawing_font
                .unwrap_or(kentos_commands::DrawingFont::Barlow);
            if let Some(error) = open.layout_error(font) {
                self.paragraph_refused(error);
                return;
            }
        }
        let Some(open) = self.cad.paragraph.take() else {
            return;
        };
        self.text_field_release = true;
        match open.editing {
            None => {
                let runs = contract_runs(Some(open.runs.clone()));
                let layout =
                    kentos_native_application::geometry::contract_layout(open.flow.as_deref());
                let typed =
                    keep.then_some((open.text.as_str(), runs.as_slice(), layout.as_deref()));
                self.with_tool(|s, cx| s.paragraph_typed(typed, cx));
            }
            Some(slot) if keep => {
                let layout =
                    kentos_native_application::geometry::contract_layout(open.flow.as_deref())
                        .map(|l| *l);
                let (text, runs) = if let Some(Entity::Text(original)) =
                    self.document.as_ref().and_then(|d| d.model.get(slot))
                    && original.text == open.text
                    && core_runs(&original.paragraph.runs).unwrap_or_default() == open.runs
                {
                    (original.text.clone(), original.paragraph.runs.clone())
                } else {
                    kentos_interaction::paragraph::trimmed_paragraph(
                        &open.text,
                        &contract_runs(Some(open.runs.clone())),
                    )
                };
                let Some(doc) = &mut self.document else {
                    return;
                };
                let changed = match doc.model.get(slot) {
                    Some(Entity::Text(t))
                        if !text.is_empty()
                            && (text != t.text
                                || runs != t.paragraph.runs
                                || layout != t.paragraph.layout.as_deref().cloned()) =>
                    {
                        let mut t = t.clone();
                        t.text = text;
                        t.paragraph.runs = runs;
                        // The editor's lists set its indents (docs/adr/0324 §3); an empty layout takes it away
                        // (none would keep the text's own).
                        t.paragraph.layout = Some(Box::new(layout.unwrap_or_default()));
                        Some(Entity::Text(t))
                    }
                    _ => None,
                };
                // Written as Öznitelikler writes it (`cad.entities.edit`, the step “Değiştir”).
                let said = changed.map_or_else(Vec::new, |entity| {
                    kentos_interaction::properties::set_geometry(&mut doc.model, slot, &entity)
                });
                for text in said {
                    self.paragraph_refused(text);
                }
            }
            Some(_) => {}
        }
    }

    /// The editor over the drawing at its box's top left; `None` when closed.
    pub(crate) fn paragraph_view(&self) -> Option<Element<'_, Message>> {
        let open = self.cad.paragraph.as_ref()?;
        let doc = self.document.as_ref()?;
        let face = doc
            .model
            .settings()
            .drawing_font
            .unwrap_or(kentos_commands::DrawingFont::Barlow);
        let camera = &self.viewport.camera;
        let [x, y] = camera.world_to_screen(open.top_left(face));
        let width = open
            .box_width
            .map_or(400.0, |w| (w * camera.scale) as f32)
            .clamp(380.0, 640.0);
        let tool = |icon: &'static str, says: &'static str, t: Toggle| {
            tip(
                button(kentos_ui::icon::icon(crate::icons::from_web(Some(icon))).size(16.0))
                    .padding(kentos_ui::theme::metrics::icon(16.0))
                    .style(style::button::ghost)
                    .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::Format(t)))),
                Tip::new(says),
                iced::widget::tooltip::Position::Top,
            )
        };
        let menu_button = |icon: &'static str, menu: Menu| -> Element<'_, Message> {
            button(
                row![
                    kentos_ui::icon::icon(crate::icons::from_web(Some(icon))).size(16.0),
                    kentos_ui::icon::icon(kentos_ui::icon::Icon::ChevronDown).size(10.0),
                ]
                .spacing(2)
                .align_y(Center),
            )
            .padding(5)
            .style(style::button::toggle(open.menu == Some(menu)))
            .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::Menu(
                Some(menu),
            ))))
            .into()
        };
        let tools = row![
            tool(
                "textBold",
                "Kalın (seçili harfler; seçim yoksa imlecin sözcüğü)",
                Toggle::Bold
            ),
            tool("textItalic", "Eğik", Toggle::Italic),
            tool("textUnderline", "Altı çizili", Toggle::Underline),
            tool("textSuperscript", "Üst simge (m²)", Toggle::Super),
            tool("textSubscript", "Alt simge (H₂O)", Toggle::Sub),
            tool(
                "textStack",
                "Kesir: seçili harfler / # ya da ^ çevresinde üst üste (1/2)",
                Toggle::Stack
            ),
            tip(
                menu_button("textColor", Menu::Color),
                Tip::new("Renk: seçili harflerin rengi"),
                iced::widget::tooltip::Position::Top,
            ),
            tip(
                menu_button("textSymbol", Menu::Symbol),
                Tip::new("Simge: imlecin yerine bir işaret"),
                iced::widget::tooltip::Position::Top,
            ),
            tip(
                menu_button("textList", Menu::List),
                Tip::new("Liste: seçili satırlar madde işaretli ya da numaralı"),
                iced::widget::tooltip::Position::Top,
            ),
        ]
        .spacing(2)
        .align_y(Center);
        let theme = self.theme();
        // The letters in the text's own typeface, bold and italic (docs/adr/0183 §2), else the project's.
        let family = open.face.font.unwrap_or(face);
        let own = open.face.font.is_some();
        let looks = Looks::of(&open.text, &open.runs, family, &theme);
        let size = typography::scaled(15.0);
        let area = editor(&open.content)
            .id(ID)
            .on_action(|a| Message::Cad(crate::cad::Event::Paragraph(Event::Edit(a))))
            .font(crate::drawing_fonts::font(
                family,
                if own && open.face.bold { 600 } else { 400 },
                own && open.face.italic,
            ))
            .size(size)
            .padding(Padding::from([6, 8]))
            .height(Length::Shrink)
            .min_height(typography::scaled(72.0))
            .max_height(typography::scaled(320.0))
            .placeholder("Yazıyı yazın; Enter yeni satır")
            .highlight_with::<Painter>(looks, format)
            .key_binding(keys)
            .style(style::field::text_area);
        let error = open.layout_error(face).or_else(|| open.apply_error.clone());
        let engine = open.engine();
        let layout_choice = |label: &'static str, value| {
            button(label::caption(label))
                .padding(kentos_ui::theme::metrics::action_small())
                .style(style::button::toggle(engine == value))
                .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::Layout(
                    value,
                ))))
        };
        let layout = row![
            label::caption("Yerleşim"),
            layout_choice("Eski görünüm", None),
            layout_choice(
                "Unicode",
                Some(kentos_geometry_core::text::paragraph::Engine::UnicodeV1)
            ),
        ]
        .spacing(6)
        .align_y(Center);
        let buttons = row![
            // The platform's own spelling, as the command line's (UR-016): ⌘Enter on macOS, Ctrl+Enter elsewhere.
            label::caption(crate::keys::shown(&format!(
                "Ctrl+Enter: {} · Esc: vazgeç",
                if open.editing.is_some() {
                    "kaydet"
                } else {
                    "ekle"
                }
            )))
            .wrapping(iced::widget::text::Wrapping::None)
            .width(Fill),
            button(label::body("Vazgeç"))
                .padding(kentos_ui::theme::metrics::action())
                .style(style::button::secondary)
                .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::Drop))),
            button(label::body("Tamam"))
                .padding(kentos_ui::theme::metrics::action())
                .style(style::button::primary)
                .on_press_maybe(
                    error
                        .is_none()
                        .then_some(Message::Cad(crate::cad::Event::Paragraph(Event::Keep)))
                ),
        ]
        .spacing(6)
        .align_y(Center);
        let mut card = column![
            tools,
            layout,
            label::caption("Çizimde önizlenir; Tamam ile uygulanır."),
            area
        ]
        .spacing(6);
        if let Some(error) = &error {
            card = card.push(kentos_ui::widget::notice::Banner::error(error.clone()));
        }
        if let Some(menu) = open.menu {
            card = card.push(self.paragraph_menu(menu));
        }
        let area_size = (camera.width as f32, camera.height as f32);
        let left = (x as f32).clamp(4.0, (area_size.0 - width - 4.0).max(4.0));
        // Beside the text, never over it: above the box's top when there is room, else under the
        // text's last line (the drawing shows the text as it will be). The card's height as laid out:
        // its padding, the buttons' rows, the text's lines (at least three, at most the editor's most).
        let lines = open.text.split('\n').count().max(3) as f32;
        let editor_height =
            (lines * size * 1.3 + 12.0).clamp(typography::scaled(72.0), typography::scaled(320.0));
        let card_height = 16.0
            + 64.0
            + if error.is_some() { 100.0 } else { 0.0 }
            + 34.0
            + 6.0
            + editor_height
            + 6.0
            + 30.0
            + if open.menu.is_some() { 36.0 } else { 0.0 };
        // Keep confirmation/cancel visible even when the scene is short because
        // the dock is expanded. Only the editor body scrolls inside the popover.
        let available = (area_size.1 - 8.0).max(80.0);
        let footer = typography::scaled(36.0);
        let body: Element<'_, Message> = if card_height > available {
            column![
                iced::widget::scrollable(card).height((available - 16.0 - footer - 6.0).max(16.0)),
                buttons
            ]
            .spacing(6)
            .into()
        } else {
            card.push(buttons).into()
        };
        let panel = container(body)
            .padding(8)
            .width(width)
            .style(kentos_ui::style::container::popover);
        let card_height = card_height.min(available);
        let (count, pitch) = open.lines(face);
        let depth = ((count.max(1) - 1) as f64 * pitch + open.height * 1.4) * camera.scale;
        let above = y as f32 - card_height - 8.0;
        let top = if above >= 4.0 {
            above
        } else {
            (y as f32 + depth as f32 + 8.0).min(area_size.1 - card_height - 4.0)
        }
        .max(4.0);
        Some(pin(panel).x(left).y(top).width(Fill).height(Fill).into())
    }

    /// Renk ▾'s colours or Simge ▾'s signs, in a row under the text.
    fn paragraph_menu(&self, menu: Menu) -> Element<'_, Message> {
        match menu {
            Menu::Color => {
                let mut items = vec![
                    button(label::caption("Yazının rengi"))
                        .padding(kentos_ui::theme::metrics::action_small())
                        .style(style::button::ghost)
                        .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::Format(
                            Toggle::Color(None),
                        ))))
                        .into(),
                ];
                for (name, value) in crate::ribbon_panels::DRAW_COLORS {
                    let swatch = match value {
                        "ink" => Tokens::of(&self.theme()).text,
                        hex => {
                            let v =
                                u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
                            Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
                        }
                    };
                    items.push(tip(
                        button(
                            container(iced::widget::Space::new())
                                .width(14)
                                .height(14)
                                .style(move |_: &Theme| container::Style {
                                    background: Some(swatch.into()),
                                    border: iced::Border::default().rounded(3),
                                    ..container::Style::default()
                                }),
                        )
                        .padding(4)
                        .style(style::button::ghost)
                        .on_press(Message::Cad(
                            crate::cad::Event::Paragraph(Event::Format(Toggle::Color(Some(
                                value.to_owned(),
                            )))),
                        )),
                        Tip::new(name),
                        iced::widget::tooltip::Position::Bottom,
                    ));
                }
                row(items).spacing(2).align_y(Center).into()
            }
            Menu::Symbol => row(SYMBOLS.iter().map(|&(ch, name)| {
                tip(
                    button(label::body(ch.to_string()).font(typography::ui()))
                        .padding(kentos_ui::theme::metrics::action_small())
                        .style(style::button::ghost)
                        .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::Symbol(
                            ch,
                        )))),
                    Tip::new(name),
                    iced::widget::tooltip::Position::Bottom,
                )
            }))
            .spacing(2)
            .align_y(Center)
            .into(),
            Menu::List => row([
                ("textList", "Madde işaretli", ListKind::Bullets),
                ("textNumbered", "Numaralı", ListKind::Numbers),
                ("textListOff", "Listeyi kaldır", ListKind::Plain),
            ]
            .into_iter()
            .map(|(icon, name, kind)| {
                button(
                    row![
                        kentos_ui::icon::icon(crate::icons::from_web(Some(icon))).size(16.0),
                        label::body(name),
                    ]
                    .spacing(4)
                    .align_y(Center),
                )
                .padding(kentos_ui::theme::metrics::action_small())
                .style(style::button::ghost)
                .on_press(Message::Cad(crate::cad::Event::Paragraph(Event::List(
                    kind,
                ))))
                .into()
            }))
            .spacing(2)
            .align_y(Center)
            .into(),
        }
    }

    /// The open editor's text as it will be drawn (labels.rs).
    pub(crate) fn paragraph_preview(&self) -> Option<crate::labels::Preview> {
        let open = self.cad.paragraph.as_ref()?;
        let doc = self.document.as_ref()?;
        let face = doc
            .model
            .settings()
            .drawing_font
            .unwrap_or(kentos_commands::DrawingFont::Barlow);
        Some(open.preview(face))
    }

    /// The keyboard to the editor when it opens or a button was pressed.
    pub(crate) fn paragraph_tasks(&mut self) -> Task<Message> {
        if std::mem::take(&mut self.paragraph_focus) && self.cad.paragraph.is_some() {
            return iced::widget::operation::focus(ID);
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_app(words: &str, curved: bool) -> (App, Slot, TextEntity) {
        let mut app = crate::files_testing::app_with_drawing();
        crate::files_testing::make_cad(&mut app);
        let model = &mut app.document.as_mut().unwrap().model;
        let mut value = serde_json::json!({"kind":"text","id":0,"layerId":model.layers().active(),"attrs":{},
            "p":{"x":5000000.,"y":4400000.},"height":0.18,"rotation":17.,"text":words,"font":"arimo",
            "widthFactor":0.8,"mask":true,"layout":{"leftIndent":0.4,"tabs":[4.,8.]}});
        if curved {
            value["path"] = serde_json::json!({"pts":[{"x":2.,"y":1.}],"bulges":[0.4]});
        }
        let slot = model.add(serde_json::from_value(value).unwrap()).unwrap();
        let Entity::Text(text) = model.get(slot).unwrap() else {
            panic!()
        };
        let text = text.clone();
        (app, slot, text)
    }

    #[test]
    fn profile_preview_is_read_only_keeps_curved_geometry_and_commits_one_undo() {
        let (mut app, slot, original) = profile_app("  Ög\u{306}ç  ", true);
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.edit_paragraph(slot, &original);
        app.paragraph_event(Event::Layout(Some(
            kentos_geometry_core::text::paragraph::Engine::UnicodeV1,
        )));
        let preview = app
            .cad
            .paragraph
            .as_ref()
            .unwrap()
            .preview(kentos_commands::DrawingFont::Barlow);
        let mut expected = original.clone();
        expected.paragraph.layout.as_deref_mut().unwrap().engine =
            Some(kentos_commands::TextLayoutEngine::UnicodeV1);
        let shape = kentos_native_application::geometry::shape(&Entity::Text(expected.clone()));
        let expected_plan = TextPlace::of(&shape)
            .unwrap()
            .unicode_plan(drawing_font(Some(kentos_commands::DrawingFont::Barlow)))
            .unwrap();
        assert_eq!(
            preview.unicode.as_ref().unwrap().plan.as_ref().unwrap(),
            &expected_plan
        );
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        app.close_paragraph(false);
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        app.properties_event(crate::properties::Event::TextLayoutPreview(
            slot,
            Some(kentos_geometry_core::text::paragraph::Engine::UnicodeV1),
        ));
        app.close_paragraph(true);
        assert!(app.cad.paragraph.is_none(), "supported profile must apply");
        let model = &mut app.document.as_mut().unwrap().model;
        assert_eq!(model.get(slot), Some(&Entity::Text(expected)));
        assert_eq!(model.undo().as_deref(), Some("Değiştir"));
        assert_eq!(model.to_snapshot_v2(), before);
    }

    #[test]
    fn profile_preview_reuses_glyphs_for_cursor_and_invalidates_after_edit() {
        let (mut app, slot, text) = profile_app("Ög\u{306}ç", false);
        app.edit_paragraph(slot, &text);
        app.paragraph_event(Event::Layout(Some(
            kentos_geometry_core::text::paragraph::Engine::UnicodeV1,
        )));
        let first = app
            .cad
            .paragraph
            .as_ref()
            .unwrap()
            .preview(kentos_commands::DrawingFont::Arimo);
        app.paragraph_event(Event::Select(0, 1));
        let cursor = app
            .cad
            .paragraph
            .as_ref()
            .unwrap()
            .preview(kentos_commands::DrawingFont::Arimo);
        assert!(std::rc::Rc::ptr_eq(
            first.unicode.as_ref().unwrap(),
            cursor.unicode.as_ref().unwrap()
        ));
        assert_eq!(first.revision, cursor.revision);
        app.paragraph_event(Event::Symbol('A'));
        let changed = app
            .cad
            .paragraph
            .as_ref()
            .unwrap()
            .preview(kentos_commands::DrawingFont::Arimo);
        assert!(!std::rc::Rc::ptr_eq(
            first.unicode.as_ref().unwrap(),
            changed.unicode.as_ref().unwrap()
        ));
        assert_ne!(first.revision, changed.revision);
        app.close_paragraph(false);
    }

    #[test]
    fn unsupported_profile_stays_editable_and_escape_preserves_original() {
        let (mut app, slot, text) = profile_app("Eksik 🛸", false);
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.edit_paragraph(slot, &text);
        app.paragraph_event(Event::Layout(Some(
            kentos_geometry_core::text::paragraph::Engine::UnicodeV1,
        )));
        assert!(
            app.cad
                .paragraph
                .as_ref()
                .unwrap()
                .layout_error(kentos_commands::DrawingFont::Arimo)
                .is_some()
        );
        app.close_paragraph(true);
        assert!(app.cad.paragraph.as_ref().unwrap().apply_error.is_some());
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        app.paragraph_event(Event::Layout(None));
        assert!(app.cad.paragraph.as_ref().unwrap().apply_error.is_none());
        app.close_paragraph(false);
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
    }

    #[test]
    fn changed_document_refuses_the_old_profile_draft_without_losing_it() {
        let (mut app, slot, text) = profile_app("Eski yazı", false);
        app.edit_paragraph(slot, &text);
        app.paragraph_event(Event::Layout(Some(
            kentos_geometry_core::text::paragraph::Engine::UnicodeV1,
        )));
        let model = &mut app.document.as_mut().unwrap().model;
        model.add(serde_json::from_value(serde_json::json!({"kind":"point","id":0,"layerId":model.layers().active(),"attrs":{},"p":{"x":0.,"y":0.}})).unwrap()).unwrap();
        let current = model.to_snapshot_v2();
        app.close_paragraph(true);
        assert!(
            app.cad
                .paragraph
                .as_ref()
                .unwrap()
                .apply_error
                .as_ref()
                .unwrap()
                .contains("çizim değişti")
        );
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            current
        );
        app.close_paragraph(false);
    }

    #[test]
    fn profile_conversion_does_not_refresh_a_stale_field_implicitly() {
        let (mut app, slot, _) = profile_app("Eski", false);
        let mut snapshot = app.document.as_ref().unwrap().model.to_snapshot_v2();
        let Entity::Text(text) = snapshot
            .entities
            .iter_mut()
            .find(|e| e.base().id == slot.0)
            .unwrap()
        else {
            panic!()
        };
        text.paragraph.fields = serde_json::from_value(
            serde_json::json!([{"start":0,"end":4,"source":{"kind":"project","value":"name"}}]),
        )
        .unwrap();
        let document = crate::document::Document::from_v2(snapshot, None).unwrap();
        let _ = app.update(Message::Opened(Some(Ok(Box::new(document)))));
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.properties_event(crate::properties::Event::TextLayoutPreview(
            slot,
            Some(kentos_geometry_core::text::paragraph::Engine::UnicodeV1),
        ));
        app.close_paragraph(true);
        assert!(
            app.cad
                .paragraph
                .as_ref()
                .unwrap()
                .apply_error
                .as_ref()
                .unwrap()
                .contains("alanlarını")
        );
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        app.close_paragraph(false);
    }

    #[test]
    fn keeping_the_existing_profile_is_a_noop_even_with_outer_whitespace() {
        let (mut app, slot, text) = profile_app("  Ög\u{306}ç  ", false);
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        let undo = app.document.as_ref().unwrap().model.undo_labels();
        app.properties_event(crate::properties::Event::TextLayoutPreview(slot, None));
        app.close_paragraph(true);
        assert!(app.cad.paragraph.is_none());
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        assert_eq!(app.document.as_ref().unwrap().model.undo_labels(), undo);
        assert_eq!(
            app.document.as_ref().unwrap().model.get(slot),
            Some(&Entity::Text(text))
        );
    }

    #[test]
    fn current_field_is_preserved_when_only_its_text_profile_changes() {
        let (mut app, slot, _) = profile_app("Alan", false);
        let mut snapshot = app.document.as_ref().unwrap().model.to_snapshot_v2();
        let name = snapshot.name.clone();
        let Entity::Text(text) = snapshot
            .entities
            .iter_mut()
            .find(|e| e.base().id == slot.0)
            .unwrap()
        else {
            panic!()
        };
        text.text = name.clone();
        text.paragraph.fields=serde_json::from_value(serde_json::json!([{"start":0,"end":name.chars().count(),"source":{"kind":"project","value":"name"}}])).unwrap();
        let document = crate::document::Document::from_v2(snapshot, None).unwrap();
        let _ = app.update(Message::Opened(Some(Ok(Box::new(document)))));
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.properties_event(crate::properties::Event::TextLayoutPreview(
            slot,
            Some(kentos_geometry_core::text::paragraph::Engine::UnicodeV1),
        ));
        app.close_paragraph(true);
        assert!(app.cad.paragraph.is_none());
        let mut expected = before.clone();
        let Entity::Text(text) = expected
            .entities
            .iter_mut()
            .find(|e| e.base().id == slot.0)
            .unwrap()
        else {
            panic!()
        };
        text.paragraph.layout.as_deref_mut().unwrap().engine =
            Some(kentos_commands::TextLayoutEngine::UnicodeV1);
        let model = &mut app.document.as_mut().unwrap().model;
        assert_eq!(model.to_snapshot_v2(), expected);
        assert_eq!(model.undo().as_deref(), Some("Değiştir"));
        assert_eq!(model.to_snapshot_v2(), before);
    }

    #[test]
    fn deleting_visible_characters_preserves_scalar_run_offsets() {
        for cluster in ["g\u{306}", "I\u{307}", "👩🏽‍💻", "🇹🇷", "क्\u{200d}ष", "\r\n"]
        {
            let text = format!("Ö{cluster}ç");
            let end = 1 + cluster.chars().count();
            for (edit, at) in [(Edit::Backspace, end), (Edit::Delete, 1)] {
                let mut content = Content::with_text(&text);
                content.move_to(text_editor::Cursor {
                    position: position_of(&text, at),
                    selection: None,
                });
                perform_edit(&mut content, Action::Edit(edit));
                assert_eq!(content.text(), "Öç", "cluster {cluster:?}");
                let runs = retext(
                    &[Run {
                        start: end as u32,
                        end: end as u32 + 1,
                        bold: true,
                        ..Run::default()
                    }],
                    &text,
                    &content.text(),
                );
                assert_eq!(runs.len(), 1);
                assert_eq!((runs[0].start, runs[0].end, runs[0].bold), (1, 2, true));
            }
        }
    }

    #[test]
    fn deleting_a_partial_cluster_selection_expands_only_that_cluster() {
        let text = "ag\u{306}z";
        for (a, b) in [(2, 3), (3, 2), (1, 2)] {
            let mut content = Content::with_text(text);
            content.move_to(text_editor::Cursor {
                position: position_of(text, a),
                selection: Some(position_of(text, b)),
            });
            perform_edit(&mut content, Action::Edit(Edit::Backspace));
            assert_eq!(content.text(), "az");
        }
    }

    #[test]
    fn deleting_at_text_boundaries_and_across_lines_keeps_the_editor_contract() {
        for (text, at, edit, expected) in [
            ("abc", 0, Edit::Backspace, "abc"),
            ("abc", 3, Edit::Delete, "abc"),
            ("a\nç", 2, Edit::Backspace, "aç"),
            ("a\nç", 1, Edit::Delete, "aç"),
            ("g\u{306}", 1, Edit::Delete, ""),
            ("g\u{306}", 1, Edit::Backspace, ""),
        ] {
            let mut content = Content::with_text(text);
            content.move_to(text_editor::Cursor {
                position: position_of(text, at),
                selection: None,
            });
            perform_edit(&mut content, Action::Edit(edit));
            assert_eq!(content.text(), expected);
        }
    }

    /// Pictures for the owner (docs/adr/0182): multi-line texts drawn with
    /// their formats, the tool's box between its corners, the editor with a
    /// paragraph typed and formatted (the drawing showing it), its Renk menu,
    /// and Öznitelikler's rows; `.run/shots/paragraf-*`. The web's are
    /// `shots.mjs paragraph`.
    /// `cargo test -p kentos-desktop paragraph_editor::tests::screens -- --ignored --nocapture`
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        use crate::viewport::Event as V;
        use iced::{Point, Size};
        use kentos_ui::snapshot::Snapshot;

        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        let only = std::env::var("KENTOS_SHOTS_ONLY").ok();
        for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
            for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
                for name in ["cizilmis", "kutu", "duzenleyici", "renk", "oznitelikler"] {
                    if only
                        .as_deref()
                        .is_some_and(|o| !o.split(',').any(|n| n == name))
                    {
                        continue;
                    }
                    let mut app = crate::files_testing::app_with_drawing();
                    crate::files_testing::make_cad(&mut app);
                    let _ = app
                        .settings
                        .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                    app.apply_settings();
                    let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                    let mut update = |app: &mut App, message| {
                        let _ = app.update(message);
                    };
                    snapshot.settle(&mut app, App::view, &mut update);
                    app.spatial
                        .sync(&app.document.as_ref().expect("open").model);
                    let area = app.viewport.bounds;
                    let at = |fx: f32, fy: f32| Point::new(area.width * fx, area.height * fy);
                    let press = |app: &mut App, fx: f32, fy: f32| {
                        let _ = app.update(Message::Viewport(V::Pressed(at(fx, fy))));
                        let _ = app.update(Message::Viewport(V::Released(at(fx, fy))));
                    };
                    let write = |app: &mut App, text: &str, formats: &[(usize, usize, Toggle)]| {
                        let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                            Event::Edit(Action::SelectAll),
                        )));
                        let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                            Event::Edit(Action::Edit(Edit::Paste(Arc::new(text.to_owned())))),
                        )));
                        for (s, e, f) in formats {
                            let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                                Event::Select(*s, *e),
                            )));
                            let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                                Event::Format(f.clone()),
                            )));
                        }
                    };
                    // A boxed paragraph with every format, and a boxless one.
                    let _ = app.update(Message::Run("tool.mtext"));
                    press(&mut app, 0.06, 0.08);
                    press(&mut app, 0.46, 0.3);
                    write(
                        &mut app,
                        "Parsel 101 — imar planına göre konut alanı\nAlan: 450 m2 (tapuda)\nH2O hattı altı çizili, kırmızı not",
                        &[
                            (0, 10, Toggle::Bold),
                            (11, 42, Toggle::Italic),
                            (54, 55, Toggle::Super),
                            (66, 67, Toggle::Sub),
                            (69, 86, Toggle::Underline),
                            (88, 95, Toggle::Color(Some("#E5484D".into()))),
                        ],
                    );
                    let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(Event::Keep)));
                    press(&mut app, 0.06, 0.72);
                    press(&mut app, 0.06, 0.72);
                    write(
                        &mut app,
                        "Kutusuz\nçok satırlı not",
                        &[(0, 7, Toggle::Color(Some("#4F8EF7".into())))],
                    );
                    let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(Event::Keep)));
                    match name {
                        "cizilmis" => {
                            let _ = app.update(Message::Run("tool.cancel"));
                        }
                        "kutu" => {
                            press(&mut app, 0.56, 0.12);
                            let _ = app.update(Message::Viewport(V::Moved(at(0.9, 0.34))));
                        }
                        "duzenleyici" | "renk" => {
                            press(&mut app, 0.56, 0.12);
                            press(&mut app, 0.92, 0.34);
                            write(
                                &mut app,
                                "Yeni not\nKot farkı 2.5 m, eğim %3\nAda 7 parsel 12",
                                &[
                                    (0, 8, Toggle::Bold),
                                    (9, 18, Toggle::Italic),
                                    (34, 49, Toggle::Underline),
                                ],
                            );
                            let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                                Event::Select(31, 33),
                            )));
                            if name == "renk" {
                                let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                                    Event::Menu(Some(Menu::Color)),
                                )));
                            }
                        }
                        _ => {
                            let _ = app.update(Message::Run("tool.cancel"));
                            let doc = &app.document.as_ref().expect("open").model;
                            let slot = (0..doc.next_slot())
                                .filter_map(|s| u32::try_from(s).ok().map(Slot))
                                .find(|s| matches!(doc.get(*s), Some(Entity::Text(t)) if is_paragraph(t)))
                                .expect("a paragraph");
                            app.selection.set([slot]);
                        }
                    }
                    snapshot.settle(&mut app, App::view, &mut update);
                    let file = out.join(format!("paragraf-{name}-{width}x{height}{suffix}.png"));
                    snapshot
                        .render(app.view(), &app.theme())
                        .save(&file)
                        .expect("writes the picture");
                    println!("{}", file.display());
                }
            }
        }
    }

    #[test]
    fn a_line_and_byte_column_is_a_letter() {
        let text = "ağ\nçöp";
        assert_eq!(letter_at(text, 0, 0), 0);
        assert_eq!(letter_at(text, 0, 3), 2);
        assert_eq!(letter_at(text, 1, 2), 4);
        assert_eq!(letter_at(text, 1, 6), 6);
    }

    #[test]
    fn the_looks_split_by_line_in_bytes() {
        let runs = vec![Run {
            start: 1,
            end: 4,
            bold: true,
            ..Run::default()
        }];
        let looks = Looks::of(
            "ağ\nç",
            &runs,
            kentos_commands::DrawingFont::Barlow,
            &Theme::Dark,
        );
        let spans: Vec<Vec<Range<usize>>> = looks
            .0
            .iter()
            .map(|l| l.iter().map(|(r, _)| r.clone()).collect())
            .collect();
        assert_eq!(spans, vec![vec![1..3], vec![0..2]]);
    }
}
