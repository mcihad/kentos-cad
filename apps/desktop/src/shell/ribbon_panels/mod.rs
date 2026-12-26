//! The ribbon's own panels, which the web draws itself (`ui/ribbon/panels.ts`'s
//! builtin panels with the fields of `ui/ribbon/fields.ts`; docs/adr/0089):
//!
//! - **Katmanlar** (Giriş): the active layer, a drop-down of the tree's
//!   layers under their groups, with their colours, object counts and on, frozen and locked marks (each pressed in the
//!   list; a locked layer cannot be chosen); Katman paneli and the layer tools used most (`LAYER_BUTTONS`).
//! - **Şablonlar** (Giriş): the object template being drawn with, or
//!   “Şablonla çiz”, a drop-down of the last used templates and every
//!   category's, each with its tool's icon (a choice draws with it,
//!   docs/adr/0176 §4); Yeni şablon…, Nesneden şablon and Şablonlar.
//! - **Özellikler** (Giriş): Özellik kopyala, then the colour, line weight and line type of the selected objects
//!   (selected.rs), or the ones new objects take (“Katmana göre” at first; kept for the session). Saydamlık and Çizgi
//!   tipi ölçeği are in its corner (docs/adr/9509).
//! - **Seçim** (the contextual Seçim tab): how many objects are selected and
//!   of which kinds; Seçime yakınlaştır, Seçimi kaldır, Seçimi ters çevir.
//!
//! Each steps down with the window: the fields shorten, then the panel folds
//! into one button with its name whose menu holds the same choices. The
//! buttons keep their names at every step (DESIGN.md §7.3.1, the owner's rule
//! of 7 November 2026: no ribbon button is an icon alone); the kit's group
//! draws its icon-only level as the labelled one. The colour goes into the tools' draft
//! (`Draft::color`) and so is explicit in every drawing command's input
//! (CMD-07); the line type and weight are kept for the session, which no tool
//! reads yet, on the web either.

use iced::widget::{column, container, row, text};
use iced::{Center, Color, Element, Fill, Task};
use kentos_commands::{LayerNode, LayerNodeType, LineType};
use kentos_interaction::DraftColor;
use kentos_native_style::library::ItemKind;
use kentos_native_style::object_template::{listed, tool_label};
use kentos_ui::label;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::Menu;
use kentos_ui::widget::ribbon::{Button, Choice, Group, Level};

use crate::app::{App, Message};
use crate::catalog::{Item, Panel as RibbonPanel, catalog};
use crate::document::Document;

use menus::{
    LayerLine, TemplateLine, color_menu, kinds_column, layer_menu, line_type_menu, look_corner,
    template_menu, weight_menu,
};

/// The colours new objects can take. `ink` is CAD
/// colour 7: black, drawn white on a dark drawing.
pub(crate) const DRAW_COLORS: [(&str, &str); 8] = [
    ("Siyah", "ink"),
    ("Kırmızı", "#E5484D"),
    ("Sarı", "#F2C94C"),
    ("Yeşil", "#5FBF77"),
    ("Camgöbeği", "#4CC3D9"),
    ("Mavi", "#4F8EF7"),
    ("Eflatun", "#C86DD7"),
    ("Gri", "#8C9AAA"),
];

/// The colours a dimension's lines take (docs/adr/0205
/// §6): the drawing colours but ink, which is the object's own.
pub fn line_colors() -> impl Iterator<Item = (&'static str, &'static str)> {
    DRAW_COLORS.iter().copied().filter(|(_, v)| *v != "ink")
}

/// Line types with the web's names (`LINE_TYPE_LABEL`, model/layers.ts).
pub(crate) const LINE_TYPES: [(LineType, &str); 4] = [
    (LineType::Continuous, "Sürekli"),
    (LineType::Dashed, "Kesikli"),
    (LineType::Dashdot, "Noktalı kesik"),
    (LineType::Dotted, "Noktalı"),
];

