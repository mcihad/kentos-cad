//! The bottom panel: the
//! command line is always there, one row; F2 (`view.bottomPanel`) opens a
//! panel over it with its tabs:
//!
//! - Komut geçmişi: every line of the log with its time and level
//!   (message_log.rs, docs/adr/0114);
//! - Noktalar (`point.editor` opens it on this tab): every point of the
//!   drawing in a table, sorted, searched and filtered (points/, docs/adr/0153);
//! - İstatistik and Grafik (`data.statistics`, `data.chart` open them): a
//!   layer's fields summed up and its charts, linked to the selection
//!   (statistics/, charts/, docs/adr/0227);
//! - Arama (`data.search` opens it on this tab): the data search and the
//!   place typed by its coordinates (search/, docs/adr/0178);
//! - Topoloji (`topology.check` opens it on this tab): the topology rules'
//!   findings, their fixes and exceptions (topology/, docs/adr/0202 §5);
//! - Koordinat listesi (`view.coords` opens it on this tab): the selection's
//!   points with Y, X, Z and layer; line work in Köşe tablosu (vertices/,
//!   docs/adr/0172), which edits it; any other object's vertices with each
//!   edge's length and bearing, and the outline's area or length; rows are
//!   built only as they scroll into view (a contour has thousands);
//! - Uyarılar: the warnings and errors; the tab's badge counts the ones not
//!   seen yet;
//! - Python: the desktop's own console, not the web's (python/, docs/adr/0132).
//!
//! As on the web, the tab row ends with Geçmişi temizle and Paneli kapat,
//! and the panel's top edge is dragged to size it (a double click puts the
//! first height back).
//!
//! Numbers are the project's formats; the geometry is the shared core's.

use iced::widget::{button, column, container, row};
use iced::{Element, Fill, Length};
use kentos_commands::Entity;
use kentos_interaction::{Format, bearing_grad, dist, measures, vertices};
use kentos_ui::label;
use kentos_ui::widget::command_line;
use kentos_ui::widget::sash::Sash;
use kentos_ui::widget::table::{Column as TableColumn, Row as TableRow, Table};
use kentos_ui::widget::tabs::{self, Tab, Tabs};
use kentos_ui::widget::{Tip, horizontal_divider, tip};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::icons::from_web;
use crate::log_plan::{self as plan, Listing as LogListing};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // The bottom panel (bottom.rs): F2, and the coordinate list.
    command_row!("view.bottomPanel", |app, _id| app.toggle_bottom())
        .checked(|app, _id| app.command_expanded),
    command_row!("view.coords", |app, _id| app
        .show_bottom(crate::bottom::BottomTab::Coords)),
    // Nokta editörü: the bottom panel's Noktalar tab (points/, docs/adr/0153).
    command_row!("point.editor", |app, _id| app
        .show_bottom(crate::bottom::BottomTab::Points)),
    command_row!(crate::catalog::PYTHON_CONSOLE, |app, _id| app
        .toggle_python())
    .checked(|app, _id| app.command_expanded && app.bottom_tab == BottomTab::Python),
];

/// The panel's tabs, in the web's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomTab {
    #[default]
    History,
    Coords,
    /// Nokta editörü (points/, docs/adr/0153).
    Points,
    /// Öznitelik tablosu (features/, docs/adr/0199 §4).
    Table,
    /// Alan istatistikleri (statistics/, docs/adr/0227 §3).
    Statistics,
    /// Grafik (charts/, docs/adr/0227 §4).
    Chart,
    /// Veride ara (search/, docs/adr/0178).
    Search,
    /// Adres arama (address/, docs/adr/0229 §13).
    Address,
    /// Topoloji kuralları' findings (topology/, docs/adr/0202 §5).
    Topology,
    /// Mimari denetim's findings (arch_audit.rs, docs/adr/0703).
    Audit,
    /// An extension's audit rule's findings (extensions/audits.rs, docs/adr/8057 §17).
    ExtAudit,
    CadInspection,
    /// Servis bilgisi's answers (services/info.rs, docs/adr/0208 §11).
    ServiceInfo,
    /// Çalışan işler: the background work, whoever started it (works/, docs/adr/8057 §102).
    Works,
    Messages,
    Python,
}

impl BottomTab {
    /// Every tab in the web's order; a module's program shows its own of them (module_surfaces.rs).
    pub const ALL: [BottomTab; 16] = [
        BottomTab::History,
        BottomTab::Coords,
        BottomTab::Points,
        BottomTab::Table,
        BottomTab::Statistics,
        BottomTab::Chart,
        BottomTab::Search,
        BottomTab::Address,
        BottomTab::Topology,
        BottomTab::Audit,
        BottomTab::ExtAudit,
        BottomTab::CadInspection,
        BottomTab::ServiceInfo,
        BottomTab::Works,
        BottomTab::Messages,
        BottomTab::Python,
    ];

