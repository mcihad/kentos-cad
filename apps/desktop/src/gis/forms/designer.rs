//! Formlar (docs/adr/0401 §1, §4, §9): the project's forms and their designer.
//!
//! ```text
//! ┌ Formlar ────────────────────────────────────────────────────────────────┐
//! │ Formlar          │ [Sekme] [Grup] [Not]  [↑] [↓] [Sil]                   │
//! │ ● Bina denetimi  │ ▾ Genel                │ Öğe: Kat                      │
//! │   Yol formu      │     Durum *            │ Etiket   [Kat sayısı      ]   │
//! │ [+ Yeni form]    │     Kat ƒ              │ Öğe türü [Sayı          ▾]   │
//! │ Katmanın alanları│   ▾ Denetim            │ ☐ Zorunlu  ☐ Salt okunur      │
//! │   + Tarih        │       Onaylı           │ Görünürlük [Kat >= 1   ] [ε]  │
//! │                  │ Sorunlar: ⚠ …                                          │
//! ├─────────────────────────────────────────────────────────────────────────┤
//! │ Ad [Bina denetimi]  Taslak 3. sürüm · son yayın 1   ☐ Kuralları uygula   │
//! │                          [Formu sil]   [Vazgeç] [Yayınla] [Kaydet]       │
//! └─────────────────────────────────────────────────────────────────────────┘
//! ```
//!
//! The window edits a copy of the chosen form's draft; the preflight (`kentos_forms::preflight`)
//! is asked of the copy as it changes. Kaydet writes the copy (`cad.forms.edit`'s `update`, and
//! `rename` when the name changed) and closes the window; Yayınla writes it and publishes it,
//! the window stays; Vazgeç forgets the copy and closes. Kuralları uygula and Formu sil write at
//! once. Another form is chosen only when the copy is saved or given up.
//!
//! The copy keeps its own history (docs/adr/0403 §1): Geri al and Yinele (Ctrl+Z, Ctrl+Y) step
//! through it, typing into one text runs as one step; Kaydet or another form forgets it. Items are
//! dragged in the tree before, after or into a tab or group (§2); a drop the form's shape does not
//! take is said and does nothing.

use crate::gis;
use iced::Task;
use kentos_commands::{
    FormBody, FormCheck, FormField, FormIssue, FormItem, FormWidget, FormsEdit, FormsEdited,
    FormsOp, LayerField, ProjectForm,
};
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, forms_edit};

use crate::app::{App, Dialog, Message};
use crate::traces::Control;

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Formlar";
pub(super) const SAVE: &str = "Taslağı kaydet";
pub(super) const PUBLISH: &str = "Formu yayınla";
pub(super) const CANCEL: &str = "Vazgeç";
pub(super) const REMOVE_FORM: &str = "Formu sil";
pub(super) const NEW_FORM: &str = "Yeni form";
pub(super) const CREATE: &str = "Oluştur";
pub(super) const ENFORCE: &str = "Kuralları uygula";
pub(super) const WITHDRAW: &str = "Yayından kaldır";
pub(super) const PUT_BACK: &str = "Yeniden yayına al";
pub(super) const NAME: &str = "Ad";
pub(super) const ADD_TAB: &str = "Sekme";
pub(super) const ADD_GROUP: &str = "Grup";
pub(super) const ADD_NOTE: &str = "Not";
pub(super) const UP: &str = "Yukarı";
pub(super) const DOWN: &str = "Aşağı";
pub(super) const REMOVE_ITEM: &str = "Öğeyi sil";
pub(super) const ADD_RELATED: &str = "İlişkili";
/// Ekle ▾'s name of a related item: the tool's name before, kept for the traces.
pub(super) const RELATED_RECORDS: &str = "İlişkili kayıtlar";
/// The toolbar's way to the form's own settings (no item chosen).
pub(super) const FORM_SETTINGS: &str = "Form ayarları";
/// A field's sections in the third column: the first open, the others folded until opened.
pub(super) const SECTION_GENERAL: &str = "Genel";
pub(super) const SECTION_VALUE: &str = "Değer";
pub(super) const SECTION_RULES: &str = "Kurallar";
pub(super) const SECTION_CHECKS: &str = "Denetimler";
pub(super) const SECTION_MORE: &str = "Diğer";
/// A field referring to the record's parent through a project relation (docs/adr/0440 §6).
pub(super) const ADD_REFERENCE: &str = "Başvuru";
/// A divider and an action (docs/adr/0441 §2, §6).
pub(super) const ADD_DIVIDER: &str = "Bölücü";
pub(super) const ADD_ACTION: &str = "Eylem";
/// The palettes, the section library, the comments and the kept draft (docs/adr/0441 §1, §5).
pub(super) const PALETTE_FIELDS: &str = "Alan";
pub(super) const PALETTE_RELATIONS: &str = "İlişki";
pub(super) const PALETTE_DOMAINS: &str = "Liste";
pub(super) const PALETTE_SECTIONS: &str = "Bölüm";
pub(super) const DOMAINS_WINDOW: &str = "Değer listeleri…";
pub(super) const SAVE_SECTION: &str = "Kitaplığa koy";
pub(super) const ADD_COMMENT: &str = "Yorum ekle";
pub(super) const RESTORE_DRAFT: &str = "Geri yükle";
pub(super) const DROP_KEPT: &str = "Bırak";
pub(super) const PUBLISH_ANYWAY: &str = "Yine de yayınla";
pub(super) const ADD_ATTACHMENTS: &str = "Ekler";
pub(super) const ADD_LOCATION: &str = "Konum";
pub(super) const AUDIT: &str = "Kayıtları denetle";
pub(super) const RECOMPUTE: &str = "Hesapları yenile";
pub(super) const EXPORT: &str = "Dışa aktar…";
pub(super) const COPY_ITEM: &str = "Öğeyi kopyala";
pub(super) const PASTE_ITEM: &str = "Yapıştır";
pub(super) const IMPORT: &str = "İçe aktar…";
pub(super) const UNDO: &str = "Geri al";
pub(super) const PREVIEW: &str = "Önizleme";
pub(super) const CHANGES: &str = "Değişiklikler";
pub(super) const FLOW: &str = "İş akışı";
pub(super) const PROPERTIES: &str = "Özellikler";
pub(super) const REDO: &str = "Yinele";
/// The steps the copy's history keeps.
const HISTORY: usize = 200;

/// A rule of an item the window edits (the expression builder writes it back).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    Visible(String),
    Required(String),
    ReadOnly(String),
    Check(String, usize),
    /// A field's default as an expression (docs/adr/0402 §1).
    Default(String),
    /// A field's calculation.
    Calculate(String),
    /// What a listed field offers (`@secenek` is each listed value).
    ChoiceFilter(String),
    /// The filter of a field's list from another layer (docs/adr/0404 §1).
    LookupFilter(String),
}

impl Rule {
    pub(crate) fn item(&self) -> &str {
        match self {
            Rule::Visible(i)
            | Rule::Required(i)
            | Rule::ReadOnly(i)
            | Rule::Check(i, _)
            | Rule::Default(i)
            | Rule::Calculate(i)
            | Rule::ChoiceFilter(i)
            | Rule::LookupFilter(i) => i,
        }
    }

    /// The rule's place as the preflight names it.
    pub(super) fn path(&self) -> String {
        match self {
            Rule::Visible(_) => "visibleWhen".into(),
            Rule::Required(_) => "requiredWhen".into(),
            Rule::ReadOnly(_) => "readOnlyWhen".into(),
            Rule::Check(_, i) => format!("checks/{i}"),
            Rule::Default(_) => "defaultExpr".into(),
            Rule::Calculate(_) => "calculate".into(),
            Rule::ChoiceFilter(_) => "choiceFilter".into(),
            Rule::LookupFilter(_) => "lookup.filter".into(),
        }
    }
}

/// A text of an item the inspector edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Text {
    Label,
    Help,
    Placeholder,
    Default,
    Note,
    CheckMessage(usize),
    /// An attachments or related item's fewest and most (docs/adr/0407 §1, 0444 §1).
    AttachMin,
    AttachMax,
}

