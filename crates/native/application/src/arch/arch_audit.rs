//! `cad.arch.audit` v1 (read-only, docs/adr/0703): the drawing's architectural problems in one list, each with what
//! resolves it and, where a command plainly does, its call. Walls are checked level by level (walls of different
//! levels never join, docs/adr/0639): the joins' issues are `cad.walls.joins`'s; a free end that stops short of another
//! wall's body, or of another free end, is said. The other groups read the followers' stored `broken` fields, the
//! spaces' rings and the numbers. Given profiles, the ramps and the stairs are measured against them (docs/adr/0723 §4,
//! 0724 §2).
//! Since docs/adr/0732: short and overlapping walls, overlapping room separators, empty tags, the stairs' and the ramps'
//! own checks and broken kitchen runs; each finding's lasting key; the part of the drawing reported on (`within`); the
//! project's exceptions, bound to the findings as they were marked.
//! It writes nothing. The shared cases are `fixtures/commands/v1/cad.arch.audit.json`,
//! `cad.arch.audit.accessibility.json`, `cad.arch.audit.stairs.json` and `cad.arch.audit.scope.json`
//! (`scripts/fixtures/arch_audit_cases.py`, `ramp_access_cases.py`, `stair_profile_cases.py`).

use std::collections::{BTreeMap, HashSet};

use kentos_commands::{
    ARCH_AUDIT_MAX_GAP, ARCH_AUDIT_MIN_AREA, ARCH_AUDIT_MIN_LENGTH, ARCH_AUDIT_MIN_WIDTH,
    ArchAudit, ArchAuditCheck, ArchAuditExceptionView, ArchAuditFinding, ArchAuditFix, ArchAudited,
    ArchLevel, ChangesetStep, CommandResult, CommandWarning, Entity, Vec2,
};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::Vec2 as V;
use kentos_geometry_core::display::fixed;
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::geom::arch;
use kentos_geometry_core::geom::arrangement::winding;
use kentos_geometry_core::geom::bulge::{bulge_path_edges, segment_tangent};
use kentos_geometry_core::geom::intersect::{Edge, closest_on_edge, ray_edge};
use kentos_geometry_core::geom::wall::{self as wall_geom, JoinMode, Spec};
use kentos_geometry_core::geom::wall_join::{End, JOIN_TOLERANCE, WallIn, solve};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod dimensions;
mod openings;
pub use dimensions::*;
use openings::*;

