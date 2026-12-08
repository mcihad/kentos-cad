//! File exchange: coordinate
//! lists (NCN, TXT, CSV) and DXF, in and out; NCZ in
//! (docs/adr/0138); GeoJSON in and out and Shapefile in, from its files or a
//! zip archive; GNSS (GPX, NMEA) in, moved from WGS 84 into the project's
//! system (docs/adr/0169 §6); KML and KMZ in and out and GPX out
//! (docs/adr/0222); geotagged photos in (docs/adr/0225 §3); through the shared
//! readers and writers (`crates/shared/formats`; CLAUDE.md §9.7,
//! docs/adr/0009). Files are read and
//! written off the UI thread. The source coordinate system is always asked,
//! never guessed, and nothing is reprojected silently (§5): a GeoJSON,
//! Shapefile or KML import moves into the project's system only when the
//! user asks, and KML, GPX and GeoJSON (asked) are written in WGS 84; an
//! import is one undo step; what a reader or writer converted or left out is
//! said.
//!
//! One window at a time ([`Window`]), shown as `Dialog::Own(crate::dialogs::Shown(&EXCHANGE))`; its
//! messages are [`Event`]s. A late answer to an older read, or to a window
//! closed since, carries a generation and is dropped.

pub mod apply;
#[cfg(test)]
mod area_cloud_tests;
mod area_queries;
#[cfg(test)]
mod area_tests;
mod atlas_export;
#[cfg(test)]
mod atlas_look_tests;
#[cfg(test)]
mod atlas_tests;
#[cfg(test)]
mod atlas_update_pdf_tests;
pub(crate) mod permit_bim;
pub(crate) mod permit_gate;
pub(crate) mod permit_scope;
pub mod permit_set;
pub mod sheet_publish;
// Tables bound on a thread of their own (docs/adr/0757).
pub(crate) mod binding;
pub(crate) mod coord_export;
pub(crate) mod coord_import;
mod csv_exchange;
#[cfg(test)]
mod csv_tests;
#[cfg(test)]
mod dimension_tests;
pub(crate) mod drawing_import;
pub(crate) mod dxf_export;
mod export_trace;
#[cfg(test)]
mod export_trace_tests;
mod fgb_exchange;
#[cfg(test)]
mod fgb_tests;
pub(crate) mod field_send;
#[cfg(test)]
mod field_send_tests;
#[cfg(test)]
#[path = "file_menu_tests.rs"]
mod file_menu_tests;
mod geojson_export;
mod gis_check;
#[cfg(test)]
mod gis_derivation_tests;
mod gis_export;
pub(crate) mod gis_import;
#[cfg(test)]
mod gis_tests;
mod gml_exchange;
#[cfg(test)]
mod gml_tests;
mod gnss_import;
mod gpkg_tiles;
#[cfg(test)]
mod gpkg_tiles_tests;
mod merge_form;
mod parquet_exchange;
#[cfg(test)]
mod parquet_tests;
pub(crate) mod selection_save;
#[cfg(test)]
#[path = "selection_save_tests.rs"]
mod selection_save_tests;
pub mod source_copy;
#[cfg(test)]
#[path = "source_export_tests.rs"]
mod source_export_tests;
#[cfg(test)]
#[path = "source_formats_tests.rs"]
mod source_formats_tests;
pub(crate) mod source_rows;
mod xyz_exchange;
// A new layer an import window makes, named free (docs/adr/9329).
#[cfg(test)]
mod gnss_tests;
pub(crate) mod gpkg;
pub(crate) mod gpkg_out;
pub(crate) mod gpkg_out_run;
#[cfg(test)]
mod gpkg_tests;
#[cfg(test)]
mod kml_tests;
mod new_layer;
pub(crate) mod package;
#[cfg(test)]
mod package_tests;
pub(crate) mod pdf_import;
pub(crate) mod photo_import;
pub(crate) mod postgis;
mod postgis_query;
pub(crate) use postgis::{list_tables, listing_document};
#[cfg(test)]
mod postgis_tests;
pub(crate) mod server_work;
#[cfg(test)]
mod server_work_tests;
pub(crate) mod shp_export;
#[cfg(test)]
mod tests;
mod wgs84_export;
pub mod words;
pub mod zs;
#[cfg(test)]
mod zs_export_tests;
#[cfg(test)]
mod zs_tests;

pub(crate) use coord_export::TableRows;
pub(crate) use dxf_export::dimension_text;

use std::path::PathBuf;
use std::sync::Arc;

use iced::futures::channel::mpsc;
use iced::{Element, Task};
use kentos_domain::Slot;
use kentos_interaction::Format;
use kentos_render_wgpu::Bounds;

use crate::app::{App, Message, Picker};

/// The window as the shell knows it (dialogs.rs).
pub static EXCHANGE: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("exchange", "Exchange", App::exchange_view)
        .titled(|app| app.exchange_trace_title())
        .answered(App::exchange_trace_control)
        .closing(|app| {
            app.exchange = None;
        });

