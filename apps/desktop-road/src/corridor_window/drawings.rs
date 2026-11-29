//! The corridor window's drawings and its daylight, protected and preflight tables (corridor_window.rs re-exports it).

use super::*;

impl canvas::Program<Message> for Plan<'_> {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let t = Tokens::of(theme);
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let Some(rep) = &self.preview.report else {
            frame.fill_text(Text {
                content:
                    "Kaynakları, aralıkları ve bölgeleri yazınca koridor burada planda çizilir."
                        .into(),
                position: Point::new(16.0, 20.0),
                color: t.muted,
                size: Pixels(typography::caption()),
                font: typography::ui(),
                ..Text::default()
            });
            return vec![frame.into_geometry()];
        };
        let rings = self.zones.into_iter().flat_map(|z| {
            z.areas
                .iter()
                .flat_map(|a| a.rings.iter().flatten().copied())
        });
        let all = rep
            .features
            .iter()
            .flat_map(|f| f.points.iter().map(|p| [p[1], p[2]]))
            .chain(rings);
        let (mut x0, mut y0, mut x1, mut y1) = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        for p in all {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        if !x0.is_finite() {
            return vec![frame.into_geometry()];
        }
        let pad = 12.0;
        let scale = ((bounds.width as f64 - 2.0 * pad) / (x1 - x0).max(1e-6))
            .min((bounds.height as f64 - 2.0 * pad) / (y1 - y0).max(1e-6));
        let ox = pad + ((bounds.width as f64 - 2.0 * pad) - (x1 - x0) * scale) / 2.0;
        let oy = pad + ((bounds.height as f64 - 2.0 * pad) - (y1 - y0) * scale) / 2.0;
        let at = |x: f64, y: f64| {
            Point::new(
                (ox + (x - x0) * scale) as f32,
                (bounds.height as f64 - oy - (y - y0) * scale) as f32,
            )
        };
        let fill = Color {
            a: 0.16,
            ..t.accent
        };
        for tri in &self.preview.triangles {
            let path = Path::new(|b| {
                b.move_to(at(tri[0][0], tri[0][1]));
                b.line_to(at(tri[1][0], tri[1][1]));
                b.line_to(at(tri[2][0], tri[2][1]));
                b.close();
            });
            frame.fill(&path, fill);
        }
        let green = Color::from_rgb8(0x16, 0xa3, 0x4a);
        for f in &rep.features {
            let kind = f.code.rsplit('.').next().unwrap_or("");
            let (color, width) = match kind {
                "axis" => (t.danger, 1.6),
                "hinge" => (t.text, 1.4),
                "daylight" => (green, 1.4),
                "ditchToe" | "ditchBottom" => (t.accent, 1.0),
                _ => (t.muted, 0.7),
            };
            let line = Path::new(|b| {
                for (i, p) in f.points.iter().enumerate() {
                    let q = at(p[1], p[2]);
                    if i == 0 { b.move_to(q) } else { b.line_to(q) }
                }
            });
            frame.stroke(&line, Stroke::default().with_color(color).with_width(width));
        }
        // The sections across, each from its farthest point on one side to the other's: the stations the check added
        // stronger (docs/adr/0939), the others faint, so where the corridor was densified shows at a glance.
        let mut across: std::collections::BTreeMap<u64, Vec<[f64; 2]>> =
            std::collections::BTreeMap::new();
        for f in &rep.features {
            for p in &f.points {
                across.entry(p[0].to_bits()).or_default().push([p[1], p[2]]);
            }
        }
        let refined: std::collections::BTreeSet<u64> = rep
            .stations
            .iter()
            .filter(|s| s.why == "refine")
            .map(|s| s.station.to_bits())
            .collect();
        for (key, pts) in &across {
            let mut far = (0.0, pts[0], pts[0]);
            for (i, a) in pts.iter().enumerate() {
                for b in &pts[i + 1..] {
                    let d = kentos_num::hypot(a[0] - b[0], a[1] - b[1]);
                    if d > far.0 {
                        far = (d, *a, *b);
                    }
                }
            }
            let (color, width) = if refined.contains(key) {
                (REFINED, 1.2)
            } else {
                (Color { a: 0.35, ..t.muted }, 0.6)
            };
            let line = Path::line(at(far.1[0], far.1[1]), at(far.2[0], far.2[1]));
            frame.stroke(&line, Stroke::default().with_color(color).with_width(width));
        }
        // The protected areas over the footprint: covered ones red, the others grey; each named by its object's id.
        for a in self.zones.iter().flat_map(|z| z.areas.iter()) {
            let hit = a.covered > 1e-6 || a.sections > 0;
            let color = if hit { t.danger } else { t.muted };
            for (k, ring) in a.rings.iter().enumerate() {
                let path = Path::new(|b| {
                    for (i, p) in ring.iter().enumerate() {
                        let q = at(p[0], p[1]);
                        if i == 0 { b.move_to(q) } else { b.line_to(q) }
                    }
                    b.close();
                });
                if k == 0 {
                    frame.fill(
                        &path,
                        Color {
                            a: if hit { 0.22 } else { 0.10 },
                            ..color
                        },
                    );
                }
                frame.stroke(
                    &path,
                    Stroke::default()
                        .with_color(color)
                        .with_width(if k == 0 { 1.6 } else { 1.0 }),
                );
            }
            let n = a.rings[0].len().max(1) as f64;
            let c = a.rings[0]
                .iter()
                .fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
            frame.fill_text(Text {
                content: format!("#{}", a.entity),
                position: at(c[0], c[1]),
                color,
                size: Pixels(typography::caption()),
                font: typography::ui(),
                align_x: iced::alignment::Horizontal::Center.into(),
                ..Text::default()
            });
        }
        // The preflight (docs/adr/0956): each finding's sections across the road, coloured by kind; a seam's line and
        // its step.
        if let Some(c) = self.check {
            let violet = Color::from_rgb8(0x93, 0x33, 0xea);
            let amber = Color::from_rgb8(0xd9, 0x77, 0x06);
            let mark = |frame: &mut canvas::Frame, from: f64, to: f64, color: Color, width: f32| {
                for (key, pts) in &across {
                    let s = f64::from_bits(*key);
                    if s < from - 1e-6 || s > to + 1e-6 || pts.len() < 2 {
                        continue;
                    }
                    let mut far = (0.0, pts[0], pts[0]);
                    for (i, a) in pts.iter().enumerate() {
                        for b in &pts[i + 1..] {
                            let d = kentos_num::hypot(a[0] - b[0], a[1] - b[1]);
                            if d > far.0 {
                                far = (d, *a, *b);
                            }
                        }
                    }
                    frame.stroke(
                        &Path::line(at(far.1[0], far.1[1]), at(far.2[0], far.2[1])),
                        Stroke::default().with_color(color).with_width(width),
                    );
                }
            };
            for o in &c.overlaps {
                mark(&mut frame, o.first[0], o.first[1], violet, 2.0);
                mark(&mut frame, o.second[0], o.second[1], violet, 2.0);
            }
            for tt in &c.tight {
                mark(&mut frame, tt.from, tt.to, amber, 2.2);
            }
            for f in &c.folds {
                mark(&mut frame, f.from, f.to, t.danger, 2.6);
            }
            for sm in &c.seams {
                let color = if sm.meets { t.success } else { t.danger };
                mark(&mut frame, sm.station, sm.station, color, 3.0);
                if let Some(axis) = rep.features.iter().find(|f| f.code == "axis")
                    && let Some(p) = axis
                        .points
                        .iter()
                        .find(|p| (p[0] - sm.station).abs() < 1e-3)
                {
                    // The words on a plate of the surface's colour: they sit over the corridor's lines.
                    let words = if sm.meets {
                        "dikiş".to_owned()
                    } else {
                        format!("dikiş Δz {} m", comma(sm.step, 3))
                    };
                    let corner = at(p[1], p[2]) + iced::Vector::new(8.0, -30.0);
                    let wide =
                        typography::current().text_width(&words, typography::caption(), false)
                            + 8.0;
                    frame.fill(
                        &Path::rounded_rectangle(
                            corner,
                            iced::Size::new(wide, typography::caption() * 1.6),
                            3.0.into(),
                        ),
                        Color {
                            a: 0.92,
                            ..t.surface
                        },
                    );
                    frame.stroke(
                        &Path::line(
                            at(p[1], p[2]),
                            corner + iced::Vector::new(0.0, typography::caption() * 1.6),
                        ),
                        Stroke::default().with_color(color).with_width(1.0),
                    );
                    frame.fill_text(Text {
                        content: words,
                        position: corner + iced::Vector::new(4.0, 2.0),
                        color,
                        size: Pixels(typography::caption()),
                        font: typography::ui(),
                        ..Text::default()
                    });
                }
            }
        }
        // The stretches not solved, over the axis.
        let orange = Color::from_rgb8(0xea, 0x58, 0x0c);
        if let Some(axis) = rep.features.iter().find(|f| f.code == "axis") {
            for u in &rep.unsolved {
                let pts: Vec<Point> = axis
                    .points
                    .iter()
                    .filter(|p| p[0] >= u.from - 1e-6 && p[0] <= u.to + 1e-6)
                    .map(|p| at(p[1], p[2]))
                    .collect();
                for p in &pts {
                    frame.fill(&Path::circle(*p, 3.0), orange);
                }
            }
        }
        vec![frame.into_geometry()]
    }
}