/// Each group's codes, in the order its findings come (docs/adr/0703 §2).
const CODES: [(ArchAuditCheck, &[&str]); 18] = [
    (
        ArchAuditCheck::Walls,
        &[
            codes::WALL_JOIN_OVERLAP,
            codes::WALL_JOIN_CROWDED,
            codes::WALL_JOIN_ACUTE,
            codes::WALL_JOIN_UNRESOLVED,
            codes::ARCH_WALL_END_GAP,
            codes::ARCH_WALL_ENDS_APART,
            codes::ARCH_WALL_SHORT,
            codes::ARCH_WALL_OVERLAP,
            codes::ARCH_SEPARATOR_OVERLAP,
        ],
    ),
    (
        ArchAuditCheck::Openings,
        &[
            codes::ARCH_OPENING_BROKEN,
            codes::TAG_MISSING_TYPE,
            codes::ARCH_OPENING_TYPE_STALE,
        ],
    ),
    (
        ArchAuditCheck::Spaces,
        &[
            codes::ARCH_SPACE_BROKEN,
            codes::ARCH_SPACE_SMALL,
            codes::ARCH_SPACE_NARROW,
            codes::ARCH_SLAB_BROKEN,
        ],
    ),
    (ArchAuditCheck::Numbers, &[codes::TAG_DUPLICATE_NUMBER]),
    (
        ArchAuditCheck::Tags,
        &[codes::TAG_TARGET_GONE, codes::TAG_EMPTY],
    ),
    (
        ArchAuditCheck::Dimensions,
        &[
            codes::ARCH_DIMENSION_SET_BROKEN,
            codes::ARCH_DIMENSION_BROKEN,
        ],
    ),
    (ArchAuditCheck::Grids, &[codes::ARCH_GRID_LABEL_DUPLICATE]),
    (ArchAuditCheck::Columns, &[codes::ARCH_COLUMN_GRID_GONE]),
    (
        ArchAuditCheck::Viewmarks,
        &[codes::ARCH_VIEWMARK_TARGET_GONE],
    ),
    (ArchAuditCheck::Levels, &[codes::ARCH_LEVEL_MISSING]),
    (
        ArchAuditCheck::Accessibility,
        &[
            codes::RAMP_SLOPE_OVER_PROFILE,
            codes::RAMP_LONG_RUN_SLOPE,
            codes::RAMP_LANDING_SHORT,
            codes::RAMP_TURN_NARROW,
        ],
    ),
    (
        ArchAuditCheck::Stairs,
        &[
            codes::STAIR_SHORT,
            codes::STAIR_LONG,
            codes::STAIR_RISE_LEVEL,
            codes::STAIR_RISER_OVER_PROFILE,
            codes::STAIR_TREAD_SHORT,
            codes::STAIR_STEP_OVER_PROFILE,
            codes::STAIR_WIDTH_NARROW,
            codes::STAIR_LANDING_SHORT,
            codes::STAIR_WINDER_NARROW,
            codes::STAIR_RAILING_MISSING,
        ],
    ),
    (
        ArchAuditCheck::Ramps,
        &[codes::RAMP_NO_RUN, codes::RAMP_SLOPE_MISMATCH],
    ),
    (ArchAuditCheck::Casework, &[codes::ARCH_CASEWORK_BROKEN]),
    (
        ArchAuditCheck::Doors,
        &[
            codes::ARCH_DOOR_SWING_CLASH,
            codes::ARCH_DOOR_FRONT_BLOCKED,
            codes::ARCH_DOOR_CLEAR_NARROW,
            codes::ARCH_DOOR_PULL_BLOCKED,
            codes::ARCH_DOOR_PUSH_BLOCKED,
        ],
    ),
    (ArchAuditCheck::Program, &crate::program_check::CODES),
    (
        ArchAuditCheck::Fixtures,
        &[
            codes::ARCH_FIXTURE_ZONE_BLOCKED,
            codes::ARCH_FIXTURE_ZONE_DOOR,
        ],
    ),
    (ArchAuditCheck::Regulation, &crate::regulation_audit::CODES),
];

/// The codes only a profile finds (docs/adr/0723 §4, 0724 §2): an exception of one is not stale while its profile is not
/// asked.
const RAMP_PROFILE_CODES: [&str; 4] = [
    codes::RAMP_SLOPE_OVER_PROFILE,
    codes::RAMP_LONG_RUN_SLOPE,
    codes::RAMP_LANDING_SHORT,
    codes::RAMP_TURN_NARROW,
];
const STAIR_PROFILE_CODES: [&str; 7] = [
    codes::STAIR_RISER_OVER_PROFILE,
    codes::STAIR_TREAD_SHORT,
    codes::STAIR_STEP_OVER_PROFILE,
    codes::STAIR_WIDTH_NARROW,
    codes::STAIR_LANDING_SHORT,
    codes::STAIR_WINDER_NARROW,
    codes::STAIR_RAILING_MISSING,
];

/// The thresholds, checked: finite, then at least zero.
struct Limits {
    max_gap: f64,
    min_area: f64,
    min_width: f64,
    min_length: f64,
}

fn limits(input: &ArchAudit) -> Result<Limits, Stop> {
    let given = [
        (input.max_gap, "maxGap", "Boşluk eşiği", "m"),
        (input.min_area, "minArea", "Küçük mahal eşiği", "m²"),
        (input.min_width, "minWidth", "Dar mahal eşiği", "m"),
        (input.min_length, "minLength", "Kısa duvar eşiği", "m"),
        (
            input.min_clear_width,
            "minClearWidth",
            "En az net geçiş",
            "m",
        ),
    ];
    for (v, path, what, _) in given {
        if let Some(v) = v {
            checks::finite(v, what, "Sonlu bir sayı verin.", path)?;
        }
    }
    for (v, path, what, unit) in given {
        if let Some(v) = v.filter(|v| *v < 0.0) {
            return Err(Stop::failed(error(
                codes::INVALID_ARCH_AUDIT,
                format!("{what} {v} {unit}; sıfır ya da daha büyük olmalı."),
                Some(path.into()),
            )));
        }
    }
    if let Some(profile) = input.door_approach {
        for (length, key, positive) in [
            (profile.pull_depth, "pullDepth", true),
            (profile.push_depth, "pushDepth", true),
            (profile.pull_latch, "pullLatch", false),
            (profile.push_latch, "pushLatch", false),
        ] {
            if !length.is_finite() || length < 0.0 || (positive && length == 0.0) {
                return Err(Stop::failed(error(
                    codes::INVALID_ARCH_AUDIT,
                    "Kapı yaklaşım derinlikleri pozitif, kol tarafı payları sıfır veya pozitif olmalı.".into(),
                    Some(format!("doorApproach.{key}")),
                )));
            }
        }
    }
    Ok(Limits {
        max_gap: input.max_gap.unwrap_or(ARCH_AUDIT_MAX_GAP),
        min_area: input.min_area.unwrap_or(ARCH_AUDIT_MIN_AREA),
        min_width: input.min_width.unwrap_or(ARCH_AUDIT_MIN_WIDTH),
        min_length: input.min_length.unwrap_or(ARCH_AUDIT_MIN_LENGTH),
    })
}

