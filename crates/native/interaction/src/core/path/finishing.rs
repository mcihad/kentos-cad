//! The path tool finished: wipeouts, polygons, polylines, parcels and arcs (path.rs's Path).

use super::*;
use kentos_geometry_core::coords::Coords;

impl Path {
    /// Commits the shape when it has enough points, then starts over.
    pub(super) fn finish(&mut self, cx: &mut Context<'_>) {
        // Biçim değiştir: the object stays for the next line; a refused line
        // stays to be put right.
        if self.shape == Shape::Reshape && self.pts.len() >= 2 {
            if let Some(t) = self.reshape_target
                && reshape_by::write(
                    &t,
                    &draw_z::coords(&self.pts, self.z_mode, &self.snapped, cx),
                    cx,
                )
            {
                self.reset();
            }
            return;
        }
        // Sürdür: the end alone draws nothing; the object is picked again.
        if self.shape == Shape::Continue && self.pts.len() < 2 {
            cx.say(Level::Warn, continuation::NOTHING_DRAWN);
            cx.selection.set_hover(None);
            self.reset();
            return;
        }
        let min = self.shape.min();
        if self.pts.len() < min {
            if self.separator_level.is_some() {
                cx.say(Level::Warn, "Mahal ayırıcının bitiş noktasını girin.");
                return;
            }
            cx.say(
                Level::Warn,
                format!("{} için en az {min} nokta gerekir.", self.shape.label()),
            );
            self.reset();
            return;
        }
        // Bitişik alan: the region the path closes, with the neighbours the
        // preview had; with none (or a refusal), the path stays.
        if self.shape == Shape::Adjoin {
            if adjoin::write(&self.pts, &self.bulges, cx) {
                self.reset();
            }
            return;
        }
        let pts = self.pts.clone();
        let bulges = self.full_bulges();
        match self.shape {
            // Rays have no total: what each said is all there is.
            Shape::MeasureLength if self.fixed() => {}
            Shape::MeasureLength => {
                let path = Ring {
                    pts: Coords::plane(pts.clone()),
                    bulges: bulges.clone(),
                };
                let text = match measured_on_ellipsoid(std::slice::from_ref(&path), false, cx) {
                    Some(said) => format!("{said} ({} kenar)", pts.len() - 1),
                    None => format!(
                        "Toplam uzunluk {} ({} kenar)",
                        cx.format()
                            .length(bulge_path_length(&pts, bulges.as_deref(), false)),
                        pts.len() - 1
                    ),
                };
                cx.say(Level::Success, text);
                let mut m =
                    crate::measured::path(cx.doc.settings(), &cx.format(), &pts, bulges.as_deref());
                m.rows
                    .extend(second_rows(std::slice::from_ref(&path), false, cx));
                *cx.measured = Some(m);
                say_second(&[path], false, cx);
            }
            Shape::MeasureArea => {
                let ring = Ring {
                    pts: Coords::plane(pts.clone()),
                    bulges: bulges.clone(),
                };
                let text = measured_on_ellipsoid(std::slice::from_ref(&ring), true, cx)
                    .unwrap_or_else(|| {
                        let area = bulge_ring_area(&pts, bulges.as_deref()).abs();
                        let perimeter = bulge_path_length(&pts, bulges.as_deref(), true);
                        let f = cx.format();
                        format!("Alan {}   Çevre {}", f.area(area), f.length(perimeter))
                    });
                cx.say(Level::Success, text);
                let (area, perimeter) = area_and_perimeter(
                    std::slice::from_ref(&ring),
                    bulge_ring_area(&pts, bulges.as_deref()).abs(),
                    bulge_path_length(&pts, bulges.as_deref(), true),
                    cx,
                );
                let mut m = crate::measured::area(cx.doc.settings(), &cx.format(), area, perimeter);
                m.rows
                    .extend(second_rows(std::slice::from_ref(&ring), true, cx));
                *cx.measured = Some(m);
                say_second(&[ring], true, cx);
                self.measured = Some(Region {
                    outer: Ring {
                        pts: Coords::plane(pts),
                        bulges,
                    },
                    holes: Vec::new(),
                });
            }
            Shape::Parcel => self.create_parcel(&pts, bulges, cx),
            Shape::Wipeout => self.create_wipeout(&pts, bulges, cx),
            Shape::Closed => {
                let crossings = kentos_geometry_core::geom::intersect::ring_self_crossings(
                    &pts,
                    bulges.as_deref(),
                );
                if let Some(area) = self.create_polygon(&pts, bulges, cx) {
                    match crossings.first() {
                        // Its edges cross: drawn as asked, but its area is no area; said, where, and what to do.
                        Some(at) => {
                            let f = cx.format();
                            cx.say(
                                Level::Warn,
                                format!(
                                    "Kapalı alan eklendi, ama kenarları kendini {} yerde kesiyor (ilki Y {}, X {}): alanı ({}) hesaplanamaz. Geri alıp kenarları kesişmeyen bir sınır çizin.",
                                    crossings.len(),
                                    f.length_bare(at.x),
                                    f.length_bare(at.y),
                                    f.area(area)
                                ),
                            );
                        }
                        None => {
                            self.last_area = Some(cx.format().area(area));
                            let text = format!("Kapalı alan eklendi: {}", cx.format().area(area));
                            cx.say(Level::Success, text);
                        }
                    }
                }
            }
            Shape::Open => {
                let length = bulge_path_length(&pts, bulges.as_deref(), false);
                if self.create_polyline(&pts, false, cx) {
                    let text = format!("{} eklendi: {}", self.label(), cx.format().length(length));
                    cx.say(Level::Success, text);
                } else if self.separator_level.is_some() {
                    return;
                }
            }
            Shape::Wall => {
                let length = bulge_path_length(&pts, bulges.as_deref(), false);
                if wall::write(&pts, &self.bulges, false, self.curtain, cx) {
                    let text = format!("Duvar eklendi: {}", cx.format().length(length));
                    cx.say(Level::Success, text);
                }
            }
            Shape::Hole => {
                if let Some(slot) = self.target {
                    holes::add(
                        slot,
                        Ring {
                            pts: Coords::plane(pts),
                            bulges,
                        },
                        cx,
                    );
                }
                cx.selection.set_hover(None);
            }
            Shape::Continue => {
                if let Some(t) = &self.cont {
                    let drawn = draw_z::coords(&pts, self.z_mode, &self.snapped, cx);
                    continuation::write(t, &drawn, &self.bulges, cx);
                }
                cx.selection.set_hover(None);
            }
            // Written above: the object stays for the next line.
            Shape::Adjoin | Shape::Reshape => {}
        }
        self.reset();
    }

