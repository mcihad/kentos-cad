//! Bağlam menüsü: bir öğeye sağ tıklanınca imlecin olduğu yerde açılan
//! komut listesi.
//!
//! ```text
//!   ┌──────────────────────────────────┐
//!   │ ◎  Katmana yakınlaştır         Z │
//!   │ ▦  Öznitelik tablosunu aç        │
//!   │ ──────────────────────────────── │
//!   │ ◐  Opaklık                     › │──┐ ✓ %100
//!   │ ──────────────────────────────── │  │   %75
//!   │ ✕  Çizimleri sil             Del │  │   %50
//!   └──────────────────────────────────┘  └───────
//! ```
//!
//! [`ContextMenu`] herhangi bir öğeyi sarar. Menü, pencerenin kenarına
//! taşacaksa sola ya da yukarı açılır. Kendi açık/kapalı durumunu tutar:
//! komut seçilince, dışarı tıklanınca ya da Esc'e basılınca kapanır;
//! [`Menu::stay`] ile işaretlenen komut seçilince açık kalır, böylece bir
//! listeden art arda işaretlenir (seçim süzgecinin türleri). Başka
//! bir yere sağ tıklamak menüyü orada yeniden açar. Klavyeyle de kullanılır:
//! oklar komutlar arasında gezinir, sağ ok alt menüyü açar, Enter seçer.
//! Alt menünün de alt menüsü olur: ana menüden sonra üç düzey açılır, her
//! biri açıldığı satırın yanında; sol ok ve Esc bir düzey geri döner.
//!
//! Menü içeriği ([`Menu`]) menü açıkken, sağ tıklanan noktanın öğe
//! içindeki konumuyla kurulur. Böylece model alanında tıklanan koordinata
//! göre komut sunulabilir:
//!
//! ```ignore
//! ContextMenu::new(row, move |_position| {
//!     Menu::new()
//!         .item("Katmana yakınlaştır", Message::ZoomToLayer(index))
//!         .icon(Icon::Target)
//!         .shortcut("Z")
//!         .separator()
//!         .submenu(
//!             "Opaklık",
//!             Menu::new()
//!                 .check("%100", opacity == 1.0, Message::Opacity(index, 1.0))
//!                 .check("%50", opacity == 0.5, Message::Opacity(index, 0.5)),
//!         )
//!         .separator()
//!         .item("Kaldır", Message::Remove(index))
//!         .danger()
//! })
//! ```
//!
//! Sarılan öğe sağ tıklamayı kendisi kullanırsa (ör. çizim aracının sağ
//! tıkla bitirmesi) menü açılmaz.
//!
//! macOS'ta Control + tık da sağ tık sayılır: izleyici dizüstülerde ikincil
//! tık çoğunlukla böyle yapılır. Sarılan öğeye sağ tık olarak iletilir;
//! böylece iç içe menülerde en içteki açılır, düğmeler de basılmış sayılmaz.
//!
//! [`MenuButton`] aynı menüyü sol tıkla, öğenin altına (sığmazsa üstüne)
//! hizalı açar; durum çubuğundaki göstergeler böyle çalışır.
//!
//! Pencereye sığmayan uzun menü pencerenin kenarlarından biraz içeride
//! durur ve kaydırılır: tekerlekle, sağdaki çubukla gösterilir, oklarla
//! gezinirken vurgulu komut görünür kalır. Bir komut ancak menünün içinde
//! başlayan tıklamayla çalışır: menüyü açan tıklamanın bırakılışı, menü
//! düğmenin üstüne binse de bir komutu seçmez.
//!
//! ```ignore
//! MenuButton::new(label::mono(scale), || {
//!     Menu::new()
//!         .check("1:100", current == 100, Message::Scale(100.0))
//!         .check("1:50.000", current == 50_000, Message::Scale(50_000.0))
//! })
//! ```

use iced::advanced::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::widget::{Column, Row, container, row, rule, space};
use iced::{
    Background, Center, Color, Element, Event, Fill, Length, Point, Rectangle, Renderer, Size,
    Theme, Vector, border, keyboard, mouse, window,
};

use crate::icon::{Icon, Tone, icon};
use crate::label;
use crate::style;
use crate::theme::{Tokens, typography};
use crate::widget::elided::Elided;

// Parts of this file in their own files, at their old paths.
#[path = "context_menu/menu_overlay.rs"]
mod menu_overlay;
use menu_overlay::*;
#[path = "context_menu/long_menu.rs"]
mod long_menu;
pub use long_menu::{LONG, fold};
use long_menu::{Query, search_row};

// Metni taşıyan ölçüler 12 piksellik gövde metninde tasarlandı ve yazı
// boyutuyla büyür.

/// Komut satırının yüksekliği.
const ITEM_HEIGHT: f32 = 26.0;
/// Bölücü satırın yüksekliği.
const SEPARATOR_HEIGHT: f32 = 9.0;
/// Bölüm başlığının yüksekliği.
const HEADER_HEIGHT: f32 = 24.0;
/// Menü kutusunun iç boşluğu.
const PADDING: f32 = 4.0;
/// İkon ya da işaret sütununun genişliği.
const ICON_SLOT: f32 = 16.0;
/// Menünün en dar ve en geniş hâli.
const MIN_WIDTH: f32 = 184.0;
const MAX_WIDTH: f32 = 360.0;
/// The most a row's hint takes of the row; a longer one wraps, so that the
/// label keeps its room (a method's description, Kot ver's “Artır”).
const HINT_MAX: f32 = 224.0;
/// A row with a detail line: its text column,
/// the icon's column, and the padding above and below.
const DETAIL_WIDTH: f32 = 300.0;
const DETAIL_ICON: f32 = 22.0;
const DETAIL_ICON_SLOT: f32 = 26.0;
const DETAIL_PAD: (f32, f32) = (6.0, 7.0);
/// A row's state marks ([`Menu::mark`]): each one's width, and where the first starts from the row's left (its
/// padding, the check's column and the gap).
const MARK_WIDTH: f32 = 20.0;
const MARKS_LEFT: f32 = 8.0 + ICON_SLOT + 8.0;
/// A wide sample in place of the icon (a hatch pattern's, docs/adr/0186
/// §11): its size, the gap after
/// it, and its row's height.
const PREVIEW: (f32, f32) = (56.0, 24.0);
const PREVIEW_GAP: f32 = 10.0;
const PREVIEW_ROW: f32 = 34.0;
/// Such a menu's widest, so that a pattern's
/// description beside its sample is read whole.
const PREVIEW_MAX_WIDTH: f32 = 420.0;
/// The detail's line height, relative to its size.
const DETAIL_LEADING: f32 = 1.35;
/// Alt menünün ana menünün üstüne binen kısmı.
const SUBMENU_OVERLAP: f32 = 2.0;
/// How deep submenus open: a submenu, its submenu and one more.
const DEPTH: usize = 3;
/// Menü imlecin bu kadar sağında ve altında açılır.
const CURSOR_GAP: f32 = 2.0;
/// Menü düğmesinin menüsüyle düğme arasındaki boşluk.
const BUTTON_GAP: f32 = 3.0;
/// Pencereye sığmayan menünün pencere kenarlarına uzaklığı.
const MARGIN: f32 = 6.0;
/// Kaydırılan menünün sağındaki çubuğun genişliği ve kenara uzaklığı.
const SCROLLBAR: f32 = 3.0;
const SCROLLBAR_INSET: f32 = 3.0;

