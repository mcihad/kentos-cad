//! Circles, arcs, ellipses, paths, polylines and splines written (emit.rs's Emitter).

use super::*;

impl<'l> Emitter<'l> {
    /// A circle (or an arc from `angles`, degrees counter-clockwise) under a map: a circle or arc while the map keeps
    /// shapes, else an ellipse; in its plane at `z` (docs/adr/9407 decision 27).
    pub(super) fn circle_or_arc(
        &mut self,
        (m, z): (Tf, Option<f64>),
        c: Vec2,
        r: f64,
        angles: Option<(f64, f64)>,
        b: EntityBase,
        e: &Parsed,
    ) {
        let center = m.apply(c);
        match m.similarity() {
            Some(Similarity {
                scale,
                angle,
                mirror,
            }) => {
                let r = r * scale;
                match angles {
                    None => self.push(Entity::Circle(CircleEntity {
                        base: b,
                        c: center,
                        r,
                        z,
                    })),
                    Some((a0, a1)) => {
                        let (a0, a1) = (rad(a0), rad(a1));
                        let (s, t) = if mirror {
                            (angle - a1, angle - a0)
                        } else {
                            (a0 + angle, a1 + angle)
                        };
                        self.push(Entity::Arc(ArcEntity {
                            base: b,
                            c: center,
                            r,
                            a0: norm_angle(s),
                            a1: norm_angle(t),
                            z,
                        }));
                    }
                }
            }
            None => {
                let u = m.linear(v(r, 0.0));
                let w = m.linear(v(0.0, r));
                let (t0, t1) = match angles {
                    None => (0.0, 0.0),
                    Some((a0, a1)) => {
                        let (a0, a1) = (rad(a0), rad(a1));
                        (a0, if a1 > a0 { a1 } else { a1 + TAU })
                    }
                };
                match ellipse_from(center, u, w, t0, t1, angles.is_none()) {
                    Some(el) => {
                        self.push(Entity::Ellipse(EllipseEntity {
                            base: b,
                            c: el.c,
                            major: el.major,
                            ratio: el.ratio,
                            t0: el.t0,
                            t1: el.t1,
                            z,
                        }));
                        self.note(
                            &e.name,
                            "eşit olmayan ölçekle eklendiği için elips oldu",
                            e.line,
                        );
                    }
                    None => self.edge_on((center, z), u, w, t0, t1, angles.is_none(), b, e),
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn ellipse(
        &mut self,
        ctx: &Ctx,
        ext: P3,
        c: P3,
        major: P3,
        ratio: f64,
        t0: f64,
        t1: f64,
        b: EntityBase,
        e: &Parsed,
    ) {
        if !(ratio > 0.0 && ratio <= 1.0) {
            return self.skip(&e.name, "eksen oranı 0 ile 1 arasında değil", e.line);
        }
        let full = (t1 - t0).abs() >= TAU - 1e-9 || t1 == t0;
        // Its plane's Z (docs/adr/9407 decision 27): its centre's, in the world, while its plane is level (its axis in
        // it); else it comes in as its plan.
        let z = (ext[0] == 0.0 && ext[1] == 0.0 && major[2] == 0.0)
            .then(|| Self::plane_z(ctx.full, e, c))
            .flatten();
        if ctx.tf.is_identity() && ext == [0.0, 0.0, 1.0] && major[2] == 0.0 {
            // The model keeps DXF's own form: copy it.
            let (t0, t1) = if full {
                (0.0, 0.0)
            } else {
                (norm_angle(t0), norm_angle(t1))
            };
            if !(hypot(major[0], major[1]) > 0.0) {
                return self.skip(&e.name, "büyük ekseni sıfır", e.line);
            }
            return self.push(Entity::Ellipse(EllipseEntity {
                base: b,
                c: xy(c),
                major: xy(major),
                ratio,
                t0,
                t1,
                z,
            }));
        }
        // The minor axis is the normal × major (both in world coordinates); only their plan views count.
        let l = kentos_num::hypot3(ext[0], ext[1], ext[2]);
        if !(l > 0.0) {
            return self.skip(&e.name, BAD_EXTRUSION, e.line);
        }
        let n = [ext[0] / l, ext[1] / l, ext[2] / l];
        let minor = [
            (n[1] * major[2] - n[2] * major[1]) * ratio,
            (n[2] * major[0] - n[0] * major[2]) * ratio,
            (n[0] * major[1] - n[1] * major[0]) * ratio,
        ];
        let u = xy(ctx.full.vector(major));
        let w = xy(ctx.full.vector(minor));
        let (t0, t1) = if t1 > t0 { (t0, t1) } else { (t0, t1 + TAU) };
        match ellipse_from(xy(ctx.full.point(c)), u, w, t0, t1, full) {
            Some(el) => self.push(Entity::Ellipse(EllipseEntity {
                base: b,
                c: el.c,
                major: el.major,
                ratio: el.ratio,
                t0: el.t0,
                t1: el.t1,
                z,
            })),
            None => self.edge_on((xy(ctx.full.point(c)), z), u, w, t0, t1, full, b, e),
        }
    }

    /// A circle, arc or ellipse seen edge on, its plan view without width (docs/adr/9231): the segment it is in plan,
    /// as a plan shows it, at its plane's Z when that is level (a map that flattens it). It was left out ("görüş
    /// doğrultusuna dik"): TEKNOKENT MİMARİ's 28 circles. One that is a point is left out.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn edge_on(
        &mut self,
        (c, z): (Vec2, Option<f64>),
        u: Vec2,
        w: Vec2,
        t0: f64,
        t1: f64,
        full: bool,
        b: EntityBase,
        e: &Parsed,
    ) {
        match crate::geom::edge_on(c, u, w, t0, t1, full) {
            Some((a, end)) => {
                self.push(Entity::Line(LineEntity {
                    ma: None,
                    mb: None,
                    base: b,
                    a,
                    b: end,
                    za: z,
                    zb: z,
                }));
                self.note(
                    &e.name,
                    "görüş doğrultusuna dik; planda göründüğü gibi doğru parçası olarak alındı",
                    e.line,
                );
            }
            None => self.skip(
                &e.name,
                "görüş doğrultusuna dik ve bir noktaya iniyor",
                e.line,
            ),
        }
    }

    /// A vertex path (LWPOLYLINE, POLYLINE) in object coordinates, with the
    /// elevation of each vertex when it has them (`heights`) and its edges'
    /// widths (docs/adr/0258 §2): bulges and widths kept while the map keeps
    /// shapes. A closed one is an area unless KentOS marked it a closed line,
    /// or the reader reads closed polylines as lines, or it has too few
    /// vertices for an area (docs/adr/0258 §1).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn path(
        &mut self,
        m: Tf,
        preserves_shape: bool,
        pts: Vec<Vec2>,
        mut bulges: Vec<f64>,
        closed: bool,
        zs: Option<Vec<Option<f64>>>,
        widths: Option<Vec<[f64; 2]>>,
        b: EntityBase,
        e: &Parsed,
    ) {
        let mut pts = pts;
        let mut zs = zs.filter(|z| z.len() == pts.len());
        let mut widths = widths
            .filter(|w| w.len() == pts.len() && w.iter().any(|[a, b]| *a != 0.0 || *b != 0.0));
        bulges.resize(pts.len(), 0.0);
        // A closed path that repeats its first vertex: the repeat is not a corner.
        if closed
            && pts.len() > 1
            && pts.first() == pts.last()
            && zs.as_ref().is_none_or(|z| z.first() == z.last())
        {
            pts.pop();
            bulges.pop();
            if let Some(w) = widths.as_mut() {
                w.pop();
            }
            if let Some(z) = zs.as_mut() {
                z.pop();
            }
        }
        if pts.len() < 2 {
            return self.skip(&e.name, "iki köşesi yok", e.line);
        }
        let wide = widths.is_some();
        let (pts, bulges, zs, widths) = match (
            has_arcs(&bulges),
            m.similarity().filter(|_| preserves_shape),
        ) {
            (_, Some(s)) => {
                let pts: Vec<Vec2> = pts.iter().map(|p| m.apply(*p)).collect();
                let bulges: Vec<f64> = if s.mirror {
                    bulges.iter().map(|x| -x).collect()
                } else {
                    bulges
                };
                // Widths are lengths: the map's scale (a block's, the file's unit) is theirs.
                let widths = widths.map(|w| {
                    w.iter()
                        .map(|[a, b]| [a * s.scale, b * s.scale])
                        .collect::<Vec<_>>()
                });
                (pts, bulges, zs, widths)
            }
            (false, None) => {
                // A straight wide edge is a strip between two lines; an affine map keeps lines parallel, so its
                // image is again a strip, its width across the mapped edge the source's times |det M| / |M·t|
                // (t the edge's unit direction; docs/adr/1061 §3). Only the end cuts lean.
                // Only a level path (one elevation, or none): a tilted one's widths lie in its own plane, not the
                // plan's, and stay the safe refusal (the plan's 3B boundary).
                let level = zs
                    .as_ref()
                    .is_none_or(|z| z.windows(2).all(|w| w[0] == w[1]));
                let widths = widths
                    .as_ref()
                    .filter(|_| level)
                    .and_then(|w| exact_widths(m, &pts, w, closed));
                if widths.is_some() {
                    self.out.report.decide(
                        Topic::Block,
                        "block_nonuniform_widths_exact",
                        "Genişlikli çoklu çizgi",
                        "eşit olmayan ölçekle eklendi: her kenarın genişliği kenarına dik yeniden ölçüldü (kesin); uç ve köşe kesimleri kaynakta kenara dikti, burada değil",
                        e.line,
                    );
                }
                (
                    pts.iter().map(|p| m.apply(*p)).collect(),
                    bulges,
                    zs,
                    widths,
                )
            }
            (true, None) if !closed && !wide && zs.is_none() => {
                // An open, flat, widthless line with arcs: its image is exact as a rational quadratic NURBS, an arc
                // being a rational Bézier whose control points an affine map moves and whose weights it keeps
                // (docs/adr/1061 §3). The polyline's vertex editing is what goes, said; nothing is sampled.
                if let Some((ctrl, weights, knots)) = arcs_as_nurbs(m, &pts, &bulges) {
                    self.out.report.decide(
                        Topic::Block,
                        "block_nonuniform_arcs_nurbs",
                        &e.name,
                        "yaylı kenarları eşit olmayan ölçekle eklendi: eliptik yaylar kesin NURBS (2. derece, ağırlıklı) oldu; çoklu çizginin köşe düzenlemesi yerine NURBS düzenlemesi",
                        e.line,
                    );
                    return self.push(Entity::Nurbs(NurbsEntity {
                        base: b,
                        degree: 2,
                        ctrl,
                        knots,
                        weights: Some(weights),
                        closed: false,
                        periodic: false,
                        fit: None,
                        tangents: None,
                        fit_tolerance: None,
                        zs: None,
                        fit_zs: None,
                    }));
                }
                let ring = bulge_path_points(&pts, &bulges, closed);
                self.polyline_loss(
                    "nonuniform_bulge",
                    &e.name,
                    "yaylı kenarları eşit olmayan ölçekle eklendiği için noktalara bölündü",
                    e.line,
                );
                let n = ring.len();
                (
                    ring.iter().map(|p| m.apply(*p)).collect(),
                    vec![0.0; n],
                    zs,
                    None,
                )
            }
            (true, None) => {
                // A stretched arc is an elliptic arc; the model's paths hold circular arcs only.
                let ring = bulge_path_points(&pts, &bulges, closed);
                // The points sampled along an arc edge take the elevation the edge has there.
                let zs = zs.map(|z| bulge_path_zs(&pts, &bulges, &z, closed));
                self.polyline_loss(
                    "nonuniform_bulge",
                    &e.name,
                    "yaylı kenarları eşit olmayan ölçekle eklendiği için noktalara bölündü",
                    e.line,
                );
                let n = ring.len();
                (
                    ring.iter().map(|p| m.apply(*p)).collect(),
                    vec![0.0; n],
                    zs,
                    None,
                )
            }
        };
        if wide && widths.is_none() {
            self.polyline_loss(
                "nonuniform_width",
                "Genişlikli çoklu çizgi",
                "eşit olmayan ölçekle eklendiği için genişliği alınmadı; çizgi ekseniyle geldi",
                e.line,
            );
        }
        let zs = zs.filter(|z| z.len() == pts.len() && z.iter().any(Option::is_some));
        let open = !closed;
        let mut bulges = bulges;
        if open {
            bulges.truncate(pts.len().saturating_sub(1));
        }
        let bulges = bulges.iter().any(|&x| x != 0.0).then_some(bulges);
        let line = self.closed_lines || e.meta.as_ref().is_some_and(|m| m.line);
        if closed && !line && (pts.len() >= 3 || bulges.is_some()) {
            if widths.is_some() {
                self.polyline_loss(
                    "area_width", "Genişlikli kapalı çoklu çizgi",
                    "kapalı alan olarak alındığı için genişliği alınmadı; genişliğiyle almak için kapalı çoklu çizgileri çizgi olarak alın",
                    e.line,
                );
            }
            self.push(Entity::Polygon(PathEntity {
                space_separator: None,
                ms: None,
                base: b,
                pts,
                bulges,
                holes: None,
                zs,
                parts: None,
                closed: false,
                widths: None,
            }));
        } else {
            // An open line's last vertex has no edge; widths all 0, or out of their rule, are none.
            let mut widths = widths;
            if open && let Some(last) = widths.as_mut().and_then(|w| w.last_mut()) {
                *last = [0.0, 0.0];
            }
            let closed = closed && pts.len() >= 2;
            let widths = widths.filter(|w| w.iter().any(|[a, b]| *a != 0.0 || *b != 0.0));
            let widths = match widths {
                Some(w)
                    if kentos_contracts::path_extras_problem(
                        pts.len(),
                        closed,
                        Some(&w),
                        false,
                        false,
                    )
                    .is_some() =>
                {
                    self.polyline_loss(
                        "invalid_width",
                        "Genişlikli çoklu çizgi",
                        "genişlikleri geçersiz (eksi ya da sonsuz) olduğu için alınmadı",
                        e.line,
                    );
                    None
                }
                w => w,
            };
            self.push(Entity::Polyline(PathEntity {
                space_separator: None,
                ms: None,
                base: b,
                pts,
                bulges,
                holes: None,
                zs,
                parts: None,
                closed,
                widths,
            }));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn polyline(
        &mut self,
        ctx: &Ctx,
        ext: P3,
        flags: i64,
        verts: &[Vertex],
        elevation: f64,
        b: EntityBase,
        e: &Parsed,
    ) {
        if flags & (16 | 64) != 0 {
            return self.skip(
                "3B ağ (POLYLINE)",
                "çokyüzlü ve ızgara ağları alınmaz",
                e.line,
            );
        }
        // Spline frame control points are not on the curve.
        let verts: Vec<&Vertex> = verts.iter().filter(|x| x.flags & 16 == 0).collect();
        let closed = flags & 1 == 1;
        if flags & 8 != 0 {
            // 3D polyline: world coordinates, straight segments, a height at each vertex; no widths.
            let pts: Vec<Vec2> = verts.iter().map(|x| xy(ctx.full.point(x.p))).collect();
            let zs = Self::heights(ctx.full, e, verts.iter().map(|x| x.p), false);
            return self.path(Tf::IDENTITY, true, pts, Vec::new(), closed, zs, None, b, e);
        }
        let Some(local) = Map3::ocs(ext) else {
            return self.skip(&e.name, BAD_EXTRUSION, e.line);
        };
        let placement = local.then(ctx.full);
        let m = placement.plane(elevation);
        // A 2D polyline's elevation is its plane's: every vertex's, as a LWPOLYLINE's.
        let zs = Self::heights(
            placement,
            e,
            verts.iter().map(|x| [x.p[0], x.p[1], elevation]),
            elevation != 0.0,
        );
        let pts: Vec<Vec2> = verts.iter().map(|x| xy(x.p)).collect();
        let bulges: Vec<f64> = verts.iter().map(|x| x.bulge).collect();
        // Its vertices' widths (docs/adr/0258 §2).
        let widths = verts
            .iter()
            .any(|x| x.widths != [0.0, 0.0])
            .then(|| verts.iter().map(|x| x.widths).collect());
        self.path(
            m,
            !ctx.deformed && ext[0] == 0.0 && ext[1] == 0.0,
            pts,
            bulges,
            closed,
            zs,
            widths,
            b,
            e,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn spline(
        &mut self,
        ctx: &Ctx,
        flags: i64,
        degree: i64,
        knots: &[f64],
        weights: &[f64],
        ctrl: &[P3],
        fit: &[P3],
        tangents: [Option<P3>; 2],
        fit_tolerance: Option<f64>,
        b: EntityBase,
        e: &Parsed,
    ) {
        // KentOS data: the curve is KentOS's own through the fit points, and whether it is closed.
        let own = e.meta.as_ref().and_then(|m| m.curve);
        let closed = own.unwrap_or(flags & 1 == 1);
        // Its points' Zs (docs/adr/9407 decision 27): the control points' and then the fit points', by the zero rule
        // over the whole curve; each point its own Z in the world, in a tilted block too.
        let (ctrl_zs, fit_zs) =
            match Self::heights(ctx.full, e, ctrl.iter().chain(fit).copied(), false) {
                Some(mut zs) => {
                    let fit_zs = zs.split_off(ctrl.len());
                    (Some(zs), Some(fit_zs))
                }
                None => (None, None),
            };
        // A closed curve's repeated first point goes; so does its Z.
        let repeats = |closed: bool| closed && fit.len() > 2 && fit.first() == fit.last();
        let fit_pts = |closed: bool| {
            let mut pts: Vec<Vec2> = fit.iter().map(|p| xy(ctx.full.point(*p))).collect();
            if repeats(closed) {
                pts.pop();
            }
            pts
        };
        let fit_heights = |closed: bool| {
            let mut zs = fit_zs.clone()?;
            if repeats(closed) {
                zs.pop();
            }
            zs.iter().any(Option::is_some).then_some(zs)
        };
        // A control-point curve is kept exactly as a NURBS curve (docs/adr/0259 §4): B-splines are
        // affine-invariant, so the control points, fit points and tangents mapped by the insert's
        // transform are the curve; the knots and weights are the file's.
        if own.is_none() && ctrl.len() >= 2 {
            let cps: Vec<Vec2> = ctrl.iter().map(|q| xy(ctx.full.point(*q))).collect();
            let w = (flags & 4 != 0 && weights.len() == cps.len()).then(|| weights.to_vec());
            if let Ok(d) = u32::try_from(degree) {
                let tangent = |t: Option<P3>| {
                    t.and_then(|t| {
                        let d = xy(ctx.full.vector(t));
                        let l = kentos_num::hypot(d.x, d.y);
                        (l > 0.0).then(|| v(d.x / l, d.y / l))
                    })
                };
                let tangents = [tangent(tangents[0]), tangent(tangents[1])];
                let n = NurbsEntity {
                    base: b.clone(),
                    degree: d,
                    ctrl: cps.clone(),
                    knots: knots.to_vec(),
                    weights: w.clone(),
                    closed,
                    periodic: flags & 2 == 2,
                    fit: (fit.len() >= 2).then(|| fit_pts(false)),
                    tangents: tangents.iter().any(Option::is_some).then_some(tangents),
                    fit_tolerance: fit_tolerance
                        .filter(|t| t.is_finite() && *t >= 0.0)
                        .map(|t| t * ctx.tf.similarity().map_or(1.0, |s| s.scale)),
                    zs: ctrl_zs.clone().filter(|z| z.iter().any(Option::is_some)),
                    fit_zs: (fit.len() >= 2).then(|| fit_heights(false)).flatten(),
                };
                if n.problem().is_none() {
                    return self.push(Entity::Nurbs(n));
                }
            }
            // Numbers no NURBS curve takes (a degree above 11, inconsistent knots): its points.
            let Ok(p) = usize::try_from(degree) else {
                return self.skip("Eğri (SPLINE)", "derecesi geçersiz", e.line);
            };
            if p > nurbs::MAX_DEGREE {
                return self.skip(
                    "Eğri (SPLINE)",
                    &format!(
                        "derecesi {p}; en çok {} okunur (DXF yazıcıları en çok 11 yazar)",
                        nurbs::MAX_DEGREE
                    ),
                    e.line,
                );
            }
            if p == 0 || knots.len() != ctrl.len() + p + 1 {
                return self.skip(
                    "Eğri (SPLINE)",
                    "denetim noktası ve düğüm sayıları tutarsız",
                    e.line,
                );
            }
            // Its Zs do not follow its sampled points: the curve comes in flat, said.
            if ctrl_zs
                .as_ref()
                .is_some_and(|z| z.iter().any(Option::is_some))
            {
                self.polyline_loss(
                    "nonplanar_spline",
                    "Eğri (SPLINE)",
                    "NURBS eğrisi olarak alınamadığı için çoklu çizgiye çevrildi; noktalarının kotları alınmadı",
                    e.line,
                );
            }
            let pts = if p == 1 && w.is_none() {
                cps
            } else {
                match nurbs::sample(p, knots, &cps, w.as_deref(), SAMPLE_TOLERANCE) {
                    Some(pts) => {
                        self.note(
                            "Denetim noktalı eğri (SPLINE)",
                            "NURBS eğrisi olarak alınamadı (derece 11'i aşıyor ya da düğümler kuralına uymuyor); 1 mm içinde çoklu çizgiye çevrildi",
                            e.line,
                        );
                        pts
                    }
                    None => {
                        return self.skip(
                            "Eğri (SPLINE)",
                            "eğri hesaplanamadı (düğümler geçersiz)",
                            e.line,
                        );
                    }
                }
            };
            return self.path(
                Tf::IDENTITY,
                true,
                pts,
                Vec::new(),
                closed,
                None,
                None,
                b,
                e,
            );
        }
        if fit.len() >= 2 {
            if own.is_none() {
                self.note("Eğri (SPLINE)", "yalnız geçiş noktaları vardı: KentOS eğrisi (Catmull-Rom) olarak kuruldu; noktalar arasındaki biçim küçük farklar gösterebilir", e.line);
            }
            if ctx.tf.similarity().is_none() {
                self.note(
                    "Eğri (SPLINE)",
                    "eşit olmayan ölçekle eklendi; geçiş noktaları dönüştürüldü, eğri yaklaşık",
                    e.line,
                );
            }
            return self.push(Entity::Spline(SplineEntity {
                base: b,
                pts: fit_pts(closed),
                closed,
                zs: fit_heights(closed),
            }));
        }
        self.skip("Eğri (SPLINE)", "denetim ve geçiş noktası yok", e.line);
    }
}
