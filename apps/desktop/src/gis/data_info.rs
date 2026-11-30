//! Bilgi on data layers (docs/adr/9101 §6, plan/veri.md VY-03): a click of Bilgi on no object of the drawing asks the
//! shown data layers' tables, the top one first, for the row under the point. The first row found opens the card with
//! every column read from the source, through the layer's card template, and Bilgi rings it. The tables are asked off
//! the interface's thread: a database may take a moment to answer. A click asked again before the answer came makes
//! the earlier answer stale. Every row under the click is a candidate (docs/adr/9341): the layers top first, in a
//! table the nearest edge first, then the smallest area, equals by their key; the card goes on to them with Sonraki. The shown rasters under the point are asked with them (rasters/cell_info.rs,
//! docs/adr/9137): with no row their first cell is the card, beside a row or an object the card offers it.
//!
//! The row shown is Öznitelikler's record too (properties/panel.rs): while its layer is being edited a field written
//! there takes the row into the layer's edit session (read off the thread, as the table's cell takes it) and writes
//! the value with `cad.entities.set`; once taken, the row's object is the panel's.

use std::collections::HashMap;

use iced::Task;
use kentos_commands::{Entity, LayerNode, ProjectSettings};
use kentos_data::{Cancel, Request};
use kentos_geometry_core::store::Store;
use kentos_interaction::Vec2;
use kentos_native_application::sources::TableSystem;

use crate::app::{App, Message};

/// Rows a click reads from one table at most: a point among many close ones is still found.
const ROWS: u64 = 64;

/// A row found under a click: its layer, its key, the row as an object of no drawing with every column, and where the
/// click was.
#[derive(Clone, Debug)]
pub struct Found {
    pub layer: String,
    pub key: i64,
    pub object: Entity,
    pub at: Vec2,
}

/// Bilgi's asks of the data layers and the row shown.
#[derive(Debug, Default)]
pub struct State {
    /// Clicks waiting to be asked after the update: the point and the reach (world units).
    pub wanted: Vec<(Vec2, f64)>,
    /// The last ask: an answer to an earlier one is stale.
    pub asked: u64,
    /// The row whose card is shown.
    pub card: Option<Found>,
    /// Bilgi's clicks on an object and their reach: the rasters and the shown data layers' rows under them asked after
    /// the update (docs/adr/9137, 9167).
    pub beside: Vec<(Vec2, f64)>,
    /// The last click's reach (world units), as the tool gave it with its hits.
    pub reach: f64,
    /// The shown data layers' rows under the last click on an object, the top layer's first (docs/adr/9167): counted
    /// with the objects under it, the card goes on to them after the objects.
    pub rows: Vec<Found>,
    /// The shown rasters' cells under the last click, the top one first.
    pub cells: Vec<crate::rasters::cell_info::Cell>,
    /// The card shows the first cell, not the object or the row.
    pub showing_raster: bool,
    /// The objects under the last click on an object, the first the click's (docs/adr/9145).
    pub hits: Vec<kentos_domain::Slot>,
    /// Öznitelikler's values for rows not taken yet, waiting to be read off the thread after the update.
    pub writes: Vec<RowWrite>,
    /// The last row read for a write: an answer to an earlier one is stale.
    pub write_asked: u64,
}

/// A value Öznitelikler writes into a data layer's row: its layer, its key, the field's name and the value (none:
/// emptied).
#[derive(Debug, Clone, PartialEq)]
pub struct RowWrite {
    pub layer: String,
    pub key: i64,
    pub field: String,
    pub value: Option<String>,
}

/// What the tables said.
#[derive(Debug, Clone)]
pub enum Event {
    /// The answer to an ask: the rows found under the point (the first is the card's), the tables that could not be
    /// asked, the rasters' cells under the point and whether a shown raster was there at all.
    Answered(
        u64,
        Vec<Found>,
        Vec<String>,
        Vec<crate::rasters::cell_info::Cell>,
        bool,
    ),
    /// What lies beside a click on an object (docs/adr/9137, 9167): the rasters' cells under it, the shown data layers'
    /// rows under it and the tables that could not be asked.
    Beside(
        u64,
        Vec<crate::rasters::cell_info::Cell>,
        Vec<Found>,
        Vec<String>,
    ),
    /// A row read to be taken for Öznitelikler's value: the read's number, the value, the row or why not.
    Taken(u64, RowWrite, Result<Vec<(i64, Entity)>, String>),
}

