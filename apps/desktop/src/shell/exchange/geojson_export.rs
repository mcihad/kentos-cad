//! GeoJSON dışa aktar (docs/adr/0046): the objects of the selection, of the visible layers or of
//! the whole drawing as a FeatureCollection (the shared writer, off the UI
//! thread). Coordinates are written exactly and not transformed: a WGS 84
//! project (EPSG:4326) gives RFC 7946 GeoJSON; any other its own coordinates
//! with the 2008 `crs` member naming them, which the window says before
//! writing (RFC 7946 knows only WGS 84). A projected project's file is
//! RFC 7946 by default (gis-usage-report GIS-011, docs/adr/1077): the
//! coordinates are moved into WGS 84 longitude and latitude (docs/adr/0222
//! §7), the way said first; “Proje koordinatları (eski GeoJSON)” keeps them,
//! and the choice is kept for the next export in the session. One layer's
//! objects are summed up in one line instead of the layers' table. What GeoJSON cannot hold is said
//! before writing (the summary) and after (the writer's report, in the
//! command line). An export is not a save: the drawing stays unsaved if it
//! was. A data layer's rows are its source's: each scope takes them as
//! source_rows.rs gathers them (docs/adr/9338), counted while they are read
//! and a source that cannot be read named with why. RFC 7946's heights are
//! WGS 84 ellipsoidal heights: a file in WGS 84 writes the Zs as the heights'
//! rule says (docs/adr/9407 decision 33, zs.rs), a project's of another
//! vertical datum asked about (Z'ler: çevrilsin or bırakılsın) and nothing
//! written before the answer; the project's coordinates keep its heights.

use std::collections::BTreeSet;

use iced::widget::{Column, column, row};
use iced::{Center, Element, Fill, Length, Task};
use kentos_commands::{Entity, ExportReport, GeoJsonLayer, GeoJsonWriteInput, ZMove};
use kentos_formats::wgs84::Zs;
use kentos_interaction::Level;
use kentos_native_application::export_zs::Wgs84Format;
use kentos_ui::label;
use kentos_ui::widget::segmented::Segmented;
use kentos_ui::widget::table::{Column as TableColumn, Row as TableRow, Table};
use kentos_ui::widget::tree_view::{Check, check_box};
use kentos_ui::widget::{Dialog, overlay, swatch};

use super::dxf_export::{Counted, Scope};
use super::export_trace::{self as trace, Toggle};
use super::source_rows::SourceScopes;
use super::words::{self, Kind as Line};
use super::{Event as Exchange, Window, message, off_thread, zs};
use crate::app::{App, Message};
use crate::traces::Control;
use crate::view::hex_color;

/// The window's title.
pub(super) const TITLE: &str = "GeoJSON dışa aktar";
/// The coordinates' field.
const COORDINATES: &str = "Koordinatlar";

/// Written as lines, sampled by the application (GeoJSON has no curves).
const CURVES: [&str; 4] = ["circle", "arc", "ellipse", "spline"];
/// Not written: GeoJSON has no text, dimension or infinite line.
const UNWRITTEN: [&str; 4] = ["text", "dimension", "xline", "ray"];

thread_local! {
    /// The coordinates the last GeoJSON export of this session chose (GIS-011): none, RFC 7946's WGS 84.
    static LAST_WGS84: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// The file's coordinates, as the window offers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile(pub bool);

impl std::fmt::Display for Profile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0 {
            "GeoJSON (RFC 7946, WGS 84)"
        } else {
            "Proje koordinatları (eski GeoJSON)"
        })
    }
}

#[derive(Debug, Clone)]
pub struct State {
    scope: Scope,
    /// Layers the user left out.
    excluded: BTreeSet<String>,
    writing: bool,
    status: Option<(bool, String)>,
    /// What the writer said, the system it wrote in and the warning of the Zs dropped: logged once the file is
    /// written.
    written: Option<(ExportReport, u32, Option<String>)>,
    /// Moved into WGS 84 as RFC 7946 has it (docs/adr/0222 §7).
    wgs84: bool,
    /// Z'ler's answer to the heights' rule (docs/adr/9407 decision 33), offered once Dışa aktar asked it.
    pub(super) answer: Option<ZMove>,
    pub(super) asks_z: bool,
    /// The data layers' rows, by scope (docs/adr/9338).
    pub(super) sources: SourceScopes,
}

