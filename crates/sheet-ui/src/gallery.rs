//! The template gallery, “Pafta şablonları” (docs/sheet/design.md §11, §11a, §12, §13): the sections on the left,
//! Sistem · Benim; in the middle the cards, each the template's own plan drawn small as Kullan would make it, on this
//! project's drawing (the host's [`MapPainter`](crate::MapPainter)), with its badge, searched and filtered by paper
//! and kind; on the right the chosen template: its picture, how it stands with the project, its actions, what it needs
//! that the project lacks, and what it is. The order is the core's for the project (`rank_templates`: its type's
//! templates first, then its mode's, then the common ones); “Bütün türlerin şablonları” shows the others too, badged
//! with their type.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use iced::widget::{button, canvas, column, container, responsive, row, scrollable, space, stack};
use iced::{Center, Element, Fill, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use kentos_contracts::{ProjectType, Workspace};
use kentos_sheet::display::{self, DisplayList, Prim, RenderMode};
use kentos_sheet::model::{Orientation, Paper, SheetBook};
use kentos_sheet::preflight::Finding;
use kentos_sheet::profile::{
    RankedTemplate, TemplateFit, rank_templates, rank_templates_for_types,
};
use kentos_sheet::template::{
    InstanceIds, InstanceOptions, PaperChoice, Template, instantiate, system_templates,
};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{Choice, Confirm, Dialog, InputField, Select, Switch, Tip, overlay, tip};

use crate::designer::{Designer, Effect, Say};
use crate::library::{CardSource, TemplateAction};
use crate::message::Message;
use crate::paint::{self, Maps, Options, Xf};
use crate::painter::Painter;
use crate::pictures::{self, Raster};
use crate::store::StoredTemplate;

// The type's methods by topic (plan/bakim.md BK-40).
mod templates;

/// The gallery's sections.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    System,
    Mine,
}

impl Source {
    pub const ALL: [Source; 2] = [Source::System, Source::Mine];

    /// The section a card is listed in.
    pub fn of(s: CardSource) -> Source {
        match s {
            CardSource::System => Source::System,
            CardSource::Device => Source::Mine,
        }
    }

    fn glyph(self) -> Icon {
        match self {
            Source::System => Icon::Lock,
            Source::Mine => crate::icons::STYLES,
        }
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Source::System => "Sistem",
            Source::Mine => "Benim",
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GalleryMessage {
    Open,
    Close,
    Source(Source),
    Query(String),
    Paper(Option<Paper>),
    Kind(Option<String>),
    AllModes(bool),
    Pick(String),
    /// The paper Kullan lays the template out on; none: its recommended one.
    UsePaper(Option<PaperChoice>),
    Use,
    Act(TemplateAction),
    /// The question over the gallery answered: go on (true) or not.
    Answer(bool),
}

/// A question the gallery asks before it acts.
#[derive(Clone, Debug, PartialEq)]
pub enum Asking {
    /// Sil: a template of this device.
    Delete { id: String, name: String },
    /// Kullan, though the project lacks what the template needs.
    Needs {
        id: String,
        name: String,
        needs: Vec<String>,
    },
}

/// A card's picture: the template laid out as Kullan would make it, its pictures decoded.
#[derive(Debug)]
pub(crate) struct Thumb {
    /// What it was made from: the template's id, revision and date, and where its maps look.
    key: String,
    pub list: Option<DisplayList>,
    /// The list cut at its maps and pictures (`paint::plan`): a canvas each, in order, so a
    /// picture keeps its place (a renderer draws a canvas's pictures over its shapes).
    plan: paint::Plan,
    /// A cache a canvas: the layers and the maps and pictures between them, in order.
    caches: Vec<canvas::Cache>,
    /// The same for the details' picture of the selected card. The card and the details draw
    /// the template in one frame, and a canvas cache drawn twice in a frame has its text made
    /// ready twice by iced's text renderer (iced_wgpu 0.14, cryoglyph 0.1): the second time
    /// recalls the staging buffer the first wrote into the unsent frame, and wgpu stops the
    /// program at the frame's submission (“still mapped”).
    preview: Vec<canvas::Cache>,
    /// The painter's revision the cache holds.
    painted: Cell<u64>,
    pictures: BTreeMap<String, Option<Rc<Raster>>>,
    /// What a sheet made from it would lack in this project (the preflight's `needs_…`).
    pub needs: Vec<Finding>,
}

#[derive(Debug, Default)]
pub struct Gallery {
    pub source: Source,
    pub query: String,
    pub paper: Option<Paper>,
    pub kind: Option<String>,
    pub all_modes: bool,
    pub selected: Option<String>,
    pub use_paper: Option<PaperChoice>,
    pub asking: Option<Asking>,
    pub(crate) thumbs: BTreeMap<String, Thumb>,
}

/// A template of the gallery with what the card says of it.
pub(crate) struct Card<'a> {
    pub id: &'a str,
    pub template: &'a Template,
    pub source: CardSource,
    /// Another type's or mode's badge (“İmar planı şablonu”), from the core.
    pub mode: Option<String>,
    pub fit: TemplateFit,
    /// Shown without “Bütün türlerin şablonları”.
    pub matches: bool,
}

/// Text in the warning tone (a template file that does not read, a declination not known).
pub(crate) fn warning(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(Tokens::of(theme).warning),
    }
}

/// A card as the host and the tests read it: what the gallery lists now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardView {
    pub id: String,
    pub name: String,
    pub source: CardSource,
}

/// How a card stands with the project.
fn fit_label(f: TemplateFit) -> &'static str {
    match f {
        TemplateFit::ProjectType => "İşin türüne uygun",
        TemplateFit::Workspace => "Proje türüne uygun",
        TemplateFit::Common => "Ortak: her proje türünde",
        TemplateFit::Other => "Başka bir proje türü için",
    }
}

pub(crate) fn paper_name(p: Paper) -> &'static str {
    match p {
        Paper::A0 => "A0",
        Paper::A1 => "A1",
        Paper::A2 => "A2",
        Paper::A3 => "A3",
        Paper::A4 => "A4",
        Paper::A5 => "A5",
        Paper::B0 => "B0",
        Paper::B1 => "B1",
        Paper::B2 => "B2",
        Paper::B3 => "B3",
        Paper::B4 => "B4",
        Paper::Custom => "Özel",
    }
}

/// “A3 yatay”: a paper choice as the gallery writes it.
pub(crate) fn paper_text(c: &PaperChoice) -> String {
    format!(
        "{} {}",
        paper_name(c.paper),
        if c.orientation == Orientation::Landscape {
            "yatay"
        } else {
            "dikey"
        }
    )
}

