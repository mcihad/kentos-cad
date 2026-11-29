use super::*;

/// A table name SQLite takes plainly and GeoPackage does not reserve.
pub(super) fn table_name_ok(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && name.len() <= 64
        && !lower.starts_with("gpkg_")
        && !lower.starts_with("gpkgext_")
        && !lower.starts_with("sqlite_")
        && !lower.starts_with("rtree_")
}

/// The tile table's WKT system, by its EPSG code; the file's undefined cartesian one (id −1) for 0.
fn srs_for(srid: u32) -> (i32, Option<Srs>) {
    if srid == 0 {
        return (-1, None);
    }
    let found = kentos_project::crs::system(srid).and_then(|s| {
        let core = s.transform_system()?;
        let wkt = kentos_geometry_core::crs::text::write_wkt(&s.name, &core, None)?;
        Some(Srs {
            name: s.name.clone(),
            id: srid as i32,
            organization: "EPSG".into(),
            organization_id: srid as i32,
            definition: wkt,
            description: None,
        })
    });
    let srs = found.unwrap_or(Srs {
        name: format!("EPSG:{srid}"),
        id: srid as i32,
        organization: "EPSG".into(),
        organization_id: srid as i32,
        definition: "undefined".into(),
        description: None,
    });
    (srid as i32, Some(srs))
}

/// What the tiles hold (docs/adr/0627 §2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    /// Pictures of `bands` bytes a pixel (1 grey, 2 grey and alpha, 4 RGBA), PNG or lossless WebP.
    Picture { bands: usize, webp: bool },
    /// A coverage of 16-bit integers: a stored value is the value less `offset` (0, or −32768 for a signed
    /// raster); `null` its stored null.
    Integer { offset: i32, null: Option<u16> },
    /// A coverage of 32-bit floats; `null` its null value.
    Float { null: Option<f32> },
}

impl Kind {
    fn bands(self) -> usize {
        match self {
            Kind::Picture { bands, .. } => bands,
            _ => 1,
        }
    }

    /// The tiles' format in the answer.
    fn format(self) -> &'static str {
        match self {
            Kind::Picture { webp: true, .. } => "webp",
            Kind::Float { .. } => "tiff",
            _ => "png",
        }
    }

    fn coverage(self) -> Option<GpkgCoverage> {
        match self {
            Kind::Picture { .. } => None,
            Kind::Integer { offset, null } => Some(GpkgCoverage {
                datatype: "integer".into(),
                scale: 1.0,
                offset: f64::from(offset),
                data_null: null.map(f64::from),
                uom: None,
            }),
            Kind::Float { null } => Some(GpkgCoverage {
                datatype: "float".into(),
                scale: 1.0,
                offset: 0.0,
                data_null: null.map(f64::from),
                uom: None,
            }),
        }
    }
}

struct Prepared {
    path: PathBuf,
    table: String,
    mode: GpkgTilesMode,
    identifier: Option<String>,
    raster: RasterFields,
    srid: u32,
    kind: Kind,
    levels: Vec<Level>,
    set: NewTileSet,
    source: raster_files::Opened,
    /// The source's bands (a picture's; 1 for a coverage) and its nodata.
    source_bands: usize,
    nodata: Option<f64>,
    warnings: Vec<CommandWarning>,
}

fn zooms_of(levels: &[Level], a: f64, b: f64) -> Vec<TileMatrix> {
    let top = levels.len() as i64 - 1;
    let side = i64::from(GPKG_TILE_SIDE);
    let mut out: Vec<TileMatrix> = levels
        .iter()
        .enumerate()
        .map(|(j, l)| TileMatrix {
            zoom: top - j as i64,
            matrix_width: i64::from(l.matrix),
            matrix_height: i64::from(l.matrix),
            tile_width: side,
            tile_height: side,
            pixel_x_size: a * kentos_num::powi(2f64, j as i32),
            pixel_y_size: b * kentos_num::powi(2f64, j as i32),
        })
        .collect();
    out.reverse();
    out
}