/// The file an import reads: its name and bytes, and where it was when
/// known (what a command's journal row names, docs/adr/0257 §4).
#[derive(Debug, Clone)]
pub struct Picked {
    pub name: String,
    pub bytes: Arc<[u8]>,
    pub path: Option<PathBuf>,
}

/// What an import picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dxf,
    Dwg,
    /// An NCZ drawing (docs/adr/0138).
    Ncz,
    Coords,
    /// A coordinate list for Noktalar's İçe aktar: once the points are in,
    /// Çift noktaları ayıkla by name (docs/adr/0153 §5).
    TableCoords,
    GeoJson,
    /// A Shapefile layer's files chosen together, or its zip archive.
    Shapefile,
    /// A receiver's GPX or NMEA file (docs/adr/0169 §6).
    Gnss,
    /// A KML file or KMZ archive (docs/adr/0222).
    Kml,
}

/// The open exchange window.
#[derive(Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "one window is open at a time and the app keeps it in place: its size is paid once"
)]
pub enum Window {
    /// DXF or NCZ in (drawing_import.rs).
    DrawingImport(drawing_import::State),
    CoordImport(coord_import::State),
    DxfExport(dxf_export::State),
    CoordExport(coord_export::State),
    /// Boxed: the largest window's state.
    GisImport(Box<gis_import::State>),
    GeoJsonExport(geojson_export::State),
    /// Boxed: the plan it holds.
    GnssImport(Box<gnss_import::State>),
    /// Cihaza gönder (docs/adr/0169 §4); boxed: the points and the file.
    FieldSend(Box<field_send::State>),
    /// KML/KMZ or GPX out (docs/adr/0222 §4, §5).
    Wgs84Export(wgs84_export::State),
    /// Konumlu fotoğraflar (docs/adr/0225 §3); boxed: the photos' bytes and the plan.
    PhotoImport(Box<photo_import::State>),
    /// GeoPackage içe aktar (docs/adr/0502).
    Gpkg(gpkg::State),
    /// GeoPackage dışa aktar: what goes in, counted (docs/adr/1073).
    GpkgOut(gpkg_out::State),
    /// PostGIS'e bağlan (docs/adr/0505).
    Postgis(postgis::State),
    /// Shapefile dışa aktar (docs/adr/0514).
    ShpExport(shp_export::State),
    /// Paketle's ways for bound sources (docs/adr/0596 §5).
    Package(package::State),
    /// CSV dışa aktar and içe aktar (docs/adr/0522).
    /// Atlası PDF yap (docs/adr/0534); boxed: the plan it holds.
    AtlasExport(Box<atlas_export::State>),
    SheetPublish(Box<sheet_publish::State>),
    /// Ruhsat takımı (docs/adr/8037): the particulars asked once, then the set and its publication.
    PermitSet(Box<permit_set::State>),
    CsvExport(csv_exchange::ExportState),
    CsvImport(csv_exchange::ImportState),
    /// FlatGeobuf dışa aktar and içe aktar (docs/adr/0544).
    /// Sunucuya içe aktar and Atlası sunucuda yap (docs/adr/0561 §4).
    ServerWork(server_work::State),
    FgbExport(fgb_exchange::ExportState),
    FgbImport(fgb_exchange::ImportState),
    /// GeoParquet dışa aktar and içe aktar (docs/adr/0628).
    ParquetExport(parquet_exchange::ExportState),
    ParquetImport(parquet_exchange::ImportState),
    /// GML dışa aktar and içe aktar, XYZ dışa aktar (docs/adr/0545).
    GmlExport(gml_exchange::ExportState),
    GmlImport(gml_exchange::ImportState),
    XyzExport(xyz_exchange::ExportState),
    /// Nokta bulutu alan istatistiği, Nokta bulutu profili and Mesh sor (docs/adr/0552).
    CloudRegion(area_queries::RegionState),
    CloudProfile(area_queries::ProfileState),
    MeshQuery(area_queries::MeshState),
    /// GeoPackage karolarını oku and Rasteri GeoPackage karosu olarak yaz (docs/adr/0556); boxed: the tables and the plan.
    GpkgTilesRead(Box<gpkg_tiles::ReadState>),
    GpkgTilesWrite(Box<gpkg_tiles::WriteState>),
    /// PDF içe aktar (docs/adr/0352); boxed: the plan it holds.
    PdfImport(Box<pdf_import::State>),
    /// GIS türevi dışa aktar and GIS türevini denetle (docs/adr/0530).
    GisExport(gis_export::State),
    GisCheck(gis_check::State),
    /// Seçilenleri kaydet in a CBS project: the copy's kind asked (docs/adr/9339).
    SelectionSave(selection_save::State),
}