fn item_height() -> f32 {
    typography::scaled(ITEM_HEIGHT)
}

/// How many lines `text` takes at `size` in `width`, its words wrapped as the
/// renderer wraps them (from the estimated widths of the words).
fn wrapped_lines(text: &str, size: f32, width: f32) -> usize {
    let space = typography::text_width(" ", size);
    let mut lines = 1;
    let mut used = 0.0;
    for word in text.split_whitespace() {
        let w = typography::text_width(word, size);
        if used > 0.0 && used + space + w > width {
            lines += 1;
            used = w;
        } else if used > 0.0 {
            used += space + w;
        } else {
            used = w;
        }
        // A word longer than the line breaks within itself.
        while used > width {
            lines += 1;
            used -= width;
        }
    }
    lines
}

/// A row with a detail line: its label, then the detail's lines.
fn detail_height(detail: &str) -> f32 {
    let caption = typography::caption();
    let lines = wrapped_lines(detail, caption, typography::scaled(DETAIL_WIDTH));
    let (top, bottom) = DETAIL_PAD;
    (top + typography::body() * 1.3 + 2.0 + lines as f32 * caption * DETAIL_LEADING + bottom).ceil()
}

/// A panel's rows as laid out, one per item: a container around a column of its search row (a long list's) and the
/// column of its rows.
fn rows(panel: Layout<'_>) -> impl Iterator<Item = Layout<'_>> {
    panel
        .children()
        .next()
        .and_then(|outer| outer.children().last())
        .into_iter()
        .flat_map(|body| body.children())
}

/// The row under `position` in a panel as laid out.
fn row_at(panel: Layout<'_>, position: Point) -> Option<usize> {
    rows(panel).position(|row| row.bounds().contains(position))
}

/// The top of row `index` in a panel's node, from the panel's top.
fn row_top(panel: &layout::Node, index: usize) -> Option<f32> {
    let outer = panel.children().first()?;
    let body = outer.children().last()?;
    let row = body.children().get(index)?;
    Some(outer.bounds().y + body.bounds().y + row.bounds().y)
}

fn header_height() -> f32 {
    typography::scaled(HEADER_HEIGHT)
}

/// Menünün komutları.
#[derive(Debug, Clone)]
pub struct Menu<Message> {
    items: Vec<Item<Message>>,
    /// Sent as the highlight leaves the commands that say theirs, and as
    /// the menu closes ([`Menu::on_unhighlight`]).
    unhighlight: Option<Message>,
}

#[derive(Debug, Clone)]
enum Item<Message> {
    Command(Command<Message>),
    Submenu {
        icon: Option<Icon>,
        label: String,
        menu: Menu<Message>,
        /// Quiet beside the label, before the arrow: what is chosen inside.
        hint: Option<String>,
    },
    Separator,
    Header(String),
}

#[derive(Debug, Clone)]
struct Command<Message> {
    icon: Option<Icon>,
    label: String,
    /// A second line under the label, smaller and muted: what the command does.
    detail: Option<String>,
    shortcut: Option<String>,
    on_press: Option<Message>,
    checked: Option<bool>,
    /// A colour sample before the label (a layer's, a colour's).
    swatch: Option<Color>,
    /// A wide sample in place of the icon (a hatch pattern's).
    preview: Option<Icon>,
    /// Sent as the command is highlighted by the pointer or the arrows.
    highlight: Option<Message>,
    danger: bool,
    /// A muted note at the right, before the shortcut (“sabit”, what a method does).
    hint: Option<String>,
    /// Chosen, it leaves the menu open ([`Menu::stay`]).
    stay: bool,
    /// Other names a long menu's search finds it by (a command's typed names, [`Menu::keywords`]).
    keywords: Vec<String>,
    /// A row that only says something (a search with nothing found).
    muted: bool,
    /// Small states before the label, each its own button ([`Menu::mark`]).
    marks: Vec<RowMark<Message>>,
}

/// A state of a row: its icon, whether it is as usual (else drawn in the accent), what a press of it sends.
#[derive(Debug, Clone)]
struct RowMark<Message> {
    icon: Icon,
    usual: bool,
    on_press: Option<Message>,
}

impl<Message> Item<Message> {
    fn height(&self) -> f32 {
        match self {
            Item::Command(Command {
                detail: Some(detail),
                ..
            }) => detail_height(detail),
            Item::Command(Command {
                preview: Some(_), ..
            }) => typography::scaled(PREVIEW_ROW),
            Item::Command(_) | Item::Submenu { .. } => item_height(),
            Item::Separator => SEPARATOR_HEIGHT,
            Item::Header(_) => header_height(),
        }
    }

    /// Vurgulanabilir mi: etkin komut ya da alt menü.
    fn is_selectable(&self) -> bool {
        match self {
            Item::Command(command) => command.on_press.is_some(),
            Item::Submenu { menu, .. } => !menu.is_empty(),
            Item::Separator | Item::Header(_) => false,
        }
    }
}

impl<Message> Menu<Message> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            unhighlight: None,
        }
    }

    /// Komut; `on_press` yoksa devre dışıdır.
    pub fn item(mut self, label: impl Into<String>, on_press: impl Into<Option<Message>>) -> Self {
        self.items.push(Item::Command(Command {
            icon: None,
            label: label.into(),
            detail: None,
            shortcut: None,
            on_press: on_press.into(),
            checked: None,
            swatch: None,
            preview: None,
            highlight: None,
            danger: false,
            hint: None,
            stay: false,
            keywords: Vec::new(),
            muted: false,
            marks: Vec::new(),
        }));
        self
    }

    /// İşaretlenebilir komut; işaretliyse ikon sütununda ✓ gösterilir.
    pub fn check(
        mut self,
        label: impl Into<String>,
        checked: bool,
        on_press: impl Into<Option<Message>>,
    ) -> Self {
        self.items.push(Item::Command(Command {
            icon: None,
            label: label.into(),
            detail: None,
            shortcut: None,
            on_press: on_press.into(),
            checked: Some(checked),
            swatch: None,
            preview: None,
            highlight: None,
            danger: false,
            hint: None,
            stay: false,
            keywords: Vec::new(),
            muted: false,
            marks: Vec::new(),
        }));
        self
    }

    /// Bir gruptan tek seçilen komut (katman, renk, desen); seçiliyse ikon
    /// sütununda ✓ gösterilir, işaretlenebilir komut gibi (kullanım incelemesi
    /// G30-46: her menü seçileni aynı işaretle gösterir).
    pub fn radio(
        mut self,
        label: impl Into<String>,
        chosen: bool,
        on_press: impl Into<Option<Message>>,
    ) -> Self {
        self.items.push(Item::Command(Command {
            icon: None,
            label: label.into(),
            detail: None,
            shortcut: None,
            on_press: on_press.into(),
            checked: Some(chosen),
            swatch: None,
            preview: None,
            highlight: None,
            danger: false,
            hint: None,
            stay: false,
            keywords: Vec::new(),
            muted: false,
            marks: Vec::new(),
        }));
        self
    }

    /// Son eklenen komutun adından önce renk örneği. Örneği olan bir menüde
    /// örneksiz komutların adları da aynı hizadan başlar.
    pub fn swatch(mut self, color: Color) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.swatch = Some(color);
        }

        self
    }

    /// Son eklenen komutun ikonu yerine geniş örneği (56 × 24; bir tarama
    /// deseninin, docs/adr/0186 §11): satırı onu alacak kadar yüksektir.
    /// Örneği olan bir menüde örneksiz komutların adları da aynı hizadan
    /// başlar, ikonları örneğin yerindedir.
    pub fn preview(mut self, glyph: Icon) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.preview = Some(glyph);
        }

        self
    }

    /// Son eklenen komut vurgulanınca (imleç ya da oklarla) gönderilen ileti:
    /// ör. Sıradakini seç listesindeki aday çizimde vurgulanır (docs/adr/0187
    /// §1).
    pub fn highlight(mut self, message: Message) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.highlight = Some(message);
        }

        self
    }

    /// Vurgu, vurgulanınca ileti gönderen komutlardan ayrılınca ve menü
    /// kapanınca gönderilen ileti (çizimdeki vurguyu kaldırmak için).
    pub fn on_unhighlight(mut self, message: Message) -> Self {
        self.unhighlight = Some(message);
        self
    }

    /// Üzerine gelinince ya da sağ okla açılan alt menü. Boş alt menü devre
    /// dışı gösterilir.
    pub fn submenu(mut self, label: impl Into<String>, menu: Menu<Message>) -> Self {
        self.items.push(Item::Submenu {
            icon: None,
            label: label.into(),
            menu,
            hint: None,
        });
        self
    }

    /// Bir başka menünün satırları, bu menünün sonunda (ör. şerit grubunun
    /// köşe düğmesinde görünür komutlardan sonra gizli komutlar ve ayarları).
    pub fn append(mut self, other: Menu<Message>) -> Self {
        self.items.extend(other.items);
        if self.unhighlight.is_none() {
            self.unhighlight = other.unhighlight;
        }
        self
    }

    /// Komut grupları arasına çizgi. Menünün başında ya da art arda
    /// eklenen çizgiler yok sayılır.
    pub fn separator(mut self) -> Self {
        if self
            .items
            .last()
            .is_some_and(|item| !matches!(item, Item::Separator))
        {
            self.items.push(Item::Separator);
        }

        self
    }

    /// Sonraki komutları gruplayan, seçilemeyen başlık.
    pub fn header(mut self, title: impl Into<String>) -> Self {
        self.items.push(Item::Header(title.into()));
        self
    }

    /// Son eklenen komutun ya da alt menünün ikonu.
    pub fn icon(mut self, glyph: Icon) -> Self {
        match self.items.last_mut() {
            Some(Item::Command(command)) => command.icon = Some(glyph),
            Some(Item::Submenu { icon, .. }) => *icon = Some(glyph),
            _ => {}
        }

        self
    }

    /// Son eklenen komutun altında ikinci satır: ne yaptığı, küçük ve soluk
    /// yazıyla, sabit bir sütunda kayarak (web'in `detail`'i). Böyle satırı
    /// olan menü daha geniştir.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.detail = Some(detail.into());
        }

        self
    }

    /// Son eklenen komutun sağında, kısayolundan önce soluk not (ör.
    /// “sabit”, bir yöntemin ne yaptığı; web'in `hint`'i). Alt menüde okun
    /// önünde durur: içinde seçili olan (ör. “1 m × 1 m”).
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        match self.items.last_mut() {
            Some(Item::Command(command)) => command.hint = Some(hint.into()),
            Some(Item::Submenu { hint: slot, .. }) => *slot = Some(hint.into()),
            _ => {}
        }

        self
    }

    /// Son eklenen komutun kısayolu; yalnızca gösterilir.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.shortcut = Some(shortcut.into());
        }

        self
    }

    /// Son eklenen komut geri alınamaz bir iş yapar (ör. silme); kırmızı
    /// yazılır.
    pub fn danger(mut self) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.danger = true;
        }

        self
    }

    /// Son eklenen komut seçilince menü açık kalır: bir listeden art arda
    /// işaretlenen komut (seçim süzgecinin türleri, kenet türleri). İletisi
    /// yayınlanır, menü uygulamanın yeni durumuyla yeniden kurulur; işareti
    /// o durumdan gelir. Esc, dışarı tıklamak ya da başka bir komut menüyü
    /// kapatır.
    /// Other names the last command is found by in a long menu's search (a command's typed names: `CIZGI`, `L`).
    pub fn keywords<S: Into<String>>(mut self, words: impl IntoIterator<Item = S>) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.keywords = words.into_iter().map(Into::into).collect();
        }
        self
    }

    /// A state of the last command as a small button before its label (a layer's on, frozen and locked marks): a
    /// press of it sends `on_press` and leaves the menu open, the command itself is not run. `usual` is drawn quiet,
    /// the other state in the accent; a disabled command's marks still work.
    pub fn mark(mut self, icon: Icon, usual: bool, on_press: impl Into<Option<Message>>) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.marks.push(RowMark {
                icon,
                usual,
                on_press: on_press.into(),
            });
        }
        self
    }

    /// The most marks a command has: every row keeps their column.
    fn marks(&self) -> usize {
        self.items
            .iter()
            .map(|item| match item {
                Item::Command(command) => command.marks.len(),
                _ => 0,
            })
            .max()
            .unwrap_or(0)
    }

    /// What the mark at `x` from the left of row `index` sends; the outer none: no mark is there.
    fn mark_at(&self, index: usize, x: f32) -> Option<Option<Message>>
    where
        Message: Clone,
    {
        let Some(Item::Command(command)) = self.items.get(index) else {
            return None;
        };
        let place = (x - MARKS_LEFT) / MARK_WIDTH;
        (place >= 0.0)
            .then(|| command.marks.get(place as usize))
            .flatten()
            .map(|mark| mark.on_press.clone())
    }

    pub fn stay(mut self) -> Self {
        if let Some(Item::Command(command)) = self.items.last_mut() {
            command.stay = true;
        }

        self
    }

    /// Bir komutunda renk örneği var mı: varsa her satır örneğin yerini ayırır.
    fn has_swatches(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item, Item::Command(command) if command.swatch.is_some()))
    }

    /// İkonlu bir seçenek (radio) ya da işaretlenebilir komut var mı: varsa
    /// ikonlar kendi sütununda, seçilinin noktası ya da ✓'si önünde
    /// gösterilir (web'in `menu__check` ve `menu__icon` sütunları; yazının
    /// hizası, ADR 0145; kenet türleri, ADR 0163).
    fn has_radio_icons(&self) -> bool {
        self.items.iter().any(|item| {
            matches!(item, Item::Command(command) if command.checked.is_some() && command.icon.is_some())
        })
    }

    /// Bir komutunda geniş örnek var mı: varsa ikonlar örneklerin sütunundadır.
    fn has_previews(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item, Item::Command(command) if command.preview.is_some()))
    }

    /// Menüde gösterilecek bir şey var mı. Sondaki bölücü sayılmaz.
    pub fn is_empty(&self) -> bool {
        self.items
            .iter()
            .all(|item| matches!(item, Item::Separator))
    }

    /// Sondaki bölücü çizgiyi atar.
    fn trimmed(mut self) -> Self {
        while matches!(self.items.last(), Some(Item::Separator)) {
            self.items.pop();
        }

        for item in &mut self.items {
            if let Item::Submenu { menu, .. } = item {
                *menu = std::mem::take(menu).trimmed();
            }
        }

        self
    }

    /// Komutun menü kutusunun üstünden uzaklığı.
    fn offset(&self, index: usize) -> f32 {
        PADDING + self.items.iter().take(index).map(Item::height).sum::<f32>()
    }

    /// Kutunun üstünden `y` uzaklıktaki komut, sabit yükseklikli satırlarla
    /// hesaplanan (açık menü yerini çizilen satırlardan okur, `row_at`).
    #[cfg(test)]
    fn item_at(&self, y: f32) -> Option<usize> {
        let mut top = PADDING;

        for (index, item) in self.items.iter().enumerate() {
            let bottom = top + item.height();

            if (top..bottom).contains(&y) {
                return Some(index);
            }

            top = bottom;
        }

        None
    }

    fn submenu_of(&self, index: usize) -> Option<&Menu<Message>> {
        match self.items.get(index) {
            Some(Item::Submenu { menu, .. }) if !menu.is_empty() => Some(menu),
            _ => None,
        }
    }

    /// `from` komutundan sonraki (ya da önceki) vurgulanabilir komut; uçlarda
    /// başa döner.
    fn step(&self, from: Option<usize>, forward: bool) -> Option<usize> {
        let count = self.items.len();

        if count == 0 {
            return None;
        }

        let start = match (from, forward) {
            (Some(index), true) => index + 1,
            (Some(index), false) => index + count - 1,
            (None, true) => 0,
            (None, false) => count - 1,
        };

        (0..count)
            .map(|offset| {
                if forward {
                    (start + offset) % count
                } else {
                    (start + count - offset) % count
                }
            })
            .find(|&index| self.items[index].is_selectable())
    }

    /// Bir komutunda ikinci satır var mı.
    fn has_details(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item, Item::Command(command) if command.detail.is_some()))
    }

    /// Kutunun genişliği: en uzun satıra göre, sınırlar içinde. Metnin
    /// genişliği yazı ailesinin ortalama harf genişliğinden tahmin edilir.
    fn width(&self) -> f32 {
        let body = typography::body();
        let caption = typography::caption();
        if self.has_details() {
            // The detail column, fixed so its lines are known before drawing. A
            // shortcut is measured as drawn (aliases are capitals, wider than
            // the average letter) with the row's two gaps round the space
            // that pushes it right.
            let shortcut = self
                .items
                .iter()
                .filter_map(|item| match item {
                    Item::Command(command) => command.shortcut.as_deref(),
                    _ => None,
                })
                .map(|shortcut| typography::measured_width(shortcut, caption, false) + 16.0)
                .fold(0.0, f32::max);
            // Radios with icons: the dot's column before the icons'.
            let dots = if self.has_radio_icons() {
                ICON_SLOT + 8.0
            } else {
                0.0
            };
            return dots
                + DETAIL_ICON_SLOT
                + 8.0
                + typography::scaled(DETAIL_WIDTH)
                + shortcut
                + 16.0
                + PADDING * 2.0;
        }

        let widest = self
            .items
            .iter()
            .map(|item| match item {
                Item::Command(command) => {
                    typography::text_width(&command.label, body)
                        + command.shortcut.as_deref().map_or(0.0, |shortcut| {
                            typography::text_width(shortcut, caption) + 24.0
                        })
                        + command.hint.as_deref().map_or(0.0, |hint| {
                            typography::text_width(hint, caption).min(typography::scaled(HINT_MAX))
                                + 24.0
                        })
                }
                Item::Submenu { label, hint, .. } => {
                    typography::text_width(label, body)
                        + 24.0
                        + hint.as_deref().map_or(0.0, |hint| {
                            typography::text_width(hint, caption).min(typography::scaled(HINT_MAX))
                                + 24.0
                        })
                }
                Item::Header(title) => typography::text_width(title, caption),
                Item::Separator => 0.0,
            })
            .fold(0.0, f32::max);

        // The icons' own column beside the radios' dots: 16 and the gap; the
        // wide samples' 56 and theirs.
        let previews = self.has_previews();
        let icons = if previews {
            PREVIEW.0 + PREVIEW_GAP
        } else if self.has_radio_icons() {
            24.0
        } else {
            0.0
        };
        let most = if previews {
            PREVIEW_MAX_WIDTH
        } else {
            MAX_WIDTH
        };
        let marks = match self.marks() {
            0 => 0.0,
            n => n as f32 * MARK_WIDTH + 8.0,
        };
        (widest + icons + marks + ICON_SLOT + 8.0 + 16.0 + PADDING * 2.0 + 8.0)
            .clamp(typography::scaled(MIN_WIDTH), typography::scaled(most))
    }
}