    /// Its name on its tab.
    pub(crate) fn title(self) -> &'static str {
        match self {
            BottomTab::History => plan::TAB_HISTORY,
            BottomTab::Coords => plan::TAB_COORDS,
            BottomTab::Points => plan::TAB_POINTS,
            BottomTab::Table => plan::TAB_TABLE,
            BottomTab::Statistics => plan::TAB_STATISTICS,
            BottomTab::Chart => plan::TAB_CHART,
            BottomTab::Search => plan::TAB_SEARCH,
            BottomTab::Address => plan::TAB_ADDRESS,
            BottomTab::Topology => plan::TAB_TOPOLOGY,
            BottomTab::Audit => "Mimari denetim",
            BottomTab::ExtAudit => "Eklenti denetimi",
            BottomTab::CadInspection => crate::cad_inspection::TAB,
            BottomTab::ServiceInfo => plan::TAB_SERVICE_INFO,
            BottomTab::Works => "Çalışan işler",
            BottomTab::Messages => plan::TAB_MESSAGES,
            BottomTab::Python => "Python",
        }
    }

    /// Its icon on its tab.
    fn glyph(self) -> &'static str {
        match self {
            BottomTab::History => "history",
            BottomTab::Coords => "table",
            BottomTab::Points => "pointEditor",
            BottomTab::Table => "featureTable",
            BottomTab::Statistics => "fieldStatistics",
            BottomTab::Chart => "chart",
            BottomTab::Search => "dataSearch",
            BottomTab::Address => "addressSearch",
            BottomTab::Topology => "topologyCheck",
            BottomTab::Audit => "archAudit",
            BottomTab::ExtAudit => "standardsCheck",
            BottomTab::CadInspection => "audit",
            BottomTab::ServiceInfo => "serviceInfo",
            BottomTab::Works => crate::works::GLYPH,
            BottomTab::Messages => "warning",
            BottomTab::Python => "terminal",
        }
    }
}

/// The tab row's two buttons (Geçmişi temizle, Paneli kapat) and their margins.
const ACTIONS_WIDTH: f32 = 88.0;

/// What the coordinate list shows (built from the selection, kept small:
/// the rows are formatted as they scroll into view).
enum Listing {
    Empty,
    /// Every selected object is a point.
    Points(Vec<Point>),
    /// A circle's, an arc's or an ellipse's named points (its centre, its ends, its axes' ends) and its own measures:
    /// a curve has no vertices and no straight edges to list (UR-036).
    Named {
        points: Vec<Point>,
        footer: String,
    },
    /// The first object that is not a point or a text: its vertices, in
    /// rings (a polygon's outer ring, then each hole), each edge within its ring.
    Vertices {
        pts: Vec<kentos_interaction::Vec2>,
        rings: Vec<Ring>,
        footer: String,
    },
}

/// A run of the vertex list that forms one ring; `closed`: its last vertex
/// has an edge back to its first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ring {
    start: usize,
    end: usize,
    closed: bool,
}

/// The vertex after `i` along its ring, if the ring goes on.
fn next_in(rings: &[Ring], i: usize) -> Option<usize> {
    let ring = rings.iter().find(|r| (r.start..r.end).contains(&i))?;
    if i + 1 < ring.end {
        Some(i + 1)
    } else {
        ring.closed.then_some(ring.start)
    }
}

struct Point {
    editable_slot: Option<kentos_domain::Slot>,
    code: String,
    name: String,
    x: f64,
    y: f64,
    z: Option<f64>,
    layer: String,
}