/// Whose eyes the designer's preview shows the record through (the CBS review's 6th item, docs/adr/9325).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PreviewRole {
    /// Düzenleyen: the record open for editing.
    #[default]
    Editor,
    /// Veri girişi: a record's attributes through the published form alone.
    Entry,
    /// Okuyan: the record read, nothing changed.
    Viewer,
}

impl PreviewRole {
    pub const ALL: [PreviewRole; 3] =
        [PreviewRole::Editor, PreviewRole::Entry, PreviewRole::Viewer];

    pub fn label(self) -> &'static str {
        match self {
            PreviewRole::Editor => "Düzenleyen",
            PreviewRole::Entry => "Veri girişi",
            PreviewRole::Viewer => "Okuyan",
        }
    }
}

impl std::fmt::Display for PreviewRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Önizleme kaynağı (docs/adr/9363): an empty record, or the record chosen (a drawing object of the form's layer, or a
/// row of its data layer chosen in the table or on the map).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewFrom {
    Empty,
    Selected,
}

impl PreviewFrom {
    pub const ALL: [PreviewFrom; 2] = [PreviewFrom::Empty, PreviewFrom::Selected];
}

impl std::fmt::Display for PreviewFrom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            PreviewFrom::Empty => "Boş kayıt",
            PreviewFrom::Selected => "Seçili kayıt",
        })
    }
}

/// A new form being made: its name and layer.
#[derive(Debug, Clone, Default)]
pub struct NewForm {
    pub(crate) name: String,
    pub(crate) layer: Option<String>,
}

/// The window.
#[derive(Debug, Clone, Default)]
pub struct Window {
    /// The chosen form.
    pub(crate) chosen: Option<String>,
    /// The copy of its draft the window edits, and the name typed.
    pub(crate) body: Option<FormBody>,
    pub(crate) name: String,
    /// The chosen item.
    pub(crate) item: Option<String>,
    pub(crate) dirty: bool,
    pub(crate) new_form: Option<NewForm>,
    /// The copy before each step, and the steps taken back (docs/adr/0403 §1).
    pub(crate) undo: Vec<FormBody>,
    pub(crate) redo: Vec<FormBody>,
    /// The text being typed into: its steps run as one.
    pub(crate) typing: Option<String>,
    /// The tabs and groups folded in the tree.
    pub(crate) folded: std::collections::BTreeSet<String>,
    /// The third column shows the preview instead of the chosen item's properties (§3).
    pub(crate) previewing: bool,
    /// Why the preview cannot be shown (the copy's preflight error).
    pub(crate) preview_error: Option<String>,
    /// The name a new scenario takes (docs/adr/0420).
    pub(crate) scenario_name: String,
    /// The third column shows what changed since the last release (docs/adr/0427).
    pub(crate) changes: bool,
    /// The third column shows the records' workflow (docs/adr/0428).
    pub(crate) flow: bool,
    /// The left column's palette (docs/adr/0441 §1).
    pub(crate) palette: Palette,
    /// The name the chosen item is kept under in the section library, and a review comment typed.
    pub(crate) section_name: String,
    pub(crate) comment_text: String,
    /// The draft kept on this device that differs from the form's (docs/adr/0441 §5): offered back.
    pub(crate) kept: Option<crate::forms::library::KeptDraft>,
    /// The records Yayınla would break, asked about before it publishes (docs/adr/0442 §2).
    pub(crate) breaking: Option<kentos_commands::FormBreaking>,
    /// Çeviriler (docs/adr/0443 §5): the language whose words are being written, and a new tag typed.
    pub(crate) language: Option<String>,
    pub(crate) new_language: String,
    /// Yeni alan in the fields' palette (docs/adr/9141): the name typed and the kind chosen (none: text).
    pub(crate) new_field: String,
    pub(crate) new_field_kind: Option<kentos_commands::LayerFieldKind>,
    /// Yeni alan on a data layer (docs/adr/9318): the column its table would get, asked before it is added.
    pub(crate) column_ask: Option<ColumnAsk>,
    /// The last column added to the source, said under Yeni alan apart from the form's draft (docs/adr/9363).
    pub(crate) column_done: Option<String>,
    /// A field's sections in the third column (Genel, Değer, Kurallar, Denetimler, Diğer) folded or opened away from
    /// their default: Genel open, the rest folded.
    pub(crate) toggled_sections: std::collections::BTreeSet<&'static str>,
    /// The properties pane's offset: the designer comes back from Değer listeleri where it was (docs/adr/9322).
    pub(crate) properties_offset: f32,
    /// Örnek kayıtla dene done: the preview showed a real record (a drawing object or a source's row), or a scenario was
    /// saved from it (docs/adr/9325, 9363); an empty record does not count.
    pub(crate) tried: bool,
    /// Önizleme kaynağı: Boş kayıt chosen, the selected record left aside (docs/adr/9363).
    pub(crate) preview_empty: bool,
    /// The role the preview shows the record to (docs/adr/9325).
    pub(crate) preview_role: PreviewRole,
}

/// Veri kaynağına sütun ekle, asked in the designer (docs/adr/9318): the data layer, the field its new column becomes,
/// the table and how many of its rows are empty in it (from `cad.layers.columns`' plan).
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnAsk {
    pub layer: String,
    pub field: kentos_commands::LayerField,
    pub table: String,
    pub rows: Option<u64>,
}

/// Which of an item's words a translation writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Label,
    Help,
    Placeholder,
    /// A listed value's label, by its code.
    Choice(String),
}