    /// Maske (docs/adr/0310 §5): the ring written through `cad.polygon.create` as a mask on the active layer, its
    /// frame as the session's option, one undo step. A mask is not cut by Çakışma nor joined by Topoloji: it covers.
    pub(super) fn create_wipeout(
        &self,
        pts: &[Vec2],
        bulges: Option<Vec<f64>>,
        cx: &mut Context<'_>,
    ) {
        let input = PolygonCreate {
            layer_id: cx.doc.layers().active().to_owned(),
            pts: pts.iter().map(|p| wire(*p).into()).collect(),
            bulges,
            holes: None,
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            line_type: None,
            wipeout: Some(kentos_commands::Wipeout {
                frame: !cx.memory.wipeout_no_frame,
            }),
            attrs: None,
            label: None,
            symbol: None,
            expected_revision: None,
            rules: None,
        };
        let result = polygon::execute(
            &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
            input,
        );
        if points::written(result, cx).is_some() {
            cx.say(Level::Success, "Maske eklendi.");
            // Words under the mask stay over it (docs/adr/0310 §8): said now, not found later on the sheet.
            let (lo, hi) = pts.iter().fold(
                (
                    Vec2::new(f64::INFINITY, f64::INFINITY),
                    Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
                ),
                |(lo, hi), p| {
                    (
                        Vec2::new(lo.x.min(p.x), lo.y.min(p.y)),
                        Vec2::new(hi.x.max(p.x), hi.y.max(p.y)),
                    )
                },
            );
            if let Some(note) =
                crate::draw_order::words_over_mask_note(cx.doc, cx.spatial, lo, hi, false)
            {
                cx.say(Level::Info, note);
            }
        }
    }