#[derive(Debug, Clone)]
pub enum Event {
    Scope(Scope),
    Toggle(String),
    ToggleAll,
    Wgs84(bool),
    /// Z'ler answered.
    Z(ZMove),
    Run,
    /// The heights' rule asked (zs::Asked): nothing written.
    Asked(bool, String),
    /// The file's bytes, the writer's report, the system written and the warning of the Zs dropped.
    Bytes(Vec<u8>, ExportReport, u32, Option<String>),
}

fn event(e: Event) -> Message {
    message(Exchange::GeoJsonExport(e))
}

impl State {
    /// Whether the file is RFC 7946's WGS 84 (else the project's coordinates).
    #[cfg(test)]
    pub fn wgs84_chosen(&self) -> bool {
        self.wgs84
    }

    pub fn new(app: &App) -> Self {
        let sources = app.source_scopes();
        Self {
            scope: if app.selection.is_empty() && sources.chosen.is_none() {
                Scope::Visible
            } else {
                Scope::Selection
            },
            excluded: BTreeSet::new(),
            writing: false,
            status: None,
            written: None,
            wgs84: LAST_WGS84.with(|c| c.get()).unwrap_or(true),
            answer: None,
            asks_z: false,
            sources,
        }
    }

    /// What the window says under its summary: an error (true) or how far it is.
    #[cfg(test)]
    pub(super) fn status(&self) -> Option<&(bool, String)> {
        self.status.as_ref()
    }
}

/// A path or area with an arc among its edges (a bulge), holes included,
/// in any part of a multi-part area (docs/adr/0143).
pub(super) fn bulged(e: &Entity) -> bool {
    let arcs = |b: &Option<Vec<f64>>| {
        b.as_ref()
            .is_some_and(|b| b.iter().any(|v| v.abs() > 1e-12))
    };
    let holes = |holes: &Option<Vec<kentos_commands::RingGeometry>>| {
        holes
            .as_ref()
            .is_some_and(|holes| holes.iter().any(|r| arcs(&r.bulges)))
    };
    match e {
        Entity::Polyline(p) | Entity::Polygon(p) => {
            arcs(&p.bulges)
                || holes(&p.holes)
                || p.parts
                    .iter()
                    .flatten()
                    .any(|q| arcs(&q.bulges) || holes(&q.holes))
        }
        _ => false,
    }
}