/// The left column's palettes (docs/adr/0441 §1): the layer's fields, the project's relations and
/// value lists, and the section library.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    #[default]
    Fields,
    Relations,
    Domains,
    Sections,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// The draft's write on this device ended (designer/draft.rs).
    DraftKept(Result<(), String>),
    /// Senaryolar (docs/adr/0420): the preview's values kept as a scenario, its name typed, one removed.
    SaveScenario,
    ScenarioName(String),
    RemoveScenario(usize),
    Choose(String),
    /// Form ayarları: no item chosen, the third column the form's own settings (its name, scope and switches).
    FormSettings,
    /// A field's section in the third column folded or opened (its name).
    InspectorSection(&'static str),
    NewForm,
    NewName(String),
    NewLayer(String),
    Create,
    CancelNew,
    SelectItem(String),
    AddTab,
    AddGroup,
    AddNote,
    AddField(String),
    /// Yeni alan (docs/adr/9141): its name typed, its kind chosen, and Oluştur: the layer's field made and put on the
    /// form at once.
    NewFieldName(String),
    NewFieldKind(kentos_commands::LayerFieldKind),
    CreateField,
    /// On a data layer (docs/adr/9318): the column asked is added to its table (Sütunu ekle), or not (Vazgeç).
    ConfirmColumn,
    CancelColumn,
    /// A related item (docs/adr/0404 §4) where the chosen item is.
    AddRelated,
    /// A reference to the parent through a project relation whose child is the form's layer
    /// (docs/adr/0440 §6).
    AddReference,
    /// The palette shown; an item made of a project relation (a related item where the form's layer is
    /// the parent, a reference where it is the child); the value lists' window (docs/adr/0441 §1).
    Palette(Palette),
    AddRelationItem(String),
    OpenDomains,
    /// Seçenek kaynağı › Proje listesi (docs/adr/9322): the chosen field's layer field linked to a project list
    /// (`cad.domains.edit`'s `link`); the draft's list from another layer dropped.
    LinkDomain(String),
    /// Liste oluştur ve bağla (docs/adr/9322): Değer listeleri on a new list for the chosen field, linked to it on Kaydet;
    /// the designer comes back as it was.
    NewDomainForField,
    /// The properties pane scrolled: its offset, restored when the designer comes back.
    PropertiesScrolled(f32),
    /// The preview's role (docs/adr/9325).
    PreviewRole(PreviewRole),
    /// Önizleme kaynağı chosen (docs/adr/9363).
    PreviewFrom(PreviewFrom),
    /// Kayıt seç…: the form's layer's table opened, its chosen row the preview's record.
    PickRecord,
    /// The section library (docs/adr/0441 §1): the chosen item kept under the name typed, a kept
    /// section put where the chosen item is.
    SectionName(String),
    SaveSection,
    InsertSection(usize),
    /// Review comments (docs/adr/0441 §5): the text typed, kept on the chosen item (else the form),
    /// one settled or opened again.
    CommentText(String),
    AddComment,
    ResolveComment(u32, bool),
    /// Yayınla over the records it breaks, or not (docs/adr/0442 §2).
    PublishAnyway,
    /// Çeviriler (docs/adr/0443 §5): a new language's tag typed, added, chosen, removed; a word written
    /// (the form's name with no item).
    LanguageText(String),
    LanguageAdd,
    LanguagePick(String),
    LanguageRemove(String),
    Translate(Option<String>, Said, String),
    /// Satır satır (docs/adr/0443 §6): a two-column group filled a row at a time.
    Across(bool),
    DropPublish,
    /// The draft kept on this device taken back, or let go.
    RestoreDraft,
    DropKept,
    /// Bölücü and Eylem (docs/adr/0441 §2, §6); an action's processing tool by its id.
    AddDivider,
    AddAction,
    PinnedTool(String),
    /// An action's kind, its workflow step and where its tool runs (docs/adr/0442 §5, §6).
    ActionKind(kentos_commands::ActionKind),
    ActionStep(String),
    ActionRuns(kentos_commands::ActionRuns),
    /// A related item made of a project relation: its layer and field.
    RelatedFrom(String),
    /// An attachments item (docs/adr/0407 §1) where the chosen item is.
    AddAttachments,
    /// Konum (docs/adr/0433): the record's place.
    AddLocation,
    /// What an attachments item counts and adds.
    Accept(kentos_commands::AttachmentAccept),
    /// A text field offers the layer's values (docs/adr/0407 §3).
    Suggest(bool),
    /// Yansıma (docs/adr/0437): the chosen field item shown again, read-only, right after it.
    AddMirror,
    /// Kopyala and Yapıştır (docs/adr/0437): the chosen item with what it holds, into this or another form.
    CopyItem,
    PasteItem,
    /// A field's list from another layer: its layer, none for the field's own list.
    LookupLayer(Option<String>),
    /// The list's key (`$uid`: the object's persistent id) and its label's field.
    LookupKey(String),
    LookupLabel(Option<String>),
    /// The list's order, columns, page, duplicates, geometry, copies and stamp (docs/adr/0439).
    Lookup(LookupEdit),
    /// A searched list's letters before it searches (docs/adr/0439 §6).
    MinSearch(String),
    /// The chain: a match added, its two fields, one removed.
    AddMatch,
    MatchField(usize, String),
    MatchRecord(usize, String),
    RemoveMatch(usize),
    /// A related item's layer and field.
    RelatedLayer(String),
    RelatedField(String),
    /// The chosen item shown in a subtype, or no longer (docs/adr/0426): its visibility rule rewritten.
    ShowInKind(String),
    /// A related item shown as a list or a table (docs/adr/0425).
    RelatedView(kentos_commands::RelatedView),
    /// A field of the other layer taken into the table's columns, or out of them.
    RelatedColumn(String),
    /// A related item's action offered or not (docs/adr/0762 §5).
    RelatedAction(kentos_commands::RelatedAction),
    Move(i32),
    /// An item dragged onto another in the tree, by their places in the tree's order.
    Drop(usize, usize, kentos_ui::widget::tree_view::Place),
    /// A tab or group folded or unfolded in the tree.
    Fold(String),
    Undo,
    Redo,
    /// The third column: the properties (`false`) or the preview.
    Preview(bool),
    /// The third column: what changed since the last release (docs/adr/0427).
    Changes,
    /// The third column: the records' workflow (docs/adr/0428).
    Flow,
    /// İş akışı: made (with the first listed field and its first two states) or taken away.
    WorkflowAdd,
    WorkflowRemove,
    WorkflowField(String),
    WorkflowInitial(String),
    WorkflowLocked(String),
    /// A draft state taken in or out (docs/adr/0432).
    WorkflowDraft(String),
    /// The text field each step appends its line to (docs/adr/0429); none: no log.
    WorkflowLog(Option<String>),
    StepAdd,
    StepRemove(usize),
    StepLabel(usize, String),
    StepFrom(usize, String),
    StepTo(usize, String),
    StepValid(usize, bool),
    StepReason(usize, Option<String>),
    /// Hesapları yenile on the chosen form (docs/adr/0421).
    Recompute,
    /// Dışa aktar… and İçe aktar… (docs/adr/0435): the form as a package file.
    Export,
    Exported(Option<std::path::PathBuf>),
    Import,
    Imported(Option<(String, String)>),
    /// Kayıtları denetle on the chosen form (docs/adr/0406 §1).
    Audit,
    RemoveItem,
    Text(Text, String),
    Widget(Option<FormWidget>),
    Required(bool),
    ReadOnly(bool),
    /// A field's value is not repeated on the layer.
    Unique(bool),
    /// The calculation may be typed over (docs/adr/0417).
    Overridable(bool),
    /// A new record starts with the session's last value.
    ReuseLast(bool),
    /// Örneklerde gizle (docs/adr/0443 §2).
    Redact(bool),
    /// A check's failure is a warning, not an error.
    CheckWarning(usize, bool),
    /// When a check is asked (docs/adr/0438 §2): none as the value changes.
    CheckMoment(usize, Option<kentos_commands::CheckMoment>),
    /// A group starts closed.
    Collapsed(bool),
    /// The fields a record hides are emptied (the form's setting).
    ClearHidden(bool),
    /// Adım adım (docs/adr/0437).
    Steps(bool),
    /// Kapsam (docs/adr/0539): the records a Veri girişi reaches through the form; empty: all.
    Scope(String),
    Columns(u8),
    RuleText(Rule, String),
    Builder(Rule),
    AddCheck,
    RemoveCheck(usize),
    Name(String),
    Save,
    Publish,
    Enforce(bool),
    /// Yayından kaldır (`true`) or Yeniden yayına al (docs/adr/0445 §1).
    Withdraw(bool),
    RemoveForm,
    Cancel,
}

pub(super) fn msg(event: Event) -> Message {
    Message::Gis(gis::Event::Forms(event))
}

// ── The body's edits: pure, on the window's copy ─────────────────────────

/// The item of `id`, anywhere in `items`.
pub fn find<'a>(items: &'a [FormItem], id: &str) -> Option<&'a FormItem> {
    items.iter().find_map(|i| {
        if i.id() == id {
            Some(i)
        } else {
            find(i.items(), id)
        }
    })
}

/// An edit of a field's list from another layer (docs/adr/0439).
#[derive(Clone, Debug)]
pub enum LookupEdit {
    ColumnAdd(String),
    ColumnRemove(usize),
    /// The field it sorts by; none: the labels.
    Sort(Option<String>),
    Descending(bool),
    /// The page as typed; empty: every value.
    Limit(String),
    /// A link of the chain compared folded.
    Fold(usize, bool),
    Duplicates(kentos_commands::LookupDuplicates),
    /// The relation to the record's geometry; none: not spatial.
    Spatial(Option<kentos_commands::LookupRelation>),
    /// The tolerance as typed.
    Tolerance(String),
    CopyAdd,
    CopyFrom(usize, String),
    CopyTo(usize, String),
    CopyRemove(usize),
    /// The record's field told where a copy came from.
    Stamp(Option<String>),
}