fn wire(p: V) -> Vec2 {
    Vec2 { x: p.x, y: p.y }
}

fn core(p: Vec2) -> V {
    V::new(p.x, p.y)
}

/// The first sentence of a follower's words (with its full stop), and the rest.
fn split(words: &str) -> (String, String) {
    match words.split_once(". ") {
        Some((what, rest)) => (format!("{what}."), rest.to_owned()),
        None => (words.to_owned(), String::new()),
    }
}

/// A fix: its words and its call.
impl Audit<'_> {
    /// A slab bound to its walls or its space that its source no longer gives (docs/adr/0771 §4): its last outline
    /// kept; Düzelt detaches it (Ayır), keeping that outline its own.
    fn bound_slabs(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Slab(s) = e else { continue };
            let Some(why) = s.slab.bound.as_ref().and_then(|b| b.broken) else {
                continue;
            };
            let uid = self.uid_of(e);
            let fix = (!self.locked(e)).then(|| {
                fix(
                    "Ayır: son sınırı bağımsız kontur yap",
                    "cad.slabs.edit",
                    json!({"uids": [uid], "operation": {"kind": "detach"}}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Spaces,
                codes::ARCH_SLAB_BROKEN,
                // A covering bound to its room says so (docs/adr/8070 §10).
                format!(
                    "{}: {}",
                    if s.slab.covering.is_some() { "Kaplama" } else { s.slab.role.label() },
                    why.words()
                ),
                "Kaynağa bağla ile döşemeyi yeniden bağlayın ya da Ayır ile son sınırını bağımsız kontur yapın.",
                vec![uid],
                space_point(&s.slab.parts),
                fix,
            ));
        }
        out
    }
}

fn fix(label: impl Into<String>, command: &str, input: serde_json::Value) -> ArchAuditFix {
    ArchAuditFix {
        label: label.into(),
        step: ChangesetStep {
            command: command.into(),
            version: None,
            input,
            name: None,
        },
    }
}

fn finding(
    check: ArchAuditCheck,
    code: &str,
    message: String,
    repair: impl Into<String>,
    uids: Vec<String>,
    at: V,
    fix: Option<ArchAuditFix>,
) -> ArchAuditFinding {
    ArchAuditFinding {
        key: format!("{code}:{}", uids.join(",")),
        check,
        code: code.into(),
        message,
        repair: repair.into(),
        uids,
        at: wire(at),
        outline: Vec::new(),
        fix,
        exception: false,
        lapsed: false,
        note: None,
        nature: None,
        rule: None,
        state: None,
    }
}