impl<Message> Default for Menu<Message> {
    fn default() -> Self {
        Self::new()
    }
}

/// Sağ tıklanınca bağlam menüsü açan kap.
pub struct ContextMenu<'a, Message> {
    content: Element<'a, Message>,
    menu: Box<dyn Fn(Point) -> Menu<Message> + 'a>,
    trigger: Trigger,
    open: Option<Open<'a, Message>>,
    /// Uygulamanın açıp kapattığı menü: nerede (içerikteki nokta; `None`
    /// kapalı) ve kapanınca gönderilen mesaj.
    controlled: Option<(Option<Point>, Message)>,
    /// Klavyeyle açılabilmesi için kimliği ([`open_menu`]).
    id: Option<widget::Id>,
    /// Menü düğmesinin durumu kenarla gösterilir (kendi zemini olan alan).
    edge: bool,
    /// Durumu çevresindeki hücre çizer ([`Cell`](super::cell::Cell)).
    bare: bool,
}

/// Menüyü açan tıklama ve menünün yeri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trigger {
    /// Sağ tık; menü imlecin yanında açılır.
    Secondary,
    /// Sol tık; menü öğenin altında ya da üstünde, sol kenarına hizalı açılır.
    Primary,
}

/// Açık menünün bu kareki içeriği.
struct Open<'a, Message> {
    menu: Menu<Message>,
    main: Element<'a, Message>,
    /// The open submenus' panels, the first's first.
    subs: Vec<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> ContextMenu<'a, Message> {
    /// `menu`, menü açıkken sağ tıklanan noktanın `content` içindeki
    /// konumuyla çağrılır. Boş menü döndürülürse menü açılmaz.
    pub fn new(
        content: impl Into<Element<'a, Message>>,
        menu: impl Fn(Point) -> Menu<Message> + 'a,
    ) -> Self {
        Self {
            content: content.into(),
            menu: Box::new(menu),
            trigger: Trigger::Secondary,
            open: None,
            controlled: None,
            id: None,
            edge: false,
            bare: false,
        }
    }

    /// Uygulamanın açtığı menü: `at` içerikteki noktadır, `None` iken
    /// kapalıdır. Sağ tık kendiliğinden açmaz (ör. çizim alanı, sağ tuşu
    /// basılı tutunca ya da bırakınca açar). Komut seçilince, dışarı
    /// tıklanınca ya da Esc'e basılınca kapanır ve `on_close` gönderilir;
    /// uygulama `at`'i `None` yapar.
    pub fn controlled(
        content: impl Into<Element<'a, Message>>,
        at: Option<Point>,
        menu: impl Fn(Point) -> Menu<Message> + 'a,
        on_close: Message,
    ) -> Self {
        Self {
            controlled: Some((at, on_close)),
            ..Self::new(content, menu)
        }
    }

    /// Uygulamanın açtığı menünün yeri durumla eşleşir: yeni bir yer menüyü
    /// orada yeniden açar; kapanmış menü, uygulama yerini değiştirene dek
    /// yeniden açılmaz.
    fn sync(&self, state: &mut State) -> bool {
        let Some((at, _)) = &self.controlled else {
            return false;
        };
        let wanted = at.map(|p| p - Point::ORIGIN);
        if wanted == state.synced {
            return false;
        }
        *state = State {
            anchor: wanted,
            synced: wanted,
            over: state.over,
            modifiers: state.modifiers,
            ..State::default()
        };
        true
    }
}

