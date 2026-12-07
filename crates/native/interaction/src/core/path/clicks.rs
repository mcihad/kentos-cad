//! The path tool's clicks: points, closing, rays, picks and switching (path.rs's Path).

use super::*;
use kentos_geometry_core::coords::Coords;

impl Path {
    pub(super) fn on_point(&mut self, p: Vec2, cx: &mut Context<'_>) {
        if self.inside_mode() {
            return self.click_inside(p, cx);
        }
        // Biçim değiştir: the first point picks the object while there is none.
        if self.shape == Shape::Reshape && self.reshape_target.is_none() {
            return self.pick_reshaped(p, cx);
        }
        // Sürdür: the first point picks the object (its end nearer the point
        // starts the path); a selected one's end is fixed by the first new point.
        if self.shape == Shape::Continue {
            match &mut self.cont {
                None => return self.pick_continued(p, cx),
                Some(t) => t.open = false,
            }
        }
        if self.fixed() {
            return self.on_ray(p, cx);
        }
        let Some(last) = self.last() else {
            // Delik ekle: the ring starts in the area it goes into.
            if self.shape == Shape::Hole {
                self.target = holes::target(p, cx);
                if self.target.is_none() {
                    cx.say(Level::Warn, holes::NO_TARGET);
                    return;
                }
            }
            self.pts.push(p);
            // A new measurement starts: what was measured before is no more Alan olarak çiz's.
            self.measured = None;
            return;
        };
        // A value is typed, not clicked (docs/adr/0288).
        if self.arc_mode
            && matches!(
                self.spec,
                Spec::CentreAngle { .. }
                    | Spec::CentreChord { .. }
                    | Spec::ChordBy { sweep: None, .. }
                    | Spec::ChordBy { r: None, .. }
            )
        {
            cx.say(
                Level::Warn,
                "Yayın değerini yazın: açı, kiriş ya da yarıçap.",
            );
            return;
        }
        // Options that take a point before the end point.
        if self.arc_mode {
            let tangent = self.tangent();
            match &mut self.spec {
                Spec::Centre { c: c @ None } => {
                    *c = Some(p);
                    return;
                }
                Spec::Second { via: via @ None } => {
                    *via = Some(p);
                    return;
                }
                Spec::Direction { dir: dir @ None } => {
                    if dist(last, p) > SAME {
                        *dir = unit_toward(last, p);
                    }
                    return;
                }
                Spec::Tangent if tangent.is_none() && self.arc_via.is_none() => {
                    self.arc_via = Some(p);
                    return;
                }
                _ => {}
            }
        }
        let end = self.end_for(p);
        if dist(last, end) <= SAME {
            return;
        }
        if self.closes_at(end, cx) {
            return self.close_on_first(cx);
        }
        // İzle: along the line work, its corners and arcs as they are.
        if self.tracing()
            && let Some(way) = self.work.path(last, end, cx)
        {
            let corners = way.pts.get(1..).unwrap_or_default();
            self.note_traced(corners, cx);
            self.pts.extend_from_slice(corners);
            self.bulges.extend_from_slice(&way.bulges);
            return;
        }
        let Some(bulge) = self.next_bulge(end) else {
            let text = match self.spec {
                Spec::Radius { r: Some(r) } => format!(
                    "Kiriş yarıçapın iki katından ({}) uzun; daha yakın bir nokta seçin.",
                    cx.format().length(2.0 * r)
                ),
                _ => "Bu nokta yayın tam arkasında kalıyor; başka bir nokta seçin.".to_owned(),
            };
            cx.say(Level::Warn, text);
            return;
        };
        self.pts.push(end);
        self.bulges.push(bulge);
        self.arc_via = None;
        // Arc options shape one segment; the path then continues tangentially.
        self.spec = Spec::Tangent;
    }

    /// A closed shape ends when its first corner is given again (ADR 0018):
    /// typed exactly, or clicked within the snap aperture once there are
    /// three corners. The first corner is never written twice. An open
    /// polyline never closes this way.
    pub(super) fn closes_at(&self, end: Vec2, cx: &Context<'_>) -> bool {
        let Some(&first) = self.pts.first().filter(|_| self.closed()) else {
            return false;
        };
        if dist(first, end) <= SAME {
            return true;
        }
        let Some(pressed) = self.pressed_at else {
            return false;
        };
        if self.pts.len() < self.shape.min() {
            return false;
        }
        let s = cx.view.to_screen(first);
        hypot(s[0] - pressed[0], s[1] - pressed[1]) <= cx.draft.snap_aperture
    }