/// The digest an exception binds a finding by (docs/adr/0732 §3): the SHA-256 of the canonical JSON of its code, its
/// objects, its words and its place, its first eight bytes in lowercase hexadecimal.
pub fn finding_digest(f: &ArchAuditFinding) -> String {
    let value = json!({"at": {"x": f.at.x, "y": f.at.y}, "code": f.code, "message": f.message, "uids": f.uids});
    let text = kentos_commands::canonical::canonical_json(&value);
    Sha256::digest(text.as_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A path's length: its edges', an arc's along it.
fn path_length(pts: &[V], bulges: Option<&[f64]>, closed: bool) -> f64 {
    bulge_path_edges(pts, bulges, closed)
        .iter()
        .map(|e| match *e {
            Edge::Seg { a, b } => kentos_num::hypot(b.x - a.x, b.y - a.y),
            Edge::Arc { r, sweep, .. } => r * sweep.abs(),
        })
        .sum()
}

/// Two straight runs laid along each other (docs/adr/0732 §4): how long they overlap along the first, where the
/// overlap's middle is on it, and how far apart they lie across it; none when they are not parallel within a degree.
fn along_each_other(a: [V; 2], b: [V; 2]) -> Option<(f64, V, f64)> {
    let (dx, dy) = (a[1].x - a[0].x, a[1].y - a[0].y);
    let (ex, ey) = (b[1].x - b[0].x, b[1].y - b[0].y);
    let (la, lb) = (kentos_num::hypot(dx, dy), kentos_num::hypot(ex, ey));
    if la <= 1e-12 || lb <= 1e-12 || (dx * ey - dy * ex).abs() > 1f64.to_radians().sin() * la * lb {
        return None;
    }
    let (ux, uy) = (dx / la, dy / la);
    let along = |p: V| (p.x - a[0].x) * ux + (p.y - a[0].y) * uy;
    let across = |p: V| ((p.y - a[0].y) * ux - (p.x - a[0].x) * uy).abs();
    let (t0, t1) = (along(b[0]), along(b[1]));
    let (lo, hi) = (t0.min(t1).max(0.0), t0.max(t1).min(la));
    let length = hi - lo;
    let mid = (lo + hi) / 2.0;
    Some((
        length,
        V::new(a[0].x + ux * mid, a[0].y + uy * mid),
        (across(b[0]) + across(b[1])) / 2.0,
    ))
}

struct Audit<'a> {
    doc: &'a Document,
}

impl Audit<'_> {
    fn uid(&self, slot: Slot) -> String {
        self.doc
            .uid(slot)
            .map(|u| u.to_string())
            .unwrap_or_default()
    }

    fn uid_of(&self, e: &Entity) -> String {
        self.uid(Slot(e.base().id))
    }

    fn locked(&self, e: &Entity) -> bool {
        self.doc.layers().is_locked(&e.base().layer_id)
    }
}

// ── Walls ───────────────────────────────────────────────────────────────────────────────────────────────────────

/// A wall as the joins solve it: its slot, path and body.
struct WallAt<'a> {
    entity: &'a Entity,
    pts: Vec<V>,
    bulges: Option<Vec<f64>>,
    spec: Spec,
    level: Option<String>,
}

/// A wall's body outline: its two faces, an open wall's ends capped square (none when it cannot be drawn).
struct Body {
    edges: Vec<Edge>,
    /// A closed wall's two face rings (the body between them); an open wall's one ring.
    rings: Vec<Vec<Edge>>,
}

fn reversed(e: &Edge) -> Edge {
    match *e {
        Edge::Seg { a, b } => Edge::Seg { a: b, b: a },
        Edge::Arc { c, r, a0, sweep } => Edge::Arc {
            c,
            r,
            a0: a0 + sweep,
            sweep: -sweep,
        },
    }
}

fn body_of(w: &WallAt<'_>) -> Option<Body> {
    let lines = wall_geom::lines(&w.pts, w.bulges.as_deref(), &w.spec).ok()?;
    let (left, right) = (lines.first()?, lines.last()?);
    let bulges = |l: &wall_geom::Line| (!l.bulges.is_empty()).then(|| l.bulges.clone());
    let l_edges = bulge_path_edges(&left.pts, bulges(left).as_deref(), w.spec.closed);
    let r_edges = bulge_path_edges(&right.pts, bulges(right).as_deref(), w.spec.closed);
    if w.spec.closed {
        let edges = l_edges.iter().chain(&r_edges).copied().collect();
        return Some(Body {
            edges,
            rings: vec![l_edges, r_edges],
        });
    }
    let (l0, l1) = (*left.pts.first()?, *left.pts.last()?);
    let (r0, r1) = (*right.pts.first()?, *right.pts.last()?);
    let mut ring = l_edges;
    ring.push(Edge::Seg { a: l1, b: r1 });
    ring.extend(r_edges.iter().rev().map(reversed));
    ring.push(Edge::Seg { a: r0, b: l0 });
    Some(Body {
        edges: ring.clone(),
        rings: vec![ring],
    })
}

impl Body {
    /// Whether `p` is inside or on it (within the joins' tolerance of its outline).
    fn holds(&self, p: V) -> bool {
        if self
            .edges
            .iter()
            .any(|e| closest_on_edge(e, p).d <= JOIN_TOLERANCE)
        {
            return true;
        }
        let inside = |ring: &[Edge]| winding(ring, p).abs() > std::f64::consts::PI;
        match self.rings.as_slice() {
            [a, b] => inside(a) != inside(b),
            [a] => inside(a),
            _ => false,
        }
    }