#[derive(Debug, Clone)]
pub enum Event {
    /// A file picked for an import; `None` when the dialog was cancelled or
    /// the file could not be read (`Err`: why).
    Picked(Kind, Option<Result<Picked, String>>),
    /// Files picked together (a Shapefile's parts, or its archive).
    PickedMany(Kind, Option<Result<Vec<Picked>, String>>),
    DrawingImport(drawing_import::Event),
    Binding(binding::Event),
    CoordImport(coord_import::Event),
    DxfExport(dxf_export::Event),
    CoordExport(coord_export::Event),
    GisImport(gis_import::Event),
    GeoJsonExport(geojson_export::Event),
    GnssImport(gnss_import::Event),
    FieldSend(field_send::Event),
    Wgs84Export(wgs84_export::Event),
    PhotoImport(photo_import::Event),
    Gpkg(gpkg::Event),
    GpkgOut(gpkg_out::Event),
    GpkgTiles(gpkg_tiles::Event),
    Postgis(postgis::Event),
    PdfImport(pdf_import::Event),
    Package(package::Event),
    ShpExport(shp_export::Event),
    Csv(csv_exchange::Event),
    ServerWork(server_work::Event),
    Fgb(fgb_exchange::Event),
    Parquet(parquet_exchange::Event),
    Gml(gml_exchange::Event),
    Xyz(xyz_exchange::Event),
    Area(area_queries::Event),
    Atlas(atlas_export::Event),
    SheetPublish(sheet_publish::Event),
    PermitSet(permit_set::Event),
    GisExport(gis_export::Event),
    SelectionSave(selection_save::Event),
    /// A CBS project's selection written, or why not (docs/adr/9339).
    SelectionSaved(Result<String, String>),
    GisCheck(gis_check::Event),
    /// An export written: the file's name, or why not; `None` when the save
    /// dialog was cancelled.
    Written(Option<Result<String, String>>),
    Close,
}

/// The command ids this module runs.
pub const COMMANDS: [&str; 45] = [
    "file.export.atlas",
    "file.publish.sheets",
    "file.preflight.sheets",
    "file.import.dxf",
    "file.import.dwg",
    "file.import.ncz",
    "file.import.ncn",
    "crs.points",
    "file.export.dxf",
    "file.export.dwg",
    "file.export.ncn",
    "file.import.geojson",
    "file.import.shp",
    "file.export.geojson",
    "file.import.gnss",
    "field.send",
    "file.import.kml",
    "file.export.kml",
    "file.export.gpx",
    "file.import.photos",
    "file.import.gpkg",
    "raster.gpkgRead",
    "raster.gpkgWrite",
    "file.import.pdf",
    "file.export.gpkg",
    "file.export.shp",
    "file.export.csv",
    "file.import.csv",
    "file.export.fgb",
    "file.import.fgb",
    "file.export.parquet",
    "file.import.parquet",
    "file.export.gml",
    "file.import.gml",
    "file.export.xyz",
    "pointcloud.region",
    "pointcloud.profile",
    "mesh.query",
    "file.export.gis",
    "gis.derivation",
    "source.link",
    "source.postgis",
    "file.package",
    "file.export.maplibre",
    "file.import.maplibre",
];
/// Their rows: this file's dispatcher takes each (command_rows.rs).
pub(crate) static ROWS: [crate::command_rows::CommandRow; COMMANDS.len()] =
    crate::command_rows::all(&COMMANDS, |app, id| app.exchange_command(id));

fn message(event: Event) -> Message {
    Message::Exchange(Box::new(event))
}

/// Kaynaklar's openers (docs/adr/0599 §1–§3): a file's or a table's window, opened with it.
pub(crate) fn open_fgb(path: PathBuf) -> Message {
    message(Event::Fgb(fgb_exchange::Event::Opened(Some(path))))
}

pub(crate) fn open_parquet(path: PathBuf) -> Message {
    message(Event::Parquet(parquet_exchange::Event::Opened(Some(path))))
}

pub(crate) fn open_gml(path: PathBuf) -> Message {
    message(Event::Gml(gml_exchange::Event::Opened(Some(path))))
}

/// GeoPackage içe aktar with the file; with a table, only it chosen; `bind` ticks Bağlı katman olarak aç.
pub(crate) fn open_gpkg(path: PathBuf, table: Option<String>, bind: bool) -> Message {
    message(Event::Gpkg(gpkg::Event::Table(path, table, bind)))
}

/// Which exchange window is the open one (docs/adr/9401 §5). A window's worker answers later, when the window may be
/// closed or another opened: its answer carries the window's number (`App::exchange_scoped`) and is that window's only
/// while the number is still the open one's (`App::exchange_reply`).
#[derive(Debug, Default, Clone, Copy)]
pub struct Runs {
    now: u64,
    given: u64,
}

impl Runs {
    /// The open window's number.
    pub fn now(&self) -> u64 {
        self.now
    }

    /// A number no window has had: a window opened, or closed with its work still out.
    pub fn fresh(&mut self) {
        self.given += 1;
        self.now = self.given;
    }