impl App {
    /// The objects that will be written: the scope's, less the layers left out.
    fn geojson_chosen<'a>(&'a self, s: &'a State) -> Vec<(String, Vec<&'a Entity>)> {
        let mut all = self.export_by_layer(&s.sources, s.scope);
        all.retain(|(id, _)| !s.excluded.contains(id));
        all
    }

    /// The data layers of the scope still read, by name, less the layers left out.
    fn geojson_reading(&self, s: &State) -> Vec<String> {
        s.sources
            .reading(s.scope)
            .into_iter()
            .filter(|id| !s.excluded.contains(*id))
            .map(|id| self.geojson_layer_name(id))
            .collect()
    }

    /// Seçili's, Görünen katmanlar' and Tümü's counts, as the window shows them.
    #[cfg(test)]
    pub(super) fn geojson_scope_counts(&self) -> [usize; 3] {
        match &self.exchange {
            Some(Window::GeoJsonExport(s)) => {
                Scope::ALL.map(|scope| self.export_objects(&s.sources, scope).len())
            }
            _ => [0; 3],
        }
    }

    fn geojson_layer_name(&self, id: &str) -> String {
        self.document
            .as_ref()
            .and_then(|d| d.model.layers().get(id))
            .map_or_else(|| id.to_owned(), |l| l.name.clone())
    }

    pub(super) fn geojson_export_event(&mut self, e: Event) -> Task<Message> {
        match e {
            Event::Run => return self.geojson_export_run(),
            Event::Bytes(bytes, report, srid, dropped) => {
                if let Some(Window::GeoJsonExport(s)) = &mut self.exchange {
                    s.written = Some((report, srid, dropped));
                    let name = self.export_name(".geojson");
                    return self.save_export(bytes, name, ("GeoJSON", "geojson"));
                }
                return Task::none();
            }
            Event::Asked(asks, words) => {
                if let Some(Window::GeoJsonExport(s)) = &mut self.exchange {
                    s.writing = false;
                    s.asks_z |= asks;
                    s.status = Some((true, words));
                }
                return Task::none();
            }
            Event::Z(z) => {
                if let Some(Window::GeoJsonExport(s)) = &mut self.exchange {
                    s.answer = Some(z);
                    s.status = None;
                }
                return Task::none();
            }
            _ => {}
        }
        let ids: Vec<String> = match &self.exchange {
            Some(Window::GeoJsonExport(s)) => self
                .export_by_layer(&s.sources, s.scope)
                .into_iter()
                .map(|(id, _)| id)
                .collect(),
            _ => return Task::none(),
        };
        let Some(Window::GeoJsonExport(s)) = &mut self.exchange else {
            return Task::none();
        };
        match e {
            Event::Scope(scope) => s.scope = scope,
            Event::Toggle(id) => {
                if !s.excluded.remove(&id) {
                    s.excluded.insert(id);
                }
            }
            Event::ToggleAll => {
                if ids.iter().any(|id| s.excluded.contains(id)) {
                    for id in &ids {
                        s.excluded.remove(id);
                    }
                } else {
                    s.excluded.extend(ids);
                }
            }
            Event::Wgs84(on) => {
                s.wgs84 = on;
                LAST_WGS84.with(|c| c.set(Some(on)));
            }
            Event::Run | Event::Bytes(..) | Event::Asked(..) | Event::Z(_) => {}
        }
        Task::none()
    }

    /// Whether Dışa aktar… is on: something GeoJSON writes is chosen, nothing is being written, no source is being
    /// read.
    fn geojson_can_run(&self, s: &State) -> bool {
        let writable = self
            .geojson_chosen(s)
            .iter()
            .flat_map(|(_, list)| list.iter())
            .any(|e| !UNWRITTEN.contains(&e.kind()));
        writable && !s.writing && self.geojson_reading(s).is_empty()
    }

    /// What a usage trace's `control` sends in the window (plan/bakim.md BK-102): the scope, the coordinates, a
    /// layer's box, Z'ler once asked, the buttons. A control that is off, or already so, sends nothing.
    pub(super) fn geojson_trace_control(
        &self,
        s: &State,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press("Vazgeç") => Some(message(Exchange::Close)),
            Control::Press(trace::RUN) => self.geojson_can_run(s).then(|| event(Event::Run)),
            Control::Pick(trace::OBJECTS, item) => {
                let scope = trace::scope_named(item)?;
                let offered = !self.export_objects(&s.sources, scope).is_empty()
                    || !s.sources.reading(scope).is_empty();
                (offered && scope != s.scope).then(|| event(Event::Scope(scope)))
            }
            Control::Pick(COORDINATES, item) if self.geojson_can_move() => {
                let on = [true, false]
                    .into_iter()
                    .find(|on| Profile(*on).to_string() == item)
                    .ok_or_else(|| format!("{COORDINATES}: “{item}” seçeneği yok"))?;
                (on != s.wgs84).then(|| event(Event::Wgs84(on)))
            }
            Control::Check(words, on) => {
                let ids: Vec<String> = self
                    .export_by_layer(&s.sources, s.scope)
                    .into_iter()
                    .map(|(id, _)| id)
                    .collect();
                self.layer_box(&ids, &s.excluded, words, on)?
                    .map(|t| match t {
                        Toggle::All => event(Event::ToggleAll),
                        Toggle::One(id) => event(Event::Toggle(id)),
                    })
            }
            Control::Pick(zs::ZS, zs::TURN) if s.asks_z && self.geojson_in_wgs84(s) => {
                Some(event(Event::Z(ZMove::Geoid)))
            }
            Control::Pick(zs::ZS, zs::DROP) if s.asks_z && self.geojson_in_wgs84(s) => {
                Some(event(Event::Z(ZMove::Drop)))
            }
            other => return Err(format!("{TITLE}: {other} denetimi yok")),
        })
    }

    /// Whether the file is in WGS 84 and its Zs go by the heights' rule (docs/adr/9407 decision 33): moved into it,
    /// or a WGS 84 project's.
    fn geojson_in_wgs84(&self, s: &State) -> bool {
        (s.wgs84 && self.geojson_can_move())
            || self
                .document
                .as_ref()
                .is_some_and(|d| d.settings().srid == 4326)
    }

    /// Whether the project's coordinates can be moved into WGS 84: it has a
    /// system the transforms read, and it is not WGS 84 already.
    fn geojson_can_move(&self) -> bool {
        self.document
            .as_ref()
            .is_some_and(|d| d.settings().srid != 4326)
            && self.wgs84_from().is_some()
    }

    fn geojson_export_run(&mut self) -> Task<Message> {
        let (Some(Window::GeoJsonExport(s)), Some(doc)) = (&self.exchange, &self.document) else {
            return Task::none();
        };
        if s.writing || !self.geojson_reading(s).is_empty() {
            return Task::none();
        }
        let chosen = self.geojson_chosen(s);
        let list: Vec<&Entity> = chosen.iter().flat_map(|(_, l)| l.iter().copied()).collect();
        if !list.iter().any(|e| !UNWRITTEN.contains(&e.kind())) {
            return Task::none();
        }
        // Moved into WGS 84 when asked (docs/adr/0222 §7): written as RFC 7946, SRID 4326.
        let wgs84 = s.wgs84 && self.geojson_can_move();
        if wgs84 && !matches!(self.wgs84_way(&list), Some(Ok(_))) {
            return Task::none();
        }
        let from = self.wgs84_from().filter(|_| wgs84);
        let entities: Vec<Entity> = list.iter().map(|e| (*e).clone()).collect();
        let layers = doc.model.layers();
        let srid = doc.settings().srid;
        let name = doc
            .name()
            .trim_end_matches(".kcad")
            .trim_end_matches(".KCAD")
            .to_owned();
        let input = GeoJsonWriteInput {
            entities,
            layers: chosen
                .iter()
                .filter_map(|(id, _)| {
                    layers.get(id).map(|l| GeoJsonLayer {
                        id: id.clone(),
                        name: l.name.clone(),
                        // A number's and a yes or no value's attribute as JSON's own (docs/adr/0199 §6).
                        fields: l.fields.clone(),
                    })
                })
                .collect(),
            srid,
            name: if name.is_empty() {
                "cizim".to_owned()
            } else {
                name
            },
            // An insert is written as its block's objects placed (docs/adr/0144 §5).
            blocks: doc.model.blocks().iter().map(|b| (**b).clone()).collect(),
        };
        // In WGS 84 the Zs go by the heights' rule (docs/adr/9407 decision 33); the project's coordinates keep its
        // heights.
        let rule = self.geojson_in_wgs84(s);
        let settings = doc.settings().clone();
        let answer = s.answer;
        if let Some(Window::GeoJsonExport(s)) = &mut self.exchange {
            s.writing = true;
            s.status = Some((false, "Yazılıyor…".to_owned()));
        }
        off_thread(
            move || -> Result<(Vec<u8>, ExportReport, Option<String>), zs::Asked> {
                let (zs, dropped) = if rule {
                    zs::export_rule(
                        Wgs84Format::Geojson,
                        &settings,
                        &input.entities,
                        &input.blocks,
                        answer,
                    )?
                } else {
                    (Zs::Kept, None)
                };
                let (bytes, report) = match &from {
                    Some((system, choices)) => {
                        kentos_formats::geojson::write_wgs84(&input, system, choices, &zs)
                    }
                    None => kentos_formats::geojson::write_as(&input, &zs),
                };
                Ok((bytes, report, dropped))
            },
            move |written| {
                Exchange::GeoJsonExport(match written {
                    Ok((bytes, report, dropped)) => {
                        Event::Bytes(bytes, report, if wgs84 { 4326 } else { srid }, dropped)
                    }
                    Err((asks, words)) => Event::Asked(asks, words),
                })
            },
        )
    }

    pub(super) fn geojson_export_written(
        &mut self,
        outcome: Option<Result<String, String>>,
    ) -> Task<Message> {
        let Some(Window::GeoJsonExport(s)) = &mut self.exchange else {
            return Task::none();
        };
        s.writing = false;
        match outcome {
            None => s.status = None,
            Some(Err(e)) => s.status = Some((true, format!("Yazılamadı: {e}"))),
            Some(Ok(name)) => {
                let (report, srid, dropped) = s.written.take().unwrap_or_default();
                let written: u32 = report.counts.values().sum();
                // SRID 0 with a system: the project's own definition (docs/adr/0168 §1).
                let defined = srid == 0
                    && self
                        .document
                        .as_ref()
                        .is_some_and(|d| d.settings().has_system());
                let system = match srid {
                    4326 if self
                        .document
                        .as_ref()
                        .is_some_and(|d| d.settings().srid != 4326) =>
                    {
                        ", RFC 7946, WGS 84'e çevrildi".to_owned()
                    }
                    4326 => ", RFC 7946".to_owned(),
                    0 if defined => ", projenin kendi sistemi, crs üyesi yok".to_owned(),
                    0 => ", koordinat sistemi yok".to_owned(),
                    _ => format!(", EPSG:{srid}"),
                };
                self.say(
                    Level::Success,
                    format!("“{name}” yazıldı: {written} nesne (GeoJSON{system})."),
                );
                for item in &report.notes {
                    self.output(words::report_text(item));
                }
                if let Some(dropped) = dropped {
                    self.warn(dropped);
                }
                if !report.skipped.is_empty() {
                    let skipped: Vec<String> =
                        report.skipped.iter().map(words::report_text).collect();
                    self.warn(format!(
                        "“{name}” içine yazılmayanlar: {}",
                        skipped.join(" ")
                    ));
                }
                // A source that could not be read (docs/adr/9338): its layer is not in the file, said by name.
                let failed: Vec<(String, String)> = match &self.exchange {
                    Some(Window::GeoJsonExport(s)) => s
                        .sources
                        .failed(s.scope)
                        .into_iter()
                        .filter(|(id, _)| !s.excluded.contains(*id))
                        .map(|(id, why)| (self.geojson_layer_name(id), why.to_owned()))
                        .collect(),
                    _ => Vec::new(),
                };
                for (layer, why) in failed {
                    self.warn(format!(
                        "“{layer}” katmanı “{name}” içine yazılmadı: kaynağı okunamadı ({why})."
                    ));
                }
                self.close_exchange();
            }
        }
        Task::none()
    }

    pub(super) fn geojson_export_view<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let counts: Vec<Counted> = Scope::ALL
            .iter()
            .map(|scope| Counted(*scope, self.export_objects(&s.sources, *scope).len()))
            .collect();
        let current = counts
            .iter()
            .copied()
            .find(|c| c.0 == s.scope)
            .unwrap_or(Counted(s.scope, 0));
        let scope = Segmented::new_with(
            counts.clone(),
            current,
            |c| event(Event::Scope(c.0)),
            // A scope whose sources are still read is offered: its rows come.
            |c| c.1 > 0 || !s.sources.reading(c.0).is_empty(),
        );
        let chosen = self.geojson_chosen(s);
        let mut body = Column::new().spacing(12).push(words::field(
            trace::OBJECTS,
            scope,
            Some(
                "Seçili: çizimde ya da veri katmanının tablosunda seçilenler. Görünen katmanlar: haritanın çizdiği, görünür katmanlar süzgeçleriyle. Tümü: bütün katmanların bütün nesneleri ve kaynak satırları. GeoJSON FeatureCollection (UTF-8); koordinatlar yuvarlanmadan, tam yazılır."
                    .to_owned(),
            ),
        ));
        if self.geojson_can_move() {
            let unit = self
                .document
                .as_ref()
                .map(|d| crate::crs::project_name(d.settings()))
                .unwrap_or_default();
            body = body.push(words::field(
                COORDINATES,
                Segmented::new([Profile(true), Profile(false)], Profile(s.wgs84), |p: Profile| {
                    event(Event::Wgs84(p.0))
                }),
                Some(if s.wgs84 {
                    "Web haritaları ve paylaşım için: boylam, enlem derece olarak (RFC 7946); crs üyesi yazılmaz.".to_owned()
                } else {
                    format!("Yerel teslim için: {unit} sisteminde metre olarak, eski (2008) crs üyesiyle; RFC 7946'yı bilen programlar yanlış yere koyar.")
                }),
            ));
        }
        // One layer's objects: one line, not a table of one row (GIS-011).
        let layered = self.export_by_layer(&s.sources, s.scope);
        if let ([(id, list)], Some(doc)) = (layered.as_slice(), &self.document) {
            let name = doc
                .model
                .layers()
                .get(id)
                .map_or("Katmansız".to_owned(), |l| l.name.clone());
            let system = if s.wgs84 && self.geojson_can_move() {
                "WGS 84".to_owned()
            } else {
                crate::crs::project_name(doc.settings())
            };
            let from = if s.sources.is_source(id) {
                " · kaynaktan"
            } else {
                ""
            };
            body = body.push(words::field(
                "Katman",
                words::text_line(
                    Line::Info,
                    format!("{} nesne · {name}{from} · {system}", list.len()),
                ),
                None,
            ));
        } else {
            body = body.push(self.geojson_export_layers(s));
        }
        body = body.push(self.geojson_export_summary(s, &chosen));
        // Z'ler (docs/adr/9407 decision 33): offered once Dışa aktar asked about the Zs of a file in WGS 84.
        if s.asks_z && self.geojson_in_wgs84(s) {
            body = body.push(words::field(
                zs::ZS,
                zs::z_select(s.answer, |z| event(Event::Z(z))),
                Some(zs::EXPORT_HINT.to_owned()),
            ));
        }
        if let Some((error, words)) = &s.status {
            body = body.push(words::text_line(
                if *error { Line::Error } else { Line::Info },
                words.clone(),
            ));
        }
        overlay::blocking(
            Dialog::new(TITLE)
                // As tall as its content; a long body (a drawing with many layers) scrolls, the buttons stay in view.
                .scroll(body)
                .action(words::secondary("Vazgeç", Some(message(Exchange::Close))))
                .action(words::primary(
                    trace::RUN,
                    self.geojson_can_run(s).then(|| event(Event::Run)),
                ))
                .width(820.0)
                .max_height(780.0)
                .on_close(Some(message(Exchange::Close))),
        )
    }

    fn geojson_export_layers<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let all = self.export_by_layer(&s.sources, s.scope);
        let Some(doc) = self.document.as_ref().filter(|_| !all.is_empty()) else {
            return words::empty("Bu kapsamda nesne yok.");
        };
        let layers = doc.model.layers();
        let out = all.iter().filter(|(id, _)| s.excluded.contains(id)).count();
        let every = match out {
            0 => Check::Checked,
            n if n == all.len() => Check::Unchecked,
            _ => Check::Mixed,
        };
        let head = row![
            check_box(every, Some(event(Event::ToggleAll))),
            label::caption(format!("Bütün katmanlar ({})", all.len())),
        ]
        .spacing(8)
        .align_y(Center);
        let rows = all.iter().map(|(id, list)| {
            let layer = layers.get(id);
            let (name_cell, written_as): (Element<'a, Message>, String) = match layer {
                Some(l) => (
                    row![
                        swatch(hex_color(&l.style.color)),
                        label::body(self.layer_path(id))
                    ]
                    .spacing(6)
                    .align_y(Center)
                    .into(),
                    match (s.sources.is_source(id), s.sources.filtered(id)) {
                        (true, Some((kept, of))) if s.scope == Scope::Visible => {
                            format!(
                                "kentos.layer: “{}” · kaynaktan, süzgeçten {kept}/{of}",
                                l.name
                            )
                        }
                        (true, _) => format!("kentos.layer: “{}” · kaynaktan", l.name),
                        _ => format!("kentos.layer: “{}”", l.name),
                    },
                ),
                None => (
                    label::body("Katmanı olmayan nesneler").into(),
                    "katmansız".to_owned(),
                ),
            };
            TableRow::new([
                check_box(
                    if s.excluded.contains(id) {
                        Check::Unchecked
                    } else {
                        Check::Checked
                    },
                    Some(event(Event::Toggle(id.clone()))),
                ),
                name_cell,
                label::body(list.len().to_string()).into(),
                label::caption(written_as).into(),
            ])
        });
        let table = words::fitted(
            Table::new([
                TableColumn::new("").width(22),
                TableColumn::new("Katman").width(Length::FillPortion(3)),
                TableColumn::new("Nesne").width(60).align_right(),
                TableColumn::new("GeoJSON'da").width(Length::FillPortion(2)),
            ])
            .extend(rows),
            all.len(),
        );
        column![head, table].spacing(6).width(Fill).into()
    }

    fn geojson_export_summary<'a>(
        &'a self,
        s: &State,
        chosen: &[(String, Vec<&'a Entity>)],
    ) -> Element<'a, Message> {
        let Some(doc) = &self.document else {
            return words::summary(Vec::new());
        };
        let list: Vec<&Entity> = chosen.iter().flat_map(|(_, l)| l.iter().copied()).collect();
        let mut kinds = Vec::new();
        for e in &list {
            words::count(&mut kinds, e.kind());
        }
        let written = list
            .iter()
            .filter(|e| !UNWRITTEN.contains(&e.kind()))
            .count();
        let curves = list
            .iter()
            .filter(|e| CURVES.contains(&e.kind()) || bulged(e))
            .count();
        let hatches = list.iter().filter(|e| e.kind() == "hatch").count();
        let areas = list
            .iter()
            .filter(|e| matches!(e.kind(), "polygon" | "hatch"))
            .count();
        let unwritten = list.len() - written;
        let data = list.iter().any(|e| {
            let b = e.base();
            b.label.as_deref().is_some_and(|l| !l.is_empty()) || !b.attrs.is_empty()
        });
        let styled = list
            .iter()
            .filter(|e| e.base().color.is_some() || e.base().symbol.is_some())
            .count();
        let srid = doc.settings().srid;
        let system = crate::crs::project_name(doc.settings());
        // The project's own definition (docs/adr/0168 §1): no EPSG code to name it by.
        let defined = doc.settings().has_system() && srid == crate::crs::LOCAL_SRID;
        let mut lines = vec![if written > 0 {
            words::text_line(
                Line::Ok,
                format!("{written} nesne yazılacak: {}.", words::kind_counts(&kinds)),
            )
        } else {
            words::text_line(
                Line::Warn,
                "Yazılacak nesne yok. Başka bir kapsam ya da en az bir katman seçin; yazı, ölçü ve sonsuz doğrular GeoJSON'a yazılmaz.",
            )
        }];
        // The sources (docs/adr/9338): read ones counted, one still read said, one that cannot be read named.
        let reading = self.geojson_reading(s);
        if !reading.is_empty() {
            lines.push(words::text_line(
                Line::Info,
                format!("Kaynaktan okunuyor: {}. Satırları okununca sayılır; Dışa aktar o zaman açılır.", reading.join(", ")),
            ));
        }
        for (id, why) in s.sources.failed(s.scope) {
            if !s.excluded.contains(id) {
                lines.push(words::text_line(
                    Line::Error,
                    format!("“{}” katmanının kaynağı okunamadı: {why}. Bu katman yazılmaz; ötekiler yazılır.", self.geojson_layer_name(id)),
                ));
            }
        }
        // Points, paths and areas together: GeoJSON keeps each with its own geometry in one collection.
        let families: BTreeSet<&str> = list
            .iter()
            .filter(|e| !UNWRITTEN.contains(&e.kind()))
            .map(|e| match e.kind() {
                "point" => "nokta",
                "polygon" | "hatch" => "alan",
                "insert" => "blok",
                _ => "çizgi",
            })
            .collect();
        if families.len() > 1 {
            let named: Vec<&str> = families.iter().copied().collect();
            lines.push(words::text_line(
                Line::Ok,
                format!("Karışık geometri ({}) tek dosyada yazılır: GeoJSON her nesneyi kendi geometri türüyle tutar. Tek türlü dosya isteyen bir biçim için katmanları ayrı yazın.", named.join(", ")),
            ));
        }
        let moving = s.wgs84 && self.geojson_can_move();
        lines.push(if moving {
            match self.wgs84_way(&list) {
                Some(Ok(t)) => words::text_line(
                    if t.unofficial { Line::Warn } else { Line::Ok },
                    format!(
                        "Koordinatlar {system} sisteminden WGS 84 boylam ve enlemine çevrilir (dönüşüm: {}); dosya RFC 7946 GeoJSON olur, crs üyesi yazılmaz. On basamakla (yaklaşık 0,01 mm) yazılır. {}",
                        kentos_interaction::second::accuracy_text(&t),
                        zs::export_heights(Wgs84Format::Geojson)
                    ),
                ),
                Some(Err(why)) => words::text_line(
                    Line::Warn,
                    format!(
                        "Koordinatlar WGS 84'e çevrilemez: ortaları {}. Çevirmeden yazmak için “WGS 84'e çevir”i kaldırın.",
                        kentos_formats::reproject::why(why)
                    ),
                ),
                None => words::text_line(Line::Info, "Dönüşüm, yazılacak nesneler seçilince gösterilir."),
            }
        } else if defined {
            words::text_line(
                Line::Warn,
                format!("Dosya bir koordinat sistemi adlandırmayacak. Projenin sistemi kendi tanımı ({system}) ve EPSG kodu yok: koordinatlar dönüştürülmeden projenin sisteminde yazılır, crs üyesi yazılmaz. Dosyayı okuyan programa sistemi siz söyleyin; RFC 7946'yı bilen programlar koordinatları WGS 84 boylam, enlem sayar ve yanlış yere koyar."),
            )
        } else if srid == 0 {
            // A local project (docs/adr/0165 §2): its coordinates are bound to no place.
            words::text_line(
                Line::Warn,
                "Dosya bir koordinat sistemi adlandırmayacak. Proje yerel (koordinat sistemi yok): koordinatlar olduğu gibi yazılır, crs üyesi yazılmaz. RFC 7946'yı bilen programlar onları WGS 84 boylam, enlem sayar ve yanlış yere koyar; gerçek konum için projeye bir koordinat sistemi atayın.",
            )
        } else if srid == 4326 {
            words::text_line(
                Line::Ok,
                format!(
                    "Proje WGS 84 (EPSG:4326) sisteminde: dosya RFC 7946 GeoJSON olur (boylam, enlem). {}",
                    zs::export_heights(Wgs84Format::Geojson)
                ),
            )
        } else {
            words::text_line(Line::Warn, format!("Dosya RFC 7946 GeoJSON olmayacak. Proje {system} (EPSG:{srid}) sisteminde; RFC 7946 yalnız WGS 84 boylam, enlem ister. Koordinatlar dönüştürülmeden projenin sisteminde yazılır ve eski (2008) crs üyesiyle adlandırılır: CBS yazılımları doğru okur, yalnız RFC 7946'yı bilen programlar (web haritaları) yanlış yere koyar. Web haritaları için “WGS 84'e çevir”i işaretleyin."))
        });
        if curves > 0 {
            lines.push(words::text_line(Line::Info, format!("{curves} eğri (daire, yay, elips, spline, yaylı çizgi) GeoJSON'da olmadığı için uygulamanın kendi örneklemesiyle (turda 72 adım) çizgiye çevrilir.")));
        }
        if hatches > 0 {
            lines.push(words::text_line(
                Line::Info,
                format!("{hatches} tarama alan (Polygon) olarak yazılır; deseni yazılmaz."),
            ));
        }
        let inserts = list.iter().filter(|e| e.kind() == "insert").count();
        if inserts > 0 {
            lines.push(words::text_line(
                Line::Info,
                format!("{inserts} blok yerleştirmesi, bloğunun nesneleriyle açılmış olarak (GeometryCollection) yazılır; GeoJSON'da blok yoktur, KentOS'a ayrı nesneler olarak geri okunur."),
            ));
        }
        if areas > 0 {
            lines.push(words::text_line(Line::Info, "Alan halkaları RFC 7946'nın sağ el kuralına göre yazılır (dış sınır saat yönünün tersine); köşeler değişmez."));
        }
        if unwritten > 0 {
            lines.push(words::text_line(
                Line::Warn,
                format!(
                    "{unwritten} yazı, ölçü ya da sonsuz doğru GeoJSON'da gösterilemez; yazılmaz."
                ),
            ));
        }
        if data {
            lines.push(words::text_line(Line::Info, "Öznitelikler özellik (properties) olarak yazılır: tanımlı sayı alanları JSON sayısı, evet/hayır alanları true/false, ötekiler metin; katman ve etiket KentOS'un “kentos” üyesinde: KentOS geri okur, öbür programlar yok sayar."));
        }
        if styled > 0 {
            lines.push(words::text_line(
                Line::Info,
                format!("{styled} nesnenin kendi rengi ya da sembolü GeoJSON'a yazılmaz."),
            ));
        }
        words::summary(lines)
    }
}