/// Tıklanınca altında (sığmazsa üstünde) menü açan öğe; menü açıkken ya da
/// üzerine gelinince hafif bir zeminle belirginleşir.
pub struct MenuButton<'a, Message>(ContextMenu<'a, Message>);

impl<'a, Message: Clone + 'a> MenuButton<'a, Message> {
    /// `menu` her açılışta yeniden kurulur. Boş menü döndürülürse menü
    /// açılmaz.
    pub fn new(
        content: impl Into<Element<'a, Message>>,
        menu: impl Fn() -> Menu<Message> + 'a,
    ) -> Self {
        Self(ContextMenu {
            trigger: Trigger::Primary,
            ..ContextMenu::new(content, move |_| menu())
        })
    }

    /// Kimlik: menü [`open_menu`] ile klavyeden açılabilir (ör. şeridin
    /// harf ipucu).
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.0.id = Some(id.into());
        self
    }

    /// Izgara hücresinde: üzerine gelme ve açıklık hücrede çizilir
    /// ([`Cell`](super::cell::Cell), docs/adr/0804), düğme bir şey çizmez.
    pub fn bare(mut self) -> Self {
        self.0.bare = true;
        self
    }

    /// Kendi zemini ve kenarı olan içerik (ör. açılır alan): üzerine
    /// gelince belirgin kenar, menü açıkken vurgu kenarı içeriğin üstüne
    /// çizilir; arkadaki hafif zemin çizilmez (alanın zemini onu örterdi).
    pub fn edge(mut self) -> Self {
        self.0.edge = true;
        self
    }
}