    /// Back to a window that was set aside.
    fn back(&mut self, now: u64) {
        self.now = now;
    }
}

/// Runs `work` on a thread of its own and brings its answer back as a message.
fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) -> Event + Send + 'static,
) -> Task<Message> {
    iced_runtime::task::blocking(move |mut out: mpsc::Sender<Message>| {
        let answer = message(done(work()));
        let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(&mut out, answer));
    })
}

impl App {
    /// The open export window's plan made again (Zaman sürgüsünün zamanıyla changed, docs/adr/0646 §2).
    pub(crate) fn export_replan(&mut self) {
        match &self.exchange {
            Some(Window::FgbExport(_)) => {
                let plan = self.fgb_plan();
                if let Some(Window::FgbExport(s)) = &mut self.exchange {
                    s.plan = plan;
                }
            }
            Some(Window::CsvExport(s)) => {
                let plan = self.csv_plan(s.geometry, s.separator);
                if let Some(Window::CsvExport(s)) = &mut self.exchange {
                    s.plan = plan;
                }
            }
            Some(Window::GmlExport(s)) => {
                let plan = self.gml_plan(s.schema);
                if let Some(Window::GmlExport(s)) = &mut self.exchange {
                    s.plan = plan;
                }
            }
            Some(Window::ShpExport(s)) => {
                let plan = self.shp_plan(s.encoding);
                if let Some(Window::ShpExport(s)) = &mut self.exchange {
                    s.plan = plan;
                }
            }
            Some(Window::ParquetExport(_)) => self.parquet_replan(),
            Some(Window::XyzExport(_)) => self.xyz_replan(),
            _ => {}
        }
    }
}

impl App {
    pub(crate) fn exchange_command(&mut self, id: &'static str) -> Task<Message> {
        if self.document.is_none() {
            self.output("Açık çizim yok. Önce bir çizim açın (Ctrl+O).");
            return Task::none();
        }
        match id {
            "file.import.dxf" => self.pick(Kind::Dxf),
            "file.import.dwg" => self.pick(Kind::Dwg),
            "file.import.ncz" => self.pick(Kind::Ncz),
            "file.import.ncn" | "crs.points" => self.pick(Kind::Coords),
            "file.import.geojson" => self.pick(Kind::GeoJson),
            "file.import.shp" => self.pick(Kind::Shapefile),
            "file.import.gnss" => self.pick(Kind::Gnss),
            "file.import.kml" => self.pick(Kind::Kml),
            "file.import.photos" => self.pick_photos(),
            "file.import.gpkg" => self.gpkg_pick(false),
            "raster.gpkgRead" => self.gpkg_tiles_read_pick(),
            "raster.gpkgWrite" => self.gpkg_tiles_write_open(),
            "file.import.pdf" => self.pdf_pick(),
            "source.link" => self.gpkg_pick(true),
            "source.postgis" => self.postgis_open(),
            "file.package" => self.package_open(),
            // The visible layers as one MapLibre style, and a style's looks into every layer it is for (docs/adr/0560).
            "file.export.maplibre" => self.maplibre_export_ask(None),
            "file.import.maplibre" => self.maplibre_import_ask(None),
            "file.export.gpkg" => self.gpkg_out_open(),
            "file.export.shp" => self.shp_export_open(),
            "file.export.csv" => self.csv_export_open(),
            "file.import.csv" => self.csv_import_pick(),
            "file.export.fgb" => self.fgb_export_open(),
            "file.export.gml" => self.gml_export_open(),
            "file.import.gml" => self.gml_import_pick(),
            "file.export.xyz" => self.xyz_export_open(),
            "pointcloud.region" => self.region_open(),
            "pointcloud.profile" => self.profile_open(),
            "mesh.query" => self.mesh_query_open(),
            "file.import.fgb" => self.fgb_import_pick(),
            "file.export.parquet" => self.parquet_export_open(),
            "file.import.parquet" => self.parquet_import_pick(),
            "file.export.atlas" => self.atlas_export_open(),
            "file.publish.sheets" => self.sheet_publish_open(),
            "file.preflight.sheets" => self.sheet_preflight_open(),
            "file.export.gis" => self.gis_export_open(),
            "gis.derivation" => self.gis_check_open(),
            "field.send" => self.field_send_selection(),
            "file.export.kml" => {
                let state = wgs84_export::State::new(self, wgs84_export::Format::Kml);
                self.open_window(Window::Wgs84Export(state));
                Task::none()
            }
            "file.export.gpx" => {
                let state = wgs84_export::State::new(self, wgs84_export::Format::Gpx);
                self.open_window(Window::Wgs84Export(state));
                Task::none()
            }
            "file.export.dwg" => {
                let state = dxf_export::State::dwg(self);
                self.open_window(Window::DxfExport(state));
                Task::none()
            }
            "file.export.dxf" => {
                let state = dxf_export::State::new(self);
                self.open_window(Window::DxfExport(state));
                Task::none()
            }
            "file.export.ncn" => {
                let state = coord_export::State::new(self);
                self.open_window(Window::CoordExport(state));
                Task::none()
            }
            "file.export.geojson" => {
                let state = geojson_export::State::new(self);
                self.open_window(Window::GeoJsonExport(state));
                Task::none()
            }
            _ => {
                self.no_handler(id);
                Task::none()
            }
        }
    }

