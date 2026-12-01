//! Vektör ikon seti.
//!
//! Unicode simgeleri farklı yazı tiplerinden geldiği için boyutları ve
//! taban çizgileri tutarsızdır. kentos-ui ikonları 16×16'lık bir ızgarada,
//! tek çizgi kalınlığıyla çizilir ve her boyutta aynı optik ağırlığı korur.
//!
//! ```ignore
//! use kentos_ui::icon::{Icon, icon};
//!
//! button(icon(Icon::ZoomIn)).on_press(Message::ZoomIn)
//! ```
//!
//! İkon varsayılan olarak içinde bulunduğu öğenin metin rengini alır
//! ([`Tone::Inherit`]); düğmenin etkin, üzerine gelinmiş ya da devre dışı
//! renkleri ikona da kendiliğinden yansır.

mod draw;
mod surface;
mod svg;
pub use svg::{Facts, facts};

use std::cell::RefCell;
use std::collections::HashMap;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg::{Handle as SvgHandle, Renderer as _, Svg as SvgImage};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::widget::canvas;
use iced::{Color, Element, Length, Rectangle, Renderer, Size, Theme, mouse};

use crate::theme::Tokens;

/// İkon setindeki bütün ikonlar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    // Görünüm
    ZoomIn,
    ZoomOut,
    ZoomExtents,
    Home,
    Target,
    // Katman ve seçim
    Eye,
    EyeOff,
    ClearSelection,
    Eraser,
    // Arayüz
    Contrast,
    Help,
    Terminal,
    ChevronDown,
    ChevronRight,
    /// Açılır listenin işareti: dolu, aşağı bakan üçgen. Şeritte listeyi açan her düğmenin adının yanında durur.
    Caret,
    // Dosya
    Document,
    DocumentNew,
    Folder,
    Save,
    SaveAs,
    Export,
    Print,
    Power,
    // Gezinme ve ölçüm araçları
    Pan,
    Select,
    Measure,
    // Çizim araçları
    Line,
    Polyline,
    Polygon,
    Rectangle,
    Circle,
    Point,
    // Katalog
    Drop,
    Type,
    Grid,
    Button,
    Table,
    Layout,
    Globe,
    // Öznitelik ve seçim
    Search,
    Filter,
    SelectAll,
    InvertSelection,
    Calendar,
    Clock,
    Link,
    ChevronUp,
    ChevronLeft,
    Close,
    Plus,
    Check,
    Warning,
    Properties,
    Minus,
    Copy,
    Hash,
    Slider,
    Lock,
    Undo,
    Open,
    // Durum çubuğu
    Magnet,
    Crosshair,
    Cube,
    Layers,
    // Geri bildirim
    Info,
    Success,
    Error,
    Stop,
    Retry,
    Import,
    Progress,
    // Yerleşim
    Tabs,
    More,
    ExpandAll,
    CollapseAll,
    Maximize,
    Restore,
    ViewSingle,
    ViewColumns,
    ViewRows,
    ViewThree,
    ViewQuad,
    Redo,
    Unlock,
    NoSelect,
    Ruler,
    North,
    // Oynatma
    Play,
    Pause,
    SkipBack,
    SkipForward,
    StepBack,
    StepForward,
    Legend,
    /// Arayüz kataloğunun 20×20'lik çizgi ikonlarından biri, SVG metniyle: 1,5 birim çizgi, yuvarlak uçlar,
    /// tutamaçlar dolu.
    Svg(&'static str),
}

