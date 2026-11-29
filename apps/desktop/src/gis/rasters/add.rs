//! Raster ekle (docs/adr/0204 §1, §8; the web's `ui/raster/RasterAddDialog.ts`):
//! a GeoTIFF, TIFF, PNG or JPEG chosen, its header read off the interface's
//! thread (a TIFF's directories only; a PNG or JPEG decoded whole) with the
//! world file beside it; the window shows its size, bands, samples, how it
//! is stored, its levels, what places it, its system and nodata, and what
//! the rule of the systems says (`kentos_formats::raster::place`): the
//! project's system, the user's yes for an unknown one, a refusal for
//! another, the middle of the view for an unplaced raster. Ekle writes a
//! new layer named after the file and the raster on it as one undo step
//! (Raster ekle), linked (its path) or embedded (its bytes in the project's
//! library, at most 32 MB), and shows it. A GeoTIFF (a COG) may come from
//! an address instead (docs/adr/0207 §1): its header read by HTTP ranges,
//! the drawing keeping the address. The window opens at once and the file
//! dialog over it: closing the dialog leaves the window for an address.

use crate::gis;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use iced::widget::{Column, button, column, container, row};
use iced::{Element, Fill, Task};
use kentos_commands::{
    CommandResult, CreateOperation, EntitiesCreate, EntityGeometry, NewObject, RasterFields,
    RasterStyle,
};
use kentos_domain::NewLayer;
use kentos_formats::raster::place::{self, Rule};
use kentos_formats::raster::source::RasterInfo;
use kentos_interaction::{Format, Level};
use kentos_native_application::{ExecutionContext, create};
use kentos_ui::label;
use kentos_ui::widget::pairs::Pairs;
use kentos_ui::widget::segmented::Segmented;
use kentos_ui::widget::{Dialog, overlay};

use super::Event as Rasters;
use crate::app::{App, Dialog as Asking, Message, Picker};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind as Line};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Raster ekle and Raster stili (rasters/, docs/adr/0204 §8); Raster oturt is a Hesap window.
    command_row!("raster.add", |app, _id| app.raster_add_command()),
];

pub const TITLE: &str = "Raster ekle";

static READS: AtomicU64 = AtomicU64::new(0);

/// What the file's header said.
#[derive(Debug, Clone)]
pub struct Read {
    pub info: RasterInfo,
    pub style: RasterStyle,
    /// The world file that placed it, by its name.
    pub world: Option<String>,
    pub bytes: u64,
}

/// Where the raster is read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum From {
    File,
    Address,
}

impl std::fmt::Display for From {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            From::File => "Dosya",
            From::Address => "Adres",
        })
    }
}

/// How the raster is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    Linked,
    Embedded,
}

impl std::fmt::Display for Keep {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Keep::Linked => "Bağlı",
            Keep::Embedded => "Göm",
        })
    }
}

#[derive(Debug, Clone)]
pub struct State {
    pub from: From,
    /// The file chosen (empty while none is).
    pub path: PathBuf,
    /// The address typed.
    pub address: String,
    pub name: String,
    reading: u64,
    pub read: Option<Result<Read, String>>,
    /// The user said an unknown system is the project's.
    pub confirmed: bool,
    pub keep: Keep,
    pub layer: String,
    status: Option<String>,
    /// İndir ve dosya olarak ekle is under way (docs/adr/0642 §3).
    pub downloading: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// The file to read, or none (the dialog cancelled).
    Picked(Option<PathBuf>),
    From(From),
    Address(String),
    /// Oku: the address's header.
    ReadAddress,
    /// Boxed: what the header said is the largest event.
    Read(u64, Box<Result<Read, String>>),
    /// The address is a NetCDF, NetCDF-4, GRIB or Zarr data set: its own window (docs/adr/0645 §5).
    Multidim(String),
    Confirm,
    Keep(Keep),
    Layer(String),
    Another,
    Run,
    Close,
    /// İndir ve dosya olarak ekle: the address not read by ranges, taken whole into a file (docs/adr/0642 §3).
    Download,
    Downloaded(Result<PathBuf, String>),
    /// Projenin sistemine çevir (docs/adr/0644 §3): a file in another system carried into the project's by
    /// `cad.rasters.reproject` and added.
    Reproject,
}

fn msg(e: Event) -> Message {
    Message::Gis(gis::Event::Rasters(Rasters::Add(e)))
}

/// Raster ekle with the file (Kaynaklar, docs/adr/0599 §1).
pub(crate) fn open_file(path: PathBuf) -> Message {
    msg(Event::Picked(Some(path)))
}

