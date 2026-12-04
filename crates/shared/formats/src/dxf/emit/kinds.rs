//! Each object kind written as its DXF entities (emit.rs's Emitter).

use super::*;

impl<'l> Emitter<'l> {
    pub(super) fn emit_kind(&mut self, e: &Parsed, ctx: &Ctx) {
        // Past the object limit an object is counted, not read (docs/adr/9211): spending a visit on it ran the visits
        // out, counted 7 000 of 59 000 left out and blamed nested blocks.
        if !self.defining && self.out.entities.len() >= self.out.limit {
            self.out.truncated += 1;
            return;
        }
        if !self.out.visit() {
            return;
        }
        if e.common.paper {
            self.skip(
                "Kâğıt uzayı nesnesi",
                "pafta düzenindeki (kâğıt uzayı) nesneler alınmaz; yalnız model uzayı alınır",
                e.line,
            );
            return;
        }
        if e.common.invisible {
            self.skip(&e.name, "görünmez olarak işaretli", e.line);
            return;
        }
        let layer = self.layer_of(e, ctx);
        let color = self.color_of(e, ctx);
        let weight = self.weight_of(e, ctx);
        let b = || base(&layer, color.clone(), weight);
        let ext = e.common.extrusion;
        self.plane_decision(e);
        // Straight XYZ paths are representable exactly after an explicit
        // explode. Other source planes still need the persistent frame model.
        if ctx.full.mixes_z()
            && !matches!(
                &e.kind,
                Kind::Line { .. }
                    | Kind::Point { .. }
                    | Kind::LwPolyline { .. }
                    | Kind::Polyline { .. }
                    | Kind::Face { .. }
                    | Kind::Insert { .. }
                    | Kind::Block { .. }
            )
        {
            self.polyline_loss(
                "block_ocs",
                &e.name,
                "eğik blok içindeki nesnenin kaynak düzlemi yerel modelde korunamaz",
                e.line,
            );
        }
        match &e.kind {
            Kind::Line { a, b: bb } => {
                let zs = Self::heights(ctx.full, e, [*a, *bb].into_iter(), false);
                let (za, zb) = match zs.as_deref() {
                    Some([za, zb]) => (*za, *zb),
                    _ => (None, None),
                };
                let (a, bb) = (xy(ctx.full.point(*a)), xy(ctx.full.point(*bb)));
                self.push(Entity::Line(LineEntity {
                    ma: None,
                    mb: None,
                    base: b(),
                    a,
                    b: bb,
                    za,
                    zb,
                }));
            }
            Kind::Point { p } => {
                if ctx.in_dimension {
                    return;
                }
                let world = ctx.full.point(*p);
                let z = world[2];
                // KentOS data says when an elevation of 0 is data, not the lack of one (as it does of a line's and a path's).
                let kept = e.meta.as_ref().is_some_and(|m| m.z);
                self.push(Entity::Point(PointEntity {
                    base: b(),
                    p: xy(world),
                    z: (z != 0.0 || kept).then_some(z),
                    parts: None,
                }));
            }
            Kind::Circle { c, r } => {
                let Some(m) = ocs(ctx, ext, c[2]) else {
                    return self.skip(&e.name, BAD_EXTRUSION, e.line);
                };
                if !(*r > 0.0) {
                    return self.skip(&e.name, "yarıçapı sıfır ya da negatif", e.line);
                }
                let z = Self::ocs_plane_z(ctx, ext, e, *c);
                self.circle_or_arc((m, z), xy(*c), *r, None, b(), e);
            }
            Kind::Arc { c, r, a0, a1 } => {
                let Some(m) = ocs(ctx, ext, c[2]) else {
                    return self.skip(&e.name, BAD_EXTRUSION, e.line);
                };
                if !(*r > 0.0) {
                    return self.skip(&e.name, "yarıçapı sıfır ya da negatif", e.line);
                }
                let span = (a1 - a0).rem_euclid(360.0);
                let before = self.out.entities.len();
                let z = Self::ocs_plane_z(ctx, ext, e, *c);
                let angles = (span != 0.0).then_some((*a0, *a1));
                self.circle_or_arc((m, z), xy(*c), *r, angles, b(), e);
                // KentOS data holds the radians the degrees round; they count while the arc still has those angles.
                if let (Some((x0, x1)), true) =
                    (e.meta.as_ref().and_then(|m| m.arc), m.is_identity())
                    && let Some(Entity::Arc(arc)) = self.out.entities.get_mut(before)
                    && same_angle(arc.a0, x0)
                    && same_angle(arc.a1, x1)
                {
                    (arc.a0, arc.a1) = (x0, x1);
                }
            }
            Kind::Ellipse {
                c,
                major,
                ratio,
                t0,
                t1,
            } => self.ellipse(ctx, ext, *c, *major, *ratio, *t0, *t1, b(), e),
            Kind::LwPolyline {
                pts,
                bulges,
                closed,
                elevation,
                widths,
            } => {
                let Some(local) = Map3::ocs(ext) else {
                    return self.skip(&e.name, BAD_EXTRUSION, e.line);
                };
                let placement = local.then(ctx.full);
                let m = placement.plane(*elevation);
                // An elevation of the plane is every vertex's (a mirrored plane's Z runs the other way).
                let zs = Self::heights(
                    placement,
                    e,
                    pts.iter().map(|p| [p[0], p[1], *elevation]),
                    *elevation != 0.0,
                );
                let pts: Vec<Vec2> = pts.iter().map(|p| v(p[0], p[1])).collect();
                self.path(
                    m,
                    !ctx.deformed && ext[0] == 0.0 && ext[1] == 0.0,
                    pts,
                    bulges.clone(),
                    *closed,
                    zs,
                    widths.clone(),
                    b(),
                    e,
                );
            }
            Kind::Polyline {
                flags,
                verts,
                elevation,
            } => self.polyline(ctx, ext, *flags, verts, *elevation, b(), e),
            Kind::Spline {
                flags,
                degree,
                knots,
                weights,
                ctrl,
                fit,
                tangents,
                fit_tolerance,
            } => self.spline(
                ctx,
                *flags,
                *degree,
                knots,
                weights,
                ctrl,
                fit,
                *tangents,
                *fit_tolerance,
                b(),
                e,
            ),
            Kind::Text {
                p,
                p2,
                height,
                rotation,
                text,
                halign,
                valign,
                width,
                style,
                oblique,
                hidden,
                tag,
                prompt,
                constant,
            } => {
                // An attribute definition (ATTDEF, docs/adr/0144 §7).
                if let Some(prompt) = prompt {
                    let def = Text {
                        ext,
                        p: *p,
                        p2: *p2,
                        height: *height,
                        rotation: *rotation,
                        text,
                        halign: *halign,
                        valign: *valign,
                        width: *width,
                        style,
                    };
                    return self.attribute_definition(
                        ctx,
                        &def,
                        tag,
                        prompt,
                        *hidden,
                        *constant,
                        b(),
                        e,
                    );
                }
                if *hidden {
                    return self.skip(
                        "Görünmez öznitelik (ATTRIB)",
                        "blok özniteliği görünmez olarak işaretli",
                        e.line,
                    );
                }
                let start = self.out.entities.len();
                self.text(
                    ctx,
                    ext,
                    *p,
                    *p2,
                    *height,
                    *rotation,
                    text,
                    *halign,
                    *valign,
                    *width,
                    style,
                    b(),
                    e,
                );
                self.give_faces(start, style, *oblique, e.meta.as_ref());
            }
            Kind::MText {
                p,
                height,
                attach,
                xdir,
                rotation,
                text,
                width,
                spacing,
                fill,
                style,
            } => {
                let start = self.out.entities.len();
                self.mtext(
                    ctx,
                    ext,
                    *p,
                    *height,
                    *attach,
                    *xdir,
                    *rotation,
                    text,
                    *width,
                    *spacing,
                    *fill,
                    style,
                    b(),
                    e,
                );
                self.give_faces(start, style, None, e.meta.as_ref());
                // A leader's note (docs/adr/0146 §8).
                if let Some(h) = e.handle {
                    self.mtext_written(h, start);
                }
            }
            Kind::Face { pts, solid } => {
                // SOLID and TRACE are in object coordinates and run 1 2 4 3; 3DFACE is in world coordinates.
                let m = if *solid {
                    Map3::ocs(ext).map(|m| m.then(ctx.full))
                } else {
                    Some(ctx.full)
                };
                let Some(m) = m else {
                    return self.skip(&e.name, BAD_EXTRUSION, e.line);
                };
                let order: [usize; 4] = if *solid { [0, 1, 3, 2] } else { [0, 1, 2, 3] };
                let mut ring: Vec<P3> = order.iter().map(|&i| m.point(pts[i])).collect();
                ring.dedup();
                if ring.len() > 1 && ring.first() == ring.last() {
                    ring.pop();
                }
                if ring.len() < 3 {
                    return self.skip(&e.name, "alanı olmayan (köşeleri çakışık) yüzey", e.line);
                }
                let zs = Self::heights(Map3::IDENTITY, e, ring.iter().copied(), false);
                self.push(Entity::Polygon(PathEntity {
                    space_separator: None,
                    ms: None,
                    base: b(),
                    pts: ring.into_iter().map(xy).collect(),
                    bulges: None,
                    holes: None,
                    zs,
                    parts: None,
                    closed: false,
                    widths: None,
                }));
                if *solid {
                    self.note(
                        "Dolu alan (SOLID, TRACE)",
                        "kapalı alan olarak alındı; dolgusu katman stilinden gelir",
                        e.line,
                    );
                } else {
                    self.note(
                        "3B yüz (3DFACE)",
                        "kapalı alan olarak alındı; köşe kotları korundu",
                        e.line,
                    );
                }
            }
            Kind::Insert {
                name,
                p,
                scale,
                rotation,
                cols,
                rows,
                dc,
                dr,
                attribs,
                bad_attribs,
            } => {
                let mut attrs: BTreeMap<String, String> = attribs
                    .iter()
                    .filter_map(|a| match &a.kind {
                        Kind::Text { tag, text, .. } if !tag.is_empty() => {
                            Some((tag.clone(), text.clone()))
                        }
                        _ => None,
                    })
                    .collect();
                // Docs/adr/4380: a tag KentOS wrote for a name DXF's tags cannot hold takes the name back from KentOS's
                // data, DXF's tags being case-blind; the value is the file's (edited elsewhere, it wins), and a tag no
                // ATTRIB has any more names nothing.
                if let Some(m) = e.meta.as_ref() {
                    for (tag, name) in &m.tag_names {
                        let wanted = tag.to_uppercase();
                        let found = attrs.keys().find(|k| k.to_uppercase() == wanted).cloned();
                        if let Some(k) = found
                            && !attrs.contains_key(name)
                            && let Some(v) = attrs.remove(&k)
                        {
                            attrs.insert(name.clone(), v);
                        }
                    }
                }
                // Docs/adr/4800: the values of its definition's attributes take the names its ATTDEFs keep, by the
                // same rule (the file's tag still the one KentOS wrote; a name already there left as it is).
                for (wanted, named) in self.defined_names(name).0 {
                    let found = attrs.keys().find(|k| k.to_uppercase() == wanted).cloned();
                    if let Some(k) = found
                        && !attrs.contains_key(&named)
                        && let Some(v) = attrs.remove(&k)
                    {
                        attrs.insert(named, v);
                    }
                }
                let placed = Placed {
                    p: *p,
                    scale: *scale,
                    rotation: *rotation,
                    array: (*cols, *rows, *dc, *dr),
                };
                // A KentOS table (docs/adr/0184 §7): its INSERT carries it; else its block's lines and words.
                if ctx.chain.is_empty()
                    && let Some(json) = e.meta.as_ref().and_then(|m| m.table.as_deref())
                {
                    match self.table_of(e, ctx, &layer, json, &placed) {
                        Ok(t) => return self.push(Entity::Table(Box::new(t))),
                        Err(why) => self.note("Tablo", why, e.line),
                    }
                }
                // A KentOS dimension or leader written as its look (docs/adr/0327 §6): its INSERT carries it.
                if ctx.chain.is_empty()
                    && let Some(json) = e.meta.as_ref().and_then(|m| m.object.as_deref())
                {
                    match self.whole_of(e, ctx, &layer, json, &placed) {
                        Ok((o, uid)) => {
                            let arch = is_arch(&o);
                            let before = self.out.entities.len();
                            self.push(o);
                            if arch && !self.defining && self.out.entities.len() > before {
                                self.out.arch_uids.push(uid);
                            }
                            return;
                        }
                        Err(why) => self.note("KentOS nesnesi", why, e.line),
                    }
                }
                // A KentOS text along a curve (docs/adr/0196 §5): its INSERT carries it; else its block's letters.
                if ctx.chain.is_empty()
                    && let Some(json) = e.meta.as_ref().and_then(|m| m.along.as_deref())
                {
                    match self.curved_of(e, ctx, &layer, json, &placed) {
                        Ok(t) => return self.push(Entity::Text(t)),
                        Err(why) => self.note("Eğri boyunca yazı", why, e.line),
                    }
                }
                if self.keep_insert(ctx, e, &layer, name, &placed, attrs) {
                    // Its values are the insert's attributes (docs/adr/0144 §7): the insert shows
                    // those its definition defines; any other shown one comes in as a text too.
                    let defined = self.defined_tags(name);
                    let mut other = false;
                    for a in attribs {
                        if let Kind::Text { tag, hidden, .. } = &a.kind
                            && (*hidden || defined.contains(tag))
                        {
                            continue;
                        }
                        other = true;
                        // Attributes are already placed in the insert's own frame.
                        self.emit(a, ctx);
                    }
                    if other {
                        self.note(
                            "Blok özniteliği (ATTRIB)",
                            "tanımında karşılığı olmayan özniteliğin değeri yerleştirmenin özniteliği oldu; görünen yazısı ayrıca yazı olarak alındı",
                            e.line,
                        );
                    }
                } else {
                    self.insert(
                        ctx, e, &layer, name, *p, *scale, *rotation, *cols, *rows, *dc, *dr,
                    );
                    // Attributes are already placed in the insert's own frame.
                    for a in attribs {
                        self.emit(a, ctx);
                    }
                }
                for (reason, line) in bad_attribs {
                    self.skip("Blok özniteliği (ATTRIB)", reason, *line);
                }
            }
            Kind::Hatch(h) => self.hatch(ctx, ext, h, b(), e),
            Kind::Block { block, what } => self.anonymous_block(ctx, e, &layer, block, what),
            Kind::Dimension {
                block,
                groups,
                style,
                own_style,
                overrides,
            } => {
                // A dimension KentOS wrote comes back as the same dimension, while nothing moved it
                // (at the top of the file, in the plane); another program's ordinate (from the
                // origin), arc length and jogged radius come in as KentOS's own (docs/adr/0147 §8);
                // otherwise its block draws it, as any other's.
                let what = match groups.entity.as_str() {
                    "ARC_DIMENSION" => "Yay uzunluğu ölçüsü (ARC_DIMENSION)",
                    "LARGE_RADIAL_DIMENSION" => "Kırıklı yarıçap ölçüsü (LARGE_RADIAL_DIMENSION)",
                    _ => "Ölçü (DIMENSION)",
                };
                let meta = e.meta.as_ref();
                let own = meta.and_then(|m| m.dimension.as_ref());
                let flat = ctx.tf.is_identity() && ext == [0.0, 0.0, 1.0];
                if let Some(k) = own {
                    let mask = meta.is_some_and(|m| m.mask);
                    match dimension::read_back(groups, k, b(), mask).filter(|_| flat) {
                        Some(mut d) => {
                            // Its look as KentOS wrote it, its style the reader's (docs/adr/0183 §7).
                            d.look = self.kentos_look(style, meta);
                            self.push(Entity::Dimension(Box::new(d)))
                        }
                        None => {
                            self.note(
                                what,
                                "KentOS ölçüsü başka bir programda değiştirilmiş; ölçü olarak geri alınamadı",
                                e.line,
                            );
                            self.anonymous_block(ctx, e, &layer, block, what);
                        }
                    }
                    return;
                }
                // Its style's text height (DIMTXT × DIMSCALE, the entity's own changes first) and fill; DIMTXT is the
                // value's capitals' height, KentOS's em over its face's share (docs/adr/8046 §3).
                let named = style;
                let style = own_style.over(self.dim_style(named));
                // Its style's variables as the file has them (no style is taken in for this).
                let vars = match self.lib.dim_records.get(&named.to_uppercase()) {
                    Some((_, v)) => (**overrides).clone().over(v),
                    None => (**overrides).clone(),
                };
                let share = super::super::styles::dim_share(
                    &vars,
                    &self.lib.style_handles,
                    &self.lib.text_records,
                );
                let height = super::super::capitals::read(
                    style.text_length().unwrap_or(DIMENSION_HEIGHT),
                    share,
                );
                let mask = style.fill == Some(1);
                match dimension::foreign(groups, b(), height, mask) {
                    dimension::Foreign::Taken(mut d) if flat => {
                        // Its look from its DIMSTYLE and its own changes (docs/adr/0183 §7).
                        d.look = self.look_of_vars(named, (**overrides).clone());
                        self.push(Entity::Dimension(Box::new(*d)))
                    }
                    dimension::Foreign::Taken(_) => {
                        self.anonymous_block(ctx, e, &layer, block, what);
                    }
                    dimension::Foreign::Block(why) => {
                        if let Some(why) = why {
                            self.note(what, why, e.line);
                        }
                        self.anonymous_block(ctx, e, &layer, block, what);
                    }
                }
            }
            Kind::Xline { p, dir, ray } => {
                let d = ctx.tf.linear(xy(*dir));
                let l = hypot(d.x, d.y);
                if !(l > 0.0) {
                    return self.skip(&e.name, "doğrultusu yok (dünya düzlemine dik)", e.line);
                }
                // A direction the file gives as a unit vector stays as written (bit for bit).
                let dir = if (l - 1.0).abs() <= 4.0 * f64::EPSILON {
                    d
                } else {
                    v(d.x / l, d.y / l)
                };
                let c = ConstructionEntity {
                    base: b(),
                    p: ctx.tf.apply(xy(*p)),
                    dir,
                };
                self.push(if *ray {
                    Entity::Ray(c)
                } else {
                    Entity::Xline(c)
                });
            }
            // A WIPEOUT is a mask (docs/adr/0310, 9227): an area of the drawing's background over what is drawn
            // before it, its frame drawn as the drawing's WIPEOUTVARIABLES say.
            Kind::Wipeout { ring } => {
                let mut ring: Vec<P3> = ring.iter().map(|p| ctx.full.point(*p)).collect();
                ring.dedup();
                if ring.len() > 1 && ring.first() == ring.last() {
                    ring.pop();
                }
                if ring.len() < 3 || !ring.iter().all(|p| p.iter().all(|v| v.is_finite())) {
                    return self.skip("Maske (WIPEOUT)", "sınırının üç köşesi yok", e.line);
                }
                let mut base = b();
                base.look.wipeout = Some(kentos_contracts::look::Wipeout {
                    frame: self.wipeout_frames,
                });
                // Its corners' Zs (docs/adr/9407 decision 27), as a face's.
                let zs = Self::heights(Map3::IDENTITY, e, ring.iter().copied(), false);
                self.push(Entity::Polygon(PathEntity {
                    space_separator: None,
                    ms: None,
                    base,
                    pts: ring.into_iter().map(xy).collect(),
                    bulges: None,
                    holes: None,
                    zs,
                    parts: None,
                    closed: false,
                    widths: None,
                }));
                self.note(
                    "Maske (WIPEOUT)",
                    "çizimin zemin rengiyle dolan maske alanı olarak alındı; kendinden önce çizileni örter",
                    e.line,
                );
            }
            // An IMAGE's file is not in the drawing (docs/adr/9227): its frame where the image was, a closed line, and
            // the file named, as a CAD program shows an image whose file it cannot find.
            Kind::Image { ring, def } => {
                let mut ring: Vec<P3> = ring.iter().map(|p| ctx.full.point(*p)).collect();
                ring.dedup();
                if ring.len() > 1 && ring.first() == ring.last() {
                    ring.pop();
                }
                // An image whose file is not named still shows where it was (plan/render.md RM-19's tests: it was left
                // out, frame and all).
                let file = def
                    .and_then(|h| self.images.get(&h).cloned())
                    .filter(|f| !f.trim().is_empty());
                if ring.len() < 3 || !ring.iter().all(|p| p.iter().all(|v| v.is_finite())) {
                    let said = match &file {
                        Some(file) => format!(
                            "raster görüntünün (“{file}”) dosyası çizimin içinde değil ve boyu yok; çerçevesi de alınamadı"
                        ),
                        None => "raster görüntünün dosyası adlandırılmamış ve boyu yok; alınmadı"
                            .to_owned(),
                    };
                    return self.skip("IMAGE", &said, e.line);
                }
                // Its corners' Zs (docs/adr/9407 decision 27), as a face's.
                let zs = Self::heights(Map3::IDENTITY, e, ring.iter().copied(), false);
                self.push(Entity::Polyline(PathEntity {
                    space_separator: None,
                    ms: None,
                    base: b(),
                    pts: ring.into_iter().map(xy).collect(),
                    bulges: None,
                    holes: None,
                    zs,
                    parts: None,
                    closed: true,
                    widths: None,
                }));
                let said = match &file {
                    Some(file) => format!(
                        "“{file}” dosyası çizimin içinde değil; görüntünün yerini gösteren çerçevesi alındı. Dosyayı Altlık ile ekleyin"
                    ),
                    None => "raster görüntünün dosyası adlandırılmamış; yerini gösteren çerçevesi alındı".to_owned(),
                };
                self.note("Görüntü (IMAGE)", &said, e.line);
            }
            Kind::OleFrame { a, b: c } => {
                // An embedded document (a table, a picture, a text): its content is another program's data, its frame
                // shows where it lies (docs/adr/9231), as an image's does.
                let ring: Vec<P3> = [*a, [c[0], a[1], a[2]], *c, [a[0], c[1], c[2]]]
                    .iter()
                    .map(|p| ctx.full.point(*p))
                    .collect();
                let plan: Vec<Vec2> = ring.iter().map(|p| xy(*p)).collect();
                let area: f64 = (0..4)
                    .map(|i| plan[i].x * plan[(i + 1) % 4].y - plan[(i + 1) % 4].x * plan[i].y)
                    .sum();
                if !area.is_finite() || area == 0.0 {
                    return self.skip(
                        "OLE2FRAME",
                        "gömülü belgenin çerçevesi yok; alınmadı",
                        e.line,
                    );
                }
                // Its corners' Zs (docs/adr/9407 decision 27), as a face's.
                let zs = Self::heights(Map3::IDENTITY, e, ring.iter().copied(), false);
                self.push(Entity::Polyline(PathEntity {
                    space_separator: None,
                    ms: None,
                    base: b(),
                    pts: ring.into_iter().map(xy).collect(),
                    bulges: None,
                    holes: None,
                    zs,
                    parts: None,
                    closed: true,
                    widths: None,
                }));
                self.note(
                    "OLE nesnesi (OLE2FRAME)",
                    "gömülü belgenin (tablo, resim, metin) içeriği alınmadı; yerini gösteren çerçevesi alındı",
                    e.line,
                );
            }
            Kind::Leader { .. } => self.leader(ctx, b(), e),
            Kind::MLeader(m) => self.mleader(ctx, m, b(), e),
            Kind::Unsupported(name) => {
                let reason = match name.as_str() {
                    "OLEFRAME" | "PDFUNDERLAY" | "DWFUNDERLAY" | "DGNUNDERLAY" => {
                        "raster görüntü ve gömülü/altlık nesneleri alınmaz"
                    }
                    "3DSOLID" | "BODY" | "REGION" | "SURFACE" | "PLANESURFACE"
                    | "EXTRUDEDSURFACE" | "LOFTEDSURFACE" | "REVOLVEDSURFACE" | "SWEPTSURFACE"
                    | "MESH" | "POLYFACE" => "3B katı, yüzey ve bölge nesneleri alınmaz",
                    "MLINE" => {
                        "çoklu çizgi (MLINE) alınmaz; çizim programında patlatıp (EXPLODE) yeniden kaydedin"
                    }
                    "VIEWPORT" => "görünüm pencereleri pafta düzenine aittir",
                    "SHAPE" => "şekil (SHAPE) yazı tipi dosyası gerektirir; alınmaz",
                    "TOLERANCE" => "geometrik tolerans çerçevesi alınmaz",
                    _ => "bu nesne türü tanınmıyor",
                };
                self.skip(name, reason, e.line);
            }
        }
    }
}