/// A paper's size in millimetres, in its orientation.
fn paper_mm(c: &PaperChoice) -> Option<(f64, f64)> {
    let s = kentos_sheet::paper::paper_size(c.paper, c.orientation)?;
    Some((f64::from(s.width) / 1000.0, f64::from(s.height) / 1000.0))
}

/// A category as the gallery writes it: “teknik” → “Teknik”, “imar” → “İmar”.
pub(crate) fn category_label(c: &str) -> String {
    let mut chars = c.chars();
    match chars.next() {
        Some('i') => format!("İ{}", chars.as_str()),
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A project's mode by name (an older project's or template's may be CBS).
fn mode_label(w: Option<Workspace>) -> &'static str {
    match w {
        None | Some(Workspace::Cad) => "CAD",
        Some(_) => "CBS",
    }
}

/// A project type's name (an older template's among them).
pub(crate) fn type_label(t: ProjectType) -> &'static str {
    match t {
        ProjectType::Cad => "Genel CAD",
        ProjectType::Gis => "CBS",
        ProjectType::LandReadjustment => "18 uygulaması",
        ProjectType::ZoningPlan => "İmar planı",
        ProjectType::Subdivision => "İfraz / tevhit",
        ProjectType::Road => "Yol",
        ProjectType::Architecture => "Mimari",
    }
}

