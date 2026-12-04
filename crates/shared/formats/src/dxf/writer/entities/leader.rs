//! A leader as DXF (docs/adr/0146 §8): a LEADER through its vertices, with
//! a note the landing's end as its last vertex (a hookline, 75 = 1, on the
//! side 74 names along 211, the note's direction), its arrowhead drawn or
//! not (71) and its height (40); the note an MTEXT the LEADER names (340)
//! and that names it back (its reactor), where the leader's layout puts the
//! note, the middle of its left or right there (71 = 4 or 6), over the
//! drawing's background when the leader has a mask (90 = 3). Its arrowhead
//! is the standard block of it (`_Open30` …, written once, the arrowhead one
//! long, its tip at the origin and its line along −x) and its length
//! (DIMASZ), its own changes to Standard (ACAD's DSTYLE data; docs/adr/0205
//! §7); the filled one is Standard's. KentOS's data has its note and turn,
//! exactly, when the MTEXT's notation and the directions written cannot say
//! them, its arrowhead's size when DIMASZ over its height does not give it
//! back, and its arrowhead when a block of the drawing has the arrow
//! block's name.

use kentos_contracts::{Entity, LeaderArrow, LeaderEntity, Vec2};
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::geom::arrowhead::{ArrowKind, arrowhead};
use kentos_geometry_core::geom::leader::layout;
use kentos_geometry_core::text::{Font, TextAlign, width_em};

use super::super::super::dimension::mtext_value;
use super::super::super::leaders::block_of_arrow;
use super::super::super::strings::mtext_lines;
use super::super::super::xdata::{Meta, caret_decode};
use super::{Writer, mtext_chunks};
use crate::geom::v;
use crate::math::{atan2, deg, hypot, sin_cos_deg};
use crate::num::dxf_real;

const WHAT: &str = "Kılavuz";
const ARROW: &str = "ok başının standart bloğu çizimin bir bloğunun adıyla aynı olduğu için KentOS verisi olarak yazıldı; başka programlar dolu ok gösterir, KentOS geri okur";

/// The turn (degrees) a reader takes from the direction written for
/// `rotation` (an MTEXT's 11, a LEADER's 211): its angle, from 0 up to 360.
pub(super) fn turn_read_back(rotation: f64) -> f64 {
    let (s, c) = sin_cos_deg(rotation);
    let l = hypot(c, s);
    let rot = deg(atan2(s / l, c / l));
    let rot = if (0.0..360.0).contains(&rot) {
        rot
    } else {
        rot.rem_euclid(360.0)
    };
    if rot >= 360.0 { 0.0 } else { rot }
}

/// What a reader takes as the note from `text` written in MTEXT's
/// notation: its first line that has something.
fn note_read_back(text: &str) -> Option<String> {
    mtext_lines(&caret_decode(&mtext_value(text)))
        .into_iter()
        .find(|line| !line.trim().is_empty())
}