/// Kimliği `id` olan menü düğmesinin menüsünü açar, ilk seçilebilir satırı
/// vurgulu (klavyeyle açılmış gibi; oklar, Enter ve Esc çalışır).
pub fn open_menu<T: Send + 'static>(id: impl Into<widget::Id>) -> iced::Task<T> {
    iced::advanced::widget::operate(OpenMenu { target: id.into() }).discard()
}

/// [`open_menu`]'nün işlemi.
struct OpenMenu {
    target: widget::Id,
}

impl widget::Operation for OpenMenu {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
        operate(self);
    }

    fn custom(
        &mut self,
        id: Option<&widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn std::any::Any,
    ) {
        if id == Some(&self.target)
            && let Some(state) = state.downcast_mut::<State>()
        {
            *state = State {
                anchor: Some(Vector::ZERO),
                over: state.over,
                modifiers: state.modifiers,
                from_keyboard: true,
                ..State::default()
            };
        }
    }
}

impl<'a, Message: Clone + 'a> From<MenuButton<'a, Message>> for Element<'a, Message> {
    fn from(button: MenuButton<'a, Message>) -> Self {
        Element::new(button.0)
    }
}

/// Vurgulanan komut: ana menüde ya da açık alt menüde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Main(usize),
    /// A row of the open submenu at a level (0: the main menu's).
    Sub(usize, usize),
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct State {
    /// Açıksa sağ tıklanan noktanın içerik içindeki konumu.
    anchor: Option<Vector>,
    /// Uygulamanın açtığı menüde son eşlenen yer ([`ContextMenu::controlled`]).
    synced: Option<Vector>,
    hovered: Option<Target>,
    /// Açık alt menülerin üst menülerindeki sıraları: ilki ana menüde, sonrakiler bir üsttekinde.
    submenu: [Option<usize>; DEPTH],
    /// İmleç menü düğmesinin üzerinde mi; değişince zemin yeniden çizilir.
    over: bool,
    /// Basılı değiştirici tuşlar; macOS'ta Control + tık sağ tıktır.
    modifiers: keyboard::Modifiers,
    /// Klavyeyle açıldı ([`open_menu`]): ilk seçilebilir satır vurgulanır.
    from_keyboard: bool,
    /// Ana menünün kaydırılan miktarı (pencereye sığmayan menüde).
    scroll: f32,
    /// Sol düğme menünün içinde basıldı: bırakılınca komut çalışır.
    pressed_inside: bool,
    /// What is typed into a long menu's search (usage review G30-45).
    query: Query,
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for ContextMenu<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let mut out = vec![Tree::new(&self.content), Tree::empty()];
        out.extend((0..DEPTH).map(|_| Tree::empty()));
        out
    }

    fn diff(&self, tree: &mut Tree) {
        if tree.children.len() == 2 + DEPTH {
            tree.children[0].diff(&self.content);
        } else {
            tree.children = self.children();
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();

        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }

        if self.sync(state) {
            shell.invalidate_layout();
            shell.request_redraw();
        }

        let secondary;
        let event =
            if self.trigger == Trigger::Secondary && is_control_click(event, state.modifiers) {
                secondary = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
                &secondary
            } else {
                event
            };

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        // Menü düğmesinin üzerine gelme zemini: yalnızca imleç girip
        // çıkınca yeniden çizilir.
        if self.trigger == Trigger::Primary
            && let Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) = event
        {
            let over = cursor.is_over(layout.bounds());
            let state = tree.state.downcast_mut::<State>();

            if state.over != over {
                state.over = over;
                shell.request_redraw();
            }
        }

        // The app opens its own menu.
        if shell.is_event_captured() || self.controlled.is_some() {
            return;
        }

        let button = match self.trigger {
            Trigger::Secondary => mouse::Button::Right,
            Trigger::Primary => mouse::Button::Left,
        };

        if let Event::Mouse(mouse::Event::ButtonPressed(pressed)) = event
            && *pressed == button
            && let Some(position) = cursor.position_over(layout.bounds())
        {
            let anchor = position - layout.position();

            if (self.menu)(Point::ORIGIN + anchor).is_empty() {
                return;
            }

            let state = tree.state.downcast_mut::<State>();

            *state = State {
                anchor: Some(anchor),
                over: state.over,
                modifiers: state.modifiers,
                ..State::default()
            };

            shell.capture_event();
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let interaction = self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        );

        if self.trigger == Trigger::Primary
            && interaction == mouse::Interaction::None
            && cursor.is_over(layout.bounds())
        {
            mouse::Interaction::Pointer
        } else {
            interaction
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if self.trigger == Trigger::Primary && !self.edge && !self.bare {
            let open = tree.state.downcast_ref::<State>().anchor.is_some();
            let t = Tokens::of(theme);

            let alpha = if open {
                Some(0.1)
            } else if cursor.is_over(layout.bounds()) {
                Some(0.06)
            } else {
                None
            };

            if let Some(alpha) = alpha {
                renderer::Renderer::fill_quad(
                    renderer,
                    renderer::Quad {
                        bounds: layout.bounds(),
                        border: border::rounded(crate::theme::shape::radius(3.0)),
                        ..renderer::Quad::default()
                    },
                    Background::Color(t.layer(alpha)),
                );
            }
        }

        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );

        if self.trigger == Trigger::Primary && self.edge {
            let open = tree.state.downcast_ref::<State>().anchor.is_some();
            let t = Tokens::of(theme);
            let edge = if open {
                Some(t.accent_line())
            } else if cursor.is_over(layout.bounds()) {
                Some(t.border_strong())
            } else {
                None
            };

            if let Some(color) = edge {
                renderer::Renderer::fill_quad(
                    renderer,
                    renderer::Quad {
                        bounds: layout.bounds(),
                        border: iced::Border {
                            color,
                            width: 1.0,
                            radius: crate::style::button::radius().into(),
                        },
                        ..renderer::Quad::default()
                    },
                    Background::Color(iced::Color::TRANSPARENT),
                );
            }
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let open = tree.state.downcast_ref::<State>().anchor.is_some();
        operation.custom(None, layout.bounds(), &mut super::cell::Opened(open));
        let state: &mut dyn std::any::Any = tree.state.downcast_mut::<State>();
        operation.custom(self.id.as_ref(), layout.bounds(), state);
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State>();
        self.sync(state);
        let (content_tree, rest) = children.split_first_mut()?;
        let (main_tree, sub_trees) = rest.split_first_mut()?;

        let content = self.content.as_widget_mut().overlay(
            content_tree,
            layout,
            renderer,
            viewport,
            translation,
        );

        let menu = match state.anchor {
            Some(anchor) => {
                // Every menu is one column (the owner's word, docs/adr/9391). A long list opened from a button opens
                // under its search row, narrowed to what is typed (usage review G30-45); a right-click menu has none.
                let built = (self.menu)(Point::ORIGIN + anchor).trimmed();
                let searchable = searchable(self.trigger, &built);
                let menu = if searchable && !state.query.is_empty() {
                    built.filtered(&state.query.text())
                } else {
                    built
                };

                let main_highlight = match state.hovered {
                    Some(Target::Main(index)) => Some(index),
                    // Alt menüde gezinirken üst komut vurgulu kalır.
                    _ => state.submenu[0],
                };

                // The main box is drawn in a layer that clips it to the window,
                // its shadow outside that layer (`draw`); the submenus draw their own.
                let search = searchable.then_some(state.query);
                let main = panel(
                    &menu,
                    main_highlight,
                    style::container::popover_flat,
                    search,
                );
                let mut subs = Vec::new();
                let mut above = &menu;
                for level in 0..DEPTH {
                    let Some(sub) = state.submenu[level].and_then(|index| above.submenu_of(index))
                    else {
                        break;
                    };
                    let highlight = match state.hovered {
                        Some(Target::Sub(l, index)) if l == level => Some(index),
                        // A deeper submenu's row stays lit in the one it opened from.
                        _ => state.submenu.get(level + 1).copied().flatten(),
                    };
                    subs.push(panel(sub, highlight, style::container::popover, None));
                    above = sub;
                }

                let open = self.open.insert(Open { menu, main, subs });

                main_tree.diff(&open.main);

                for (sub, tree) in open.subs.iter().zip(sub_trees.iter_mut()) {
                    tree.diff(sub);
                }

                let (anchor, gap) = match self.trigger {
                    Trigger::Secondary => (
                        Rectangle::new(layout.position() + translation + anchor, Size::ZERO),
                        Vector::new(CURSOR_GAP, CURSOR_GAP),
                    ),
                    Trigger::Primary => {
                        (layout.bounds() + translation, Vector::new(0.0, BUTTON_GAP))
                    }
                };

                Some(overlay::Element::new(Box::new(Overlay {
                    anchor,
                    gap,
                    menu: &open.menu,
                    main: &mut open.main,
                    subs: open.subs.iter_mut().collect(),
                    main_tree,
                    sub_trees,
                    state,
                    on_close: self.controlled.as_ref().map(|(_, message)| message.clone()),
                    searchable,
                })))
            }
            None => {
                self.open = None;
                None
            }
        };

        match (content, menu) {
            (Some(content), Some(menu)) => {
                Some(overlay::Group::with_children(vec![content, menu]).overlay())
            }
            (content, menu) => content.or(menu),
        }
    }
}