/// Whether a refused address can be taken whole into a file: its server reads no ranges, or it is a PNG or JPEG.
pub(crate) fn downloadable(why: &str) -> bool {
    why.contains("HTTP Range") || why.contains("Adresten yalnız GeoTIFF")
}

/// Where an address is downloaded to: the drawing's `veri` folder beside it when it has a file, else the device's
/// downloads; the address's last name (without its query), made unique with `-2`, `-3`, … when taken.
pub(crate) fn download_place(drawing: Option<&Path>, address: &str) -> PathBuf {
    let dir = drawing
        .and_then(Path::parent)
        .map(|d| d.join("veri"))
        .unwrap_or_else(|| {
            std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
                .unwrap_or_else(std::env::temp_dir)
                .join("kentos-cad")
                .join("indirilen")
        });
    let path = address.split(['?', '#']).next().unwrap_or_default();
    let last = path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    let name: String = last
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let name = if name.trim_matches('.').is_empty() {
        "raster".to_owned()
    } else {
        name
    };
    let first = dir.join(&name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((a, b)) if !a.is_empty() => (a.to_owned(), format!(".{b}")),
        _ => (name.clone(), String::new()),
    };
    (2..)
        .map(|k| dir.join(format!("{stem}-{k}{ext}")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

/// The world file beside `path`, as GDAL looks for it: its name and text.
fn world_beside(path: &Path) -> Option<(String, String)> {
    let ext = path.extension()?.to_string_lossy().into_owned();
    for w in kentos_formats::raster::world::extensions(&ext) {
        for candidate in [
            path.with_extension(&w),
            path.with_extension(w.to_uppercase()),
        ] {
            if let Ok(text) = std::fs::read_to_string(&candidate) {
                let name = candidate
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                return Some((name, text));
            }
        }
    }
    None
}

/// Whether a file is a multidimensional data set (classic NetCDF, NetCDF-4 or HDF5, GRIB, a Zarr store's metadata), by
/// its first bytes (docs/adr/0645 §5).
fn is_netcdf(path: &Path) -> bool {
    if kentos_native_application::multidim_source::zarr_root(path).is_some() {
        return true;
    }
    use std::io::Read as _;
    let mut head = [0u8; 8];
    let n = std::fs::File::open(path)
        .and_then(|mut f| f.read(&mut head))
        .unwrap_or(0);
    use kentos_formats::multidim::netcdf::{Sniff, sniff};
    !matches!(sniff(&head[..n]), Sniff::Other)
}

/// Whether an address is a multidimensional data set (a Zarr store, or a NetCDF, NetCDF-4 or GRIB file by its first
/// bytes); read off the interface's thread.
fn is_netcdf_at(url: &str) -> bool {
    if kentos_native_application::multidim_source::is_zarr_url(url) {
        return true;
    }
    use kentos_formats::multidim::netcdf::{Sniff, sniff};
    crate::pointclouds::bytes::Remote::open(url)
        .and_then(|r| r.read(0, r.size.min(8)))
        .is_ok_and(|h| !matches!(sniff(&h), Sniff::Other))
}

/// The header read: what the window shows, its look, the world file that placed it.
pub fn inspect(path: &Path) -> Result<Read, String> {
    inspect_origin(&super::tiles::Origin::File(path.to_path_buf()))
}

/// [`inspect`] of a file or an address (an address has no world file).
pub fn inspect_origin(origin: &super::tiles::Origin) -> Result<Read, String> {
    let opened = super::tiles::open(origin, None)?;
    let bytes = opened.size;
    let reader = opened
        .reader
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut info = reader.info.clone();
    let mut world = None;
    if info.affine.is_none()
        && let super::tiles::Origin::File(path) = origin
        && let Some((name, text)) = world_beside(path)
    {
        let affine = kentos_formats::raster::world::read(&text)
            .map_err(|e| format!("Dünya dosyası “{name}” okunamadı: {}.", e.0))?;
        info.affine = Some(affine);
        info.placed_by = "world".to_owned();
        world = Some(name);
    }
    let style = kentos_formats::raster::style::default_style(
        info.bands,
        info.sample,
        reader.palette.is_some(),
    );
    Ok(Read {
        info,
        style,
        world,
        bytes,
    })
}

/// A virtual mosaic (a VRT, docs/adr/0517): its files are read where they are, so it is never embedded.
fn is_mosaic(r: &Read) -> bool {
    r.info.placed_by == "vrt" || r.info.compression == "VRT"
}

/// The file's size as the window says it.
fn size_words(bytes: u64) -> String {
    if bytes >= 1 << 20 {
        format!(
            "{} MB",
            kentos_interaction::fixed(bytes as f64 / f64::from(1 << 20), 1).replace('.', ",")
        )
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}

/// How a raster's samples are named.
fn colour_words(info: &RasterInfo) -> String {
    let colour = match info.color.as_str() {
        "rgb" => "RGB",
        "palette" => "paletli",
        "ycbcr" => "YCbCr (JPEG)",
        _ => "gri",
    };
    let alpha = if info.alpha { ", alfa bandıyla" } else { "" };
    format!(
        "{} bant, {}, {colour}{alpha}",
        info.bands,
        info.sample.label()
    )
}

/// How a TIFF is stored.
fn storage_words(info: &RasterInfo) -> String {
    if info.placed_by == "vrt" {
        return "Sanal mozaik (VRT): dosyalar yerinde okunur".to_owned();
    }
    if info.compression.is_empty() {
        return "Tek parça resim".to_owned();
    }
    let blocks = if info.tiled { "karolu" } else { "şeritli" };
    let big = if info.big { ", BigTIFF" } else { "" };
    format!("{}, {blocks}{big}", info.compression)
}

impl App {
    /// `raster.add`: the window, and the file dialog over it.
    pub(crate) fn raster_add_command(&mut self) -> Task<Message> {
        if self.document.is_none() {
            self.output("Açık çizim yok. Önce bir çizim açın (Ctrl+O).");
            return Task::none();
        }
        if let Picker::File(path) = &self.picker {
            return Task::done(msg(Event::Picked(Some(path.clone()))));
        }
        self.raster_add_open(From::File, PathBuf::new(), String::new());
        self.raster_add_pick()
    }

    /// The window for a file or an address, nothing read yet; the reading's number.
    fn raster_add_open(&mut self, from: From, path: PathBuf, address: String) -> u64 {
        let id = READS.fetch_add(1, Ordering::Relaxed) + 1;
        let name = match from {
            From::File => path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            From::Address => address
                .trim()
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_owned(),
        };
        let layer = if name.is_empty() {
            "Raster".to_owned()
        } else {
            words::base_name(&name)
        };
        self.gis.rasters.add = Some(State {
            from,
            path,
            address,
            name,
            reading: id,
            read: None,
            confirmed: false,
            keep: Keep::Linked,
            layer,
            status: None,
            downloading: false,
        });
        self.dialog = Some(Asking::Gis(gis::GisDialogKind::RasterAdd));
        id
    }

    fn raster_add_pick(&mut self) -> Task<Message> {
        if let Picker::File(path) = &self.picker {
            return Task::done(msg(Event::Picked(Some(path.clone()))));
        }
        Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .set_title(TITLE)
                    .add_filter(
                        "Raster (GeoTIFF, TIFF, PNG, JPEG, NetCDF, GRIB, VRT)",
                        &[
                            "tif", "tiff", "png", "jpg", "jpeg", "nc", "nc4", "h5", "hdf5", "grib",
                            "grb", "grib2", "grb2", "vrt",
                        ],
                    )
                    .add_filter(
                        "Zarr deposu (.zmetadata, zarr.json, .zgroup)",
                        &["zmetadata", "json", "zgroup"],
                    )
                    .pick_file()
                    .await
                    .map(|f| f.path().to_path_buf())
            },
            |path| msg(Event::Picked(path)),
        )
    }

    pub(crate) fn raster_add_event(&mut self, e: Event) -> Task<Message> {
        match e {
            // The dialog closed: the window stays, for another file or an address.
            Event::Picked(None) => return Task::none(),
            Event::Picked(Some(path)) => {
                // A NetCDF's variables and slices are chosen in their own window (docs/adr/0243 §11).
                if is_netcdf(&path) {
                    return self.multidim_from_raster_add(path);
                }
                let id = self.raster_add_open(From::File, path.clone(), String::new());
                return super::off_thread(move || msg(Event::Read(id, Box::new(inspect(&path)))));
            }
            Event::From(f) => {
                if let Some(s) = &self.gis.rasters.add
                    && s.from != f
                {
                    if f == From::File {
                        self.raster_add_open(From::File, PathBuf::new(), String::new());
                        return self.raster_add_pick();
                    }
                    self.raster_add_open(From::Address, PathBuf::new(), String::new());
                }
            }
            Event::Address(t) => {
                if let Some(s) = &mut self.gis.rasters.add {
                    // Another address: what was read is not its; Oku reads it.
                    if s.address.trim() != t.trim() {
                        s.name.clear();
                        s.read = None;
                        s.status = None;
                    }
                    s.address = t;
                }
            }
            Event::ReadAddress => {
                let Some(address) = self
                    .gis
                    .rasters
                    .add
                    .as_ref()
                    .map(|s| s.address.trim().to_owned())
                else {
                    return Task::none();
                };
                if address.is_empty() {
                    return Task::none();
                }
                if let Some(why) = kentos_commands::url_problem(&address) {
                    self.raster_add_status(why);
                    return Task::none();
                }
                let id = self.raster_add_open(From::Address, PathBuf::new(), address.clone());
                let origin = super::tiles::Origin::Url(address.clone());
                // A NetCDF, NetCDF-4, GRIB or Zarr data set at the address: its own window (docs/adr/0645 §5).
                return super::off_thread(move || {
                    if is_netcdf_at(&address) {
                        msg(Event::Multidim(address))
                    } else {
                        msg(Event::Read(id, Box::new(inspect_origin(&origin))))
                    }
                });
            }
            Event::Read(id, read) => {
                let read = *read;
                if let Some(s) = &mut self.gis.rasters.add
                    && s.reading == id
                {
                    if read
                        .as_ref()
                        .is_ok_and(|r| r.bytes > super::MOST_EMBEDDED as u64 || is_mosaic(r))
                    {
                        s.keep = Keep::Linked;
                    }
                    s.read = Some(read);
                }
            }
            Event::Multidim(url) => {
                if self
                    .gis
                    .rasters
                    .add
                    .as_ref()
                    .is_some_and(|s| s.address.trim() == url)
                {
                    return self.multidim_from_address(url);
                }
            }
            Event::Confirm => {
                if let Some(s) = &mut self.gis.rasters.add {
                    s.confirmed = !s.confirmed;
                }
            }
            Event::Keep(k) => {
                if let Some(s) = &mut self.gis.rasters.add {
                    s.keep = k;
                }
            }
            Event::Layer(t) => {
                if let Some(s) = &mut self.gis.rasters.add {
                    s.layer = t;
                }
            }
            Event::Download => {
                let Some(s) = &mut self.gis.rasters.add else {
                    return Task::none();
                };
                if s.downloading {
                    return Task::none();
                }
                let address = s.address.trim().to_owned();
                let drawing = self.document.as_ref().and_then(|d| d.path.clone());
                let to = download_place(drawing.as_deref(), &address);
                s.downloading = true;
                s.status = None;
                return super::off_thread(move || {
                    let done = (|| {
                        if let Some(dir) = to.parent() {
                            std::fs::create_dir_all(dir)
                                .map_err(|e| format!("“{}” açılamadı: {e}.", dir.display()))?;
                        }
                        kentos_cloud::range::download(
                            &address,
                            &to,
                            kentos_cloud::range::DOWNLOAD_MOST,
                            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                        )?;
                        Ok(to)
                    })();
                    msg(Event::Downloaded(done))
                });
            }
            Event::Downloaded(Err(why)) => {
                if let Some(s) = &mut self.gis.rasters.add {
                    s.downloading = false;
                    s.status = Some(why);
                }
            }
            Event::Downloaded(Ok(path)) => {
                self.say(
                    Level::Info,
                    format!("Adresteki raster “{}” olarak indirildi.", path.display()),
                );
                return Task::done(msg(Event::Picked(Some(path))));
            }
            Event::Another => return self.raster_add_pick(),
            Event::Run => self.raster_add_run(),
            Event::Reproject => self.raster_add_reproject(),
            Event::Close => {
                self.gis.rasters.add = None;
                if self.dialog == Some(Asking::Gis(gis::GisDialogKind::RasterAdd)) {
                    self.dialog = None;
                }
            }
        }
        Task::none()
    }

    /// The project's system: its SRID and how a sentence names it.
    fn raster_project(&self) -> (u32, String) {
        let Some(doc) = &self.document else {
            return (0, String::new());
        };
        let srid = doc.settings().srid;
        let name = kentos_project::systems::own(doc.settings())
            .map_or_else(|| "Yerel (koordinat sistemi yok)".to_owned(), |n| n.title);
        (srid, name)
    }

    /// Where the raster goes, when it goes.
    fn raster_add_placement(&self, s: &State) -> Option<([f64; 6], u32)> {
        let Some(Ok(r)) = &s.read else {
            return None;
        };
        let b = self.viewport.camera.visible_bounds();
        place::placement(
            &r.info,
            self.raster_project().0,
            s.confirmed,
            [b.min_x, b.min_y, b.max_x, b.max_y],
        )
    }

    fn raster_add_can(&self, s: &State) -> bool {
        self.raster_add_placement(s).is_some() && !s.layer.trim().is_empty()
    }

    /// Ekle: the new layer and the raster on it, one undo step; embedded first into the library.
    fn raster_add_run(&mut self) {
        let Some(s) = self.gis.rasters.add.clone() else {
            return;
        };
        let (Some((affine, srid)), Some(Ok(read))) =
            (self.raster_add_placement(&s), s.read.clone())
        else {
            return;
        };
        let (mut asset, mut file, url) = match s.from {
            From::File => (None, Some(s.path.to_string_lossy().into_owned()), None),
            From::Address => (None, None, Some(s.address.trim().to_owned())),
        };
        let mut library = None;
        if s.keep == Keep::Embedded && s.from == From::File {
            let bytes = match std::fs::read(&s.path) {
                Ok(b) => b,
                Err(e) => {
                    self.raster_add_status(format!("“{}” okunamadı: {e}.", s.name));
                    return;
                }
            };
            match super::library_item(&s.name, &bytes, read.info.width, read.info.height) {
                Ok((id, item)) => {
                    asset = Some(id.clone());
                    file = None;
                    library = Some((id, item));
                }
                Err(why) => {
                    self.raster_add_status(why);
                    return;
                }
            }
        }
        let fields = RasterFields {
            affine,
            width: read.info.width,
            height: read.info.height,
            bands: read.info.bands,
            sample: read.info.sample,
            asset,
            file,
            url,
            srid,
            style: read.style.clone(),
            opacity: None,
            dataset: None,
            georef: None,
            tiles: None,
        };
        let Some(doc) = &mut self.document else {
            return;
        };
        let model = &mut doc.model;
        if let Some((id, item)) = library {
            super::keep_in_library(model, &id, item);
        }
        let group = model.begin_group(TITLE);
        let layer = match model.add_layer(NewLayer::layer(s.layer.trim()), None, true) {
            Ok(id) => id,
            Err(why) => {
                model.cancel_group(group);
                self.raster_add_status(why.0);
                return;
            }
        };
        let input = EntitiesCreate {
            layer_id: layer,
            objects: vec![NewObject {
                line_type: None,
                line_pattern: None,
                geometry: EntityGeometry::Raster(fields),
                color: None,
                line_weight: None,
                attrs: None,
                label: None,
                label_of: None,
                label_scale: None,
                symbol: None,
                order: None,
                transparency: None,
            }],
            operation: Some(CreateOperation::Raster),
            expected_revision: None,
        };
        let result = create::execute(&mut ExecutionContext::new(model), input);
        match result {
            CommandResult::Completed { output, warnings } => {
                model.end_group(group);
                let slots: Vec<kentos_domain::Slot> =
                    output.ids.iter().map(|&i| kentos_domain::Slot(i)).collect();
                self.gis.rasters.add = None;
                self.dialog = None;
                self.zoom_to(&slots);
                let how = match (s.from, s.keep) {
                    (From::Address, _) => "adresten okunan",
                    (From::File, Keep::Embedded) => "gömülü",
                    (From::File, Keep::Linked) => "bağlı",
                };
                self.say(
                    Level::Success,
                    format!(
                        "“{}” {how} raster olarak “{}” katmanına eklendi. Ctrl+Z geri alır.",
                        s.name,
                        s.layer.trim()
                    ),
                );
                for w in warnings {
                    self.warn(w.message);
                }
                if read.info.affine.is_none() {
                    self.say(
                        Level::Info,
                        format!("“{}” oturtulmamış: Raster oturt ile kontrol noktalarından yerine oturtun.", s.name),
                    );
                }
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                model.cancel_group(group);
                self.raster_add_status(error.message);
            }
            CommandResult::Queued { .. } | CommandResult::Cancelled => {
                model.cancel_group(group);
                self.raster_add_status("Raster yazılamadı.".to_owned());
            }
        }
    }

    /// Projenin sistemine çevir: the file resampled onto the project's grid beside it (`<ad>-epsg<kod>.tif`) and added
    /// on a new layer, one undo step “Rasteri projenin sistemine çevir”.
    fn raster_add_reproject(&mut self) {
        let Some(s) = self.gis.rasters.add.clone() else {
            return;
        };
        if s.from != From::File {
            return;
        }
        let drawing = self
            .document
            .as_ref()
            .and_then(|d| d.path.as_ref())
            .map(|p| p.display().to_string());
        let Some(doc) = &mut self.document else {
            return;
        };
        let input = kentos_commands::RastersReproject {
            file: s.path.display().to_string(),
            srid: None,
            cell: None,
            sample: kentos_commands::ReprojectSample::Nearest,
            output: None,
            layer: None,
            attributes: Default::default(),
            overwrite: Some(true),
            drawing,
            expected_revision: None,
        };
        let model = &mut doc.model;
        match kentos_native_application::rasters_reproject::execute(
            &mut ExecutionContext::new(model),
            input,
        ) {
            CommandResult::Completed { output, warnings } => {
                let slot = output
                    .uid
                    .as_deref()
                    .and_then(|u| kentos_domain::Uuid::parse_str(u).ok())
                    .and_then(|u| model.slot_of(u));
                self.gis.rasters.add = None;
                self.dialog = None;
                if let Some(slot) = slot {
                    self.zoom_to(&[slot]);
                }
                self.say(
                    Level::Success,
                    format!(
                        "Raster projenin sistemine çevrildi (EPSG:{} → EPSG:{}, {}) ve eklendi: {}.",
                        output.from, output.to, output.way, output.file
                    ),
                );
                for w in warnings {
                    self.warn(w.message);
                }
            }
            CommandResult::Failed { error } | CommandResult::Conflict { error } => {
                self.raster_add_status(error.message)
            }
            other => self.raster_add_status(format!("{other:?}")),
        }
    }

    fn raster_add_status(&mut self, why: String) {
        if let Some(s) = &mut self.gis.rasters.add {
            s.status = Some(why);
        }
    }

    pub(crate) fn raster_add_view(&self) -> Element<'_, Message> {
        let Some(s) = &self.gis.rasters.add else {
            return iced::widget::text("").into();
        };
        let from = Segmented::new([From::File, From::Address], s.from, |f| msg(Event::From(f)));
        let mut body = Column::new()
            .spacing(12)
            .push(words::field("Kaynak", from, None));
        if s.from == From::Address {
            let input = kentos_ui::widget::text_field("https://…/ortofoto.tif", &s.address)
                .on_input(|t| msg(Event::Address(t)))
                .on_submit(msg(Event::ReadAddress));
            let read = button(label::body("Oku"))
                .on_press_maybe((!s.address.trim().is_empty()).then(|| msg(Event::ReadAddress)))
                .padding(kentos_ui::theme::metrics::action())
                .style(kentos_ui::style::button::secondary);
            body = body.push(words::field(
                "Adres",
                row![container(input).width(Fill), read].spacing(8),
                Some("Herkese açık HTTP ya da HTTPS adresindeki GeoTIFF (COG); yalnız gereken parçaları okunur.".to_owned()),
            ));
        }
        // Nothing chosen yet: a file to pick, or an address to read.
        let nothing = match s.from {
            From::File => s.path.as_os_str().is_empty(),
            From::Address => s.name.is_empty(),
        };
        if nothing {
            if s.from == From::File {
                body = body.push(words::summary(vec![words::text_line(
                    Line::Info,
                    "Dosya seçilmedi: Dosya seç… ile bir GeoTIFF, TIFF, PNG ya da JPEG seçin; ya da Kaynak'ta Adres'i seçip bir adres yazın.",
                )]));
            }
            if let Some(why) = &s.status {
                body = body.push(words::text_line(Line::Error, why.clone()));
            }
            return self.raster_add_frame(s, body);
        }
        let meta = match &s.read {
            None => "okunuyor…".to_owned(),
            Some(Err(_)) => "okunamadı".to_owned(),
            Some(Ok(r)) => format!(
                "{} × {} piksel, {}",
                crate::crs::grouped(f64::from(r.info.width)),
                crate::crs::grouped(f64::from(r.info.height)),
                size_words(r.bytes)
            ),
        };
        body = body.push(words::file_line(&s.name, meta));
        match &s.read {
            None => {
                body = body.push(words::summary(vec![words::text_line(
                    Line::Info,
                    if s.from == From::Address {
                        "Adresteki dosyanın başlığı okunuyor…"
                    } else {
                        "Dosyanın başlığı okunuyor…"
                    },
                )]))
            }
            Some(Err(why)) => {
                body = body.push(words::summary(vec![words::text_line(
                    Line::Error,
                    why.clone(),
                )]));
                // An address not read by ranges, or not a GeoTIFF: taken whole into a file beside the drawing.
                if s.from == From::Address && downloadable(why) {
                    let drawing = self.document.as_ref().and_then(|d| d.path.clone());
                    let place = download_place(drawing.as_deref(), &s.address);
                    let button = if s.downloading {
                        words::secondary("İndiriliyor…", None)
                    } else {
                        words::secondary("İndir ve dosya olarak ekle", Some(msg(Event::Download)))
                    };
                    body = body.push(words::field(
                        "Dosya olarak",
                        row![button].spacing(8),
                        Some(format!(
                            "Bütün dosya “{}” olarak iner (en çok {} GB) ve bağlı dosya olarak eklenir.",
                            place.display(),
                            kentos_cloud::range::DOWNLOAD_MOST >> 30
                        )),
                    ));
                    if let Some(why) = &s.status {
                        body = body.push(words::text_line(Line::Error, why.clone()));
                    }
                }
            }
            Some(Ok(r)) => {
                body = body.push(self.raster_add_facts(r));
                body = body.push(self.raster_add_rule(s, r));
                body = body.push(self.raster_add_options(s, r));
            }
        }
        if let Some(why) = &s.status {
            body = body.push(words::text_line(Line::Error, why.clone()));
        }
        self.raster_add_frame(s, body)
    }

    /// The window around `body`: Dosya seç… (a file's), Vazgeç and Ekle.
    fn raster_add_frame<'a>(
        &'a self,
        s: &'a State,
        body: Column<'a, Message>,
    ) -> Element<'a, Message> {
        let mut dialog = Dialog::new(TITLE).scroll(body);
        if s.from == From::File {
            let pick = if s.path.as_os_str().is_empty() {
                "Dosya seç…"
            } else {
                "Başka dosya…"
            };
            dialog = dialog.action(words::ghost(pick, Some(msg(Event::Another))));
        }
        overlay::blocking(
            dialog
                .action(words::secondary("Vazgeç", Some(msg(Event::Close))))
                .action(words::primary(
                    "Ekle",
                    self.raster_add_can(s).then(|| msg(Event::Run)),
                ))
                .width(640.0)
                .max_height(760.0)
                .on_close(Some(msg(Event::Close))),
        )
    }

    fn raster_add_facts<'a>(&self, r: &'a Read) -> Element<'a, Message> {
        let i = &r.info;
        let format = self
            .document
            .as_ref()
            .map_or_else(Format::default, |d| Format::of(d.settings()));
        let levels = if i.needs_pyramid {
            format!(
                "{} kat; dosyada önizleme yok: ilk açılışta önizleme piramidi bir kez hazırlanır",
                i.levels
            )
        } else if i.overviews > 0 {
            format!("{} kat; {} önizleme dosyada", i.levels, i.overviews)
        } else {
            format!("{} kat", i.levels)
        };
        let placed = match (i.placed_by.as_str(), &r.world) {
            ("geotiff", _) => "GeoTIFF etiketleri".to_owned(),
            ("vrt", _) => "Mozaiğin VRT dosyası".to_owned(),
            ("world", Some(w)) => format!("Dünya dosyası ({w})"),
            ("world", None) => "Dünya dosyası".to_owned(),
            _ => "Yok (oturtulmamış)".to_owned(),
        };
        let pixel = match i.affine {
            Some([_, a, b, _, c, d]) => format!(
                "{} × {} {}",
                format.length_bare(kentos_num::hypot(a, c)),
                format.length_bare(kentos_num::hypot(b, d)),
                format.length_unit_label()
            ),
            None => "—".to_owned(),
        };
        let system = match i.epsg {
            Some(srid) => crate::crs::title_of(srid),
            None if i.affine.is_some() => "Dosya söylemiyor".to_owned(),
            None => "—".to_owned(),
        };
        let nodata = i
            .nodata
            .map_or_else(|| "Yok".to_owned(), kentos_num::text::shortest);
        let pairs = Pairs::new()
            .push(label::caption("Bantlar"), label::body(colour_words(i)))
            .push(label::caption("Saklama"), label::body(storage_words(i)))
            .push(label::caption("Katlar"), label::body(levels))
            .push(label::caption("Konum"), label::body(placed))
            .push(label::caption("Piksel boyu"), label::body(pixel))
            .push(label::caption("Sistem"), label::body(system))
            .push(label::caption("Nodata"), label::body(nodata));
        container(pairs)
            .padding([8, 10])
            .width(Fill)
            .style(kentos_ui::style::container::bordered)
            .into()
    }

    fn raster_add_rule<'a>(&self, s: &'a State, r: &'a Read) -> Element<'a, Message> {
        let (srid, project) = self.raster_project();
        let line = match place::rule(&r.info, srid) {
            Rule::Same { .. } => words::text_line(
                Line::Ok,
                format!("Rasterin sistemi projeninkiyle aynı: {project}. Dosyanın dediği yere eklenir."),
            ),
            Rule::Other { srid: other } if s.from == From::File => words::line(
                Line::Warn,
                column![
                    label::body(format!(
                        "Rasterin sistemi ({}) projeninkinden ({project}) başka; olduğu gibi eklenmez. Projenin sistemine çevrilirse pikselleri projenin ızgarasına yeniden örneklenir, yanına <ad>-epsg<kod>.tif yazılır ve o eklenir.",
                        crate::crs::title_of(other)
                    )),
                    words::secondary("Projenin sistemine çevir ve ekle", Some(msg(Event::Reproject))),
                ]
                .spacing(6),
            ),
            Rule::Other { srid: other } => words::text_line(
                Line::Error,
                format!(
                    "Rasterin sistemi ({}) projeninkinden ({project}) başka; adresteki raster çevrilmez: İndir ile dosya olarak alıp projenin sistemine çevirin.",
                    crate::crs::title_of(other)
                ),
            ),
            Rule::Unknown => words::line(
                Line::Warn,
                column![
                    label::body("Dosya koordinat sistemini söylemiyor. Raster ancak projenin sisteminde olduğu söylenirse eklenir."),
                    words::check(
                        s.confirmed,
                        format!("Raster projenin sisteminde ({project})"),
                        Some(msg(Event::Confirm)),
                    ),
                ]
                .spacing(6),
            ),
            Rule::Unplaced => words::text_line(
                Line::Info,
                "Rasterin konumu yok: görünümün ortasına, pikseli görünümün kısa kenarının binde biri olarak oturtulmamış eklenir; Raster oturt ile kontrol noktalarından yerine oturtulur.",
            ),
        };
        words::summary(vec![line])
    }

    fn raster_add_options<'a>(&self, s: &'a State, r: &'a Read) -> Element<'a, Message> {
        let large = r.bytes > super::MOST_EMBEDDED as u64 || is_mosaic(r);
        // An address is kept as it is: read by ranges each time, never embedded (docs/adr/0207 §1).
        let keep: Element<'a, Message> = if s.from == From::Address {
            words::field(
                "Saklama",
                label::body("Adres"),
                Some(
                    "Çizim adresi tutar; raster her açılışta adresten parça parça okunur."
                        .to_owned(),
                ),
            )
        } else {
            let keep = Segmented::new_with(
                [Keep::Linked, Keep::Embedded],
                s.keep,
                |k| msg(Event::Keep(k)),
                move |k| k == Keep::Linked || !large,
            );
            let hint = if is_mosaic(r) {
                "Sanal mozaik (VRT) dosyalarını yerinde okur; bağlı kalır, dosyalarıyla birlikte taşınır.".to_owned()
            } else if large {
                format!(
                    "Dosya {}; gömülü raster en çok {} MB olabilir, bağlı kalır.",
                    size_words(r.bytes),
                    super::MOST_EMBEDDED >> 20
                )
            } else if s.keep == Keep::Embedded {
                "Dosyanın baytları projenin kitaplığına alınır; çizim dosyayla birlikte taşınır."
                    .to_owned()
            } else {
                "Çizim dosyanın yolunu tutar; dosya yerinden oynarsa raster bulunamaz.".to_owned()
            };
            words::field("Saklama", keep, Some(hint))
        };
        let name = kentos_ui::widget::text_field("Katmanın adı", &s.layer)
            .on_input(|t| msg(Event::Layer(t)))
            .on_submit(msg(Event::Run));
        row![
            container(keep).width(iced::Length::FillPortion(3)),
            container(words::field(
                "Yeni katman",
                name,
                Some("Raster kendi katmanında durur.".to_owned())
            ))
            .width(iced::Length::FillPortion(2)),
        ]
        .spacing(16)
        .into()
    }
}

#[cfg(test)]
impl State {
    /// What the window says went wrong.
    pub(crate) fn status_for_tests(&self) -> Option<&str> {
        self.status.as_deref()
    }
}