impl Icon {
    /// Setteki bütün ikonlar, yukarıdaki gruplama sırasıyla.
    pub const ALL: [Icon; 94] = [
        Icon::ZoomIn,
        Icon::ZoomOut,
        Icon::ZoomExtents,
        Icon::Home,
        Icon::Target,
        Icon::Eye,
        Icon::EyeOff,
        Icon::ClearSelection,
        Icon::Eraser,
        Icon::Contrast,
        Icon::Help,
        Icon::Terminal,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::Caret,
        Icon::Document,
        Icon::DocumentNew,
        Icon::Folder,
        Icon::Save,
        Icon::SaveAs,
        Icon::Export,
        Icon::Print,
        Icon::Power,
        Icon::Pan,
        Icon::Select,
        Icon::Measure,
        Icon::Line,
        Icon::Polyline,
        Icon::Polygon,
        Icon::Rectangle,
        Icon::Circle,
        Icon::Point,
        Icon::Drop,
        Icon::Type,
        Icon::Grid,
        Icon::Button,
        Icon::Table,
        Icon::Layout,
        Icon::Globe,
        Icon::Search,
        Icon::Filter,
        Icon::SelectAll,
        Icon::InvertSelection,
        Icon::Calendar,
        Icon::Clock,
        Icon::Link,
        Icon::ChevronUp,
        Icon::ChevronLeft,
        Icon::Close,
        Icon::Plus,
        Icon::Check,
        Icon::Warning,
        Icon::Properties,
        Icon::Minus,
        Icon::Copy,
        Icon::Hash,
        Icon::Slider,
        Icon::Lock,
        Icon::Undo,
        Icon::Open,
        Icon::Magnet,
        Icon::Crosshair,
        Icon::Cube,
        Icon::Layers,
        Icon::Info,
        Icon::Success,
        Icon::Error,
        Icon::Stop,
        Icon::Retry,
        Icon::Import,
        Icon::Progress,
        Icon::Tabs,
        Icon::More,
        Icon::ExpandAll,
        Icon::CollapseAll,
        Icon::Maximize,
        Icon::Restore,
        Icon::ViewSingle,
        Icon::ViewColumns,
        Icon::ViewRows,
        Icon::ViewThree,
        Icon::ViewQuad,
        Icon::Redo,
        Icon::Unlock,
        Icon::NoSelect,
        Icon::Ruler,
        Icon::North,
        Icon::Play,
        Icon::Pause,
        Icon::SkipBack,
        Icon::SkipForward,
        Icon::StepBack,
        Icon::StepForward,
        Icon::Legend,
    ];
}

/// İkonun rengi.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Tone {
    /// İçinde bulunduğu öğenin metin rengi (düğme, kap).
    #[default]
    Inherit,
    Text,
    Muted,
    Accent,
    /// Vurgunun güçlü hâli: etkin aracın ikonu.
    Highlight,
    OnAccent,
    Disabled,
    /// Hata.
    Danger,
    /// Tamamlanan iş.
    Success,
    /// Dikkat isteyen durum.
    Warning,
    Custom(Color),
}

impl Tone {
    fn resolve(self, theme: &Theme, inherited: Color) -> Color {
        let tokens = Tokens::of(theme);

        match self {
            Tone::Inherit => inherited,
            Tone::Text => tokens.text,
            Tone::Muted => tokens.muted,
            Tone::Accent => tokens.accent,
            Tone::Highlight => tokens.accent_hover,
            Tone::OnAccent => tokens.on_accent,
            Tone::Disabled => tokens.disabled(),
            Tone::Danger => tokens.danger,
            Tone::Success => tokens.success,
            Tone::Warning => tokens.warning,
            Tone::Custom(color) => color,
        }
    }
}

/// Bir katalog ikonunun ([`Icon::Svg`]) çizilen öğelerinin sayısı: okunamayan
/// öğe sayılmaz. Uygulama ikon setini bununla denetler.
pub fn svg_elements(markup: &str) -> usize {
    svg::parse(markup).len()
}

/// Bir ikonu tuval çerçevesinde `at` dikdörtgenine çizer (kendi resmini
/// tuvalde çizen bileşenler için, ör. bir diyagramın kutuları). Iced'in
/// `with_clip`'i koordinatları kaydırmadığı için yer burada verilir.
pub fn draw(frame: &mut canvas::Frame, icon: Icon, color: Color, at: iced::Rectangle) {
    frame.with_save(|f| {
        f.translate(iced::Vector::new(at.x, at.y));
        draw::icon_sized(f, icon, color, None, at.size());
    });
}

/// Varsayılan (16 piksel, miras renkli) bir ikon oluşturur.
pub fn icon(icon: Icon) -> Glyph {
    Glyph {
        icon,
        size: 16.0,
        width: None,
        tone: Tone::Inherit,
        weight: None,
    }
}

/// Ekrana çizilen ikon.
///
/// İkon, piksellerinde bir SVG belgesi olarak çizilir ve Iced'in SVG hattı onu ekranın piksel yoğunluğunda, tam kenar
/// yumuşatmayla rasterleştirir (resvg). Belge ikon, boyut ya da kalınlık değişene kadar tutulur; renk ve saydamlık
/// çizilirken verilir.
#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    icon: Icon,
    size: f32,
    /// A wide picture's width; none for a square icon.
    width: Option<f32>,
    tone: Tone,
    weight: Option<f32>,
}

