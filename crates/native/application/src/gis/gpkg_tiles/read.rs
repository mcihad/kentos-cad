use super::*;

/// What a run found and made: the answer, the raster entity to add, and what a GeoTIFF is read from.
struct Planned {
    out: RastersGpkgReadDone,
    raster: Option<Entity>,
    writing: Option<Writing>,
    warnings: Vec<CommandWarning>,
}

/// A GeoTIFF to read and write: the GeoPackage and its table, the zoom, the window, the content, where it goes.
struct Writing {
    source: PathBuf,
    table: String,
    coverage: bool,
    zoom: Zoom,
    window: Window,
    content: Content,
    affine: [f64; 6],
    srid: u32,
    target: PathBuf,
}

fn check(doc: &Document, input: &RastersGpkgRead) -> Result<Planned, Stop> {
    let drawing = input.drawing.as_deref();
    let path = given_path(&input.path, drawing, "path")?;
    let target = match &input.output {
        Some(text) => {
            let t = given_path(text, drawing, "output")?;
            if !has_extension(&t, "tif") && !has_extension(&t, "tiff") {
                return Err(refuse(
                    codes::INVALID_FILE_PATH,
                    format!(
                        "“{}” bir .tif dosyası değil; raster GeoTIFF olarak yazılır.",
                        file_name(text)
                    ),
                    "output",
                ));
            }
            if !t.parent().is_some_and(Path::is_dir) {
                return Err(refuse(
                    codes::INVALID_FILE_PATH,
                    format!(
                        "“{}” klasörü yok; raster var olan bir klasöre yazılır.",
                        t.parent().unwrap_or(Path::new("")).display()
                    ),
                    "output",
                ));
            }
            Some(t)
        }
        None => None,
    };
    let link = input.link == Some(true);
    if link && (target.is_some() || input.layer.is_none()) {
        return Err(refuse(
            codes::LINK_UNUSABLE,
            if target.is_some() {
                "Bağlı okuma (link) GeoTIFF yazmaz: karolar dosyadan okunur; output'u vermeyin."
                    .into()
            } else {
                "Bağlı okuma (link) rasteri bir katmana ekler; layer'ı verin.".into()
            },
            "link",
        ));
    }
    if input.layer.is_some() && target.is_none() && !link {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            "layer verildi ama output yok; rasteri eklemek için yazılacak GeoTIFF'in yolunu (output) verin ya da tabloya bağlı ekleyin (link).".into(),
            "output",
        ));
    }
    if !path.is_file() {
        return Err(refuse(
            codes::FILE_NOT_FOUND,
            format!(
                "{} bulunamadı; GeoPackage'ın yolunu denetleyin.",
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
    let unreadable = |why: String| {
        refuse(
            codes::IMPORT_UNREADABLE,
            format!("{} okunamadı: {why}", file_name(&input.path)),
            "path",
        )
    };
    let sets = gp.tile_sets().map_err(|e| unreadable(e.0))?;
    if sets.is_empty() {
        return Err(refuse(
            codes::NO_TILE_TABLE,
            format!(
                "{} dosyasında karo (raster) tablosu yok; GeoPackage'ın yalnız vektör ve öznitelik tabloları var.",
                file_name(&input.path)
            ),
            "path",
        ));
    }
    let tables = sets
        .iter()
        .map(|s| describe_set(&gp, s))
        .collect::<Result<Vec<_>, _>>()
        .map_err(unreadable)?;
    let set = match &input.table {
        Some(name) => sets.iter().find(|s| s.name == *name).ok_or_else(|| {
            refuse(
                codes::TABLE_NOT_FOUND,
                format!(
                    "“{name}” dosyada bir karo tablosu değil; karo tabloları: {}.",
                    sets.iter()
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "table",
            )
        })?,
        None if sets.len() == 1 => &sets[0],
        None => {
            return Err(refuse(
                codes::TABLE_NOT_FOUND,
                format!(
                    "Dosyada {} karo tablosu var; table ile birini seçin: {}.",
                    sets.len(),
                    sets.iter()
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "table",
            ));
        }
    };
    let table_srid = tables
        .iter()
        .find(|t| t.table == set.name)
        .and_then(|t| t.srid);
    let zoom = match input.zoom {
        Some(z) => i64::from(z),
        None => set.matrices.last().map_or(0, |m| m.zoom),
    };
    let Some(m) = set.matrix(zoom) else {
        return Err(refuse(
            codes::ZOOM_NOT_FOUND,
            format!(
                "“{}” tablosunun {zoom}. zoom düzeyi yok; düzeyler: {}.",
                set.name,
                set.matrices
                    .iter()
                    .map(|m| m.zoom.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "zoom",
        ));
    };
    if let Some(a) = input.area
        && !(a.iter().all(|v| v.is_finite()) && a[0] < a[2] && a[1] < a[3])
    {
        return Err(refuse(
            codes::INVALID_AREA,
            "Alan [en küçük x, en küçük y, en büyük x, en büyük y] olmalı: sonlu sayılar, en küçükler en büyüklerden küçük.".into(),
            "area",
        ));
    }
    let rect = input.area.or(set.data_bounds).unwrap_or(set.bounds);
    let empty_at = if input.area.is_some() {
        "area"
    } else {
        "table"
    };
    let Some(mut w) = window(m, set.bounds, rect) else {
        return Err(refuse(
            codes::TILE_TABLE_EMPTY,
            format!(
                "Okunacak alan “{}” tablosunun {zoom}. düzeyinin ızgarasının dışında; alanı ızgaraya çekin.",
                set.name
            ),
            empty_at,
        ));
    };
    let content = content_of(&gp, set).map_err(unreadable)?;
    let zooms = zooms_of(set);
    if link {
        // The window moved up and left so that each coarser zoom that holds tiles has whole pixels of a level.
        let held = held_zooms(&gp, set).map_err(unreadable)?;
        let (x, y, width, height) =
            tile_core::linked_window(&held, zoom, w.x, w.y, w.width, w.height);
        w = Window {
            x,
            y,
            width,
            height,
            origin: [
                set.bounds[0] + x as f64 * m.pixel_x_size,
                set.bounds[3] - y as f64 * m.pixel_y_size,
            ],
        };
    }
    let pixels = u64::from(w.width) * u64::from(w.height);
    let too_large = |why: String| {
        refuse(
            codes::GPKG_TILES_TOO_LARGE,
            why,
            if input.zoom.is_some() || input.area.is_some() {
                "area"
            } else {
                "zoom"
            },
        )
    };
    let (tw, th) = (m.tile_width, m.tile_height);
    let (c0, c1) = (w.x / tw, (w.x + i64::from(w.width) - 1) / tw);
    let (r0, r1) = (w.y / th, (w.y + i64::from(w.height) - 1) / th);
    let expected = ((c1 - c0 + 1) as u64).saturating_mul((r1 - r0 + 1) as u64);
    if target.is_some() && pixels > GPKG_TILES_MOST_PIXELS {
        return Err(too_large(format!(
            "Raster {} × {} piksel olurdu; GeoTIFF olarak en çok 4 milyar piksel okunur. Daha kaba bir zoom düzeyi ya da dar bir alan verin, ya da tabloya bağlı ekleyin (link).",
            w.width, w.height
        )));
    }
    if link && expected > u64::from(u32::MAX) {
        return Err(too_large(format!(
            "Pencerede {expected} karo var; bir düzeyde en çok 4 milyar karo okunur. Dar bir alan verin."
        )));
    }
    let read = gp
        .tile_count_in(&set.name, zoom, (c0, c1), (r0, r1))
        .map_err(|e| unreadable(e.0))?;
    if read == 0 {
        return Err(refuse(
            codes::TILE_TABLE_EMPTY,
            format!(
                "“{}” tablosunun {zoom}. düzeyinde okunan pencerede hiç karo yok.",
                set.name
            ),
            empty_at,
        ));
    }
    // The tiles that will be read: their formats and sizes, looked at in up to 64 of them.
    if target.is_some() || link {
        let sample = gp
            .tile_sample(&set.name, zoom, (c0, c1), (r0, r1), SAMPLE_TILES)
            .map_err(|e| unreadable(e.0))?;
        for (c, r, data) in &sample {
            if let Some((unsupported, why)) = tile_problem(&content, data, m) {
                return Err(refuse(
                    if unsupported {
                        codes::TILE_FORMAT_UNSUPPORTED
                    } else {
                        codes::TILE_UNREADABLE
                    },
                    format!("{zoom}/{c}/{r} karosu okunmaz: {why}."),
                    "table",
                ));
            }
        }
    }
    let srid = table_srid.unwrap_or(0);
    let mut warnings = Vec::new();
    if table_srid.is_none() {
        warnings.push(CommandWarning {
            code: codes::CRS_UNDECLARED.into(),
            message: "Karo tablosu EPSG koordinat sistemi bildirmiyor; raster sistemsiz alındı."
                .into(),
            path: Some("table".into()),
        });
    }
    if read < expected {
        warnings.push(CommandWarning {
            code: codes::TILES_MISSING.into(),
            message: format!(
                "Okunan pencerenin {} karosu tabloda yok; o yerler {}.",
                expected - read,
                if content == Content::Image {
                    "saydam (alfa 0) kaldı"
                } else {
                    "boş (nodata) kaldı"
                }
            ),
            path: Some("table".into()),
        });
    }
    let affine = [
        w.origin[0],
        m.pixel_x_size,
        0.0,
        w.origin[1],
        0.0,
        -m.pixel_y_size,
    ];
    let area = [
        w.origin[0],
        w.origin[1] - f64::from(w.height) * m.pixel_y_size,
        w.origin[0] + f64::from(w.width) * m.pixel_x_size,
        w.origin[1],
    ];
    if let Some(t) = &target
        && t.exists()
        && input.overwrite != Some(true)
    {
        return Err(refuse(
            codes::FILE_EXISTS,
            format!("{} var; üzerine yazmak için overwrite verin.", t.display()),
            "output",
        ));
    }
    let (bands, sample) = (content.bands(), content.sample());
    let raster = match &input.layer {
        None => None,
        Some(layer) => {
            warnings.extend(checks::layer_at(doc, layer, "layer")?);
            let project = doc.settings().srid;
            if srid != 0 && srid != project {
                return Err(refuse(
                    codes::CRS_MISMATCH,
                    format!(
                        "Karo tablosunun sistemi EPSG:{srid}, projeninki {}; raster çevrilmeden eklenmez. Dosyayı yazmak için layer'ı vermeyin.",
                        if project == 0 {
                            "yerel".to_owned()
                        } else {
                            format!("EPSG:{project}")
                        }
                    ),
                    "layer",
                ));
            }
            Some(Entity::Raster(RasterEntity {
                base: EntityBase {
                    look: Default::default(),
                    id: 0,
                    layer_id: layer.clone(),
                    color: None,
                    attrs: Default::default(),
                    label: None,
                    symbol: None,
                    line_weight: None,
                    label_pins: Vec::new(),
                    attachments: Vec::new(),
                },
                raster: Box::new(RasterFields {
                    affine,
                    width: w.width,
                    height: w.height,
                    bands,
                    sample,
                    asset: None,
                    file: if link {
                        Some(input.path.clone())
                    } else {
                        input.output.clone()
                    },
                    url: None,
                    srid,
                    style: kentos_formats::raster::style::default_style(bands, sample, false),
                    opacity: None,
                    dataset: None,
                    georef: None,
                    tiles: link.then(|| RasterTiles {
                        table: set.name.clone(),
                        zoom: u32::try_from(zoom).unwrap_or(0),
                        x: w.x,
                        y: w.y,
                    }),
                }),
            }))
        }
    };
    checks::revision(doc, input.expected_revision.as_deref())?;
    let writing = target.as_ref().map(|t| Writing {
        source: path.clone(),
        table: set.name.clone(),
        coverage: set.coverage.is_some(),
        zoom: zooms
            .iter()
            .find(|z| z.zoom == zoom)
            .copied()
            .unwrap_or(zooms[0]),
        window: w,
        content,
        affine,
        srid,
        target: t.clone(),
    });
    Ok(Planned {
        out: RastersGpkgReadDone {
            tables,
            table: set.name.clone(),
            zoom: u32::try_from(zoom).unwrap_or(0),
            area,
            width: w.width,
            height: w.height,
            bands,
            sample,
            nodata: content.nodata(),
            linked: link,
            affine,
            srid,
            tiles_read: read,
            tiles_missing: expected - read,
            path: target.as_ref().map(|t| t.display().to_string()),
            bytes: None,
            uid: None,
            revision: doc.revision().to_string(),
        },
        raster,
        writing,
        warnings,
    })
}

/// The window's tiles read through the reader and written as a tiled, Deflate-coded GeoTIFF, strip by strip,
/// beside its place, read back, then moved there; its size. A tile that does not read: its words (`unsupported`
/// when its format is one the table does not hold).
/// Why the GeoTIFF was not written: a tile not read (its format not held, or its bytes), or the file not written.
enum Unwritten {
    Tile { unsupported: bool, why: String },
    File(String),
}

fn write_file(w: &Writing) -> Result<u64, Unwritten> {
    let plain = Unwritten::File;
    let gp = GeoPackage::open(&w.source, false).map_err(|e| plain(e.0))?;
    let source = TileSource {
        gp,
        table: w.table.clone(),
        coverage: w.coverage,
    };
    let (width, height) = (w.window.width, w.window.height);
    let mut reader = Reader::tiles(
        w.content,
        width,
        height,
        &[Some(TileLevel {
            zoom: w.zoom,
            x: w.window.x,
            y: w.window.y,
        })],
        w.affine,
        (w.srid != 0).then_some(w.srid),
        w.srid != 0 && is_geographic(w.srid),
        READER_BUDGET,
    )
    .map_err(|e| plain(e.0))?;
    let bands = w.content.bands();
    let image = Image {
        width,
        height,
        bands,
        sample: w.content.sample(),
        alpha: w.content == Content::Image,
        geo: Some(Geo {
            affine: w.affine,
            epsg: (w.srid != 0).then_some(w.srid),
            geographic: w.srid != 0 && is_geographic(w.srid),
        }),
        nodata: w.content.nodata(),
    };
    let (mut writer, head) = Writer::new(vec![image], LEVEL).map_err(|e| plain(e.0))?;
    let tmp = beside(&w.target);
    let done = (|| -> Result<u64, Unwritten> {
        let mut f =
            File::create(&tmp).map_err(|e| plain(format!("{} yazılamadı: {e}", tmp.display())))?;
        let io = |e: std::io::Error| plain(format!("{} yazılamadı: {e}", tmp.display()));
        f.write_all(&head).map_err(io)?;
        let side = TILE as usize;
        let b = bands as usize;
        for ty in 0..height.div_ceil(TILE) {
            for tx in 0..width.div_ceil(TILE) {
                let (x, y) = (i64::from(tx * TILE), i64::from(ty * TILE));
                let cw = TILE.min(width - tx * TILE);
                let ch = TILE.min(height - ty * TILE);
                source
                    .fill(&mut reader, 0, x, y, cw, ch)
                    .map_err(|f| Unwritten::Tile {
                        unsupported: f.unsupported,
                        why: f.why,
                    })?;
                let region = reader
                    .region(0, x, y, cw, ch)
                    .ok_or_else(|| Unwritten::Tile {
                        unsupported: false,
                        why: "karolar okunamadı".into(),
                    })?;
                let mut samples = Samples::filled(w.content.sample(), side * side * b, 0.0);
                for v in 0..ch as usize {
                    samples.copy_run(
                        v * side * b,
                        &region.samples,
                        v * cw as usize * b,
                        cw as usize * b,
                    );
                }
                let bytes = writer.tile(0, tx, ty, &samples).map_err(|e| plain(e.0))?;
                f.write_all(&bytes).map_err(io)?;
            }
        }
        let (dirs, head) = writer.finish().map_err(|e| plain(e.0))?;
        f.write_all(&dirs).map_err(io)?;
        f.seek(SeekFrom::Start(0)).map_err(io)?;
        f.write_all(&head).map_err(io)?;
        f.sync_all().map_err(io)?;
        drop(f);
        let opened = raster_files::open(Bytes::file(&tmp).map_err(plain)?).map_err(plain)?;
        let info = &opened.reader.info;
        if info.width != width || info.height != height || info.bands != bands {
            return Err(plain("yazılan GeoTIFF geri okununca aynı çıkmadı".into()));
        }
        let size = std::fs::metadata(&tmp)
            .map_err(|e| plain(e.to_string()))?
            .len();
        std::fs::rename(&tmp, &w.target)
            .map_err(|e| plain(format!("{} yerine konamadı: {e}", w.target.display())))?;
        Ok(size)
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

pub fn validate(cx: &ExecutionContext<'_>, input: &RastersGpkgRead) -> CommandResult<()> {
    match check(cx.doc, input) {
        Ok(p) => CommandResult::Completed {
            output: (),
            warnings: p.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// What execute would read and write; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &RastersGpkgRead,
) -> CommandResult<RastersGpkgReadDone> {
    match check(cx.doc, input) {
        Ok(p) => CommandResult::Completed {
            output: p.out,
            warnings: p.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, writes the GeoTIFF (beside its place, read back, then moved there) and, with `layer`,
/// adds the raster (linked to the GeoTIFF, or with `link` to the table) as one undo step “GeoPackage karoları”.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: RastersGpkgRead,
) -> CommandResult<RastersGpkgReadDone> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_RASTERS_GPKGREAD,
        kentos_commands::CAD_RASTERS_GPKGREAD_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: RastersGpkgRead,
) -> CommandResult<RastersGpkgReadDone> {
    let Planned {
        mut out,
        raster,
        writing,
        warnings,
    } = match check(cx.doc, &input) {
        Ok(p) => p,
        Err(stop) => return stop.into(),
    };
    if let Some(w) = &writing {
        match write_file(w) {
            Ok(bytes) => out.bytes = Some(bytes),
            Err(Unwritten::Tile { unsupported, why }) => {
                return refuse(
                    if unsupported {
                        codes::TILE_FORMAT_UNSUPPORTED
                    } else {
                        codes::TILE_UNREADABLE
                    },
                    format!("{why}. Hiçbir şey yazılmadı."),
                    "table",
                )
                .into();
            }
            Err(Unwritten::File(why)) => {
                return refuse(
                    codes::FILE_UNWRITABLE,
                    format!("GeoTIFF yazılamadı: {why}. Hiçbir şey değişmedi."),
                    "output",
                )
                .into();
            }
        }
    }
    if let Some(entity) = raster {
        let added = cx
            .doc
            .transact("GeoPackage karoları", |doc| checks::add(doc, entity));
        match added {
            Ok((_, uid, revision)) => {
                out.uid = Some(uid);
                out.revision = revision;
            }
            Err(stop) => return stop.into(),
        }
    }
    CommandResult::Completed {
        output: out,
        warnings,
    }
}