/// A template's layouts (design §3.2a): each with the papers it is for.
fn layouts_of(t: &Template) -> String {
    let vs = &t.sheet.variants;
    if vs.is_empty() {
        return "Temel düzen: her kâğıtta kısıtlarıyla yerleşir.".to_owned();
    }
    vs.iter()
        .map(|v| {
            format!(
                "{} · {}",
                v.name,
                crate::text::lower(&condition_text(&v.when))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A layout's condition: “Yatay; genişlik en çok 420 mm”.
fn condition_text(w: &kentos_sheet::model::VariantCondition) -> String {
    let mm = |um: i32| kentos_geometry_core::display::fixed(f64::from(um) / 1000.0, 0);
    let mut parts = vec![
        if w.orientation == Orientation::Landscape {
            "Yatay"
        } else {
            "Dikey"
        }
        .to_owned(),
    ];
    let mut range = |label: &str, a: Option<i32>, b: Option<i32>| match (a, b) {
        (Some(a), Some(b)) if a == b => parts.push(format!("{label} {} mm", mm(a))),
        (Some(a), Some(b)) => parts.push(format!("{label} {}–{} mm", mm(a), mm(b))),
        (Some(a), None) => parts.push(format!("{label} en az {} mm", mm(a))),
        (None, Some(b)) => parts.push(format!("{label} en çok {} mm", mm(b))),
        (None, None) => {}
    };
    range("genişlik", w.min_width, w.max_width);
    range("yükseklik", w.min_height, w.max_height);
    parts.join("; ")
}

/// Where a template is kept.
fn where_text(s: CardSource) -> &'static str {
    match s {
        CardSource::System => "Uygulamayla gelir.",
        CardSource::Device => "Bu cihazda.",
    }
}

/// Where a paper stands in the series (A before B, then by number).
fn series(p: Paper) -> u32 {
    match p {
        Paper::A0 => 0,
        Paper::A1 => 1,
        Paper::A2 => 2,
        Paper::A3 => 3,
        Paper::A4 => 4,
        Paper::A5 => 5,
        Paper::B0 => 100,
        Paper::B1 => 101,
        Paper::B2 => 102,
        Paper::B3 => 103,
        Paper::B4 => 104,
        Paper::Custom => 1000,
    }
}

/// The ids of a preview's sheet, fixed (its maps' pictures keep their place from one opening to the next).
fn preview_ids(t: &Template) -> InstanceIds {
    InstanceIds {
        sheet: "onizleme".into(),
        master: t.master.as_ref().map(|_| "onizleme-ana".into()),
        items: (0..t.sheet.items.len()).map(|i| format!("o{i}")).collect(),
        master_items: t
            .master
            .iter()
            .flat_map(|m| (0..m.items.len()).map(|i| format!("oa{i}")))
            .collect(),
    }
}

impl Designer {
    /// A sheet made from a template as Kullan would make it (the drawing
    /// area's centre, the plot scale), in a book of its own: the card's
    /// picture and what its preflight finds that the project lacks.
    fn thumb_of(&self, t: &Template, key: String) -> Thumb {
        let options = InstanceOptions {
            center: self.ctx.center,
            scale: self.ctx.capabilities.plot_scale,
            ..InstanceOptions::default()
        };
        let mut thumb = Thumb {
            key,
            list: None,
            plan: paint::Plan::default(),
            caches: Vec::new(),
            preview: Vec::new(),
            painted: Cell::new(u64::MAX),
            pictures: BTreeMap::new(),
            needs: Vec::new(),
        };
        let Ok(inst) = instantiate(t, &preview_ids(t), &options) else {
            return thumb;
        };
        thumb.pictures = inst
            .asset_bytes
            .iter()
            .map(|a| {
                let raster = kentos_sheet::template::base64_decode(&a.data)
                    .and_then(|b| pictures::decode(&b))
                    .map(Rc::new);
                (a.meta.sha256.clone(), raster)
            })
            .collect();
        let book = SheetBook {
            assets: inst.assets,
            masters: inst.master.into_iter().collect(),
            sheets: vec![inst.sheet],
            ..SheetBook::default()
        };
        let inputs = self.inputs(RenderMode::Design);
        thumb.list = display::build(&book, "onizleme", &inputs)
            .ok()
            .map(|(l, _)| l);
        if let Some(list) = &thumb.list {
            thumb.plan = paint::plan(list);
            let canvases = thumb.plan.layers.len() + thumb.plan.maps.len();
            thumb.caches = (0..canvases).map(|_| canvas::Cache::new()).collect();
            thumb.preview = (0..canvases).map(|_| canvas::Cache::new()).collect();
        }
        for f in kentos_sheet::preflight::preflight(&book, "onizleme", &inputs).unwrap_or_default()
        {
            if f.code.starts_with("needs_") && !thumb.needs.iter().any(|n| n.code == f.code) {
                thumb.needs.push(f);
            }
        }
        thumb
    }

    /// Every card the gallery has, in the core's order for the project: the
    /// system's, and the templates kept here.
    fn every_card(&self) -> Vec<Card<'_>> {
        let card = |id, template, source| {
            Some(Card {
                id,
                template,
                source,
                mode: None,
                fit: TemplateFit::Common,
                matches: true,
            })
        };
        let mut cards: Vec<Option<Card<'_>>> = system_templates()
            .iter()
            .map(|t| card(t.meta.id.as_str(), t, CardSource::System))
            .chain(
                self.user_templates
                    .iter()
                    .map(|r| card(r.id.as_str(), &r.template, CardSource::Device)),
            )
            .collect();
        let metas: Vec<_> = cards
            .iter()
            .flatten()
            .map(|c| {
                let mut m = c.template.meta.clone();
                m.id = c.id.to_owned();
                m
            })
            .collect();
        // A program of some types (docs/adr/0802) ranks by them; one of every type by the project's.
        let ranked: Vec<RankedTemplate> = if self.ctx.project_types.is_empty() {
            rank_templates(&metas, self.ctx.workspace, self.ctx.project_type)
        } else {
            rank_templates_for_types(&metas, self.ctx.workspace, &self.ctx.project_types)
        };
        let mut out = Vec::with_capacity(cards.len());
        for r in ranked {
            let slot = cards
                .iter_mut()
                .find(|c| c.as_ref().is_some_and(|c| c.id == r.id));
            if let Some(mut c) = slot.and_then(Option::take) {
                c.fit = r.fit;
                c.matches = r.matches;
                c.mode = r.badge;
                out.push(c);
            }
        }
        out
    }

    /// The cards of the gallery's section for its query, in the core's order.
    pub(crate) fn cards(&self, g: &Gallery) -> Vec<Card<'_>> {
        let words: Vec<String> = crate::text::fold(&g.query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        self.every_card()
            .into_iter()
            .filter(|c| Source::of(c.source) == g.source)
            .filter(|c| g.all_modes || c.matches)
            .filter(|c| {
                g.paper
                    .is_none_or(|p| c.template.meta.papers.iter().any(|x| x.paper == p))
            })
            .filter(|c| {
                g.kind
                    .as_ref()
                    .is_none_or(|k| &c.template.meta.category == k)
            })
            .filter(|c| {
                if words.is_empty() {
                    return true;
                }
                let m = &c.template.meta;
                let hay = crate::text::fold(&format!(
                    "{} {} {} {}",
                    m.name,
                    m.description,
                    m.category,
                    m.tags.join(" ")
                ));
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .collect()
    }

    /// The cards the open gallery lists now, in its order (none while it is closed).
    pub fn gallery_cards(&self) -> Vec<CardView> {
        let Some(g) = &self.gallery else {
            return Vec::new();
        };
        self.cards(g)
            .into_iter()
            .map(|c| CardView {
                id: c.id.to_owned(),
                name: c.template.meta.name.clone(),
                source: c.source,
            })
            .collect()
    }

    /// Whether the template gallery is open.
    pub fn gallery_open(&self) -> bool {
        self.gallery.is_some()
    }

    /// The question the open gallery asks now (Sil, Kullan with what the project lacks).
    pub fn gallery_asking(&self) -> Option<&Asking> {
        self.gallery.as_ref().and_then(|g| g.asking.as_ref())
    }

    /// The templates kept on this device, as the sheet mode read them last.
    pub fn device_templates(&self) -> &[StoredTemplate] {
        &self.user_templates
    }

    /// The card the gallery shows on the right.
    pub(crate) fn picked_card(&self) -> Option<Card<'_>> {
        let g = self.gallery.as_ref()?;
        let id = g.selected.as_deref()?;
        self.every_card().into_iter().find(|c| c.id == id)
    }

    /// The template the gallery shows on the right.
    pub(crate) fn picked(&self) -> Option<&Template> {
        self.picked_card().map(|c| c.template)
    }

    /// The key of a card's picture: the template's revision, where Kullan would place its maps
    /// and what the project has (what the template needs that it lacks).
    fn thumb_key(&self, t: &Template) -> String {
        let m = &t.meta;
        let caps = &self.ctx.capabilities;
        format!(
            "{}|{}|{}|{:?}|{:?}|{}|{}",
            m.id,
            m.revision,
            m.updated,
            self.ctx.center.map(|c| (c.x.to_bits(), c.y.to_bits())),
            caps.plot_scale,
            caps.georeferenced,
            caps.attribute_layers
        )
    }

    /// The pictures of the cards shown now (and the chosen one's), worked out once each.
    pub(crate) fn ensure_thumbs(&mut self) {
        let Some(g) = &self.gallery else {
            return;
        };
        let picked = self.picked_card();
        let wanted: Vec<(String, String, Template)> = self
            .cards(g)
            .iter()
            .chain(picked.iter())
            .map(|c| {
                (
                    c.id.to_owned(),
                    self.thumb_key(c.template),
                    c.template.clone(),
                )
            })
            .filter(|(id, key, _)| g.thumbs.get(id).is_none_or(|t| &t.key != key))
            .collect();
        let made: Vec<(String, Thumb)> = wanted
            .into_iter()
            .map(|(id, key, t)| (id, self.thumb_of(&t, key)))
            .collect();
        if let Some(g) = &mut self.gallery {
            for (id, thumb) in made {
                g.thumbs.insert(id, thumb);
            }
        }
    }

    /// The templates kept here, read again (one was saved or deleted).
    pub(crate) fn read_templates(&mut self) {
        if let Some(store) = &self.store {
            (self.user_templates, self.refused) = store.records();
        }
    }

    pub(crate) fn gallery_update(&mut self, m: GalleryMessage) -> Vec<Effect> {
        let mut effects = Vec::new();
        match m {
            GalleryMessage::Open => {
                let preferred = self.profile.default_template.clone();
                self.gallery = Some(Gallery {
                    selected: Some(preferred),
                    ..Gallery::default()
                });
                // What changed on the device since (another window of the program).
                self.read_templates();
            }
            GalleryMessage::Close => self.gallery = None,
            GalleryMessage::Source(s) => {
                if let Some(g) = &mut self.gallery {
                    g.source = s;
                    g.selected = None;
                    g.paper = None;
                    g.kind = None;
                }
            }
            GalleryMessage::Query(q) => {
                if let Some(g) = &mut self.gallery {
                    g.query = q;
                }
            }
            GalleryMessage::Paper(p) => {
                if let Some(g) = &mut self.gallery {
                    g.paper = p;
                }
            }
            GalleryMessage::Kind(k) => {
                if let Some(g) = &mut self.gallery {
                    g.kind = k;
                }
            }
            GalleryMessage::AllModes(on) => {
                if let Some(g) = &mut self.gallery {
                    g.all_modes = on;
                }
            }
            GalleryMessage::Pick(id) => {
                if let Some(g) = &mut self.gallery {
                    g.selected = Some(id);
                    g.use_paper = None;
                }
            }
            GalleryMessage::UsePaper(p) => {
                if let Some(g) = &mut self.gallery {
                    g.use_paper = p;
                }
            }
            GalleryMessage::Use => effects = self.act(TemplateAction::Use),
            GalleryMessage::Act(a) => effects = self.act(a),
            GalleryMessage::Answer(go) => {
                let asked = self.gallery.as_mut().and_then(|g| g.asking.take());
                if go {
                    effects = match asked {
                        Some(Asking::Delete { id, .. }) => self.delete_template(&id),
                        Some(Asking::Needs { id, .. }) => self.use_card(&id, false),
                        None => Vec::new(),
                    };
                }
            }
        }
        self.ensure_thumbs();
        effects
    }
}

// ── The window ───────────────────────────────────────────────────────────

/// What one canvas of a card's picture draws: the paper with its shadow and the first layer, a
/// later layer, or the map or picture between two layers (the plan's order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThumbPart {
    Layer(usize),
    Between(usize),
}

/// A card's picture, one canvas of it: the paper with its shadow, fitted in the box, its maps the
/// host's; every canvas of the picture fits it alike.
struct ThumbProgram<'a> {
    thumb: Option<&'a Thumb>,
    painter: Painter<'a>,
    part: ThumbPart,
    /// The details' picture: its own caches ([`Thumb::preview`]).
    preview: bool,
}

impl ThumbProgram<'_> {
    /// The canvas's cache: the layers first, then the maps and pictures between them.
    fn cache(thumb: &Thumb, part: ThumbPart, preview: bool) -> Option<&canvas::Cache> {
        let at = match part {
            ThumbPart::Layer(i) => i,
            ThumbPart::Between(i) => thumb.plan.layers.len() + i,
        };
        if preview {
            thumb.preview.get(at)
        } else {
            thumb.caches.get(at)
        }
    }
}