/// The raster's source opened for its pixels: its file, its library asset, or the tile table it shows.
fn open_source(
    doc: &Document,
    f: &RasterFields,
    drawing: Option<&str>,
) -> Result<raster_files::Opened, Stop> {
    if let Some(id) = &f.asset {
        return match crate::rasters_georef::asset_bytes(doc, id) {
            Some(b) => raster_files::open(Bytes::Memory(b)).map_err(|e| {
                refuse(
                    codes::IMPORT_UNREADABLE,
                    format!("Rasterin kaynağı okunamadı: {e}"),
                    "uid",
                )
            }),
            None => Err(refuse(
                codes::UNKNOWN_ASSET,
                format!(
                    "Rasterin kaynağı “{id}” projenin kitaplığında yok: silinmiş ya da başka bir çizimin olabilir."
                ),
                "uid",
            )),
        };
    }
    let file = f.file.as_deref().unwrap_or_default();
    let found = find(file, None, drawing, &doc.settings().xref_paths);
    let Some(at) = found.at else {
        return Err(refuse(
            codes::FILE_NOT_FOUND,
            format!(
                "Rasterin kaynağı {} bulunamadı. Bakılan yerler: {}.",
                file_name(file),
                found.tried.join(", ")
            ),
            "uid",
        ));
    };
    let opened = if f.tiles.is_some() {
        raster_files::open_tiles(&at, f)
    } else {
        Bytes::file(&at).and_then(raster_files::open)
    };
    opened.map_err(|e| {
        refuse(
            codes::IMPORT_UNREADABLE,
            format!("Rasterin kaynağı okunamadı: {e}"),
            "uid",
        )
    })
}