    /// Maske's Nesne (docs/adr/0310 §5): the area at `p` becomes a mask through `cad.entities.set`, its frame as the
    /// session's option; what is not an area is said and the tool waits.
    pub(super) fn mask_area_at(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let hit = cx.spatial.pick(p, cx.pick_tolerance());
        let Some((slot, uid)) = hit.and_then(|s| Some((s, cx.doc.uid(s)?))) else {
            cx.say(Level::Warn, "Maske yapılacak kapalı alana tıklayın.");
            return;
        };
        if !matches!(cx.doc.get(slot), Some(kentos_commands::Entity::Polygon(_))) {
            cx.say(
                Level::Warn,
                "Yalnız kapalı alan maske olur; çizgiyi önce Alana çevir ile alan yapın.",
            );
            return;
        }
        let input = kentos_commands::EntitiesSetProperties {
            wipeout: Some(Some(kentos_commands::Wipeout {
                frame: !cx.memory.wipeout_no_frame,
            })),
            ..kentos_commands::EntitiesSetProperties::new(
                vec![uid.to_string()],
                kentos_commands::PropertiesOperation::Wipeout,
            )
        };
        let result =
            kentos_native_application::set::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(out) = points::written(result, cx) {
            if out.changed.is_empty() {
                cx.say(Level::Info, "Alan zaten böyle bir maske.");
            } else {
                cx.say(Level::Success, "Alan maske oldu.");
            }
        }
    }

    /// Bulges of the finished shape: one per point, the last for the closing
    /// edge (straight unless the area was closed on its first corner with an
    /// arc; an open polyline has none); none when every edge is straight.
    pub(super) fn full_bulges(&self) -> Option<Vec<f64>> {
        let mut all = self.bulges.clone();
        all.push(self.closing);
        has_bulges(Some(&all)).then_some(all)
    }

    /// Writes the area through the product command `cad.polygon.create`
    /// (docs/adr/0022), as one undo step. What the web's tool knows
    /// implicitly is explicit in its input (CMD-07): the active layer and
    /// the current colour. The overlap control (docs/adr/0162 §2) cuts what
    /// overlaps the neighbours and writes the rest as one object; Topoloji
    /// joins it with its neighbours corner by corner (§4), in the same step.
    /// The area written; `None`, with the command's message, when it refused
    /// (a locked layer), or when the neighbours covered it; a hidden layer is
    /// written with its warning.
    pub(super) fn create_polygon(
        &self,
        pts: &[Vec2],
        bulges: Option<Vec<f64>>,
        cx: &mut Context<'_>,
    ) -> Option<f64> {
        let layer = cx.doc.layers().active().to_owned();
        let rules = points::area_rules(cx, &layer);
        let input = PolygonCreate {
            line_type: cx.draft.line_type,
            wipeout: None,
            layer_id: layer,
            // Its corners' Zs when it has them (docs/adr/9407 decision 35).
            pts: draw_z::coords(pts, self.z_mode, &self.snapped, cx),
            bulges,
            holes: None,
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            attrs: cx.template_attrs(None),
            expected_revision: None,
            label: cx.template_label(),
            symbol: cx.template_symbol(),
            rules,
        };
        let result = polygon::execute(
            &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
            input,
        );
        let out = points::written(result, cx)?;
        Some(points::area_of_slot(cx, out.id))
    }

    /// Kapat: the polyline closed on its first point by a straight edge, a closed line
    /// (docs/adr/0258 §1); written, the tool starts over.
    pub(super) fn close_line(&mut self, cx: &mut Context<'_>) {
        let pts = self.pts.clone();
        let mut bulges = self.bulges.clone();
        // In arc mode the closing edge is an arc tangent to the last edge (docs/adr/0288).
        let closing = match (self.arc_mode, self.tangent(), pts.last(), pts.first()) {
            (true, Some(t), Some(&last), Some(&first)) => {
                tangent_bulge(last, t, first).unwrap_or(0.0)
            }
            _ => 0.0,
        };
        bulges.push(closing);
        self.closing = closing;
        let length = bulge_path_length(&pts, Some(&bulges), true);
        if self.create_polyline(&pts, true, cx) {
            let name = if self.separator_level.is_some() {
                "Kapalı mahal ayırıcı"
            } else {
                "Kapalı çoklu çizgi"
            };
            // A closed line encloses an area: said with it, in the project's area unit (docs/adr/9366).
            let area =
                kentos_geometry_core::geom::bulge::bulge_ring_area(&pts, Some(&bulges)).abs();
            let f = cx.format();
            let text = if area > 0.0 && self.separator_level.is_none() {
                self.last_area = Some(f.area(area));
                format!(
                    "{name} eklendi: çevre {}, alan {}",
                    f.length(length),
                    f.area(area)
                )
            } else {
                format!("{name} eklendi: {}", f.length(length))
            };
            cx.say(Level::Success, text);
        } else if self.separator_level.is_some() {
            return;
        }
        self.reset();
    }