fn message(event: Event) -> Message {
    Message::Gis(crate::gis::Event::DataInfo(event))
}

/// The rows of `node`'s table under `at` within `reach` (the project's units), as a click on the drawing's objects
/// orders them: the nearest edge first, then the smallest area holding the point; equals by their key. None for a
/// table without geometry.
pub fn rows_at(
    node: &LayerNode,
    settings: &ProjectSettings,
    at: Vec2,
    reach: f64,
) -> Result<Vec<(i64, Entity)>, String> {
    let Some(data) = node.data.as_ref() else {
        return Ok(Vec::new());
    };
    let Some(geometry) = data.geometry.as_ref() else {
        return Ok(Vec::new());
    };
    let source = kentos_data::registry()
        .source(&data.address)
        .map_err(|e| e.to_string())?;
    let schema = source.schema(&data.table).map_err(|e| e.to_string())?;
    let system = TableSystem::of(settings, geometry.srid)?;
    let around = [at.x - reach, at.y - reach, at.x + reach, at.y + reach];
    let bbox = match &system {
        Some(s) => s
            .to_table(around)
            .ok_or("tıklanan yer tablonun sistemine çevrilemedi")?,
        None => around,
    };
    let names: Vec<String> = schema.fields.iter().map(|f| f.name.clone()).collect();
    let request = Request {
        bbox: Some(bbox),
        exact: true,
        columns: Some(names.clone()),
        geometry: true,
        limit: Some(ROWS),
        chunk: ROWS as usize,
        ..Request::default()
    };
    let mut read: Vec<(i64, Entity)> = Vec::new();
    source
        .features(&data.table, &request, &Cancel::new(), &mut |part| {
            for f in part {
                let Some(g) = f.shape() else {
                    continue;
                };
                let g = match &system {
                    Some(s) => match s.moved(g) {
                        Some(m) => m,
                        None => continue,
                    },
                    None => g.clone(),
                };
                let attrs: serde_json::Map<String, serde_json::Value> = names
                    .iter()
                    .zip(&f.values)
                    .filter_map(|(c, v)| crate::data_view::attribute(v).map(|a| (c.clone(), a)))
                    .collect();
                if let Some(e) =
                    kentos_native_application::geopackage::object_of(&g, &node.id, 0, attrs)
                {
                    read.push((f.fid, e));
                }
            }
            true
        })
        .map_err(|e| e.to_string())?;
    // By key, so that equals keep one order whatever order the source answered in.
    read.sort_by_key(|(k, _)| *k);
    let mut objects: HashMap<u32, (i64, Entity)> = HashMap::new();
    for (i, (key, mut e)) in read.into_iter().enumerate() {
        let id = u32::try_from(i + 1).unwrap_or(u32::MAX);
        e.base_mut().id = id;
        objects.insert(id, (key, e));
    }
    if objects.is_empty() {
        return Ok(Vec::new());
    }
    let mut store = Store::new();
    store.put_many(objects.values().map(|(_, e)| {
        (
            f64::from(e.base().id),
            node.id.as_str(),
            false,
            kentos_processing::geometry::record(e).3,
        )
    }));
    let p = kentos_geometry_core::Vec2::new(at.x, at.y);
    // Edges by their distance to the click (to a micrometre), equals by their key; then the areas holding it, as the
    // store orders them. One order at every click, whatever way the store's tree is walked.
    let edges: HashMap<u32, f64> = store
        .hit_edge(p, reach)
        .into_iter()
        .map(|(id, d)| (id as u32, d))
        .collect();
    let mut hits: Vec<u32> = store
        .hits(p, reach)
        .into_iter()
        .map(|id| id as u32)
        .collect();
    let key = |id: &u32| objects.get(id).map_or(i64::MAX, |(k, _)| *k);
    hits.sort_by(|a, b| match (edges.get(a), edges.get(b)) {
        (Some(x), Some(y)) => ((x * 1e6).round() as i64)
            .cmp(&((y * 1e6).round() as i64))
            .then(key(a).cmp(&key(b))),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    Ok(hits
        .into_iter()
        .filter_map(|id| objects.remove(&id))
        .collect())
}

/// The row of `node`'s table a click under `at` means: the first of [`rows_at`].
pub fn row_at(
    node: &LayerNode,
    settings: &ProjectSettings,
    at: Vec2,
    reach: f64,
) -> Result<Option<(i64, Entity)>, String> {
    Ok(rows_at(node, settings, at, reach)?.into_iter().next())
}

/// The first row found under `at` among `nodes` (the shown data layers, the top one first): the tests' question.
#[cfg(test)]
pub fn ask(
    nodes: &[LayerNode],
    settings: &ProjectSettings,
    at: Vec2,
    reach: f64,
) -> (Option<Found>, Vec<String>) {
    let (rows, said) = ask_all(nodes, settings, at, reach);
    (rows.into_iter().next(), said)
}

/// The rows under `at` of `nodes` (the shown data layers, the top one first), each table's in a click's order: counted
/// with the objects under a click (docs/adr/9167), or the candidates of a click on no object (docs/adr/9341); a table
/// that could not be asked is said and the next one asked.
pub fn ask_all(
    nodes: &[LayerNode],
    settings: &ProjectSettings,
    at: Vec2,
    reach: f64,
) -> (Vec<Found>, Vec<String>) {
    let mut rows = Vec::new();
    let mut said = Vec::new();
    for node in nodes {
        match rows_at(node, settings, at, reach) {
            Ok(found) => rows.extend(found.into_iter().map(|(key, object)| Found {
                layer: node.id.clone(),
                key,
                object,
                at,
            })),
            Err(why) => said.push(format!("“{}” sorulamadı: {why}", node.name)),
        }
    }
    (rows, said)
}

impl App {
    /// The shown data layers with a geometry, the top one first: what Bilgi asks of a click.
    fn info_data_layers(&self) -> Vec<LayerNode> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        let mut nodes: Vec<LayerNode> =
            kentos_plot::layers::shown_layers(doc.model.layers().nodes())
                .into_iter()
                .filter(|n| n.data.as_ref().is_some_and(|d| d.geometry.is_some()))
                .cloned()
                .collect();
        nodes.reverse();
        nodes
    }

    /// Beside Bilgi's click on an object: the rasters under it and the shown data layers' rows under it, read off the
    /// thread (docs/adr/9137, 9167).
    fn info_beside(&mut self, at: Vec2, reach: f64) -> Task<Message> {
        let (rasters, _) = self.rasters_under(at);
        self.gis.data_info.cells.clear();
        self.gis.data_info.showing_raster = false;
        self.gis.data_info.rows.clear();
        let nodes = self.info_data_layers();
        if rasters.is_empty() && nodes.is_empty() {
            return Task::none();
        }
        let Some(doc) = &self.document else {
            return Task::none();
        };
        self.gis.data_info.asked += 1;
        let asked = self.gis.data_info.asked;
        let settings = doc.model.settings().clone();
        crate::db_connections::off_thread(
            move || {
                let (rows, said) = ask_all(&nodes, &settings, at, reach);
                (crate::rasters::cell_info::read(rasters, at), rows, said)
            },
            move |(cells, rows, said)| message(Event::Beside(asked, cells, rows, said)),
        )
    }

    /// Öznitelikler's value for the row `key` of `layer` Bilgi shows: written into the row's object when the layer's
    /// session holds it, else the row is read to be taken first; refused with how to start while the layer is not
    /// being edited.
    pub(crate) fn data_row_write(&mut self, layer: String, key: i64, field: String, text: &str) {
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        if !doc.model.editing(&layer) {
            let name = self.data_layer_name(&layer);
            self.warn(format!(
                "“{name}” katmanı düzenlenmiyor: değeri yazmak için Katmanlar'da ya da şeritte Düzenlemeyi başlat'ı seçin."
            ));
            return;
        }
        let value = (!text.trim().is_empty()).then(|| text.to_owned());
        let write = RowWrite {
            layer,
            key,
            field,
            value,
        };
        match doc.model.taken_uid(&write.layer, write.key) {
            Some(uid) => self.write_taken_row(uid, &write),
            None => self.gis.data_info.writes.push(write),
        }
    }

    /// The value written into a taken row's object, as the table writes a cell (blank takes it away).
    fn write_taken_row(&mut self, uid: kentos_domain::Uuid, write: &RowWrite) {
        let input = kentos_commands::EntitiesSetProperties {
            line_pattern: None,
            line_type: None,
            line_type_scale: None,
            transparency: None,
            wipeout: None,
            uids: vec![uid.to_string()],
            layer_id: None,
            color: None,
            line_weight: None,
            symbol: None,
            attrs: Some(
                [(write.field.clone(), write.value.clone())]
                    .into_iter()
                    .collect(),
            ),
            label: None,
            unlink: false,
            name_text: false,
            operation: kentos_commands::PropertiesOperation::Attributes,
            expected_revision: None,
            attachments: None,
        };
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        if let Err(why) = crate::features::write_attribute(&mut doc.model, input) {
            self.warn(why);
        }
    }

    /// Bilgi's last click on no object of the drawing: the shown data layers asked off the thread, the top one first.
    pub(crate) fn data_info_tasks(&mut self) -> Task<Message> {
        // Öznitelikler's value for a row not taken yet: the row read off the thread, then taken and written.
        if let Some(write) = self.gis.data_info.writes.drain(..).next_back() {
            let Some(doc) = self.document.as_ref() else {
                return Task::none();
            };
            let Some(node) = doc.model.layers().get(&write.layer).cloned() else {
                return Task::none();
            };
            let settings = doc.model.settings().clone();
            self.gis.data_info.write_asked += 1;
            let asked = self.gis.data_info.write_asked;
            let key = write.key;
            return crate::db_connections::off_thread(
                move || {
                    kentos_native_application::data_write::rows_to_take(
                        &node,
                        &settings,
                        &[key],
                        &|| false,
                    )
                },
                move |rows| message(Event::Taken(asked, write, rows)),
            );
        }
        // A click on an object: the rasters and the data layers' rows under it, for the card to offer and count
        // (docs/adr/9137, 9167).
        let beside = self.gis.data_info.beside.drain(..).next_back();
        if let Some((at, reach)) = beside {
            return self.info_beside(at, reach);
        }
        let Some((at, reach)) = self.gis.data_info.wanted.drain(..).next_back() else {
            return Task::none();
        };
        let (rasters, any_raster) = self.rasters_under(at);
        let nodes = self.info_data_layers();
        if nodes.is_empty() && !any_raster {
            return Task::none();
        }
        let Some(doc) = &self.document else {
            return Task::none();
        };
        self.gis.data_info.asked += 1;
        let asked = self.gis.data_info.asked;
        let settings = doc.model.settings().clone();
        let task = crate::db_connections::off_thread(
            move || {
                let (found, said) = ask_all(&nodes, &settings, at, reach);
                (found, said, crate::rasters::cell_info::read(rasters, at))
            },
            move |(found, said, cells)| {
                message(Event::Answered(asked, found, said, cells, any_raster))
            },
        );
        self.tool_reply(task)
    }

    pub(crate) fn data_info_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Answered(asked, found, said, cells, any_raster) => {
                if asked != self.gis.data_info.asked {
                    return Task::none();
                }
                for why in said {
                    self.warn(why);
                }
                let first = found.first().cloned();
                let object = first.as_ref().map(|f| f.object.clone());
                // No row: the first raster's cell is the card; a click outside every shown raster is said.
                self.gis.data_info.showing_raster = first.is_none() && !cells.is_empty();
                if first.is_none() && cells.is_empty() && any_raster {
                    self.say(
                        kentos_interaction::Level::Info,
                        "Tıklanan nokta gösterilen rasterlerin kapsamı dışında.",
                    );
                }
                self.gis.data_info.cells = cells;
                // Every row under the click: Sonraki goes on to the next, round to the first (docs/adr/9341).
                self.gis.data_info.hits.clear();
                self.gis.data_info.rows = found;
                self.gis.data_info.card = first;
                self.with_tool(|s, cx| s.data_found(object.as_ref(), cx));
            }
            Event::Beside(asked, cells, rows, said) => {
                if asked == self.gis.data_info.asked {
                    for why in said {
                        self.warn(why);
                    }
                    self.gis.data_info.cells = cells;
                    self.gis.data_info.rows = rows;
                }
            }
            Event::Taken(asked, write, rows) => {
                if asked != self.gis.data_info.write_asked {
                    return Task::none();
                }
                let rows = match rows {
                    Ok(rows) if !rows.is_empty() => rows,
                    Ok(_) => {
                        self.warn(format!("{} anahtarlı satır tabloda yok.", write.key));
                        return Task::none();
                    }
                    Err(why) => {
                        self.warn(why);
                        return Task::none();
                    }
                };
                let Some(doc) = self.document.as_mut() else {
                    return Task::none();
                };
                // Taken meanwhile (another write): written into it.
                let uid = match doc.model.taken_uid(&write.layer, write.key) {
                    Some(uid) => Some(uid),
                    None => match doc.model.take_data_rows(&write.layer, rows) {
                        Ok(uids) => uids.into_iter().flatten().next(),
                        Err(refusal) => {
                            self.warn(refusal.0);
                            return Task::none();
                        }
                    },
                };
                if let Some(uid) = uid {
                    self.write_taken_row(uid, &write);
                }
            }
        }
        Task::none()
    }

    /// The shown row's card: its layer's card template filled with every column; without a template, the layer's name
    /// and the row's name (docs/adr/9160), and the columns in the table's order. Under the title, where the row is: the table and its key. None when the
    /// layer is gone.
    pub(crate) fn data_card(
        &self,
    ) -> Option<(
        crate::object_info::ObjectCard,
        Vec<crate::object_info::ObjectAction>,
        Vec2,
    )> {
        let found = self.gis.data_info.card.as_ref()?;
        let doc = self.document.as_ref()?;
        let node = doc.model.layers().get(&found.layer)?;
        let data = node.data.as_ref()?;
        let template = node.card.as_ref();
        let mut card = self.object_card(&found.object, template);
        if template.and_then(|c| c.title.as_ref()).is_none() {
            // The layer's name and the row's name (docs/adr/9160): its display field's value.
            card.title = match self.display_value(&found.object, &self.withheld_fields(&node.id)) {
                Some((_, name)) => format!("{} · {name}", node.name),
                None => node.name.clone(),
            };
        }
        if template.is_none_or(|c| c.fields.is_empty()) {
            // A field never written says NULL, a code its label; the role's unread fields are left out and named
            // (docs/adr/9150, 9188).
            let attrs = &found.object.base().attrs;
            let withheld = self.withheld_fields(&node.id);
            card.rows = node
                .fields
                .iter()
                .filter(|f| !withheld.contains(&f.name))
                .map(|f| {
                    let v = match attrs.get(&f.name) {
                        Some(raw) => {
                            crate::features::pending_rows::shown_value(Some(f), raw.clone())
                        }
                        None => crate::features::texts::NULL.to_owned(),
                    };
                    (f.name.clone(), v)
                })
                .collect();
            if !withheld.is_empty() {
                card.rows
                    .push(("Rolünüz okumuyor".to_owned(), withheld.join(", ")));
            }
        }
        // The layer too: a card template's title may not name it (docs/adr/9145).
        card.source = Some((
            format!(
                "{} katmanı · {} · {} {}",
                node.name,
                data.place_words(),
                data.key,
                found.key
            ),
            false,
        ));
        let actions = if card.actions {
            self.object_actions(&found.object, Some(&node.actions))
        } else {
            Vec::new()
        };
        Some((card, actions, found.at))
    }
}

#[cfg(test)]
#[path = "data_info_card_tests.rs"]
mod data_info_card_tests;
