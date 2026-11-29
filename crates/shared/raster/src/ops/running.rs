//! An operation job run: its steps, its raster and table blocks and its end (ops.rs's OpsJob).

use super::*;

impl OpsJob {
    /// Works out the next block; gives the bytes to append.
    pub fn step(&mut self) -> Result<Vec<u8>, String> {
        if self.done() {
            return Ok(Vec::new());
        }
        if let Work::Hydro(h) = &mut self.work
            && !h.reading()
        {
            // The DEM is in memory: a stage of the work, or the result's next strip.
            if h.emitting() {
                let kind = self.kind.ok_or("Sonuç rasteri yok.")?;
                let n = TILE.min(self.grid.height - self.next.min(self.grid.height));
                let strip = h.strip(n, kind.sample);
                self.next += n;
                let bytes = match self.out.as_mut() {
                    Some(out) => out.push(Rows::Any(&strip), n)?,
                    None => Vec::new(),
                };
                if h.done() {
                    self.notes.hydro = h.notes.clone();
                }
                return Ok(bytes);
            }
            h.step()?;
            if h.emitting() {
                self.next = 0;
            }
            if h.done() {
                self.notes.hydro = h.notes.clone();
            }
            return Ok(Vec::new());
        }
        if let Work::Distance(d) = &mut self.work
            && !d.reading()
        {
            // The raster is in memory: a stage of the work, or the result's next strip.
            if d.emitting() {
                let kind = self.kind.ok_or("Sonuç rasteri yok.")?;
                let n = TILE.min(self.grid.height - self.next.min(self.grid.height));
                let strip = d.strip(n, kind.sample);
                self.next += n;
                let bytes = match self.out.as_mut() {
                    Some(out) => out.push(Rows::Any(&strip), n)?,
                    None => Vec::new(),
                };
                if d.done() {
                    self.notes.distance = d.notes.clone();
                }
                return Ok(bytes);
            }
            d.step()?;
            if d.emitting() {
                self.next = 0;
            }
            if d.done() {
                self.notes.distance = d.notes.clone();
            }
            return Ok(Vec::new());
        }
        let rect = self.rect();
        let (c0, c1, y0, y1) = rect;
        let n = y1 - y0;
        let bw = (c1 - c0) as usize;
        let regions = self.regions(rect);
        if matches!(self.work, Work::Distance(_)) {
            // The cost raster (or the sources') and the surface read onto the grid.
            let mut views: Vec<Option<View>> = vec![None; self.inputs.len()];
            for (k, r) in regions {
                views[k] = Some(self.inputs[k].view(r, self.threads)?);
            }
            // The cost raster's cells by the grid's (an analysis area's corner off its first cell).
            if let Some(Some(v)) = views.first_mut() {
                v.x -= self.offset.0;
                v.y -= self.offset.1;
            }
            if let Work::Distance(d) = &mut self.work {
                d.block(
                    rect,
                    views.first().and_then(Option::as_ref),
                    views.get(1).and_then(Option::as_ref),
                );
            }
        } else if matches!(self.work, Work::Vector(_) | Work::Hydro(_)) {
            // The vectorizing and hydrology tools read the file's samples a cell at a time.
            let mut raw = match regions.first() {
                Some(&(k, r)) => self.inputs[k].raw(r)?,
                None => Raw::empty(),
            };
            // The input's cells by the grid's (an analysis area's corner off its first cell).
            raw.x -= self.offset.0;
            raw.y -= self.offset.1;
            match &mut self.work {
                Work::Vector(v) => v.block(rect, &raw)?,
                Work::Hydro(h) => h.block(rect, &raw),
                _ => unreachable!(),
            }
        } else if matches!(&self.work, Work::Remote(r) if r.reading()) {
            // A remote sensing tool's training, sample or reference cells.
            let mut views: Vec<Option<View>> = vec![None; self.inputs.len()];
            for (k, r) in regions {
                views[k] = Some(self.inputs[k].view(r, self.threads)?);
            }
            if let Work::Remote(r) = &mut self.work {
                r.read(&views, rect, self.threads);
            }
        } else if matches!(self.work, Work::Copy) {
            // The file's samples copied as they are: no value masked, alpha a band like the others.
            let kind = self.kind.ok_or("Sonuç rasteri yok.")?;
            let mut raw = match regions.first() {
                Some(&(k, r)) => self.inputs[k].raw(r)?,
                None => Raw::empty(),
            };
            raw.x -= self.offset.0;
            raw.y -= self.offset.1;
            let b = kind.bands() as usize;
            let w = self.grid.width as usize;
            let strip = self.strip.get_or_insert_with(|| {
                Samples::filled(kind.sample, n as usize * w * b, kind.fill())
            });
            raw.copy_into(strip, (c0, c1, y0, n), w, b);
        } else if let Some(kind) = self.kind {
            let mut views: Vec<Option<View>> = vec![None; self.inputs.len()];
            for (k, r) in regions {
                views[k] = Some(self.inputs[k].view(r, self.threads)?);
            }
            let b = kind.bands() as usize;
            let mut vals = vec![f64::NAN; n as usize * bw * b];
            self.raster_block(rect, &views, &mut vals)?;
            let w = self.grid.width as usize;
            let strip = self.strip.get_or_insert_with(|| {
                Samples::filled(kind.sample, n as usize * w * b, kind.fill())
            });
            self.notes.empty_cells +=
                put_block(strip, &vals, (c0 as usize, bw, w, b), &kind, self.threads);
        } else {
            let mut views: Vec<Option<View>> = vec![None; self.inputs.len()];
            for (k, r) in regions {
                views[k] = Some(self.inputs[k].view(r, self.threads)?);
            }
            self.table_block(rect, &views);
        }
        self.block += 1;
        if self.block < self.blocks.len() {
            return Ok(Vec::new());
        }
        self.block = 0;
        if let Work::Vector(v) = &mut self.work {
            v.strip_done(y0, n)?;
        }
        self.next += n;
        if self.next >= self.grid.height
            && let Work::Hydro(h) = &mut self.work
        {
            // The DEM read: its work steps from here, no strip written yet.
            h.read_done();
            self.strip = None;
            return Ok(Vec::new());
        }
        if self.next >= self.grid.height
            && let Work::Distance(d) = &mut self.work
        {
            d.read_done()?;
            self.strip = None;
            return Ok(Vec::new());
        }
        if self.next >= self.grid.height
            && let Work::Roc(r) = &mut self.work
        {
            // The presence read: every cell is counted against it in a second pass, or the absence is.
            if r.second {
                r.second_done();
            } else if r.first_done()? {
                self.next = 0;
            }
            return Ok(Vec::new());
        }
        if self.next >= self.grid.height
            && let Work::Remote(r) = &mut self.work
            && r.reading()
        {
            // The model, the clusters or the report; a class raster's pass follows.
            if r.read_done(self.threads)? {
                self.next = 0;
            } else {
                self.notes.remote = r.notes();
            }
            self.strip = None;
            return Ok(Vec::new());
        }
        if self.next >= self.grid.height
            && let Work::Vector(v) = &mut self.work
            && let Some(g) = v.pass_done()?
        {
            // A capture's next pass: a wider window.
            self.grid = g;
            self.next = 0;
            self.blocks = self.plan();
        }
        let bytes = match (self.strip.take(), self.out.as_mut()) {
            (Some(strip), Some(out)) => out.push(Rows::Any(&strip), n)?,
            _ => Vec::new(),
        };
        if self.next >= self.grid.height
            && let Work::Histogram(h) = &mut self.work
            && h.bounds_pass
        {
            // The bounds known, the counting pass reads the strips again.
            h.bounds_pass = false;
            h.out.lo = h.lo;
            h.out.hi = h.hi;
            h.out.valid = 0;
            h.out.empty = 0;
            self.next = 0;
        }
        if self.next >= self.grid.height
            && let Work::QaMask { valued, hidden, .. } = &self.work
        {
            self.notes.remote = RemoteNotes {
                tail: crate::remote::mask::tail(*valued, *hidden),
                warnings: crate::remote::mask::all_hidden(*valued, *hidden)
                    .into_iter()
                    .collect(),
                ..RemoteNotes::default()
            };
        }
        if self.next >= self.grid.height
            && let Work::Remote(r) = &self.work
        {
            self.notes.remote = r.notes();
            if let Some(s) = r.style() {
                self.style = Some(s);
            }
        }
        Ok(bytes)
    }

