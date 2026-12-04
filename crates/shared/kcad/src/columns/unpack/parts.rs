//! The later kinds' geometry read from the columns (unpack.rs's `geometry` sends them here; plan/bakim.md BK-40).

use super::*;

/// [`super::geometry`]'s second part.
pub(super) fn geometry_b(
    c: &mut Cursor<'_>,
    kind: u8,
    base: EntityBase,
    flags: u32,
    place: &dyn Fn(&str) -> String,
) -> Result<Entity, KcadError> {
    let has = |bit: usize| flags & OPT[bit] != 0;
    Ok(match kind {
        12 => {
            let ring = c.points()?;
            let v = c.usize()?;
            let kind = *HATCH_PATTERNS
                .get(v)
                .ok_or_else(|| broken(&format!("tarama deseni {v}")))?;
            let (angle, spacing) = (c.float()?, c.float()?);
            let holes = if has(0) {
                let h = c.usize()?;
                if h > c.cols.ints.len() {
                    return Err(broken("delik sayısı tam sayılardan fazla"));
                }
                Some((0..h).map(|_| c.points()).collect::<Result<Vec<_>, _>>()?)
            } else {
                None
            };
            let name = if has(1) {
                Some(c.text(|| place("pattern/name"))?)
            } else {
                None
            };
            let scale = if has(2) { Some(c.float()?) } else { None };
            let lines = if has(3) {
                let n = c.usize()?;
                if n > c.cols.ints.len() {
                    return Err(broken("desen ailesi sayısı tam sayılardan fazla"));
                }
                let mut lines = Vec::with_capacity(n);
                for _ in 0..n {
                    let d = c.usize()?;
                    let angle = c.float()?;
                    let origin = [c.float()?, c.float()?];
                    let offset = [c.float()?, c.float()?];
                    let end = c
                        .float
                        .checked_add(d)
                        .filter(|&end| end <= c.cols.floats.len())
                        .ok_or_else(|| broken("kesik listesi sayılardan uzun"))?;
                    let dashes = c.cols.floats[c.float..end].to_vec();
                    c.float = end;
                    lines.push(PatternLine {
                        angle,
                        origin,
                        offset,
                        dashes,
                    });
                }
                Some(lines)
            } else {
                None
            };
            let gradient = if has(4) {
                let v = c.usize()?;
                let shape = *GRADIENT_SHAPES
                    .get(v)
                    .ok_or_else(|| broken(&format!("degrade biçimi {v}")))?;
                let inverted = match c.int()? {
                    0 => false,
                    1 => true,
                    v => return Err(broken(&format!("degradenin ters bayrağı {v}"))),
                };
                Some(HatchGradient {
                    shape,
                    inverted,
                    color2: c.text(|| place("pattern/gradient/color2"))?,
                })
            } else {
                None
            };
            let assoc = if has(5) {
                let (i, k) = (c.usize()?, c.usize()?);
                if i.saturating_add(k) > c.cols.text_lengths.len() {
                    return Err(broken("taramanın nesne sayısı metinlerden fazla"));
                }
                let outer = {
                    let t = c.text(|| place("assoc/outer"))?;
                    if t.is_empty() {
                        None
                    } else {
                        Some(EntityId::parse(&t).ok_or_else(|| {
                            broken(&format!("taramanın nesnesinin kimliği “{t}”"))
                        })?)
                    }
                };
                let mut id = |what: &str| -> Result<EntityId, KcadError> {
                    let t = c.text(|| place(what))?;
                    EntityId::parse(&t)
                        .ok_or_else(|| broken(&format!("taramanın nesnesinin kimliği “{t}”")))
                };
                let islands = (0..i)
                    .map(|_| id("assoc/islands"))
                    .collect::<Result<Vec<_>, _>>()?;
                let cutouts = (0..k)
                    .map(|_| id("assoc/cutouts"))
                    .collect::<Result<Vec<_>, _>>()?;
                Some(HatchAssoc {
                    gap: None,
                    outer,
                    bounds: Vec::new(),
                    islands,
                    cutouts,
                    seed: c.point()?,
                })
            } else {
                None
            };
            let mut assoc = assoc;
            let (mut origin, mut hatch_annotative, mut tile) = (None, None, None);
            let boundary = if has(6) {
                #[derive(serde::Deserialize)]
                struct More {
                    #[serde(default)]
                    boundary: Option<Vec<kentos_contracts::HatchLoop>>,
                    #[serde(default)]
                    bounds: Vec<EntityId>,
                    #[serde(default)]
                    gap: Option<f64>,
                    #[serde(default)]
                    origin: Option<kentos_contracts::Vec2>,
                    #[serde(default)]
                    annotative: Option<Box<kentos_contracts::Annotative>>,
                    #[serde(default)]
                    tile: Option<Box<kentos_contracts::PatternTile>>,
                }
                let t = c.text(|| place("boundary"))?;
                let more: More = serde_json::from_str(&t)
                    .map_err(|e| broken(&format!("taramanın sınırı okunamadı: {e}")))?;
                if !more.bounds.is_empty() || more.gap.is_some() {
                    match &mut assoc {
                        Some(a) => {
                            a.bounds = more.bounds;
                            a.gap = more.gap;
                        }
                        None => return Err(broken("ilişkisi olmayan taramanın sınır nesneleri")),
                    }
                }
                origin = more.origin;
                hatch_annotative = more.annotative;
                tile = more.tile;
                more.boundary
            } else {
                None
            };
            Entity::Hatch(HatchEntity {
                base,
                ring,
                holes,
                pattern: Box::new(HatchPattern {
                    kind,
                    angle,
                    spacing,
                    name,
                    scale,
                    lines,
                    gradient,
                    origin,
                    tile,
                }),
                assoc: assoc.map(Box::new),
                boundary,
                annotative: hatch_annotative,
                z: c.plane_z(has(7))?,
            })
        }
        15 => {
            let p = c.point()?;
            let (rotation, height) = (c.float()?, c.float()?);
            let rows = c.numbers()?;
            let columns = c.numbers()?;
            let r = c.usize()?;
            if r > c.cols.ints.len() {
                return Err(broken("tablonun satır sayısı tam sayılardan fazla"));
            }
            let mut cells = Vec::with_capacity(r);
            for i in 0..r {
                let len = c.usize()?;
                if len > c.cols.text_lengths.len() {
                    return Err(broken("tablonun hücre sayısı metinlerden fazla"));
                }
                cells.push(
                    (0..len)
                        .map(|j| c.text(|| place(&format!("cells/{i}/{j}"))))
                        .collect::<Result<Vec<_>, _>>()?,
                );
            }
            let merges = if has(0) {
                let q = c.usize()?;
                if q > c.cols.ints.len() {
                    return Err(broken("birleşik alan sayısı tam sayılardan fazla"));
                }
                (0..q)
                    .map(|_| {
                        Ok(kentos_contracts::CellRange {
                            row: c.int()?,
                            col: c.int()?,
                            rows: c.int()?,
                            cols: c.int()?,
                        })
                    })
                    .collect::<Result<Vec<_>, KcadError>>()?
            } else {
                Vec::new()
            };
            let aligns = if has(1) {
                let a = c.usize()?;
                if a > c.cols.ints.len() {
                    return Err(broken("hiza sayısı tam sayılardan fazla"));
                }
                Some(
                    (0..a)
                        .map(|_| {
                            let v = c.usize()?;
                            TableAlign::ALL
                                .get(v)
                                .copied()
                                .ok_or_else(|| broken(&format!("sütun hizası {v}")))
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                )
            } else {
                None
            };
            let grid = if has(3) {
                let v = c.usize()?;
                Some(
                    *TableGrid::ALL
                        .get(v)
                        .ok_or_else(|| broken(&format!("tablo çizgileri {v}")))?,
                )
            } else {
                None
            };
            let text_style = if has(4) {
                Some(c.text(|| place("textStyle"))?)
            } else {
                None
            };
            let font = if has(5) {
                Some(match c.usize()? {
                    FAMILY_PLACE => family_at(&c.text(|| place("font"))?)?,
                    v => font_at(v)?,
                })
            } else {
                None
            };
            let oblique = if has(8) { Some(c.float()?) } else { None };
            let frame = if has(10) { Some(c.float()?) } else { None };
            let mut source = if has(9) {
                match c.int()? {
                    3 => {
                        let sheet = match c.int()? {
                            0 => false,
                            1 => true,
                            v => return Err(broken(&format!("kaynağın sayfa bayrağı {v}"))),
                        };
                        let name = c.text(|| place("source/name"))?;
                        let sheet = if sheet {
                            Some(c.text(|| place("source/sheet"))?)
                        } else {
                            None
                        };
                        Some(TableSource::File {
                            path: None,
                            copy: None,
                            digest: None,
                            overrides: Default::default(),
                            key_column: None,
                            name,
                            sheet,
                        })
                    }
                    kind @ 0..=2 => {
                        let k = c.usize()?;
                        if k > c.cols.text_lengths.len() {
                            return Err(broken("kaynak nesne sayısı metinlerden fazla"));
                        }
                        let objects = (0..k)
                            .map(|_| {
                                let t = c.text(|| place("source/objects"))?;
                                EntityId::parse(&t).ok_or_else(|| {
                                    broken(&format!("kaynak nesnenin kimliği “{t}”"))
                                })
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        Some(match kind {
                            0 => TableSource::Coordinates { objects },
                            1 => TableSource::Areas { objects },
                            _ => TableSource::Attributes { objects },
                        })
                    }
                    v => return Err(broken(&format!("tablonun kaynağı {v}"))),
                }
            } else {
                None
            };
            let more: TableCells = if has(11) {
                let t = c.text(|| place("styles"))?;
                serde_json::from_str(&t).map_err(|_| broken("tablonun hücre verisi"))?
            } else {
                TableCells::default()
            };
            if let Some(schedule) = more.schedule {
                source = Some(schedule);
            }
            if let Some(l) = more.link
                && let Some(TableSource::File {
                    path,
                    digest,
                    copy,
                    overrides,
                    key_column,
                    ..
                }) = &mut source
            {
                *path = l.path;
                *digest = l.digest;
                *copy = l.copy;
                *overrides = l.overrides;
                *key_column = l.key_column;
            }
            Entity::Table(Box::new(TableEntity {
                breaks: more.breaks,
                table_style: more.table_style,
                styles: more.styles,
                formulas: more.formulas,
                fields: more.fields,
                base,
                p,
                rotation,
                height,
                rows,
                columns,
                cells,
                merges,
                aligns,
                header: has(2),
                grid,
                frame,
                face: TextFace {
                    overrides: Vec::new(),
                    text_style,
                    font,
                    bold: has(6),
                    italic: has(7),
                    oblique,
                },
                source,
                z: c.plane_z(has(12))?,
            }))
        }
        16 => {
            let p = c.point()?;
            let (width, height, rotation) = (c.float()?, c.float()?, c.float()?);
            let asset = if has(1) {
                Some(c.text(|| place("asset"))?)
            } else {
                None
            };
            let file = if has(2) {
                Some(c.text(|| place("file"))?)
            } else {
                None
            };
            let clip = if has(3) { Some(c.points()?) } else { None };
            let opacity = if has(4) { Some(c.float()?) } else { None };
            Entity::Image(ImageEntity {
                base,
                image: ImageFields {
                    p,
                    width,
                    height,
                    rotation,
                    mirror: has(0),
                    asset,
                    file,
                    clip,
                    opacity,
                    z: c.plane_z(has(5))?,
                },
            })
        }
        17 => {
            let (width, height, bands) = (c.int()?, c.int()?, c.int()?);
            let sample = *RASTER_SAMPLES
                .get(c.usize()?)
                .ok_or_else(|| broken("rasterin örnek türü"))?;
            let srid = c.int()?;
            let render = *RASTER_RENDERS
                .get(c.usize()?)
                .ok_or_else(|| broken("rasterin görünüş türü"))?;
            let n = c.usize()?;
            if n > 4 {
                return Err(broken("rasterin görünüşünün bantları"));
            }
            let mut look_bands = Vec::with_capacity(n);
            for _ in 0..n {
                look_bands.push(c.int()?);
            }
            let stretch = *RASTER_STRETCHES
                .get(c.usize()?)
                .ok_or_else(|| broken("rasterin gerdirmesi"))?;
            let look = c.int()?;
            let mut affine = [0.0; 6];
            for v in &mut affine {
                *v = c.float()?;
            }
            let opacity = if has(2) { Some(c.float()?) } else { None };
            let mut number = |bit: u32| -> Result<Option<f64>, KcadError> {
                if look & bit != 0 {
                    Ok(Some(c.float()?))
                } else {
                    Ok(None)
                }
            };
            let (min, max) = (number(LOOK_MIN)?, number(LOOK_MAX)?);
            let (azimuth, altitude) = (number(LOOK_AZIMUTH)?, number(LOOK_ALTITUDE)?);
            let (z_factor, nodata) = (number(LOOK_Z_FACTOR)?, number(LOOK_NODATA)?);
            let ramp = if look & LOOK_RAMP != 0 {
                Some(c.text(|| place("style.ramp"))?)
            } else {
                None
            };
            let edges = if look & LOOK_EDGES != 0 {
                Some(c.text(|| place("style.edges"))?)
            } else {
                None
            };
            let style = kentos_contracts::RasterStyle {
                render,
                bands: look_bands,
                stretch,
                min,
                max,
                ramp,
                invert: look & LOOK_INVERT != 0,
                azimuth,
                altitude,
                z_factor,
                nodata,
                resampling: if look & LOOK_NEAREST != 0 {
                    kentos_contracts::RasterResampling::Nearest
                } else {
                    kentos_contracts::RasterResampling::Bilinear
                },
                edges,
            };
            let asset = if has(0) {
                Some(c.text(|| place("asset"))?)
            } else {
                None
            };
            let file = if has(1) {
                Some(c.text(|| place("file"))?)
            } else {
                None
            };
            let url = if has(3) {
                Some(c.text(|| place("url"))?)
            } else {
                None
            };
            let dataset = if has(4) {
                let n = c.usize()?;
                if n > kentos_contracts::MAX_DATASET_DIMS {
                    return Err(broken("rasterin veri setinin boyutları"));
                }
                let has = c.int()?;
                let variable = c.text(|| place("dataset.variable"))?;
                let vector = if has & 2 != 0 {
                    Some(c.text(|| place("dataset.vector"))?)
                } else {
                    None
                };
                let mesh = if has & 4 != 0 {
                    Some(c.text(|| place("dataset.mesh"))?)
                } else {
                    None
                };
                let mut dims = Vec::with_capacity(n);
                for _ in 0..n {
                    let index = c.int()?;
                    let k = c.usize()?;
                    if k > kentos_contracts::MAX_DIM_VALUES {
                        return Err(broken("rasterin veri setinin boyutunun değerleri"));
                    }
                    let dh = c.int()?;
                    let mut values = Vec::with_capacity(k);
                    for _ in 0..k {
                        values.push(c.float()?);
                    }
                    let name = c.text(|| place("dataset.dims.name"))?;
                    let units = if dh & 2 != 0 {
                        Some(c.text(|| place("dataset.dims.units"))?)
                    } else {
                        None
                    };
                    dims.push(kentos_contracts::DatasetDim {
                        name,
                        index,
                        values,
                        time: dh & 1 != 0,
                        units,
                    });
                }
                Some(kentos_contracts::RasterDataset {
                    variable,
                    vector,
                    mesh,
                    dims,
                    follow_time: has & 1 != 0,
                })
            } else {
                None
            };
            let georef = if has(5) {
                let text = c.text(|| place("georef"))?;
                Some(Box::new(
                    serde_json::from_str::<kentos_contracts::RasterGeoref>(&text)
                        .map_err(|_| broken("rasterin oturtma kaydı"))?,
                ))
            } else {
                None
            };
            let tiles = if has(6) {
                let text = c.text(|| place("tiles"))?;
                Some(
                    serde_json::from_str::<kentos_contracts::RasterTiles>(&text)
                        .map_err(|_| broken("rasterin karo tablosu"))?,
                )
            } else {
                None
            };
            Entity::Raster(RasterEntity {
                base,
                raster: Box::new(RasterFields {
                    affine,
                    width,
                    height,
                    bands,
                    sample,
                    asset,
                    file,
                    url,
                    srid,
                    style,
                    opacity,
                    dataset,
                    georef,
                    tiles,
                }),
            })
        }
        _ => return geometry_c(c, kind, base, flags, place),
    })
}

/// [`super::geometry`]'s last part, and a kind not known.
fn geometry_c(
    c: &mut Cursor<'_>,
    kind: u8,
    base: EntityBase,
    flags: u32,
    place: &dyn Fn(&str) -> String,
) -> Result<Entity, KcadError> {
    let has = |bit: usize| flags & OPT[bit] != 0;
    Ok(match kind {
        // A NURBS curve (docs/adr/0259): its numbers as written, checked as the file's reader checks them.
        19 => {
            let degree = c.int()?;
            let ctrl = c.points()?;
            let knots = c.numbers()?;
            let flags = c.int()?;
            let on = |b: u32| flags & b != 0;
            let weights = if on(1) { Some(c.numbers()?) } else { None };
            let fit = if on(8) { Some(c.points()?) } else { None };
            let fit_tolerance = if on(16) { Some(c.float()?) } else { None };
            let start = if on(32) { Some(c.point()?) } else { None };
            let end = if on(64) { Some(c.point()?) } else { None };
            // The control points' and the fit points' Zs (docs/adr/9407 decision 18).
            let zs = if on(128) { Some(c.elevations()?) } else { None };
            let fit_zs = if on(256) { Some(c.elevations()?) } else { None };
            let e = kentos_contracts::NurbsEntity {
                base,
                degree,
                ctrl,
                knots,
                weights,
                closed: on(2),
                periodic: on(4),
                fit,
                tangents: (start.is_some() || end.is_some()).then_some([start, end]),
                fit_tolerance,
                zs,
                fit_zs,
            };
            if let Some(problem) = e.problem() {
                return Err(broken(&problem));
            }
            Entity::Nurbs(e)
        }
        // A record: nothing more (docs/adr/0410 §2).
        20 => Entity::Record(kentos_contracts::RecordEntity { base }),
        // A wall (docs/adr/0339 §4): its path, then the rest of its source as one JSON text; checked as the file's
        // reader checks it.
        21 => {
            let pts = c.points()?;
            let bulges = if c.int()? & 1 != 0 {
                Some(c.numbers()?)
            } else {
                None
            };
            let text = c.text(|| "duvarın alanları".into())?;
            let mut v: serde_json::Value =
                serde_json::from_str(&text).map_err(|_| broken("duvarın alanları"))?;
            if let Some(o) = v.as_object_mut() {
                o.insert("pts".into(), serde_json::to_value(&pts).unwrap_or_default());
                if let Some(b) = bulges {
                    o.insert("bulges".into(), serde_json::to_value(b).unwrap_or_default());
                }
            }
            let wall: kentos_contracts::WallFields =
                serde_json::from_value(v).map_err(|_| broken("duvarın alanları"))?;
            if let Some((_, problem)) = wall.problem() {
                return Err(broken(&problem));
            }
            Entity::Wall(kentos_contracts::WallEntity {
                base,
                wall: Box::new(wall),
            })
        }
        24..=27 => {
            let what = match kind {
                24 => "aksın alanları",
                25 => "kolonun alanları",
                26 => "merdivenin alanları",
                _ => "rampanın alanları",
            };
            let text = c.text(|| what.into())?;
            let parsed = |s: &str| -> Result<Entity, KcadError> {
                Ok(match kind {
                    24 => {
                        let grid: kentos_contracts::GridFields =
                            serde_json::from_str(s).map_err(|_| broken(what))?;
                        if let Some((_, problem)) = grid.problem() {
                            return Err(broken(&problem));
                        }
                        Entity::Grid(kentos_contracts::GridEntity {
                            base: base.clone(),
                            grid: Box::new(grid),
                        })
                    }
                    25 => {
                        let column: kentos_contracts::ColumnFields =
                            serde_json::from_str(s).map_err(|_| broken(what))?;
                        if let Some((_, problem)) = column.problem() {
                            return Err(broken(&problem));
                        }
                        Entity::Column(kentos_contracts::ColumnEntity {
                            base: base.clone(),
                            column: Box::new(column),
                        })
                    }
                    26 => {
                        let stair: kentos_contracts::StairFields =
                            serde_json::from_str(s).map_err(|_| broken(what))?;
                        if let Some((_, problem)) = stair.problem() {
                            return Err(broken(&problem));
                        }
                        Entity::Stair(kentos_contracts::StairEntity {
                            base: base.clone(),
                            stair: Box::new(stair),
                        })
                    }
                    _ => {
                        let ramp: kentos_contracts::RampFields =
                            serde_json::from_str(s).map_err(|_| broken(what))?;
                        if let Some((_, problem)) = ramp.problem() {
                            return Err(broken(&problem));
                        }
                        Entity::Ramp(kentos_contracts::RampEntity {
                            base: base.clone(),
                            ramp: Box::new(ramp),
                        })
                    }
                })
            };
            parsed(&text)?
        }
        28 => {
            let text = c.text(|| "etiketin alanları".into())?;
            let tag: kentos_contracts::TagFields =
                serde_json::from_str(&text).map_err(|_| broken("etiketin alanları"))?;
            if let Some((_, problem)) = tag.problem() {
                return Err(broken(&problem));
            }
            Entity::Tag(kentos_contracts::TagEntity { base, tag })
        }
        29 => {
            let text = c.text(|| "görünüm işaretinin alanları".into())?;
            let mark: kentos_contracts::ViewMarkFields =
                serde_json::from_str(&text).map_err(|_| broken("görünüm işaretinin alanları"))?;
            if let Some((_, problem)) = mark.problem() {
                return Err(broken(&problem));
            }
            Entity::ViewMark(kentos_contracts::ViewMarkEntity {
                base,
                mark: Box::new(mark),
            })
        }
        30 => {
            let text = c.text(|| "döşemenin alanları".into())?;
            let slab: kentos_contracts::SlabFields =
                serde_json::from_str(&text).map_err(|_| broken("döşemenin alanları"))?;
            if let Some((_, problem)) = slab.problem() {
                return Err(broken(&problem));
            }
            Entity::Slab(kentos_contracts::SlabEntity {
                base,
                slab: Box::new(slab),
            })
        }
        31 => {
            let text = c.text(|| "kirişin alanları".into())?;
            let beam: kentos_contracts::BeamFields =
                serde_json::from_str(&text).map_err(|_| broken("kirişin alanları"))?;
            if let Some((_, problem)) = beam.problem() {
                return Err(broken(&problem));
            }
            Entity::Beam(kentos_contracts::BeamEntity {
                base,
                beam: Box::new(beam),
            })
        }
        32 => {
            let text = c.text(|| "çatının alanları".into())?;
            let roof: kentos_contracts::RoofFields =
                serde_json::from_str(&text).map_err(|_| broken("çatının alanları"))?;
            if let Some((_, problem)) = roof.problem() {
                return Err(broken(&problem));
            }
            Entity::Roof(kentos_contracts::RoofEntity {
                base,
                roof: Box::new(roof),
            })
        }
        34 => {
            let text = c.text(|| "kütlenin alanları".into())?;
            let mass: kentos_contracts::MassFields =
                serde_json::from_str(&text).map_err(|_| broken("kütlenin alanları"))?;
            if let Some((_, problem)) = mass.problem() {
                return Err(broken(&problem));
            }
            Entity::Mass(kentos_contracts::MassEntity {
                base,
                mass: Box::new(mass),
            })
        }
        33 => {
            let text = c.text(|| "korkuluğun alanları".into())?;
            let railing: kentos_contracts::RailingFields =
                serde_json::from_str(&text).map_err(|_| broken("korkuluğun alanları"))?;
            if let Some((_, problem)) = railing.problem() {
                return Err(broken(&problem));
            }
            Entity::Railing(kentos_contracts::RailingEntity {
                base,
                railing: Box::new(railing),
            })
        }
        23 => {
            let text = c.text(|| "mahalin alanları".into())?;
            let space: kentos_contracts::SpaceFields =
                serde_json::from_str(&text).map_err(|_| broken("mahalin alanları"))?;
            if let Some((_, problem)) = space.problem() {
                return Err(broken(&problem));
            }
            Entity::Space(kentos_contracts::SpaceEntity {
                base,
                space: Box::new(space),
            })
        }
        22 => {
            let place = c.points()?;
            let text = c.text(|| "açıklığın alanları".into())?;
            let mut v: serde_json::Value =
                serde_json::from_str(&text).map_err(|_| broken("açıklığın alanları"))?;
            if let Some(o) = v.as_object_mut() {
                o.insert(
                    "place".into(),
                    serde_json::to_value(&place).unwrap_or_default(),
                );
            }
            let opening: kentos_contracts::OpeningFields =
                serde_json::from_value(v).map_err(|_| broken("açıklığın alanları"))?;
            if let Some((_, problem)) = opening.problem() {
                return Err(broken(&problem));
            }
            Entity::Opening(kentos_contracts::OpeningEntity {
                base,
                opening: Box::new(opening),
            })
        }
        18 => {
            let srid = c.int()?;
            let n = c.usize()?;
            if n > kentos_contracts::MAX_CLOUD_SOURCES {
                return Err(broken("nokta bulutunun dosya sayısı"));
            }
            let render = *kentos_contracts::CloudRender::ALL
                .get(c.usize()?)
                .ok_or_else(|| broken("nokta bulutunun görünüş türü"))?;
            let look = c.int()?;
            let k = c.usize()?;
            if k > 256 {
                return Err(broken("nokta bulutunun gizlenen sınıfları"));
            }
            let mut hidden = Vec::with_capacity(k);
            for _ in 0..k {
                hidden.push(
                    u8::try_from(c.int()?)
                        .map_err(|_| broken("nokta bulutunun gizlenen sınıfı"))?,
                );
            }
            let mut kinds = Vec::with_capacity(n);
            for _ in 0..n {
                let format = *kentos_contracts::CloudFormat::ALL
                    .get(c.usize()?)
                    .ok_or_else(|| broken("nokta bulutu dosyasının biçimi"))?;
                kinds.push((format, c.int()?));
            }
            let mut bounds = [0.0; 6];
            for v in &mut bounds {
                *v = c.float()?;
            }
            let points = c.float()? as u64;
            let size = c.float()?;
            let opacity = if has(0) { Some(c.float()?) } else { None };
            let min = if look & CLOUD_MIN != 0 {
                Some(c.float()?)
            } else {
                None
            };
            let max = if look & CLOUD_MAX != 0 {
                Some(c.float()?)
            } else {
                None
            };
            let mut numbers = Vec::with_capacity(n);
            for (_, source) in &kinds {
                let count = c.float()? as u64;
                let mut b = [0.0; 6];
                for v in &mut b {
                    *v = c.float()?;
                }
                let pose = if source & SOURCE_POSE != 0 {
                    let mut m = [0.0; 16];
                    for v in &mut m {
                        *v = c.float()?;
                    }
                    Some(m)
                } else {
                    None
                };
                numbers.push((count, b, pose));
            }
            let ramp = if look & CLOUD_RAMP != 0 {
                Some(c.text(|| place("style.ramp"))?)
            } else {
                None
            };
            let mut sources = Vec::with_capacity(n);
            for (i, ((format, source), (count, b, pose))) in
                kinds.into_iter().zip(numbers).enumerate()
            {
                let t = c.text(|| place(&format!("sources[{i}]")))?;
                let (asset, file, url) = match source & !SOURCE_POSE {
                    SOURCE_ASSET => (Some(t), None, None),
                    SOURCE_FILE => (None, Some(t), None),
                    SOURCE_URL => (None, None, Some(t)),
                    _ => return Err(broken("nokta bulutu dosyasının kaynağı")),
                };
                sources.push(kentos_contracts::CloudSource {
                    asset,
                    file,
                    url,
                    format,
                    count,
                    bounds: b,
                    pose,
                });
            }
            let style = kentos_contracts::PointCloudStyle {
                render,
                ramp,
                invert: look & CLOUD_INVERT != 0,
                min,
                max,
                hidden,
                rgb8: look & CLOUD_RGB8 != 0,
                size,
                size_unit: if look & CLOUD_METRES != 0 {
                    kentos_contracts::PointSizeUnit::M
                } else {
                    kentos_contracts::PointSizeUnit::Px
                },
                shape: if look & CLOUD_SQUARE != 0 {
                    kentos_contracts::PointShape::Square
                } else {
                    kentos_contracts::PointShape::Round
                },
            };
            Entity::PointCloud(kentos_contracts::PointCloudEntity {
                base,
                cloud: Box::new(kentos_contracts::PointCloudFields {
                    sources,
                    bounds,
                    count: points,
                    srid,
                    style,
                    opacity,
                }),
            })
        }
        13 => {
            let p = c.point()?;
            let (scale, rotation) = (c.float()?, c.float()?);
            let y_scale = if has(1) { Some(c.float()?) } else { None };
            let text = c.text(|| place("block"))?;
            let block =
                BlockId::parse(&text).ok_or_else(|| broken(&format!("blok kimliği “{text}”")))?;
            let mut attribute_places = std::collections::BTreeMap::new();
            if has(2) {
                let n = c.int()?;
                for _ in 0..n {
                    let tag = c.text(|| place("attributePlaces"))?;
                    let at = c.point()?;
                    attribute_places.insert(tag, at);
                }
                if attribute_places.is_empty() {
                    return Err(broken("boş öznitelik yerleri"));
                }
            }
            let parameters = if has(3) {
                let text = c.text(|| place("parameters"))?;
                let values: std::collections::BTreeMap<String, kentos_contracts::ParamValue> =
                    serde_json::from_str(&text)
                        .map_err(|_| broken("parametre değerleri okunamadı"))?;
                if values.is_empty() {
                    return Err(broken("boş parametre değerleri"));
                }
                values
            } else {
                Default::default()
            };
            let clipping = if has(4) {
                let text = c.text(|| place("clipping"))?;
                let clip: kentos_contracts::InsertClip =
                    serde_json::from_str(&text).map_err(|_| broken("kırpma sınırı okunamadı"))?;
                if clip.problem().is_some() {
                    return Err(broken("kırpma sınırı geçersiz"));
                }
                Some(clip)
            } else {
                None
            };
            let arch = if has(5) {
                let text = c.text(|| place("arch"))?;
                let arch: kentos_contracts::ArchInfo = serde_json::from_str(&text)
                    .map_err(|_| broken("yerleştirmenin katı ve tadilat durumu okunamadı"))?;
                if arch.is_empty() {
                    return Err(broken("boş kat ve tadilat durumu"));
                }
                arch
            } else {
                Default::default()
            };
            let annotative = if has(6) {
                let text = c.text(|| place("annotative"))?;
                Some(
                    serde_json::from_str(&text)
                        .map_err(|_| broken("yerleştirmenin ölçekleri okunamadı"))?,
                )
            } else {
                None
            };
            Entity::Insert(InsertEntity {
                annotative,
                arch: arch.into(),
                clipping,
                parameters,
                attribute_places,
                base,
                block,
                p,
                scale,
                y_scale,
                rotation,
                mirror: has(0),
                z: c.plane_z(has(7))?,
            })
        }
        _ => {
            let pts = c.points()?;
            let (height, rotation) = (c.float()?, c.float()?);
            let text = if has(0) {
                Some(c.text(|| place("text"))?)
            } else {
                None
            };
            let arrow = if has(1) {
                let v = c.usize()?;
                Some(
                    *LeaderArrow::ALL
                        .get(v)
                        .ok_or_else(|| broken(&format!("kılavuz oku {v}")))?,
                )
            } else {
                None
            };
            let arrow_size = if has(3) { Some(c.float()?) } else { None };
            let annotative: Option<Box<kentos_contracts::Annotative>> = if has(4) {
                let t = c.text(|| place("annotative"))?;
                Some(serde_json::from_str(&t).map_err(|_| broken("kılavuzun ölçekleri"))?)
            } else {
                None
            };
            let more: Multileader = if has(5) {
                let t = c.text(|| place("arms"))?;
                serde_json::from_str(&t).map_err(|_| broken("kılavuzun kolları"))?
            } else {
                Multileader::default()
            };
            Entity::Leader(LeaderEntity {
                tip: more.tip.map(Box::new),
                leader_style: more.leader_style,
                blocks: more.blocks,
                arms: more.arms,
                annotative,
                base,
                pts,
                text,
                height,
                rotation,
                arrow,
                arrow_size,
                mask: has(2),
                z: c.plane_z(has(6))?,
            })
        }
    })
}