impl<'a, Message: Clone + 'a> From<ContextMenu<'a, Message>> for Element<'a, Message> {
    fn from(menu: ContextMenu<'a, Message>) -> Self {
        Element::new(menu)
    }
}

/// Whether a menu opens under a search row: a list of more than [`LONG`] commands opened from a button; never a
/// right-click menu, read at the pointer (docs/adr/9391).
fn searchable<Message: Clone>(trigger: Trigger, menu: &Menu<Message>) -> bool {
    trigger == Trigger::Primary && menu.is_long()
}

/// Menü kutusu; `highlighted` komut vurgulanır. One column (docs/adr/9391), a long list's under its search row (`search`,
/// usage review G30-45).
fn panel<'a, Message: Clone + 'a>(
    menu: &Menu<Message>,
    highlighted: Option<usize>,
    boxed: fn(&Theme) -> container::Style,
    search: Option<Query>,
) -> Element<'a, Message> {
    let columns = Columns {
        swatches: menu.has_swatches(),
        radio_icons: menu.has_radio_icons(),
        previews: menu.has_previews(),
        details: menu.has_details(),
        marks: menu.marks(),
    };
    let rows = menu
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| item_row(item, highlighted == Some(i), columns));
    let mut outer = Column::new();
    if let Some(query) = search {
        outer = outer.push(search_row(&query));
    }
    container(outer.push(Column::with_children(rows).width(menu.width() - PADDING * 2.0)))
        .padding(PADDING)
        .width(menu.width())
        .style(boxed)
        .into()
}