fn check(doc: &Document, input: &RastersGpkgWrite) -> Result<Prepared, Stop> {
    if !checks::is_uid_text(&input.uid) {
        return Err(refuse(
            codes::INVALID_UID,
            format!(
                "“{}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir.",
                input.uid
            ),
            "uid",
        ));
    }
    let found = Uuid::parse_str(&input.uid)
        .ok()
        .and_then(|u| doc.slot_of(u))
        .and_then(|slot| doc.get(slot));
    let Some(entity) = found else {
        return Err(refuse(
            codes::ENTITY_NOT_FOUND,
            format!(
                "“{}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir.",
                input.uid
            ),
            "uid",
        ));
    };
    let Entity::Raster(r) = entity else {
        return Err(refuse(
            codes::NOT_A_RASTER,
            "Verilen nesne bir raster değil; yalnız raster karo olarak yazılır.".into(),
            "uid",
        ));
    };
    let drawing = input.drawing.as_deref();
    let path = given_path(&input.path, drawing, "path")?;
    if !has_extension(&path, "gpkg") {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "“{}” bir .gpkg dosyası değil; karolar GeoPackage olarak yazılır.",
                file_name(&input.path)
            ),
            "path",
        ));
    }
    if !path.parent().is_some_and(Path::is_dir) {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "“{}” klasörü yok; GeoPackage var olan bir klasöre yazılır.",
                path.parent().unwrap_or(Path::new("")).display()
            ),
            "path",
        ));
    }
    let table = input.table.clone().unwrap_or_else(|| "tiles".into());
    if !table_name_ok(&table) {
        return Err(refuse(
            codes::INVALID_TABLE_NAME,
            format!(
                "“{table}” tablo adı olmaz: harf ya da alt çizgiyle başlamalı, yalnız harf, rakam ve alt çizgi içermeli, 64 karakteri geçmemeli ve gpkg_, sqlite_ ya da rtree_ ile başlamamalı."
            ),
            "table",
        ));
    }
    let f = &r.raster;
    let unsupported = |why: &str| {
        refuse(
            codes::RASTER_UNSUPPORTED,
            format!("Raster karo olarak yazılamaz: {why}."),
            "uid",
        )
    };
    if f.dataset.is_some() {
        return Err(unsupported("veri seti (NetCDF, mesh) gösteriyor"));
    }
    if f.asset.is_none() && f.file.is_none() {
        return Err(unsupported(
            "kaynağı bir adres; dosyasını indirip bağlayın ya da gömün",
        ));
    }
    let coverage = f.sample != RasterSample::U8;
    if coverage && f.bands != 1 {
        return Err(unsupported(&format!(
            "{} bantlı ve 8 bitten fazla (yükseklik karosu tek bantlıdır)",
            f.bands
        )));
    }
    if f.sample == RasterSample::I8 {
        return Err(unsupported("8 bitlik işaretli"));
    }
    if !(1..=4).contains(&f.bands) {
        return Err(unsupported(&format!("{} bantlı", f.bands)));
    }
    let webp = input.format == Some(GpkgTileFormat::Webp);
    if coverage && webp {
        return Err(refuse(
            codes::TILE_FORMAT_UNSUPPORTED,
            "Yükseklik (kapsam) karoları WebP yazılmaz: 16 bitlik PNG ya da 32 bitlik TIFF olur; format'ı vermeyin."
                .into(),
            "format",
        ));
    }
    let [x0, a, b, y0, c, d] = f.affine;
    if !(b == 0.0 && c == 0.0 && a > 0.0 && d < 0.0) {
        return Err(refuse(
            codes::RASTER_NOT_NORTH_UP,
            "Raster dönük ya da kuzeyi yukarıda değil; karo ızgarası yatay ve düşey olduğu için önce Raster oturt ile yeniden örnekleyin.".into(),
            "uid",
        ));
    }
    // The finest strip: 256 rows of the tile grid, every band.
    let lv = levels(f.width, f.height);
    let bytes_per = if coverage {
        if f.sample == RasterSample::U16 || f.sample == RasterSample::I16 {
            2
        } else {
            4
        }
    } else {
        4
    };
    let strip = u64::from(lv[0].tiles_x)
        * u64::from(GPKG_TILE_SIDE)
        * u64::from(GPKG_TILE_SIDE)
        * bytes_per;
    if strip > GPKG_STRIP_MOST_BYTES {
        return Err(refuse(
            codes::GPKG_TILES_TOO_LARGE,
            format!(
                "Raster {} piksel genişliğinde; karolar 256 satırlık şeritlerle yazılır ve bir şerit en çok 256 MB olur. Rasteri bölün ya da daha kaba yeniden örnekleyin.",
                f.width
            ),
            "uid",
        ));
    }
    let source = open_source(doc, f, drawing)?;
    let info = &source.reader.info;
    if info.width != f.width || info.height != f.height {
        return Err(refuse(
            codes::IMPORT_UNREADABLE,
            format!(
                "Rasterin kaynağı {} × {} piksel, kayıttaki {} × {}; kaynak değişmiş. Rasteri yeniden ekleyin.",
                info.width, info.height, f.width, f.height
            ),
            "uid",
        ));
    }
    if source.reader.palette.is_some() {
        return Err(unsupported("paletli (önce RGB'ye çevirin)"));
    }
    if info.sample != f.sample || info.bands != f.bands {
        return Err(unsupported(
            "kaynağının bantları ya da veri türü kayıttakinden başka",
        ));
    }
    let nodata = info.nodata;
    let kind = if coverage {
        match (f.sample, nodata) {
            (RasterSample::U16, nd) => Kind::Integer {
                offset: 0,
                null: nd
                    .filter(|n| n.fract() == 0.0 && (0.0..=65535.0).contains(n))
                    .map(|n| n as u16),
            },
            (RasterSample::I16, None) => Kind::Integer {
                offset: -32768,
                null: None,
            },
            (_, nd) => Kind::Float {
                null: nd.map(|n| n as f32),
            },
        }
    } else {
        let bands = match (info.bands, info.alpha) {
            (1, _) => 1,
            (2, true) => 2,
            (3, _) | (4, true) => 4,
            (2, false) => return Err(unsupported("2 bantlı ve alfasız")),
            _ => {
                return Err(unsupported(
                    "4 bantlı ve alfasız (renkli ama alfa bandı değil)",
                ));
            }
        };
        Kind::Picture { bands, webp }
    };
    let source_bands = info.bands as usize;
    // The file.
    let mode = input.mode;
    match mode {
        GpkgTilesMode::New => {
            if path.exists() && input.overwrite != Some(true) {
                return Err(refuse(
                    codes::FILE_EXISTS,
                    format!(
                        "{} var; üzerine yazmak için overwrite verin ya da mode add ile tabloyu içine ekleyin.",
                        path.display()
                    ),
                    "path",
                ));
            }
        }
        GpkgTilesMode::Add => {
            if !path.is_file() {
                return Err(refuse(
                    codes::FILE_NOT_FOUND,
                    format!(
                        "{} bulunamadı; mode add var olan bir GeoPackage'a ekler.",
                        path.display()
                    ),
                    "path",
                ));
            }
            let gp = GeoPackage::open(&path, false).map_err(|e| {
                refuse(
                    codes::IMPORT_UNREADABLE,
                    format!(
                        "{} GeoPackage olarak okunamadı: {e}",
                        file_name(&input.path)
                    ),
                    "path",
                )
            })?;
            let there = gp.table_exists(&table).map_err(|e| {
                refuse(
                    codes::IMPORT_UNREADABLE,
                    format!("{} okunamadı: {e}", file_name(&input.path)),
                    "path",
                )
            })?;
            if there {
                return Err(refuse(
                    codes::TABLE_EXISTS,
                    format!(
                        "Dosyada “{table}” adlı tablo var; başka bir ad verin. Dosyaya dokunulmadı."
                    ),
                    "table",
                ));
            }
        }
    }
    let mut warnings = Vec::new();
    if nodata.is_some() && matches!(kind, Kind::Picture { .. }) {
        warnings.push(CommandWarning {
            code: codes::NODATA_LOST.into(),
            message: "Rasterin nodata değeri karolara yazılamaz (GeoPackage karoları alfa taşır); değer olduğu gibi piksel sayıldı.".into(),
            path: Some("uid".into()),
        });
    }
    if let (Kind::Integer { null: None, .. }, Some(n)) = (kind, nodata) {
        warnings.push(CommandWarning {
            code: codes::NODATA_LOST.into(),
            message: format!(
                "Rasterin nodata değeri ({n}) 16 bitlik karonun değeri olamaz; boş değer yazılmadı."
            ),
            path: Some("uid".into()),
        });
    }
    let matrices = zooms_of(&lv, a, -d);
    let top = lv.len() as i64 - 1;
    let span = f64::from(GPKG_TILE_SIDE) * kentos_num::powi(2f64, top as i32);
    let (srs_id, _) = srs_for(f.srid);
    let set = NewTileSet {
        name: table.clone(),
        identifier: input.identifier.clone(),
        description: None,
        srs_id,
        bounds: [x0, y0 - span * -d, x0 + span * a, y0],
        data_bounds: [
            x0,
            y0 + f64::from(f.height) * d,
            x0 + f64::from(f.width) * a,
            y0,
        ],
        matrices,
        coverage: kind.coverage().map(|c| NewCoverage {
            datatype: c.datatype,
            scale: c.scale,
            offset: c.offset,
            data_null: c.data_null,
            uom: None,
        }),
        webp: matches!(kind, Kind::Picture { webp: true, .. }),
    };
    Ok(Prepared {
        path,
        table,
        mode,
        identifier: input.identifier.clone(),
        raster: *f.clone(),
        srid: f.srid,
        kind,
        levels: lv,
        set,
        source,
        source_bands,
        nodata,
        warnings,
    })
}