impl Glyph {
    /// Kenar uzunluğu (piksel).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Geniş resim: genişliği (piksel), yüksekliği [`size`](Self::size).
    /// Izgara yüksekliğe göre ölçeklenir ve soldan başlar; resim 20 birim
    /// yüksekliğinde, genişliğin oranında uzun çizilir (bir tarama deseninin
    /// menüdeki örneği, docs/adr/0186 §11).
    pub fn wide(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn color(self, color: Color) -> Self {
        self.tone(Tone::Custom(color))
    }

    /// Çizgi kalınlığını boyuttan bağımsız, piksel olarak sabitler: büyük
    /// ikon ağırlaşmaz (DESIGN.md §7.3.1: şeridin büyük ikonları).
    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = Some(weight);
        self
    }
}

/// A glyph's place on whole pixels. The document is drawn as a picture of its size: at a fractional place (a column
/// centred in a group of fractional width, a 9 px arrow centred in a 26 px row) the GPU samples it between pixels and
/// a row or a column of its strokes comes out twice or not at all (the usage review's G30-49: the middle row's split
/// arrows flatter than the rows above and below).
fn snapped(bounds: Rectangle) -> Rectangle {
    Rectangle {
        x: bounds.x.round(),
        y: bounds.y.round(),
        width: bounds.width.round(),
        height: bounds.height.round(),
    }
}

/// What a glyph's SVG document depends on: the icon, its weight and its size (bits).
type Key = (Icon, Option<u32>, u32, u32);

#[derive(Default)]
struct State {
    /// The document drawn last, by its key.
    drawn: RefCell<Option<(Key, SvgHandle)>>,
}

thread_local! {
    /// The documents made, shared by every glyph of the same icon, weight and size.
    static DOCUMENTS: RefCell<HashMap<Key, SvgHandle>> = RefCell::new(HashMap::new());
}

/// The SVG document of `key`: made once a thread, kept while few enough.
fn document_of(key: Key, icon: Icon, weight: Option<f32>, size: Size) -> SvgHandle {
    DOCUMENTS.with(|documents| {
        let mut documents = documents.borrow_mut();
        if let Some(handle) = documents.get(&key) {
            return handle.clone();
        }
        // A bound on what a long session keeps (sizes animated, icons of every command).
        if documents.len() >= 4096 {
            documents.clear();
        }
        let handle = SvgHandle::from_memory(draw::document(icon, weight, size).into_bytes());
        documents.insert(key, handle.clone());
        handle
    })
}

impl<Message> Widget<Message, Theme, Renderer> for Glyph {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.width.unwrap_or(self.size)),
            Length::Fixed(self.size),
        )
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.width.unwrap_or(self.size), self.size)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = snapped(layout.bounds());
        if bounds.width <= 0.0 || bounds.height <= 0.0 {
            return;
        }
        let color = self.tone.resolve(theme, style.text_color);
        let state = tree.state.downcast_ref::<State>();
        let key = (
            self.icon,
            self.weight.map(f32::to_bits),
            bounds.width.to_bits(),
            bounds.height.to_bits(),
        );
        let handle = {
            let mut drawn = state.drawn.borrow_mut();
            match &*drawn {
                Some((k, handle)) if *k == key => handle.clone(),
                _ => {
                    let handle = document_of(key, self.icon, self.weight, bounds.size());
                    *drawn = Some((key, handle.clone()));
                    handle
                }
            }
        };
        // The document is black: the tone's colour replaces it, its alpha fades the whole.
        renderer.draw_svg(
            SvgImage::new(handle)
                .color(Color { a: 1.0, ..color })
                .opacity(color.a),
            bounds,
            bounds,
        );
    }
}

impl<'a, Message> From<Glyph> for Element<'a, Message> {
    fn from(glyph: Glyph) -> Self {
        Element::new(glyph)
    }
}

#[cfg(test)]
mod tests {
    use super::snapped;
    use iced::Rectangle;

    /// A glyph lands on whole pixels wherever the layout puts it: its picture is never sampled between them.
    #[test]
    fn a_glyph_lands_on_whole_pixels() {
        let arrow = snapped(Rectangle {
            x: 315.484,
            y: 79.5,
            width: 9.0,
            height: 9.0,
        });
        assert_eq!(
            arrow,
            Rectangle {
                x: 315.0,
                y: 80.0,
                width: 9.0,
                height: 9.0
            }
        );
        let wide = snapped(Rectangle {
            x: 0.25,
            y: 0.75,
            width: 120.4,
            height: 16.0,
        });
        assert_eq!(
            wide,
            Rectangle {
                x: 0.0,
                y: 1.0,
                width: 120.0,
                height: 16.0
            }
        );
    }
}