/// The colour of the sections the sampling check added (docs/adr/0939).
pub(super) const REFINED: Color = Color::from_rgb8(0x7c, 0x3a, 0xed);

/// The sampling check in words (docs/adr/0939): what was measured and added, the largest strays before and after.
pub(super) fn sampling_words(sm: &kentos_commands::CorridorSampling) -> String {
    let m = |v: f64| comma(v, 3);
    let changes = match sm.changes {
        0 => String::new(),
        n => format!(" Kesitin değiştiği {n} yer en kısa adımda bulundu."),
    };
    format!(
        "Örnekleme denetimi: {} ara kesit ölçüldü, {} km eklendi (planda mor). En büyük sapma: plan {} → {} m, kot {} → {} m.{changes}",
        sm.measured,
        sm.added,
        m(sm.before.plan),
        m(sm.after.plan),
        m(sm.before.height),
        m(sm.after.height),
    )
}

/// The daylights in a sentence (docs/adr/0951): how the sides end, the multiple crossings, the most sensitive.
pub(super) fn daylight_words(d: &kentos_commands::CorridorDaylights) -> String {
    let c = &d.counts;
    let mut out = format!(
        "{} yan şevle araziye varıyor; {} yanda menteşede arazi yok, {} yanda arazi şevden önce bitiyor, {} yanda şerit yetmiyor",
        c.hit, c.hinge, c.gap, c.swath
    );
    if c.unbuilt > 0 {
        out += &format!(", {} kesit kurulmadı", c.unbuilt);
    }
    out += &format!(". {} yanda şev araziyi birden çok kez kesiyor.", c.multiple);
    if let Some(w) = &d.worst {
        let side = if w.side == "left" { "sol" } else { "sağ" };
        out += &format!(
            " En duyarlı şev ucu km {} {side}: {} m/m.",
            w.km_text,
            comma(w.sensitivity, 2)
        );
    }
    out
}