impl canvas::Program<Message> for ThumbProgram<'_> {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let Some(thumb) = self.thumb else {
            return Vec::new();
        };
        let Some(list) = &thumb.list else {
            if self.part != ThumbPart::Layer(0) {
                return Vec::new();
            }
            let mut frame = canvas::Frame::new(renderer, bounds.size());
            frame.fill_text(canvas::Text {
                content: "çizilemedi".into(),
                position: frame.center(),
                color: Tokens::of(theme).muted,
                align_x: iced::widget::text::Alignment::Center,
                align_y: iced::alignment::Vertical::Center,
                ..canvas::Text::default()
            });
            return vec![frame.into_geometry()];
        };
        let revision = self.painter.revision();
        if thumb.painted.get() != revision {
            for c in thumb.caches.iter().chain(&thumb.preview) {
                c.clear();
            }
            thumb.painted.set(revision);
        }
        let Some(cache) = Self::cache(thumb, self.part, self.preview) else {
            return Vec::new();
        };
        let geometry = cache.draw(renderer, bounds.size(), |frame| {
            let (pw, ph) = (f64::from(list.size.width), f64::from(list.size.height));
            let room = (
                f64::from(bounds.width) - 12.0,
                f64::from(bounds.height) - 12.0,
            );
            let k = (room.0 / pw).min(room.1 / ph).max(1e-6);
            let (w, h) = ((pw * k) as f32, (ph * k) as f32);
            let origin = Point::new((bounds.width - w) / 2.0, (bounds.height - h) / 2.0);
            let xf = Xf::new(k, origin);
            let pictures = |sha: &str| thumb.pictures.get(sha).cloned().flatten();
            match self.part {
                ThumbPart::Layer(i) => {
                    if i == 0 {
                        frame.fill_rectangle(
                            origin + Vector::new(0.0, 1.5),
                            Size::new(w, h),
                            iced::Color::from_rgba(0.0, 0.0, 0.0, 0.18),
                        );
                        paint::paper(frame, list, &xf);
                    }
                    if let Some(entries) = thumb.plan.layers.get(i) {
                        paint::paint_entries(frame, list, entries, &xf, &pictures, Options::SCREEN);
                    }
                }
                ThumbPart::Between(i) => {
                    let Some(e) = thumb.plan.maps.get(i) else {
                        return;
                    };
                    match list.prims.get(e.prim) {
                        Some(Prim::Map(m)) => paint::paint_map_in_place(
                            frame,
                            m,
                            &xf,
                            Maps::Painter(&*self.painter, false),
                            e.alpha,
                        ),
                        Some(Prim::Image(_)) => paint::paint_entries(
                            frame,
                            list,
                            std::slice::from_ref(e),
                            &xf,
                            &pictures,
                            Options::SCREEN,
                        ),
                        _ => {}
                    }
                }
            }
        });
        vec![geometry]
    }
}

/// A card's picture as its canvases stacked in the plan's order (a picture and a map's content
/// keep their place among the shapes, as on the stage).
fn thumb_stack<'a>(
    g: &'a Gallery,
    id: &str,
    painter: &Painter<'a>,
    width: impl Into<iced::Length> + Copy,
    height: f32,
    preview: bool,
) -> Element<'a, Message> {
    let made = g.thumbs.get(id);
    let parts: Vec<ThumbPart> = match made {
        Some(t) if t.list.is_some() => {
            let mut parts = Vec::new();
            for i in 0..t.plan.layers.len() {
                parts.push(ThumbPart::Layer(i));
                if i < t.plan.maps.len() {
                    parts.push(ThumbPart::Between(i));
                }
            }
            parts
        }
        _ => vec![ThumbPart::Layer(0)],
    };
    let canvases: Vec<Element<'a, Message>> = parts
        .into_iter()
        .map(|part| {
            canvas(ThumbProgram {
                thumb: made,
                painter: painter.clone(),
                part,
                preview,
            })
            .width(Fill)
            .height(Fill)
            .into()
        })
        .collect();
    iced::widget::Stack::with_children(canvases)
        .width(width)
        .height(height)
        .into()
}

/// The selected card's picture in the details, on caches of its own ([`Thumb::preview`]).
fn thumb<'a>(
    g: &'a Gallery,
    id: &str,
    painter: &Painter<'a>,
    width: f32,
    height: f32,
) -> Element<'a, Message> {
    thumb_stack(g, id, painter, width, height, true)
}

/// The gallery's size in the room the window gives it: 1240 wide with
/// a body 580 high at its largest, smaller in a smaller window, the
/// cards two to a row when three would be too narrow.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fitted {
    /// The window's width, as [`Dialog::width`] takes it (unscaled).
    width: f32,
    /// The body's height: sections, cards and details.
    body: f32,
    columns: usize,
}