impl LookupEdit {
    /// The edit made on `l`.
    fn apply(&self, l: &mut kentos_commands::FormLookup) {
        match self {
            LookupEdit::ColumnAdd(key) => {
                if !l.columns.contains(key)
                    && l.columns.len() < kentos_commands::MOST_LOOKUP_COLUMNS
                {
                    l.columns.push(key.clone());
                }
            }
            LookupEdit::ColumnRemove(i) => {
                if *i < l.columns.len() {
                    l.columns.remove(*i);
                }
            }
            LookupEdit::Sort(field) => {
                l.sort = field.clone().map(|field| kentos_commands::LookupSort {
                    field,
                    descending: l.sort.as_ref().is_some_and(|s| s.descending),
                });
            }
            LookupEdit::Descending(on) => {
                if let Some(s) = l.sort.as_mut() {
                    s.descending = *on;
                }
            }
            LookupEdit::Limit(text) => {
                l.limit = text.trim().parse::<u32>().ok().filter(|n| *n > 0);
            }
            LookupEdit::Fold(i, on) => {
                if let Some(m) = l.matches.get_mut(*i) {
                    m.fold = *on;
                }
            }
            LookupEdit::Duplicates(d) => l.duplicates = *d,
            LookupEdit::Spatial(relation) => {
                l.spatial = relation.map(|relation| kentos_commands::LookupSpatial {
                    relation,
                    tolerance: l.spatial.as_ref().and_then(|s| s.tolerance),
                });
            }
            LookupEdit::Tolerance(text) => {
                if let Some(s) = l.spatial.as_mut() {
                    s.tolerance = text
                        .trim()
                        .replace(',', ".")
                        .parse::<f64>()
                        .ok()
                        .filter(|t| t.is_finite() && *t > 0.0);
                }
            }
            LookupEdit::CopyAdd => l.copy.push(kentos_commands::LookupCopy {
                from: String::new(),
                to: String::new(),
            }),
            LookupEdit::CopyFrom(i, key) => {
                if let Some(c) = l.copy.get_mut(*i) {
                    c.from = key.clone();
                }
            }
            LookupEdit::CopyTo(i, key) => {
                if let Some(c) = l.copy.get_mut(*i) {
                    c.to = key.clone();
                }
            }
            LookupEdit::CopyRemove(i) => {
                if *i < l.copy.len() {
                    l.copy.remove(*i);
                }
            }
            LookupEdit::Stamp(key) => l.stamp = key.clone(),
        }
    }
}

fn find_mut<'a>(items: &'a mut [FormItem], id: &str) -> Option<&'a mut FormItem> {
    for i in items.iter_mut() {
        if i.id() == id {
            return Some(i);
        }
        if let Some(found) = i.items_mut().and_then(|xs| find_mut(xs, id)) {
            return Some(found);
        }
    }
    None
}

/// The list holding `id` and its place there.
fn holder_mut<'a>(
    items: &'a mut Vec<FormItem>,
    id: &str,
) -> Option<(&'a mut Vec<FormItem>, usize)> {
    if let Some(at) = items.iter().position(|i| i.id() == id) {
        return Some((items, at));
    }
    for i in items.iter_mut() {
        if let Some(found) = i.items_mut().and_then(|xs| holder_mut(xs, id)) {
            return Some(found);
        }
    }
    None
}

/// Every item id of the body.
fn ids(items: &[FormItem]) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(xs: &[FormItem], out: &mut Vec<String>) {
        for i in xs {
            out.push(i.id().to_owned());
            walk(i.items(), out);
        }
    }
    walk(items, &mut out);
    out
}

/// The keys the body's field items name.
pub(super) fn bound(items: &[FormItem]) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(xs: &[FormItem], out: &mut Vec<String>) {
        for i in xs {
            if let FormItem::Field(f) = i {
                out.push(f.field.clone());
            }
            walk(i.items(), out);
        }
    }
    walk(items, &mut out);
    out
}

fn has_tabs(body: &FormBody) -> bool {
    body.items
        .first()
        .is_some_and(|i| matches!(i, FormItem::Tab { .. }))
}

/// Where a new item goes: into the chosen tab or group, after the chosen field or note, else the
/// first tab or the top.
fn place(body: &mut FormBody, chosen: Option<&str>, item: FormItem) {
    if let Some(id) = chosen {
        let container = matches!(
            find(&body.items, id),
            Some(FormItem::Tab { .. } | FormItem::Group { .. })
        );
        if container {
            if let Some(xs) = find_mut(&mut body.items, id).and_then(FormItem::items_mut) {
                xs.push(item);
                return;
            }
        } else if let Some((xs, at)) = holder_mut(&mut body.items, id) {
            xs.insert(at + 1, item);
            return;
        }
    }
    match body.items.first_mut() {
        Some(tab @ FormItem::Tab { .. }) => tab.items_mut().expect("a tab holds items").push(item),
        _ => body.items.push(item),
    }
}

/// A copied item as `body` takes it (docs/adr/0437): every id made fresh in `body`, its fields bound to
/// `to`'s by key, else by name; a tab only into a form of tabs, another item only into one.
fn pasted(
    body: &FormBody,
    item: FormItem,
    from: &[kentos_commands::LayerField],
    to: &[kentos_commands::LayerField],
) -> Result<FormItem, String> {
    let tabbed = has_tabs(body);
    if matches!(item, FormItem::Tab { .. }) && !tabbed && !body.items.is_empty() {
        return Err("Sekme yalnız sekmeli bir forma yapıştırılır; önce bir sekme ekleyin.".into());
    }
    let mut taken = ids(&body.items);
    fn fresh(item: &mut FormItem, taken: &mut Vec<String>) {
        let id = kentos_forms::item_id_of(item.id(), taken);
        taken.push(id.clone());
        match item {
            FormItem::Tab { id: own, items, .. } | FormItem::Group { id: own, items, .. } => {
                *own = id;
                for i in items {
                    fresh(i, taken);
                }
            }
            FormItem::Field(f) => f.id = id,
            FormItem::Note { id: own, .. }
            | FormItem::Related { id: own, .. }
            | FormItem::Attachments { id: own, .. }
            | FormItem::Location { id: own, .. }
            | FormItem::Divider { id: own, .. }
            | FormItem::Action { id: own, .. } => *own = id,
        }
    }
    let mut item = item;
    fresh(&mut item, &mut taken);
    let pairs: Vec<kentos_forms::field_refs::Rebind> = from
        .iter()
        .filter_map(|f| {
            let t = to
                .iter()
                .find(|t| t.key() == f.key())
                .or_else(|| to.iter().find(|t| t.name == f.name))?;
            Some(kentos_forms::field_refs::Rebind {
                from_key: f.key().to_owned(),
                from_name: f.name.clone(),
                to_key: t.key().to_owned(),
                to_name: t.name.clone(),
            })
        })
        .collect();
    let mut holder = FormBody {
        translations: Default::default(),
        scope: None,
        revision: 1,
        items: vec![item],
        clear_hidden: false,
        tests: Vec::new(),
        workflow: None,
        steps: false,
    };
    kentos_forms::field_refs::rebind_body(&mut holder, &pairs);
    Ok(holder.items.remove(0))
}

/// A new tab: the first one gathers what the top had (“Genel”).
fn add_tab(body: &mut FormBody) -> String {
    let mut taken = ids(&body.items);
    if !has_tabs(body) && !body.items.is_empty() {
        let id = kentos_forms::item_id_of("genel", &taken);
        taken.push(id.clone());
        let items = std::mem::take(&mut body.items);
        body.items.push(FormItem::Tab {
            id,
            label: "Genel".into(),
            items,
            visible_when: None,
        });
    }
    let n = body.items.len() + 1;
    let label = format!("Sekme {n}");
    let id = kentos_forms::item_id_of(&label, &taken);
    body.items.push(FormItem::Tab {
        id: id.clone(),
        label,
        items: Vec::new(),
        visible_when: None,
    });
    id
}

/// Moves the item `by` places in its list.
fn shift(body: &mut FormBody, id: &str, by: i32) {
    if let Some((xs, at)) = holder_mut(&mut body.items, id) {
        let to = at as i64 + i64::from(by);
        if (0..xs.len() as i64).contains(&to) {
            xs.swap(at, to as usize);
        }
    }
}