    fn open_window(&mut self, window: Window) {
        self.exchange_runs.fresh();
        self.exchange = Some(window);
        self.show(&EXCHANGE);
    }

    /// What a window's event started comes back as that window's (docs/adr/9401 §5): every message the task yields
    /// carries the number of the window open now.
    pub(crate) fn exchange_scoped(&self, task: Task<Message>) -> Task<Message> {
        let run = self.exchange_runs.now();
        task.map(move |reply| Message::ExchangeReply {
            run,
            reply: Box::new(reply),
        })
    }

    /// An answer for the exchange window numbered `run`. While that window is the open one the answer is handled as
    /// it comes. A worker (a file written off the interface thread) may answer after its window was closed or another
    /// was opened: then the windows of now are set aside while it is handled, so it closes and marks none of them;
    /// what it says goes to the message log.
    pub(crate) fn exchange_reply(&mut self, run: u64, reply: Message) -> Task<Message> {
        if run == self.exchange_runs.now() {
            return self.update(reply);
        }
        let aside = (
            self.exchange.take(),
            self.dialog.take(),
            self.exchange_runs.now(),
        );
        // A number of its own: what the late answer starts is not the open window's either.
        self.exchange_runs.fresh();
        let task = self.update(reply);
        self.exchange = aside.0;
        self.dialog = aside.1;
        self.exchange_runs.back(aside.2);
        task
    }

    /// Noktalar's Dışa aktar (docs/adr/0153 §5): the coordinate list window
    /// over the table's target rows, in its order.
    pub(crate) fn export_table_points(&mut self, rows: TableRows) -> Task<Message> {
        self.open_window(Window::CoordExport(coord_export::State::for_table(rows)));
        Task::none()
    }

    /// Noktalar's İçe aktar: the coordinate list window; once the points are
    /// in, Çift noktaları ayıkla by name over the points carrying their names.
    pub(crate) fn import_table_points(&mut self) -> Task<Message> {
        if self.document.is_none() {
            return Task::none();
        }
        self.pick(Kind::TableCoords)
    }

