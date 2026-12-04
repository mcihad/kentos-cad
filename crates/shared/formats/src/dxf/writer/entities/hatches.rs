//! Hatches, gradients and their boundaries written (entities.rs's Writer).

use super::*;

impl Writer<'_> {
    /// A HATCH: the ring and its holes as polyline boundaries, solid or a
    /// user-defined pattern (one family of lines, two at right angles for a cross).
    pub(super) fn hatch(&mut self, h: &HatchEntity) -> bool {
        if h.ring.len() < 3 {
            self.report
                .skip("Tarama", "sınırının üç köşesi yok; yazılmadı", 0);
            return false;
        }
        let holes: Vec<&Vec<Vec2>> = h.holes.iter().flatten().filter(|r| r.len() >= 3).collect();
        if holes.len() < h.holes.as_ref().map_or(0, Vec::len) {
            self.report
                .skip("Tarama adası", "üç köşesi yok; yazılmadı", 0);
        }
        let p = &h.pattern;
        let kind = p.kind;
        let fill = matches!(kind, HatchPatternType::Solid | HatchPatternType::Gradient);
        self.begin("HATCH", &h.base);
        self.out.str(100, "AcDbHatch");
        // Its elevation point: its plane's Z (docs/adr/9407 decision 27).
        self.out.xyz_at(10, v(0.0, 0.0), h.z);
        self.out.real(210, 0.0);
        self.out.real(220, 0.0);
        self.out.real(230, 1.0);
        let name = match kind {
            HatchPatternType::Pattern => p.name.as_deref().unwrap_or("_USER"),
            HatchPatternType::Lines | HatchPatternType::Cross => "_USER",
            HatchPatternType::Solid | HatchPatternType::Gradient => "SOLID",
        };
        self.out.str(2, name);
        self.out.int(70, i64::from(fill));
        // Associative when its objects are written too (docs/adr/0333 §3): each path with its sources.
        let sources = if self.defining {
            None
        } else {
            self.ties.sources.get(&h.base.id).cloned()
        };
        // Only a tie the file cannot carry is said lost: its objects not written with it (left out of the
        // selection, on a layer not written), or the hatch inside a block. A hatch written with its objects keeps it.
        let partial = sources
            .as_ref()
            .is_some_and(|paths| paths.iter().any(Vec::is_empty));
        if h.assoc.is_some() && (sources.is_none() || partial) {
            self.report.note(
                "Tarama",
                "sınır nesneleri dosyaya yazılmadığından ilişkili tarama ilişkisiz yazıldı; DXF'te sınırını izlemez",
                0,
            );
        }
        self.out.int(71, i64::from(sources.is_some()));
        let of = |k: usize| {
            sources
                .as_ref()
                .and_then(|s| s.get(k))
                .cloned()
                .unwrap_or_default()
        };
        // The exact boundary when it has one (docs/adr/0328 §1): lines and arcs a polyline path with bulges, ellipses'
        // arcs and curves an edge path; else the drawn ring and holes.
        match h.boundary.as_deref().filter(|b| !b.is_empty()) {
            Some(loops) => {
                self.out.int(91, loops.len() as i64);
                for (k, l) in loops.iter().enumerate() {
                    self.exact_boundary(l, k == 0, &of(k));
                }
            }
            None => {
                self.out.int(91, 1 + holes.len() as i64);
                // Outer boundary (external polyline), then the islands (polylines).
                self.boundary(&h.ring, 3, &of(0));
                for (k, hole) in holes.iter().enumerate() {
                    self.boundary(hole, 2, &of(k + 1));
                }
            }
        }
        self.out.int(75, 0);
        // A pattern of the library is DXF's predefined one of that name; another is custom.
        self.out.int(
            76,
            match kind {
                HatchPatternType::Lines | HatchPatternType::Cross => 0,
                HatchPatternType::Pattern if library_pattern(name).is_none() => 2,
                _ => 1,
            },
        );
        let mut m = Self::base_meta(&h.base);
        m.z = h.z == Some(0.0);
        match kind {
            HatchPatternType::Lines | HatchPatternType::Cross => {
                let (angle, spacing) = (p.angle, p.spacing);
                let families: &[f64] = if kind == HatchPatternType::Cross {
                    &[0.0, 90.0]
                } else {
                    &[0.0]
                };
                self.out.real(52, angle);
                self.out.real(41, spacing);
                self.out.int(77, i64::from(families.len() == 2));
                self.out.int(78, families.len() as i64);
                // What the reader makes of it, to know whether the exact values must ride along.
                let mut read_back = (0.0, 1.0);
                for turn in families {
                    let a = angle + turn;
                    let (s, c) = sin_cos_deg(a);
                    let (ox, oy) = (-s * spacing, c * spacing);
                    self.out.real(53, a);
                    self.out.real(43, 0.0);
                    self.out.real(44, 0.0);
                    self.out.real(45, ox);
                    self.out.real(46, oy);
                    self.out.int(79, 0);
                    if *turn == 0.0 {
                        read_back = (a.rem_euclid(180.0), (ox * -s + oy * c).abs());
                    }
                }
                if read_back != (angle, spacing) {
                    m.pattern = Some((angle, spacing));
                }
            }
            HatchPatternType::Pattern => {
                // A tile pattern (docs/adr/9388) has no families DXF holds: the drawing's own tile hatches went as a
                // block's inserts before; one in a block is written empty, its pattern in KentOS's data below.
                if p.tile.is_some() {
                    self.report.note(
                        "Karolu tarama",
                        "DXF'in taraması karo taşımaz: blok içindeki karolu tarama çizgisiz yazıldı; KentOS onu kendi verisinden geri okur",
                        0,
                    );
                }
                // DXF holds the families turned with the pattern and scaled (docs/adr/0186 §9).
                let (alpha, scale) = (p.angle, p.scale.unwrap_or(1.0));
                let lines = p.lines.as_deref().unwrap_or_default();
                self.out.real(52, alpha);
                self.out.real(41, scale);
                self.out.int(77, 0);
                self.out.int(78, lines.len() as i64);
                let (sa, ca) = sin_cos_deg(alpha);
                for l in lines {
                    let a = alpha + l.angle;
                    let (sl, cl) = sin_cos_deg(a);
                    let [ox, oy] = l.origin;
                    let [dx, dy] = l.offset;
                    self.out.real(53, a);
                    self.out.real(43, (ca * ox - sa * oy) * scale);
                    self.out.real(44, (sa * ox + ca * oy) * scale);
                    self.out.real(45, (cl * dx - sl * dy) * scale);
                    self.out.real(46, (sl * dx + cl * dy) * scale);
                    self.out.int(79, l.dashes.len() as i64);
                    for d in &l.dashes {
                        self.out.real(49, d * scale);
                    }
                }
                m.hatch = serde_json::to_string(p).ok();
            }
            // A solid fill has no lines; its angle and spacing ride along when they are not the reader's own.
            HatchPatternType::Solid => {
                if (p.angle, p.spacing) != (0.0, 1.0) {
                    m.pattern = Some((p.angle, p.spacing));
                }
            }
            HatchPatternType::Gradient => {}
        }
        // The seed point of an associative hatch (docs/adr/0333 §3): where its region is picked again.
        match (&sources, &h.assoc) {
            (Some(_), Some(a)) => {
                self.out.int(98, 1);
                self.out.xy(10, hatched_seed(h, a.seed));
            }
            _ => self.out.int(98, 0),
        }
        if let (HatchPatternType::Gradient, Some(g)) = (kind, &p.gradient) {
            self.gradient(&h.base, p.angle, g);
            m.hatch = serde_json::to_string(p).ok();
        }
        for p in &h.ring {
            self.grow(*p);
        }
        // Its background (docs/adr/9382) as DXF files keep it: its application's 1071, the colour's method (0xC2: a
        // colour of its own) over its red, green and blue, a signed 32-bit number.
        if let Some(value) = h
            .base
            .look
            .background
            .as_deref()
            .and_then(xdata::hatch_background_value)
        {
            self.out.xdata(&[
                (1001, xdata::HATCH_BACKGROUND_APP.to_owned()),
                (1071, value.to_string()),
            ]);
        }
        // The exact pattern goes first when KentOS's data would not fit.
        if m.hatch.is_some() && xdata::size(&xdata::groups(&m)) > xdata::MAX_BYTES {
            self.report.note(
                "Tarama",
                "bir desenin tam değerleri KentOS verisine sığmadı; KentOS'a DXF'teki değerleriyle geri okunur",
                0,
            );
            m.hatch = None;
        }
        self.end(m);
        true
    }

    /// A gradient's groups (docs/adr/0186 §9): its name (no inverted linear
    /// one: the linear turned half round), angle in radians, two colours,
    /// the first the hatch's own (its layer's when it has none).
    pub(super) fn gradient(&mut self, base: &EntityBase, angle: f64, g: &HatchGradient) {
        let (name, angle) = match (g.shape, g.inverted) {
            (GradientShape::Linear, false) => ("LINEAR", angle),
            (GradientShape::Linear, true) => ("LINEAR", angle + 180.0),
            (GradientShape::Cylinder, false) => ("CYLINDER", angle),
            (GradientShape::Cylinder, true) => ("INVCYLINDER", angle),
            (GradientShape::Spherical, false) => ("SPHERICAL", angle),
            (GradientShape::Spherical, true) => ("INVSPHERICAL", angle),
        };
        let first = match &base.color {
            Some(c) => aci::from_app(c).0,
            None => self
                .layers
                .colour_of(&base.layer_id)
                .unwrap_or(aci::DxfColor { aci: 7, rgb: None }),
        };
        let second = aci::from_app(&g.color2).0;
        self.out.int(450, 1);
        self.out.int(451, 0);
        self.out.real(460, rad(angle.rem_euclid(360.0)));
        self.out.real(461, 0.0);
        self.out.int(452, 0);
        self.out.real(462, 1.0);
        self.out.int(453, 2);
        for (k, c) in [first, second].into_iter().enumerate() {
            let [r, gr, b] = aci::rgb(c.aci);
            let own = (i64::from(r) << 16) | (i64::from(gr) << 8) | i64::from(b);
            self.out.real(463, k as f64);
            self.out.int(63, i64::from(c.aci));
            self.out.int(421, c.rgb.unwrap_or(own));
        }
        self.out.str(470, name);
    }

    /// One loop of a hatch's exact boundary: a polyline path (72 bulges) of lines and arcs, else an edge path whose
    /// edges are lines (1), circular arcs (2: a clockwise one's angles negated, 73 = 0), ellipses' arcs (3: angles of
    /// the parameters, negated when clockwise) and splines (4, AC1021: no fit data).
    pub(super) fn exact_boundary(
        &mut self,
        l: &kentos_contracts::HatchLoop,
        outer: bool,
        sources: &[u64],
    ) {
        let n = l.pts.len();
        let bulge = |i: usize| l.bulges.as_ref().map_or(0.0, |b| b[i]);
        if !l.has_curves() {
            self.out.int(92, if outer { 3 } else { 2 });
            let arcs = (0..n).any(|i| bulge(i) != 0.0);
            self.out.int(72, i64::from(arcs));
            self.out.int(73, 1);
            self.out.int(93, n as i64);
            for (i, p) in l.pts.iter().enumerate() {
                self.out.xy(10, *p);
                if arcs {
                    self.out.real(42, bulge(i));
                }
            }
            self.sources(sources);
            return;
        }
        self.out.int(92, i64::from(outer));
        self.out.int(93, n as i64);
        let curve = |i: usize| l.curves.as_ref().and_then(|c| c[i].as_ref());
        for i in 0..n {
            let (a, b) = (l.pts[i], l.pts[(i + 1) % n]);
            match curve(i) {
                Some(kentos_contracts::HatchCurve::Ellipse {
                    c,
                    major,
                    ratio,
                    t0,
                    t1,
                }) => {
                    let ccw = t1 > t0;
                    let angle = |t: f64| {
                        let d = deg(atan2(ratio * sin(t), cos(t)));
                        if ccw { d } else { -d }
                    };
                    self.out.int(72, 3);
                    self.out.xy(10, *c);
                    self.out.xy(11, *major);
                    self.out.real(40, *ratio);
                    self.out.real(50, angle(*t0));
                    self.out.real(51, angle(*t1));
                    self.out.int(73, i64::from(ccw));
                }
                Some(kentos_contracts::HatchCurve::Nurbs {
                    degree,
                    ctrl,
                    knots,
                    weights,
                }) => {
                    self.out.int(72, 4);
                    self.out.int(94, i64::from(*degree));
                    self.out.int(73, i64::from(weights.is_some()));
                    self.out.int(74, 0);
                    self.out.int(95, knots.len() as i64);
                    self.out.int(96, ctrl.len() as i64);
                    for k in knots {
                        self.out.real(40, *k);
                    }
                    for (j, p) in ctrl.iter().enumerate() {
                        self.out.xy(10, *p);
                        if let Some(w) = weights {
                            self.out.real(42, w[j]);
                        }
                    }
                }
                None => {
                    let bl = bulge(i);
                    let (dx, dy) = (b.x - a.x, b.y - a.y);
                    let chord = hypot(dx, dy);
                    if bl == 0.0 || chord == 0.0 {
                        self.out.int(72, 1);
                        self.out.xy(10, a);
                        self.out.xy(11, b);
                        continue;
                    }
                    // The bulge's circle (geometry core's bulge_arc).
                    let k = (1.0 - bl * bl) / (4.0 * bl);
                    let c = Vec2 {
                        x: (a.x + b.x) / 2.0 - dy * k,
                        y: (a.y + b.y) / 2.0 + dx * k,
                    };
                    let r = chord * (1.0 + bl * bl) / (4.0 * bl.abs());
                    let start = deg(atan2(a.y - c.y, a.x - c.x));
                    let sweep = deg(4.0 * atan(bl));
                    let ccw = sweep > 0.0;
                    let sign = if ccw { 1.0 } else { -1.0 };
                    self.out.int(72, 2);
                    self.out.xy(10, c);
                    self.out.real(40, r);
                    self.out.real(50, sign * start);
                    self.out.real(51, sign * (start + sweep));
                    self.out.int(73, i64::from(ccw));
                }
            }
        }
        self.sources(sources);
    }

    pub(super) fn boundary(&mut self, ring: &[Vec2], flags: i64, sources: &[u64]) {
        self.out.int(92, flags);
        self.out.int(72, 0);
        self.out.int(73, 1);
        self.out.int(93, ring.len() as i64);
        for p in ring {
            self.out.xy(10, *p);
        }
        self.sources(sources);
    }

    /// A path's source objects (97 and a 330 each; docs/adr/0333 §3).
    pub(super) fn sources(&mut self, sources: &[u64]) {
        self.out.int(97, sources.len() as i64);
        for h in sources {
            self.out.handle(330, *h);
        }
    }
}