    pub(super) fn close_on_first(&mut self, cx: &mut Context<'_>) {
        if self.pts.len() < self.shape.min() {
            cx.say(
                Level::Warn,
                format!(
                    "{} için en az 3 köşe gerekir; ilk köşe ikinci kez eklenmedi.",
                    self.shape.label()
                ),
            );
            return;
        }
        // İzle: the way back to the first corner along the line work, its last edge the closing one.
        if self.tracing()
            && let (Some(&last), Some(&first)) = (self.pts.last(), self.pts.first())
            && let Some(way) = self.work.path(last, first, cx)
        {
            let n = way.pts.len();
            let corners = way.pts.get(1..n - 1).unwrap_or_default();
            self.note_traced(corners, cx);
            self.pts.extend_from_slice(corners);
            self.bulges
                .extend_from_slice(way.bulges.get(..n - 2).unwrap_or_default());
            self.closing = way.bulges.get(n - 2).copied().unwrap_or(0.0);
            return self.finish(cx);
        }
        // In arc mode the segment back to the first corner is the arc being drawn.
        let Some(bulge) = self.next_bulge(self.pts[0]) else {
            cx.say(
                Level::Warn,
                "İlk köşe yayın tam arkasında kalıyor; alanı Enter ile düz kenarla kapatın.",
            );
            return;
        };
        self.closing = bulge;
        self.finish(cx);
    }

    /// A ray of Sabit ilk nokta: measured from the first point, said in the log.
    pub(super) fn on_ray(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(first) = self.pts.first().copied() else {
            self.pts.push(p);
            return;
        };
        if dist(first, p) <= SAME {
            return;
        }
        self.pts.push(p);
        self.bulges.push(0.0);
        let f = cx.format();
        let ray = [Ring {
            pts: Coords::plane(vec![first, p]),
            bulges: None,
        }];
        let length =
            measured_on_ellipsoid(&ray, false, cx).unwrap_or_else(|| f.length(dist(first, p)));
        // The direction as the project's type reads it: a semt, or a CAD project's angle (docs/adr/0165 §4).
        let mut text = format!(
            "{}: {}, {} {}",
            self.pts.len() - 1,
            length,
            f.direction_name().to_lowercase(),
            f.direction(bearing_grad(first, p))
        );
        // The ray's length in the second system's plane too, when it has one (docs/adr/0167 §2).
        if let Some(second) = Second::of(cx.doc.settings()) {
            let ray = Ring {
                pts: Coords::plane(vec![first, p]),
                bulges: None,
            };
            if let Ok(m) = second.measure(&[ray], false) {
                text.push_str(&format!(
                    " ({} düzleminde {})",
                    second.short(),
                    f.length(m.length)
                ));
            }
        }
        cx.say(Level::Info, text);
        let rows: Vec<(String, String)> = self.pts[1..]
            .iter()
            .enumerate()
            .map(|(i, &q)| {
                let ray = [Ring {
                    pts: Coords::plane(vec![first, q]),
                    bulges: None,
                }];
                let length = measured_on_ellipsoid(&ray, false, cx)
                    .unwrap_or_else(|| f.length(dist(first, q)));
                let length = length
                    .trim_start_matches("Elipsoit üstünde: uzunluk ")
                    .to_owned();
                (
                    format!("{}. ışın", i + 1),
                    format!(
                        "{length}, {} {}",
                        f.direction_name().to_lowercase(),
                        f.direction(bearing_grad(first, q))
                    ),
                )
            })
            .collect();
        *cx.measured = Some(crate::measured::rays(cx.doc.settings(), &f, &rows));
    }

    /// İçine tıkla: the region around `p` is measured, as a ring drawn is.
    pub(super) fn click_inside(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(region) = self.face(p, cx) else {
            cx.say(Level::Warn, "Tıklanan noktayı çevreleyen kapalı bölge yok.");
            return;
        };
        let f = cx.format();
        let rings: Vec<Ring> = std::iter::once(&region.outer)
            .chain(&region.holes)
            .cloned()
            .collect();
        let text = measured_on_ellipsoid(&rings, true, cx).unwrap_or_else(|| {
            format!(
                "Alan {}   Çevre {}",
                f.area(net_area(&region)),
                f.length(perimeter(&region))
            )
        });
        cx.say(Level::Success, text);
        let (area, around) = area_and_perimeter(&rings, net_area(&region), perimeter(&region), cx);
        let mut m = crate::measured::area(cx.doc.settings(), &f, area, around);
        m.rows.extend(second_rows(&rings, true, cx));
        *cx.measured = Some(m);
        say_second(&rings, true, cx);
        self.measured = Some(region);
    }