/// Moves `source` before, after or into `target` (docs/adr/0403 §2), or says why the form's shape
/// does not take it.
pub(super) fn move_item(
    body: &mut FormBody,
    source: &str,
    target: &str,
    place: kentos_ui::widget::tree_view::Place,
) -> Result<(), &'static str> {
    use kentos_ui::widget::tree_view::Place;
    if source == target {
        return Err("Öğe kendi üstüne bırakılamaz.");
    }
    let moved = find(&body.items, source).ok_or("Taşınan öğe formda yok.")?;
    if find(moved.items(), target).is_some() {
        return Err("Bir sekme ya da grup kendi içine taşınamaz.");
    }
    let is_tab = matches!(moved, FormItem::Tab { .. });
    let tabbed = has_tabs(body);
    let target_item = find(&body.items, target).ok_or("Hedef öğe formda yok.")?;
    let target_top = body.items.iter().any(|i| i.id() == target);
    match place {
        Place::Into => {
            if !matches!(target_item, FormItem::Tab { .. } | FormItem::Group { .. }) {
                return Err("Öğe yalnız bir sekmenin ya da grubun içine bırakılır.");
            }
            if is_tab {
                return Err("Sekme yalnız en üstte, sekmeler arasında olur.");
            }
        }
        Place::Before | Place::After => {
            if is_tab && !target_top {
                return Err("Sekme yalnız en üstte, sekmeler arasında olur.");
            }
            if tabbed && !is_tab && target_top {
                return Err("Sekmeli formda öğeler bir sekmenin içinde olur.");
            }
        }
    }
    let item = {
        let (xs, at) = holder_mut(&mut body.items, source).ok_or("Taşınan öğe formda yok.")?;
        xs.remove(at)
    };
    match place {
        Place::Into => {
            find_mut(&mut body.items, target)
                .and_then(FormItem::items_mut)
                .ok_or("Hedef öğe formda yok.")?
                .push(item);
        }
        Place::Before | Place::After => {
            let (xs, at) = holder_mut(&mut body.items, target).ok_or("Hedef öğe formda yok.")?;
            xs.insert(if place == Place::After { at + 1 } else { at }, item);
        }
    }
    Ok(())
}

/// The id of the item at `index` in the tree's order (depth first).
pub(crate) fn id_at(body: &FormBody, index: usize) -> Option<String> {
    ids(&body.items).into_iter().nth(index)
}

/// Two copies of a form's draft are the same form, whatever their revision.
pub(crate) fn same_form(a: &FormBody, b: &FormBody) -> bool {
    a.items == b.items
        && a.clear_hidden == b.clear_hidden
        && a.translations == b.translations
        && a.scope == b.scope
}

fn remove(body: &mut FormBody, id: &str) {
    if let Some((xs, at)) = holder_mut(&mut body.items, id) {
        xs.remove(at);
    }
}

/// The issues of the body over the layer's fields.
impl App {
    /// The issues of the copy over the layer's fields, the project's `@` values and the other layers
    /// it reads known (docs/adr/0404).
    pub(crate) fn issues_of(&self, body: &FormBody, fields: &[LayerField]) -> Vec<FormIssue> {
        let world = self
            .document
            .as_ref()
            .map(|d| d.model.form_world(body))
            .unwrap_or_default();
        let mut issues =
            kentos_forms::preflight_in(body, fields, &self.expression_variables(), &world);
        // An action's tool this host does not have (docs/adr/0441 §6), an extension's tool not pinned to the
        // extension installed (docs/adr/8057 §12): the host's checks, not the core's.
        for (_, item) in body.walk() {
            let FormItem::Action {
                id,
                tool: Some(tool),
                pin,
                ..
            } = item
            else {
                continue;
            };
            let warning = |code: &str, message: String| FormIssue {
                code: code.into(),
                severity: kentos_commands::FormSeverity::Warning,
                item: Some(id.clone()),
                field: None,
                rule: None,
                message,
            };
            if let crate::extensions::PinnedTool::Unavailable(why) =
                self.pinned_tool_state(tool, pin.as_ref())
            {
                issues.push(warning(
                    kentos_forms::codes::ACTION_UNKNOWN,
                    format!("{why} Düğme formda kapalı görünür."),
                ));
            } else if let Some(drift) = self.tool_pin_drift(tool, pin.as_ref()) {
                issues.push(warning(kentos_forms::codes::ACTION_PIN, drift));
            }
        }
        issues
    }

    /// The fields the form's items name that the data layer's table does not have (docs/adr/9318): each an error that
    /// keeps the form from being published, said with the way out. None where the layer is not a data layer, or its table
    /// cannot be read now (the table's read says that itself). The driver keeps the table's shape: no read a frame.
    pub(crate) fn source_issues(&self, layer: &str, body: &FormBody) -> Vec<FormIssue> {
        let Some(node) = self
            .document
            .as_ref()
            .and_then(|d| d.model.layers().get(layer))
        else {
            return Vec::new();
        };
        let Some(data) = &node.data else {
            return Vec::new();
        };
        let Ok(schema) = kentos_data::registry()
            .source(&data.address)
            .and_then(|s| s.schema(&data.table))
        else {
            return Vec::new();
        };
        body.walk()
            .iter()
            .filter_map(|(_, item)| {
                let FormItem::Field(f) = item else {
                    return None;
                };
                let name = node.fields.iter().find(|lf| lf.key() == f.field).map_or(f.field.as_str(), |lf| lf.name.as_str());
                schema.field(name).is_none().then(|| FormIssue {
                    code: kentos_forms::codes::FIELD_NOT_IN_SOURCE.into(),
                    severity: kentos_commands::FormSeverity::Error,
                    item: Some(f.id.clone()),
                    field: Some(f.field.clone()),
                    rule: None,
                    message: format!(
                        "“{name}” alanı “{}” katmanının tablosunda yok: bu formla kayıt yazılamaz. Alanlar'da Kaynak şemasını yenile ile alanı katmandan çıkarın ya da sütunu tabloya ekleyin.",
                        node.name
                    ),
                })
            })
            .collect()
    }