/// The sides worth a look: not met, crossing more than once, or over the threshold.
pub(super) fn daylight_table(d: &kentos_commands::CorridorDaylights) -> Element<'_, Message> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for st in &d.stations {
        for (word, s) in [("Sol", &st.left), ("Sağ", &st.right)] {
            let over = d.sensitive.zip(s.sensitivity).is_some_and(|(t, v)| v > t);
            let crossing = s.crossings.is_some_and(|n| n > 1);
            if s.kind == "hit" && !over && !crossing {
                continue;
            }
            let kind = match s.kind.as_str() {
                "hit" if crossing && over => "Çok kesişme, duyarlı".to_owned(),
                "hit" if crossing => "Çok kesişme".to_owned(),
                "hit" => "Duyarlı".to_owned(),
                "hinge" => "Menteşede arazi yok".to_owned(),
                "gap" => "Arazi önce bitiyor".to_owned(),
                _ => "Şerit yetmiyor".to_owned(),
            };
            let num = |v: Option<f64>| v.map_or_else(String::new, |x| comma(x, 2));
            rows.push(vec![
                st.km_text.clone(),
                word.to_owned(),
                kind,
                num(s.offset),
                s.crossings.map_or_else(String::new, |n| n.to_string()),
                num(s.next),
                num(s.sensitivity),
            ]);
        }
    }
    use road_dialog::{col, num};
    road_dialog::sheet(
        vec![
            col("Km", 96.0),
            col("Yan", 50.0),
            col("Durum", 170.0),
            num("Şev ucu (m)", 92.0),
            num("Kesişme", 70.0),
            num("Sonraki (m)", 86.0),
            num("Duyarlılık (m/m)", 112.0),
        ],
        rows,
        "Bütün şevler araziye bir kez, sınırın altında varıyor",
        typography::scaled(170.0),
    )
}