/// The columns a menu's rows keep for its swatches, its radios' icons and
/// its wide samples, whether a row has one or not.
#[derive(Clone, Copy)]
struct Columns {
    swatches: bool,
    radio_icons: bool,
    previews: bool,
    /// Two-line rows (a description under each label): their icons are larger.
    details: bool,
    /// How many state marks stand before the labels.
    marks: usize,
}

fn item_row<'a, Message: 'a>(
    item: &Item<Message>,
    highlighted: bool,
    columns: Columns,
) -> Element<'a, Message> {
    let Columns {
        swatches,
        radio_icons,
        previews,
        details,
        marks,
    } = columns;
    let detail = match item {
        Item::Command(command) => command.detail.clone(),
        _ => None,
    };
    let hint = match item {
        Item::Command(command) => command.hint.clone(),
        Item::Submenu { hint, .. } => hint.clone(),
        _ => None,
    };
    let (mark, text, shortcut, submenu, enabled, danger, sample) = match item {
        Item::Command(command) => (
            // The chosen one of a check or of a group shows its ✓ (usage review G30-46: every menu marks its
            // choice the same way), else its own icon (e.g. a snap kind's marker); in a menu of radios with icons
            // the icon has a column of its own.
            match command.checked {
                Some(true) => Mark::Icon(Icon::Check),
                _ if radio_icons || previews => Mark::None,
                _ => command.icon.map_or(Mark::None, Mark::Icon),
            },
            command.label.clone(),
            command.shortcut.clone(),
            false,
            command.on_press.is_some(),
            command.danger,
            command.swatch,
        ),
        Item::Submenu {
            icon, label, menu, ..
        } => (
            icon.map_or(Mark::None, Mark::Icon),
            label.clone(),
            None,
            true,
            !menu.is_empty(),
            false,
            None,
        ),
        // Inset from the menu's sides.
        Item::Separator => {
            return container(rule::horizontal(1).style(style::field::hairline))
                .padding([0.0, 6.0])
                .height(SEPARATOR_HEIGHT)
                .align_y(Center)
                .into();
        }
        // Over the labels, quiet and strong, where the labels start.
        Item::Header(title) => {
            let lead = match (details, radio_icons) {
                (true, true) => ICON_SLOT + 8.0 + DETAIL_ICON_SLOT + 8.0,
                (true, false) => DETAIL_ICON_SLOT + 8.0,
                _ => ICON_SLOT + 8.0,
            };
            return container(
                label::caption(title.clone())
                    .font(typography::ui_strong())
                    .style(style::text::muted),
            )
            .padding(iced::Padding {
                top: 3.0,
                right: 8.0,
                bottom: 0.0,
                left: 8.0 + lead,
            })
            .height(header_height())
            .align_y(Center)
            .into();
        }
    };

    if let Some(detail) = detail {
        // A radio's own icon in a column of its own, after its dot.
        let glyph = match item {
            Item::Command(command) if radio_icons => Some(command.icon),
            _ => None,
        };
        return detail_row(
            mark,
            glyph,
            text,
            detail,
            shortcut,
            highlighted,
            enabled,
            danger,
        );
    }

    let slot: Element<'a, Message> = match mark {
        // DESIGN.md §6: a menu's icons are 16, as the web's (`.menu__icon`); its ✓ is 14.
        Mark::Icon(Icon::Check) => icon(Icon::Check).size(14.0).into(),
        Mark::Icon(glyph) => icon(glyph).size(ICON_SLOT).into(),
        Mark::None => space::horizontal().width(ICON_SLOT).into(),
    };

    let mut content = row![container(slot).width(ICON_SLOT).center_x(ICON_SLOT)]
        .spacing(8)
        .align_y(Center);
    let (glyph, wide) = match item {
        Item::Command(command) => (command.icon, command.preview),
        _ => (None, None),
    };
    if previews {
        // The sample, or the icon where it would be; the web's 10 after it.
        let picture: Element<'a, Message> = match (wide, glyph) {
            (Some(wide), _) => icon(wide).size(PREVIEW.1).wide(PREVIEW.0).into(),
            (None, Some(glyph)) => container(icon(glyph).size(16.0)).center_x(PREVIEW.0).into(),
            (None, None) => space::horizontal().width(PREVIEW.0).into(),
        };
        content = content.push(container(picture).width(PREVIEW.0 + PREVIEW_GAP - 8.0));
    } else if radio_icons {
        content = content.push(match glyph {
            Some(glyph) => icon(glyph).size(16.0).into(),
            None => Element::from(space::horizontal().width(16)),
        });
    }
    if marks > 0 {
        let own = match item {
            Item::Command(command) => command.marks.as_slice(),
            _ => &[],
        };
        let cells = (0..marks).map(|k| {
            let cell: Element<'a, Message> = match own.get(k) {
                Some(mark) => {
                    let tone = if mark.usual {
                        Tone::Muted
                    } else {
                        Tone::Accent
                    };
                    icon(mark.icon).size(14.0).tone(tone).into()
                }
                None => space::horizontal().into(),
            };
            container(cell).center_x(MARK_WIDTH).into()
        });
        content = content.push(Row::with_children(cells).align_y(Center));
    }
    if swatches {
        content = content.push(match sample {
            Some(color) => crate::widget::swatch(color),
            None => space::horizontal().width(11).into(),
        });
    }
    // One line: a long label ends in “…” within the menu's widest (a row
    // keeps its height whatever it says).
    content = content.push(
        Elided::new(text)
            .size(typography::body())
            .font(typography::ui())
            .width(Fill),
    );

    // Quiet beside the label, in the interface's letters:
    // on the soft highlight they stay readable.
    if let Some(hint) = hint {
        content = content.push(
            container(label::caption(hint).style(style::text::muted))
                .max_width(typography::scaled(HINT_MAX)),
        );
    }

    if let Some(shortcut) = shortcut {
        content = content.push(label::caption(shortcut).style(style::text::muted));
    }

    if submenu {
        content = content.push(icon(Icon::ChevronRight).size(12.0));
    }

    container(content)
        .padding([0, 8])
        .height(item.height())
        .width(Fill)
        .align_y(Center)
        .style(style::container::menu_item(highlighted, enabled, danger))
        .into()
}

