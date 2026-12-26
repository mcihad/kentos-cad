//! Texts, tables, dimensions and building objects written (entities.rs's Writer).

use super::*;

impl Writer<'_> {
    pub(super) fn text(&mut self, t: &TextEntity, base: &EntityBase, meta: Meta) -> bool {
        let (value, changed) = text_value(&t.text);
        if t.text.trim().is_empty() {
            self.report.skip("Yazı", "boş yazı yazılmadı", 0);
            return false;
        }
        if !(t.height > 0.0) {
            self.report
                .skip("Yazı", "yazı yüksekliği sıfır ya da negatif; yazılmadı", 0);
            return false;
        }
        if changed {
            self.report.note(
                "Yazı",
                "satır sonları ve denetim karakterleri boşluk oldu (DXF yazısı tek satırdır)",
                0,
            );
        }
        // Its style and slant (docs/adr/0183 §7); Standard is DXF's own default, left unsaid as before styles. Standard
        // is KentOS's own face, which other programs draw as Arial: as wide as KentOS draws it (docs/adr/8046 §2).
        let style = self.styles.text(&t.face).to_owned();
        let fit = (style == "Standard")
            .then(|| super::super::arial_fit(&value, t.face.bold))
            .flatten();
        // Its 40 its capitals' height in its STYLE's face (docs/adr/8046 §3).
        let share = self.styles.share(&style);
        self.begin("TEXT", base);
        self.out.str(100, "AcDbText");
        let justified = Justified {
            p: t.p,
            height: t.height,
            rotation: t.rotation,
            align: t.align,
            width_factor: t.width_factor,
            fit,
            share,
            z: t.z,
        };
        let vertical = self.out.text(&value, &value, &justified);
        if style != "Standard" {
            self.out.str(7, &style);
        }
        if let Some(o) = t.face.oblique.filter(|_| t.face.font.is_some()) {
            self.out.real(51, o);
        }
        self.out.str(100, "AcDbText");
        if vertical != 0 {
            self.out.int(73, vertical);
        }
        self.grow(t.p);
        let mut meta = meta;
        // A Z of 0 is one (docs/adr/9407 decision 27): a reader takes the file's 0 for none unless told.
        meta.z = t.z == Some(0.0);
        meta.face = face_json(&t.face);
        // Its 41 widened for Arial: KentOS reads its own width factor back (docs/adr/8046 §2); its own height when the
        // capitals' does not give it back exactly (§3).
        meta.fit = fit;
        meta.height = super::super::super::capitals::kept(t.height, share);
        // Its own point when the file's, lowered so its baseline stays (§3), does not give it back exactly.
        meta.at = super::super::kept_point(&justified);
        // Its fields in its KENTOS data (docs/adr/0325 §1); TEXT holds their letters.
        if !t.paragraph.fields.is_empty() {
            meta.fields = serde_json::to_string(&t.paragraph.fields).ok();
        }
        self.end(meta);
        true
    }

    /// A table (docs/adr/0184 §7). DXF's ACAD_TABLE needs a table style
    /// object other programs read differently; the table is written as an
    /// anonymous block (*U) of its lines (LINE) and its cells' words (TEXT,
    /// justified as their columns, so that another program's typeface keeps
    /// them in their cells), in its own frame, placed by an INSERT at its top
    /// left corner, turned as it is. The INSERT carries the table's own
    /// fields in KentOS's data: KentOS reads the table back (where the INSERT
    /// is now, as another program may have moved it). A table too large for
    /// that data stays its lines and words, said in the report.
    pub(super) fn table(&mut self, t: &TableEntity) -> bool {
        if self.defining {
            self.report
                .skip("Tablo", "blok tanımında tablo olamaz; yazılmadı", 0);
            return false;
        }
        if let Some((_, why)) = t.problem() {
            self.report.skip("Tablo", &format!("{why} Yazılmadı."), 0);
            return false;
        }
        // Its frame: the corner at the origin, unturned; the INSERT places it.
        let local = TableEntity {
            p: v(0.0, 0.0),
            rotation: 0.0,
            ..t.clone()
        };
        let shape = crate::blocks::core_table(&local);
        let Some(g) = table_geom(&shape) else {
            return false;
        };
        let record = self.handles.take();
        *self.anonymous += 1;
        let name = format!("*U{}", *self.anonymous);
        self.records.push((record, name.clone(), 0));
        self.block_begin(record, &name);
        for [a, b] in g.lines() {
            self.block_line(record, app(a), app(b));
        }
        // Kalın çerçeve: its band's four strips filled, the outline other programs show.
        for strip in g.band_strips() {
            self.block_quad(record, strip.map(app));
        }
        let style = self.styles.text(&t.face).to_owned();
        let (xs, ys) = (edges(&t.columns), edges(&t.rows));
        let h = t.height;
        let mut changed = false;
        // A table in parts or with cells of several lines (docs/adr/1030 §7): each line where the core's layout puts
        // it (its start, left justified), part by part; the heading's copies too.
        let laid = t.breaks.is_some() || t.cells.iter().flatten().any(|w| w.contains('\n'));
        if laid {
            for c in g.layout(kentos_geometry_core::text::Font::DEFAULT).cells {
                let words = t
                    .cells
                    .get(c.row)
                    .and_then(|r| r.get(c.col))
                    .map_or("", String::as_str);
                let line = kentos_geometry_core::geom::table::cell_line(words, c.line);
                if line.trim().is_empty() {
                    continue;
                }
                let (value, lost) = text_value(line);
                changed |= lost;
                // Bold as KentOS lays it out: a heading row's, the face's or its cell style's.
                let fit = (style == "Standard")
                    .then(|| super::super::arial_fit(&value, c.bold))
                    .flatten();
                self.block_text(
                    record,
                    &value,
                    &Justified {
                        p: app(c.at),
                        height: h,
                        rotation: 0.0,
                        align: None,
                        width_factor: None,
                        fit,
                        share: self.styles.share(&style),
                        z: None,
                    },
                    &style,
                );
            }
        }
        for (i, row) in t.cells.iter().enumerate().filter(|_| !laid) {
            for (j, words) in row.iter().enumerate() {
                if words.trim().is_empty() {
                    continue;
                }
                let (rows, cols) = match t.merge_at(i, j) {
                    Some(r) if (r.row as usize, r.col as usize) == (i, j) => {
                        (r.rows as usize, r.cols as usize)
                    }
                    Some(_) => continue,
                    None => (1, 1),
                };
                let (Some(&x0), Some(&x1), Some(&y0), Some(&y1)) =
                    (xs.get(j), xs.get(j + cols), ys.get(i), ys.get(i + rows))
                else {
                    continue;
                };
                let align = if t.header && i == 0 {
                    TableAlign::Center
                } else {
                    t.aligns
                        .as_ref()
                        .and_then(|a| a.get(j).copied())
                        .unwrap_or_default()
                };
                let (x, justify) = match align {
                    TableAlign::Left => (x0 + PAD * h, None),
                    TableAlign::Center => ((x0 + x1) / 2.0, Some(TextAlign::BaselineCenter)),
                    TableAlign::Right => (x1 - PAD * h, Some(TextAlign::BaselineRight)),
                };
                let at = g.point(x, (y0 + y1) / 2.0 + DROP * h);
                let (value, lost) = text_value(words);
                changed |= lost;
                // A cell in KentOS's own face: as wide as KentOS lays it out (docs/adr/8046 §2), bold as it does (its
                // style's, else a heading row's or the face's; geom::table's layout).
                let bold = g
                    .style_at(i, j)
                    .bold
                    .unwrap_or((t.header && i == 0) || t.face.bold);
                let fit = (style == "Standard")
                    .then(|| super::super::arial_fit(&value, bold))
                    .flatten();
                self.block_text(
                    record,
                    &value,
                    &Justified {
                        p: app(at),
                        height: h,
                        rotation: 0.0,
                        align: justify,
                        width_factor: None,
                        fit,
                        share: self.styles.share(&style),
                        z: None,
                    },
                    &style,
                );
            }
        }
        self.block_end(record);
        if changed {
            self.report.note(
                "Tablo",
                "hücrelerdeki denetim karakterleri boşluk oldu (DXF yazısı tek satırdır)",
                0,
            );
        }
        self.begin("INSERT", &t.base);
        self.out.str(100, "AcDbBlockReference");
        self.out.str(2, &name);
        // At its plane's Z (docs/adr/9407 decision 27).
        self.out.xyz_at(10, t.p, t.z);
        if t.rotation != 0.0 {
            self.out.real(50, t.rotation);
        }
        for p in crate::blocks::table_corners(t) {
            self.grow(p);
        }
        let mut meta = Self::base_meta(&t.base);
        meta.z = t.z == Some(0.0);
        meta.table = Some(table_json(t));
        // The TABLESTYLE object its style is (docs/adr/1128 §3): a handle other programs keep with the INSERT.
        meta.table_style_ref = t
            .table_style
            .as_ref()
            .and_then(|id| self.styles.table_handle(id));
        // What `end` would keep at most: the table and the data that is not the label, attributes or symbol.
        let bare = Meta {
            label: None,
            attrs: Default::default(),
            symbol: None,
            ..meta.clone()
        };
        if xdata::size(&xdata::groups(&bare)) > xdata::MAX_BYTES {
            meta.table = None;
            self.report.note(
                "Tablo",
                "DXF'in nesne başına genişletilmiş veri sınırını (16 KB) aştığı için tablo olarak değil, yalnız çizgi ve yazıları olarak yazıldı; KentOS'a blok olarak geri okunur",
                0,
            );
        }
        let words = form_words("Tablo", true, self.forms.metadata);
        self.report.note("Tablo", &words, 0);
        self.end(if self.forms.metadata {
            meta
        } else {
            Meta::default()
        });
        true
    }

    /// A TEXT in a block (a table's cell, docs/adr/0184 §7): in the block's
    /// colour, justified as `j` says, in `style`.
    pub(super) fn block_text(&mut self, record: u64, value: &str, j: &Justified, style: &str) {
        self.block_head("TEXT", record);
        let o = &mut *self.blocks;
        o.str(100, "AcDbText");
        let vertical = o.text(value, value, j);
        if style != "Standard" {
            o.str(7, style);
        }
        o.str(100, "AcDbText");
        if vertical != 0 {
            o.int(73, vertical);
        }
    }

    /// A dimension as a DXF DIMENSION: its drawing (the app's lines and
    /// ticks, the dimension arc as an ARC, the value as MTEXT) in an
    /// anonymous block of its own, the type and definition points a CAD
    /// program measures from, and Standard's sizes overridden to the app's
    /// (text height, oblique ticks, gaps, decimals), so a program that
    /// redraws it stays close to it. KentOS's data gives the same dimension
    /// back to KentOS.
    pub(super) fn dimension(&mut self, d: &DimensionEntity) -> bool {
        if !(d.height > 0.0) {
            self.report
                .skip("Ölçü", "yazı yüksekliği sıfır ya da negatif; yazılmadı", 0);
            return false;
        }
        let Some(l) = dim::layout(d) else {
            self.report.skip(
                "Ölçü",
                "ölçülecek bir uzunluğu ya da açısı yok; yazılmadı",
                0,
            );
            return false;
        };
        let def = dim::definition(d, &l);
        let own = d.text.clone().filter(|t| !t.is_empty());
        // The app's value first: it writes a text's `<>` and the options (docs/adr/0321 §2, §3).
        let shown = self.values.get(&d.base.id).cloned().or_else(|| own.clone());
        if shown.is_none() && self.defining {
            // The app's values are the drawing's dimensions' (by id); a block's are in its own ids.
            self.report.note(
                "Ölçü",
                "blok içindeki ölçünün değeri bloğunda yazılmadı; başka programlar ölçüyü yeniden çizince ölçer, KentOS kendi ölçüsünü geri okur",
                0,
            );
        }
        let middle = dim::text_middle(&l, d.height);

        // Its lines' pens (docs/adr/0205 §6): the dimension line's (its arrowheads' too), the
        // extension lines', the value's; BYBLOCK where its look names none.
        let look = &d.look;
        let line_pen = self.dimension_pen(
            look.dim_line_color.as_deref(),
            look.dim_line_weight,
            look.dim_line_type,
        );
        let ext_pen = self.dimension_pen(
            look.ext_color.as_deref(),
            look.ext_weight,
            look.ext_line_type,
        );
        let text_pen = self.dimension_pen(look.text_color.as_deref(), None, None);
        // The block: the drawing on layer 0 in the dimension's colour (BYBLOCK), as DXF writers write it.
        let record = self.handles.take();
        let block_form = self.forms.dimensions == kentos_contracts::DxfForm::Block;
        // Its look as a block of its own (docs/adr/0327 §6): an anonymous *U an INSERT places, not a *D.
        let name = if block_form {
            *self.anonymous += 1;
            format!("*U{}", *self.anonymous)
        } else {
            *self.dimensions += 1;
            format!("*D{}", *self.dimensions)
        };
        self.records.push((record, name.clone(), 0));
        self.block_begin(record, &name);
        let arc = match l.pick.first() {
            Some(&Edge::Arc { c, r, a0, sweep }) => Some((app(c), r, a0, sweep)),
            _ => None,
        };
        // The arc the layout draws as chords is one ARC.
        let on_arc = |p: CoreVec2| {
            arc.is_some_and(|(c, r, _, _)| {
                (hypot(p.x - c.x, p.y - c.y) - r).abs() <= 1e-9 * r.max(1.0)
            })
        };
        for (i, [p, q]) in l.lines.iter().enumerate() {
            self.grow(app(*p));
            self.grow(app(*q));
            if on_arc(*p) && on_arc(*q) {
                continue;
            }
            self.pen = if l.ext.contains(&i) {
                ext_pen
            } else {
                line_pen
            };
            self.block_line(record, app(*p), app(*q));
        }
        self.pen = line_pen;
        if let Some((c, r, a0, sweep)) = arc {
            self.block_arc(record, c, r, a0, a0 + sweep);
        }
        // A look's filled arrowheads (SOLID) and dots (a donut: two half arcs as wide as the radius).
        for ring in l.fills.iter().flatten() {
            if ring.len() == 3 {
                self.block_solid(record, [app(ring[0]), app(ring[1]), app(ring[2])]);
            } else if !ring.is_empty() {
                let n = ring.len() as f64;
                let c = v(
                    ring.iter().map(|p| p.x).sum::<f64>() / n,
                    ring.iter().map(|p| p.y).sum::<f64>() / n,
                );
                let r = hypot(ring[0].x - c.x, ring[0].y - c.y);
                self.block_dot(record, c, r);
            }
        }
        self.pen = text_pen;
        match shown.as_deref() {
            Some(t) if !t.trim().is_empty() => {
                let style = self.styles.value(d.look.font).to_owned();
                self.block_mtext(record, middle, d.height, l.rotation, t, d.mask, &style);
                self.grow(middle);
            }
            _ => self.report.note(
                "Ölçü",
                "değer yazısı verilmediği için bloğu yazısız yazıldı",
                0,
            ),
        }
        self.pen = Pen::default();
        self.block_end(record);
        if d.refs.is_some() {
            self.report.note_item(kentos_contracts::ReportItem {
                what: "Ölçü bağı".into(),
                count: 1,
                reason: crate::dxf::DIMENSION_REFERENCE_LOSS.into(),
                severity: Some(kentos_contracts::ReportSeverity::Warning),
                details: Vec::new(),
                lines: Vec::new(),
            });
        }
        if block_form {
            self.insert_whole(
                &d.base,
                &name,
                &Entity::Dimension(Box::new(d.clone())),
                "Ölçü",
            );
            return true;
        }

        // The DIMENSION (an ARC_DIMENSION, a LARGE_RADIAL_DIMENSION): its common groups, then its kind's.
        self.begin(def.entity, &d.base);
        self.out.str(100, "AcDbDimension");
        self.out.str(2, &name);
        self.out.xyz(10, def.p10);
        self.out.xyz(11, middle);
        let east = if def.east { dim::ORDINATE_EAST } else { 0 };
        self.out.int(70, def.kind | dim::OWN_BLOCK | east);
        self.out.int(71, 5);
        self.out.real(42, l.value);
        // A mark writes no value: a space is DXF's “no text” (docs/adr/0322).
        let none = d.style.is_some_and(DimensionStyle::is_mark);
        self.out.str(
            1,
            &own.as_deref()
                .map(dim::mtext_value)
                .unwrap_or_else(|| if none { " ".into() } else { String::new() }),
        );
        self.out
            .str(3, self.styles.dimension(d.look.dim_style.as_ref()));
        self.dimension_kind(&def);
        let jogged = d.style == Some(DimensionStyle::Jogged);
        // Its lines' types by their LTYPE records' handles (docs/adr/0205 §6).
        let types = [d.look.dim_line_type, d.look.ext_line_type]
            .map(|t| t.and_then(|t| ltype_handle(self.ltypes, self.handles, t)));
        // Its value's height as its capitals' in its face (DIMTXT, docs/adr/8046 §3); its other sizes are lengths.
        let share = self.styles.share(self.styles.value(d.look.font));
        self.out.xdata(&dim_overrides(
            d.height,
            share,
            self.decimals,
            self.grads,
            d.mask,
            jogged,
            &d.look,
            self.per_metre,
            types,
        ));
        if matches!(
            d.look.arrow,
            Some(DimensionArrow::Open | DimensionArrow::Dot)
        ) {
            self.report
                .note("Ölçü stili", super::super::styles::ARROW_NOTE, 0);
        }
        // Semt and Eğim have no DXF kind (docs/adr/0147 §8): an aligned one, drawn by its block.
        if matches!(
            d.style,
            Some(DimensionStyle::Azimuth | DimensionStyle::Slope)
        ) {
            self.report.note(
                "Ölçü",
                "semt ve eğim ölçüleri DXF'te hizalı ölçü olarak, kendi çizgileri ve değeriyle yazıldı; başka programlar çizgilerini gösterir, KentOS ölçü olarak geri okur",
                0,
            );
        }
        if d.style.is_some_and(DimensionStyle::is_schema_62) {
            self.report.note(
                "Ölçü",
                "merkez işareti, eksen çizgisi ve kot DXF'te hizalı ölçü olarak, kendi çizgileriyle yazıldı; başka programlar çizgilerini gösterir, KentOS geri okur ama bağlarını okumaz",
                0,
            );
        }
        let mut m = Self::base_meta(&d.base);
        m.dimension = Some(DimMeta {
            style: dim::style_name(d.style).unwrap_or("").to_string(),
            offset: d.offset,
            height: d.height,
            // Only when MTEXT's notation cannot say it exactly (the reader compares).
            text: own.filter(|t| dim::mtext_value(t) != *t),
            center: (def.entity == "DIMENSION" && def.kind == dim::DIAMETER)
                .then_some((d.a.x, d.a.y)),
            // Its points' Zs, of every kind (docs/adr/9407 decision 27): a slope's and a level mark's are their values,
            // another's its points' (decision 26).
            za: d.za,
            zb: d.zb,
        });
        // The value over the drawing's background (also DIMTFILL in its overrides).
        m.mask = d.mask;
        // Its style and look (docs/adr/0183 §7).
        if !d.look.is_plain() {
            m.look = serde_json::to_string(&d.look).ok();
        }
        let words = form_words("Ölçü", false, self.forms.metadata);
        self.report.note("Ölçü", &words, 0);
        self.end(if self.forms.metadata {
            m
        } else {
            Meta::default()
        });
        true
    }

    /// An INSERT at the origin of the anonymous block `name` that draws `whole` (a dimension's or a leader's look,
    /// docs/adr/0327 §6); KentOS's data, when written, is the object itself, which KentOS reads back.
    pub(super) fn insert_whole(
        &mut self,
        base: &kentos_contracts::EntityBase,
        name: &str,
        whole: &Entity,
        what: &str,
    ) {
        self.insert_object(
            base,
            name,
            serde_json::to_string(whole).ok(),
            whole.plane_z(),
            what,
        );
        let words = form_words(what, true, self.forms.metadata);
        self.report.note(what, &words, 0);
    }

    /// [`insert_whole`](Self::insert_whole)'s INSERT, with the object's JSON as given; at the object's plane's Z, `z`
    /// (a leader's; docs/adr/9407 decision 27), its block being drawn in the plane.
    pub(super) fn insert_object(
        &mut self,
        base: &kentos_contracts::EntityBase,
        name: &str,
        object: Option<String>,
        z: Option<f64>,
        what: &str,
    ) {
        self.begin("INSERT", base);
        self.out.str(100, "AcDbBlockReference");
        self.out.str(2, name);
        self.out.xyz_at(10, v(0.0, 0.0), z);
        let mut meta = Meta::default();
        if self.forms.metadata {
            meta = Self::base_meta(base);
            meta.object = object;
            let bare = Meta {
                label: None,
                attrs: Default::default(),
                symbol: None,
                ..meta.clone()
            };
            if xdata::size(&xdata::groups(&bare)) > xdata::MAX_BYTES {
                meta.object = None;
                self.report.note(
                    what,
                    "DXF'in nesne başına genişletilmiş veri sınırını (16 KB) aştığı için KentOS verisi yazılmadı; KentOS blok olarak geri okur",
                    0,
                );
            }
        }
        self.end(meta);
    }

    /// An architectural object as its pieces' anonymous block and an INSERT at the origin carrying the object and its
    /// persistent id as KentOS's data (docs/adr/0347 §2): other programs see the block, KentOS reads the object back.
    pub(super) fn arch_whole(&mut self, e: &Entity) -> bool {
        let Some((uid, pieces)) = self.wholes.get(&e.base().id) else {
            return false;
        };
        let what = kind_label(e);
        let record = self.handles.take();
        *self.anonymous += 1;
        let name = format!("*U{}", *self.anonymous);
        self.records.push((record, name.clone(), 0));
        // The pieces as a definition's objects (BYBLOCK where they have nothing of their own), into their own buffer.
        let mut objects = Out::default();
        let (extent, points) = {
            let mut w = Writer {
                out: &mut objects,
                uids: self.uids,
                blocks: &mut *self.blocks,
                records: &mut *self.records,
                dimensions: &mut *self.dimensions,
                anonymous: &mut *self.anonymous,
                values: self.values,
                decimals: self.decimals,
                grads: self.grads,
                handles: &mut *self.handles,
                layers: self.layers,
                report: &mut *self.report,
                extent: None,
                points: false,
                owner: record,
                paper: None,
                defining: true,
                names: self.names,
                defined: self.defined,
                placing: self.placing,
                styles: self.styles,
                per_metre: self.per_metre,
                ltypes: &mut *self.ltypes,
                arrows: &mut *self.arrows,
                pen: Pen::default(),
                forms: self.forms,
                ties: self.ties,
                wholes: self.wholes,
                written: &mut *self.written,
                pictures: self.pictures,
                attached: &mut *self.attached,
                dictionary: None,
                embeds: self.embeds,
                link: None,
            };
            for p in pieces {
                w.entity(p);
            }
            (w.extent, w.points)
        };
        if let Some(b) = extent {
            self.grow(v(b.min_x, b.min_y));
            self.grow(v(b.max_x, b.max_y));
        }
        self.points |= points;
        self.block_begin(record, &name);
        self.blocks.s.push_str(&objects.s);
        self.block_end(record);
        // The object, its persistent id beside its fields (`uid`, which the reader takes off).
        let object = serde_json::to_value(e).ok().map(|mut j| {
            if let (Some(map), Some(u)) = (j.as_object_mut(), uid) {
                map.insert("uid".into(), u.clone().into());
            }
            j.to_string()
        });
        self.insert_object(e.base(), &name, object, None, what);
        let words = if self.forms.metadata {
            "blok görünüşü olarak (adsız blok ve INSERT) yazıldı; başka programlar bloğun çizgilerini görür, KentOS nesneyi KentOS verisinden geri okur"
        } else {
            "blok görünüşü olarak (adsız blok ve INSERT) yazıldı"
        };
        self.report.note(what, words, 0);
        // What other programs miss of a slab (docs/adr/0722 §6): only its lines reach them.
        if matches!(e, Entity::Slab(_)) {
            self.report.note(
                what,
                "başka programlar yalnız halkalarının ve kenarının çizgilerini görür; türü, kalınlığı, kata göre kotu, malzemesi ve metraj seçimi KentOS verisindedir",
                0,
            );
        }
        true
    }

    /// The groups of a dimension's kind (its subclass and points).
    pub(super) fn dimension_kind(&mut self, def: &Definition) {
        let point = |out: &mut Out, code: i32, p: Option<Vec2>| {
            if let Some(p) = p {
                out.xyz(code, p);
            }
        };
        match (def.entity, def.kind) {
            // The arc's ends and centre, their angles; not partial, no leader (docs/adr/0147 §8).
            ("ARC_DIMENSION", _) => {
                self.out.str(100, "AcDbArcDimension");
                point(self.out, 13, def.p13);
                point(self.out, 14, def.p14);
                point(self.out, 15, def.p15);
                self.out.int(70, 0);
                let (start, end) = def.angles.unwrap_or((0.0, 0.0));
                self.out.real(40, start);
                self.out.real(41, end);
                self.out.int(71, 0);
            }
            // The centre shown, the jog's middle, the point on the arc; the jog's angle in the overrides.
            ("LARGE_RADIAL_DIMENSION", _) => {
                self.out.str(100, "AcDbRadialDimensionLarge");
                point(self.out, 13, def.p13);
                point(self.out, 14, def.p14);
                point(self.out, 15, def.p15);
                self.out.real(40, 0.0);
            }
            (_, dim::ORDINATE) => {
                self.out.str(100, "AcDbOrdinateDimension");
                point(self.out, 13, def.p13);
                point(self.out, 14, def.p14);
            }
            (_, dim::ROTATED | dim::ALIGNED) => {
                self.out.str(100, "AcDbAlignedDimension");
                point(self.out, 13, def.p13);
                point(self.out, 14, def.p14);
                if def.kind == dim::ROTATED {
                    if let Some(a) = def.angle {
                        self.out.real(50, a);
                    }
                    self.out.str(100, "AcDbRotatedDimension");
                } else if let (Some(a), Some(b)) = (def.p13, def.p14) {
                    // a DXF reader takes an aligned dimension's direction from its points; another from group 50.
                    self.out.real(50, deg(atan2(b.y - a.y, b.x - a.x)));
                }
            }
            (_, dim::ANGULAR_3P) => {
                self.out.str(100, "AcDb3PointAngularDimension");
                point(self.out, 13, def.p13);
                point(self.out, 14, def.p14);
                point(self.out, 15, def.p15);
            }
            _ => {
                self.out.str(
                    100,
                    if def.kind == dim::RADIUS {
                        "AcDbRadialDimension"
                    } else {
                        "AcDbDiametricDimension"
                    },
                );
                point(self.out, 15, def.p15);
                self.out.real(40, def.leader.unwrap_or(0.0));
            }
        }
    }
}