    /// Asks for the file to import, straight from the command, and reads it.
    fn pick(&mut self, kind: Kind) -> Task<Message> {
        if let Picker::File(path) = &self.picker {
            let path = path.clone();
            if kind == Kind::Shapefile {
                return Task::perform(
                    async move { Some(read_file(&path, kind).map(|f| vec![f])) },
                    move |files| message(Event::PickedMany(kind, files)),
                );
            }
            return Task::perform(async move { Some(read_file(&path, kind)) }, move |file| {
                message(Event::Picked(kind, file))
            });
        }
        let (title, filter, extensions): (&str, &str, &[&str]) = match kind {
            Kind::Dxf => ("DXF içe aktar", "DXF çizimi", &["dxf"]),
            Kind::Dwg => ("DWG içe aktar", "DWG çizimi", &["dwg"]),
            Kind::Ncz => ("NCZ içe aktar", "NCZ çizimi", &["ncz"]),
            Kind::Coords | Kind::TableCoords => (
                "Koordinat listesi içe aktar",
                "Koordinat listesi (NCN, TXT, CSV)",
                &["ncn", "txt", "csv", "xyz", "dat", "asc"],
            ),
            Kind::GeoJson => ("GeoJSON içe aktar", "GeoJSON", &["geojson", "json"]),
            Kind::Shapefile => (
                "Shapefile içe aktar",
                "Shapefile katmanı (.shp, .shx, .dbf, .prj, .cpg) ya da .zip",
                &["shp", "shx", "dbf", "prj", "cpg", "zip"],
            ),
            Kind::Gnss => (
                "GNSS içe aktar",
                "GNSS dosyası (GPX, NMEA)",
                &["gpx", "nmea", "nma", "txt", "log"],
            ),
            Kind::Kml => ("KML/KMZ içe aktar", "KML ya da KMZ", &["kml", "kmz"]),
        };
        if kind == Kind::Shapefile {
            // A layer's parts are chosen together.
            return Task::perform(
                async move {
                    let picked = rfd::AsyncFileDialog::new()
                        .set_title(title)
                        .add_filter(filter, extensions)
                        .pick_files()
                        .await?;
                    let mut files = Vec::with_capacity(picked.len());
                    for file in picked {
                        let name = file.file_name();
                        let path = Some(file.path().to_path_buf());
                        let bytes = file.read().await;
                        files.push(Picked {
                            name,
                            bytes: bytes.into(),
                            path,
                        });
                    }
                    Some(Ok(files))
                },
                move |files| message(Event::PickedMany(kind, files)),
            );
        }
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title(title)
                    .add_filter(filter, extensions)
                    .pick_file()
                    .await?;
                if matches!(kind, Kind::Dxf | Kind::Dwg) {
                    return Some(read_file(&file.path().to_path_buf(), kind));
                }
                let name = file.file_name();
                let path = Some(file.path().to_path_buf());
                let bytes = file.read().await;
                Some(Ok(Picked {
                    name,
                    bytes: bytes.into(),
                    path,
                }))
            },
            move |file| message(Event::Picked(kind, file)),
        )
    }

    pub(crate) fn exchange_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Picked(_, None) => Task::none(),
            Event::Picked(_, Some(Err(e))) => {
                self.error(e);
                Task::none()
            }
            Event::Picked(Kind::Dxf, Some(Ok(file))) => {
                self.drawing_import_picked(drawing_import::Source::Dxf, file)
            }
            Event::Picked(Kind::Dwg, Some(Ok(file))) => {
                self.drawing_import_picked(drawing_import::Source::Dwg, file)
            }
            Event::Picked(Kind::Ncz, Some(Ok(file))) => {
                self.drawing_import_picked(drawing_import::Source::Ncz, file)
            }
            Event::Picked(kind @ (Kind::Coords | Kind::TableCoords), Some(Ok(file))) => {
                self.coord_import_picked(file, kind == Kind::TableCoords)
            }
            Event::Picked(Kind::GeoJson, Some(Ok(file))) => {
                self.gis_import_picked(Ok(gis_import::Source::GeoJson(file)))
            }
            Event::Picked(Kind::Shapefile, Some(Ok(file))) => {
                self.gis_import_picked(gis_import::shapefile_source(vec![file]))
            }
            Event::Picked(Kind::Gnss, Some(Ok(file))) => self.gnss_import_picked(file),
            Event::Picked(Kind::Kml, Some(Ok(file))) => {
                self.gis_import_picked(Ok(gis_import::Source::Kml(file)))
            }
            Event::PickedMany(_, None) => Task::none(),
            Event::PickedMany(_, Some(Err(e))) => {
                self.error(e);
                Task::none()
            }
            Event::PickedMany(Kind::Shapefile, Some(Ok(files))) => {
                self.gis_import_picked(gis_import::shapefile_source(files))
            }
            Event::PickedMany(kind, Some(Ok(mut files))) => match files.len() {
                1 => self.exchange_event(Event::Picked(kind, files.pop().map(Ok))),
                _ => Task::none(),
            },
            Event::DrawingImport(e) => self.drawing_import_event(e),
            Event::Binding(e) => {
                self.binding_event(e);
                Task::none()
            }
            Event::CoordImport(e) => self.coord_import_event(e),
            Event::DxfExport(e) => self.dxf_export_event(e),
            Event::CoordExport(e) => self.coord_export_event(e),
            Event::GisImport(e) => self.gis_import_event(e),
            Event::GeoJsonExport(e) => self.geojson_export_event(e),
            Event::GnssImport(e) => self.gnss_import_event(e),
            Event::FieldSend(e) => self.field_send_event(e),
            Event::Wgs84Export(e) => self.wgs84_export_event(e),
            Event::PhotoImport(e) => self.photo_import_event(e),
            Event::Gpkg(e) => self.gpkg_event(e),
            Event::GpkgOut(e) => self.gpkg_out_event(e),
            Event::GpkgTiles(e) => self.gpkg_tiles_event(e),
            Event::PdfImport(e) => self.pdf_event(e),
            Event::Postgis(e) => self.postgis_event(e),
            Event::Package(e) => self.package_event(e),
            Event::ShpExport(e) => self.shp_export_event(e),
            Event::Csv(e) => self.csv_event(e),
            Event::Fgb(e) => self.fgb_event(e),
            Event::Parquet(e) => self.parquet_event(e),
            Event::ServerWork(e) => self.server_work_event(e),
            Event::Gml(e) => self.gml_event(e),
            Event::Xyz(e) => self.xyz_event(e),
            Event::Area(e) => self.area_event(e),
            Event::Atlas(e) => self.atlas_export_event(e),
            Event::SheetPublish(e) => self.sheet_publish_event(e),
            Event::PermitSet(e) => self.permit_set_event(e),
            Event::GisExport(e) => self.gis_export_event(e),
            Event::GisCheck(e) => self.gis_check_event(e),
            Event::SelectionSave(e) => self.selection_save_event(e),
            Event::SelectionSaved(done) => self.selection_saved(done),
            Event::Written(outcome) => self.export_written(outcome),
            Event::Close => {
                self.close_exchange();
                Task::none()
            }
        }
    }

    /// Closes the window; a read still running is asked to stop, and dropped when it answers.
    pub(crate) fn close_exchange(&mut self) {
        if self.sheet_publish_stop_for_close() {
            return;
        }
        // Work the window still waits for is no longer the open window's.
        self.exchange_runs.fresh();
        if let Some(Window::DrawingImport(s)) = &self.exchange {
            s.stop_reading();
        }
        // Cihaza gönder opened from Aplikasyon goes back to it.
        let back = match &self.exchange {
            Some(Window::FieldSend(s)) => s.back,
            _ => None,
        };
        self.exchange = None;
        if self.shows(&EXCHANGE) {
            self.dialog = back;
        }
    }

    pub(crate) fn exchange_view(&self) -> Element<'_, Message> {
        match &self.exchange {
            Some(Window::DrawingImport(s)) => self.drawing_import_view(s),
            Some(Window::CoordImport(s)) => self.coord_import_view(s),
            Some(Window::DxfExport(s)) => self.dxf_export_view(s),
            Some(Window::CoordExport(s)) => self.coord_export_view(s),
            Some(Window::GisImport(s)) => self.gis_import_view(s),
            Some(Window::GeoJsonExport(s)) => self.geojson_export_view(s),
            Some(Window::GnssImport(s)) => self.gnss_import_view(s),
            Some(Window::FieldSend(s)) => self.field_send_view(s),
            Some(Window::Wgs84Export(s)) => self.wgs84_export_view(s),
            Some(Window::PhotoImport(s)) => self.photo_import_view(s),
            Some(Window::Gpkg(s)) => self.gpkg_view(s),
            Some(Window::GpkgOut(s)) => self.gpkg_out_view(s),
            Some(Window::GpkgTilesRead(s)) => self.gpkg_tiles_read_view(s),
            Some(Window::GpkgTilesWrite(s)) => self.gpkg_tiles_write_view(s),
            Some(Window::Postgis(s)) => self.postgis_view(s),
            Some(Window::ShpExport(s)) => self.shp_export_view(s),
            Some(Window::Package(s)) => self.package_view(s),
            Some(Window::CsvExport(s)) => self.csv_export_view(s),
            Some(Window::AtlasExport(s)) => self.atlas_export_view(s),
            Some(Window::SheetPublish(s)) => self.sheet_publish_view(s),
            Some(Window::PermitSet(s)) => self.permit_set_view(s),
            Some(Window::CsvImport(s)) => self.csv_import_view(s),
            Some(Window::ServerWork(s)) => self.server_work_view(s),
            Some(Window::FgbExport(s)) => self.fgb_export_view(s),
            Some(Window::FgbImport(s)) => self.fgb_import_view(s),
            Some(Window::ParquetExport(s)) => self.parquet_export_view(s),
            Some(Window::ParquetImport(s)) => self.parquet_import_view(s),
            Some(Window::GmlExport(s)) => self.gml_export_view(s),
            Some(Window::GmlImport(s)) => self.gml_import_view(s),
            Some(Window::XyzExport(s)) => self.xyz_export_view(s),
            Some(Window::CloudRegion(s)) => self.region_view(s),
            Some(Window::CloudProfile(s)) => self.profile_view(s),
            Some(Window::MeshQuery(s)) => self.mesh_view(s),
            Some(Window::GisExport(s)) => self.gis_export_view(s),
            Some(Window::GisCheck(s)) => self.gis_check_view(s),
            Some(Window::SelectionSave(s)) => self.selection_save_view(s),
            Some(Window::PdfImport(s)) => self.pdf_import_view(s),
            None => iced::widget::text("").into(),
        }
    }

    /// Shows what an import added: its extent without far strays
    /// (`kentos_formats::import::view_bounds`), a lone point shown
    /// in project-unit context without shrinking small but measurable CAD drawings.
    pub(crate) fn zoom_to(&mut self, slots: &[Slot]) {
        let Some(doc) = &self.document else { return };
        let boxes = kentos_formats::import::placed_boxes(
            slots.iter().filter_map(|s| doc.model.get(*s)),
            doc.model.blocks().iter().map(|b| b.as_ref()),
        );
        if let Some(b) = kentos_formats::import::view_bounds(&boxes) {
            self.zoom_to_bounds(&b);
        }
    }

    /// Fit measurable geometry at its own size; only a lone point needs surrounding context.
    pub fn zoom_to_bounds(&mut self, b: &kentos_commands::Bounds) {
        // A real extent determines its own zoom; a single point uses the project unit for context.
        let span = (b.max_x - b.min_x).max(b.max_y - b.min_y);
        let minimum = if span > 0. {
            span * 1e-6
        } else {
            self.document.as_ref().map_or(20., |d| {
                20. * kentos_commands::units::Scale::from_unit(d.model.settings().unit()).factor()
            })
        };
        let grow = |lo: f64, hi: f64| {
            let pad = ((minimum - (hi - lo)) / 2.0).max(0.0);
            (lo - pad, hi + pad)
        };
        let (min_x, max_x) = grow(b.min_x, b.max_x);
        let (min_y, max_y) = grow(b.min_y, b.max_y);
        self.viewport.show(&Bounds {
            min_x,
            min_y,
            max_x,
            max_y,
        });
    }

    /// Asks where to write an export and writes it. The
    /// drawing is not affected: an export is not a save.
    fn save_export(
        &mut self,
        bytes: Vec<u8>,
        suggested: String,
        filter: (&'static str, &'static str),
    ) -> Task<Message> {
        let cad_model = (filter.1 == "dxf")
            .then(|| self.document.as_ref().map(|d| d.model.clone()))
            .flatten();
        if let Picker::File(path) = &self.picker {
            let path = path.clone();
            return Task::perform(
                async move { Some(write_file(&path, &bytes, cad_model.as_ref())) },
                |outcome| message(Event::Written(outcome)),
            );
        }
        let (description, extension) = filter;
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Dışa aktar")
                    .add_filter(description, &[extension])
                    .set_file_name(suggested)
                    .save_file()
                    .await?;
                let mut path = file.path().to_path_buf();
                if path.extension().is_none() {
                    path.set_extension(extension);
                }
                Some(write_file(&path, &bytes, cad_model.as_ref()))
            },
            |outcome| message(Event::Written(outcome)),
        )
    }

    fn export_written(&mut self, outcome: Option<Result<String, String>>) -> Task<Message> {
        match self.exchange {
            Some(Window::DxfExport(_)) => self.dxf_export_written(outcome),
            Some(Window::CoordExport(_)) => self.coord_export_written(outcome),
            Some(Window::GeoJsonExport(_)) => self.geojson_export_written(outcome),
            Some(Window::FieldSend(_)) => self.field_send_written(outcome),
            Some(Window::Wgs84Export(_)) => self.wgs84_export_written(outcome),
            _ => Task::none(),
        }
    }

    /// How the open drawing writes numbers (its units and decimals).
    fn number_format(&self) -> Format {
        self.document
            .as_ref()
            .map_or_else(Format::default, |d| Format::of(d.settings()))
    }

    /// The file name an export suggests: the drawing's name without `.kcad`
    /// and the format's extension.
    fn export_name(&self, extension: &str) -> String {
        let name = self
            .document
            .as_ref()
            .map_or("", |d| d.name())
            .trim_end_matches(".kcad")
            .trim_end_matches(".KCAD");
        format!(
            "{}{extension}",
            if name.is_empty() { "cizim" } else { name }
        )
    }
}