/// A command with a detail line: a larger icon,
/// the label over the detail in a fixed column, the shortcut at the right.
#[allow(clippy::too_many_arguments)]
fn detail_row<'a, Message: 'a>(
    mark: Mark,
    glyph: Option<Option<Icon>>,
    text: String,
    detail: String,
    shortcut: Option<String>,
    highlighted: bool,
    enabled: bool,
    danger: bool,
) -> Element<'a, Message> {
    // With radios' icons the mark is the dot's narrow column, the icon the wide one.
    let mark_width = if glyph.is_some() {
        ICON_SLOT
    } else {
        DETAIL_ICON_SLOT
    };
    let slot: Element<'a, Message> = match mark {
        // A chosen row's ✓, as a check's (G30-46).
        Mark::Icon(Icon::Check) => container(icon(Icon::Check).size(14.0))
            .center_x(mark_width.min(DETAIL_ICON))
            .height(typography::body() * 1.3)
            .align_y(Center)
            .into(),
        Mark::Icon(glyph) => icon(glyph).size(DETAIL_ICON).into(),
        Mark::None => space::horizontal()
            .width(mark_width.min(DETAIL_ICON))
            .into(),
    };
    let quiet = style::text::muted;
    let words = Column::new()
        .push(
            Elided::new(text)
                .size(typography::body())
                .font(typography::ui())
                .width(typography::scaled(DETAIL_WIDTH)),
        )
        .push(
            label::caption(detail)
                .line_height(DETAIL_LEADING)
                .wrapping(iced::widget::text::Wrapping::Word)
                .style(quiet)
                .width(typography::scaled(DETAIL_WIDTH)),
        )
        .spacing(2);
    let mut content = row![
        container(slot)
            .width(mark_width)
            .padding(iced::Padding::default().top(1.0))
    ]
    .spacing(8)
    .align_y(iced::alignment::Vertical::Top);
    if let Some(glyph) = glyph {
        content = content.push(
            container(match glyph {
                Some(g) => Element::from(icon(g).size(DETAIL_ICON)),
                None => space::horizontal().width(DETAIL_ICON).into(),
            })
            .width(DETAIL_ICON_SLOT)
            .padding(iced::Padding::default().top(1.0)),
        );
    }
    let mut content = content.push(words);
    if let Some(shortcut) = shortcut {
        content = content.push(space::horizontal().width(Fill));
        content = content.push(label::caption(shortcut).style(quiet));
    }
    let (top, bottom) = DETAIL_PAD;
    container(content)
        .padding(iced::Padding {
            top,
            right: 8.0,
            bottom,
            left: 8.0,
        })
        .width(Fill)
        .style(style::container::menu_item(highlighted, enabled, danger))
        .into()
}

#[cfg(test)]
#[path = "context_menu/tests.rs"]
mod tests;