    /// A raster result's block: rows on the threads, each cell's bands (alpha last) as float64s.
    pub(super) fn raster_block(
        &mut self,
        (c0, c1, y0, y1): (u32, u32, u32, u32),
        views: &[Option<View>],
        vals: &mut [f64],
    ) -> Result<(), String> {
        let kind = self.kind.ok_or("Sonuç rasteri yok.")?;
        let b = kind.bands() as usize;
        let bw = (c1 - c0) as usize;
        let grid = self.grid;
        let inputs = &self.inputs;
        let threads = self.threads;
        let row_len = bw * b;
        let empty = View::default();
        let view = |k: usize| views.get(k).and_then(Option::as_ref).unwrap_or(&empty);
        if let Work::Remote(r) = &self.work {
            let tally = r.block(&grid, inputs, views, (c0, c1, y0, y1), b, threads, vals);
            if let Work::Remote(r) = &mut self.work {
                r.add(tally);
            }
            return Ok(());
        }
        match &self.work {
            // Its strips are made from the file's samples in `step`.
            Work::Copy => {}
            Work::Calc { calc, maps } => {
                let area = {
                    let [_, a, bb, _, c, d] = grid.affine;
                    (a * d - bb * c).abs()
                };
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let refs = calc.refs();
                    let mut cols: Vec<Vec<f64>> = vec![vec![0.0; bw]; refs.len()];
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        for (f, &(input, band)) in refs.iter().enumerate() {
                            sample_row(
                                (&grid, &inputs[input].affine),
                                maps[input],
                                view(input),
                                band,
                                (c0, j),
                                Sampling::Nearest,
                                &mut cols[f],
                            );
                        }
                        let slices: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
                        calc.row(&slices, &grid.affine, (c0, j), area, row);
                    }
                });
            }
            Work::Reclass {
                band,
                rules,
                bounds,
                keep,
            } => {
                let map = mapping(&grid, &inputs[0].affine);
                let v = view(0);
                let unmatched = AtomicU64::new(0);
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let mut missed = 0u64;
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        sample_row(
                            (&grid, &inputs[0].affine),
                            map,
                            v,
                            *band,
                            (c0, j),
                            Sampling::Nearest,
                            row,
                        );
                        for o in row.iter_mut() {
                            *o = match reclass::apply(rules, *bounds, *o) {
                                Some(new) => new.unwrap_or(f64::NAN),
                                None => {
                                    missed += 1;
                                    if *keep { *o } else { f64::NAN }
                                }
                            };
                        }
                    }
                    unmatched.fetch_add(missed, Ordering::Relaxed);
                });
                self.notes.cells += unmatched.into_inner();
            }
            Work::QaMask { rule, maps, .. } => {
                let values = kind.values as usize;
                let (data, qa) = (view(0), view(1));
                let (valued, hidden) = (AtomicU64::new(0), AtomicU64::new(0));
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let mut bands = vec![vec![0.0; bw]; values];
                    let mut q = vec![0.0; bw];
                    let (mut n_valued, mut n_hidden) = (0u64, 0u64);
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        for (bnd, out) in bands.iter_mut().enumerate() {
                            sample_row(
                                (&grid, &inputs[0].affine),
                                maps[0],
                                data,
                                bnd,
                                (c0, j),
                                Sampling::Nearest,
                                out,
                            );
                        }
                        sample_row(
                            (&grid, &inputs[1].affine),
                            maps[1],
                            qa,
                            0,
                            (c0, j),
                            Sampling::Nearest,
                            &mut q,
                        );
                        for c in 0..bw {
                            let has = bands.iter().any(|band| !band[c].is_nan());
                            let hide = has && rule.hides(q[c]);
                            if has {
                                n_valued += 1;
                                n_hidden += u64::from(hide);
                            }
                            for (bnd, band) in bands.iter().enumerate() {
                                row[c * b + bnd] = if hide { f64::NAN } else { band[c] };
                            }
                            if kind.alpha {
                                row[c * b + values] = if has && !hide { 255.0 } else { 0.0 };
                            }
                        }
                    }
                    valued.fetch_add(n_valued, Ordering::Relaxed);
                    hidden.fetch_add(n_hidden, Ordering::Relaxed);
                });
                let (v, h) = (valued.into_inner(), hidden.into_inner());
                if let Work::QaMask { valued, hidden, .. } = &mut self.work {
                    *valued += v;
                    *hidden += h;
                }
            }
            Work::Clip { areas, off } => {
                let (ox, oy) = *off;
                let values = kind.values as usize;
                let near = areas.strip(oy + y0, oy + y1);
                let src = view(0);
                let map = mapping(&grid, &inputs[0].affine);
                let inside = AtomicU64::new(0);
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let (mut spans, mut cuts, mut merged) =
                        (Vec::<Span>::new(), Vec::new(), Vec::new());
                    let mut band_row = vec![0.0; bw];
                    let mut n_in = 0u64;
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        areas.row(oy + j, &near, &mut spans, &mut cuts);
                        union(&spans, &mut merged);
                        row.fill(f64::NAN);
                        for bnd in 0..values {
                            sample_row(
                                (&grid, &inputs[0].affine),
                                map,
                                src,
                                bnd,
                                (c0, j),
                                Sampling::Nearest,
                                &mut band_row,
                            );
                            for &(a, z) in &merged {
                                // Source columns a..z are result columns a − ox .. z − ox.
                                let (lo, hi) = (a.max(ox + c0), z.min(ox + c1));
                                for col in lo..hi.max(lo) {
                                    let q = (col - ox - c0) as usize;
                                    row[q * b + bnd] = band_row[q];
                                    if bnd == 0 {
                                        n_in += 1;
                                    }
                                }
                            }
                        }
                        if kind.alpha {
                            for q in 0..bw {
                                let any = (0..values).any(|bnd| !row[q * b + bnd].is_nan());
                                row[q * b + values] = if any { 255.0 } else { 0.0 };
                            }
                        }
                    }
                    inside.fetch_add(n_in, Ordering::Relaxed);
                });
                self.notes.cells += inside.into_inner();
            }
            Work::Mosaic {
                overlap,
                sampling,
                maps,
            } => {
                let values = kind.values as usize;
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let mut bufs: Vec<Vec<f64>> = vec![vec![0.0; bw]; inputs.len()];
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        for bnd in 0..values {
                            for (q, buf) in bufs.iter_mut().enumerate() {
                                match views.get(q).and_then(Option::as_ref) {
                                    Some(v) => sample_row(
                                        (&grid, &inputs[q].affine),
                                        maps[q],
                                        v,
                                        bnd,
                                        (c0, j),
                                        *sampling,
                                        buf,
                                    ),
                                    None => buf.fill(f64::NAN),
                                }
                            }
                            for i in 0..bw {
                                row[i * b + bnd] = combine(*overlap, bufs.iter().map(|buf| buf[i]));
                            }
                        }
                        if kind.alpha {
                            for i in 0..bw {
                                let any = (0..values).any(|bnd| !row[i * b + bnd].is_nan());
                                row[i * b + values] = if any { 255.0 } else { 0.0 };
                            }
                        }
                    }
                });
            }
            Work::Resample { method, ru, rv } => {
                let values = kind.values as usize;
                let src = view(0);
                let (ru, rv) = (*ru, *rv);
                let map = Mapping::Affine;
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let mut buf = vec![0.0; bw];
                    let mut scratch = resample::Scratch::default();
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        for bnd in 0..values {
                            match method {
                                Method::Point(s) => {
                                    sample_row(
                                        (&grid, &inputs[0].affine),
                                        map,
                                        src,
                                        bnd,
                                        (c0, j),
                                        *s,
                                        &mut buf,
                                    );
                                    for i in 0..bw {
                                        row[i * b + bnd] = buf[i];
                                    }
                                }
                                m => {
                                    for i in 0..bw {
                                        row[i * b + bnd] = resample::area_value(
                                            src,
                                            bnd,
                                            (c0 + i as u32, j),
                                            (ru, rv),
                                            *m,
                                            &mut scratch,
                                        );
                                    }
                                }
                            }
                        }
                        if kind.alpha {
                            for i in 0..bw {
                                let any = (0..values).any(|bnd| !row[i * b + bnd].is_nan());
                                row[i * b + values] = if any { 255.0 } else { 0.0 };
                            }
                        }
                    }
                });
            }
            Work::Focal { focal, band } => {
                let src = view(0);
                let region = Region {
                    x0: src.x,
                    y0: src.y,
                    w: src.w as usize,
                    h: src.h as usize,
                    v: src.bands.get(*band).map_or(&[][..], Vec::as_slice),
                };
                let input = &inputs[0];
                // The input's cells under the grid's: an analysis area's corner off its first cell.
                let (dx, dy) = (self.offset.0 as u32, self.offset.1 as u32);
                focal.block(
                    &region,
                    (input.width, input.height),
                    (c0 + dx, c1 + dx, y0 + dy, y1 - y0),
                    threads,
                    vals,
                );
            }
            Work::Cells {
                band,
                stat,
                ignore,
                maps,
            } => {
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let mut bufs: Vec<Vec<f64>> = vec![vec![0.0; bw]; inputs.len()];
                    let mut values = Vec::with_capacity(inputs.len());
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        for (q, buf) in bufs.iter_mut().enumerate() {
                            match views.get(q).and_then(Option::as_ref) {
                                Some(v) => sample_row(
                                    (&grid, &inputs[q].affine),
                                    maps[q],
                                    v,
                                    *band,
                                    (c0, j),
                                    Sampling::Nearest,
                                    buf,
                                ),
                                None => buf.fill(f64::NAN),
                            }
                        }
                        for (i, o) in row.iter_mut().enumerate() {
                            values.clear();
                            let mut missing = false;
                            for buf in &bufs {
                                let v = buf[i];
                                if v.is_nan() {
                                    missing = true;
                                } else {
                                    values.push(v);
                                }
                            }
                            *o = if missing && !*ignore {
                                f64::NAN
                            } else {
                                cell_stat(*stat, &mut values)
                            };
                        }
                    }
                });
            }
            Work::Suit { cell, band, maps } => {
                // Ağırlıklı çakıştırma's unmatched, off the scale and restricted cells, Bulanık çakıştırma's invalid.
                let counts: [AtomicU64; 4] = Default::default();
                // The sensitivity's parts by their first row, summed in the rows' order afterwards (one answer
                // however many threads).
                let parts: std::sync::Mutex<Vec<(usize, f64, f64, u64)>> =
                    std::sync::Mutex::new(Vec::new());
                par::rows(threads, vals, row_len, &|first, chunk: &mut [f64]| {
                    let mut bufs: Vec<Vec<f64>> = vec![vec![0.0; bw]; inputs.len()];
                    let mut mu = Vec::with_capacity(inputs.len());
                    let mut met = [0u64; 4];
                    let mut sens = (0.0f64, 0.0f64, 0u64);
                    for (k, row) in chunk.chunks_mut(row_len).enumerate() {
                        let j = y0 + (first + k) as u32;
                        for (q, buf) in bufs.iter_mut().enumerate() {
                            match views.get(q).and_then(Option::as_ref) {
                                Some(v) => sample_row(
                                    (&grid, &inputs[q].affine),
                                    maps[q],
                                    v,
                                    *band,
                                    (c0, j),
                                    Sampling::Nearest,
                                    buf,
                                ),
                                None => buf.fill(f64::NAN),
                            }
                        }
                        for (i, o) in row.iter_mut().enumerate() {
                            *o = suit_cell(cell, &bufs, i, &mut mu, &mut met, &mut sens);
                        }
                    }
                    for (c, m) in counts.iter().zip(met) {
                        c.fetch_add(m, Ordering::Relaxed);
                    }
                    if sens.2 > 0 {
                        parts
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .push((first, sens.0, sens.1, sens.2));
                    }
                });
                let [unmatched, outside, restricted, invalid] = counts.map(AtomicU64::into_inner);
                let mut parts = parts
                    .into_inner()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                parts.sort_by_key(|p| p.0);
                if matches!(cell, SuitCell::Sum(_) | SuitCell::Overlay(_)) {
                    let s = self
                        .notes
                        .suit
                        .sensitivity
                        .get_or_insert_with(Sensitivity::default);
                    for (_, largest, sum, n) in parts {
                        // The running mean over the cells so far, block by block in the rows' order.
                        let all = s.cells + n;
                        s.mean = (s.mean * s.cells as f64 + sum) / all as f64;
                        s.largest = s.largest.max(largest);
                        s.cells = all;
                    }
                }
                let n = &mut self.notes.suit;
                n.unmatched += unmatched;
                n.outside += outside;
                n.restricted += restricted;
                n.invalid += invalid;
            }
            Work::Zonal { .. }
            | Work::Histogram(_)
            | Work::Vector(_)
            | Work::Hydro(_)
            | Work::Distance(_)
            | Work::Roc(_)
            | Work::Weights
            | Work::Remote(_) => {}
        }
        Ok(())
    }

    /// A table's block: the zones' sums or the histogram's counts, row by row in order.
    pub(super) fn table_block(
        &mut self,
        (c0, c1, y0, y1): (u32, u32, u32, u32),
        views: &[Option<View>],
    ) {
        let empty = View::default();
        let src = views.first().and_then(Option::as_ref).unwrap_or(&empty);
        let grid = self.grid;
        let input_affine = self.inputs[0].affine;
        let threads = self.threads;
        let bw = (c1 - c0) as usize;
        let rows: Vec<u32> = (y0..y1).collect();
        match &mut self.work {
            Work::Roc(r) => {
                let map = mapping(&grid, &input_affine);
                let band = r.band;
                r.block((c0, c1), &rows, threads, &|j, out: &mut [f64]| {
                    sample_row(
                        (&grid, &input_affine),
                        map,
                        src,
                        band,
                        (c0, j),
                        Sampling::Nearest,
                        out,
                    )
                });
            }
            Work::Zonal {
                areas,
                band,
                zones,
                values,
                ..
            } => {
                let near = areas.strip(y0, y1);
                let keep = values.is_some();
                let map = mapping(&grid, &input_affine);
                let band = *band;
                let areas = &*areas;
                // Each row's sums by zone, then joined in the rows' order.
                let made: Vec<Vec<(u32, Moments, Vec<f64>)>> = par::map(threads, &rows, &|&j| {
                    let mut spans = Vec::new();
                    let mut cuts = Vec::new();
                    areas.row(j, &near, &mut spans, &mut cuts);
                    let mut line = vec![0.0; bw];
                    sample_row(
                        (&grid, &input_affine),
                        map,
                        src,
                        band,
                        (c0, j),
                        Sampling::Nearest,
                        &mut line,
                    );
                    let mut out: Vec<(u32, Moments, Vec<f64>)> = Vec::new();
                    for s in &spans {
                        let (a, z) = (s.i0.max(c0), s.i1.min(c1));
                        if a >= z {
                            continue;
                        }
                        if out.last().is_none_or(|l| l.0 != s.object) {
                            out.push((s.object, Moments::default(), Vec::new()));
                        }
                        let Some(entry) = out.last_mut() else {
                            continue;
                        };
                        for i in a..z {
                            let v = line[(i - c0) as usize];
                            if !v.is_nan() {
                                entry.1.push(v);
                                if keep {
                                    entry.2.push(v);
                                }
                            }
                        }
                    }
                    out
                });
                for row in made {
                    for (z, m, vs) in row {
                        zones[z as usize].merge(&m);
                        if let Some(all) = values.as_mut() {
                            all[z as usize].extend(vs);
                        }
                    }
                }
            }
            Work::Histogram(h) => {
                let map = mapping(&grid, &input_affine);
                let band = h.band;
                if h.bounds_pass {
                    let made: Vec<(f64, f64, u64, u64)> = par::map(threads, &rows, &|&j| {
                        let mut line = vec![0.0; bw];
                        sample_row(
                            (&grid, &input_affine),
                            map,
                            src,
                            band,
                            (c0, j),
                            Sampling::Nearest,
                            &mut line,
                        );
                        let (mut lo, mut hi, mut valid, mut empty) =
                            (f64::INFINITY, f64::NEG_INFINITY, 0, 0);
                        for &v in &line {
                            if v.is_nan() {
                                empty += 1;
                            } else {
                                valid += 1;
                                lo = lo.min(v);
                                hi = hi.max(v);
                            }
                        }
                        (lo, hi, valid, empty)
                    });
                    for (lo, hi, valid, empty) in made {
                        h.lo = h.lo.min(lo);
                        h.hi = h.hi.max(hi);
                        h.out.valid += valid;
                        h.out.empty += empty;
                    }
                } else {
                    let (lo, hi, bins) = (h.lo, h.hi, h.bins);
                    let made: Vec<(Vec<u64>, u64, u64, u64, u64)> =
                        par::map(threads, &rows, &|&j| {
                            let mut line = vec![0.0; bw];
                            sample_row(
                                (&grid, &input_affine),
                                map,
                                src,
                                band,
                                (c0, j),
                                Sampling::Nearest,
                                &mut line,
                            );
                            let mut counts = vec![0u64; bins as usize];
                            let (mut below, mut above, mut valid, mut empty) = (0, 0, 0, 0);
                            for &v in &line {
                                if v.is_nan() {
                                    empty += 1;
                                    continue;
                                }
                                valid += 1;
                                if v < lo {
                                    below += 1;
                                } else if v > hi {
                                    above += 1;
                                } else {
                                    counts[bin_of(v, lo, hi, bins)] += 1;
                                }
                            }
                            (counts, below, above, valid, empty)
                        });
                    for (counts, below, above, valid, empty) in made {
                        for (t, c) in h.out.counts.iter_mut().zip(counts) {
                            *t += c;
                        }
                        h.out.below += below;
                        h.out.above += above;
                        h.out.valid += valid;
                        h.out.empty += empty;
                    }
                }
            }
            _ => {}
        }
    }

    /// The result: the GeoTIFF's last pieces, the zones' figures or the histogram.
    pub fn finish(self) -> Result<OpsFinished, String> {
        if !self.done() {
            return Err("Çözümleme bitmeden bırakıldı.".into());
        }
        match self.work {
            Work::Zonal {
                zones,
                values,
                stat,
                cell_area,
                ..
            } => {
                let mut values = values;
                Ok(OpsFinished::Zones(
                    zones
                        .into_iter()
                        .enumerate()
                        .map(|(z, m)| {
                            let value = match stat {
                                Stat::Area => Some(m.n as f64 * cell_area),
                                s if s.orders() => {
                                    values.as_mut().and_then(|all| order_stat(&mut all[z], s))
                                }
                                s => m.stat(s),
                            };
                            ZoneFigures { moments: m, value }
                        })
                        .collect(),
                ))
            }
            Work::Histogram(h) => Ok(OpsFinished::Histogram(h.out)),
            Work::Roc(r) => Ok(OpsFinished::Roc(r.finish()?)),
            Work::Weights => Ok(OpsFinished::Weights),
            Work::Remote(r) if r.report() => Ok(OpsFinished::Report),
            Work::Vector(v) => Ok(OpsFinished::Features(v.finish()?)),
            Work::Hydro(mut h) if h.tool().raster(RasterSample::F32).is_none() => {
                Ok(OpsFinished::Features(h.finish()?))
            }
            Work::Distance(mut d) if !d.tool().raster() => Ok(OpsFinished::Features(d.finish()?)),
            _ => {
                let out = self.out.ok_or("Sonuç rasteri yok.")?;
                let (tail, header) = out.finish()?;
                Ok(OpsFinished::Raster { tail, header })
            }
        }
    }
}