    /// Every edge's widths: those it was drawn with, the session's for the ones to come (docs/adr/0258 §2,
    /// 0288); none when all are 0.
    pub(super) fn widths(&self, edges: usize) -> Option<Vec<[f64; 2]>> {
        if !self.offers.has(ToolOption::Widths) {
            return None;
        }
        let pair = [self.memory.polyline_width, self.memory.polyline_width_end];
        let all: Vec<[f64; 2]> = (0..edges)
            .map(|i| self.edge_widths.get(i).copied().unwrap_or(pair))
            .collect();
        all.iter().any(|[a, b]| *a > 0.0 || *b > 0.0).then_some(all)
    }

    /// The band a wide polyline will draw, lightly filled under its line (docs/adr/0258 §2).
    pub(super) fn band_preview(&self, pts: &[Vec2], bulges: &[f64]) -> Vec<Area> {
        if self.separator_level.is_some() {
            return Vec::new();
        }
        if self.shape != Shape::Open || pts.len() < 2 {
            return Vec::new();
        }
        let Some(widths) = self.widths(pts.len()) else {
            return Vec::new();
        };
        kentos_geometry_core::geom::band::band(pts, Some(bulges), false, &widths)
            .rings
            .into_iter()
            .map(|ring| Area {
                rings: vec![ring],
                fill: 0.3,
                width: 0.0,
                dash: None,
                fill_tone: Tone::Accent,
            })
            .collect()
    }

    /// Writes the polyline through the product command `cad.polyline.create`
    /// (docs/adr/0027), as one undo step, with one bulge per drawn segment
    /// (and the closing one, straight, when `closed`, docs/adr/0258 §1) and
    /// the session's width on every edge; the command stores the document's
    /// per-point form. As for the area: the active layer and the current
    /// colour; false when refused.
    pub(super) fn create_polyline(&self, pts: &[Vec2], closed: bool, cx: &mut Context<'_>) -> bool {
        let mut bulges = self.bulges.clone();
        if closed {
            bulges.push(self.closing);
        }
        if self.separator_level.is_some() {
            if closed
                && self.arc_mode
                && let (Some(t), Some(&last), Some(&first), Some(closing)) =
                    (self.tangent(), pts.last(), pts.first(), bulges.last_mut())
            {
                *closing = tangent_bulge(last, t, first).unwrap_or(0.);
            }
            let input = self.separator_input(pts, &bulges, closed, cx);
            return points::written(
                kentos_native_application::spaces_separators::execute(
                    &mut ExecutionContext::new(cx.doc),
                    input,
                ),
                cx,
            )
            .is_some();
        }
        let edges = if closed { pts.len() } else { pts.len() - 1 };
        let input = PolylineCreate {
            line_type: cx.draft.line_type,
            layer_id: cx.doc.layers().active().to_owned(),
            // Its points' Zs when it has them (docs/adr/9407 decision 35).
            pts: draw_z::coords(pts, self.z_mode, &self.snapped, cx),
            bulges: has_bulges(Some(&bulges)).then_some(bulges),
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            attrs: cx.template_attrs(None),
            expected_revision: None,
            label: cx.template_label(),
            symbol: cx.template_symbol(),
            closed,
            widths: self.widths(edges),
        };
        let result = polyline::execute(&mut ExecutionContext::new(cx.doc), input);
        points::written(result, cx).is_some()
    }

    pub(super) fn separator_input(
        &self,
        pts: &[Vec2],
        bulges: &[f64],
        closed: bool,
        cx: &Context<'_>,
    ) -> kentos_commands::SpacesSeparators {
        kentos_commands::SpacesSeparators {
            expected_revision: None,
            operation: kentos_commands::SpaceSeparatorOperation::Create {
                layer_id: cx.doc.layers().active().to_owned(),
                paths: vec![kentos_commands::NewSpaceSeparator {
                    pts: wire_all(pts),
                    bulges: has_bulges(Some(bulges)).then(|| bulges.to_vec()),
                    closed,
                    arch: cx.phased(self.separator_level.as_ref().and_then(|level| level.arch())),
                }],
                color: cx.draft.color_text(),
                line_weight: cx.draft.line_weight,
                line_type: None,
                attrs: cx.template_attrs(None),
            },
        }
    }