fn zooms_out(p: &Prepared) -> Vec<GpkgTileZoom> {
    // Coarsest first, as the matrices are; the levels are finest first.
    p.set
        .matrices
        .iter()
        .zip(p.levels.iter().rev())
        .map(|(m, l)| {
            zoom_info(
                m,
                u64::from(l.tiles_x) * u64::from(l.tiles_y),
                vec![p.kind.format()],
            )
        })
        .collect()
}

fn answer(p: &Prepared, revision: String, bytes: u64) -> RastersGpkgWritten {
    RastersGpkgWritten {
        path: p.path.display().to_string(),
        table: p.table.clone(),
        mode: p.mode,
        srid: p.srid,
        bands: p.kind.bands() as u32,
        coverage: p.kind.coverage(),
        bounds: p.set.bounds,
        data_bounds: p.set.data_bounds,
        zooms: zooms_out(p),
        tiles: p
            .levels
            .iter()
            .map(|l| u64::from(l.tiles_x) * u64::from(l.tiles_y))
            .sum(),
        bytes,
        revision,
    }
}

pub fn validate(cx: &ExecutionContext<'_>, input: &RastersGpkgWrite) -> CommandResult<()> {
    match check(cx.doc, input) {
        Ok(p) => CommandResult::Completed {
            output: (),
            warnings: p.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// What execute would write; writes nothing (the file's size is not known before: 0).
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &RastersGpkgWrite,
) -> CommandResult<RastersGpkgWritten> {
    match check(cx.doc, input) {
        Ok(p) => {
            let out = answer(&p, cx.doc.revision().to_string(), 0);
            CommandResult::Completed {
                output: out,
                warnings: p.warnings,
            }
        }
        Err(stop) => stop.into(),
    }
}

/// A level's strip of samples: 256 rows of its tile grid, bands interleaved.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Buf {
    U8(Vec<u8>),
    U16(Vec<u16>),
    F32(Vec<f32>),
}

/// The pyramid built strip by strip (docs/adr/0627 §4): each level holds one strip of 256 rows of its tile grid;
/// a finer strip halved fills half of the coarser one, which is cut into tiles when both halves are in (or its
/// finer level ended). Tiles are given finest first within a strip, a coarser strip's after the strip that ends it.
pub(super) struct Pyramid<'a> {
    levels: Vec<Level>,
    zooms: Vec<i64>,
    kind: Kind,
    strips: Vec<Buf>,
    /// Each level's strip: the tile row it holds, and its halves filled (finer levels' strips halved into it).
    rows: Vec<u32>,
    halves: Vec<u8>,
    /// The next source row (of level 0's tile grid) to read.
    next: u32,
    made: std::collections::VecDeque<NewTile>,
    read: &'a mut dyn FnMut(u32, u32) -> Result<Buf, String>,
    fill: f64,
    done: bool,
}