    /// The nearest distance along a ray from `p` along the unit `dir` to its outline.
    fn hit(&self, p: V, dir: V) -> Option<f64> {
        self.edges
            .iter()
            .flat_map(|e| ray_edge(p, dir, e, 0.0))
            .filter(|t| *t > 0.0)
            .min_by(f64::total_cmp)
    }
}

/// A wall end: its wall, which end, where, its direction out of the wall.
#[derive(Clone, Copy)]
struct EndAt {
    wall: usize,
    end: End,
    at: V,
    out: V,
}

fn ends_of(walls: &[WallAt<'_>]) -> Vec<EndAt> {
    let mut out = Vec::new();
    for (i, w) in walls.iter().enumerate() {
        let n = w.pts.len();
        if w.spec.closed || n < 2 {
            continue;
        }
        let b = |k: usize| {
            w.bulges
                .as_ref()
                .and_then(|bs| bs.get(k).copied())
                .unwrap_or(0.0)
        };
        let start = segment_tangent(w.pts[0], w.pts[1], b(0), false);
        let end = segment_tangent(w.pts[n - 2], w.pts[n - 1], b(n - 2), true);
        out.push(EndAt {
            wall: i,
            end: End::Start,
            at: w.pts[0],
            out: V::new(-start.x, -start.y),
        });
        out.push(EndAt {
            wall: i,
            end: End::End,
            at: w.pts[n - 1],
            out: end,
        });
    }
    out
}

fn end_words(end: End) -> (&'static str, &'static str) {
    match end {
        End::Start => ("Başlangıç", "başlangıç"),
        End::End => ("Bitiş", "bitiş"),
    }
}

fn mode_label(m: JoinMode) -> &'static str {
    kentos_formats::walls::join_back(m).label()
}