/// The daylights along the stations (docs/adr/0951): each side's sensitivity (m per m) above, the threshold dashed;
/// under it each side's band, a mark a section, coloured by how it ends.
pub(super) struct Daylights<'a> {
    pub(super) read: &'a kentos_commands::CorridorDaylights,
}

impl canvas::Program<Message> for Daylights<'_> {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let t = Tokens::of(theme);
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let d = self.read;
        let small = Pixels(typography::caption());
        let text =
            |frame: &mut canvas::Frame, words: String, at: Point, color: Color, right: bool| {
                frame.fill_text(Text {
                    content: words,
                    position: at,
                    color,
                    size: small,
                    font: typography::ui(),
                    align_x: if right {
                        iced::alignment::Horizontal::Right.into()
                    } else {
                        iced::alignment::Horizontal::Left.into()
                    },
                    ..Text::default()
                });
            };
        if d.stations.is_empty() {
            text(
                &mut frame,
                "Kurulan kesit yok.".into(),
                Point::new(16.0, 20.0),
                t.muted,
                false,
            );
            return vec![frame.into_geometry()];
        }
        let (s0, s1) = (
            d.stations[0].station,
            d.stations[d.stations.len() - 1]
                .station
                .max(d.stations[0].station + 1.0),
        );
        let (left, right_pad, top) = (64.0_f32, 12.0_f32, 20.0_f32);
        let w = bounds.width - left - right_pad;
        let bands = 2.0 * 16.0 + 6.0;
        let plot = (bounds.height - top - bands - 34.0).max(40.0);
        let x = |s: f64| left + ((s - s0) / (s1 - s0)) as f32 * w;
        let most = d
            .stations
            .iter()
            .flat_map(|st| [st.left.sensitivity, st.right.sensitivity])
            .flatten()
            .fold(d.sensitive.unwrap_or(0.0) * 1.25, f64::max)
            .max(1.0);
        let y = |v: f64| top + plot * (1.0 - (v / most).min(1.0) as f32);
        // The sensitivity's grid.
        let step = crate::picture::step(most / 3.0);
        let mut v = 0.0;
        while v <= most + 1e-9 {
            frame.stroke(
                &Path::line(Point::new(left, y(v)), Point::new(left + w, y(v))),
                Stroke::default()
                    .with_color(Color {
                        a: 0.35,
                        ..t.border
                    })
                    .with_width(1.0),
            );
            text(
                &mut frame,
                comma(v, if step < 1.0 { 1 } else { 0 }),
                Point::new(left - 6.0, y(v) - 7.0),
                t.muted,
                true,
            );
            v += step;
        }
        text(
            &mut frame,
            "Duyarlılık (m/m) — sol mavi, sağ yeşil".into(),
            Point::new(left, 2.0),
            t.muted,
            false,
        );
        if let Some(th) = d.sensitive {
            let dashed = Stroke {
                line_dash: canvas::LineDash {
                    segments: &[6.0, 4.0],
                    offset: 0,
                },
                ..Stroke::default().with_color(t.danger).with_width(1.3)
            };
            frame.stroke(
                &Path::line(Point::new(left, y(th)), Point::new(left + w, y(th))),
                dashed,
            );
            text(
                &mut frame,
                format!("sınır {}", comma(th, 1)),
                Point::new(left + w - 4.0, y(th) - 15.0),
                t.danger,
                true,
            );
        }
        let green = Color::from_rgb8(0x16, 0xa3, 0x4a);
        for (k, color) in [(0usize, t.accent), (1, green)] {
            let mut path = canvas::path::Builder::new();
            let mut open = false;
            for st in &d.stations {
                let side = if k == 0 { &st.left } else { &st.right };
                match side.sensitivity {
                    Some(v) => {
                        let p = Point::new(x(st.station), y(v));
                        if open {
                            path.line_to(p)
                        } else {
                            path.move_to(p)
                        }
                        open = true;
                    }
                    None => open = false,
                }
            }
            frame.stroke(
                &path.build(),
                Stroke::default().with_color(color).with_width(1.6),
            );
        }
        // The bands: a mark a section, by how the side ends.
        let orange = Color::from_rgb8(0xea, 0x58, 0x0c);
        let band_top = top + plot + 10.0;
        for (k, word) in [(0usize, "Sol"), (1, "Sağ")] {
            let yb = band_top + k as f32 * 22.0;
            text(
                &mut frame,
                word.into(),
                Point::new(left - 6.0, yb),
                t.muted,
                true,
            );
            for (i, st) in d.stations.iter().enumerate() {
                let side = if k == 0 { &st.left } else { &st.right };
                let over = d
                    .sensitive
                    .zip(side.sensitivity)
                    .is_some_and(|(th, v)| v > th);
                let color = match side.kind.as_str() {
                    "hit" if side.crossings.is_some_and(|n| n > 1) => t.warning,
                    "hit" if over => t.danger,
                    "hit" => Color { a: 0.55, ..green },
                    "gap" => orange,
                    "swath" => t.muted,
                    _ => t.faint,
                };
                let next = d
                    .stations
                    .get(i + 1)
                    .map_or(st.station + (s1 - s0) * 0.005, |n| n.station);
                let (a, b) = (x(st.station), x(next).max(x(st.station) + 2.0));
                frame.fill_rectangle(
                    Point::new(a, yb),
                    iced::Size::new((b - a - 1.0).max(1.5), 16.0),
                    color,
                );
            }
        }
        // The legend and the stations' ends.
        let base = band_top + 2.0 * 22.0 + 2.0;
        let mut lx = left;
        for (word, color) in [
            ("varıyor", Color { a: 0.55, ..green }),
            ("çok kesişme", t.warning),
            ("duyarlı", t.danger),
            ("arazi bitiyor", orange),
            ("şerit yetmiyor", t.muted),
            ("menteşede yok", t.faint),
        ] {
            frame.fill_rectangle(
                Point::new(lx, base + 4.0),
                iced::Size::new(10.0, 10.0),
                color,
            );
            text(
                &mut frame,
                word.into(),
                Point::new(lx + 14.0, base),
                t.text,
                false,
            );
            lx += 16.0 + 7.0 * word.chars().count() as f32 + 12.0;
        }
        text(
            &mut frame,
            d.stations[0].km_text.clone(),
            Point::new(left, band_top - 15.0 + 0.0 * plot),
            t.muted,
            false,
        );
        text(
            &mut frame,
            d.stations[d.stations.len() - 1].km_text.clone(),
            Point::new(left + w, band_top - 15.0),
            t.muted,
            true,
        );
        vec![frame.into_geometry()]
    }
}