impl App {
    /// The command line, and the panel over it while it is open.
    pub(crate) fn bottom(&self) -> Element<'_, Message> {
        if !self.command_expanded {
            return self.command_line();
        }
        // The program's own tabs (module_surfaces.rs, docs/adr/0802 §5): kentos-cad's are every one.
        let shown = self.bottom_tabs();
        let faces: Vec<Tab<'_>> = shown
            .iter()
            .map(|t| {
                let face = Tab::new(t.title())
                    .icon(from_web(Some(t.glyph())))
                    .closable(false);
                if *t == BottomTab::Messages {
                    face.badge(self.log.unseen())
                } else {
                    face
                }
            })
            .collect();
        let active = shown
            .iter()
            .position(|t| *t == self.bottom_tab)
            .unwrap_or(0);
        let tabs = Tabs::new(faces, active, move |i| Message::BottomTab(shown[i]));
        let log = self.bottom_log();
        // The top edge sizes the panel within the web's limits (at least 96 px,
        // at most 0.6 of the window, the tab row counted; layout.rs); the
        // drawing gives or takes the room.
        let (least, most) = self.bottom_log_range();
        let sash = Sash::horizontal(log, Message::BottomResized)
            .reverse()
            .range(least..=most.max(least))
            .on_double_click(Message::BottomReset);
        let bar = row![container(tabs).width(Fill), self.bottom_actions()].width(Fill);
        let panel = match self.bottom_tab {
            BottomTab::History => self.log_list(LogListing::History),
            BottomTab::Coords => self.coordinate_list(),
            BottomTab::Points => self.points_tab(),
            BottomTab::Table => self.features_tab(),
            BottomTab::Statistics => self.statistics_tab(),
            BottomTab::Chart => self.chart_tab(),
            BottomTab::Search => self.data_tab(),
            BottomTab::Address => self.address_tab(),
            BottomTab::Topology => self.topology_tab(),
            // Denetim (Mimari denetimi): the module's tab (docs/adr/9199 §4.9).
            BottomTab::Audit => self.module_bottom_tab_view(BottomTab::Audit),
            BottomTab::ExtAudit => self.ext_audit_tab(),
            BottomTab::CadInspection => self.cad_inspection_tab(),
            BottomTab::ServiceInfo => self.service_info_tab(),
            BottomTab::Messages => self.log_list(LogListing::Messages),
            BottomTab::Works => self.works_tab(),
            BottomTab::Python => self.python_tab(),
        };
        column![
            sash,
            bar,
            // On the panels' ground, as the web's `.bottom`.
            container(panel)
                .width(Fill)
                .height(Length::Fixed(log))
                .style(|theme: &iced::Theme| container::Style {
                    background: Some(kentos_ui::theme::Tokens::of(theme).surface.into()),
                    ..container::Style::default()
                }),
            self.command_line(),
        ]
        .into()
    }

    /// The open panel's tab by its title, as the web's tab strip names it
    /// (a trace's `panel`, docs/adr/0178); none while the panel is closed.
    pub(crate) fn bottom_tab_title(&self) -> Option<&'static str> {
        self.command_expanded.then_some(self.bottom_tab.title())
    }

    /// The panel's lists' height: the kept panel height as the window shows
    /// it, less the tab row (layout.rs).
    pub fn bottom_log(&self) -> f32 {
        self.bottom_log
            .unwrap_or_else(command_line::default_log_height)
    }

    /// The tab row's end, as on the web: Geçmişi temizle and Paneli kapat, on
    /// the tab strip's own ground and above its line.
    fn bottom_actions(&self) -> Element<'_, Message> {
        let action = |glyph: &str, message: Message, about: Tip| {
            tip(
                button(kentos_ui::icon::icon(crate::icons::from_web(Some(glyph))).size(15.0))
                    .on_press(message)
                    .padding(kentos_ui::theme::metrics::icon_small(15.0))
                    .style(kentos_ui::style::button::flat),
                about,
                iced::widget::tooltip::Position::Top,
            )
        };
        // Komut geçmişi as one Python script (docs/adr/0443 §2), when it has calls.
        let script =
            (self.bottom_tab == BottomTab::History && self.history_has_calls()).then(|| {
                action(
                    "terminal",
                    Message::Cad(crate::cad::Event::History(
                        crate::history::Event::CopyScript,
                    )),
                    Tip::new("Python betiği olarak kopyala").body(
                        "Komut geçmişinin çağrıları sırasıyla; formda gizlenen alanlar ‹gizli›",
                    ),
                )
            });
        let buttons = row![
            script,
            action("clear", Message::HistoryCleared, Tip::new(plan::CLEAR)),
            action(
                "chevronDown",
                Message::CommandHistoryToggled,
                Tip::new(plan::CLOSE).detail("F2"),
            ),
        ]
        .spacing(2)
        .padding([0, 4])
        .height(tabs::height() - 1.0)
        .align_y(iced::Center);
        // A fixed width: the strip's line under the buttons would take the row's
        // whole width otherwise, and the tabs half of it.
        container(column![buttons, horizontal_divider()])
            .width(ACTIONS_WIDTH)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(kentos_ui::theme::Tokens::of(theme).window.into()),
                ..container::Style::default()
            })
            .into()
    }

    /// Geçmişi temizle: the lines go; the badge counts what comes after.
    pub(crate) fn clear_history(&mut self) {
        self.log.clear();
        self.cad.history.clear();
        self.last_level = None;
    }

    /// Opens the panel on a tab (`view.coords`, a tab clicked); Uyarılar on
    /// screen has its lines seen. A tab this program does not have opens
    /// Komut geçmişi instead (module_surfaces.rs; F2 on a tab another program
    /// left in the shared layout).
    pub fn show_bottom(&mut self, tab: BottomTab) {
        let tab = if self.shows_bottom_tab(tab) {
            tab
        } else {
            BottomTab::History
        };
        if self.bottom_tab != tab && self.gis.points.editing() {
            let _ = self.finish_cell(None);
        }
        self.bottom_tab = tab;
        self.command_expanded = true;
        if tab == BottomTab::Messages {
            self.log.look();
        }
    }

    /// `view.bottomPanel` (F2): opens or closes the panel.
    pub fn toggle_bottom(&mut self) {
        if self.command_expanded {
            if self.gis.points.editing() {
                let _ = self.finish_cell(None);
            }
            self.command_expanded = false;
        } else {
            self.show_bottom(self.bottom_tab);
        }
    }

    /// The command line's Geçmiş (UR2-006): the panel on Komut geçmişi at its newest line, whatever tab it was left
    /// on (Noktalar, a table); closed when it shows Komut geçmişi already. F2 and the panel's own ⌄ keep the last tab.
    pub(crate) fn show_history(&mut self) {
        if self.command_expanded && self.bottom_tab == BottomTab::History {
            self.toggle_bottom();
        } else {
            self.show_bottom(BottomTab::History);
        }
    }

    /// Python konsolu (the desktop's own command): the panel on its Python
    /// tab, or closed when it shows that tab already.
    pub(crate) fn toggle_python(&mut self) {
        if self.command_expanded && self.bottom_tab == BottomTab::Python {
            self.command_expanded = false;
        } else {
            self.show_bottom(BottomTab::Python);
        }
    }

    fn listing(&self) -> Listing {
        let Some(doc) = &self.document else {
            return Listing::Empty;
        };
        let model = &doc.model;
        let mut entities: Vec<&Entity> = self
            .selection
            .ids()
            .iter()
            .filter_map(|s| model.get(*s))
            .collect();
        // Nothing selected in the drawing, rows of a data layer selected in its table (docs/adr/9326): their
        // coordinates as their source holds them, read only, named by their key.
        let source = entities.is_empty();
        if source {
            entities = self
                .selected_source_rows()
                .map(|(_, rows)| rows.iter().filter_map(|r| r.object.as_ref()).collect())
                .unwrap_or_default();
        }
        if entities.is_empty() {
            return Listing::Empty;
        }
        let key_field = |e: &Entity| {
            model
                .layers()
                .get(&e.base().layer_id)
                .and_then(|n| n.data.as_ref())
                .map_or("anahtar".to_owned(), |d| d.key.clone())
        };
        let layer_name = |id: &str| {
            model
                .layers()
                .get(id)
                .map_or_else(String::new, |l| l.name.clone())
        };
        if entities.iter().all(|e| matches!(e, Entity::Point(_))) {
            // Every point of a multi-point object, its name followed by its place in it (docs/adr/0174 §6).
            let map = self.map_cad_project();
            return Listing::Points(
                entities
                    .iter()
                    .filter_map(|e| match e {
                        Entity::Point(p) => Some(p),
                        _ => None,
                    })
                    .flat_map(|p| {
                        let name = if source {
                            format!(
                                "{} {} (kaynakta)",
                                key_field(&Entity::Point(p.clone())),
                                p.base.id
                            )
                        } else {
                            crate::points::edit::point_name(p, map)
                                .cloned()
                                .unwrap_or_else(|| format!("#{}", p.base.id))
                        };
                        let layer = layer_name(&p.base.layer_id);
                        let others = p.parts.iter().flatten().map(|q| (q.p, q.z));
                        std::iter::once((p.p, p.z)).chain(others).enumerate().map(
                            move |(k, (at, z))| Point {
                                editable_slot: (k == 0 && !source)
                                    .then_some(kentos_domain::Slot(p.base.id)),
                                code: p.base.attrs.get("Kod").cloned().unwrap_or_default(),
                                name: if k == 0 {
                                    name.clone()
                                } else {
                                    format!("{name} ({})", k + 1)
                                },
                                x: at.x,
                                y: at.y,
                                z,
                                layer: layer.clone(),
                            },
                        )
                    })
                    .collect(),
            );
        }
        let e = entities
            .iter()
            .find(|e| !matches!(e, Entity::Point(_) | Entity::Text(_)))
            .unwrap_or(&entities[0]);
        // A curve's named points, not vertices and chords taken for edges (UR-036).
        if let Some(points) = named_points(e, &layer_name(&e.base().layer_id)) {
            let format = Format::of(doc.settings());
            let title = format!("#{}", e.base().id);
            let measures_text = match e {
                Entity::Circle(c) => format!(
                    "Yarıçap {}   Çevre {}",
                    format.length(c.r),
                    measures(e).1.map_or_else(String::new, |l| format.length(l))
                ),
                Entity::Arc(a) => format!(
                    "Yarıçap {}   Yay uzunluğu {}",
                    format.length(a.r),
                    measures(e).1.map_or_else(String::new, |l| format.length(l))
                ),
                Entity::Ellipse(el) => {
                    let major = kentos_num::hypot(el.major.x, el.major.y);
                    format!(
                        "Yarı eksenler {} / {}   Uzunluk {}",
                        format.length(major),
                        format.length(major * el.ratio),
                        measures(e).1.map_or_else(String::new, |l| format.length(l))
                    )
                }
                _ => String::new(),
            };
            let mut footer = format!("{title}   {measures_text}");
            if entities.len() > 1 {
                footer.push_str("   (ilk nesne gösteriliyor)");
            }
            return Listing::Named { points, footer };
        }
        let pts = vertices(e);
        // The core lists a polygon's outer ring, then its holes; each is its own ring.
        let rings = match e {
            Entity::Polygon(p) => {
                let mut rings = vec![Ring {
                    start: 0,
                    end: p.pts.len(),
                    closed: true,
                }];
                for hole in p.holes.iter().flatten() {
                    let start = rings.last().map_or(0, |r| r.end);
                    rings.push(Ring {
                        start,
                        end: start + hole.pts.len(),
                        closed: true,
                    });
                }
                rings
            }
            _ => vec![Ring {
                start: 0,
                end: pts.len(),
                closed: false,
            }],
        };
        let base = e.base();
        let title = match &base.label {
            _ if source => format!("{} {} (kaynakta, çizime alınmadı)", key_field(e), base.id),
            Some(label) => match base.attrs.get("Ada") {
                Some(ada) if !ada.is_empty() => format!("{ada} ada {label}"),
                _ => label.clone(),
            },
            None => format!("#{}", base.id),
        };
        let format = Format::of(doc.settings());
        // The object's own area and length (arcs and holes counted), as the
        // properties panel shows them; never the vertex list's.
        let footer = match measures(e) {
            (Some(area), length) => format!(
                "{title}   Alan {}{}",
                format.area(area),
                length.map_or_else(String::new, |l| format!("   Çevre {}", format.length(l)))
            ),
            (None, Some(length)) => format!("{title}   Uzunluk {}", format.length(length)),
            (None, None) => title,
        };
        let footer = if entities.len() > 1 {
            format!("{footer}   (ilk nesne gösteriliyor)")
        } else {
            footer
        };
        Listing::Vertices { pts, rings, footer }
    }

    /// Koordinat listesi's points as it lists them: each one's name and whether it is edited in place (a test's).
    #[cfg(test)]
    pub(crate) fn coordinate_points_for_test(&self) -> Vec<(String, bool)> {
        match self.listing() {
            Listing::Points(points) => points
                .iter()
                .map(|p| (p.name.clone(), p.editable_slot.is_some()))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn coordinate_list(&self) -> Element<'_, Message> {
        // Line work in Köşe tablosu (vertices/, docs/adr/0172 §1).
        if let Some(target) = self.vertex_target() {
            return self.vertex_table(target);
        }
        let format = self
            .document
            .as_ref()
            .map_or_else(Format::default, |d| Format::of(d.settings()));
        let number = |heading: String| {
            TableColumn::new(heading)
                .width(Length::FillPortion(2))
                .align_right()
        };
        // East and north as the project's type names them (docs/adr/0165 §4).
        let (east, north) = (
            format!("{} (sağa)", format.east_label()),
            format!("{} (yukarı)", format.north_label()),
        );
        let (table, footer) = match self.listing() {
            Listing::Empty => {
                return container(label::muted(
                    "Koordinat listesi için çizimde bir nesne seçin.",
                ))
                .padding(12)
                .into();
            }
            Listing::Named { points, footer } => {
                let count = points.len();
                let table = Table::new([
                    TableColumn::new("Nokta").width(Length::FillPortion(2)),
                    number(east.clone()),
                    number(north.clone()),
                    TableColumn::new("Katman").width(Length::FillPortion(2)),
                ])
                .virtualized(count, move |i| {
                    let p = &points[i];
                    TableRow::new([
                        label::body(p.name.clone()).into(),
                        label::mono(format.coord(p.x)).into(),
                        label::mono(format.coord(p.y)).into(),
                        label::body(p.layer.clone()).into(),
                    ])
                });
                (table, footer)
            }
            Listing::Points(points) => {
                let count = points.len();
                let map = self.map_cad_project();
                let mut columns = vec![
                    TableColumn::new(if map { "Ad" } else { "Nokta" })
                        .width(Length::FillPortion(2)),
                    number(east),
                    number(north),
                    number("Z (kot)".to_owned()),
                    TableColumn::new("Katman").width(Length::FillPortion(2)),
                ];
                if map {
                    columns.insert(1, TableColumn::new("Kod").width(Length::FillPortion(2)));
                }
                let column_count = columns.len();
                let table = Table::new(columns).virtualized(count, move |i| {
                    use crate::points::edit::EditColumn;
                    let p = &points[i];
                    let mut cells = Vec::with_capacity(column_count);
                    if map {
                        cells.push(self.coordinate_point_cell(
                            p.editable_slot,
                            EditColumn::Name,
                            p.name.clone(),
                            0,
                            column_count,
                        ));
                        cells.push(self.coordinate_point_cell(
                            p.editable_slot,
                            EditColumn::Code,
                            p.code.clone(),
                            1,
                            column_count,
                        ));
                    } else {
                        cells.push(label::body(p.name.clone()).into());
                    }
                    cells.push(label::mono(format.coord(p.x)).into());
                    cells.push(label::mono(format.coord(p.y)).into());
                    let z =
                        p.z.map_or_else(|| "—".to_owned(), |z| format.length_bare(z));
                    cells.push(if map {
                        self.coordinate_point_cell(
                            p.editable_slot,
                            EditColumn::Z,
                            z,
                            4,
                            column_count,
                        )
                    } else {
                        label::mono(z).into()
                    });
                    cells.push(label::body(p.layer.clone()).into());
                    TableRow::new(cells)
                });
                let footer = if map {
                    format!(
                        "{count} nokta  ·  Düzenlemek için ad, kod veya kot hücresine tıklayın."
                    )
                } else {
                    format!("{count} nokta")
                };
                (table, footer)
            }
            Listing::Vertices { pts, rings, footer } => {
                let count = pts.len();
                let table = Table::new([
                    TableColumn::new("Köşe")
                        .width(Length::FillPortion(1))
                        .align_right(),
                    number(east),
                    number(north),
                    number(format!("Kenar ({})", format.length_unit_label())),
                    TableColumn::new(format!(
                        "{} ({})",
                        format.direction_name(),
                        format.angle_unit_label()
                    ))
                    .width(Length::FillPortion(2))
                    .align_right(),
                ])
                .virtualized(count, move |i| {
                    let p = pts[i];
                    let next = next_in(&rings, i).map(|n| pts[n]);
                    TableRow::new([
                        label::mono((i + 1).to_string()).into(),
                        label::mono(format.coord(p.x)).into(),
                        label::mono(format.coord(p.y)).into(),
                        label::mono(
                            next.map_or_else(String::new, |n| format.length_bare(dist(p, n))),
                        )
                        .into(),
                        label::mono(next.map_or_else(String::new, |n| {
                            format.direction_bare(bearing_grad(p, n))
                        }))
                        .into(),
                    ])
                });
                (table, footer)
            }
        };
        column![
            container(table).height(Fill),
            container(label::mono_caption(footer)).padding([4, 12]),
        ]
        .into()
    }
}