    /// Formlar (`data.forms`): the window, on `form` or the first.
    pub(crate) fn open_forms(&mut self, form: Option<String>) {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return;
        }
        let mut w = Window::default();
        let chosen = form.or_else(|| self.project_forms().first().map(|f| f.id.clone()));
        if let Some(id) = chosen {
            self.choose_into(&mut w, &id);
        }
        self.gis.forms_window = Some(w);
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::Forms));
    }

    /// Formlar… on a layer: its first form, or a new one for it.
    pub(crate) fn open_forms_for_layer(&mut self, layer: &str) {
        let form = self
            .project_forms()
            .iter()
            .find(|f| f.layer == layer)
            .map(|f| f.id.clone());
        let new = form.is_none();
        self.open_forms(form);
        if new && let Some(w) = self.gis.forms_window.as_mut() {
            w.new_form = Some(NewForm {
                name: String::new(),
                layer: Some(layer.to_owned()),
            });
        }
    }

    fn choose_into(&self, w: &mut Window, id: &str) {
        if let Some(f) = self.project_forms().iter().find(|f| f.id == id) {
            w.chosen = Some(f.id.clone());
            w.body = Some(f.draft.clone());
            w.name = f.name.clone();
            w.item = None;
            w.dirty = false;
            w.new_form = None;
            w.undo.clear();
            w.redo.clear();
            w.typing = None;
            // A draft kept on this device that is not the form's: offered back (docs/adr/0441 §5).
            w.kept = self
                .gis
                .form_files
                .kept_draft(&self.form_project_key(), &f.id)
                .filter(|k| k.body.items != f.draft.items || k.name != f.name);
        }
    }

    /// The key the open project's drafts are kept under on this device: its id, else its file's name,
    /// else the session's.
    pub(crate) fn form_project_key(&self) -> String {
        let doc = self.document.as_ref();
        doc.and_then(|d| d.model.project_id())
            .map(|id| id.to_string())
            .or_else(|| {
                doc.and_then(|d| d.path.as_ref())
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| format!("oturum-{}", doc.map_or(0, |d| d.session)))
    }

    /// The chosen form's layer's subtype field (its name) and its subtypes' codes, in their order.
    pub(crate) fn forms_sorter(&self) -> Option<(String, Vec<String>)> {
        let form = self.chosen_form()?;
        let node = self.document.as_ref()?.model.layers().get(&form.layer)?;
        let subtypes = node.subtypes.as_ref()?;
        let sorter = subtypes.sorter(&node.fields)?;
        Some((
            sorter.name.clone(),
            subtypes.types.iter().map(|t| t.code.clone()).collect(),
        ))
    }

    pub(crate) fn chosen_form(&self) -> Option<&ProjectForm> {
        let id = self.gis.forms_window.as_ref()?.chosen.as_deref()?;
        self.project_forms().iter().find(|f| f.id == id)
    }

    /// Hesapları yenile (docs/adr/0421): `cad.forms.recompute` through the form's latest release, its
    /// draft when it has none; one undo step.
    fn recompute_form(&mut self, form: &ProjectForm) {
        if let Some(locked) = self.forms_locked() {
            self.warn(locked);
            return;
        }
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let input = kentos_commands::FormsRecompute {
            form: form.id.clone(),
            draft: form.releases.is_empty(),
            moment: None,
            user: None,
            expected_revision: None,
        };
        // A calculation calling an extension's function waits for its answers (docs/adr/8057 §8).
        let recompute = || {
            kentos_native_application::forms_recompute::execute(
                &mut ExecutionContext::new(&mut doc.model),
                input,
            )
        };
        let result = match kentos_processing::external::expression_calls() {
            Some(waiting) => kentos_forms::answering_with(waiting, recompute),
            None => recompute(),
        };
        if let Some(done) = self.answered(result) {
            let said = match (done.changed.len(), done.failed.len()) {
                (0, 0) => format!(
                    "“{}” formunun hesapları güncel: {} kayıt değişmedi.",
                    form.name, done.checked
                ),
                (n, 0) => format!(
                    "“{}” formuyla {n} / {} kaydın hesabı yenilendi.",
                    form.name, done.checked
                ),
                (n, f) => format!(
                    "“{}” formuyla {n} / {} kaydın hesabı yenilendi; {f} kayıt hesabı sığmadığı için olduğu gibi kaldı.",
                    form.name, done.checked
                ),
            };
            let level = if done.failed.is_empty() {
                Level::Success
            } else {
                Level::Warn
            };
            self.say(level, said);
        }
    }

    /// `cad.forms.edit` on the open drawing.
    pub(crate) fn edit_forms(&mut self, edit: FormsOp) -> Option<FormsEdited> {
        if let Some(locked) = self.forms_locked() {
            self.warn(locked);
            return None;
        }
        let doc = self.document.as_mut()?;
        let result = forms_edit::execute(
            &mut ExecutionContext::new(&mut doc.model),
            FormsEdit {
                edit,
                expected_revision: None,
            },
        );
        self.answered(result)
    }

    /// Writes the window's copy and its name; whether everything went in.
    fn save_form(&mut self) -> bool {
        let Some(w) = self.gis.forms_window.clone() else {
            return false;
        };
        let (Some(id), Some(body)) = (w.chosen.clone(), w.body.clone()) else {
            return false;
        };
        let Some(form) = self.chosen_form().cloned() else {
            return false;
        };
        if w.dirty
            && self
                .edit_forms(FormsOp::Update {
                    id: id.clone(),
                    body: FormBody {
                        revision: form.draft.revision,
                        ..body
                    },
                })
                .is_none()
        {
            return false;
        }
        if w.name.trim() != form.name
            && self
                .edit_forms(FormsOp::Rename {
                    id: id.clone(),
                    name: w.name.clone(),
                })
                .is_none()
        {
            return false;
        }
        // The copy follows the draft as it was kept; the device's copy is no longer needed.
        self.drop_form_draft(&id);
        let mut fresh = w;
        self.choose_into(&mut fresh, &id);
        fresh.item = self.gis.forms_window.as_ref().and_then(|w| w.item.clone());
        self.gis.forms_window = Some(fresh);
        true
    }

    /// An event of the window, its copy's change kept in the history (docs/adr/0403 §1).
    pub(crate) fn forms_event(&mut self, event: Event) -> Task<Message> {
        if let Event::DropPublish = event {
            if let Some(w) = self.gis.forms_window.as_mut() {
                w.breaking = None;
            }
            return Task::none();
        }
        match event {
            // A draft's write answers whether the window is still there or not.
            Event::DraftKept(written) => return self.form_draft_kept(written),
            Event::Undo => return self.forms_history(true),
            Event::Redo => return self.forms_history(false),
            Event::Export => return self.export_form(),
            Event::Exported(path) => {
                self.form_exported(path);
                return Task::none();
            }
            Event::Import => return self.import_form(),
            Event::Imported(read) => {
                self.form_imported(read);
                return Task::none();
            }
            _ => {}
        }
        let typing = match &event {
            Event::Text(which, _) => Some(format!(
                "{:?}:{which:?}",
                self.gis.forms_window.as_ref().and_then(|w| w.item.clone())
            )),
            Event::RuleText(rule, _) => Some(format!("{rule:?}")),
            // A word of a translation typed runs as one step (docs/adr/0443 §5).
            Event::Translate(item, said, _) => Some(format!(
                "translate:{:?}:{item:?}:{said:?}",
                self.gis
                    .forms_window
                    .as_ref()
                    .and_then(|w| w.language.clone())
            )),
            _ => None,
        };
        let before = self
            .gis
            .forms_window
            .as_ref()
            .and_then(|w| Some((w.chosen.clone(), w.body.clone()?)));
        let task = self.forms_step(event);
        self.refresh_preview();
        if let Some(w) = self.gis.forms_window.as_mut() {
            match before {
                Some((chosen, old))
                    if w.dirty
                        && w.chosen == chosen
                        && w.body.as_ref().is_some_and(|b| !same_form(b, &old)) =>
                {
                    if typing.is_none() || w.typing != typing {
                        w.undo.push(old);
                        if w.undo.len() > HISTORY {
                            w.undo.remove(0);
                        }
                    }
                    w.redo.clear();
                    w.typing = typing;
                }
                _ => {
                    if typing.is_none() {
                        w.typing = None;
                    }
                }
            }
        }
        task
    }

    /// Geri al (`back`) or Yinele on the copy.
    fn forms_history(&mut self, back: bool) -> Task<Message> {
        let saved = self.chosen_form().map(|f| f.draft.clone());
        let Some(w) = self.gis.forms_window.as_mut() else {
            return Task::none();
        };
        let Some(now) = w.body.clone() else {
            return Task::none();
        };
        let (from, to) = if back {
            (&mut w.undo, &mut w.redo)
        } else {
            (&mut w.redo, &mut w.undo)
        };
        let Some(then) = from.pop() else {
            return Task::none();
        };
        to.push(now);
        w.dirty = saved.as_ref().is_none_or(|s| !same_form(s, &then));
        if w.item
            .as_deref()
            .is_some_and(|id| find(&then.items, id).is_none())
        {
            w.item = None;
        }
        w.body = Some(then);
        w.typing = None;
        self.refresh_preview();
        Task::none()
    }

    /// The preview follows the copy (docs/adr/0403 §3), and the record chosen (a data layer's row as its values come,
    /// docs/adr/9363).
    pub(crate) fn refresh_preview(&mut self) {
        let Some(w) = self.gis.forms_window.as_ref() else {
            self.gis.form_preview = None;
            return;
        };
        let (true, Some(body), Some(form)) = (w.previewing, w.body.clone(), w.chosen.clone())
        else {
            self.gis.form_preview = None;
            return;
        };
        let error = self.rebuild_preview(&body, &form).err();
        if error.is_some() {
            self.gis.form_preview = None;
        }
        // Okuyan: the record read, nothing changed in the preview either (docs/adr/9325).
        let role = self.gis.forms_window.as_ref().map(|w| w.preview_role);
        if role == Some(PreviewRole::Viewer)
            && let Some(e) = self.gis.form_preview.as_mut()
        {
            e.read_only = true;
            e.read_why =
                Some("Okuyan rolü kaydı okur; formda hiçbir şeyi değiştiremez.".to_owned());
        }
        // Örnek kayıtla dene is done by a real record only (docs/adr/9363).
        let real = self
            .gis
            .form_preview
            .as_ref()
            .is_some_and(|e| e.has_record() || e.row.is_some());
        if let Some(w) = self.gis.forms_window.as_mut() {
            w.preview_error = error;
            w.tried |= real;
        }
    }

    /// The window's controls by their words (a trace's `dialog` step).
    pub(crate) fn forms_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        let Some(w) = &self.gis.forms_window else {
            return Err(format!("{TITLE} penceresi açık değil"));
        };
        Ok(match control {
            Control::Fill(NAME, text) => Some(msg(Event::Name(text.to_owned()))),
            Control::Press(SAVE) => Some(msg(Event::Save)),
            Control::Press(PUBLISH) => Some(msg(Event::Publish)),
            Control::Press(CANCEL) => Some(msg(Event::Cancel)),
            Control::Press(NEW_FORM) => Some(msg(Event::NewForm)),
            Control::Press(CREATE) => Some(msg(Event::Create)),
            Control::Press(ADD_TAB) => Some(msg(Event::AddTab)),
            Control::Press(ADD_GROUP) => Some(msg(Event::AddGroup)),
            Control::Press(ADD_NOTE) => Some(msg(Event::AddNote)),
            Control::Press(ADD_RELATED | RELATED_RECORDS) => Some(msg(Event::AddRelated)),
            Control::Press(FORM_SETTINGS) => Some(msg(Event::FormSettings)),
            Control::Press(ADD_REFERENCE) => Some(msg(Event::AddReference)),
            Control::Press(ADD_DIVIDER) => Some(msg(Event::AddDivider)),
            Control::Press(SAVE_SECTION) => Some(msg(Event::SaveSection)),
            Control::Press(ADD_COMMENT) => Some(msg(Event::AddComment)),
            Control::Press(RESTORE_DRAFT) => Some(msg(Event::RestoreDraft)),
            Control::Press(DROP_KEPT) => Some(msg(Event::DropKept)),
            Control::Press(PUBLISH_ANYWAY) => Some(msg(Event::PublishAnyway)),
            Control::Press(PALETTE_RELATIONS) => Some(msg(Event::Palette(Palette::Relations))),
            Control::Press(PALETTE_SECTIONS) => Some(msg(Event::Palette(Palette::Sections))),
            Control::Fill("Yorum", text) => Some(msg(Event::CommentText(text.to_owned()))),
            Control::Fill("Bölümün adı", text) => {
                Some(msg(Event::SectionName(text.to_owned())))
            }
            Control::Press(ADD_ACTION) => Some(msg(Event::AddAction)),
            Control::Press(ADD_ATTACHMENTS) => Some(msg(Event::AddAttachments)),
            Control::Press(AUDIT) => Some(msg(Event::Audit)),
            Control::Press(ENFORCE) => self.chosen_form().map(|f| msg(Event::Enforce(!f.enforce))),
            Control::Press(UNDO) => Some(msg(Event::Undo)),
            Control::Press(REDO) => Some(msg(Event::Redo)),
            Control::Press(words) => {
                if let Some(f) = self.project_forms().iter().find(|f| f.name == words) {
                    Some(msg(Event::Choose(f.id.clone())))
                } else if let Some(id) = w.body.as_ref().and_then(|b| item_named(&b.items, words)) {
                    Some(msg(Event::SelectItem(id)))
                } else {
                    return Err(format!("“{TITLE}” penceresinde “{words}” düğmesi yok"));
                }
            }
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }

    /// The window's keys (docs/adr/0403 §1): Ctrl+Z and Ctrl+Y step through the copy's history,
    /// Ctrl+S is Kaydet.
    pub(crate) fn forms_key(&mut self, press: &crate::keys::KeyPress) -> Option<Task<Message>> {
        match crate::keys::chord(press).as_deref() {
            Some("Ctrl+Z") => Some(self.forms_event(Event::Undo)),
            Some("Ctrl+Y" | "Ctrl+Shift+Z") => Some(self.forms_event(Event::Redo)),
            Some("Ctrl+S") => Some(self.forms_event(Event::Save)),
            // The chosen item moved with the keyboard (docs/adr/0437), as Yukarı and Aşağı move it.
            Some("Alt+Up")
                if self
                    .gis
                    .forms_window
                    .as_ref()
                    .is_some_and(|w| w.item.is_some()) =>
            {
                Some(self.forms_event(Event::Move(-1)))
            }
            Some("Alt+Down")
                if self
                    .gis
                    .forms_window
                    .as_ref()
                    .is_some_and(|w| w.item.is_some()) =>
            {
                Some(self.forms_event(Event::Move(1)))
            }
            _ => None,
        }
    }

    /// The expression builder's Tamam: a rule's text back into the window's copy.
    pub(crate) fn form_rule_written(&mut self, rule: Rule, text: String) -> Task<Message> {
        self.forms_event(Event::RuleText(rule, text))
    }
}

/// The item whose id or label is `words`.
fn item_named(items: &[FormItem], words: &str) -> Option<String> {
    items.iter().find_map(|i| {
        let label = match i {
            FormItem::Tab { label, .. } => Some(label.as_str()),
            FormItem::Group { label, .. } => label.as_deref(),
            FormItem::Field(f) => f.label.as_deref().or(Some(f.field.as_str())),
            FormItem::Note { .. } => None,
            FormItem::Related { label, .. }
            | FormItem::Attachments { label, .. }
            | FormItem::Location { label, .. }
            | FormItem::Divider { label, .. } => label.as_deref(),
            FormItem::Action { label, .. } => Some(label.as_str()),
        };
        if i.id() == words || label == Some(words) {
            Some(i.id().to_owned())
        } else {
            item_named(i.items(), words)
        }
    })
}

fn set_text(body: &mut FormBody, id: &str, which: &Text, text: &str) {
    let some = |t: &str| (!t.trim().is_empty()).then(|| t.to_owned());
    match find_mut(&mut body.items, id) {
        Some(FormItem::Tab { label, .. }) if *which == Text::Label => *label = text.to_owned(),
        Some(FormItem::Group { label, .. }) if *which == Text::Label => *label = some(text),
        Some(FormItem::Related { min, max, .. })
            if matches!(which, Text::AttachMin | Text::AttachMax) =>
        {
            // A count that is not a whole number leaves the bound off (docs/adr/0444 §1).
            let count = text.trim().parse::<u32>().ok();
            match which {
                Text::AttachMin => *min = count,
                _ => *max = count,
            }
        }
        Some(FormItem::Related { label, .. })
        | Some(FormItem::Location { label, .. })
        | Some(FormItem::Divider { label, .. })
            if *which == Text::Label =>
        {
            *label = some(text)
        }
        Some(FormItem::Action { label, .. }) if *which == Text::Label => *label = text.to_owned(),
        Some(FormItem::Attachments {
            label, min, max, ..
        }) => {
            // A count that is not a whole number leaves the bound off.
            let count = || text.trim().parse::<u32>().ok();
            match which {
                Text::Label => *label = some(text),
                Text::AttachMin => *min = count(),
                Text::AttachMax => *max = count(),
                _ => {}
            }
        }
        Some(FormItem::Note { text: t, .. }) if *which == Text::Note => *t = text.to_owned(),
        Some(FormItem::Field(f)) => match which {
            Text::Label => f.label = some(text),
            Text::Help => f.help = some(text),
            Text::Placeholder => f.placeholder = some(text),
            Text::Default => f.default = some(text),
            Text::CheckMessage(i) => {
                if let Some(c) = f.checks.get_mut(*i) {
                    c.message = text.to_owned();
                }
            }
            _ => {}
        },
        _ => {}
    }
}

/// `code` in `list`, or out of it.
fn toggle(list: &mut Vec<String>, code: &str) {
    if let Some(i) = list.iter().position(|c| c == code) {
        list.remove(i);
    } else {
        list.push(code.to_owned());
    }
}

/// The subtypes a visibility rule shows the item in, when it is the one the designer writes for them
/// (`[Tür] içinde ('a', 'b')`, docs/adr/0426); none for another rule; empty for no rule.
pub(crate) fn kinds_of_rule(rule: Option<&str>, sorter: &str) -> Option<Vec<String>> {
    let Some(rule) = rule.map(str::trim).filter(|r| !r.is_empty()) else {
        return Some(Vec::new());
    };
    let inner = rule
        .strip_prefix(&format!("[{sorter}] içinde ("))?
        .strip_suffix(')')?;
    inner
        .split(", ")
        .map(|c| {
            c.strip_prefix('\'')
                .and_then(|c| c.strip_suffix('\''))
                .filter(|c| !c.contains('\''))
                .map(str::to_owned)
        })
        .collect()
}

/// The visibility rule that shows an item in `kinds` (none: always).
pub(crate) fn rule_of_kinds(kinds: &[String], sorter: &str) -> String {
    if kinds.is_empty() {
        return String::new();
    }
    let codes: Vec<String> = kinds.iter().map(|c| format!("'{c}'")).collect();
    format!("[{sorter}] içinde ({})", codes.join(", "))
}

fn rule_text(body: &FormBody, rule: &Rule) -> Option<String> {
    match (find(&body.items, rule.item())?, rule) {
        (FormItem::Group { visible_when, .. }, Rule::Visible(_))
        | (FormItem::Tab { visible_when, .. }, Rule::Visible(_)) => visible_when.clone(),
        (FormItem::Related { visible_when, .. }, Rule::Visible(_))
        | (FormItem::Attachments { visible_when, .. }, Rule::Visible(_))
        | (FormItem::Location { visible_when, .. }, Rule::Visible(_))
        | (FormItem::Divider { visible_when, .. }, Rule::Visible(_))
        | (FormItem::Action { visible_when, .. }, Rule::Visible(_)) => visible_when.clone(),
        (FormItem::Field(f), Rule::LookupFilter(_)) => f.lookup.as_ref()?.filter.clone(),
        (FormItem::Field(f), Rule::Visible(_)) => f.visible_when.clone(),
        (FormItem::Field(f), Rule::Required(_)) => f.required_when.clone(),
        (FormItem::Field(f), Rule::ReadOnly(_)) => f.read_only_when.clone(),
        (FormItem::Field(f), Rule::Check(_, i)) => f.checks.get(*i).map(|c| c.rule.clone()),
        (FormItem::Field(f), Rule::Default(_)) => f.default_expr.clone(),
        (FormItem::Field(f), Rule::Calculate(_)) => f.calculate.clone(),
        (FormItem::Field(f), Rule::ChoiceFilter(_)) => f.choice_filter.clone(),
        _ => None,
    }
}

fn set_rule(body: &mut FormBody, rule: &Rule, text: &str) {
    let value = (!text.trim().is_empty()).then(|| text.to_owned());
    match (find_mut(&mut body.items, rule.item()), rule) {
        (Some(FormItem::Group { visible_when, .. }), Rule::Visible(_))
        | (Some(FormItem::Tab { visible_when, .. }), Rule::Visible(_)) => *visible_when = value,
        (Some(FormItem::Related { visible_when, .. }), Rule::Visible(_))
        | (Some(FormItem::Attachments { visible_when, .. }), Rule::Visible(_))
        | (Some(FormItem::Location { visible_when, .. }), Rule::Visible(_))
        | (Some(FormItem::Divider { visible_when, .. }), Rule::Visible(_))
        | (Some(FormItem::Action { visible_when, .. }), Rule::Visible(_)) => *visible_when = value,
        (Some(FormItem::Field(f)), Rule::LookupFilter(_)) => {
            if let Some(l) = f.lookup.as_mut() {
                l.filter = value;
            }
        }
        (Some(FormItem::Field(f)), Rule::Visible(_)) => f.visible_when = value,
        (Some(FormItem::Field(f)), Rule::Required(_)) => f.required_when = value,
        (Some(FormItem::Field(f)), Rule::ReadOnly(_)) => f.read_only_when = value,
        (Some(FormItem::Field(f)), Rule::Default(_)) => f.default_expr = value,
        (Some(FormItem::Field(f)), Rule::Calculate(_)) => f.calculate = value,
        (Some(FormItem::Field(f)), Rule::ChoiceFilter(_)) => f.choice_filter = value,
        (Some(FormItem::Field(f)), Rule::Check(_, i)) => {
            if let Some(c) = f.checks.get_mut(*i) {
                c.rule = text.to_owned();
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> FormBody {
        kentos_forms::generate(&[
            LayerField::new("Durum", kentos_commands::LayerFieldKind::Text),
            LayerField::new("Kat", kentos_commands::LayerFieldKind::Integer),
        ])
    }

    #[test]
    fn a_first_tab_gathers_the_top_and_items_go_where_the_chosen_one_is() {
        let mut b = body();
        let tab = add_tab(&mut b);
        assert_eq!(ids(&b.items), ["genel", "durum", "kat", tab.as_str()]);
        place(
            &mut b,
            Some("durum"),
            FormItem::Note {
                id: "n".into(),
                text: "x".into(),
            },
        );
        assert_eq!(ids(&b.items), ["genel", "durum", "n", "kat", tab.as_str()]);
        place(
            &mut b,
            Some(&tab),
            FormItem::Note {
                id: "m".into(),
                text: "y".into(),
            },
        );
        assert_eq!(ids(b.items[1].items()), ["m"]);
        shift(&mut b, "kat", -1);
        assert_eq!(ids(b.items[0].items()), ["durum", "kat", "n"]);
        remove(&mut b, "kat");
        assert_eq!(bound(&b.items), ["Durum"]);
        assert!(kentos_commands::body_problem(&b).is_none());
    }

    /// docs/adr/0403 §2: the drops the form's shape takes, and the ones it does not.
    #[test]
    fn items_are_moved_by_the_form_s_shape() {
        use kentos_ui::widget::tree_view::Place;
        let mut b = body();
        let second = add_tab(&mut b);
        let group = FormItem::Group {
            across: false,
            id: "g".into(),
            label: None,
            columns: None,
            visible_when: None,
            collapsed: false,
            items: Vec::new(),
        };
        place(&mut b, Some("genel"), group);
        // genel[durum, kat, g], second[]
        assert_eq!(move_item(&mut b, "kat", "g", Place::Into), Ok(()));
        assert_eq!(
            ids(&b.items),
            ["genel", "durum", "g", "kat", second.as_str()]
        );
        assert_eq!(move_item(&mut b, "durum", &second, Place::Into), Ok(()));
        assert_eq!(
            ids(&b.items),
            ["genel", "g", "kat", second.as_str(), "durum"]
        );
        assert_eq!(move_item(&mut b, &second, "genel", Place::Before), Ok(()));
        assert_eq!(ids(&b.items)[0], second);
        assert!(
            move_item(&mut b, "g", "kat", Place::Into).is_err(),
            "into a field"
        );
        assert!(
            move_item(&mut b, "g", "kat", Place::After).is_err(),
            "into itself"
        );
        assert!(
            move_item(&mut b, "kat", "genel", Place::After).is_err(),
            "beside a tab"
        );
        assert!(
            move_item(&mut b, "genel", "g", Place::Into).is_err(),
            "a tab into a group"
        );
        assert!(
            move_item(&mut b, "genel", "kat", Place::Before).is_err(),
            "a tab deep"
        );
        assert!(kentos_commands::body_problem(&b).is_none());
        assert_eq!(id_at(&b, 0).as_deref(), Some(second.as_str()));
    }

    #[test]
    fn a_rule_is_written_and_read_back_and_an_empty_one_is_no_rule() {
        let mut b = body();
        let rule = Rule::Visible("kat".into());
        set_rule(&mut b, &rule, "Durum = 'iyi'");
        assert_eq!(rule_text(&b, &rule).as_deref(), Some("Durum = 'iyi'"));
        set_rule(&mut b, &rule, "  ");
        assert_eq!(rule_text(&b, &rule), None);
    }
}

mod draft;
mod step;
mod step_content;
mod step_rules;
mod step_saving;
mod step_structure;

pub(crate) mod lists;

#[cfg(test)]
#[path = "new_field_tests.rs"]
mod new_field_tests;

#[cfg(test)]
#[path = "list_source_tests.rs"]
mod list_source_tests;

#[cfg(test)]
#[path = "design_steps_tests.rs"]
mod design_steps_tests;

#[cfg(test)]
#[path = "source_columns_tests.rs"]
mod source_columns_tests;