impl<'a> Pyramid<'a> {
    pub(super) fn new(
        levels: Vec<Level>,
        zooms: Vec<i64>,
        kind: Kind,
        read: &'a mut dyn FnMut(u32, u32) -> Result<Buf, String>,
    ) -> Pyramid<'a> {
        let fill = match kind {
            Kind::Picture { .. } => 0.0,
            Kind::Integer { offset, null } => null.map_or(f64::from(-offset), f64::from),
            Kind::Float { null } => null.map_or(0.0, f64::from),
        };
        let strips = levels
            .iter()
            .map(|l| blank(kind, l.tiles_x as usize * GPKG_TILE_SIDE as usize, fill))
            .collect();
        let n = levels.len();
        Pyramid {
            levels,
            zooms,
            kind,
            strips,
            rows: vec![0; n],
            halves: vec![0; n],
            next: 0,
            made: std::collections::VecDeque::new(),
            read,
            fill,
            done: false,
        }
    }

    pub(super) fn next(&mut self) -> Result<Option<NewTile>, String> {
        loop {
            if let Some(t) = self.made.pop_front() {
                return Ok(Some(t));
            }
            if self.done {
                return Ok(None);
            }
            if self.next < self.levels[0].tiles_y {
                let row = self.next;
                self.next += 1;
                let rows = GPKG_TILE_SIDE.min(self.levels[0].height - row * GPKG_TILE_SIDE);
                self.strips[0] = (self.read)(row, rows)?;
                self.rows[0] = row;
                // Halved into the coarser strip before it is cut (cutting blanks it).
                self.push_down(0, row + 1 == self.levels[0].tiles_y)?;
                self.cut(0)?;
            } else {
                // Level 0 ended: every coarser strip with a half in is cut.
                for k in 1..self.levels.len() {
                    if self.halves[k] > 0 {
                        self.push_down(k, true)?;
                        self.cut(k)?;
                    }
                }
                self.done = true;
            }
        }
    }

    /// Level `k`'s strip halved into half of level `k + 1`'s; that one cut when both halves are in or `last`.
    fn push_down(&mut self, k: usize, last: bool) -> Result<(), String> {
        if k + 1 >= self.levels.len() {
            return Ok(());
        }
        let half = (self.rows[k] % 2) as usize;
        let from = self.levels[k];
        let to = self.levels[k + 1];
        let fw = from.tiles_x as usize * GPKG_TILE_SIDE as usize;
        let tw = to.tiles_x as usize * GPKG_TILE_SIDE as usize;
        let base_row = self.rows[k] as usize * GPKG_TILE_SIDE as usize;
        let (lower, upper) = self.strips.split_at_mut(k + 1);
        halve_into(
            self.kind,
            &lower[k],
            fw,
            (from.width as usize, from.height as usize),
            base_row,
            &mut upper[0],
            tw,
            half * GPKG_TILE_SIDE as usize / 2,
            self.fill,
        );
        self.rows[k + 1] = self.rows[k] / 2;
        self.halves[k + 1] += 1;
        if half == 1 || last {
            let ended = last && self.rows[k + 1] + 1 == to.tiles_y;
            self.push_down(k + 1, ended)?;
            self.cut(k + 1)?;
        }
        Ok(())
    }

    /// Level `k`'s strip cut into its row of tiles; the strip blanked for the next row.
    fn cut(&mut self, k: usize) -> Result<(), String> {
        let l = self.levels[k];
        let side = GPKG_TILE_SIDE as usize;
        let w = l.tiles_x as usize * side;
        let b = self.kind.bands();
        let row = self.rows[k];
        for column in 0..l.tiles_x {
            let x0 = column as usize * side;
            let (data, stats) = match &self.strips[k] {
                Buf::U8(v) => {
                    let mut t = Vec::with_capacity(side * side * b);
                    for y in 0..side {
                        let s = (y * w + x0) * b;
                        t.extend_from_slice(&v[s..s + side * b]);
                    }
                    let data = match self.kind {
                        Kind::Picture { webp: true, .. } => {
                            webp::encode_lossless(GPKG_TILE_SIDE, GPKG_TILE_SIDE, b as u32, &t)
                        }
                        _ => png::encode(GPKG_TILE_SIDE, GPKG_TILE_SIDE, b as u32, &t, LEVEL),
                    }
                    .map_err(|e| e.0)?;
                    (data, None)
                }
                Buf::U16(v) => {
                    let mut t = Vec::with_capacity(side * side);
                    for y in 0..side {
                        let s = y * w + x0;
                        t.extend_from_slice(&v[s..s + side]);
                    }
                    let Kind::Integer { offset, null } = self.kind else {
                        return Err("karonun türü uymuyor".into());
                    };
                    let stats = tile_stats(
                        t.iter()
                            .enumerate()
                            .filter_map(|(i, &s)| inside(l, row, column, i).then_some(s))
                            .filter(|&s| Some(s) != null)
                            .map(|s| f64::from(i32::from(s) + offset)),
                    );
                    (
                        png::encode16(GPKG_TILE_SIDE, GPKG_TILE_SIDE, &t, LEVEL)
                            .map_err(|e| e.0)?,
                        Some(stats),
                    )
                }
                Buf::F32(v) => {
                    let mut t = Vec::with_capacity(side * side);
                    for y in 0..side {
                        let s = y * w + x0;
                        t.extend_from_slice(&v[s..s + side]);
                    }
                    let Kind::Float { null } = self.kind else {
                        return Err("karonun türü uymuyor".into());
                    };
                    let stats = tile_stats(
                        t.iter()
                            .enumerate()
                            .filter_map(|(i, &s)| inside(l, row, column, i).then_some(s))
                            .filter(|&s| !s.is_nan() && Some(s) != null)
                            .map(f64::from),
                    );
                    (
                        tile_core::float_tiff(GPKG_TILE_SIDE, GPKG_TILE_SIDE, &t)
                            .map_err(|e| e.0)?,
                        Some(stats),
                    )
                }
            };
            self.made.push_back(NewTile {
                zoom: self.zooms[k],
                column: i64::from(column),
                row: i64::from(row),
                data,
                stats,
            });
        }
        self.strips[k] = blank(self.kind, w, self.fill);
        self.halves[k] = 0;
        Ok(())
    }
}