impl Writer<'_> {
    pub(super) fn leader(&mut self, l: &LeaderEntity) -> bool {
        if l.pts.len() < 2 {
            self.report.skip(WHAT, "iki köşesi yok; yazılmadı", 0);
            return false;
        }
        if !(l.height > 0.0) {
            self.report
                .skip(WHAT, "yüksekliği sıfır ya da negatif; yazılmadı", 0);
            return false;
        }
        let note = l.text.as_deref().filter(|t| !t.trim().is_empty());
        let pts: Vec<CoreVec2> = l.pts.iter().map(|p| CoreVec2::new(p.x, p.y)).collect();
        let Some(laid) = layout(
            &pts,
            l.height,
            l.rotation,
            l.arrow.map(LeaderArrow::name),
            l.arrow_size,
            note.is_some(),
        ) else {
            return false;
        };
        if self.forms.leaders == kentos_contracts::DxfForm::Block {
            return self.leader_block(l, &laid);
        }
        let landing = laid.landing.map(|[_, end]| v(end.x, end.y));
        let me = self.begin("LEADER", &l.base);
        let note_handle = note.map(|_| self.handles.take());
        self.out.str(100, "AcDbLeader");
        self.out.str(3, "Standard");
        self.out
            .int(71, i64::from(l.arrow != Some(LeaderArrow::None)));
        self.out.int(72, 0);
        self.out.int(73, if note.is_some() { 0 } else { 3 });
        self.out.int(74, i64::from(laid.side > 0.0));
        self.out.int(75, i64::from(landing.is_some()));
        // Its note's height as its capitals' in Standard's Arial (docs/adr/8046 §3); its width Arial's at the em.
        let share = self.styles.share("Standard");
        self.out
            .real(40, crate::dxf::capitals::written(l.height, share));
        let width = note.map_or(0.0, |t| width_em(t, Font::from_id("arimo")) * l.height);
        self.out.real(41, width);
        self.out
            .int(76, (l.pts.len() + usize::from(landing.is_some())) as i64);
        // Its vertices in its plane (docs/adr/9407 decision 27).
        for p in l.pts.iter().copied().chain(landing) {
            self.out.xyz_at(10, p, l.z);
            self.grow(p);
        }
        if let Some(h) = note_handle {
            self.out.handle(340, h);
        }
        let (s, c) = sin_cos_deg(l.rotation);
        self.out.xyz(211, v(c, s));
        // Its arrowhead and its length, its own changes to Standard (docs/adr/0205 §7).
        let size = l.arrow_size.unwrap_or(1.0);
        let named = block_of_arrow(l.arrow);
        let block = match (l.arrow, named) {
            (Some(a), Some(name)) => self.arrow_block(a, name),
            _ => None,
        };
        let mut dstyle: Vec<(i32, String)> = vec![
            (1001, "ACAD".into()),
            (1000, "DSTYLE".into()),
            (1002, "{".into()),
            (1070, "41".into()),
            (1040, dxf_real(size * l.height)),
        ];
        if let Some(h) = block {
            dstyle.push((1070, "341".into()));
            dstyle.push((1005, format!("{h:X}")));
        }
        dstyle.push((1002, "}".into()));
        self.out.xdata(&dstyle);
        let mut meta = Self::base_meta(&l.base);
        meta.z = l.z == Some(0.0);
        if named.is_some() && block.is_none() {
            meta.arrow = l.arrow.map(|a| a.name().to_owned());
            self.report.note("Kılavuz oku", ARROW, 0);
        }
        // What a reader would not get back from DIMASZ over the height.
        meta.arrow_size = l.arrow_size.filter(|k| (k * l.height) / l.height != *k);
        // Only what a reader would not get back as it is.
        meta.note = note
            .filter(|t| note_read_back(t).as_deref() != Some(*t))
            .map(str::to_owned);
        meta.note_turn = (turn_read_back(l.rotation) != l.rotation).then_some(l.rotation);
        // Its own height when its 40's capitals do not give it back exactly (docs/adr/8046 §3).
        meta.height = crate::dxf::capitals::kept(l.height, share);
        // Its other arms (docs/adr/0326 §1): in its data, and each a LEADER of its own other programs draw.
        if !l.arms.is_empty() {
            let arms: Vec<Vec<[f64; 2]>> = l
                .arms
                .iter()
                .map(|a| a.pts.iter().map(|p| [p.x, p.y]).collect())
                .collect();
            meta.arms = serde_json::to_string(&arms).ok();
        }
        let words = super::form_words(WHAT, false, self.forms.metadata);
        self.report.note(WHAT, &words, 0);
        self.end(if self.forms.metadata {
            meta
        } else {
            Meta::default()
        });
        if let (Some(h), Some(text), Some(at), Some(align)) =
            (note_handle, note, laid.note_point, laid.note_align)
        {
            self.leader_note(h, me, l, text, v(at.x, at.y), align);
        }
        if let Some(&last) = l.pts.last() {
            for a in &l.arms {
                self.leader_arm(l, &a.pts, last);
            }
        }
        if !l.blocks.is_empty() || l.tip.is_some() || l.arms.iter().any(|a| a.tip.is_some()) {
            self.report.note(
                WHAT,
                "blok içeriği ve uçların bağları DXF'e yazılmaz: bloklar kendi yerleştirmeleri olarak gider, uçlar bağsız",
                0,
            );
        }
        true
    }

    /// Another arm of `l` (docs/adr/0326 §1): a LEADER from its tip through its bends to `last`, no note, its arrowhead
    /// drawn as the leader's; KentOS's data says it is an arm.
    fn leader_arm(&mut self, l: &LeaderEntity, pts: &[Vec2], last: Vec2) {
        self.begin("LEADER", &l.base);
        self.out.str(100, "AcDbLeader");
        self.out.str(3, "Standard");
        self.out
            .int(71, i64::from(l.arrow != Some(LeaderArrow::None)));
        self.out.int(72, 0);
        self.out.int(73, 3);
        self.out.int(74, 1);
        self.out.int(75, 0);
        self.out.real(
            40,
            crate::dxf::capitals::written(l.height, self.styles.share("Standard")),
        );
        self.out.real(41, 0.0);
        self.out.int(76, (pts.len() + 1) as i64);
        for p in pts.iter().copied().chain(std::iter::once(last)) {
            self.out.xyz_at(10, p, l.z);
            self.grow(p);
        }
        let (s, c) = sin_cos_deg(l.rotation);
        self.out.xyz(211, v(c, s));
        let mut meta = Self::base_meta(&l.base);
        meta.arm = true;
        self.end(if self.forms.metadata {
            meta
        } else {
            Meta::default()
        });
    }

    /// A leader's look as a block (docs/adr/0327 §6): each arm's line from where it leaves its arrowhead, its
    /// arrowheads filled (SOLIDs) or drawn, its note an MTEXT where its layout puts it; an INSERT at the origin places
    /// it, KentOS's data the leader itself.
    fn leader_block(
        &mut self,
        l: &LeaderEntity,
        laid: &kentos_geometry_core::geom::leader::LeaderLayout,
    ) -> bool {
        let record = self.handles.take();
        *self.anonymous += 1;
        let name = format!("*U{}", *self.anonymous);
        self.records.push((record, name.clone(), 0));
        self.block_begin(record, &name);
        let at = |p: &CoreVec2| v(p.x, p.y);
        let pts: Vec<CoreVec2> = l.pts.iter().map(|p| CoreVec2::new(p.x, p.y)).collect();
        let mut drawn = vec![(
            kentos_geometry_core::geom::leader::drawn_path(&pts, laid),
            laid.head.clone(),
        )];
        drawn.extend(kentos_geometry_core::geom::leader::arm_layouts(
            &crate::blocks::shape(&Entity::Leader(l.clone())),
        ));
        for (path, head) in &drawn {
            let line: Vec<Vec2> = path.iter().map(at).collect();
            for p in &line {
                self.grow(*p);
            }
            if line.len() >= 2 {
                self.block_polyline(record, &line, false);
            }
            for ring in &head.fills {
                match ring.len() {
                    3 => self.block_solid(record, [at(&ring[0]), at(&ring[1]), at(&ring[2])]),
                    4 => self.block_quad(
                        record,
                        [at(&ring[0]), at(&ring[1]), at(&ring[2]), at(&ring[3])],
                    ),
                    _ => {
                        let pts: Vec<Vec2> = ring.iter().map(at).collect();
                        if pts.len() > 2 {
                            self.block_polyline(record, &pts, true);
                        }
                    }
                }
            }
            for hl in &head.lines {
                let pts: Vec<Vec2> = hl.pts.iter().map(at).collect();
                self.block_polyline(record, &pts, hl.closed);
            }
        }
        if let (Some(text), Some(p), Some(align)) = (
            l.text.as_deref().filter(|t| !t.trim().is_empty()),
            laid.note_point,
            laid.note_align,
        ) {
            // The middle of its left or right at the note's point (MTEXT's 4 and 6).
            let attach = if align == TextAlign::MiddleRight {
                6
            } else {
                4
            };
            self.block_mtext_attached(record, at(&p), l.height, l.rotation, text, attach, l.mask);
        }
        self.block_end(record);
        self.insert_whole(&l.base, &name, &Entity::Leader(l.clone()), WHAT);
        if !l.blocks.is_empty() {
            self.report.note(
                WHAT,
                "blok içeriği kılavuzun bloğunda değil, kendi yerleştirmeleri olarak yazıldı",
                0,
            );
        }
        true
    }

    /// The block record of the standard arrow block `name` for `arrow`
    /// (docs/adr/0205 §7), written the first time: the arrowhead one long,
    /// its tip at the origin, its line along −x, its areas filled (SOLIDs, a
    /// dot a donut), its lines polylines, a blank dot a circle; BYBLOCK's
    /// colour and weight. None when a block of the drawing has the name.
    fn arrow_block(&mut self, arrow: LeaderArrow, name: &str) -> Option<u64> {
        if let Some((_, h)) = self.arrows.iter().find(|(a, _)| *a == arrow) {
            return Some(*h);
        }
        if self.names.values().any(|n| n.eq_ignore_ascii_case(name)) {
            return None;
        }
        let record = self.handles.take();
        self.records.push((record, name.to_owned(), 0));
        self.block_begin_flags(record, name, 0);
        let head = arrowhead(
            ArrowKind::of(Some(arrow.name())),
            CoreVec2::new(0.0, 0.0),
            CoreVec2::new(-1.0, 0.0),
            1.0,
        );
        let at = |p: &CoreVec2| v(p.x, p.y);
        // A dot's circle: the middle of its points' extent and half its width (exact for the head's
        // circles, whose quarter points are on its axes).
        let circle = |ring: &[CoreVec2]| {
            let (mut lo, mut hi) = (
                v(f64::INFINITY, f64::INFINITY),
                v(f64::NEG_INFINITY, f64::NEG_INFINITY),
            );
            for p in ring {
                lo = v(lo.x.min(p.x), lo.y.min(p.y));
                hi = v(hi.x.max(p.x), hi.y.max(p.y));
            }
            (
                v((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0),
                (hi.x - lo.x) / 2.0,
            )
        };
        self.pen = super::Pen {
            weight: Some(-2),
            ..super::Pen::default()
        };
        for ring in &head.fills {
            match ring.len() {
                3 => self.block_solid(record, [at(&ring[0]), at(&ring[1]), at(&ring[2])]),
                4 => self.block_quad(
                    record,
                    [at(&ring[0]), at(&ring[1]), at(&ring[2]), at(&ring[3])],
                ),
                0..=2 => {}
                // A dot: a donut as wide as its radius.
                _ => {
                    let (c, r) = circle(ring);
                    self.block_dot(record, c, r);
                }
            }
        }
        for line in &head.lines {
            if line.closed && line.pts.len() > 4 {
                let (c, r) = circle(&line.pts);
                self.block_circle(record, c, r);
            } else {
                let pts: Vec<Vec2> = line.pts.iter().map(at).collect();
                self.block_polyline(record, &pts, line.closed);
            }
        }
        self.pen = super::Pen::default();
        self.block_end(record);
        self.arrows.push((arrow, record));
        Some(record)
    }

    /// The note of the leader `leader` (its LEADER's handle) as an MTEXT.
    fn leader_note(
        &mut self,
        h: u64,
        leader: u64,
        l: &LeaderEntity,
        text: &str,
        at: Vec2,
        align: TextAlign,
    ) {
        self.head("MTEXT", &l.base, h, &[leader]);
        self.out.str(100, "AcDbMText");
        // The middle of its left or right lowered so its baseline stays; its capitals' height in Standard's Arial
        // (docs/adr/8046 §3); its own height in its KENTOS data when needed.
        let share = self.styles.share("Standard");
        let drop = crate::dxf::capitals::drop(0.5, l.height, share);
        let (fx, fy) =
            crate::dxf::capitals::lowered((at.x, at.y), crate::math::sin_cos_deg(l.rotation), drop);
        // In its leader's plane (docs/adr/9407 decision 27).
        self.out.xyz_at(10, Vec2 { x: fx, y: fy }, l.z);
        self.out
            .real(40, crate::dxf::capitals::written(l.height, share));
        self.out.real(41, 0.0);
        // The middle of its left (4) or right (6), left to right.
        self.out.int(
            71,
            if align == TextAlign::MiddleRight {
                6
            } else {
                4
            },
        );
        self.out.int(72, 1);
        mtext_chunks(self.out, &mtext_value(text));
        self.out.str(7, "Standard");
        let (s, c) = sin_cos_deg(l.rotation);
        self.out.xyz(11, v(c, s));
        if l.mask {
            // The drawing's background behind it (“use the drawing background”).
            self.out.int(90, 3);
            self.out.int(63, 256);
            self.out.real(45, 1.5);
            self.out.int(441, 0);
        }
        self.grow(at);
        self.end(Meta {
            height: crate::dxf::capitals::kept(l.height, share),
            ..Meta::default()
        });
    }
}