    /// Biçim değiştir: the object at `p` (its edge, else the area around it).
    pub(super) fn pick_reshaped(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(slot) = reshape_by::pick_at(p, cx) else {
            cx.say(Level::Warn, reshape_by::NO_OBJECT);
            return;
        };
        match reshape_by::Target::of(slot, cx) {
            Ok(t) => {
                self.reshape_target = Some(t);
                self.z_mode = self.z_mode_now(cx);
                cx.selection.set_hover(Some(slot));
            }
            Err(why) => cx.say(Level::Warn, why.unwrap_or(reshape_by::NO_OBJECT)),
        }
    }

    /// Sürdür: the object whose edge is at `p`, going on from its end nearer `p`.
    pub(super) fn pick_continued(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(slot) = continuation::pick_at(p, cx) else {
            cx.say(Level::Warn, continuation::NO_OBJECT);
            return;
        };
        match continuation::Target::of(slot, cx) {
            Ok(mut t) => {
                t.nearer(p);
                self.pts.push(t.end());
                self.cont = Some(t);
                self.z_mode = self.z_mode_now(cx);
                cx.selection.set_hover(Some(slot));
            }
            Err(why) => cx.say(Level::Warn, why.unwrap_or(continuation::NO_OBJECT)),
        }
    }

    /// The face of the visible line work around `p`, closed groups inside it as holes.
    pub(super) fn face(&mut self, p: Vec2, cx: &Context<'_>) -> Option<Region> {
        faces::face_at(&mut self.faces.0, p, true, None, cx)
    }

    /// The three switches of docs/adr/0141: Sabit ilk nokta (S) before the
    /// first point or while it is on, İçine tıkla (I) likewise, Alan olarak çiz
    /// (A) after a measurement. False when the key is none of them now.
    pub(super) fn switch(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        match (self.shape, key) {
            (Shape::MeasureLength, "S") if self.pts.is_empty() || self.fixed() => {
                cx.memory.measure_fixed = !cx.memory.measure_fixed;
                // A run of one kind is not carried over into the other.
                self.reset();
            }
            (Shape::MeasureArea, "I" | "İ")
                if !self.arc_mode && (self.pts.is_empty() || self.inside_mode()) =>
            {
                cx.memory.area_inside = !cx.memory.area_inside;
                self.reset();
                self.inside = None;
            }
            (Shape::MeasureArea, "A") if self.pts.is_empty() && self.measured.is_some() => {
                self.draw_measured(cx);
            }
            // Maske's frame and Nesne (docs/adr/0310 §5); the frame at any point, Nesne before the first.
            (Shape::Wipeout, "Ç" | "C") => {
                cx.memory.wipeout_no_frame = !cx.memory.wipeout_no_frame;
                self.memory.wipeout_no_frame = cx.memory.wipeout_no_frame;
                return true;
            }
            (Shape::Wipeout, "N") if self.pts.is_empty() => {
                cx.memory.wipeout_object = !cx.memory.wipeout_object;
                self.memory.wipeout_object = cx.memory.wipeout_object;
                return true;
            }
            _ => return false,
        }
        self.see(cx);
        true
    }

    /// Alan olarak çiz: the area last measured, holes and all, written to the
    /// active layer through `cad.polygon.create` as one undo step named “Alan
    /// olarak çiz”. A refusal (a locked layer) is the command's own message,
    /// and nothing is written. With the overlap control on (docs/adr/0162 §2),
    /// what overlaps the neighbours is cut away first and the rest written
    /// through `cad.entities.create`; with Topoloji on, the area is joined
    /// with its neighbours corner by corner (§4); all in the same step.
    pub(super) fn draw_measured(&mut self, cx: &mut Context<'_>) {
        let Some(region) = self.measured.clone() else {
            return;
        };
        let layer = cx.doc.layers().active().to_owned();
        let ring = |r: &Ring| RingGeometry {
            pts: wire_all(&r.pts),
            bulges: r.bulges.clone(),
            zs: None,
        };
        let rules = points::area_rules(cx, &layer);
        let input = PolygonCreate {
            line_type: cx.draft.line_type,
            wipeout: None,
            layer_id: layer,
            pts: wire_all(&region.outer.pts)
                .into_iter()
                .map(Into::into)
                .collect(),
            bulges: region.outer.bulges.clone(),
            holes: (!region.holes.is_empty()).then(|| region.holes.iter().map(ring).collect()),
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            attrs: cx.template_attrs(None),
            expected_revision: None,
            label: cx.template_label(),
            symbol: cx.template_symbol(),
            rules,
        };
        let group = cx.doc.begin_group(DRAW_AREA_LABEL);
        let result = polygon::execute(
            &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
            input,
        );
        let Some(out) = points::written(result, cx) else {
            cx.doc.cancel_group(group);
            return;
        };
        cx.doc.end_group(group);
        let area = points::area_of_slot(cx, out.id);
        let text = format!("Alan olarak çizildi: {}.", cx.format().area(area));
        cx.say(Level::Success, text);
    }
}
