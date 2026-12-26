//! Inserts, tables, building objects, anonymous blocks, hatches and their patterns written (emit.rs's Emitter).

use super::*;

impl<'l> Emitter<'l> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn insert(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        layer: &str,
        name: &str,
        p: P3,
        scale: P3,
        rotation: f64,
        cols: i64,
        rows: i64,
        dc: f64,
        dr: f64,
    ) {
        let key = name.to_uppercase();
        let Some(block) = self.lib.blocks.get(&key) else {
            return self.skip(
                "Blok (INSERT)",
                &format!("“{name}” blok tanımı dosyada yok"),
                e.line,
            );
        };
        if block.xref {
            return self.skip("Dış başvuru (XREF)",
                "Blokları patlat seçeneğiyle yüklenmemiş dış başvuru açılamaz; başvuruyu korumak için bu seçeneği kapatın.", e.line);
        }
        if ctx.chain.contains(&key) || ctx.chain.len() >= MAX_DEPTH {
            return self.skip(
                "Blok (INSERT)",
                &format!("“{name}” bloğu kendini içeriyor ya da çok derin iç içe"),
                e.line,
            );
        }
        let Some(o) = Map3::ocs(e.common.extrusion) else {
            return self.skip("Blok (INSERT)", BAD_EXTRUSION, e.line);
        };
        let [sx, sy, sz] = scale;
        let nz = super::super::extrusion_z(e.common.extrusion);
        if nz.abs() != 1.0 && !self.explode {
            self.polyline_loss(
                "block_ocs",
                "Blok (INSERT)",
                "eğik blok düzleminin tam 3B dönüşümü 2B modelde korunamaz",
                e.line,
            );
        }
        if sx == 0.0 || sy == 0.0 {
            return self.skip("Blok (INSERT)", "ölçeği sıfır", e.line);
        }
        let byblock = self.handed_color(e, ctx, layer);
        let byblock_weight = self.insert_weight(e, ctx, layer);
        let byblock_look = self.look_of(e, ctx);
        let mut chain = ctx.chain.clone();
        chain.push(key);
        // An array insert (MINSERT); a huge one stops at the object limit or at the walk's.
        let (ncols, nrows) = (cols.clamp(1, MAX_ARRAY), rows.clamp(1, MAX_ARRAY));
        if ncols < cols || nrows < rows {
            self.skip("Blok dizisi (MINSERT)", &format!("{cols} × {rows} dizinin en çok {MAX_ARRAY} sütunu ve satırı açıldı; kalanı alınmadı"), e.line);
        }
        let (ncols, nrows) = (ncols as usize, nrows as usize);
        for cell in 0..ncols * nrows {
            if !self.out.visit() {
                break;
            }
            if self.out.entities.len() >= self.out.limit {
                self.out.truncated += 1;
                break;
            }
            let (col, row) = ((cell % ncols) as f64, (cell / ncols) as f64);
            let full = Map3::translate(block.base.map(|c| -c))
                .then(Map3::scale([sx, sy, sz]))
                .then(Map3::translate([col * dc, row * dr, 0.]))
                .then(Map3::rotate(rotation))
                .then(Map3::translate(p))
                .then(o)
                .then(ctx.full);
            let child = Ctx {
                tf: full.plane(0.),
                full,
                deformed: ctx.deformed
                    || sx.abs() != sy.abs()
                    || e.common.extrusion[0] != 0.0
                    || e.common.extrusion[1] != 0.0,
                layer: Some(layer.to_string()),
                byblock: byblock.clone(),
                byblock_weight,
                byblock_look: byblock_look.clone(),
                chain: chain.clone(),
                in_dimension: ctx.in_dimension,
                definition: ctx.definition,
            };
            // The placing's own handles: a ring KentOS's data (or a region's boundary, docs/adr/9227) names as a hole
            // of a polygon of the same block goes back into it here, the handles being the block's, the same in each
            // placing.
            let first = self.out.entities.len();
            let handles = std::mem::take(&mut self.out.handles);
            let holes = std::mem::take(&mut self.out.holes);
            let scope = std::mem::replace(&mut self.scope, child.chain.len());
            for child_entity in &block.entities {
                self.emit(child_entity, &child);
            }
            self.merge_holes_from(first);
            self.scope = scope;
            self.out.handles = handles;
            self.out.holes = holes;
        }
        self.looked_upto = self.out.entities.len();
        if ctx.chain.is_empty() && self.explode {
            self.note(
                "Blok (INSERT)",
                "Blokları patlat seçili: bloklar patlatılarak, içindeki nesneler olarak alındı",
                e.line,
            );
        }
    }

    /// The KentOS table an INSERT carries in KentOS's data (docs/adr/0184
    /// §7), where the INSERT is now: another program may have moved it. Its
    /// corner and turn are KentOS's exact ones while the INSERT's are still
    /// what KentOS wrote (else the INSERT's), its sizes times the INSERT's
    /// scale. Why not, for the report: the INSERT is read as its block's lines
    /// and words then.
    pub(super) fn table_of(
        &self,
        e: &Parsed,
        ctx: &Ctx,
        layer: &str,
        json: &str,
        placed: &Placed,
    ) -> Result<TableEntity, &'static str> {
        let [sx, sy, _] = placed.scale;
        let uniform = sx > 0.0 && (sx - sy).abs() <= sx * 1e-9;
        if placed.array.0 * placed.array.1 > 1
            || super::super::extrusion_z(e.common.extrusion) != 1.0
            || !uniform
        {
            return Err(
                "başka bir programda aynalanmış, eğik düzleme ya da eşit olmayan ölçekle yerleştirilmiş; çizgi ve yazıları alındı",
            );
        }
        let broken = "KentOS verisi okunamadı; çizgi ve yazıları alındı";
        let mut value: serde_json::Value = serde_json::from_str(json).map_err(|_| broken)?;
        let map = value.as_object_mut().ok_or(broken)?;
        map.insert("id".into(), 0.into());
        map.insert("layerId".into(), layer.into());
        map.insert(
            "attrs".into(),
            serde_json::Value::Object(Default::default()),
        );
        let mut t: TableEntity = serde_json::from_value(value).map_err(|_| broken)?;
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
        if !(near(t.p.x, placed.p[0]) && near(t.p.y, placed.p[1])) {
            t.p = v(placed.p[0], placed.p[1]);
        }
        if !near(t.rotation, placed.rotation) {
            t.rotation = placed.rotation;
        }
        if !near(sx, 1.0) {
            t.height *= sx;
            for x in t.rows.iter_mut().chain(t.columns.iter_mut()) {
                *x *= sx;
            }
        }
        // Its plane's Z is its INSERT's (docs/adr/9407 decision 27), the same number KentOS wrote.
        t.z = Self::plane_z(ctx.full, e, placed.p);
        t.base = base(layer, self.color_of(e, ctx), self.weight_of(e, ctx));
        // A schedule's objects are the writing drawing's: the objects read come with ids of their own, so the
        // table is its own now (docs/adr/0184 §7); a file's source is still the file.
        if t.source
            .as_ref()
            .is_some_and(|s| !matches!(s, kentos_contracts::TableSource::File { .. }))
        {
            t.source = None;
        }
        if t.problem().is_some() || t.face.problem().is_some() {
            return Err("KentOS verisindeki tablo geçersiz; çizgi ve yazıları alındı");
        }
        Ok(t)
    }

    /// A dimension or a leader from its INSERT's KentOS data (docs/adr/0327 §6), as written: its INSERT at the origin,
    /// unturned and unscaled; one another program moved keeps its block's lines and texts. What it was tied to (a
    /// dimension's references, a leader's tips and content blocks) is the writing drawing's and is let go.
    pub(super) fn whole_of(
        &self,
        e: &Parsed,
        ctx: &Ctx,
        layer: &str,
        json: &str,
        placed: &Placed,
    ) -> Result<(Entity, Option<String>), &'static str> {
        let still = placed.p[0] == 0.0
            && placed.p[1] == 0.0
            && placed.scale[0] == 1.0
            && placed.scale[1] == 1.0
            && placed.rotation == 0.0
            && placed.array.0 * placed.array.1 <= 1
            && super::super::extrusion_z(e.common.extrusion) == 1.0;
        if !still {
            return Err(
                "başka bir programda taşınmış, dönmüş ya da ölçeklenmiş; bloğunun çizgi ve yazıları alındı",
            );
        }
        let broken = "KentOS verisi okunamadı; bloğunun çizgi ve yazıları alındı";
        let mut value: serde_json::Value = serde_json::from_str(json).map_err(|_| broken)?;
        let map = value.as_object_mut().ok_or(broken)?;
        let uid = map
            .remove("uid")
            .and_then(|u| u.as_str().map(str::to_owned));
        map.insert("id".into(), 0.into());
        map.insert("layerId".into(), layer.into());
        let arch = matches!(
            map.get("kind").and_then(|k| k.as_str()),
            // Every kind the writer writes with its data (`is_arch`): a beam, a roof and a railing too (UR-022).
            Some(
                "wall"
                    | "opening"
                    | "space"
                    | "slab"
                    | "grid"
                    | "column"
                    | "stair"
                    | "ramp"
                    | "beam"
                    | "roof"
                    | "railing"
                    | "tag"
                    | "viewmark"
            )
        ) || (map.get("kind").and_then(|k| k.as_str()) == Some("polyline")
            && map.contains_key("spaceSeparator"));
        // An architectural object keeps its own look, attributes and label (docs/adr/0347 §2).
        if arch {
            let o: Entity = serde_json::from_value(value).map_err(|_| broken)?;
            if let Entity::Polyline(p) = &o
                && p.extras_problem(false).is_some()
            {
                return Err(broken);
            }
            return Ok((o, uid));
        }
        map.insert(
            "attrs".into(),
            serde_json::Value::Object(Default::default()),
        );
        let mut o: Entity = serde_json::from_value(value).map_err(|_| broken)?;
        // Its INSERT stands at its plane's Z (a leader's; a dimension's at 0, docs/adr/9407 decision 27): one raised
        // elsewhere was moved.
        if Self::plane_z(ctx.full, e, placed.p).unwrap_or(0.0) != o.plane_z().unwrap_or(0.0) {
            return Err(
                "başka bir programda taşınmış, dönmüş ya da ölçeklenmiş; bloğunun çizgi ve yazıları alındı",
            );
        }
        let b = base(layer, self.color_of(e, ctx), self.weight_of(e, ctx));
        match &mut o {
            Entity::Dimension(d) => {
                d.refs = None;
                d.base = b;
            }
            Entity::Leader(l) => {
                l.tip = None;
                l.blocks = Vec::new();
                for a in &mut l.arms {
                    a.tip = None;
                }
                l.base = b;
            }
            _ => return Err(broken),
        }
        Ok((o, None))
    }

    /// The references between the architectural objects read from KentOS's data (an opening's wall, a column's grids,
    /// a tag's object; docs/adr/0347 §2), written with the writing drawing's ids, put as stand-ins for the objects'
    /// places among the objects read ([`kentos_contracts::import_placeholder`]); the import puts their ids in their
    /// place. One naming an object the file does not hold names none (its own broken rule then holds).
    pub fn tie_arch(&mut self) {
        let uids = std::mem::take(&mut self.out.arch_uids);
        if uids.is_empty() {
            return;
        }
        let mut places: HashMap<String, usize> = HashMap::new();
        let mut ambiguous = std::collections::HashSet::new();
        let mut k = 0;
        for (i, e) in self.out.entities.iter().enumerate() {
            if is_arch(e) {
                if let Some(Some(u)) = uids.get(k)
                    && places.insert(u.clone(), i).is_some()
                {
                    ambiguous.insert(u.clone());
                }
                k += 1;
            }
        }
        let gone = kentos_contracts::import_placeholder(u32::MAX).to_text();
        let at = |u: &str| match places.get(u) {
            Some(&i) => kentos_contracts::import_placeholder(i as u32).to_text(),
            None => gone.clone(),
        };
        let mut unknown = 0u32;
        let mut room_unknown = 0u32;
        for e in &mut self.out.entities {
            let mut tie = |r: &mut String| {
                let next = at(r);
                if next == gone {
                    unknown += 1;
                }
                *r = next;
            };
            match e {
                Entity::Space(s) if s.space.sources.is_some() => {
                    if let Some(ids) = &mut s.space.sources {
                        for id in ids.iter_mut() {
                            let next = if ambiguous.contains(id.as_str()) {
                                gone.clone()
                            } else {
                                at(id)
                            };
                            if next == gone {
                                room_unknown += 1;
                            }
                            *id = next;
                        }
                        ids.sort();
                        ids.dedup();
                    }
                }
                Entity::Opening(o) => tie(&mut o.opening.host),
                Entity::Column(c) => c.column.grids.iter_mut().flatten().for_each(&mut tie),
                Entity::Tag(t) => tie(&mut t.tag.of),
                _ => {}
            }
        }
        if room_unknown > 0 {
            self.out.report.note_n("Mahal kaynağı",
                "seçili sınır kaynağı dosyada yok veya kalıcı kimliği birden çok nesnede var; son mahal sınırı korundu, bağ kopuk alındı",
                0, room_unknown);
        }
        if unknown > 0 {
            self.out.report.note_n(
                "Mimari nesne",
                "bağlı olduğu nesne (açıklığın duvarı, kolonun aksı, etiketin nesnesi) dosyada yok; bağı kopuk alındı",
                0,
                unknown,
            );
        }
    }

    /// A text along a curve from its INSERT's KentOS data (docs/adr/0196 §5):
    /// where the INSERT is, turned and scaled (evenly) as it is; an
    /// arrayed, mirrored, unevenly scaled or slanted INSERT keeps its letters.
    pub(super) fn curved_of(
        &self,
        e: &Parsed,
        ctx: &Ctx,
        layer: &str,
        json: &str,
        placed: &Placed,
    ) -> Result<kentos_contracts::TextEntity, &'static str> {
        let [sx, sy, _] = placed.scale;
        let uniform = sx > 0.0 && (sx - sy).abs() <= sx * 1e-9;
        if placed.array.0 * placed.array.1 > 1
            || super::super::extrusion_z(e.common.extrusion) != 1.0
            || !uniform
        {
            return Err(
                "başka bir programda aynalanmış, eğik düzleme ya da eşit olmayan ölçekle yerleştirilmiş; harfleri alındı",
            );
        }
        let broken = "KentOS verisi okunamadı; harfleri alındı";
        let mut value: serde_json::Value = serde_json::from_str(json).map_err(|_| broken)?;
        let map = value.as_object_mut().ok_or(broken)?;
        map.insert("id".into(), 0.into());
        map.insert("layerId".into(), layer.into());
        map.insert(
            "attrs".into(),
            serde_json::Value::Object(Default::default()),
        );
        let mut t: kentos_contracts::TextEntity =
            serde_json::from_value(value).map_err(|_| broken)?;
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
        if !(near(t.p.x, placed.p[0]) && near(t.p.y, placed.p[1])) {
            t.p = v(placed.p[0], placed.p[1]);
        }
        if !near(t.rotation, placed.rotation) {
            t.rotation = placed.rotation;
        }
        if !near(sx, 1.0) {
            t.height *= sx;
            if let Some(c) = t.path.as_mut() {
                for q in &mut c.pts {
                    *q = v(q.x * sx, q.y * sx);
                }
            }
        }
        // Its plane's Z is its INSERT's (docs/adr/9407 decision 27), the same number KentOS wrote.
        t.z = Self::plane_z(ctx.full, e, placed.p);
        t.base = base(layer, self.color_of(e, ctx), self.weight_of(e, ctx));
        // The written file keeps no link (docs/adr/0175 §4).
        t.label_of = None;
        t.label_scale = None;
        let Some(path) = t.path.as_ref() else {
            return Err(broken);
        };
        if kentos_contracts::text_path_problem(path, &t.text, &t.paragraph, false).is_some()
            || t.face.problem().is_some()
            || t.text.trim().is_empty()
            || !(t.height > 0.0)
        {
            return Err("KentOS verisindeki eğri boyunca yazı geçersiz; harfleri alındı");
        }
        Ok(t)
    }

    /// An insert of a block kept as a definition, written as one
    /// (docs/adr/0144 §5): where it is, its plane's Z (docs/adr/9407
    /// decision 27), its scale (the same in X and Y), its turn and its
    /// mirroring, its attributes' values. What a definition's insert cannot
    /// say (an array, unequal scales, a slanted plane, an insert inside an
    /// opened one, a block with heights scaled in Z: docs/adr/2100 §2) is
    /// opened instead, and said why; false then.
    pub(super) fn keep_insert(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        layer: &str,
        name: &str,
        placed: &Placed,
        (attrs, shown, clipping): (
            BTreeMap<String, String>,
            Shown,
            Option<kentos_contracts::InsertClip>,
        ),
    ) -> bool {
        let key = name.to_uppercase();
        let Some(&id) = self.kept.get(&key) else {
            return false;
        };
        // One that carried a KentOS object which could not be taken back comes as its lines and texts, as was said.
        if e.meta
            .as_ref()
            .is_some_and(|m| m.table.is_some() || m.object.is_some() || m.along.is_some())
        {
            return false;
        }
        let cells = placed.array.0.max(1).saturating_mul(placed.array.1.max(1));
        let why = if !ctx.full.is_identity() {
            Some("açılan bir bloğun içinde; onunla birlikte patlatılarak alındı")
        } else if cells > 1 && clipping.is_some() {
            Some("kırpılmış blok dizisi (MINSERT) patlatılarak alındı")
        } else if cells > MAX_ARRAY {
            Some("çok yerleştirmeli blok dizisi (MINSERT) patlatılarak alındı")
        } else if super::super::extrusion_z(e.common.extrusion) != 1.0 {
            Some("eğik düzlemdeki yerleştirme patlatılarak alındı")
        } else if placed.scale[2] != 1.0 && self.carries_heights(&key) {
            // A kept insert has no Z scale: the block's heights would not land where the file puts them, scaled or
            // turned over (−1). Its height is its plane's Z, which raises them as the file does (docs/adr/9407
            // decision 27).
            Some(
                "kotlu bloğun Z'de ölçeklenmiş yerleştirmesi patlatılarak alındı; kotlar dosyadaki yerinde",
            )
        } else if placed.scale[0] == 0.0 || placed.scale[1] == 0.0 {
            Some("ölçeği sıfır olan yerleştirme alınmadı")
        } else {
            None
        };
        if let Some(why) = why {
            if !ctx.definition || ctx.full.is_identity() {
                self.note("Blok (INSERT)", why, e.line);
            }
            return false;
        }
        if ctx.chain.contains(&key) {
            self.skip(
                "Blok (INSERT)",
                &format!("“{name}” bloğu kendini içeriyor; o yerleştirme alınmadı"),
                e.line,
            );
            return true;
        }
        let [sx, sy, _] = placed.scale;
        // Mirrored when the two scales have unlike signs; a negative X is a
        // half turn of the mirror in the block's x axis (the model's).
        let mirror = (sx < 0.0) != (sy < 0.0);
        let degrees = placed.rotation + if sx < 0.0 { 180.0 } else { 0.0 };
        // Its plane's Z (docs/adr/9407 decision 27): its point's, by the zero rule; its block is in the plan here.
        let z = Self::plane_z(ctx.full, e, placed.p);
        // KentOS's exact turn while the file's degrees are still those it wrote (an edit elsewhere wins).
        let exact = e
            .meta
            .as_ref()
            .and_then(|m| m.turn)
            .filter(|t| sx > 0.0 && deg(*t) == placed.rotation);
        let mut base = base(layer, self.color_of(e, ctx), self.weight_of(e, ctx));
        base.attrs = attrs;
        if name.starts_with('*') && !self.defining {
            self.note(
                "Dinamik ya da adsız blok (INSERT)",
                "dosyadaki o anki biçimiyle blok olarak alındı; dinamik parametreleri KentOS'ta değiştirilmez",
                e.line,
            );
        }
        let one = InsertEntity {
            arch: Default::default(),
            clipping,
            parameters: Default::default(),
            attribute_places: shown.places,
            attribute_looks: shown.looks,
            base,
            block: id,
            p: v(placed.p[0], placed.p[1]),
            scale: sx.abs(),
            // Every distinct factor stays distinct, including sub-billionth differences.
            y_scale: (sx.abs() != sy.abs()).then_some(sy.abs()),
            rotation: exact.unwrap_or_else(|| turn_of(degrees)),
            mirror,
            annotative: None,
            z,
        };
        if cells == 1 {
            self.push(Entity::Insert(one));
            return true;
        }
        // An array (MINSERT) is its placements one by one (docs/adr/9518): its columns and rows turn with it, their
        // spacing is not scaled.
        if !self.defining {
            self.note(
                "Blok dizisi (MINSERT)",
                "her yerleştirmesi ayrı blok olarak alındı",
                e.line,
            );
        }
        let (cols, _, dc, dr) = placed.array;
        let (sin, cos) = sin_cos_deg(placed.rotation);
        for cell in 0..cells {
            let (x, y) = (
                (cell % cols.max(1)) as f64 * dc,
                (cell / cols.max(1)) as f64 * dr,
            );
            let (dx, dy) = (x * cos - y * sin, x * sin + y * cos);
            let mut next = one.clone();
            next.p = v(one.p.x + dx, one.p.y + dy);
            for at in next.attribute_places.values_mut() {
                *at = v(at.x + dx, at.y + dy);
            }
            self.push(Entity::Insert(next));
        }
        true
    }

    pub(super) fn anonymous_block(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        layer: &str,
        block: &str,
        what: &str,
    ) {
        // An ACAD_TABLE is a table, the others dimensions (docs/adr/1128 §4).
        let as_what = if what.starts_with("Tablo") {
            "tablosu"
        } else {
            "ölçüsü"
        };
        let why =
            format!("çizgi ve yazılara patlatılarak alındı (KentOS {as_what} olarak düzenlenemez)");
        self.block_lines(ctx, e, layer, block, what, &why);
    }

    /// The object as its block's lines and texts, `why` said in the report.
    pub(super) fn block_lines(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        layer: &str,
        block: &str,
        what: &str,
        why: &str,
    ) {
        let key = block.to_uppercase();
        let Some(b) = self.lib.blocks.get(&key) else {
            return self.skip(
                what,
                "çizim bloğu dosyada yok; ölçü yeniden kurulamadı",
                e.line,
            );
        };
        let Some(o) = Map3::ocs(e.common.extrusion) else {
            return self.skip(what, BAD_EXTRUSION, e.line);
        };
        let byblock = self.handed_color(e, ctx, layer);
        let byblock_look = self.look_of(e, ctx);
        let mut chain = ctx.chain.clone();
        chain.push(key);
        let full = o.then(ctx.full);
        let child = Ctx {
            deformed: ctx.deformed || e.common.extrusion[0] != 0.0 || e.common.extrusion[1] != 0.0,
            tf: full.plane(0.),
            full,
            layer: Some(layer.to_string()),
            byblock,
            byblock_weight: self.insert_weight(e, ctx, layer),
            byblock_look,
            chain,
            in_dimension: true,
            ..ctx.clone()
        };
        for x in &b.entities {
            self.emit(x, &child);
        }
        self.looked_upto = self.out.entities.len();
        self.note(what, why, e.line);
    }

    pub(super) fn hatch(&mut self, ctx: &Ctx, ext: P3, h: &Hatch, b: EntityBase, e: &Parsed) {
        let Some(m) = ocs(ctx, ext, h.elevation) else {
            return self.skip("Tarama (HATCH)", BAD_EXTRUSION, e.line);
        };
        // Its plane's Z (docs/adr/9407 decision 27): its elevation point's.
        let z = Self::ocs_plane_z(ctx, ext, e, [0.0, 0.0, h.elevation]);
        let mut rings: Vec<Vec<Vec2>> = Vec::new();
        // Each ring's path exact (docs/adr/0328 §1), in drawing coordinates; none where it cannot be.
        let mut loops: Vec<Option<CoreLoop>> = Vec::new();
        let mut curved = false;
        // A path's ring, its exact path with it (none for a ring of several paths).
        let mut take = |ring: Vec<Vec2>, path: Option<&Path>| {
            let mut ring = ring;
            if ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            if ring.len() >= 3 && ring.iter().all(|p| finite(*p)) {
                rings.push(ring);
                let at = |p: CoreVec2| {
                    let q = m.apply(Vec2 { x: p.x, y: p.y });
                    finite(q).then(|| CoreVec2::new(q.x, q.y))
                };
                loops.push(path.and_then(path_loop).and_then(|l| {
                    hatch_boundary::mapped(&[l], &at, [m.a, m.b, m.c, m.d])
                        .and_then(|mut v| v.pop())
                        .filter(|l| hatch_boundary::problem(std::slice::from_ref(l)).is_none())
                }));
            }
        };
        // Paths flagged not closed (92 bit 32) whose ends do not meet: pieces of a boundary that closes only with
        // others (docs/adr/9230).
        let mut pieces: Vec<(usize, Vec<Vec2>)> = Vec::new();
        for (k, path) in h.paths.iter().enumerate() {
            let Boundary {
                pts: ring,
                curved: arcs,
                rough,
            } = path_points(path);
            curved |= arcs;
            if rough {
                self.note("Tarama (HATCH)", "sınırdaki bir eğri hesaplanamadı (düğümleri geçersiz ya da derecesi çok yüksek); denetim noktalarından geçen çizgiyle alındı", e.line);
            }
            let mut ring: Vec<Vec2> = ring.into_iter().map(|p| m.apply(p)).collect();
            ring.dedup();
            let open = h.path_flags.get(k).is_some_and(|f| f & 32 != 0);
            if open
                && ring.len() >= 2
                && ring.first() != ring.last()
                && ring.iter().all(|p| finite(*p))
            {
                pieces.push((k, ring));
                continue;
            }
            take(ring, Some(path));
        }
        for (one, ring) in stitch(pieces) {
            take(ring, one.and_then(|k| h.paths.get(k)));
        }
        if rings.is_empty() {
            return self.skip("Tarama (HATCH)", "sınırı okunamadı ya da alanı yok", e.line);
        }
        // Curves are kept exact where every path could be (docs/adr/0328 §1); else drawn in pieces. Straight paths
        // are their rings: no boundary.
        let exact = loops.iter().all(Option::is_some)
            && hatch_boundary::curved(&loops.iter().flatten().cloned().collect::<Vec<_>>());
        if curved && !exact {
            self.note("Tarama (HATCH)", "sınırdaki yaylar ve eğriler parçalı alındı (72 parça/tur, uygulamanın taramaları gibi)", e.line);
        }
        // An associative hatch of model space is tied to its objects once every object is read (docs/adr/0333 §2);
        // one in a block, or with no source objects, follows nothing.
        let tied = h.assoc
            && !self.defining
            && ctx.chain.is_empty()
            && h.sources.iter().any(|s| !s.is_empty());
        if h.assoc && !tied {
            self.note(
                "Tarama (HATCH)",
                "ilişkili tarama ilişkisiz alındı; sınır nesnelerini izlemez",
                e.line,
            );
        }
        let first = self.out.entities.len();
        let mut b = b;
        // Its background, as the file's own extended data keeps it (docs/adr/9382).
        b.look.background = h.background.clone();
        let mut pattern = self.pattern(m, h, &mut b, e);
        // KentOS data holds a pattern or a gradient exactly; they count while the groups still say it.
        if m.is_identity() {
            pattern = pattern::exact(pattern, e.meta.as_ref().and_then(|x| x.hatch.as_deref()));
        }
        // KentOS data holds the angle and spacing the pattern's offsets round; they count while the pattern still has them.
        if let (Some((angle, spacing)), true) =
            (e.meta.as_ref().and_then(|x| x.pattern), m.is_identity())
            && matches!(
                pattern.kind,
                HatchPatternType::Solid | HatchPatternType::Lines | HatchPatternType::Cross
            )
        {
            // Line families repeat every 180°: compare doubled angles.
            let same = pattern.kind == HatchPatternType::Solid
                || (same_angle(rad(pattern.angle) * 2.0, rad(angle) * 2.0)
                    && (pattern.spacing - spacing).abs() <= 1e-9 * spacing.abs());
            if same {
                (pattern.angle, pattern.spacing) = (angle, spacing);
            }
        }
        // Nesting: even depth is hatched, odd depth is an island of its container.
        let core: Vec<_> = rings.iter().map(|r| to_core(r)).collect();
        let area: Vec<f64> = core.iter().map(|r| ring_area(r)).collect();
        let mut order: Vec<usize> = (0..rings.len()).collect();
        order.sort_by(|&a, &b| area[b].total_cmp(&area[a]));
        let mut parent: Vec<Option<usize>> = vec![None; rings.len()];
        let mut depth = vec![0usize; rings.len()];
        for (k, &i) in order.iter().enumerate() {
            let probe = rings[i][0];
            // The smallest larger ring around it is its container.
            if let Some(&j) = order[..k]
                .iter()
                .rev()
                .find(|&&j| ring_contains(&core[j], probe))
            {
                parent[i] = Some(j);
                depth[i] = depth[j] + 1;
            }
        }
        let max_depth = match h.style {
            2 => 0,
            1 => 1,
            _ => usize::MAX,
        };
        // Hatched rings and their islands in the order the file lists them.
        for i in 0..rings.len() {
            if !depth[i].is_multiple_of(2) || depth[i] > max_depth {
                continue;
            }
            let holes: Vec<Vec<Vec2>> = (0..rings.len())
                .filter(|&j| parent[j] == Some(i) && depth[j] <= max_depth)
                .map(|j| rings[j].clone())
                .collect();
            let boundary = if exact {
                let mine: Vec<CoreLoop> = std::iter::once(i)
                    .chain(
                        (0..rings.len()).filter(|&j| parent[j] == Some(i) && depth[j] <= max_depth),
                    )
                    .filter_map(|k| loops[k].clone())
                    .collect();
                crate::blocks::contract_boundary(&mine)
            } else {
                None
            };
            self.push(Entity::Hatch(HatchEntity {
                base: b.clone(),
                ring: rings[i].clone(),
                holes: (!holes.is_empty()).then_some(holes),
                pattern: Box::new(pattern.clone()),
                assoc: None,
                boundary,
                annotative: None,
                z,
            }));
        }
        if tied {
            if self.out.entities.len() == first + 1 {
                self.out.ties.push(Tie {
                    hatch: first,
                    flags: h.path_flags.clone(),
                    sources: h.sources.clone(),
                    seeds: h.seeds.iter().map(|p| m.apply(v(p[0], p[1]))).collect(),
                    line: e.line,
                });
            } else {
                self.note(
                    "Tarama (HATCH)",
                    "birden çok bölgeli ilişkili tarama ilişkisiz alındı; sınır nesnelerini izlemez",
                    e.line,
                );
            }
        }
    }

    /// The pattern (docs/adr/0186 §9, `pattern.rs`), what is approximated said.
    pub(super) fn pattern(
        &mut self,
        m: Tf,
        h: &Hatch,
        b: &mut EntityBase,
        e: &Parsed,
    ) -> HatchPattern {
        let own = b.color.clone().or_else(|| {
            self.lib
                .layer_colors
                .get(&b.layer_id.to_uppercase())
                .cloned()
        });
        let taken = pattern::pattern_of(m, h, own.as_deref());
        for n in &taken.notes {
            self.note("Tarama (HATCH)", n, e.line);
        }
        if taken.colour.is_some() {
            b.color = taken.colour;
        }
        taken.pattern
    }
}
