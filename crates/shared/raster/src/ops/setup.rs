//! An operation job set up from its spec: its inputs read, its grid and its work chosen (ops.rs's OpsJob).

use super::*;

impl OpsJob {
    /// A run of `spec` over the opened inputs (in `spec.inputs`' order) and
    /// `shapes` (the mask's or the zones' objects), its rows on `threads`;
    /// the bytes to write first (none for a table).
    pub fn new(
        inputs: Vec<Input>,
        spec: &OpsSpec,
        shapes: Vec<Shape>,
        threads: usize,
    ) -> Result<(OpsJob, Vec<u8>), String> {
        if inputs.is_empty() {
            return Err("Raster seçin.".into());
        }
        if inputs.len() > MOST_INPUTS {
            return Err(format!(
                "En çok {MOST_INPUTS} raster birlikte işlenir; {} raster seçili.",
                inputs.len()
            ));
        }
        if inputs.len() != spec.inputs.len() {
            return Err("Rasterlerin ayarları eksik verildi.".into());
        }
        for input in &inputs {
            let (w, h) = (input.width, input.height);
            if w > crate::job::MOST_WIDTH || u64::from(w) * u64::from(h) > crate::job::MOST_CELLS {
                return Err(format!(
                    "Raster çözümleme için çok büyük ({w} × {h}): genişlik en çok {}, hücre sayısı en çok 2³¹. Rasteri parçalara bölün.",
                    crate::job::MOST_WIDTH
                ));
            }
        }
        let first = &inputs[0];
        let first_style = spec.inputs[0].style.as_ref();
        let env = &spec.environment;
        let mut offset = (0i64, 0i64);
        // A tool that reads its input's cells as they are: the area only, on the input's own cells.
        let on_cells = |what: &str, base: Grid, offset: &mut (i64, i64)| -> Result<Grid, String> {
            if env.regrids() {
                return Err(format!(
                    "{what} rasterin kendi hücreleriyle çalışır: hücre boyu ve hizalama ortamı için girdiyi önce Yeniden örnekle ile o ızgaraya getirin."
                ));
            }
            let g = env.grid(&base)?;
            match mapping(&g, &first.affine) {
                Mapping::Offset(k, l) => {
                    *offset = (k, l);
                    Ok(g)
                }
                Mapping::Affine => Err(format!(
                    "{what}: analiz alanı rasterin hücrelerine oturmadı."
                )),
            }
        };
        let no_environment = |what: &str| -> Result<(), String> {
            if env.area.is_some() || env.regrids() {
                return Err(format!(
                    "{what} analiz ortamının alanını, hücre boyunu ve hizalamasını almaz; ortamı boşaltın."
                ));
            }
            Ok(())
        };
        let float_of = |s: FloatSample| match s {
            FloatSample::F32 => RasterSample::F32,
            FloatSample::F64 => RasterSample::F64,
        };
        let float_kind = |sample| Kind {
            sample,
            values: 1,
            alpha: false,
            nodata: Some(f64::NAN),
        };
        let wide = |inputs: &[&Input]| {
            if inputs.iter().any(|i| i.sample == RasterSample::F64) {
                RasterSample::F64
            } else {
                RasterSample::F32
            }
        };
        let names: Vec<String> = spec.inputs.iter().map(|i| i.name.clone()).collect();
        let mut suit_notes = SuitNotes::default();
        let (grid, work, kind, style) = match &spec.tool {
            OpsTool::Calculator {
                expression,
                empty,
                sample,
            } => {
                let names: Vec<(String, u32)> = spec
                    .inputs
                    .iter()
                    .zip(&inputs)
                    .map(|(s, i)| (s.name.clone(), i.values()))
                    .collect();
                let empty = match empty {
                    EmptyName::Propagate => Empty::Propagate,
                    EmptyName::Expression => Empty::Expression,
                };
                let calc = Calc::new(expression, &names, empty)?;
                let grid = env.grid(&inputs[calc.grid_input()].grid())?;
                let maps = inputs.iter().map(|i| mapping(&grid, &i.affine)).collect();
                (
                    grid,
                    Work::Calc {
                        calc: Box::new(calc),
                        maps,
                    },
                    Some(float_kind(float_of(*sample))),
                    Some(ramp_style("Viridis")),
                )
            }
            OpsTool::Reclassify {
                band,
                table,
                bounds,
                unmatched,
                sample,
            } => {
                let b = band_index(first, *band)?;
                let rules = reclass::parse(table)?;
                let (sample, nodata, range) = match sample {
                    ClassSample::F32 => (RasterSample::F32, f64::NAN, None),
                    ClassSample::I32 => (
                        RasterSample::I32,
                        -2_147_483_648.0,
                        Some((-2_147_483_647.0, 2_147_483_647.0)),
                    ),
                    ClassSample::U8 => (RasterSample::U8, 255.0, Some((0.0, 254.0))),
                };
                if let Some((lo, hi)) = range
                    && let Some(v) = reclass::new_values(&rules)
                        .map(|v| v.round())
                        .find(|v| *v < lo || *v > hi)
                {
                    return Err(format!(
                        "Yeni değer {v} seçilen türe sığmıyor ({lo} ile {hi} arası olmalı); Ondalık 32 bit'i seçin."
                    ));
                }
                (
                    env.grid(&first.grid())?,
                    Work::Reclass {
                        band: b,
                        rules,
                        bounds: match bounds {
                            BoundsName::UpperClosed => Bounds::UpperClosed,
                            BoundsName::LowerClosed => Bounds::LowerClosed,
                        },
                        keep: *unmatched == Unmatched::Keep,
                    },
                    Some(Kind {
                        sample,
                        values: 1,
                        alpha: false,
                        nodata: Some(nodata),
                    }),
                    Some(ramp_style("Spektral")),
                )
            }
            OpsTool::QaMask { rule } => {
                if inputs.len() != 2 {
                    return Err(
                        "Kalite maskesi bir veri rasteri ve bir kalite rasteri ister.".into(),
                    );
                }
                let rule = crate::remote::mask::parse(rule)?;
                let grid = env.grid(&first.grid())?;
                let maps = inputs.iter().map(|i| mapping(&grid, &i.affine)).collect();
                let (nodata, alpha) =
                    empty_of(first.sample, first.values(), first.alpha, first.nodata);
                let kind = Kind {
                    sample: first.sample,
                    values: first.values(),
                    alpha,
                    nodata,
                };
                (
                    grid,
                    Work::QaMask {
                        rule,
                        maps,
                        valued: 0,
                        hidden: 0,
                    },
                    Some(kind),
                    Some(kept_style(first_style, &kind)),
                )
            }
            OpsTool::ClipByMask { crop } => {
                let source = first.grid();
                let areas = Areas::new(&source, &shapes);
                let (i0, i1, j0, j1) = if *crop {
                    areas.inside_box().ok_or(
                        "Maske rasterle kesişmiyor: maskenin içinde rasterin hiçbir hücre merkezi yok.",
                    )?
                } else {
                    (0, source.width, 0, source.height)
                };
                let (x0, y0) = point_of(&source.affine, f64::from(i0), f64::from(j0));
                let [_, a, b, _, c, d] = source.affine;
                let grid = on_cells(
                    "Maskeyle kırp",
                    Grid::of([x0, a, b, y0, c, d], i1 - i0, j1 - j0)?,
                    &mut offset,
                )?;
                // The mask's cells are the source's: the grid's first cell there.
                let (i0, j0) = (offset.0 as u32, offset.1 as u32);
                offset = (0, 0);
                let (nodata, alpha) =
                    empty_of(first.sample, first.values(), first.alpha, first.nodata);
                let kind = Kind {
                    sample: first.sample,
                    values: first.values(),
                    alpha,
                    nodata,
                };
                (
                    grid,
                    Work::Clip {
                        areas,
                        off: (i0, j0),
                    },
                    Some(kind),
                    Some(kept_style(first_style, &kind)),
                )
            }
            OpsTool::Mosaic { overlap, sampling } => {
                if inputs.len() < 2 {
                    return Err("Mozaik en az iki raster ister.".into());
                }
                if let Some(other) = inputs
                    .iter()
                    .find(|i| i.values() != first.values() || i.sample != first.sample)
                {
                    return Err(format!(
                        "Mozaiğin rasterleri aynı türde olmalı: ilki {} bantlı {:?}, biri {} bantlı {:?}.",
                        first.values(),
                        first.sample,
                        other.values(),
                        other.sample
                    ));
                }
                let grid = env.grid(&union_grid(&inputs)?)?;
                let maps = inputs.iter().map(|i| mapping(&grid, &i.affine)).collect();
                let alpha_in = inputs.iter().any(|i| i.alpha);
                let (nodata, alpha) =
                    empty_of(first.sample, first.values(), alpha_in, first.nodata);
                let kind = Kind {
                    sample: first.sample,
                    values: first.values(),
                    alpha,
                    nodata,
                };
                (
                    grid,
                    Work::Mosaic {
                        overlap: *overlap,
                        sampling: *sampling,
                        maps,
                    },
                    Some(kind),
                    Some(kept_style(first_style, &kind)),
                )
            }
            OpsTool::Resample { cell, method } => {
                no_environment("Yeniden örnekle")?;
                let (grid, ru, rv) = resample::grid_of(&first.grid(), *cell)?;
                let method = match method {
                    MethodName::Nearest => Method::Point(Sampling::Nearest),
                    MethodName::Bilinear => Method::Point(Sampling::Bilinear),
                    MethodName::Cubic => Method::Point(Sampling::Cubic),
                    MethodName::Mean => Method::Mean,
                    MethodName::Mode => Method::Mode,
                    MethodName::Min => Method::Min,
                    MethodName::Max => Method::Max,
                };
                let (nodata, alpha) =
                    empty_of(first.sample, first.values(), first.alpha, first.nodata);
                let kind = Kind {
                    sample: first.sample,
                    values: first.values(),
                    alpha,
                    nodata,
                };
                (
                    grid,
                    Work::Resample { method, ru, rv },
                    Some(kind),
                    Some(kept_style(first_style, &kind)),
                )
            }
            OpsTool::Copy {} => {
                let kind = Kind {
                    sample: first.sample,
                    values: first.values(),
                    alpha: first.alpha,
                    nodata: first.nodata,
                };
                (
                    on_cells("COG olarak kaydet", first.grid(), &mut offset)?,
                    Work::Copy,
                    Some(kind),
                    Some(kept_style(first_style, &kind)),
                )
            }
            OpsTool::ZonalStatistics { band, stat } => {
                let b = band_index(first, *band)?;
                let grid = env.grid(&first.grid())?;
                let areas = Areas::new(&grid, &shapes);
                let [_, a, bb, _, c, d] = grid.affine;
                let zones = vec![Moments::default(); shapes.len()];
                let values = stat.orders().then(|| vec![Vec::new(); shapes.len()]);
                (
                    grid,
                    Work::Zonal {
                        areas,
                        band: b,
                        stat: *stat,
                        zones,
                        values,
                        cell_area: (a * d - bb * c).abs(),
                    },
                    None,
                    None,
                )
            }
            OpsTool::Histogram {
                band,
                bins,
                min,
                max,
            } => {
                let b = band_index(first, *band)?;
                if !(1..=1000).contains(bins) {
                    return Err("Aralık sayısı 1 ile 1000 arasında olmalı.".into());
                }
                let given =
                    match (min, max) {
                        (Some(lo), Some(hi)) if lo.is_finite() && hi.is_finite() && lo <= hi => {
                            Some((*lo, *hi))
                        }
                        (Some(_), Some(_)) => {
                            return Err("En küçük en büyükten büyük olamaz.".into());
                        }
                        (None, None) => None,
                        _ => return Err(
                            "En küçük ve en büyük birlikte verilmeli ya da ikisi de boş kalmalı."
                                .into(),
                        ),
                    };
                let (lo, hi) = given.unwrap_or((f64::INFINITY, f64::NEG_INFINITY));
                (
                    env.grid(&first.grid())?,
                    Work::Histogram(Box::new(Hist {
                        band: b,
                        bins: *bins,
                        lo,
                        hi,
                        bounds_pass: given.is_none(),
                        two_pass: given.is_none(),
                        out: Histogram {
                            lo,
                            hi,
                            counts: vec![0; *bins as usize],
                            below: 0,
                            above: 0,
                            valid: 0,
                            empty: 0,
                        },
                    })),
                    None,
                    None,
                )
            }
            OpsTool::FocalStatistics {
                band,
                shape,
                width,
                height,
                radius,
                inner,
                stat,
                ignore,
            } => {
                let b = band_index(first, *band)?;
                let window = match shape {
                    ShapeName::Rect => Window::rect(*width, *height)?,
                    ShapeName::Circle => Window::circle(*radius)?,
                    ShapeName::Ring => Window::ring(*inner, *radius)?,
                };
                let focal = Focal::new(window, *stat, *ignore)?;
                (
                    on_cells("Komşuluk istatistiği", first.grid(), &mut offset)?,
                    Work::Focal { focal, band: b },
                    Some(float_kind(wide(&[first]))),
                    Some(ramp_style("Viridis")),
                )
            }
            OpsTool::ToPolygons { .. }
            | OpsTool::ToLines { .. }
            | OpsTool::ToPoints { .. }
            | OpsTool::CaptureLine { .. }
            | OpsTool::CloseArea { .. } => {
                no_environment("Rasterden vektöre çevirme")?;
                let tool = vector_tool(&spec.tool, first)?;
                let (work, grid) = VectorWork::new(tool, first, threads)?;
                (grid, Work::Vector(Box::new(work)), None, None)
            }
            OpsTool::Fill { .. }
            | OpsTool::FlowDirection { .. }
            | OpsTool::FlowAccumulation { .. }
            | OpsTool::Wetness { .. }
            | OpsTool::PourPoint { .. }
            | OpsTool::Watershed { .. }
            | OpsTool::Basins { .. }
            | OpsTool::Streams { .. } => {
                let (tool, band) = hydro_tool(&spec.tool)?.ok_or("Hidroloji aracı bilinmiyor.")?;
                let b = band_index(first, band)?;
                let grid = on_cells("Hidroloji", first.grid(), &mut offset)?;
                let kind = tool.raster(first.sample).map(|(sample, nodata)| Kind {
                    sample,
                    values: 1,
                    alpha: false,
                    nodata: Some(nodata),
                });
                let style = kind.map(|k| hydro_style(&tool, first_style, &k));
                let work = HydroWork::new(
                    tool,
                    b,
                    first.sample,
                    (grid.width, grid.height),
                    grid.affine,
                    spec.geographic,
                    &shapes,
                    threads,
                )?;
                (grid, Work::Hydro(Box::new(work)), kind, style)
            }
            OpsTool::Distance { .. }
            | OpsTool::CostDistance { .. }
            | OpsTool::CostPath { .. }
            | OpsTool::CostCorridor { .. } => {
                let (tool, band, sample) =
                    distance_tool(&spec.tool).ok_or("Uzaklık aracı bilinmiyor.")?;
                let b = band_index(first, band)?;
                let surface = match tool {
                    DistanceTool::Euclid { .. } => {
                        if inputs.len() > 1 {
                            return Err(
                                "Uzaklık yüzeyi tek raster ister: kaynakların rasteri.".into()
                            );
                        }
                        None
                    }
                    _ => {
                        if inputs.len() > 2 {
                            return Err(
                                "En çok iki raster: maliyet rasteri ve yükseklik modeli.".into()
                            );
                        }
                        inputs.get(1).map(|i| i.affine)
                    }
                };
                let grid = on_cells("Uzaklık ve maliyet", first.grid(), &mut offset)?;
                let kind = tool.raster().then_some(Kind {
                    sample,
                    values: 1,
                    alpha: false,
                    nodata: Some(f64::NAN),
                });
                let style = kind.map(|_| distance_style(&tool));
                let work = DistanceWork::new(
                    tool,
                    b,
                    grid,
                    spec.geographic,
                    surface,
                    shapes.clone(),
                    threads,
                )?;
                (grid, Work::Distance(Box::new(work)), kind, style)
            }
            OpsTool::CellStatistics { band, stat, ignore } => {
                if inputs.len() < 2 {
                    return Err("Hücre istatistiği en az iki raster ister.".into());
                }
                if *stat == Stat::Area {
                    return Err("Hücre istatistiği alan vermez.".into());
                }
                let b = band_index(first, *band)?;
                for i in &inputs {
                    band_index(i, *band)?;
                }
                let grid = env.grid(&union_grid(&inputs)?)?;
                let maps = inputs.iter().map(|i| mapping(&grid, &i.affine)).collect();
                let all: Vec<&Input> = inputs.iter().collect();
                (
                    grid,
                    Work::Cells {
                        band: b,
                        stat: *stat,
                        ignore: *ignore,
                        maps,
                    },
                    Some(float_kind(wide(&all))),
                    Some(ramp_style("Viridis")),
                )
            }
            OpsTool::FuzzyMembership {
                band,
                function,
                low,
                high,
                exponent,
                midpoint,
                spread,
                steep,
                sample,
            } => {
                if inputs.len() > 1 {
                    return Err(format!(
                        "{} raster seçili; Bulanık üyelik tek raster ister.",
                        inputs.len()
                    ));
                }
                let b = band_index(first, *band)?;
                let m = Membership::new(
                    function,
                    (*low, *high, *exponent),
                    (*midpoint, *spread, *steep),
                )?;
                let grid = first.grid();
                (
                    grid,
                    Work::Suit {
                        cell: SuitCell::Membership(m),
                        band: b,
                        maps: vec![mapping(&grid, &first.affine)],
                    },
                    Some(float_kind(float_of(*sample))),
                    Some(suit_style(Some((0.0, 1.0)), false)),
                )
            }
            OpsTool::FuzzyOverlay {
                band,
                op,
                gamma,
                sample,
            } => {
                if inputs.len() < 2 {
                    return Err("Bulanık çakıştırma en az iki raster ister.".into());
                }
                let op = FuzzyOp::new(op, *gamma)?;
                let (grid, b, maps) = suit_inputs(&inputs, *band, env)?;
                (
                    grid,
                    Work::Suit {
                        cell: SuitCell::Fuzzy(op),
                        band: b,
                        maps,
                    },
                    Some(float_kind(float_of(*sample))),
                    Some(suit_style(Some((0.0, 1.0)), false)),
                )
            }
            OpsTool::WeightedSum {
                band,
                weights,
                sample,
            } => {
                let given: BTreeMap<String, f64> = weights
                    .iter()
                    .filter_map(|(k, v)| v.map(|v| (k.clone(), v)))
                    .collect();
                let w = sum_weights(&names, &given)?;
                let (grid, b, maps) = suit_inputs(&inputs, *band, env)?;
                (
                    grid,
                    Work::Suit {
                        cell: SuitCell::Sum(w),
                        band: b,
                        maps,
                    },
                    Some(float_kind(float_of(*sample))),
                    Some(suit_style(None, false)),
                )
            }
            OpsTool::WeightedOverlay {
                band,
                low,
                high,
                influence,
                classes,
                bounds,
            } => {
                if inputs.len() < 2 {
                    return Err("Ağırlıklı çakıştırma en az iki raster ister.".into());
                }
                let influence: BTreeMap<String, f64> = influence
                    .iter()
                    .filter_map(|(k, v)| v.map(|v| (k.clone(), v)))
                    .collect();
                let classes: BTreeMap<String, String> = classes
                    .iter()
                    .filter_map(|(k, v)| v.clone().map(|v| (k.clone(), v)))
                    .collect();
                let overlay = Overlay::new(
                    &names,
                    (*low, *high),
                    &influence,
                    &classes,
                    match bounds {
                        BoundsName::UpperClosed => Bounds::UpperClosed,
                        BoundsName::LowerClosed => Bounds::LowerClosed,
                    },
                )?;
                let (grid, b, maps) = suit_inputs(&inputs, *band, env)?;
                let range = ((overlay.lo - 1) as f64, overlay.hi as f64);
                (
                    grid,
                    Work::Suit {
                        cell: SuitCell::Overlay(Box::new(overlay)),
                        band: b,
                        maps,
                    },
                    Some(Kind {
                        sample: RasterSample::I32,
                        values: 1,
                        alpha: false,
                        nodata: Some(-2_147_483_648.0),
                    }),
                    Some(suit_style(Some(range), true)),
                )
            }
            OpsTool::Pairwise {
                band,
                pairs,
                write,
                sample,
            } => {
                let p = pairwise(&names, pairs)?;
                let weights = p.weights.clone();
                suit_notes.pairwise = Some(p);
                if *write {
                    let (grid, b, maps) = suit_inputs(&inputs, *band, env)?;
                    (
                        grid,
                        Work::Suit {
                            cell: SuitCell::Sum(weights),
                            band: b,
                            maps,
                        },
                        Some(float_kind(float_of(*sample))),
                        Some(suit_style(None, false)),
                    )
                } else {
                    (first.grid(), Work::Weights, None, None)
                }
            }
            OpsTool::Roc {
                band,
                first: split,
                absence,
                higher,
            } => {
                if inputs.len() > 1 {
                    return Err(format!(
                        "{} raster seçili; ROC ile doğrulama tek raster ister.",
                        inputs.len()
                    ));
                }
                let b = band_index(first, *band)?;
                let grid = env.grid(&first.grid())?;
                let work = RocWork::new(&grid, b, &shapes, *split as usize, *absence, *higher)?;
                (grid, Work::Roc(Box::new(work)), None, None)
            }
            OpsTool::Composite { .. }
            | OpsTool::Band { .. }
            | OpsTool::Index { .. }
            | OpsTool::Supervised { .. }
            | OpsTool::Unsupervised { .. }
            | OpsTool::Accuracy { .. }
            | OpsTool::Change { .. }
            | OpsTool::Pansharpen { .. } => {
                let tool = remote_tool(&spec.tool)?.ok_or("Uzaktan algılama aracı bilinmiyor.")?;
                let s = RemoteWork::start(tool, &inputs, &names, first_style, &shapes, env)?;
                let kind = s.kind.map(|(sample, values, alpha, nodata)| Kind {
                    sample,
                    values,
                    alpha,
                    nodata,
                });
                (s.grid, Work::Remote(Box::new(s.work)), kind, s.style)
            }
        };
        // The environment's NoData (docs/adr/0643 §1): a raster result's cells without a value take it.
        let (mut kind, mut style) = (kind, style);
        if let (Some(v), Some(k)) = (env.nodata, kind.as_mut()) {
            k.nodata = Some(nodata_for(k.sample, v)?);
            // The look leaves it out as the file's own nodata.
            if let Some(s) = style.as_mut() {
                s.nodata = Some(v);
            }
        }
        if u64::from(grid.width) * u64::from(grid.height) > crate::job::MOST_CELLS
            || grid.width > crate::job::MOST_WIDTH
        {
            return Err(format!(
                "Sonuç çok büyük ({} × {}): genişlik en çok {}, hücre sayısı en çok 2³¹.",
                grid.width,
                grid.height,
                crate::job::MOST_WIDTH
            ));
        }
        let (out, header) = match kind {
            Some(k) => {
                let (o, h) = Out::new(
                    OutSpec {
                        width: grid.width,
                        height: grid.height,
                        bands: k.bands(),
                        sample: k.sample,
                        alpha: k.alpha,
                        nodata: k.nodata,
                        geo: Geo {
                            affine: grid.affine,
                            epsg: spec.epsg,
                            geographic: spec.geographic,
                        },
                    },
                    threads,
                )?;
                (Some(o), h)
            }
            None => (None, Vec::new()),
        };
        let mut job = OpsJob {
            inputs,
            grid,
            work,
            out,
            kind,
            style,
            next: 0,
            block: 0,
            blocks: Vec::new(),
            strip: None,
            threads: threads.max(1),
            notes: Notes {
                suit: suit_notes,
                ..Notes::default()
            },
            offset,
        };
        job.blocks = job.plan();
        Ok((job, header))
    }
}