/// Whether sample `i` of tile (`column`, `row`) of level `l` lies in the level's image.
fn inside(l: Level, row: u32, column: u32, i: usize) -> bool {
    let side = GPKG_TILE_SIDE as usize;
    let x = column as usize * side + i % side;
    let y = row as usize * side + i / side;
    x < l.width as usize && y < l.height as usize
}

/// A coverage tile's values' least, greatest, mean and (population) standard deviation; none without values.
fn tile_stats(values: impl Iterator<Item = f64>) -> TileStats {
    let v: Vec<f64> = values.collect();
    if v.is_empty() {
        return TileStats::default();
    }
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
    TileStats {
        min: v.iter().copied().reduce(f64::min),
        max: v.iter().copied().reduce(f64::max),
        mean: Some(mean),
        std_dev: Some(var.sqrt()),
    }
}

/// A strip of `width` samples a row, 256 rows, every sample `fill`.
fn blank(kind: Kind, width: usize, fill: f64) -> Buf {
    let n = width * GPKG_TILE_SIDE as usize * kind.bands();
    match kind {
        Kind::Picture { .. } => Buf::U8(vec![0; n]),
        Kind::Integer { .. } => Buf::U16(vec![fill as u16; n]),
        Kind::Float { .. } => Buf::F32(vec![fill as f32; n]),
    }
}

/// A finer strip (`fw` samples a row; level image `image`; its first row `base_row` of the level) halved into the
/// coarser strip `to` (`tw` a row) from its row `at`, 128 rows. Pictures: `(a + b + c + d + 2) / 4`, samples past
/// the finer canvas 0. A coverage: the mean of the children in the finer image and not null (an integer one
/// rounded half up), `fill` (its null, or 0) where none is.
#[allow(clippy::too_many_arguments)]
fn halve_into(
    kind: Kind,
    from: &Buf,
    fw: usize,
    image: (usize, usize),
    base_row: usize,
    to: &mut Buf,
    tw: usize,
    at: usize,
    fill: f64,
) {
    let half = GPKG_TILE_SIDE as usize / 2;
    match (from, to) {
        (Buf::U8(f), Buf::U8(t)) => {
            let b = kind.bands();
            for v in 0..half {
                for u in 0..tw {
                    for k in 0..b {
                        let get = |x: usize, y: usize| {
                            if x < fw {
                                u32::from(f[(y * fw + x) * b + k])
                            } else {
                                0
                            }
                        };
                        let sum = get(2 * u, 2 * v)
                            + get(2 * u + 1, 2 * v)
                            + get(2 * u, 2 * v + 1)
                            + get(2 * u + 1, 2 * v + 1);
                        t[((at + v) * tw + u) * b + k] = ((sum + 2) / 4) as u8;
                    }
                }
            }
        }
        (Buf::U16(f), Buf::U16(t)) => {
            let Kind::Integer { null, .. } = kind else {
                return;
            };
            for v in 0..half {
                for u in 0..tw {
                    let (mut sum, mut n) = (0u64, 0u64);
                    for (x, y) in [
                        (2 * u, 2 * v),
                        (2 * u + 1, 2 * v),
                        (2 * u, 2 * v + 1),
                        (2 * u + 1, 2 * v + 1),
                    ] {
                        if x < image.0 && base_row + y < image.1 {
                            let s = f[y * fw + x];
                            if Some(s) != null {
                                sum += u64::from(s);
                                n += 1;
                            }
                        }
                    }
                    t[(at + v) * tw + u] = if n == 0 {
                        fill as u16
                    } else {
                        ((2 * sum + n) / (2 * n)) as u16
                    };
                }
            }
        }
        (Buf::F32(f), Buf::F32(t)) => {
            let Kind::Float { null } = kind else {
                return;
            };
            for v in 0..half {
                for u in 0..tw {
                    let (mut sum, mut n, mut nan) = (0f64, 0u32, false);
                    for (x, y) in [
                        (2 * u, 2 * v),
                        (2 * u + 1, 2 * v),
                        (2 * u, 2 * v + 1),
                        (2 * u + 1, 2 * v + 1),
                    ] {
                        if x < image.0 && base_row + y < image.1 {
                            let s = f[y * fw + x];
                            if s.is_nan() {
                                nan = true;
                            } else if Some(s) != null {
                                sum += f64::from(s);
                                n += 1;
                            }
                        }
                    }
                    t[(at + v) * tw + u] = if n > 0 {
                        (sum / f64::from(n)) as f32
                    } else if nan && null.is_none() {
                        f32::NAN
                    } else {
                        fill as f32
                    };
                }
            }
        }
        _ => {}
    }
}