#[cfg(test)]
mod tests {
    use kentos_commands::Entity;

    /// An arc in a later part, or in its hole, makes the area curved (docs/adr/0143).
    #[test]
    fn an_arc_in_any_part_is_a_curve() {
        let area = |part: &str| -> Entity {
            serde_json::from_str(&format!(
                r#"{{"kind":"polygon","id":1,"layerId":"a","attrs":{{}},"pts":[{{"x":0,"y":0}},{{"x":9,"y":0}},{{"x":9,"y":9}}],"parts":[{part}]}}"#
            ))
            .expect("an area")
        };
        let plain = r#"{"pts":[{"x":20,"y":0},{"x":29,"y":0},{"x":29,"y":9}]}"#;
        let arced = r#"{"pts":[{"x":20,"y":0},{"x":29,"y":0},{"x":29,"y":9}],"bulges":[0,0.5,0]}"#;
        let hole = r#"{"pts":[{"x":20,"y":0},{"x":29,"y":0},{"x":29,"y":9}],"holes":[{"pts":[{"x":21,"y":1},{"x":22,"y":1},{"x":22,"y":2}],"bulges":[0,0,0.3]}]}"#;
        assert!(!super::bulged(&area(plain)));
        assert!(super::bulged(&area(arced)));
        assert!(super::bulged(&area(hole)));
    }
}