/// The buttons under Katmanlar's field: the layer panel, and the clicked object's layer made active, off or frozen.
/// The rest are under the group's corner.
pub(crate) const LAYER_BUTTONS: [&str; 4] = [
    "view.layers",
    "tool.layerMakeActive",
    "tool.layerOff",
    "tool.layerFreeze",
];

/// What the fields' choices ask: of the selected objects (selected.rs), or of the ones to be drawn.
#[derive(Debug, Clone)]
pub enum Event {
    Color(Option<&'static str>),
    LineType(Option<LineType>),
    Weight(Option<f64>),
    Scale(f64),
    /// Katman ▾: the selected objects' layer, or the active one.
    Layer(String),
}

/// A line weight as the web writes it: “0.25 mm” (the display rule, docs/adr/0149).
pub(crate) fn weight_text(weight: f64) -> String {
    format!("{} mm", kentos_interaction::fixed(weight, 2))
}

/// The current colour's name, “Katmana göre” without one; an object
/// template's colour that is none of them by itself (`#7A5C3E`, docs/adr/0176 §3).
fn color_text(color: Option<&str>) -> String {
    let Some(value) = color else {
        return "Katmana göre".to_owned();
    };
    DRAW_COLORS
        .iter()
        .find(|(_, v)| *v == value)
        .map_or_else(|| value.to_uppercase(), |(name, _)| (*name).to_owned())
}

pub(crate) fn line_type_text(line_type: Option<LineType>) -> &'static str {
    line_type
        .and_then(|t| LINE_TYPES.iter().find(|(lt, _)| *lt == t))
        .map_or("Katmana göre", |(_, name)| name)
}

fn weight_value_text(pens: &[kentos_commands::Pen], weight: Option<f64>) -> String {
    weight.map_or_else(
        || "Katmana göre".to_owned(),
        |w| weights::weight_named(pens, w),
    )
}

impl App {
    /// A field's choice as the change of the selected objects; none for the drawing's scale, which is the project's.
    fn selection_edit(&self, event: &Event) -> Option<Message> {
        let ids = self.chosen_objects()?;
        let edit = match event {
            Event::Color(color) => crate::properties::Event::Color(ids, color.map(str::to_owned)),
            Event::LineType(line_type) => crate::properties::Event::LineType(ids, *line_type),
            Event::Weight(weight) => crate::properties::Event::Weight(ids, *weight),
            Event::Layer(id) => crate::properties::Event::Layer(ids, id.clone()),
            Event::Scale(_) => return None,
        };
        Some(Message::Cad(crate::cad::Event::Properties(edit)))
    }

    /// A field's choice: the session's current properties, or the project's
    /// plot scale (an edit of the drawing; never an undo step).
    pub(crate) fn ribbon_panel_event(&mut self, event: Event) -> Task<Message> {
        if let Some(edit) = self.selection_edit(&event) {
            return self.update(edit);
        }
        match event {
            Event::Layer(id) => {
                return self.update(Message::Cad(crate::cad::Event::Layer(
                    crate::layering::Event::Activate(id),
                )));
            }
            Event::Color(color) => self.draft.color = color.and_then(DraftColor::new),
            Event::LineType(line_type) => self.draft.line_type = line_type,
            // New objects drawn with lines take it (docs/adr/0139).
            Event::Weight(weight) => self.draft.line_weight = weight,
            // Its annotations at the old general height follow it in one step (docs/adr/0205 §3).
            Event::Scale(scale) => self.set_plot_scale(scale),
        }
        Task::none()
    }