/// Level 0's strip of tile row `row` (`rows` of the raster's rows from `row · 256`): the raster's samples in the
/// tile bands, the grid's padding 0 (a coverage's: its null, or 0).
fn read_strip(p: &mut Prepared, row: u32, rows: u32, rounded: &mut bool) -> Result<Buf, String> {
    let width = p.raster.width;
    let l = p.levels[0];
    let side = GPKG_TILE_SIDE as usize;
    let cw = l.tiles_x as usize * side;
    let y0 = i64::from(row * GPKG_TILE_SIDE);
    let region = p
        .source
        .region(0, y0, width, rows)
        .map_err(|e| format!("Rasterin kaynağı okunamadı: {e}"))?
        .ok_or("Rasterin pikselleri okunamadı.")?;
    let fill = match p.kind {
        Kind::Picture { .. } => 0.0,
        Kind::Integer { offset, null } => null.map_or(f64::from(-offset), f64::from),
        Kind::Float { null } => null.map_or(0.0, f64::from),
    };
    let mut out = blank(p.kind, cw, fill);
    let sb = p.source_bands;
    let nodata = p.nodata;
    match (&mut out, p.kind) {
        (Buf::U8(o), Kind::Picture { bands: nb, .. }) => {
            let Samples::U8(src) = &region.samples else {
                return Err("Raster karo olarak yazılamaz: 8 bitlik değil.".into());
            };
            for y in 0..rows as usize {
                for x in 0..width as usize {
                    let s = (y * width as usize + x) * sb;
                    let d = (y * cw + x) * nb;
                    o[d..d + sb].copy_from_slice(&src[s..s + sb]);
                    if nb == sb + 1 {
                        o[d + sb] = 255;
                    }
                }
            }
        }
        (Buf::U16(o), Kind::Integer { offset, null }) => {
            for y in 0..rows as usize {
                for x in 0..width as usize {
                    let v = region.samples.get(y * width as usize + x);
                    o[y * cw + x] = match (nodata, null) {
                        (Some(nd), Some(n)) if v == nd => n,
                        _ => (v as i64 - i64::from(offset)).clamp(0, 65535) as u16,
                    };
                }
            }
        }
        (Buf::F32(o), Kind::Float { null }) => {
            for y in 0..rows as usize {
                for x in 0..width as usize {
                    let v = region.samples.get(y * width as usize + x);
                    o[y * cw + x] = match (nodata, null) {
                        (Some(nd), Some(n)) if v == nd => n,
                        _ => {
                            let s = v as f32;
                            if v.is_finite() && f64::from(s) != v {
                                *rounded = true;
                            }
                            s
                        }
                    };
                }
            }
        }
        _ => return Err("karonun türü uymuyor".into()),
    }
    Ok(out)
}