/// The protected areas in a sentence (docs/adr/0952).
pub(super) fn protected_words(z: &kentos_commands::CorridorProtected) -> String {
    let hit = z
        .areas
        .iter()
        .filter(|a| a.covered > 1e-6 || a.sections > 0)
        .count();
    format!(
        "{} alandan {}'ine iz giriyor: {} m² (izin {} m²'sinin %{}'i).",
        z.areas.len(),
        hit,
        comma(z.covered, 1),
        comma(z.footprint, 0),
        comma(
            if z.footprint > 0.0 {
                100.0 * z.covered / z.footprint
            } else {
                0.0
            },
            1
        )
    )
}

/// Each protected area against the footprint.
pub(super) fn protected_table(z: &kentos_commands::CorridorProtected) -> Element<'_, Message> {
    use road_dialog::{col, num};
    let rows: Vec<Vec<String>> = z
        .areas
        .iter()
        .map(|a| {
            vec![
                format!(
                    "#{}{}",
                    a.entity,
                    if a.part > 0 {
                        format!(" · {}", a.part + 1)
                    } else {
                        String::new()
                    }
                ),
                comma(a.size, 1),
                comma(a.covered, 1),
                format!("%{}", comma(100.0 * a.share, 1)),
                a.sections.to_string(),
                match (&a.from_text, &a.to_text) {
                    (Some(f), Some(t)) if f != t => format!("{f} – {t}"),
                    (Some(f), _) => f.clone(),
                    _ => "—".into(),
                },
                comma(a.reach, 2),
            ]
        })
        .collect();
    road_dialog::sheet(
        vec![
            col("Alan", 80.0),
            num("Büyüklük (m²)", 104.0),
            num("Giren (m²)", 92.0),
            num("Pay", 64.0),
            num("Kesit", 56.0),
            col("Km", 200.0),
            num("En uzun giriş (m)", 120.0),
        ],
        rows,
        "Katmanda alan nesnesi yok",
        typography::scaled(150.0),
    )
}