impl Fitted {
    /// Title, filters and foot with the window's padding (12-pixel text), and the room left around it.
    const CHROME: f32 = 160.0;
    const MARGIN: f32 = 24.0;
    /// The sections, the details and the spaces between them beside the cards.
    const BESIDE: f32 = 214.0 + 16.0 + 300.0 + 16.0 + 36.0;

    fn of(room: Size) -> Fitted {
        let width = typography::unscaled(room.width - 2.0 * Self::MARGIN).clamp(860.0, 1240.0);
        let chrome = typography::scaled(Self::CHROME);
        let body = (room.height - chrome - 2.0 * Self::MARGIN).clamp(260.0, 580.0);
        let list = typography::scaled(width) - Self::BESIDE;
        Fitted {
            width,
            body,
            columns: if list >= 600.0 { 3 } else { 2 },
        }
    }
}

/// A card's picture as wide as its card.
fn thumb_fill<'a>(
    g: &'a Gallery,
    id: &str,
    painter: &Painter<'a>,
    height: f32,
) -> Element<'a, Message> {
    thumb_stack(g, id, painter, Fill, height, false)
}

fn badges<'a>(c: &Card<'_>) -> Element<'a, Message> {
    let b = c.source.badge();
    let mut r = row![tip(
        container(label::caption(b.label()).style(style::text::muted))
            .padding([1, 6])
            .style(style::container::badge),
        Tip::new(b.tip()),
        iced::widget::tooltip::Position::Top,
    )]
    .spacing(4);
    if let Some(m) = &c.mode {
        r = r.push(
            container(label::caption(m.clone()).style(style::text::muted))
                .padding([1, 6])
                .style(style::container::badge),
        );
    }
    r.wrap().into()
}

/// The question over the gallery.
fn question(asking: &Asking) -> Element<'_, Message> {
    let gm = Message::Gallery;
    let (title, message, detail, confirm) = match asking {
        Asking::Delete { name, .. } => (
            "Şablonu sil",
            format!("“{name}” bu cihazdan silinsin mi?"),
            "Ondan yapılmış paftalar kalır: onlar şablonun kopyasıdır.".to_owned(),
            "Sil",
        ),
        Asking::Needs { name, needs, .. } => (
            "Projede eksik olanlar var",
            format!("“{name}” şablonundan yapılacak paftada eksikler olacak:"),
            needs.join("\n"),
            "Yine de kullan",
        ),
    };
    let mut c = Confirm::new(
        title,
        gm(GalleryMessage::Answer(true)),
        gm(GalleryMessage::Answer(false)),
    )
    .message(message)
    .detail(detail)
    .confirm(confirm);
    if matches!(asking, Asking::Delete { .. }) {
        c = c.destructive();
    }
    c.into()
}