/// The file made whole beside its place, read back, then put there (mode `new`); or the table added in one
/// transaction (mode `add`). Its size, and whether a coverage's value was rounded.
fn write_file(p: &mut Prepared, overwrite: bool) -> Result<(u64, bool), String> {
    let (_, srs) = srs_for(p.srid);
    let levels = p.levels.clone();
    let zooms: Vec<i64> = p.set.matrices.iter().rev().map(|m| m.zoom).collect();
    let kind = p.kind;
    let expected: u64 = levels
        .iter()
        .map(|l| u64::from(l.tiles_x) * u64::from(l.tiles_y))
        .sum();
    let mut set = p.set.clone();
    set.identifier = p.identifier.clone();
    let table = p.table.clone();
    let target = p.path.clone();
    let mode = p.mode;
    let mut rounded = false;
    let mut read = |row: u32, rows: u32| read_strip(p, row, rows, &mut rounded);
    let mut pyramid = Pyramid::new(levels, zooms, kind, &mut read);
    let verify = |path: &Path| -> Result<(), String> {
        let gp = GeoPackage::open(path, false).map_err(|e| e.0)?;
        let sets = gp.tile_sets().map_err(|e| e.0)?;
        let back = sets
            .iter()
            .find(|s| s.name == table)
            .ok_or("yazılan tablo geri okunamadı")?;
        if back.matrices != set.matrices || back.bounds != set.bounds {
            return Err("yazılan karo matrisleri geri okununca aynı çıkmadı".into());
        }
        let mut n = 0u64;
        for m in &back.matrices {
            n += gp.tile_census(&table, m.zoom).map_err(|e| e.0)?.0;
        }
        if n != expected {
            return Err(format!("{expected} karo yazıldı, {n} karo okundu"));
        }
        Ok(())
    };
    let size = match mode {
        GpkgTilesMode::New => {
            let tmp = beside(&target);
            let _ = std::fs::remove_file(&tmp);
            let done = (|| -> Result<u64, String> {
                let mut gp = GeoPackage::create(&tmp).map_err(|e| e.0)?;
                if let Some(s) = &srs {
                    gp.add_srs(s).map_err(|e| e.0)?;
                }
                let n = gp
                    .write_tile_set(&set, &mut || {
                        pyramid.next().map_err(kentos_geopackage::Error)
                    })
                    .map_err(|e| e.0)?;
                gp.close().map_err(|e| e.0)?;
                if n != expected {
                    return Err(format!("{expected} karo beklenirken {n} karo yazıldı"));
                }
                verify(&tmp)?;
                if target.exists() && !overwrite {
                    return Err(format!("{} var", target.display()));
                }
                let size = std::fs::metadata(&tmp).map_err(|e| e.to_string())?.len();
                std::fs::rename(&tmp, &target)
                    .map_err(|e| format!("{} yerine konamadı: {e}", target.display()))?;
                Ok(size)
            })();
            if done.is_err() {
                let _ = std::fs::remove_file(&tmp);
                let _ = std::fs::remove_file(format!("{}-journal", tmp.display()));
            }
            done?
        }
        GpkgTilesMode::Add => {
            let mut gp = GeoPackage::open(&target, true).map_err(|e| e.0)?;
            if let Some(s) = &srs {
                gp.add_srs(s).map_err(|e| e.0)?;
            }
            let n = gp
                .write_tile_set(&set, &mut || {
                    pyramid.next().map_err(kentos_geopackage::Error)
                })
                .map_err(|e| e.0)?;
            gp.close().map_err(|e| e.0)?;
            if n != expected {
                return Err(format!("{expected} karo beklenirken {n} karo yazıldı"));
            }
            verify(&target)?;
            std::fs::metadata(&target).map_err(|e| e.to_string())?.len()
        }
    };
    drop(pyramid);
    Ok((size, rounded))
}

/// Writes the tile table; the drawing is not changed.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: RastersGpkgWrite,
) -> CommandResult<RastersGpkgWritten> {
    let mut p = match check(cx.doc, &input) {
        Ok(p) => p,
        Err(stop) => return stop.into(),
    };
    match write_file(&mut p, input.overwrite == Some(true)) {
        Ok((bytes, rounded)) => {
            let out = answer(&p, cx.doc.revision().to_string(), bytes);
            let mut warnings = p.warnings;
            if rounded {
                warnings.push(CommandWarning {
                    code: codes::PRECISION_LOST.into(),
                    message: "Rasterin bazı değerleri 32 bitlik kayan noktalı karoya yuvarlanarak yazıldı (karolar 32 bitlik TIFF'tir).".into(),
                    path: Some("uid".into()),
                });
            }
            CommandResult::Completed {
                output: out,
                warnings,
            }
        }
        Err(why) => refuse(
            codes::FILE_UNWRITABLE,
            format!("GeoPackage yazılamadı: {why}. Dosya olduğu gibi kaldı."),
            "path",
        )
        .into(),
    }
}