impl Audit<'_> {
    fn walls(&self, limits: &Limits) -> Vec<ArchAuditFinding> {
        let walls: Vec<WallAt<'_>> = self
            .doc
            .entities()
            .filter_map(|e| {
                let Entity::Wall(w) = e else { return None };
                let Shape::Wall { pts, bulges, wall } = crate::geometry::shape(e) else {
                    return None;
                };
                Some(WallAt {
                    entity: e,
                    pts,
                    bulges,
                    spec: *wall,
                    level: w.wall.arch.level.clone(),
                })
            })
            .collect();
        let ins: Vec<WallIn<'_>> = walls
            .iter()
            .map(|w| WallIn {
                pts: &w.pts,
                bulges: w.bulges.as_deref(),
                spec: &w.spec,
            })
            .collect();
        let solved = solve(&ins, Some(&[]));
        let uid = |k: usize| self.uid_of(walls[k].entity);
        let mut out = Vec::new();
        for issue in &solved.issues {
            let (what, repair) = issue.code.message();
            let fix = issue.fix.and_then(|f| {
                let w = &walls[f.wall];
                if self.locked(w.entity) {
                    return None;
                }
                let (word, _) = end_words(f.end);
                let key = match f.end {
                    End::Start => "start",
                    End::End => "end",
                };
                let mode = kentos_formats::walls::join_back(f.mode);
                Some(fix(
                    format!("{word} ucunu {} yap", mode_label(f.mode)),
                    "cad.walls.edit",
                    json!({"uids": [uid(f.wall)], "operation": {"kind": "joins", key: mode}}),
                ))
            });
            out.push(finding(
                ArchAuditCheck::Walls,
                issue.code.code(),
                what.into(),
                repair,
                issue.walls.iter().map(|&k| uid(k)).collect(),
                issue.at,
                fix,
            ));
        }
        let joined: HashSet<(usize, bool)> = solved
            .joints
            .iter()
            .flat_map(|j| j.members.iter())
            .filter_map(|m| m.end.map(|e| (m.wall, e == End::Start)))
            .collect();
        let bodies: Vec<Option<Body>> = walls.iter().map(body_of).collect();
        let ends = ends_of(&walls);
        let same_level = |a: usize, b: usize| walls[a].level == walls[b].level;
        let free: Vec<EndAt> = ends
            .iter()
            .copied()
            .filter(|e| {
                let w = &walls[e.wall];
                let k = usize::from(e.end == End::End);
                w.spec.joins[k] != JoinMode::None
                    && !joined.contains(&(e.wall, e.end == End::Start))
                    && !ends.iter().any(|o| {
                        (o.wall, o.end) != (e.wall, e.end)
                            && same_level(o.wall, e.wall)
                            && kentos_num::hypot(o.at.x - e.at.x, o.at.y - e.at.y) <= JOIN_TOLERANCE
                    })
                    && !bodies.iter().enumerate().any(|(j, b)| {
                        j != e.wall
                            && same_level(j, e.wall)
                            && b.as_ref().is_some_and(|b| b.holds(e.at))
                    })
            })
            .collect();
        let mut gapped = HashSet::new();
        for e in &free {
            let best = bodies
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != e.wall && same_level(*j, e.wall))
                .filter_map(|(j, b)| b.as_ref()?.hit(e.at, e.out).map(|t| (t, j)))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((gap, j)) = best.filter(|(gap, _)| *gap <= limits.max_gap) else {
                continue;
            };
            gapped.insert((e.wall, e.end == End::Start));
            let other = &walls[j];
            let crosses = bulge_path_edges(&other.pts, other.bulges.as_deref(), other.spec.closed)
                .iter()
                .any(|edge| !ray_edge(e.at, e.out, edge, 0.0).is_empty());
            let (word, lower) = end_words(e.end);
            let key = match e.end {
                End::Start => "start",
                End::End => "end",
            };
            let fix = (crosses && !self.locked(walls[e.wall].entity)).then(|| {
                fix(
                    format!("{word} ucunu öbür duvara uzat"),
                    "cad.walls.edit",
                    json!({"uids": [uid(e.wall)], "operation": {"kind": "extend", "to": uid(j), "end": key}}),
                )
            });
            let mut f = finding(
                ArchAuditCheck::Walls,
                codes::ARCH_WALL_END_GAP,
                format!(
                    "Duvarın {lower} ucuyla öbür duvar arasında {gap:.3} m boşluk var; birleşmiyor."
                ),
                "Ucu öbür duvara uzatın; mahal ancak duvarlar birleşince kapanır.",
                vec![uid(e.wall), uid(j)],
                e.at,
                fix,
            );
            // The end in its key: a wall's two ends may each stop short of one other wall (docs/adr/0732 §1).
            f.key.push(':');
            f.key.push_str(key);
            out.push(f);
        }
        let rest: Vec<&EndAt> = free
            .iter()
            .filter(|e| !gapped.contains(&(e.wall, e.end == End::Start)))
            .collect();
        for (a, p) in rest.iter().enumerate() {
            for q in &rest[a + 1..] {
                if !same_level(p.wall, q.wall) {
                    continue;
                }
                let dist = kentos_num::hypot(q.at.x - p.at.x, q.at.y - p.at.y);
                if !(dist > JOIN_TOLERANCE && dist <= limits.max_gap) {
                    continue;
                }
                let mid = V::new((p.at.x + q.at.x) / 2.0, (p.at.y + q.at.y) / 2.0);
                let (message, uids) = if p.wall == q.wall {
                    (
                        format!(
                            "Duvarın iki ucu arasında {dist:.3} m boşluk var; duvar kapanmıyor."
                        ),
                        vec![uid(p.wall)],
                    )
                } else {
                    let (x, y) = (p.wall.min(q.wall), p.wall.max(q.wall));
                    (
                        format!("İki duvarın uçları arasında {dist:.3} m boşluk var; birleşmiyor."),
                        vec![uid(x), uid(y)],
                    )
                };
                out.push(finding(
                    ArchAuditCheck::Walls,
                    codes::ARCH_WALL_ENDS_APART,
                    message,
                    "Bir ucu tutamaçla öbür uca taşıyın (Uç kenetiyle); uçlar buluşunca duvarlar birleşir.",
                    uids,
                    mid,
                    None,
                ));
            }
        }
        out.extend(self.short_walls(&walls, limits));
        out.extend(self.overlapping_walls(&walls));
        out
    }

    /// The walls' openings' hosts, by the walls' persistent ids.
    fn hosts(&self) -> HashSet<String> {
        self.doc
            .entities()
            .filter_map(|e| match e {
                Entity::Opening(o) => Some(o.opening.host.clone()),
                _ => None,
            })
            .collect()
    }

    /// Leftover pieces (docs/adr/0732 §4): open walls shorter than the least length, each removed by its fix unless it
    /// holds an opening or is locked.
    fn short_walls(&self, walls: &[WallAt<'_>], limits: &Limits) -> Vec<ArchAuditFinding> {
        let hosts = self.hosts();
        let mut out = Vec::new();
        for w in walls {
            if w.spec.closed || w.pts.len() < 2 {
                continue;
            }
            let length = path_length(&w.pts, w.bulges.as_deref(), false);
            if length >= limits.min_length {
                continue;
            }
            let uid = self.uid_of(w.entity);
            let (a, b) = (w.pts[0], w.pts[w.pts.len() - 1]);
            let fix = (!self.locked(w.entity) && !hosts.contains(&uid)).then(|| {
                fix(
                    "Kısa duvar parçasını sil",
                    "cad.entities.delete",
                    json!({"uids": [uid.clone()]}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Walls,
                codes::ARCH_WALL_SHORT,
                format!("Duvar {length:.3} m; çok kısa bir parça."),
                "Artık bir parçaysa silin; bilerek kısaysa istisna yapın.",
                vec![uid],
                V::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0),
                fix,
            ));
        }
        out
    }

    /// Straight walls of one level drawn over each other along their length (docs/adr/0732 §4): parallel within a
    /// degree, nearer across than their half thicknesses together and overlapping along for more than the thicker one
    /// (a join's corner is not). Said once a pair, where they overlap longest; a copy of the other (its path the same
    /// way round, or the other way round when centred) is removed by its fix, the later one unless it holds an opening.
    fn overlapping_walls(&self, walls: &[WallAt<'_>]) -> Vec<ArchAuditFinding> {
        let runs: Vec<Option<Vec<[V; 2]>>> = walls.iter().map(center_runs).collect();
        let hosts = self.hosts();
        let mut out = Vec::new();
        for i in 0..walls.len() {
            for j in i + 1..walls.len() {
                let (Some(ra), Some(rb)) = (&runs[i], &runs[j]) else {
                    continue;
                };
                if walls[i].level != walls[j].level {
                    continue;
                }
                let (ta, tb) = (walls[i].spec.width, walls[j].spec.width);
                let best = ra
                    .iter()
                    .flat_map(|a| rb.iter().filter_map(move |b| along_each_other(*a, *b)))
                    .filter(|(length, _, across)| {
                        *length > ta.max(tb) + JOIN_TOLERANCE
                            && *across < (ta + tb) / 2.0 - JOIN_TOLERANCE
                    })
                    .max_by(|x, y| x.0.total_cmp(&y.0));
                let Some((length, at, _)) = best else {
                    continue;
                };
                let (ua, ub) = (self.uid_of(walls[i].entity), self.uid_of(walls[j].entity));
                let fix = same_wall(walls[i].entity, walls[j].entity)
                    .then(|| {
                        [(j, &ub), (i, &ua)]
                            .into_iter()
                            .find(|(k, u)| !self.locked(walls[*k].entity) && !hosts.contains(*u))
                            .map(|(_, u)| {
                                fix(
                                    "Yinelenen duvarı sil",
                                    "cad.entities.delete",
                                    json!({"uids": [u]}),
                                )
                            })
                    })
                    .flatten();
                out.push(finding(
                    ArchAuditCheck::Walls,
                    codes::ARCH_WALL_OVERLAP,
                    format!("İki duvar {length:.3} m boyunca üst üste çizilmiş."),
                    "Fazla duvarı silin ya da kısaltın; mahal sınırında biri yok sayılabilir.",
                    vec![ua, ub],
                    at,
                    fix,
                ));
            }
        }
        out
    }

    /// Room separators of one level over each other on one line (docs/adr/0732 §4): straight edges within a millimetre
    /// across, overlapping for more than a millimetre.
    /// A copy of the other (the same points, either way round) is removed by its fix, the later one.
    fn separators(&self) -> Vec<ArchAuditFinding> {
        let seps: Vec<(&Entity, &kentos_commands::PathEntity)> = self
            .doc
            .entities()
            .filter_map(|e| match e {
                Entity::Polyline(p) if p.space_separator.is_some() => Some((e, p)),
                _ => None,
            })
            .collect();
        let edges: Vec<Vec<[V; 2]>> = seps.iter().map(|(_, p)| straight_edges(p)).collect();
        let level = |p: &kentos_commands::PathEntity| {
            p.space_separator.as_ref().and_then(|a| a.level.clone())
        };
        let mut out = Vec::new();
        for i in 0..seps.len() {
            for j in i + 1..seps.len() {
                if level(seps[i].1) != level(seps[j].1) {
                    continue;
                }
                let best = edges[i]
                    .iter()
                    .flat_map(|a| {
                        edges[j]
                            .iter()
                            .filter_map(move |b| along_each_other(*a, *b))
                    })
                    .filter(|(length, _, across)| *length > 1e-3 && *across <= 1e-3)
                    .max_by(|x, y| x.0.total_cmp(&y.0));
                let Some((length, at, _)) = best else {
                    continue;
                };
                let (ua, ub) = (self.uid_of(seps[i].0), self.uid_of(seps[j].0));
                let twin = same_points(&seps[i].1.pts, &seps[j].1.pts);
                let fix = (twin && !self.locked(seps[j].0)).then(|| {
                    fix(
                        "Yinelenen ayırıcıyı sil",
                        "cad.entities.delete",
                        json!({"uids": [ub.clone()]}),
                    )
                });
                out.push(finding(
                    ArchAuditCheck::Walls,
                    codes::ARCH_SEPARATOR_OVERLAP,
                    format!("İki mahal ayırıcı {length:.3} m boyunca üst üste."),
                    "Fazla ayırıcıyı silin; mahal sınırını bir ayırıcı çizer.",
                    vec![ua, ub],
                    at,
                    fix,
                ));
            }
        }
        out
    }
}

/// A straight wall's body's middle line, run by run: the middle of its faces (none when an edge is an arc or it cannot
/// be drawn).
fn center_runs(w: &WallAt<'_>) -> Option<Vec<[V; 2]>> {
    if w.bulges
        .as_ref()
        .is_some_and(|b| b.iter().any(|x| *x != 0.0))
    {
        return None;
    }
    let lines = wall_geom::lines(&w.pts, None, &w.spec).ok()?;
    let (left, right) = (lines.first()?, lines.last()?);
    if left.pts.len() != right.pts.len() || left.pts.len() < 2 {
        return None;
    }
    let mid: Vec<V> = left
        .pts
        .iter()
        .zip(&right.pts)
        .map(|(l, r)| V::new((l.x + r.x) / 2.0, (l.y + r.y) / 2.0))
        .collect();
    let mut runs: Vec<[V; 2]> = mid.windows(2).map(|p| [p[0], p[1]]).collect();
    if w.spec.closed && mid.len() > 2 {
        runs.push([mid[mid.len() - 1], mid[0]]);
    }
    Some(runs)
}

/// A path's straight edges (an arc's left out), its closing one too when closed.
fn straight_edges(p: &kentos_commands::PathEntity) -> Vec<[V; 2]> {
    let n = p.pts.len();
    let bulge = |k: usize| {
        p.bulges
            .as_ref()
            .and_then(|b| b.get(k).copied())
            .unwrap_or(0.0)
    };
    let count = if p.closed && n > 2 {
        n
    } else {
        n.saturating_sub(1)
    };
    (0..count)
        .filter(|&k| bulge(k) == 0.0)
        .map(|k| [core(p.pts[k]), core(p.pts[(k + 1) % n])])
        .collect()
}

/// Whether two point lists are the same, either way round.
fn same_points(a: &[Vec2], b: &[Vec2]) -> bool {
    a.len() == b.len()
        && (a.iter().zip(b).all(|(p, q)| p == q)
            || a.iter().zip(b.iter().rev()).all(|(p, q)| p == q))
}

/// Whether wall `b` is a copy of wall `a`: the same path the same way round with the same width, justification,
/// offset and closing, or the other way round when both are centred on their paths.
fn same_wall(a: &Entity, b: &Entity) -> bool {
    let (Entity::Wall(a), Entity::Wall(b)) = (a, b) else {
        return false;
    };
    let (a, b) = (&a.wall, &b.wall);
    let straight = |w: &kentos_commands::WallFields| {
        w.bulges
            .as_ref()
            .is_none_or(|x| x.iter().all(|v| *v == 0.0))
    };
    if !(straight(a)
        && straight(b)
        && a.width == b.width
        && a.closed == b.closed
        && a.pts.len() == b.pts.len())
    {
        return false;
    }
    let forward = a.justify == b.justify
        && a.offset == b.offset
        && a.pts.iter().zip(&b.pts).all(|(p, q)| p == q);
    let centred = |w: &kentos_commands::WallFields| {
        w.justify == kentos_commands::WallJustify::Center && w.offset == 0.0
    };
    let backward =
        centred(a) && centred(b) && a.pts.iter().zip(b.pts.iter().rev()).all(|(p, q)| p == q);
    forward || backward
}