impl Designer {
    /// The gallery and the question over it.
    pub(crate) fn gallery_window<'a>(
        &'a self,
        g: &'a Gallery,
        painter: Painter<'a>,
    ) -> Element<'a, Message> {
        let gm = Message::Gallery;
        // As large as the window lets it be.
        let base: Element<'a, Message> = responsive(move |room| {
            overlay::modal(
                self.gallery_view(g, painter.clone(), Fitted::of(room)),
                gm(GalleryMessage::Close),
            )
        })
        .into();
        if let Some(a) = &g.asking {
            return stack![
                base,
                overlay::modal(question(a), gm(GalleryMessage::Answer(false)))
            ]
            .into();
        }
        base
    }

    /// The gallery window.
    fn gallery_view<'a>(
        &'a self,
        g: &'a Gallery,
        painter: Painter<'a>,
        fit: Fitted,
    ) -> Element<'a, Message> {
        let gm = Message::Gallery;
        let every = self.every_card();
        // The sections, each with its count.
        let mut nav = column![].spacing(2).width(214);
        for s in Source::ALL {
            let shown = every
                .iter()
                .filter(|c| Source::of(c.source) == s && (g.all_modes || c.matches))
                .count();
            let line = row![
                icon(s.glyph()).size(15.0),
                label::body(s.to_string()).width(Fill),
                label::caption(shown.to_string()).style(style::text::muted)
            ]
            .spacing(8)
            .align_y(Center);
            nav = nav.push(
                button(line)
                    .on_press(gm(GalleryMessage::Source(s)))
                    .width(Fill)
                    .padding([6, 10])
                    .style(style::button::navigation(g.source == s)),
            );
        }
        nav = nav.push(space().height(8));
        nav = nav.push(
            label::caption(format!(
                "Sıra: önce işin türüne, sonra proje türüne ({}) uyanlar, sonra ortak şablonlar.{}",
                mode_label(self.ctx.workspace),
                if g.all_modes {
                    " Başka türlerinkiler en sonda, tür rozetiyle."
                } else {
                    ""
                }
            ))
            .style(style::text::muted),
        );
        if g.source == Source::Mine {
            for r in &self.refused {
                nav = nav.push(
                    label::caption(format!(
                        "Bu cihazdaki “{}” şablonu okunamadı: {} Kayıt olduğu gibi korunuyor.",
                        r.file, r.reason
                    ))
                    .style(warning),
                );
            }
        }

        // The filters: the papers and kinds the section's cards use.
        let mut papers: Vec<Paper> = Vec::new();
        let mut kinds: Vec<String> = Vec::new();
        for c in every.iter().filter(|c| Source::of(c.source) == g.source) {
            for p in &c.template.meta.papers {
                if !papers.contains(&p.paper) {
                    papers.push(p.paper);
                }
            }
            let k = &c.template.meta.category;
            if !k.is_empty() && !kinds.contains(k) {
                kinds.push(k.clone());
            }
        }
        papers.sort_by_key(|p| series(*p));
        kinds.sort_by_key(|k| crate::text::fold(k));
        let paper_choices: Vec<Choice> = std::iter::once(Choice::new("Kâğıt: Hepsi"))
            .chain(
                papers
                    .iter()
                    .map(|p| Choice::new(format!("Kâğıt: {}", paper_name(*p)))),
            )
            .collect();
        let paper_at = g
            .paper
            .and_then(|p| papers.iter().position(|x| *x == p))
            .map_or(0, |i| i + 1);
        let kind_choices: Vec<Choice> = std::iter::once(Choice::new("Tür: Hepsi"))
            .chain(
                kinds
                    .iter()
                    .map(|k| Choice::new(format!("Tür: {}", category_label(k)))),
            )
            .collect();
        let kind_at = g
            .kind
            .as_ref()
            .and_then(|k| kinds.iter().position(|x| x == k))
            .map_or(0, |i| i + 1);
        let filters = row![
            InputField::new("Şablon ara: ruhsat, antet, rapor…", &g.query)
                .on_input(move |q| gm(GalleryMessage::Query(q)))
                .icon(Icon::Search)
                .clear(gm(GalleryMessage::Query(String::new())))
                .width(Fill),
            container(
                Select::new(paper_choices, Some(paper_at), move |i| {
                    gm(GalleryMessage::Paper(
                        i.checked_sub(1).and_then(|i| papers.get(i).copied()),
                    ))
                })
                .searchable(false)
            )
            .width(150),
            container(
                Select::new(kind_choices, Some(kind_at), move |i| {
                    gm(GalleryMessage::Kind(
                        i.checked_sub(1).and_then(|i| kinds.get(i).cloned()),
                    ))
                })
                .searchable(false)
            )
            .width(170),
            tip(
                Switch::new(g.all_modes, move |on| gm(GalleryMessage::AllModes(on)))
                    .label("Bütün türlerin şablonları"),
                Tip::new("Bütün türlerin şablonları").body(
                    "Başka proje türlerinin şablonlarını da gösterir; tür rozetiyle. Veri türden bağımsızdır: her şablon kullanılabilir."
                ),
                iced::widget::tooltip::Position::Bottom,
            ),
        ]
        .spacing(10)
        .align_y(Center);

        // The cards, three a row.
        let cards = self.cards(g);
        let hidden = if g.all_modes {
            0
        } else {
            every
                .iter()
                .filter(|c| Source::of(c.source) == g.source && !c.matches)
                .count()
        };
        let mut head = row![label::caption(format!(
            "{}: {} şablon",
            g.source,
            cards.len()
        ))]
        .spacing(6);
        if hidden > 0 {
            head = head.push(
                label::caption(format!(
                    "· {hidden} şablon başka türlerin (“Bütün türlerin şablonları” ile görünür)"
                ))
                .style(style::text::muted),
            );
        }
        let searching = !g.query.trim().is_empty() || g.paper.is_some() || g.kind.is_some();
        let body: Element<'a, Message> = if cards.is_empty() {
            let (title, sub) = match g.source {
                _ if searching => (
                    "Eşleşen şablon yok",
                    "Aramayı ya da kâğıt ve tür süzgeçlerini değiştirin; başka türlerin şablonları için “Bütün türlerin şablonları”nı açın.",
                ),
                Source::System => ("Sistem şablonu yok", "Sistem şablonları uygulamayla gelir."),
                Source::Mine => (
                    "Henüz şablonunuz yok",
                    "Bir paftayı şeridin Pafta sekmesinde “Şablon olarak kaydet” ile buraya alın; bu cihazda saklanır.",
                ),
            };
            container(
                column![
                    icon(crate::icons::TEMPLATE).size(28.0),
                    label::strong(title),
                    label::muted(sub)
                ]
                .spacing(6)
                .align_x(Center)
                .max_width(420),
            )
            .center(Fill)
            .into()
        } else {
            let mut grid = column![].spacing(12);
            for chunk in cards.chunks(fit.columns) {
                let mut r = row![].spacing(12);
                for c in chunk {
                    let selected = g.selected.as_deref() == Some(c.id);
                    let meta = format!(
                        "{} · {}",
                        c.template
                            .meta
                            .papers
                            .first()
                            .map(paper_text)
                            .unwrap_or_default(),
                        category_label(&c.template.meta.category)
                    );
                    // Three to a row, each a third of the list's width.
                    let card = column![
                        container(thumb_fill(g, c.id, &painter, 124.0))
                            .width(Fill)
                            .style(style::container::bordered),
                        label::strong(c.template.meta.name.clone()),
                        label::caption(meta).style(style::text::muted),
                        badges(c),
                    ]
                    .spacing(4)
                    .width(Fill);
                    r = r.push(
                        button(card)
                            .on_press(gm(GalleryMessage::Pick(c.id.to_owned())))
                            .padding(5)
                            .width(Fill)
                            .style(style::button::library_tile(selected)),
                    );
                }
                // A short last row keeps the cards' width.
                for _ in chunk.len()..fit.columns {
                    r = r.push(space().width(Fill));
                }
                grid = grid.push(r);
            }
            scrollable(container(grid).padding(iced::Padding::from([4, 2]).right(14)))
                .height(Fill)
                .into()
        };

        let details = self.details_view(g, &painter);
        let content = column![
            filters,
            row![
                nav,
                column![head, body].spacing(8).width(Fill),
                container(details).width(300).height(Fill)
            ]
            .spacing(16)
            .height(fit.body),
        ]
        .spacing(12);

        // At the foot: the paper Kullan uses, Kapat, Kullan.
        let picked = self.picked_card();
        let mut window = Dialog::new("Pafta şablonları")
            .on_close(Message::Gallery(GalleryMessage::Close))
            .hint("Esc")
            .push(content);
        if let Some(c) = &picked
            && !c.template.meta.papers.is_empty()
        {
            let papers = c.template.meta.papers.clone();
            let chosen = g
                .use_paper
                .and_then(|p| papers.iter().position(|x| *x == p))
                .unwrap_or(0);
            let choices: Vec<Choice> = papers
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    Choice::new(format!(
                        "{}{}",
                        paper_text(p),
                        if i == 0 { " (önerilen)" } else { "" }
                    ))
                })
                .collect();
            window = window.action(
                row![
                    label::caption("Kâğıt").style(style::text::muted),
                    container(
                        Select::new(choices, Some(chosen), move |i| {
                            gm(GalleryMessage::UsePaper(
                                (i > 0).then(|| papers.get(i).copied()).flatten(),
                            ))
                        })
                        .searchable(false)
                    )
                    .width(190)
                ]
                .spacing(8)
                .align_y(Center),
            );
        }
        let use_button = tip(
            button(
                row![icon(Icon::Check).size(16.0), label::body("Kullan")]
                    .spacing(6)
                    .align_y(Center),
            )
            .on_press_maybe(picked.is_some().then(|| gm(GalleryMessage::Use)))
            .padding(kentos_ui::theme::metrics::action())
            .style(style::button::primary),
            Tip::new("Kullan").body(TemplateAction::Use.tip()),
            iced::widget::tooltip::Position::Top,
        );
        window
            .action(
                button(label::body("Kapat"))
                    .on_press(gm(GalleryMessage::Close))
                    .padding(kentos_ui::theme::metrics::action())
                    .style(style::button::secondary),
            )
            .action(use_button)
            .width(fit.width)
            .into()
    }

    /// The chosen card on the right: picture, badge, fit, actions, needs, what it is.
    fn details_view<'a>(&'a self, g: &'a Gallery, painter: &Painter<'a>) -> Element<'a, Message> {
        let gm = Message::Gallery;
        let Some(c) = self.picked_card() else {
            return container(
                column![
                    icon(crate::icons::TEMPLATE).size(28.0),
                    label::strong("Bir şablon seçin"),
                    label::muted(
                        "Sistem şablonları salt okunurdur: kullanılır, kopyalanır, kopyası düzenlenir. Kendi şablonlarınız bu cihazda saklanır."
                    ),
                ]
                .spacing(6)
                .align_x(Center),
            )
            .center(Fill)
            .into();
        };
        let mut actions = row![].spacing(6);
        for a in TemplateAction::DETAILS {
            let Some(name) = a.label(c.source) else {
                continue;
            };
            let glyph = match a {
                TemplateAction::Duplicate => crate::icons::COPY,
                TemplateAction::Edit => crate::icons::EDIT,
                TemplateAction::Use | TemplateAction::Delete => crate::icons::TRASH,
            };
            let b = button(
                row![icon(glyph).size(14.0), label::caption(name)]
                    .spacing(4)
                    .align_y(Center),
            )
            .on_press(gm(GalleryMessage::Act(a)))
            .padding(kentos_ui::theme::metrics::action())
            .style(if a == TemplateAction::Delete {
                style::button::danger_outline
            } else {
                style::button::secondary
            });
            let t = Tip::new(name).body(a.tip());
            actions = actions.push(tip(b, t, iced::widget::tooltip::Position::Top));
        }
        let m = &c.template.meta;
        let field = |k: &'static str, v: String| {
            column![label::caption(k).style(style::text::muted), label::body(v)].spacing(1)
        };
        let mut col = column![
            container(thumb(g, c.id, painter, 280.0, 182.0)).style(style::container::bordered),
            label::heading(m.name.clone()),
            badges(&c),
            row![
                icon(if c.fit == TemplateFit::Other {
                    Icon::Info
                } else {
                    Icon::Check
                })
                .size(14.0),
                label::caption(fit_label(c.fit))
            ]
            .spacing(6)
            .align_y(Center),
            actions.wrap(),
        ]
        .spacing(8);
        if let Some(th) = g.thumbs.get(c.id)
            && !th.needs.is_empty()
        {
            let said: Vec<&str> = th.needs.iter().map(|f| f.message.as_str()).collect();
            col = col.push(
                container(
                    row![
                        icon(Icon::Warning).size(14.0),
                        label::caption(format!(
                            "Projede eksik: {} Kullanmadan önce sorulur.",
                            said.join(" ")
                        ))
                    ]
                    .spacing(6),
                )
                .padding(8)
                .style(style::container::bordered),
            );
        }
        let mut fields = column![].spacing(6);
        if !m.description.is_empty() {
            fields = fields.push(field("Açıklama", m.description.clone()));
        }
        if let Some(first) = m.papers.first() {
            let size = paper_mm(first).map_or(String::new(), |(w, h)| {
                format!(
                    " ({} × {} mm)",
                    kentos_geometry_core::display::fixed(w, 0),
                    kentos_geometry_core::display::fixed(h, 0)
                )
            });
            let rest = m.papers.iter().skip(1).map(paper_text);
            fields = fields.push(field(
                if m.papers.len() > 1 {
                    "Önerilen kâğıtlar"
                } else {
                    "Önerilen kâğıt"
                },
                std::iter::once(format!("{}{size}", paper_text(first)))
                    .chain(rest)
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }
        fields = fields.push(field("Yerleşim düzenleri", layouts_of(c.template)));
        fields = fields.push(field("Tür", category_label(&m.category)));
        let common = m.workspaces.is_empty()
            || (m.workspaces.contains(&Workspace::Cad) && m.workspaces.contains(&Workspace::Gis));
        fields = fields.push(field(
            "Proje türü",
            if common {
                "Ortak (bütün türler)".to_owned()
            } else {
                m.workspaces
                    .iter()
                    .map(|w| mode_label(Some(*w)))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        ));
        if !m.project_types.is_empty() {
            fields = fields.push(field(
                "İş türleri",
                m.project_types
                    .iter()
                    .map(|t| type_label(*t))
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }
        fields = fields.push(field(
            "Sürüm",
            if m.updated.is_empty() {
                m.revision.to_string()
            } else {
                format!(
                    "{} · {}",
                    m.revision,
                    m.updated.get(..10).unwrap_or(&m.updated)
                )
            },
        ));
        fields = fields.push(field("Saklandığı yer", where_text(c.source).to_owned()));
        if !m.author.is_empty() {
            fields = fields.push(field("Yazar", m.author.clone()));
        }
        fields = fields.push(field("Kimlik", c.id.to_owned()));
        col = col.push(fields);
        // Room for the scroll bar: nothing of the details goes under it.
        scrollable(container(col).padding(iced::Padding::ZERO.right(14)))
            .height(Fill)
            .into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OrientationName(pub Orientation);

impl std::fmt::Display for OrientationName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0 == Orientation::Landscape {
            "Yatay"
        } else {
            "Dikey"
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card's picture keeps the items' order (the stage's rule): a shape drawn after a picture
    /// is over it, though a renderer draws a canvas's pictures over its shapes.
    #[test]
    fn a_card_s_picture_keeps_what_is_drawn_after_a_picture_over_it() {
        use kentos_sheet::kinds::{ItemKind, PictureFit, PictureItem, default_kind};
        use kentos_sheet::model::{AssetKind, AssetMeta, Item};
        use kentos_sheet::template::{AssetWithBytes, base64_encode, sha256_hex};
        use kentos_sheet::units::RectUm;
        let mut t = kentos_sheet::template::system_template("sys:genel-a4-dikey")
            .expect("a system template")
            .clone();
        // A red picture, and a green square drawn after it over its middle.
        let mut png = Vec::new();
        {
            let mut e = png::Encoder::new(&mut png, 8, 8);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            let mut w = e.write_header().unwrap();
            w.write_image_data(&[220, 20, 20, 255].repeat(64)).unwrap();
        }
        let sha = sha256_hex(&png);
        t.assets.push(AssetWithBytes {
            meta: AssetMeta {
                sha256: sha.clone(),
                kind: AssetKind::Png,
                name: "kirmizi.png".into(),
                width: 8,
                height: 8,
                bytes: png.len() as u32,
                dpi: None,
            },
            data: base64_encode(&png),
        });
        t.sheet.items.push(Item::new(
            "resim",
            "Resim",
            RectUm::new(20_000, 20_000, 120_000, 120_000),
            ItemKind::Picture(PictureItem {
                asset: Some(sha),
                fit: PictureFit::Contain,
                clip: true,
            }),
        ));
        let mut square = default_kind("shape").expect("a shape");
        if let ItemKind::Shape(s) = &mut square {
            s.fill = Some("#10a040".into());
            s.stroke = None;
        }
        t.sheet.items.push(Item::new(
            "kare",
            "Kare",
            RectUm::new(60_000, 60_000, 40_000, 40_000),
            square,
        ));
        let d = Designer::new(crate::designer::Context::default());
        let mut g = Gallery::default();
        g.thumbs.insert("t".into(), d.thumb_of(&t, "t".into()));
        let maps = crate::painter::NoMaps;
        let painter = crate::painter::lend(&maps);
        let (w, h) = (200.0, 280.0);
        let image = kentos_ui::snapshot::Snapshot::software(Size::new(w, h))
            .expect("a renderer")
            .render(thumb(&g, "t", &painter, w, h), &Theme::Light);
        // The paper fitted as the card fits it: A4 upright in 188 × 268 pixels.
        let k = (188.0 / 210_000.0f64).min(268.0 / 297_000.0);
        let at = |x_um: f64, y_um: f64| {
            let x = ((f64::from(w) - 210_000.0 * k) / 2.0 + x_um * k) as usize;
            let y = ((f64::from(h) - 297_000.0 * k) / 2.0 + y_um * k) as usize;
            let i = (y * w as usize + x) * 4;
            [image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]]
        };
        let (square_px, picture_px) = (at(80_000.0, 80_000.0), at(30_000.0, 30_000.0));
        assert!(
            square_px[1] > 120 && square_px[0] < 80,
            "the square over the picture: {square_px:?}"
        );
        assert!(
            picture_px[0] > 180 && picture_px[1] < 80,
            "the picture where nothing is over it: {picture_px:?}"
        );
        // Why: the same list painted in one canvas (the card's picture of before) puts the
        // picture over the square.
        struct One<'a>(&'a Thumb);
        impl canvas::Program<Message> for One<'_> {
            type State = ();
            fn draw(
                &self,
                _: &(),
                renderer: &Renderer,
                _: &Theme,
                bounds: Rectangle,
                _: mouse::Cursor,
            ) -> Vec<canvas::Geometry> {
                let mut f = canvas::Frame::new(renderer, bounds.size());
                let list = self.0.list.as_ref().unwrap();
                let (pw, ph) = (f64::from(list.size.width), f64::from(list.size.height));
                let k = ((f64::from(bounds.width) - 12.0) / pw)
                    .min((f64::from(bounds.height) - 12.0) / ph);
                let origin = Point::new(
                    (bounds.width - (pw * k) as f32) / 2.0,
                    (bounds.height - (ph * k) as f32) / 2.0,
                );
                let pictures = |sha: &str| self.0.pictures.get(sha).cloned().flatten();
                paint::paint_all(
                    &mut f,
                    list,
                    &Xf::new(k, origin),
                    &pictures,
                    Maps::Skip,
                    Options::SCREEN,
                );
                vec![f.into_geometry()]
            }
        }
        let one: Element<'_, Message> = canvas(One(&g.thumbs["t"])).width(w).height(h).into();
        let image = kentos_ui::snapshot::Snapshot::software(Size::new(w, h))
            .expect("a renderer")
            .render(one, &Theme::Light);
        let x = ((f64::from(w) - 210_000.0 * k) / 2.0 + 80_000.0 * k) as usize;
        let y = ((f64::from(h) - 297_000.0 * k) / 2.0 + 80_000.0 * k) as usize;
        let i = (y * w as usize + x) * 4;
        assert!(
            image.rgba[i] > 180,
            "one canvas: the picture over the square"
        );
    }

    /// The details draw the selected card's template in the frame the card does, on caches of
    /// their own: a canvas cache drawn twice in a frame stopped the program on a GPU (iced's text
    /// renderer, [`Thumb::preview`]).
    #[test]
    fn the_details_picture_has_caches_of_its_own() {
        let t = kentos_sheet::template::system_template("sys:genel-a4-dikey")
            .expect("a system template");
        let d = Designer::new(crate::designer::Context::default());
        let thumb = d.thumb_of(t, "t".into());
        assert!(!thumb.caches.is_empty());
        assert_eq!(thumb.preview.len(), thumb.caches.len());
        let parts = (0..thumb.plan.layers.len())
            .map(ThumbPart::Layer)
            .chain((0..thumb.plan.maps.len()).map(ThumbPart::Between));
        for part in parts {
            let card = ThumbProgram::cache(&thumb, part, false).expect("the card's");
            let details = ThumbProgram::cache(&thumb, part, true).expect("the details'");
            assert!(!std::ptr::eq(card, details), "{part:?}");
        }
    }

    #[test]
    fn categories_are_written_with_a_turkish_capital() {
        assert_eq!(category_label("teknik"), "Teknik");
        assert_eq!(category_label("imar"), "İmar");
        assert_eq!(category_label(""), "");
    }

    #[test]
    fn a_paper_s_size_follows_its_orientation() {
        let c = PaperChoice {
            paper: Paper::A3,
            orientation: Orientation::Landscape,
        };
        assert_eq!(paper_mm(&c), Some((420.0, 297.0)));
        assert_eq!(paper_text(&c), "A3 yatay");
    }

    /// Its largest size in a large window; in a laptop's, inside it with a
    /// margin, the cards two to a row.
    #[test]
    fn the_gallery_fits_the_window() {
        let large = Fitted::of(Size::new(1440.0, 900.0));
        assert_eq!((large.width, large.body, large.columns), (1240.0, 580.0, 3));
        let laptop = Fitted::of(Size::new(1100.0, 720.0));
        assert!(typography::scaled(laptop.width) <= 1100.0 - 2.0 * Fitted::MARGIN + 1.0);
        assert!(laptop.body + typography::scaled(Fitted::CHROME) + 2.0 * Fitted::MARGIN <= 720.0);
        assert!(laptop.body > 400.0);
        assert_eq!(laptop.columns, 2);
        let low = Fitted::of(Size::new(1100.0, 400.0));
        assert_eq!(low.body, 260.0, "never lower than a row of cards");
    }
}
