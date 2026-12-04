//! Arcs, polylines, paths, ellipses, NURBS and splines written (entities.rs's Writer).

use super::*;

impl Writer<'_> {
    /// An ARC (angles in degrees as DXF has them; the exact radians in the extended data when degrees lose a bit), its
    /// centre at its plane's Z (docs/adr/9407 decision 27).
    pub(super) fn arc(
        &mut self,
        base: &EntityBase,
        (c, z): (Vec2, Option<f64>),
        r: f64,
        a0: f64,
        a1: f64,
        m: &mut Meta,
    ) {
        self.begin("ARC", base);
        self.out.str(100, "AcDbCircle");
        self.out.xyz_at(10, c, z);
        m.z = z == Some(0.0);
        self.out.real(40, r);
        self.out.str(100, "AcDbArc");
        let (d0, d1) = (deg(a0), deg(a1));
        self.out.real(50, d0);
        self.out.real(51, d1);
        // What the reader makes of the degrees: radians, turned into [0, 2π).
        let back = |d: f64| norm_angle(rad(d) + 0.0);
        if back(d0) != a0 || back(d1) != a1 {
            m.arc = Some((a0, a1));
        }
        self.grow_round(c, r);
    }

    /// A LWPOLYLINE; `elevation` is its one elevation (group 38), when it has one;
    /// `widths` a polyline's (docs/adr/0258 §2): one constant width (43) when
    /// every edge starts and ends with it, else each vertex's start and end (40, 41).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lwpolyline(
        &mut self,
        base: &EntityBase,
        pts: &[Vec2],
        bulges: Option<&[f64]>,
        closed: bool,
        elevation: Option<f64>,
        widths: Option<&[[f64; 2]]>,
        meta: Meta,
    ) -> u64 {
        let h = self.begin("LWPOLYLINE", base);
        self.out.str(100, "AcDbPolyline");
        self.out.int(90, pts.len() as i64);
        // PLINEGEN (128): the pattern runs on round the corners, as KentOS draws it (docs/adr/0313 §5).
        self.out.int(70, i64::from(closed) | 128);
        let edges = if closed {
            pts.len()
        } else {
            pts.len().saturating_sub(1)
        };
        let constant = widths.and_then(|w| {
            let first = w.first()?[0];
            w.get(..edges)?
                .iter()
                .all(|[a, b]| *a == first && *b == first)
                .then_some(first)
        });
        if let Some(c) = constant {
            self.out.real(43, c);
        }
        if let Some(z) = elevation {
            self.out.real(38, z);
        }
        for (i, p) in pts.iter().enumerate() {
            self.out.xy(10, *p);
            if constant.is_none()
                && let Some([start, end]) = widths.and_then(|w| w.get(i)).copied()
            {
                if start != 0.0 {
                    self.out.real(40, start);
                }
                if end != 0.0 {
                    self.out.real(41, end);
                }
            }
            let b = bulges.and_then(|b| b.get(i)).copied().unwrap_or(0.0);
            // An open path has no segment after its last vertex.
            if b != 0.0 && (closed || i + 1 < pts.len()) {
                self.out.real(42, b);
            }
            self.grow(*p);
        }
        self.end(meta);
        h
    }

    /// Says when vertices without an elevation were written as 0 (`elevation_meta`).
    pub(super) fn without_elevation(&mut self, m: &Meta) {
        if !m.no_z.is_empty() {
            self.report.note(
                "Kotsuz köşe",
                "kotu olmayan köşeler 0 yazıldı (başka programlar onları 0 kotlu görür); KentOS geri okurken kotsuz sayar",
                0,
            );
        }
    }

    /// A 3D POLYLINE: one Z at each vertex (0 where a vertex has none), the
    /// KentOS data of the object between its header and its vertices.
    pub(super) fn polyline3d(
        &mut self,
        base: &EntityBase,
        pts: &[Vec2],
        zs: &[Option<f64>],
        closed: bool,
        meta: Meta,
    ) -> u64 {
        let h = self.begin("POLYLINE", base);
        self.out.str(100, "AcDb3dPolyline");
        // Vertices follow; the header's point is the origin.
        self.out.int(66, 1);
        self.out.xyz(10, v(0.0, 0.0));
        self.out.int(70, 8 | i64::from(closed));
        self.end(meta);
        let layers = self.layers;
        let layer = layers.name_of(&base.layer_id).unwrap_or("0");
        for (i, p) in pts.iter().enumerate() {
            self.sub_entity("VERTEX", layer);
            self.out.str(100, "AcDbVertex");
            self.out.str(100, "AcDb3dPolylineVertex");
            self.out.xy(10, *p);
            self.out
                .real(30, zs.get(i).copied().flatten().unwrap_or(0.0));
            self.out.int(70, 32);
            self.grow(*p);
        }
        self.sub_entity("SEQEND", layer);
        h
    }

    /// The head of an entity that belongs to another (a VERTEX, a SEQEND): type, handle, owner and layer.
    pub(super) fn sub_entity(&mut self, kind: &str, layer: &str) {
        let h = self.handles.take();
        self.out.str(0, kind);
        self.out.handle(5, h);
        self.out.handle(330, self.owner);
        self.out.str(100, "AcDbEntity");
        self.out.str(8, layer);
    }

    pub(super) fn path_source(&self, base: &EntityBase) -> String {
        if let Some(paper) = self.paper {
            return format!("paper:{paper}/object:{}", base.id);
        }
        if self.defining {
            return format!("block-record:{:X}/object:{}", self.owner, base.id);
        }
        self.uids
            .get(&base.id)
            .map(|id| id.to_text())
            .unwrap_or_else(|| format!("object:{}", base.id))
    }

    /// A polyline or polygon (or a hole of one, `outline` false) with elevations. DXF holds
    /// them at the vertex only in a 3D POLYLINE, which has no arcs: a path with arcs keeps its
    /// arcs and holds one elevation for all its vertices (a LWPOLYLINE's 38) when they share
    /// it, else it is written without (both said).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn elevated(
        &mut self,
        (base, pts, bulges): (&EntityBase, &[Vec2], Option<&[f64]>),
        zs: &[Option<f64>],
        closed: bool,
        outline: bool,
        widths: Option<&[[f64; 2]]>,
        mut meta: Meta,
    ) -> u64 {
        // Planar paths with widths use LWPOLYLINE even without arcs: a 3D
        // POLYLINE cannot carry their widths. The single elevation is standard DXF.
        let level = zs
            .first()
            .copied()
            .flatten()
            .filter(|z| zs.iter().all(|w| *w == Some(*z)));
        if let Some(z) = level.filter(|_| widths.is_some()) {
            meta.z = z == 0.0;
            return self.lwpolyline(base, pts, bulges, closed, Some(z), widths, meta);
        }
        if !bulges.is_some_and(has_arcs) {
            elevation_meta(&mut meta, zs);
            if outline {
                self.report.note(
                    "Kot (Z)",
                    "kotlu çoklu çizgi ve alanlar 3B çoklu çizgi (POLYLINE) olarak yazıldı",
                    0,
                );
            }
            // A 3D polyline has no widths (docs/adr/0258 §2).
            if widths.is_some() {
                self.report.polyline_loss_from(
                    "nonplanar_width", "Genişlikli çoklu çizgi",
                    "köşe kotları için 3B çoklu çizgi olarak yazıldı; DXF'in 3B çoklu çizgisi genişlik taşımadığı için genişliği yazılmadı",
                    0, "POLYLINE", Some(self.path_source(base)),
                );
            }
            self.without_elevation(&meta);
            return self.polyline3d(base, pts, zs, closed, meta);
        }
        let level = zs
            .first()
            .copied()
            .flatten()
            .filter(|z| zs.iter().all(|w| *w == Some(*z)));
        match level {
            Some(z) => {
                if outline {
                    self.report.note(
                        "Kot (Z)",
                        "yaylı çoklu çizginin köşe kotları aynı; DXF'in 3B çoklu çizgisi yay taşımadığı için çoklu çizginin yüksekliği (38) olarak yazıldı",
                        0,
                    );
                }
                meta.z = z == 0.0;
                self.lwpolyline(base, pts, bulges, closed, Some(z), widths, meta)
            }
            None => {
                {
                    self.report.polyline_loss_from(
                        "nonplanar_bulge", "Kot (Z)",
                        "yaylı çoklu çizginin köşe kotları farklı; DXF'in 3B çoklu çizgisi yay taşımadığı için kotlar yazılmadı, yaylar korundu",
                        0, "LWPOLYLINE", Some(self.path_source(base)),
                    );
                }
                self.lwpolyline(base, pts, bulges, closed, None, widths, meta)
            }
        }
    }

    /// A polyline or polygon (`area`); a polygon's holes follow as closed polylines naming
    /// it. A closed polyline is a closed LWPOLYLINE that KentOS marks a line (docs/adr/0258 §1),
    /// its widths 43 or 40 and 41.
    pub(super) fn path(&mut self, p: &PathEntity, area: bool) -> bool {
        let what = if area {
            "Kapalı alan"
        } else {
            "Çoklu çizgi"
        };
        if p.pts.len() < 2 {
            self.report.skip(what, "iki köşesi yok; yazılmadı", 0);
            return false;
        }
        let closed = area || p.closed;
        let widths = if area { None } else { p.widths.as_deref() };
        let mut meta = Self::base_meta(&p.base);
        meta.line = !area && p.closed;
        let owner = match elevations(&p.zs, p.pts.len()) {
            Some(zs) => self.elevated(
                (&p.base, &p.pts, p.bulges.as_deref()),
                zs,
                closed,
                true,
                widths,
                meta,
            ),
            None => self.lwpolyline(
                &p.base,
                &p.pts,
                p.bulges.as_deref(),
                closed,
                None,
                widths,
                meta,
            ),
        };
        let holes = if area {
            p.holes.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        for hole in holes {
            if hole.pts.len() < 2 {
                self.report.skip("Ada", "iki köşesi yok; yazılmadı", 0);
                continue;
            }
            let meta = Meta {
                hole_of: Some(owner),
                ..Meta::default()
            };
            let ring = (&p.base, hole.pts.as_slice(), hole.bulges.as_deref());
            match elevations(&hole.zs, hole.pts.len()) {
                Some(zs) => self.elevated(ring, zs, true, false, None, meta),
                None => self.lwpolyline(ring.0, ring.1, ring.2, true, None, None, meta),
            };
        }
        if !holes.is_empty() {
            self.report.note(
                "Adalı alan",
                "adaları ayrı kapalı çoklu çizgiler olarak yazıldı (KentOS'a geri okununca yine adalı alan olur)",
                0,
            );
        }
        // A multi-part area's or polyline's other parts: each a polyline with the
        // object's data, closed for an area (docs/adr/0143, 0174).
        let parts = p.parts.as_deref().unwrap_or(&[]);
        for part in parts {
            let part = PathEntity {
                space_separator: None,
                ms: None,
                base: p.base.clone(),
                pts: part.pts.clone(),
                bulges: part.bulges.clone(),
                holes: part.holes.clone(),
                zs: part.zs.clone(),
                parts: None,
                closed: false,
                widths: None,
            };
            self.path(&part, area);
        }
        if !parts.is_empty() && area {
            self.report.note(
                "Çok parçalı alan",
                "DXF'te çok parçalı alan yok: her parça nesnenin verisini taşıyan ayrı kapalı çoklu çizgi olarak yazıldı (KentOS'a geri okununca ayrı alanlar olur)",
                0,
            );
        } else if !parts.is_empty() {
            self.report.note(
                "Çok parçalı çoklu çizgi",
                "DXF'te çok parçalı çizgi yok: her parça nesnenin verisini taşıyan ayrı çoklu çizgi olarak yazıldı (KentOS'a geri okununca ayrı çoklu çizgiler olur)",
                0,
            );
        }
        true
    }

    pub(super) fn ellipse(&mut self, e: &Entity, el: &kentos_contracts::EllipseEntity) -> bool {
        let long = el.major.x != 0.0 || el.major.y != 0.0;
        if !(el.ratio > 0.0) || !long {
            self.report.skip(
                kind_label(e),
                "ekseni ya da eksen oranı geçersiz; yazılmadı",
                0,
            );
            return false;
        }
        let full = el.t0 == el.t1;
        // DXF wants the minor/major ratio at most 1: the other axis becomes the major one.
        let (major, ratio, t0, t1) = if el.ratio > 1.0 {
            self.report.note(
                "Elips",
                "küçük/büyük eksen oranı 1'den büyüktü; eksenler yer değiştirilerek yazıldı",
                0,
            );
            let minor = v(-el.major.y * el.ratio, el.major.x * el.ratio);
            (
                minor,
                1.0 / el.ratio,
                norm_angle(el.t0 - PI / 2.0),
                norm_angle(el.t1 - PI / 2.0),
            )
        } else {
            (el.major, el.ratio, el.t0, el.t1)
        };
        self.begin("ELLIPSE", &el.base);
        self.out.str(100, "AcDbEllipse");
        // Its plane's Z is its centre's; the axis lies in the plane (docs/adr/9407 decision 27).
        self.out.xyz_at(10, el.c, el.z);
        self.out.xyz(11, major);
        self.out.real(40, ratio);
        self.out.real(41, if full { 0.0 } else { t0 });
        self.out.real(42, if full { TAU } else { t1 });
        let r = crate::math::hypot(major.x, major.y);
        self.grow_round(el.c, r);
        let mut m = Self::base_meta(&el.base);
        m.z = el.z == Some(0.0);
        self.end(m);
        true
    }

    /// A SPLINE: the app's curve as a clamped cubic B-spline of Bézier spans
    /// (every span end is one of the app's points, bit for bit), the points
    /// as fit points, and the extended data saying it is KentOS's curve.
    /// A NURBS curve as it is (docs/adr/0259 §4): its degree, knots, control points and weights, with
    /// its fit points, end tangents and fit tolerance when it has them.
    pub(super) fn nurbs(&mut self, n: &NurbsEntity) -> bool {
        if let Some(why) = n.problem() {
            self.report.skip("NURBS eğrisi", &why, 0);
            return false;
        }
        let fit = n.fit.as_deref().unwrap_or(&[]);
        self.begin("SPLINE", &n.base);
        self.out.str(100, "AcDbSpline");
        self.out.real(210, 0.0);
        self.out.real(220, 0.0);
        self.out.real(230, 1.0);
        let flags = 8
            | i64::from(n.closed)
            | (i64::from(n.periodic) << 1)
            | (i64::from(n.weights.is_some()) << 2);
        self.out.int(70, flags);
        self.out.int(71, i64::from(n.degree));
        self.out.int(72, n.knots.len() as i64);
        self.out.int(73, n.ctrl.len() as i64);
        self.out.int(74, fit.len() as i64);
        if let Some(t) = n.fit_tolerance {
            self.out.real(44, t);
        }
        if let Some([a, b]) = n.tangents {
            if let Some(a) = a {
                self.out.xyz(12, a);
            }
            if let Some(b) = b {
                self.out.xyz(13, b);
            }
        }
        for k in &n.knots {
            self.out.real(40, *k);
        }
        // Its points' Zs (docs/adr/9407 decision 27): each control point's 30 and fit point's 31, 0 where one has none.
        let ctrl_zs = curve_zs(n.zs.as_deref(), n.ctrl.len());
        let fit_zs = curve_zs(n.fit_zs.as_deref(), fit.len());
        for (i, p) in n.ctrl.iter().enumerate() {
            self.out.xyz_at(10, *p, ctrl_zs.and_then(|z| z[i]));
            self.grow(*p);
            if let Some(w) = &n.weights {
                self.out.real(41, w[i]);
            }
        }
        for (i, p) in fit.iter().enumerate() {
            self.out.xyz_at(11, *p, fit_zs.and_then(|z| z[i]));
        }
        let mut m = Self::base_meta(&n.base);
        self.curve_elevations(&mut m, ctrl_zs, n.ctrl.len(), fit_zs, fit.len());
        self.end(m);
        true
    }

    /// What a curve's Zs need of KentOS's data (`elevation_meta`, docs/adr/9407 decision 27): its points in the order
    /// written, the control points and then the fit points (KentOS's own curve: its fit points alone); a list of none
    /// is none for each point. Said as a path's are.
    fn curve_elevations(
        &mut self,
        m: &mut Meta,
        ctrl: Option<&[Option<f64>]>,
        ctrl_len: usize,
        fit: Option<&[Option<f64>]>,
        fit_len: usize,
    ) {
        if ctrl.is_none() && fit.is_none() {
            return;
        }
        let all: Vec<Option<f64>> = ctrl
            .map_or_else(|| vec![None; ctrl_len], <[_]>::to_vec)
            .into_iter()
            .chain(fit.map_or_else(|| vec![None; fit_len], <[_]>::to_vec))
            .collect();
        elevation_meta(m, &all);
        self.without_elevation(m);
    }

    pub(super) fn spline(&mut self, s: &SplineEntity) -> bool {
        let pts: Vec<CoreVec2> = s.pts.iter().map(|p| core(*p)).collect();
        let spans = catmull_rom_beziers(&pts, s.closed);
        let Some(first) = spans.first() else {
            self.report.skip("Eğri", "iki noktası yok; yazılmadı", 0);
            return false;
        };
        let mut ctrl: Vec<Vec2> = vec![app(first.ctrl[0])];
        let mut knots: Vec<f64> = vec![0.0; 4];
        let mut t = 0.0;
        for (i, span) in spans.iter().enumerate() {
            ctrl.extend([app(span.ctrl[1]), app(span.ctrl[2]), app(span.ctrl[3])]);
            t += span.dt;
            let times = if i + 1 == spans.len() { 4 } else { 3 };
            knots.extend(std::iter::repeat_n(t, times));
        }
        // A closed curve ends where it started; its fit points say so too.
        let mut fit = s.pts.clone();
        if s.closed && s.pts.len() >= 3 {
            fit.push(s.pts[0]);
        }
        // Its Zs (docs/adr/9407 decision 27): the fit points' its points', the control points' each span's Z as the
        // same curve in space has it (decision 21), none where a Z it is built from is missing.
        let zs = curve_zs(s.zs.as_deref(), s.pts.len());
        let (ctrl_zs, fit_zs) = match zs {
            Some(zs) => {
                let spans_z = catmull_rom_z(&pts, zs, s.closed);
                let mut c: Vec<Option<f64>> = vec![spans_z.first().and_then(|z| z[0])];
                for z in &spans_z {
                    c.extend([z[1], z[2], z[3]]);
                }
                let mut f = zs.to_vec();
                if fit.len() > zs.len() {
                    f.push(zs[0]);
                }
                (Some(c), Some(f))
            }
            None => (None, None),
        };
        self.begin("SPLINE", &s.base);
        self.out.str(100, "AcDbSpline");
        self.out.real(210, 0.0);
        self.out.real(220, 0.0);
        self.out.real(230, 1.0);
        // Planar; not DXF's "closed", which some readers take as periodic (wrapping the control points).
        self.out.int(70, 8);
        self.out.int(71, 3);
        self.out.int(72, knots.len() as i64);
        self.out.int(73, ctrl.len() as i64);
        self.out.int(74, fit.len() as i64);
        for k in &knots {
            self.out.real(40, *k);
        }
        for (i, p) in ctrl.iter().enumerate() {
            self.out.xyz_at(
                10,
                *p,
                ctrl_zs.as_ref().and_then(|z| z.get(i).copied().flatten()),
            );
            self.grow(*p);
        }
        for (i, p) in fit.iter().enumerate() {
            self.out.xyz_at(
                11,
                *p,
                fit_zs.as_ref().and_then(|z| z.get(i).copied().flatten()),
            );
        }
        let mut m = Self::base_meta(&s.base);
        m.curve = Some(s.closed);
        // KentOS reads its curve back from the fit points: theirs are the Zs its data names.
        self.curve_elevations(&mut m, None, 0, fit_zs.as_deref(), fit.len());
        self.end(m);
        true
    }
}

/// A curve's list of Zs when it has as many as points and some Z: else none, the curve is flat.
fn curve_zs(zs: Option<&[Option<f64>]>, points: usize) -> Option<&[Option<f64>]> {
    zs.filter(|z| z.len() == points && z.iter().any(Option::is_some))
}