    /// A panel of the web's ribbon that the web draws itself: its group, or
    /// none for one the desktop does not know.
    pub(crate) fn builtin_group(
        &self,
        name: &str,
        panel: &RibbonPanel,
    ) -> Option<Group<'static, Message>> {
        let group = match name {
            "layers" => self.layers_group(panel)?,
            "templates" => self.templates_group(panel)?,
            "properties" => self.properties_group(panel)?,
            "selection" => self.selection_group(panel),
            _ => return None,
        };
        let group = group.icon(panel.icon).keep(panel.keep);
        let Some((message, launcher)) = panel
            .launcher
            .as_ref()
            .and_then(|l| crate::view::launch(l).map(|message| (message, l)))
        else {
            return Some(group);
        };
        let group = group.launcher(message, launcher.title);
        // A launcher that opens a command shows that command's icon, as the ribbon's own (docs/adr/9337).
        Some(match launcher.target {
            crate::catalog::LauncherTarget::Command(id) => {
                match crate::catalog::catalog().get(id) {
                    Some(command) => group.launcher_icon(command.icon),
                    None => group,
                }
            }
            crate::catalog::LauncherTarget::Tab(_) => group,
        })
    }

    /// A small command button of these panels, as the ribbon's own.
    fn small(&self, id: &'static str) -> Option<Button<'static, Message>> {
        self.ribbon_button(&Item::Command {
            id,
            size: crate::catalog::Size::Small,
        })
    }

    /// Katmanlar: the active layer's field over two rows of two buttons.
    fn layers_group(&self, panel: &RibbonPanel) -> Option<Group<'static, Message>> {
        let doc = self.document.as_ref()?;
        let menu = self.layer_menu_items(doc);
        let layers = doc.model.layers();
        // The selected objects' layer, else the one new objects go to.
        let look = self.selected_look();
        let varies = look.as_ref().is_some_and(|l| l.layer.is_none());
        let shown = look.as_ref().and_then(|l| l.layer.as_deref());
        let active = (!varies)
            .then(|| layers.get(shown.unwrap_or(layers.active())))
            .flatten();
        let value = active.map_or_else(
            || {
                if varies {
                    selected::VARIES.to_owned()
                } else {
                    String::new()
                }
            },
            |n| n.name.clone(),
        );
        let swatch = active.map(|n| self.drawing_color(&n.style.color));
        let tip_body = "Seçim varsa seçili nesnelerin katmanı, yoksa yeni nesnelerin çizildiği katman. Listedeki işaretler katmanı kapatır, dondurur ve kilitler. Kilitli katman seçilemez; kilidini listeden açın.";
        let buttons: Vec<Button<'static, Message>> = LAYER_BUTTONS
            .into_iter()
            .filter_map(|id| self.small(id))
            .collect();
        let s = typography::scaled;
        let field_width = move |level: Level| if level >= 2 { s(150.0) } else { s(204.0) };
        let row_width = |pair: &[Button<'static, Message>], icons: bool| {
            pair.iter()
                .map(|b| b.clone().icon_only(icons).measure())
                .sum::<f32>()
                + ROW_GAP * pair.len().saturating_sub(1) as f32
        };
        let widths = [0, 1, 2].map(|level: Level| {
            let icons = level >= 2;
            buttons
                .chunks(2)
                .map(|pair| row_width(pair, icons))
                .fold(field_width(level), f32::max)
                + STACK_PAD * 2.0
        });
        let field_menu = menu.clone();
        let (field_value, field_swatch, field_tip) = (value.clone(), swatch, tip_body);
        let view_buttons = buttons.clone();
        let view = move |level: Level| -> Element<'static, Message> {
            let menu = field_menu.clone();
            let field = Choice::new(field_value.clone(), move || layer_menu(&menu))
                .swatch(field_swatch)
                .width(field_width(level))
                .tip(kentos_ui::widget::Tip::new("Katman").body(field_tip));
            let mut stack = column![field].spacing(3);
            for pair in view_buttons.chunks(2) {
                stack = stack.push(pair.iter().fold(row![].spacing(ROW_GAP), |row, b| {
                    row.push(b.clone().icon_only(level >= 2))
                }));
            }
            container(stack).padding([0.0, STACK_PAD]).into()
        };
        let folded_buttons = buttons;
        let folded = move || {
            let menu = menu.clone();
            let title = format!("Katman: {value}");
            folded_buttons.iter().fold(
                Menu::new().submenu(title, layer_menu(&menu)).separator(),
                |m, b| b.menu_entry(m),
            )
        };
        Some(Group::new(panel.label).stepped(widths, view, folded))
    }

    /// The layers as the field's menu lists them:
    /// every group a header with its path, every layer a choice with its
    /// colour and object count, a locked one not to be chosen.
    fn layer_menu_items(&self, doc: &Document) -> Vec<LayerLine> {
        let layers = doc.model.layers();
        let look = self.selected_look();
        let marked = look
            .as_ref()
            .map_or(Some(layers.active()), |l| l.layer.as_deref());
        let mut out = Vec::new();
        let mut stack: Vec<&LayerNode> = layers.nodes().iter().rev().collect();
        while let Some(node) = stack.pop() {
            match node.kind {
                LayerNodeType::Group => {
                    out.push(LayerLine::Header(crate::properties::layer_path(
                        layers, &node.id,
                    )));
                    stack.extend(node.children.iter().rev());
                }
                LayerNodeType::Layer => out.push(LayerLine::Layer {
                    id: node.id.clone(),
                    name: node.name.clone(),
                    color: self.drawing_color(&node.style.color),
                    count: doc.count_below(node),
                    active: marked == Some(node.id.as_str()),
                    locked: layers.is_locked(&node.id),
                    on: node.visible,
                    frozen: node.frozen == Some(true),
                    freezes: node.frozen == Some(true) || layers.active() != node.id,
                    own_lock: node.locked,
                }),
            }
        }
        out
    }

    /// Şablonlar: the template field over Yeni şablon… and Nesneden şablon,
    /// then Şablonlar.
    fn templates_group(&self, panel: &RibbonPanel) -> Option<Group<'static, Message>> {
        self.document.as_ref()?;
        let lines = self.template_menu_lines();
        let run = self
            .cad
            .template_work
            .template
            .as_ref()
            .map(|t| t.name.clone());
        let glyph = crate::icons::from_web(Some(if run.is_some() {
            "templateDraw"
        } else {
            "templates"
        }));
        let folded_title = run.as_ref().map_or_else(
            || "Şablonla çiz".to_owned(),
            |name| format!("Şablon: {name}"),
        );
        let value = run.unwrap_or_else(|| "Şablonla çiz".to_owned());
        let buttons: Vec<Button<'static, Message>> =
            ["template.new", "template.fromSelection", "template.panel"]
                .into_iter()
                .filter_map(|id| self.small(id))
                .collect();
        let s = typography::scaled;
        let field_width = move |level: Level| if level >= 2 { s(150.0) } else { s(196.0) };
        let row_width = |pair: &[Button<'static, Message>], icons: bool| {
            pair.iter()
                .map(|b| b.clone().icon_only(icons).measure())
                .sum::<f32>()
                + ROW_GAP * pair.len().saturating_sub(1) as f32
        };
        let widths = [0, 1, 2].map(|level: Level| {
            let icons = level >= 2;
            buttons
                .chunks(2)
                .map(|pair| row_width(pair, icons))
                .fold(field_width(level), f32::max)
                + STACK_PAD * 2.0
        });
        let field_lines = lines.clone();
        let view_buttons = buttons.clone();
        let view = move |level: Level| -> Element<'static, Message> {
            let lines = field_lines.clone();
            let field = Choice::new(value.clone(), move || template_menu(&lines))
                .icon(Some(glyph))
                .width(field_width(level))
                .tip(kentos_ui::widget::Tip::new("Nesne şablonu").body(
                    "Seçilen şablonla çizilir: katmanı etkin olur, aracı başlar; nesneler şablonun sembolünü, özniteliklerini ve etiketini alır.",
                ));
            let mut stack = column![field].spacing(3);
            for pair in view_buttons.chunks(2) {
                stack = stack.push(pair.iter().fold(row![].spacing(ROW_GAP), |row, b| {
                    row.push(b.clone().icon_only(level >= 2))
                }));
            }
            container(stack).padding([0.0, STACK_PAD]).into()
        };
        let folded_buttons = buttons;
        let folded = move || {
            folded_buttons.iter().fold(
                Menu::new()
                    .submenu(folded_title.clone(), template_menu(&lines))
                    .separator(),
                |m, b| b.menu_entry(m),
            )
        };
        Some(Group::new(panel.label).stepped(widths, view, folded))
    }

    /// The templates as the field's menu lists them:
    /// the last used ones, then every category's under
    /// its path, each with its tool's icon and name.
    fn template_menu_lines(&self) -> Vec<TemplateLine> {
        let lib = &self.cad.styles.library;
        let chosen = self
            .cad
            .template_work
            .template
            .as_ref()
            .map(|t| t.id.as_str());
        let line = |id: &str| -> Option<TemplateLine> {
            let (item, _) = lib.get(id)?;
            if item.kind() != ItemKind::Template {
                return None;
            }
            let tool = item
                .template()
                .and_then(|t| t.get("tool"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            Some(TemplateLine::Template {
                id: id.to_owned(),
                name: item.name().to_owned(),
                icon: catalog()
                    .get(&format!("tool.{tool}"))
                    .map_or_else(|| crate::icons::from_web(Some("templates")), |c| c.icon),
                tool: tool_label(tool).to_owned(),
                chosen: chosen == Some(id),
            })
        };
        let mut out = Vec::new();
        let favorites: Vec<TemplateLine> = self
            .cad
            .template_work
            .templates_panel
            .favorites()
            .iter()
            .filter_map(|key| self.personal_template_id(key).and_then(&line))
            .collect();
        if !favorites.is_empty() {
            out.push(TemplateLine::Header("Favoriler".to_owned()));
            out.extend(favorites);
        }
        let recent: Vec<TemplateLine> = self
            .cad
            .template_work
            .templates_panel
            .recent()
            .iter()
            .filter_map(|key| self.personal_template_id(key).and_then(&line))
            .collect();
        if !recent.is_empty() {
            out.push(TemplateLine::Header("Son kullanılanlar".to_owned()));
            out.extend(recent);
        }
        for group in listed(lib, "") {
            out.push(TemplateLine::Header(if group.path.is_empty() {
                "Kategorisiz".to_owned()
            } else {
                group.path.join(" / ")
            }));
            out.extend(group.items.iter().filter_map(|(id, _)| line(id)));
        }
        out
    }

    /// Özellikler's corner after its seldom used commands: Saydamlık ▸ and Çizgi tipi ölçeği ▸.
    pub(crate) fn look_corner(&self) -> Menu<Message> {
        look_corner(
            self.selected_look().map(|l| (l.transparency, l.scale)),
            self.chosen_objects().as_ref(),
        )
    }

    /// Özellikler: Özellik kopyala, then the colour, line weight and line type of the selection or for new objects (the
    /// drawing scale is the status bar's, docs/adr/0622 §2).
    fn properties_group(&self, panel: &RibbonPanel) -> Option<Group<'static, Message>> {
        let settings = self.document.as_ref()?.settings();
        let pens = settings.pens.clone();
        let patterns: Vec<String> = settings.line_types.iter().map(|t| t.name.clone()).collect();
        let brush = self.ribbon_button(&Item::Command {
            id: "tool.matchProperties",
            size: crate::catalog::Size::Large,
        });
        // The selected objects' own look, else what new objects take; none: the selected ones differ.
        let look = self.selected_look();
        let color: Option<Option<String>> = match &look {
            Some(l) => l.color.clone(),
            None => Some(self.draft.color.map(|c| c.as_str().to_owned())),
        };
        let color_swatch = color
            .as_ref()
            .and_then(Option::as_deref)
            .map(|value| self.drawing_color(value));
        let color_name = color
            .as_ref()
            .map_or_else(|| selected::VARIES.to_owned(), |c| color_text(c.as_deref()));
        let swatches: Vec<Color> = DRAW_COLORS
            .iter()
            .map(|(_, value)| self.drawing_color(value))
            .collect();
        let (line_type, pattern, weight) = match &look {
            Some(l) => (l.line_type, l.pattern.clone(), l.weight),
            None => (
                Some(self.draft.line_type),
                Some(None),
                Some(self.draft.line_weight),
            ),
        };
        let shown_pattern = pattern.clone().flatten();
        // A project line type with a pattern stands before the built-in it falls back to.
        let (line_type, type_name) = match (line_type, pattern) {
            (_, Some(Some(name))) => (None, name),
            (Some(t), Some(None)) => (Some(t), line_type_text(t).to_owned()),
            _ => (None, selected::VARIES.to_owned()),
        };
        let weight_name = weight.map_or_else(
            || selected::VARIES.to_owned(),
            |w| weight_value_text(&pens, w),
        );
        let s = typography::scaled;
        let fields_width = move |level: Level| match level {
            0 => s(188.0),
            1 => s(162.0),
            _ => s(136.0),
        };
        let brush_width = brush.as_ref().map_or(0.0, |b| b.measure() + BRUSH_GAP);
        let widths =
            [0, 1, 2].map(|level: Level| brush_width + fields_width(level) + STACK_PAD * 2.0);
        let (color_folded, type_folded, weight_folded) =
            (color_name.clone(), type_name.clone(), weight_name.clone());
        let objects = self.chosen_objects();
        let menus = {
            let swatches = swatches.clone();
            move || {
                (
                    color_menu(color.as_ref().map(Option::as_deref), &swatches),
                    line_type_menu(
                        line_type,
                        &patterns,
                        shown_pattern.as_deref(),
                        objects.as_ref(),
                    ),
                    weight_menu(&pens, weight, objects.as_ref()),
                )
            }
        };
        let view_menus = menus.clone();
        let view_brush = brush.clone();
        let view = move |level: Level| -> Element<'static, Message> {
            let width = fields_width(level);
            // Narrow, the fields' icons take their names' place.
            let glyph = |name: &str| (level >= 2).then(|| crate::icons::from_web(Some(name)));
            let m = view_menus.clone();
            let colors = Choice::new(color_name.clone(), move || m().0)
                .label("Renk")
                .label_icon(glyph("color"))
                .swatch(color_swatch)
                .width(width)
                .tip(
                    kentos_ui::widget::Tip::new("Renk")
                        .body("Seçim varsa seçili nesnelerin, yoksa yeni çizilecek nesnelerin rengi. “Katmana göre” katmanın rengini kullanır."),
                );
            let m = view_menus.clone();
            let types = Choice::new(type_name.clone(), move || m().1)
                .label("Tip")
                .label_icon(glyph("lineType"))
                .width(width)
                .tip(
                    kentos_ui::widget::Tip::new("Çizgi tipi")
                        .body("Seçim varsa seçili nesnelerin, yoksa yeni çizilecek nesnelerin çizgi tipi. “Katmana göre” katmanınkini kullanır."),
                );
            let m = view_menus.clone();
            let weights = Choice::new(weight_name.clone(), move || m().2)
                .label("Kalınlık")
                .label_icon(glyph("lineWeight"))
                .width(width)
                .tip(kentos_ui::widget::Tip::new("Çizgi kalınlığı").body(
                    "Seçim varsa seçili nesnelerin, yoksa yeni çizilecek nesnelerin çizgi kalınlığı. “Katmana göre” katmanınkini kullanır.",
                ));
            // The drawing scale is the status bar's (docs/adr/0622 §2): the panel keeps the new objects' look.
            let lists = column![colors, weights, types].spacing(3);
            let body = match &view_brush {
                Some(brush) => row![brush.clone(), lists].spacing(BRUSH_GAP),
                None => row![lists],
            };
            container(body).padding([0.0, STACK_PAD]).into()
        };
        let selecting = look.is_some();
        let folded = move || {
            let (colors, types, weights) = menus();
            let menu = match &brush {
                Some(brush) => brush.menu_entry(Menu::new()).separator(),
                None => Menu::new(),
            };
            menu.header(if selecting {
                "Seçili nesnelerin özellikleri"
            } else {
                "Yeni nesnelerin özellikleri"
            })
            .submenu(format!("Renk: {color_folded}"), colors)
            .submenu(format!("Çizgi kalınlığı: {weight_folded}"), weights)
            .submenu(format!("Çizgi tipi: {type_folded}"), types)
        };
        Some(Group::new(panel.label).stepped(widths, view, folded))
    }

    /// Seçim: the count and the kinds of the selection, then its commands.
    fn selection_group(&self, panel: &RibbonPanel) -> Group<'static, Message> {
        let count = self.selection.len();
        let kinds = self.selection_kinds();
        let buttons: Vec<Button<'static, Message>> = [
            "view.zoomSelection",
            "edit.deselect",
            "edit.invertSelection",
        ]
        .into_iter()
        .filter_map(|id| self.small(id))
        .collect();
        let s = typography::scaled;
        let (total_width, kinds_width) = (s(76.0), s(112.0));
        let column_width = |icons: bool| {
            buttons
                .iter()
                .map(|b| b.clone().icon_only(icons).measure())
                .fold(0.0, f32::max)
        };
        let widths = [0, 1, 2].map(|level: Level| {
            let kinds = if level >= 2 { 0.0 } else { kinds_width + 6.0 };
            total_width + kinds + 6.0 + column_width(level >= 2)
        });
        let view_buttons = buttons.clone();
        let view_kinds = kinds.clone();
        let view = move |level: Level| -> Element<'static, Message> {
            let accent = |theme: &iced::Theme| text::Style {
                color: Some(Tokens::of(theme).accent_hover),
            };
            let total = container(
                column![
                    text(count.to_string())
                        .font(typography::ui_strong())
                        .size(s(19.0))
                        .style(accent),
                    label::caption("nesne seçili").size(typography::caption() - 1.0),
                ]
                .spacing(2)
                .align_x(Center),
            )
            .width(total_width)
            .height(Fill)
            .center_y(Fill)
            .align_x(Center);
            let buttons = view_buttons.iter().fold(column![].spacing(1), |col, b| {
                col.push(b.clone().icon_only(level >= 2))
            });
            let mut body = row![total].spacing(6).height(Fill);
            if level < 2 {
                body = body.push(kinds_column(&view_kinds, kinds_width));
            }
            body.push(container(buttons).height(Fill).center_y(Fill))
                .into()
        };
        let folded_buttons = buttons;
        let folded = move || {
            folded_buttons.iter().fold(
                Menu::new().header(format!("{count} nesne seçili")),
                |m, b| b.menu_entry(m),
            )
        };
        Group::new(panel.label).stepped(widths, view, folded)
    }

    /// The selection's kinds, the most first: (how many, the kind's name in
    /// lower case).
    fn selection_kinds(&self) -> Vec<(usize, String)> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        let mut kinds: Vec<(&str, usize)> = Vec::new();
        for slot in self.selection.ids() {
            if let Some(e) = doc.model.get(*slot) {
                match kinds.iter_mut().find(|(k, _)| *k == e.kind()) {
                    Some((_, n)) => *n += 1,
                    None => kinds.push((e.kind(), 1)),
                }
            }
        }
        // Most first; the first seen first among equals.
        kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
        kinds
            .into_iter()
            .map(|(kind, n)| {
                (
                    n,
                    crate::layer_tree::lower_tr(crate::selecting::kind_title(kind)),
                )
            })
            .collect()
    }
}

/// The gap between buttons in a row.
const ROW_GAP: f32 = 2.0;
/// Between a large button and the lists beside it.
const BRUSH_GAP: f32 = 4.0;
/// A stack's side padding.
const STACK_PAD: f32 = 2.0;

mod menus;
pub(crate) mod selected;
#[cfg(test)]
mod tests;
pub(crate) mod weights;