fn read_file(path: &PathBuf, kind: Kind) -> Result<Picked, String> {
    let bytes = if matches!(kind, Kind::Dxf | Kind::Dwg) {
        kentos_native_application::file_import::read_cad_bytes(path).map_err(|e| e.message)?
    } else {
        std::fs::read(path).map_err(|e| {
            format!(
                "“{}” okunamadı: {e}. Dosyanın izinlerini denetleyin.",
                path.display()
            )
        })?
    };
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    Ok(Picked {
        name,
        bytes: bytes.into(),
        path: Some(path.clone()),
    })
}

/// Writes an export whole or not at all (docs/adr/0253 §10): a temporary file
/// beside the target, made durable, read back, renamed over it. A failed write
/// leaves the file that was there as it was.
fn write_file(
    path: &std::path::Path,
    bytes: &[u8],
    cad_model: Option<&kentos_domain::Document>,
) -> Result<String, String> {
    if let Some(doc) = cad_model {
        kentos_headless::file_commands::write_cad_bytes(doc, path, bytes, true)
            .map_err(|e| e.message)?;
    } else {
        kentos_headless::files::write_bytes(bytes, path)
            .map_err(|e| format!("{} Başka bir yere kaydetmeyi deneyin.", e.message))?;
    }
    Ok(path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    ))
}

impl App {
    pub(crate) fn exchange_trace_title(&self) -> String {
        match &self.exchange {
            Some(Window::DrawingImport(s)) => s.trace_title(),
            Some(Window::DxfExport(s)) => s.trace_title(),
            Some(Window::GeoJsonExport(_)) => geojson_export::TITLE.into(),
            Some(Window::Wgs84Export(s)) => s.trace_title().into(),
            _ => "Dosya aktarımı".into(),
        }
    }
    pub(crate) fn exchange_trace_control(
        &self,
        control: crate::traces::Control<'_>,
    ) -> Result<Option<Message>, String> {
        match &self.exchange {
            Some(Window::DrawingImport(s)) => s.trace_control(
                control,
                &self.project_system(),
                self.project_heights().as_ref(),
            ),
            Some(Window::DxfExport(s)) => s.trace_control(control),
            Some(Window::GeoJsonExport(s)) => self.geojson_trace_control(s, control),
            Some(Window::Wgs84Export(s)) => self.wgs84_trace_control(s, control),
            _ => Err("Bu dosya penceresi izden yanıtlanamıyor".into()),
        }
    }
}