    /// Writes the parcel through the product command `cad.entities.create`
    /// on the parcel layer, whatever the active one (docs/adr/0067), in the
    /// current colour: the next number on that layer as its label and its
    /// Parsel, Nitelik “Arsa”, the
    /// other attributes left for Öznitelikler. The deed area is left empty:
    /// it is the title deed's, not the drawing's (CLAUDE.md §7, §23); the
    /// message gives the geometric area. The parcel is selected, so
    /// Öznitelikler shows it. A locked parcel layer is said in the tool's own
    /// words, since another active layer would not help.
    pub(super) fn create_parcel(
        &self,
        pts: &[Vec2],
        bulges: Option<Vec<f64>>,
        cx: &mut Context<'_>,
    ) {
        let rules = points::area_rules(cx, PARCEL_LAYER);
        let input = ParcelsCreate {
            pts: wire_all(pts),
            bulges,
            number: None,
            attrs: None,
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            line_type: cx.draft.line_type,
            rules,
            expected_revision: None,
        };
        let result = parcels::execute(
            &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
            input,
        );
        let Some(out) = points::written(result, cx) else {
            return;
        };
        if out.opened {
            let name = crate::standard_layer::name_of(PARCEL_LAYER, cx);
            cx.say(
                Level::Info,
                format!("“{name}” katmanı çizimde yoktu; parsel için açıldı."),
            );
        }
        cx.selection.set(vec![Slot(out.id)]);
        let area = points::area_of_slot(cx, out.id);
        let text = format!(
            "Parsel {} oluşturuldu; geometrik alanı {}. Ada, mahalle ve tapu alanı bilgisini Öznitelikler panelinden girin.",
            out.number,
            cx.format().area(area)
        );
        cx.say(Level::Success, text);
    }

    pub(super) fn reset(&mut self) {
        self.pts.clear();
        self.snapped.clear();
        self.bulges.clear();
        self.arc_via = None;
        self.arc_mode = false;
        self.spec = Spec::Tangent;
        self.ask_length = false;
        self.ask_step = false;
        self.ask_width = false;
        self.width_start = None;
        self.edge_widths.clear();
        self.closing = 0.0;
        self.way = None;
        self.region.clear();
        self.target_rings.clear();
        self.cont = None;
        self.reshaped = None;
        self.wall_ask = None;
        self.wall_drawn = wall::Drawn::default();
    }

    /// The effective cursor for the next point: ortho (Shift turns it over)
    /// and polar tracking from the last point, by the shared core.
    pub(super) fn constrain(&mut self, p: &Pointer, cx: &Context<'_>) -> Vec2 {
        let (point, tracking) = points::constrain(self.base(), p, cx);
        self.tracking = tracking;
        // İzle: an unsnapped point within the snap aperture of the visible
        // line work goes onto it (a snapped or tracked one is where the user wants it).
        if self.tracing() && p.snap.is_none() && !p.tracked {
            let reach = cx.view.world_length(cx.draft.snap_aperture);
            if let Some(on) = self.work.nearest(point, reach, cx) {
                return on;
            }
        }
        point
    }

    pub(super) fn arc_options(&self, prompt: Prompt, done: bool) -> Prompt {
        let mut prompt = prompt
            .option("Düz", "D")
            .option("Açı", "A")
            .option("Merkez", "M")
            .option("Yarıçap", "R")
            .option("İkinci nokta", "İ")
            .option("Doğrultu", "T");
        // After a centre, the chord's length (docs/adr/0288).
        if let Spec::Centre { c: Some(_) } = self.spec {
            prompt = prompt.option("Uzunluk", "U");
        }
        // Çoklu çizgi's width and Kapat in arc mode too (docs/adr/0288).
        if self.shape == Shape::Open {
            if self.takes_widths() {
                prompt = prompt.option_with("Genişlik", "E", self.width_text());
            }
            if self.pts.len() >= 2 {
                prompt = prompt.option("Kapat", "K");
            }
        }
        if self.shape == Shape::Wall {
            prompt = self.wall_chips(prompt);
            if self.pts.len() >= 2 {
                prompt = prompt.option("Kapat", "K");
            }
        }
        let prompt = prompt.option("Geri", "G");
        if done {
            prompt.option("Bitir", "Enter")
        } else {
            prompt
        }
    }
}