use kentos_native_application::road_corridors_preflight::code_words as words_of;

/// The preflight in a sentence (docs/adr/0956).
pub(super) fn preflight_words(c: &kentos_commands::CorridorPreflight) -> String {
    let least = match (c.least, c.least_at) {
        (Some(m), Some(at)) => format!("en küçük pay {} (km {})", comma(m, 3), comma(at, 1)),
        _ => "pay okunmadı".into(),
    };
    if c.clear {
        return format!(
            "Ön denetim temiz: {} kesit, {} şerit, {} üçgen; {least}.",
            c.crosses, c.strips, c.triangles
        );
    }
    format!(
        "{} kesit, {} şerit, {} üçgen; {least}. Dar {} aralık, katlanan {}, üst üste binen {}, buluşmayan dikiş {}.",
        c.crosses,
        c.strips,
        c.triangles,
        c.tight.len(),
        c.folds.len(),
        c.overlaps.len(),
        c.seams.iter().filter(|s| !s.meets).count()
    )
}

/// Each finding of the preflight in a row: what, where, how much.
pub(super) fn preflight_table(c: &kentos_commands::CorridorPreflight) -> Element<'_, Message> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for f in &c.folds {
        rows.push(vec![
            "Katlanma".into(),
            format!("{} – {}", f.from_text, f.to_text),
            "ardışık kesitler planda kesişiyor; yüzey kurulmadı".into(),
        ]);
    }
    for t in &c.tight {
        let r = t
            .radius
            .map_or_else(String::new, |r| format!(", R {} m", comma(r, 1)));
        rows.push(vec![
            if t.least <= 0.0 {
                "Yarıçapı aşan".into()
            } else {
                "Dar".into()
            },
            format!("{} – {}", t.from_text, t.to_text),
            format!(
                "pay {} ({} m ofsette{r})",
                comma(t.least, 3),
                comma(t.offset, 2)
            ),
        ]);
    }
    for o in &c.overlaps {
        rows.push(vec![
            "Üst üste binme".into(),
            format!(
                "{} – {} / {} – {}",
                o.first_text[0], o.first_text[1], o.second_text[0], o.second_text[1]
            ),
            format!(
                "{} m², aradaki kot {}–{} m",
                comma(o.area, 1),
                comma(o.least, 2),
                comma(o.most, 2)
            ),
        ]);
    }
    for s in &c.seams {
        let mut parts = vec![format!(
            "Δz {} m, plan {} m",
            comma(s.step, 3),
            comma(s.shift, 3)
        )];
        if !s.only_before.is_empty() {
            parts.push(format!(
                "yalnız öncekinde {}",
                s.only_before
                    .iter()
                    .map(|c| words_of(c))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !s.only_after.is_empty() {
            parts.push(format!(
                "yalnız sonrakinde {}",
                s.only_after
                    .iter()
                    .map(|c| words_of(c))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        rows.push(vec![
            if s.meets {
                "Dikiş (buluşuyor)".into()
            } else {
                "Dikiş".into()
            },
            format!("{} ({}. → {}. bölge)", s.km, s.before + 1, s.after + 1),
            parts.join("; "),
        ]);
    }
    crate::road_dialog::table(
        vec![
            crate::road_dialog::col("Bulgu", 150.0),
            crate::road_dialog::col("Km", 220.0),
            crate::road_dialog::Col {
                title: "Ayrıntı",
                width: None,
                number: false,
            },
        ],
        rows,
        "Bulgu yok",
    )
}