/// A circle's, an arc's or an ellipse's points by their names (UR-036): the centre; an arc's start and end; an
/// ellipse's major and minor axes' ends (and an elliptical arc's ends). None for any other kind.
fn named_points(e: &Entity, layer: &str) -> Option<Vec<Point>> {
    let point = |name: &str, x: f64, y: f64| Point {
        editable_slot: None,
        code: String::new(),
        name: name.to_owned(),
        x,
        y,
        z: None,
        layer: layer.to_owned(),
    };
    Some(match e {
        Entity::Circle(c) => vec![point("Merkez", c.c.x, c.c.y)],
        Entity::Arc(a) => vec![
            point("Merkez", a.c.x, a.c.y),
            point(
                "Başlangıç",
                a.c.x + a.r * kentos_num::cos(a.a0),
                a.c.y + a.r * kentos_num::sin(a.a0),
            ),
            point(
                "Bitiş",
                a.c.x + a.r * kentos_num::cos(a.a1),
                a.c.y + a.r * kentos_num::sin(a.a1),
            ),
        ],
        Entity::Ellipse(el) => {
            let minor = (-el.major.y * el.ratio, el.major.x * el.ratio);
            let at = |t: f64| {
                (
                    el.c.x + el.major.x * kentos_num::cos(t) + minor.0 * kentos_num::sin(t),
                    el.c.y + el.major.y * kentos_num::cos(t) + minor.1 * kentos_num::sin(t),
                )
            };
            let mut out = vec![
                point("Merkez", el.c.x, el.c.y),
                point("Büyük eksen ucu", el.c.x + el.major.x, el.c.y + el.major.y),
                point("Küçük eksen ucu", el.c.x + minor.0, el.c.y + minor.1),
            ];
            if el.t0 != el.t1 && (el.t1 - el.t0).rem_euclid(std::f64::consts::TAU) != 0.0 {
                let (s, f) = (at(el.t0), at(el.t1));
                out.push(point("Başlangıç", s.0, s.1));
                out.push(point("Bitiş", f.0, f.1));
            }
            out
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::BottomTab;
    use crate::app::{App, Message};
    use crate::files_testing::app_with_drawing;

    fn run(app: &mut App, id: &'static str) {
        let _ = app.update(Message::Run(id));
    }

    #[test]
    fn f2_opens_and_closes_the_panel_on_its_last_tab_and_view_coords_opens_the_list() {
        let mut app = app_with_drawing();
        assert!(!app.command_expanded);
        run(&mut app, "view.bottomPanel");
        assert!(app.command_expanded);
        assert_eq!(app.bottom_tab, BottomTab::History);
        run(&mut app, "view.bottomPanel");
        assert!(!app.command_expanded);
        run(&mut app, "view.coords");
        assert!(app.command_expanded);
        assert_eq!(app.bottom_tab, BottomTab::Coords);
        // Closed and opened again: the tab it was on.
        run(&mut app, "view.bottomPanel");
        run(&mut app, "view.bottomPanel");
        assert_eq!(app.bottom_tab, BottomTab::Coords);
    }

    /// The Otomasyon panel's Python konsolu (a CAD project's Yönet, a CBS
    /// project's Analiz; docs/adr/0622 §3) opens the panel on the Python tab,
    /// from any other tab, and closes it from there.
    #[test]
    fn python_konsolu_is_in_the_ribbon_and_opens_the_python_tab() {
        use crate::catalog::{Item, PYTHON_CONSOLE, catalog};
        // Yönet › Otomasyon ve eklentiler in both project types (usage review G30-48).
        for mode in [
            kentos_commands::Workspace::Cad,
            kentos_commands::Workspace::Gis,
        ] {
            let komut = catalog()
                .tabs_in(mode)
                .find(|t| t.id == "manage")
                .and_then(|t| {
                    t.panels
                        .iter()
                        .find(|p| p.label == "Otomasyon ve eklentiler")
                })
                .unwrap_or_else(|| panic!("{mode:?}: Yönet › Otomasyon ve eklentiler"));
            assert!(
                komut
                    .items
                    .iter()
                    .any(|i| matches!(i, Item::Command { id, size: crate::catalog::Size::Large } if *id == PYTHON_CONSOLE)),
                "{mode:?}"
            );
        }

        let mut app = app_with_drawing();
        run(&mut app, "view.coords");
        run(&mut app, PYTHON_CONSOLE);
        assert!(app.command_expanded);
        assert_eq!(app.bottom_tab, BottomTab::Python);
        assert_eq!(app.checked(PYTHON_CONSOLE), Some(true));
        run(&mut app, PYTHON_CONSOLE);
        assert!(!app.command_expanded);
        assert_eq!(app.checked(PYTHON_CONSOLE), Some(false));
    }

    #[test]
    fn the_list_shows_the_selections_points_or_the_first_objects_vertices() {
        let mut app = app_with_drawing();
        let doc = &app.document.as_ref().expect("open").model;
        // A store id, and a slot, is the object's id (spatial.rs).
        let slot_of = |kind: &str| {
            doc.entities()
                .find(|e| e.kind() == kind)
                .map(|e| kentos_domain::Slot(e.base().id))
                .expect(kind)
        };
        let (point, polygon) = (slot_of("point"), slot_of("polygon"));
        app.selection.set(vec![point]);
        match app.listing() {
            super::Listing::Points(points) => {
                assert_eq!(points.len(), 1);
                assert_eq!(points[0].name, "P1");
            }
            _ => panic!("the point's row"),
        }
        app.selection.set(vec![point, polygon]);
        match app.listing() {
            super::Listing::Vertices { pts, rings, footer } => {
                assert!(pts.len() >= 3);
                // The sample parcel has one hole: two closed rings, no edge between them.
                assert_eq!(rings.len(), 2);
                assert!(rings.iter().all(|r| r.closed));
                assert_eq!(super::next_in(&rings, rings[0].end - 1), Some(0));
                assert_eq!(
                    super::next_in(&rings, rings[1].end - 1),
                    Some(rings[1].start)
                );
                // The area is the parcel's own (the properties panel's), not the vertex list's.
                assert!(footer.contains("Alan 742.26 m²"), "{footer}");
                assert!(footer.contains("Çevre"), "{footer}");
                assert!(footer.ends_with("(ilk nesne gösteriliyor)"), "{footer}");
            }
            _ => panic!("the parcel's vertices"),
        }
        app.selection.clear();
        assert!(matches!(app.listing(), super::Listing::Empty));
    }

    /// UR-066: the status bar's message, cut to its room, opens Komut geçmişi where the whole line stays.
    #[test]
    fn the_status_message_opens_the_history_with_its_whole_line() {
        use kentos_ui::snapshot::Input;
        let mut app = app_with_drawing();
        let size = iced::Size::new(1440.0, 900.0);
        let _ = app.update(Message::WindowResized(size));
        let mut shot = crate::files_testing::offscreen(size);
        let mut update = |app: &mut App, message: Message| {
            let _ = app.update(message);
        };
        shot.settle(&mut app, App::view, &mut update);
        let line = "Alan 10848.51 m²   Çevre 494.422 m   Köşe 4   Kenar 4 — uzun bir ölçüm sonucu durum çubuğuna sığmaz";
        app.say(kentos_interaction::Level::Success, line.to_owned());
        assert!(!app.command_expanded);
        shot.settle(&mut app, App::view, &mut update);
        // The message's cell: after the cursor's coordinates, on the bar's line. A CBS project has no Kalınlık
        // (docs/adr/9185), so the bar has room for the mode's name and the message's cell ends sooner: near its start.
        let at = iced::Point::new(250.0, size.height - 14.0);
        shot.input(&mut app, App::view, &mut update, Input::Click(at));
        assert!(app.command_expanded, "the panel opens");
        assert_eq!(app.bottom_tab, BottomTab::History);
        assert_eq!(crate::files_testing::last_said(&app), line);
    }

    #[test]
    fn warnings_are_counted_until_their_tab_is_seen() {
        let mut app = app_with_drawing();
        app.warn("Bir uyarı.");
        app.error("Bir hata.");
        assert_eq!(app.log.unseen(), 2);
        let _ = app.update(Message::BottomTab(BottomTab::Messages));
        assert_eq!(app.log.unseen(), 0);
        // Said while the tab is on screen: seen at once.
        app.warn("Bir uyarı daha.");
        assert_eq!(app.log.unseen(), 0);
        // Closed and opened again with F2: the tab is seen again.
        let _ = app.update(Message::CommandHistoryToggled);
        app.warn("Kapalıyken bir uyarı.");
        assert_eq!(app.log.unseen(), 1);
        let _ = app.update(Message::CommandHistoryToggled);
        assert_eq!(app.log.unseen(), 0);
    }

    /// UR2-006: left on Noktalar, Koordinat listesi or Tablo and closed, the panel opens on Komut geçmişi from the
    /// command line's Geçmiş; a second Geçmiş closes it, and F2 still brings back the last tab.
    #[test]
    fn the_command_lines_gecmis_opens_komut_gecmisi_whatever_tab_was_left() {
        for left in [BottomTab::Points, BottomTab::Coords, BottomTab::Table] {
            let mut app = app_with_drawing();
            let _ = app.update(Message::BottomTab(left));
            let left = app.bottom_tab;
            let _ = app.update(Message::CommandHistoryToggled);
            assert!(!app.command_expanded);
            let _ = app.update(Message::CommandHistoryShown);
            assert!(app.command_expanded);
            assert_eq!(app.bottom_tab, BottomTab::History, "left on {left:?}");
            let _ = app.update(Message::CommandHistoryShown);
            assert!(!app.command_expanded, "a second Geçmiş closes it");
            // Open on another tab: Geçmiş turns to Komut geçmişi, it does not close the panel.
            let _ = app.update(Message::BottomTab(left));
            let _ = app.update(Message::CommandHistoryShown);
            assert!(app.command_expanded);
            assert_eq!(app.bottom_tab, BottomTab::History);
        }
        if std::env::var_os("KENTOS_SHOTS").is_some() {
            let mut app = app_with_drawing();
            let _ = app.update(Message::Run("tool.line"));
            let _ = app.update(Message::Run("tool.cancel"));
            let _ = app.update(Message::BottomTab(BottomTab::Points));
            let _ = app.update(Message::CommandHistoryToggled);
            let _ = app.update(Message::CommandHistoryShown);
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0))
                .expect("a renderer");
            let mut update = |app: &mut crate::app::App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, crate::app::App::view, &mut update);
            crate::files_testing::evidence(&mut snapshot, &app, "ur2-006", "gecmis");
        }
    }

    #[test]
    fn geçmişi_temizle_empties_the_history_and_new_warnings_count_from_zero() {
        let mut app = app_with_drawing();
        app.warn("Bir uyarı.");
        let _ = app.update(Message::BottomTab(BottomTab::Messages));
        let _ = app.update(Message::BottomTab(BottomTab::History));
        let _ = app.update(Message::HistoryCleared);
        assert_eq!(app.log.len(), 0);
        // Cleared from another tab: the next warning is counted.
        app.warn("Yeni bir uyarı.");
        assert_eq!(app.log.unseen(), 1);
    }

    #[test]
    fn the_panel_is_sized_by_its_edge_and_a_double_click_puts_it_back() {
        let mut app = app_with_drawing();
        let bar = kentos_ui::widget::tabs::height();
        let first = app.bottom_log();
        // The web's 190 px, its tab row counted.
        assert_eq!(first, 190.0 - bar);
        let _ = app.update(Message::BottomResized(320.0));
        assert_eq!(app.bottom_log(), 320.0);
        // Never shorter than 96 px, nor taller than 0.6 of the window.
        let _ = app.update(Message::BottomResized(20.0));
        assert_eq!(app.bottom_log(), 96.0 - bar);
        let _ = app.update(Message::BottomResized(2000.0));
        assert_eq!(app.bottom_log(), 540.0 - bar);
        let _ = app.update(Message::BottomReset);
        assert_eq!(app.bottom_log(), first);
    }

    /// UR-036: a circle lists its centre alone, an arc its centre and ends, by name; no chord is called an edge, and the
    /// footer says the radius and the circumference or the arc's length.
    #[test]
    fn a_curve_lists_its_named_points_not_edges() {
        use crate::tools_scenes::{E, N, Objects, open};
        let (mut app, _) = App::boot(None);
        let mut o = Objects::new();
        let circle = o.circle("cizim", [0.0, 0.0], 5.0);
        let arc = o.push(
            "cizim",
            serde_json::json!({"kind": "arc", "c": crate::tools_scenes::xy([20.0, 0.0]), "r": 5.0, "a0": 0.0, "a1": std::f64::consts::PI}),
        );
        open(&mut app, o);
        app.selection.set(vec![kentos_domain::Slot(circle)]);
        match app.listing() {
            super::Listing::Named { points, footer } => {
                assert_eq!(
                    points.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
                    ["Merkez"]
                );
                assert!((points[0].x - E).abs() < 1e-9 && (points[0].y - N).abs() < 1e-9);
                assert!(
                    footer.contains("Yarıçap 5.000 m") && footer.contains("Çevre 31.416 m"),
                    "{footer}"
                );
            }
            _ => panic!("the circle's named points"),
        }
        app.selection.set(vec![kentos_domain::Slot(arc)]);
        match app.listing() {
            super::Listing::Named { points, footer } => {
                assert_eq!(
                    points.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
                    ["Merkez", "Başlangıç", "Bitiş"]
                );
                assert!(footer.contains("Yay uzunluğu 15.708 m"), "{footer}");
            }
            _ => panic!("the arc's named points"),
        }
    }
}

/// Pictures of the bottom panel for the owner: its history, the parcel's
/// coordinate list and the warnings, dark and light, at 1440×900 and
/// 1100×650; `.run/shots/alt-panel-*`:
///
/// ```text
/// cargo test -p kentos-desktop bottom::screens -- --ignored --nocapture
/// ```
#[cfg(test)]
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for (tab, name) in [
                (BottomTab::History, "gecmis"),
                (BottomTab::Coords, "koordinat"),
                (BottomTab::Messages, "uyarilar"),
                // Dragged taller, with a command running: the history still names the commands.
                (BottomTab::History, "gecmis-yuksek"),
            ] {
                let mut app = crate::files_testing::app_with_drawing();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                let parcel = app
                    .document
                    .as_ref()
                    .and_then(|d| d.model.entities().find(|e| e.kind() == "polygon"))
                    .map(|e| kentos_domain::Slot(e.base().id))
                    .expect("the parcel");
                app.selection.set(vec![parcel]);
                app.warn("“yollar.shp” içinde alınmayanlar: Kısa halka: 1, üçten az köşesi var; alınmadı.");
                app.output("Çizgi: 12.500 m");
                let _ = app.update(Message::BottomTab(tab));
                if name == "gecmis-yuksek" {
                    let _ = app.update(Message::CommandRun("L".to_owned()));
                    let _ = app.update(Message::CommandRun("PAN".to_owned()));
                    let _ = app.update(Message::CommandRun("L".to_owned()));
                    let _ = app.update(Message::BottomResized(if height > 800.0 {
                        330.0
                    } else {
                        240.0
                    }));
                }
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("alt-panel-{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
