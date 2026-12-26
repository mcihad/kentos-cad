//! The architectural adapter (docs/adr/0770 §4): the constraints that name a wall's line or an opening's jamb, read
//! from the drawing as the core's linear problem (`ops::arch_bonds`), solved, and written back as Kaydır writes (each
//! shifted edge moved square to itself by `ops::wall_shift`, the walls joined to it following, the openings of moved
//! walls read back from their jambs) and openings slid along their walls. `constraint_solve::solve_set` runs it beside
//! the general solver, which never sees these constraints; every command that solves goes through there.
//!
//! Edge bonds (docs/adr/2580) go through it too: a boundary edge is a line whose shift Paralel kaydır writes
//! (`edge_bonds`), and the straight segment it keeps its distance from a line that only holds, unless the same edge is
//! the boundary of another bond (a chain: then it is that boundary's shift).
//!
//! A straight grid's line (docs/adr/8049 §2) is a line as a wall's is: moved square to itself, the grid's points
//! shifted along its left normal; the columns on it follow in the step (docs/adr/0343 §3). A column's side (§3) is too:
//! a free column moves square to it (one shift for its two opposite sides); a column tied to two grids moves with the
//! grid parallel to that side, so the side is that grid's shift, and the column is settled on its grids again here.
//!
//! The shared cases are `fixtures/commands/v1/cad.constraints.edit.arch.json` (`scripts/fixtures/arch_bond_cases.py`)
//! and, for edge bonds, `cad.shapes.edit.bond.json` (`scripts/fixtures/edge_bond_cases.py`).

use std::collections::{BTreeMap, HashMap};

use kentos_commands::{
    CadElement, ConstraintRule, ConstraintSet, ElementRef, Entity, EntityId, JambEnd,
    OpeningEntity, SubPlace, WallEntity, WallLine,
};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::Vec2 as P;
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::geom::opening;
use kentos_geometry_core::geom::wall::Spec;
use kentos_geometry_core::geom::wall_join::WallIn;
use kentos_geometry_core::ops::arch_bonds::{
    self as core, Bond, Item, Jamb, Line, LineKind, Outcome, Round, Why,
};
use kentos_geometry_core::ops::wall_shift;

use crate::constraint_solve::Held;
use crate::geometry::shape;

/// A bond that held within this after its shifts were written, metres.
pub const SETTLED: f64 = 1e-6;

fn kind(line: WallLine) -> LineKind {
    match line {
        WallLine::LeftFace => LineKind::LeftFace,
        WallLine::RightFace => LineKind::RightFace,
        WallLine::Axis => LineKind::Axis,
        WallLine::LeftCore => LineKind::LeftCore,
        WallLine::RightCore => LineKind::RightCore,
    }
}

fn slot_of(doc: &Document, uid: EntityId) -> Option<Slot> {
    doc.slot_of(Uuid::from_bytes(uid.0))
}

/// The drawing as the adapter reads it: the document with the walls, openings and boundary edges' objects (areas and
/// paths, docs/adr/2580) it has moved so far.
pub(crate) struct View<'a> {
    doc: &'a Document,
    walls: HashMap<Slot, WallEntity>,
    openings: HashMap<Slot, OpeningEntity>,
    shapes: HashMap<Slot, Entity>,
}

/// A wall's path and fields as the core reads them.
struct CoreWall {
    pts: Vec<P>,
    bulges: Option<Vec<f64>>,
    spec: Spec,
}

impl CoreWall {
    fn of(w: &WallEntity) -> Option<CoreWall> {
        match crate::walls::core_shape(w) {
            Shape::Wall { pts, bulges, wall } => Some(CoreWall {
                pts,
                bulges,
                spec: *wall,
            }),
            _ => None,
        }
    }

    fn input(&self) -> WallIn<'_> {
        WallIn {
            pts: &self.pts,
            bulges: self.bulges.as_deref(),
            spec: &self.spec,
        }
    }

    /// Straight edge `k`'s two points.
    fn edge(&self, k: usize) -> Option<(P, P)> {
        let w = self.input();
        if k >= wall_shift::edge_count(&w)
            || self
                .bulges
                .as_ref()
                .and_then(|b| b.get(k))
                .copied()
                .unwrap_or(0.0)
                != 0.0
        {
            return None;
        }
        let (a, b) = (self.pts[k], self.pts[(k + 1) % self.pts.len()]);
        (kentos_num::hypot(b.x - a.x, b.y - a.y) > 0.0).then_some((a, b))
    }

    /// Arc edge `k`'s circle (docs/adr/8049 §4).
    fn arc(&self, k: usize) -> Option<kentos_geometry_core::geom::bulge::BulgeArc> {
        let w = self.input();
        if k >= wall_shift::edge_count(&w) {
            return None;
        }
        let bulge = self
            .bulges
            .as_ref()
            .and_then(|b| b.get(k))
            .copied()
            .unwrap_or(0.0);
        let (a, b) = (self.pts[k], self.pts[(k + 1) % self.pts.len()]);
        kentos_geometry_core::geom::bulge::bulge_arc(a, b, bulge)
    }
}

fn unit(a: P, b: P) -> P {
    let l = kentos_num::hypot(b.x - a.x, b.y - a.y);
    P::new((b.x - a.x) / l, (b.y - a.y) / l)
}

/// A straight grid's start and direction; none for an arc grid or one of no length.
fn grid_line(g: &kentos_commands::GridFields) -> Option<(P, P)> {
    if !kentos_domain::constraints::straight_grid(g) {
        return None;
    }
    let (a, b) = (
        P::new(g.pts[0].x, g.pts[0].y),
        P::new(g.pts[1].x, g.pts[1].y),
    );
    (kentos_num::hypot(b.x - a.x, b.y - a.y) > 0.0).then(|| (a, unit(a, b)))
}

impl<'a> View<'a> {
    pub(crate) fn new(doc: &'a Document) -> View<'a> {
        View {
            doc,
            walls: HashMap::new(),
            openings: HashMap::new(),
            shapes: HashMap::new(),
        }
    }

    /// An object as the adapter has it so far: moved by an edge bond, else the document's.
    fn entity(&self, slot: Slot) -> Option<Entity> {
        match self.shapes.get(&slot) {
            Some(e) => Some(e.clone()),
            None => self.doc.get(slot).cloned(),
        }
    }

    fn wall(&self, slot: Slot) -> Option<WallEntity> {
        if let Some(w) = self.walls.get(&slot) {
            return Some(w.clone());
        }
        match self.doc.get(slot)? {
            Entity::Wall(w) => Some(w.clone()),
            _ => None,
        }
    }

    fn opening(&self, slot: Slot) -> Option<OpeningEntity> {
        if let Some(o) = self.openings.get(&slot) {
            return Some(o.clone());
        }
        match self.doc.get(slot)? {
            Entity::Opening(o) => Some(o.clone()),
            _ => None,
        }
    }

    /// A wall's line on an arc edge (docs/adr/8049 §4): a point on it (its start's radius), its way there, and its
    /// circle (the edge's, its radius moved by the line's offset to the arc's left).
    fn round(&self, uid: EntityId, edge: u32, line: WallLine) -> Option<(P, P, Round)> {
        let w = CoreWall::of(&self.wall(slot_of(self.doc, uid)?)?)?;
        let arc = w.arc(edge as usize)?;
        let turn = if arc.sweep > 0.0 { 1.0 } else { -1.0 };
        let r = arc.r - turn * core::line_offset(&w.spec, kind(line));
        if r <= 0.0 {
            return None;
        }
        let a = w.pts[edge as usize];
        let d = P::new(a.x - arc.c.x, a.y - arc.c.y);
        let l = kentos_num::hypot(d.x, d.y);
        let at = P::new(arc.c.x + d.x / l * r, arc.c.y + d.y / l * r);
        Some((
            at,
            P::new(-d.y / l * turn, d.x / l * turn),
            Round { c: arc.c, r, turn },
        ))
    }

    /// A wall's line: its edge's two points moved to the line, and the edge's direction.
    fn line(&self, uid: EntityId, edge: u32, line: WallLine) -> Option<(P, P)> {
        let w = CoreWall::of(&self.wall(slot_of(self.doc, uid)?)?)?;
        let (a, b) = w.edge(edge as usize)?;
        let u = unit(a, b);
        let o = core::line_offset(&w.spec, kind(line));
        Some((P::new(a.x - u.y * o, a.y + u.x * o), u))
    }

    /// A straight grid's line (docs/adr/8049 §2): its start and direction, as the view has it.
    fn grid(&self, uid: EntityId) -> Option<(P, P)> {
        match self.entity(slot_of(self.doc, uid)?)? {
            Entity::Grid(g) => grid_line(&g.grid),
            _ => None,
        }
    }

    /// A column's side (docs/adr/8049 §3): a point on it and the direction whose left normal its shift moves it along,
    /// and its shift: the column's own across its sides `side % 2` (the first side's direction for 0 and 2, the second's
    /// for 1 and 3), or for a column tied to grids the shift of its grid parallel to the side (its direction then the
    /// grid's way round), or its own (held) when neither grid is.
    fn column_side(&self, uid: EntityId, side: u32) -> Option<(P, P, Var)> {
        let slot = slot_of(self.doc, uid)?;
        let e = self.entity(slot)?;
        let Entity::Column(c) = &e else { return None };
        let Shape::Column { at, column } = shape(&e) else {
            return None;
        };
        let sides = kentos_geometry_core::ops::column_shift::sides(
            &kentos_geometry_core::ops::column_shift::ColumnIn {
                at,
                spec: &column,
                level: None,
            },
        );
        let k = side as usize;
        let (a, b) = *sides.get(k)?;
        let (a0, b0) = sides[k % 2];
        if kentos_num::hypot(b0.x - a0.x, b0.y - a0.y) <= 0.0
            || kentos_num::hypot(b.x - a.x, b.y - a.y) <= 0.0
        {
            return None;
        }
        let dir = unit(a0, b0);
        if let Some([g0, g1]) = c.column.grids.as_deref() {
            for g in [g0, g1] {
                let Some(gs) = Uuid::parse_str(g).ok().and_then(|u| self.doc.slot_of(u)) else {
                    continue;
                };
                let Some((_, gd)) = self.entity(gs).and_then(|e| match e {
                    Entity::Grid(g) => grid_line(&g.grid),
                    _ => None,
                }) else {
                    continue;
                };
                if (dir.x * gd.y - dir.y * gd.x).abs() <= core::PARALLEL {
                    let same = dir.x * gd.x + dir.y * gd.y > 0.0;
                    let d = if same { dir } else { P::new(-dir.x, -dir.y) };
                    return Some((a, d, Var::Grid(gs)));
                }
            }
        }
        Some((a, dir, Var::Column(slot, side % 2)))
    }

    /// An opening's jamb: the middle of its jamb line, the direction of its wall's edge there, its wall and that
    /// edge. None when its wall is gone, its interval falls off the wall or the edge is an arc.
    fn jamb(&self, uid: EntityId, end: JambEnd) -> Option<(P, P, Slot, usize)> {
        let o = self.opening(slot_of(self.doc, uid)?)?;
        let host = self.doc.slot_of(Uuid::parse_str(&o.opening.host).ok()?)?;
        let w = CoreWall::of(&self.wall(host)?)?;
        let path = opening::wall_path(&w.pts, w.bulges.as_deref(), w.spec.closed)?;
        let (s0, s1) = kentos_domain::opening_follow::span(&o.opening);
        let k = opening::edge_of(&path, s0, s1)?;
        let (a, b) = w.edge(k)?;
        let c = opening::jambs(&path, &w.spec, s0, s1)?;
        let at = match end {
            JambEnd::Start => P::new((c[0].x + c[1].x) / 2.0, (c[0].y + c[1].y) / 2.0),
            JambEnd::End => P::new((c[2].x + c[3].x) / 2.0, (c[2].y + c[3].y) / 2.0),
        };
        Some((at, unit(a, b), host, k))
    }
}

/// One shift of the problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Var {
    Edge(Slot, usize),
    Opening(Slot),
    /// A boundary edge (docs/adr/2580): its object, part, ring and edge.
    Boundary(Slot, u32, u32, u32),
    /// A straight segment an edge bond keeps its distance from, not the boundary of another bond: always held.
    Segment(Slot, u32, u32, u32),
    /// A straight grid's line (docs/adr/8049 §2).
    Grid(Slot),
    /// A column's shift across its sides 0 and 2 (`0`) or 1 and 3 (`1`) (docs/adr/8049 §3).
    Column(Slot, u32),
}

impl Var {
    fn slot(&self) -> Slot {
        match *self {
            Var::Edge(s, _)
            | Var::Opening(s)
            | Var::Boundary(s, ..)
            | Var::Segment(s, ..)
            | Var::Grid(s)
            | Var::Column(s, _) => s,
        }
    }

    /// An edge bond's: a boundary edge or the segment it keeps its distance from.
    fn is_boundary(&self) -> bool {
        matches!(self, Var::Boundary(..) | Var::Segment(..))
    }
}

/// The constraints of a set that name architectural parts, read as the core's problem over a view.
struct Read {
    vars: Vec<Var>,
    /// Per bond: its constraint's index in the set.
    rules: Vec<usize>,
    bonds: Vec<Bond>,
    /// Constraints whose parts the drawing does not have (a wall line on no wall, an arc edge, a jamb off its wall).
    broken: Vec<usize>,
}

fn var(vars: &mut Vec<Var>, v: Var) -> usize {
    match vars.iter().position(|x| *x == v) {
        Some(i) => i,
        None => {
            vars.push(v);
            vars.len() - 1
        }
    }
}

fn item(view: &View<'_>, vars: &mut Vec<Var>, e: &ElementRef) -> Option<Item> {
    let slot = slot_of(view.doc, e.uid)?;
    match e.element {
        CadElement::Wall { edge, line } => {
            let (at, dir, round) = match view.line(e.uid, edge, line) {
                Some((at, dir)) => (at, dir, None),
                None => {
                    let (at, dir, round) = view.round(e.uid, edge, line)?;
                    (at, dir, Some(round))
                }
            };
            Some(Item::Line(Line {
                var: var(vars, Var::Edge(slot, edge as usize)),
                at,
                dir,
                round,
            }))
        }
        CadElement::Jamb { end } => {
            let (at, dir, host, k) = view.jamb(e.uid, end)?;
            let v = var(vars, Var::Opening(slot));
            let host = vars.iter().position(|x| *x == Var::Edge(host, k));
            Some(Item::Jamb(Jamb {
                var: v,
                at,
                dir,
                host,
            }))
        }
        CadElement::Grid => {
            let (at, dir) = view.grid(e.uid)?;
            Some(Item::Line(Line {
                var: var(vars, Var::Grid(slot)),
                at,
                dir,
                round: None,
            }))
        }
        CadElement::ColumnSide { side } => {
            let (at, dir, key) = view.column_side(e.uid, side)?;
            Some(Item::Line(Line {
                var: var(vars, key),
                at,
                dir,
                round: None,
            }))
        }
        CadElement::Boundary { part, ring, index } => {
            let (at, dir) =
                crate::edge_bonds::boundary_line(&shape(&view.entity(slot)?), part, ring, index)?;
            Some(Item::Line(Line {
                var: var(vars, Var::Boundary(slot, part, ring, index)),
                at,
                dir,
                round: None,
            }))
        }
        // Only an edge bond names a segment here (the contract's rule): its reference.
        CadElement::Segment { part, ring, index } => {
            let (at, dir) =
                crate::edge_bonds::segment_line(&shape(&view.entity(slot)?), part, ring, index)?;
            // The same edge as another bond's boundary is that boundary (a chain); else it only holds.
            let k = match vars
                .iter()
                .position(|x| *x == Var::Boundary(slot, part, ring, index))
            {
                Some(k) => k,
                None => var(vars, Var::Segment(slot, part, ring, index)),
            };
            Some(Item::Line(Line {
                var: k,
                at,
                dir,
                round: None,
            }))
        }
        _ => None,
    }
}

fn line_of(i: Item) -> Option<Line> {
    match i {
        Item::Line(l) => Some(l),
        Item::Jamb(_) => None,
    }
}

/// Reads the architectural constraints of `set` over `view`, each distance's value from `values` (metres).
fn read(view: &View<'_>, set: &ConstraintSet, values: &BTreeMap<String, f64>) -> Read {
    let mut out = Read {
        vars: Vec::new(),
        rules: Vec::new(),
        bonds: Vec::new(),
        broken: Vec::new(),
    };
    // Edges first, so a jamb finds its wall's edge when that edge is one of the problem's, and an edge bond's segment
    // the boundary edge it is (docs/adr/2580).
    for c in &set.constraints {
        if !kentos_commands::rule_is_bond(&c.rule) {
            continue;
        }
        for e in c.rule.elements() {
            let Some(slot) = slot_of(view.doc, e.uid) else {
                continue;
            };
            match e.element {
                CadElement::Wall { edge, .. } => {
                    var(&mut out.vars, Var::Edge(slot, edge as usize));
                }
                CadElement::Boundary { part, ring, index } => {
                    var(&mut out.vars, Var::Boundary(slot, part, ring, index));
                }
                CadElement::Grid => {
                    var(&mut out.vars, Var::Grid(slot));
                }
                CadElement::ColumnSide { side } => {
                    if let Some((.., key)) = view.column_side(e.uid, side) {
                        var(&mut out.vars, key);
                    }
                }
                _ => {}
            }
        }
    }
    for (i, c) in set.constraints.iter().enumerate() {
        if !kentos_commands::rule_is_bond(&c.rule) {
            continue;
        }
        let mut get = |e: &ElementRef| item(view, &mut out.vars, e);
        let bond = match &c.rule {
            ConstraintRule::Distance {
                a,
                b,
                left,
                parameter,
                ..
            } => match (get(a), get(b)) {
                (Some(a), Some(b)) if c.reference => {
                    let _ = (a, b);
                    Some(Bond::Reference)
                }
                (Some(a), Some(b)) => values.get(parameter).map(|&value| Bond::Distance {
                    a,
                    b,
                    value,
                    left: *left,
                }),
                _ => None,
            },
            ConstraintRule::Parallel { a, b } => {
                match (get(a).and_then(line_of), get(b).and_then(line_of)) {
                    (Some(a), Some(b)) => Some(Bond::Parallel { a, b }),
                    _ => None,
                }
            }
            ConstraintRule::Symmetric { a, b, axis } => {
                match (
                    get(a).and_then(line_of),
                    get(b).and_then(line_of),
                    get(axis).and_then(line_of),
                ) {
                    (Some(a), Some(b), Some(axis)) => Some(Bond::Symmetric { a, b, axis }),
                    _ => None,
                }
            }
            ConstraintRule::Fix { a } => get(a).map(|a| Bond::Fix { a }),
            _ => None,
        };
        match bond {
            Some(b) => {
                out.rules.push(i);
                out.bonds.push(b);
            }
            None => out.broken.push(i),
        }
    }
    out
}

/// What the adapter made of a set.
#[derive(Debug, Default)]
pub(crate) struct Solved {
    /// The walls and openings it moved, as they would be written.
    pub changed: Vec<(Slot, Entity)>,
    /// The constraints (by index in the set) that cannot hold together, and why in Turkish.
    pub conflicting: Vec<usize>,
    pub why: Option<String>,
    /// The constraints whose parts the drawing does not have.
    pub broken: Vec<usize>,
    pub dof: usize,
    /// Whether the set names any architectural part.
    pub any: bool,
    /// Of `conflicting`, those whose taking away alone lets the write through (docs/adr/0780 §1).
    pub frees: Vec<usize>,
    /// When none of them does: the smallest set whose taking away together does, in the set's order; it may name
    /// constraints outside `conflicting` (docs/adr/0790 §2).
    pub frees_with: Vec<usize>,
    /// The conflict came while the shifts were written (Kaydır refused one, a bond did not settle), not from the
    /// bonds' equations.
    pub late: bool,
    /// When Kaydır refused a shift: the var it refused and the shifts the equations gave (docs/adr/0797 §2).
    refused_at: Option<(usize, Vec<f64>)>,
}

/// How many sets of two or three bonds a refusal tries at most before it says none frees the write (docs/adr/0790 §2).
pub const SET_TRIES: usize = 48;

/// Solves the architectural constraints of `set` (docs/adr/0770 §4) over the document as it is, with `values` its
/// parameters in metres; `before`: the shapes an edit's objects had before it (by id), whose moved parts are held.
/// On a conflict, each conflicting constraint is taken away alone and the set solved again: those that let the write
/// through are `frees` (docs/adr/0780 §1). When none does, the smallest set does (docs/adr/0790 §2): pairs, then
/// triples, each grown from what the set without its members still conflicts on, at most [`SET_TRIES`] of them. A
/// conflict of the bonds' equations is solved again as far as its equations (the shifts not written: the budget,
/// §4); one that came while the shifts were written, whole.
pub(crate) fn solve(
    doc: &Document,
    set: &ConstraintSet,
    values: &BTreeMap<String, f64>,
    holds: &[Held],
    before: Option<&HashMap<EntityId, Shape>>,
) -> Solved {
    let mut out = solve_once(doc, set, values, holds, before);
    if out.conflicting.is_empty() {
        return out;
    }
    let view = View::new(doc);
    // A late refusal of Kaydır (docs/adr/0797 §2): the whole set read once, so that a set the equations still shift
    // the same up to the refused var is known to conflict the same without writing it.
    let late = out
        .refused_at
        .take()
        .map(|(k, shifts)| (k, shifts, read(&view, set, values)));
    let read = (!out.late).then(|| read(&view, set, values));
    // The set without the constraints at `gone` (indices in `set`): none when it goes through, else what still
    // conflicts (indices in `set`).
    let without = |gone: &[usize]| -> Option<Vec<usize>> {
        match &read {
            None => {
                if let Some(still) = late.as_ref().and_then(|(k, shifts, all)| {
                    refused_again(doc, all, *k, shifts, gone, &view, holds, before)
                }) {
                    return Some(still);
                }
                let kept: Vec<usize> = (0..set.constraints.len())
                    .filter(|k| !gone.contains(k))
                    .collect();
                let less = ConstraintSet {
                    constraints: kept.iter().map(|&k| set.constraints[k].clone()).collect(),
                    ..set.clone()
                };
                let again = solve_once(doc, &less, values, holds, before);
                (!again.conflicting.is_empty())
                    .then(|| again.conflicting.iter().map(|&k| kept[k]).collect())
            }
            // The equations' conflict: the set read once, the bonds left out of its problem.
            Some(read) => {
                let kept: Vec<usize> = (0..read.bonds.len())
                    .filter(|&b| !gone.contains(&read.rules[b]))
                    .collect();
                let less = Read {
                    vars: read.vars.clone(),
                    rules: kept.iter().map(|&b| read.rules[b]).collect(),
                    bonds: kept.iter().map(|&b| read.bonds[b]).collect(),
                    broken: Vec::new(),
                };
                match equations(doc, &less, &view, holds, before, false) {
                    Ok(_) => None,
                    Err((bonds, _)) => Some(bonds.into_iter().map(|b| less.rules[b]).collect()),
                }
            }
        }
    };
    let first = out.conflicting.clone();
    let mut alone: Vec<(usize, Vec<usize>)> = Vec::new();
    for &k in &first {
        match without(&[k]) {
            None => out.frees.push(k),
            Some(still) => alone.push((k, still)),
        }
    }
    if out.frees.is_empty() {
        out.frees_with = smallest(&alone, &without);
    }
    out
}

/// Without the constraints at `gone`, whether Kaydır refuses the same var again for sure (docs/adr/0797 §2): the
/// equations alone (no writing) shift every edge up to the refused var `k` as before (`shifts`, within [`SETTLED`]), so
/// the writes up to it are the same and it is refused the same; the bonds that move it (indices in the set). `None`:
/// not sure, the set is solved whole.
#[allow(clippy::too_many_arguments)]
fn refused_again(
    doc: &Document,
    all: &Read,
    k: usize,
    shifts: &[f64],
    gone: &[usize],
    view: &View<'_>,
    holds: &[Held],
    before: Option<&HashMap<EntityId, Shape>>,
) -> Option<Vec<usize>> {
    let kept: Vec<usize> = (0..all.bonds.len())
        .filter(|&b| !gone.contains(&all.rules[b]))
        .collect();
    let less = Read {
        vars: all.vars.clone(),
        rules: kept.iter().map(|&b| all.rules[b]).collect(),
        bonds: kept.iter().map(|&b| all.bonds[b]).collect(),
        broken: Vec::new(),
    };
    let (now, _) = equations(doc, &less, view, holds, before, true).ok()?;
    let same = (0..=k).all(|i| {
        !matches!(all.vars.get(i), Some(Var::Edge(..) | Var::Boundary(..)))
            || ((now[i] == 0.0) == (shifts[i] == 0.0) && (now[i] - shifts[i]).abs() <= SETTLED)
    });
    if !same {
        return None;
    }
    let bonds: Vec<usize> = (0..less.bonds.len())
        .filter(|&b| bond_vars(&less.bonds[b]).contains(&k))
        .map(|b| less.rules[b])
        .collect();
    (!bonds.is_empty()).then_some(bonds)
}

/// The smallest set of bonds whose taking away lets a write through when none alone does (docs/adr/0790 §2): each
/// bond with what still conflicts without it (`alone`, in the refusal's order), grown to pairs, then the pairs to
/// triples, in the order the conflicts name them; the set in the drawing's order, or empty past [`SET_TRIES`].
fn smallest(
    alone: &[(usize, Vec<usize>)],
    without: &dyn Fn(&[usize]) -> Option<Vec<usize>>,
) -> Vec<usize> {
    let mut tried: Vec<Vec<usize>> = Vec::new();
    let mut pairs: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    // Each set tried once: Ok(the set) when it frees, Err(what still conflicts) when not, None when tried already
    // or the tries are spent (`tried` full).
    let mut attempt = |mut key: Vec<usize>| -> Option<Result<Vec<usize>, Vec<usize>>> {
        key.sort_unstable();
        if tried.contains(&key) || tried.len() >= SET_TRIES {
            return None;
        }
        tried.push(key.clone());
        Some(without(&key).map_or(Ok(key), Err))
    };
    for (a, still) in alone {
        for &b in still.iter().filter(|&&b| b != *a) {
            match attempt(vec![*a, b]) {
                Some(Ok(set)) => return set,
                Some(Err(left)) => pairs.push((vec![*a, b], left)),
                None => {}
            }
        }
    }
    for (pair, still) in &pairs {
        for &c in still.iter().filter(|c| !pair.contains(c)) {
            if let Some(Ok(set)) = attempt(vec![pair[0], pair[1], c]) {
                return set;
            }
        }
    }
    Vec::new()
}

/// The bonds' equations over a read set solved, nothing written (docs/adr/0770 §4): the shifts and the freedom (none
/// unless `shifts`), or the bonds (by index in `read.bonds`) that conflict and why in Turkish.
fn equations(
    doc: &Document,
    read: &Read,
    view: &View<'_>,
    holds: &[Held],
    before: Option<&HashMap<EntityId, Shape>>,
    shifts: bool,
) -> Result<(Vec<f64>, usize), (Vec<usize>, String)> {
    let (mut hold, fixed_moved) = held(doc, read, view, holds, before);
    // Not an edit's follow (a new bond, a parameter's new value, a solve): a distance that does not hold now keeps its
    // `a` where it is; its `b` and what follows it move (docs/adr/0770 §4).
    if before.is_none() {
        for bond in &read.bonds {
            if matches!(bond, Bond::Distance { .. })
                && core::miss(bond).is_some_and(|m| m.abs() > SETTLED)
            {
                hold[bond_vars(bond)[0]] = true;
            }
        }
    }
    if !fixed_moved.is_empty() {
        return Err((
            fixed_moved,
            "Sabit bağlı bir duvar ya da açıklık oynatılamaz".into(),
        ));
    }
    // Asked only whether they hold together: eliminated, the least change not worked out (the budget, §4).
    let outcome = if shifts {
        core::solve(&hold, &read.bonds)
    } else {
        core::conflict(&hold, &read.bonds).unwrap_or(Outcome::Solved {
            shifts: Vec::new(),
            dof: 0,
        })
    };
    match outcome {
        Outcome::Conflict { bonds, why } => {
            // Edge bonds' own words when one of them is in the conflict (docs/adr/2580).
            let edge = bonds.iter().any(|&b| {
                read.bonds
                    .get(b)
                    .is_some_and(|bond| bond_vars(bond).iter().any(|&v| read.vars[v].is_boundary()))
            });
            let grid = bonds.iter().any(|&b| {
                read.bonds.get(b).is_some_and(|bond| {
                    bond_vars(bond)
                        .iter()
                        .any(|&v| matches!(read.vars[v], Var::Grid(_)))
                })
            });
            let round = bonds.iter().any(|&b| read.bonds.get(b).is_some_and(rounds));
            let words = if round && why == Why::NotParallel {
                "Bağlı yay çizgileri artık eş merkezli değil (bir yay ya da duvar taşındı)"
            } else {
                why_words(why, edge, grid)
            };
            Err((bonds, words.into()))
        }
        Outcome::Solved { shifts, dof } => Ok((shifts, dof)),
    }
}

/// What a write held: the shifts of the edges and openings it moved (`before`: their shapes before it, by id), and
/// the parts the caller holds; the objects on locked layers whole.
fn held(
    doc: &Document,
    read: &Read,
    view: &View<'_>,
    holds: &[Held],
    before: Option<&HashMap<EntityId, Shape>>,
) -> (Vec<bool>, Vec<usize>) {
    let mut out = vec![false; read.vars.len()];
    let mut fixed_moved = Vec::new();
    let uid = |s: Slot| doc.uid(s).map(|u| EntityId(u.into_bytes()));
    for (k, v) in read.vars.iter().enumerate() {
        // An edge bond's reference only holds (docs/adr/2580).
        if matches!(v, Var::Segment(..)) {
            out[k] = true;
            continue;
        }
        let slot = v.slot();
        if doc
            .get(slot)
            .is_some_and(|e| doc.layers().is_locked(e.base().layer_id.as_str()))
        {
            out[k] = true;
        }
        let Some(id) = uid(slot) else { continue };
        for h in holds.iter().filter(|h| h.uid == id) {
            match (h.element, v) {
                (None, _) => out[k] = true,
                (Some(CadElement::Wall { edge, .. }), Var::Edge(_, e)) if edge as usize == *e => {
                    out[k] = true
                }
                (Some(CadElement::Jamb { .. }), Var::Opening(_)) => out[k] = true,
                // A grid held by its line or by one of its points (a grip; docs/adr/8049 §2); a column by a side or
                // a point (§3).
                (Some(CadElement::Grid | CadElement::Point { .. }), Var::Grid(_)) => out[k] = true,
                (
                    Some(CadElement::ColumnSide { .. } | CadElement::Point { .. }),
                    Var::Column(..),
                ) => out[k] = true,
                // A boundary edge held by name, or by one of its two vertices (a grip).
                (
                    Some(
                        CadElement::Boundary { part, ring, index }
                        | CadElement::Segment { part, ring, index },
                    ),
                    Var::Boundary(_, p, r, i),
                ) if (part, ring, index) == (*p, *r, *i) => out[k] = true,
                (
                    Some(CadElement::Point {
                        place: SubPlace::Vertex { part, ring, index },
                    }),
                    Var::Boundary(s, p, r, i),
                ) if (part, ring) == (*p, *r)
                    && view.entity(*s).is_some_and(|e| {
                        crate::edge_bonds::ends(&shape(&e), *r, *i)
                            .is_some_and(|(a, b)| index == a || index == b)
                    }) =>
                {
                    out[k] = true
                }
                _ => {}
            }
        }
        // A column tied to grids whose side no grid is parallel to moves only with its grids (docs/adr/8049 §3).
        if let Var::Column(s, _) = v
            && matches!(doc.get(*s), Some(Entity::Column(c)) if c.column.grids.is_some())
        {
            out[k] = true;
        }
        let Some(was) = before.and_then(|b| b.get(&id)) else {
            continue;
        };
        let moved = match (v, was) {
            (Var::Edge(_, e), Shape::Wall { pts, bulges, wall }) => {
                let then = CoreWall {
                    pts: pts.clone(),
                    bulges: bulges.clone(),
                    spec: *wall.clone(),
                };
                let now = view.wall(slot).and_then(|w| CoreWall::of(&w));
                match (then.edge(*e), now.as_ref().and_then(|n| n.edge(*e))) {
                    (Some((a0, b0)), Some((a1, b1))) => {
                        let (u0, u1) = (unit(a0, b0), unit(a1, b1));
                        let turned = (u0.x * u1.y - u0.y * u1.x).abs() > core::PARALLEL;
                        let n = P::new(-u0.y, u0.x);
                        let across = n.x * (a1.x - a0.x) + n.y * (a1.y - a0.y);
                        turned || across.abs() > core::TIE
                    }
                    // An arc moved when its circle did (docs/adr/8049 §4): its centre or its radius.
                    (None, None) => match (then.arc(*e), now.as_ref().and_then(|n| n.arc(*e))) {
                        (Some(x), Some(y)) => {
                            kentos_num::hypot(x.c.x - y.c.x, x.c.y - y.c.y) > core::TIE
                                || (x.r - y.r).abs() > core::TIE
                                || x.sweep.signum() != y.sweep.signum()
                        }
                        _ => true,
                    },
                    _ => true,
                }
            }
            // An opening moved along its wall in the world (not one whose `at` was read again on a moved wall).
            (Var::Opening(_), Shape::Opening { place, .. }) => {
                let then = (place.len() == 4).then(|| {
                    P::new(
                        (place[0].x + place[1].x) / 2.0,
                        (place[0].y + place[1].y) / 2.0,
                    )
                });
                match (then, view.jamb(id, JambEnd::Start)) {
                    (Some(p0), Some((p1, h, ..))) => {
                        (h.x * (p1.x - p0.x) + h.y * (p1.y - p0.y)).abs() > core::TIE
                    }
                    _ => true,
                }
            }
            // A column the write turned or moved across its sides `axis` (docs/adr/8049 §3), or whose sides it moved (a
            // new width).
            (Var::Column(_, axis), Shape::Column { at, column }) => {
                let then = kentos_geometry_core::ops::column_shift::sides(
                    &kentos_geometry_core::ops::column_shift::ColumnIn {
                        at: *at,
                        spec: column,
                        level: None,
                    },
                );
                let k0 = *axis as usize;
                let (a0, b0) = then[k0];
                let u0 = unit(a0, b0);
                let n = P::new(-u0.y, u0.x);
                let across =
                    |p0: P, p1: P| (n.x * (p1.x - p0.x) + n.y * (p1.y - p0.y)).abs() > core::TIE;
                match (view.column_side(id, *axis), view.column_side(id, *axis + 2)) {
                    (Some((a1, u1, _)), Some((c1, ..))) => {
                        (u0.x * u1.y - u0.y * u1.x).abs() > core::PARALLEL
                            || across(a0, a1)
                            || across(then[k0 + 2].0, c1)
                    }
                    _ => true,
                }
            }
            // A grid the write turned or moved across (docs/adr/8049 §2); one only lengthened along itself is not.
            (Var::Grid(_), Shape::Grid { pts, .. }) => match (pts.as_slice(), view.grid(id)) {
                ([a0, b0], Some((a1, u1))) if kentos_num::hypot(b0.x - a0.x, b0.y - a0.y) > 0.0 => {
                    let u0 = unit(*a0, *b0);
                    let turned = (u0.x * u1.y - u0.y * u1.x).abs() > core::PARALLEL;
                    let n = P::new(-u0.y, u0.x);
                    let across = n.x * (a1.x - a0.x) + n.y * (a1.y - a0.y);
                    turned || across.abs() > core::TIE
                }
                _ => true,
            },
            // A boundary edge the write turned or moved across (docs/adr/2580).
            (Var::Boundary(s, p, r, i), was) => view
                .entity(*s)
                .is_none_or(|now| crate::edge_bonds::moved(was, &shape(&now), *p, *r, *i)),
            _ => false,
        };
        if moved {
            out[k] = true;
        }
    }
    // Equal spacing keeps its two ends; its axis follows (docs/adr/0770 §4).
    for bond in &read.bonds {
        if let Bond::Symmetric { a, b, .. } = bond {
            out[a.var] = true;
            out[b.var] = true;
        }
    }
    // A fix whose part the write moved cannot hold.
    for (b, bond) in read.bonds.iter().enumerate() {
        if let Bond::Fix { a } = bond {
            let k = match a {
                Item::Line(l) => l.var,
                Item::Jamb(j) => j.var,
            };
            let slot = read.vars[k].slot();
            if out[k] && uid(slot).is_some_and(|id| before.is_some_and(|m| m.contains_key(&id))) {
                fixed_moved.push(b);
            }
        }
    }
    (out, fixed_moved)
}

/// Why the bonds do not hold, in Turkish; `edge`: an edge bond is among them (docs/adr/2580); `grid`: a grid's line
/// (docs/adr/8049 §2).
fn why_words(why: Why, edge: bool, grid: bool) -> &'static str {
    match (why, edge) {
        (Why::NotParallel, true) => {
            "Bağlı kenar artık referansına paralel değil (referans ya da kenar döndü; bağlı kenar döndürülmez)"
        }
        (Why::NotParallel, false) if grid => {
            "Bağlı aks ve duvar çizgileri artık paralel değil (bir aks ya da duvar döndü)"
        }
        (Why::NotParallel, false) => "Bağlı duvar çizgileri artık paralel değil (bir duvar döndü)",
        (Why::Crossing, _) => "Pervazın bağlandığı çizgi açıklığın duvarını en az 30° ile kesmiyor",
        (Why::Inconsistent, _) => "Bağlar birlikte tutmuyor",
    }
}

/// [`solve`] once, without asking which bond frees a conflict.
fn solve_once(
    doc: &Document,
    set: &ConstraintSet,
    values: &BTreeMap<String, f64>,
    holds: &[Held],
    before: Option<&HashMap<EntityId, Shape>>,
) -> Solved {
    let mut out = Solved {
        any: set
            .constraints
            .iter()
            .any(|c| kentos_commands::rule_is_bond(&c.rule)),
        ..Solved::default()
    };
    if !out.any {
        return out;
    }
    let mut view = View::new(doc);
    settle_columns(&mut view, set);
    let read = read(&view, set, values);
    out.broken = read.broken.clone();
    if read.bonds.is_empty() {
        return out;
    }
    let conflict = |out: &mut Solved, bonds: Vec<usize>, words: String| {
        out.conflicting = bonds.into_iter().map(|b| read.rules[b]).collect();
        out.why = Some(words);
    };
    let shifts = match equations(doc, &read, &view, holds, before, true) {
        Err((bonds, words)) => {
            conflict(&mut out, bonds, words);
            return out;
        }
        Ok((shifts, dof)) => {
            out.dof = dof;
            shifts
        }
    };
    // From here a conflict comes while the shifts are written.
    out.late = true;
    // Write the shifts: edges as Kaydır does, in the shifts' order, then the openings along their walls.
    let mut moved_walls: Vec<Slot> = Vec::new();
    for (k, v) in read.vars.iter().enumerate() {
        let Var::Edge(slot, edge) = *v else { continue };
        if shifts[k] == 0.0 {
            continue;
        }
        match shift(&mut view, slot, edge, shifts[k]) {
            Ok(changed) => {
                for s in changed {
                    if !moved_walls.contains(&s) {
                        moved_walls.push(s);
                    }
                }
            }
            Err(words) => {
                let bonds: Vec<usize> = (0..read.bonds.len())
                    .filter(|&b| bond_vars(&read.bonds[b]).contains(&k))
                    .collect();
                out.refused_at = Some((k, shifts.clone()));
                conflict(&mut out, bonds, words);
                return out;
            }
        }
    }
    carry(&mut view, &moved_walls);
    // The edge bonds' boundary edges as Paralel kaydır moves them, in the shifts' order (docs/adr/2580).
    for (k, v) in read.vars.iter().enumerate() {
        let Var::Boundary(slot, part, ring, index) = *v else {
            continue;
        };
        if shifts[k] == 0.0 {
            continue;
        }
        match boundary_shift(&view, slot, part, ring, index, shifts[k]) {
            Ok(next) => {
                view.shapes.insert(slot, next);
            }
            Err(words) => {
                let bonds: Vec<usize> = (0..read.bonds.len())
                    .filter(|&b| bond_vars(&read.bonds[b]).contains(&k))
                    .collect();
                out.refused_at = Some((k, shifts.clone()));
                conflict(&mut out, bonds, words);
                return out;
            }
        }
    }
    // The grids' lines moved square to themselves (docs/adr/8049 §2).
    for (k, v) in read.vars.iter().enumerate() {
        let Var::Grid(slot) = *v else { continue };
        if shifts[k] == 0.0 {
            continue;
        }
        match grid_shift(&view, slot, shifts[k]) {
            Ok(next) => {
                view.shapes.insert(slot, next);
            }
            Err(words) => {
                let bonds: Vec<usize> = (0..read.bonds.len())
                    .filter(|&b| bond_vars(&read.bonds[b]).contains(&k))
                    .collect();
                out.refused_at = Some((k, shifts.clone()));
                conflict(&mut out, bonds, words);
                return out;
            }
        }
    }
    // The free columns moved square to their sides (docs/adr/8049 §3).
    for (k, v) in read.vars.iter().enumerate() {
        let Var::Column(slot, axis) = *v else {
            continue;
        };
        if shifts[k] == 0.0 {
            continue;
        }
        match shift_column(&view, slot, axis, shifts[k]) {
            Ok(next) => {
                view.shapes.insert(slot, next);
            }
            Err(words) => {
                let bonds: Vec<usize> = (0..read.bonds.len())
                    .filter(|&b| bond_vars(&read.bonds[b]).contains(&k))
                    .collect();
                out.refused_at = Some((k, shifts.clone()));
                conflict(&mut out, bonds, words);
                return out;
            }
        }
    }
    // The columns tied to grids the bonds name, settled on their grids as moved (docs/adr/0343 §3).
    settle_columns(&mut view, set);
    for (k, v) in read.vars.iter().enumerate() {
        let Var::Opening(slot) = *v else { continue };
        if shifts[k] == 0.0 {
            continue;
        }
        if let Some(mut o) = view.opening(slot) {
            o.opening.at += shifts[k];
            view.openings.insert(slot, o);
        }
    }
    // Every bond is measured again on what was written.
    let again = self::read(&view, set, values);
    for (b, bond) in again.bonds.iter().enumerate() {
        if core::miss(bond).is_none_or(|m| m.abs() > SETTLED) {
            let edge = bond_vars(bond).iter().any(|&v| again.vars[v].is_boundary());
            conflict(
                &mut out,
                vec![b],
                if edge {
                    "Bağlar kenarların izleyebildiği kadar tutamadı (bağlı kenarlar birbirini engelliyor)".into()
                } else {
                    "Bağlar duvarların izleyebildiği kadar tutamadı (bağlı duvarlar birbirini engelliyor)".into()
                },
            );
            out.conflicting = vec![again.rules[b]];
            return out;
        }
    }
    let mut changed: Vec<(Slot, Entity)> = view
        .walls
        .into_iter()
        .map(|(s, w)| (s, Entity::Wall(w)))
        .chain(
            view.openings
                .into_iter()
                .map(|(s, o)| (s, Entity::Opening(o))),
        )
        .chain(view.shapes)
        .collect();
    changed.sort_by_key(|(s, _)| s.0);
    out.changed = changed;
    out
}

fn bond_vars(b: &Bond) -> Vec<usize> {
    let v = |i: &Item| match i {
        Item::Line(l) => l.var,
        Item::Jamb(j) => j.var,
    };
    match b {
        Bond::Distance { a, b, .. } => vec![v(a), v(b)],
        Bond::Parallel { a, b } => vec![a.var, b.var],
        Bond::Symmetric { a, b, axis } => vec![a.var, b.var, axis.var],
        Bond::Fix { a } => vec![v(a)],
        Bond::Reference => Vec::new(),
    }
}

/// Kaydır on the view: wall `slot`'s edge moved `by` to its left, the walls joined to it following (docs/adr/0710).
/// The walls it changed; why not, in Turkish (a locked layer among them too).
fn shift(view: &mut View<'_>, slot: Slot, edge: usize, by: f64) -> Result<Vec<Slot>, String> {
    let mut slots = vec![slot];
    let mut walls = vec![
        CoreWall::of(&view.wall(slot).ok_or("Bağlı duvar yok")?)
            .ok_or("Bağlı duvar çizilemiyor")?,
    ];
    for e in view.doc.entities() {
        let s = Slot(e.base().id);
        if s != slot
            && matches!(e, Entity::Wall(_))
            && let Some(w) = view.wall(s).and_then(|w| CoreWall::of(&w))
        {
            slots.push(s);
            walls.push(w);
        }
    }
    let ins: Vec<WallIn<'_>> = walls.iter().map(CoreWall::input).collect();
    let moved = wall_shift::shift(&ins, 0, edge, by)?;
    let mut out = Vec::new();
    for m in moved {
        let s = slots[m.wall];
        let Some(mut w) = view.wall(s) else { continue };
        if view.doc.layers().is_locked(&w.base.layer_id) {
            let id = &w.base.layer_id;
            let name = view
                .doc
                .layers()
                .get(id)
                .map_or(id.as_str(), |n| n.name.as_str());
            return Err(format!(
                "Bağ “{name}” katmanındaki bir duvarı kaydırmak istiyor ve o katman kilitli. Kilidi açın ya da bağı kaldırın."
            ));
        }
        w.wall.pts = m
            .pts
            .iter()
            .map(|p| kentos_commands::Vec2 { x: p.x, y: p.y })
            .collect();
        if let Some(b) = &m.bulges {
            w.wall.bulges = Some(b.clone());
        }
        view.walls.insert(s, w);
        out.push(s);
    }
    Ok(out)
}

/// Paralel kaydır on the view (docs/adr/2580): the boundary edge of `slot` moved `by` along its left normal, its
/// neighbours lengthening or shortening to meet it. The object as it would be written; why not, in Turkish (a locked
/// layer too: a locked object is held, so only a set that wants it moved anyway reaches here).
fn boundary_shift(
    view: &View<'_>,
    slot: Slot,
    part: u32,
    ring: u32,
    index: u32,
    by: f64,
) -> Result<Entity, String> {
    let e = view
        .entity(slot)
        .ok_or("Bağlı kenarın nesnesi çizimde yok")?;
    let layer = &e.base().layer_id;
    if view.doc.layers().is_locked(layer) {
        let name = view
            .doc
            .layers()
            .get(layer)
            .map_or(layer.as_str(), |n| n.name.as_str());
        return Err(format!(
            "Bağ “{name}” katmanındaki bir kenarı kaydırmak istiyor ve o katman kilitli. Kilidi açın ya da bağı kaldırın."
        ));
    }
    crate::edge_bonds::shifted(&e, part, ring, index, by)
}

/// A grid's line moved `by` along its left normal on the view (docs/adr/8049 §2): the grid as it would be written; why
/// not, in Turkish (a locked layer: a locked grid is held, so only a set that wants it moved anyway reaches here).
fn grid_shift(view: &View<'_>, slot: Slot, by: f64) -> Result<Entity, String> {
    let mut e = view.entity(slot).ok_or("Bağlı aks çizimde yok")?;
    let layer = e.base().layer_id.clone();
    if view.doc.layers().is_locked(&layer) {
        let name = view
            .doc
            .layers()
            .get(&layer)
            .map_or(layer.as_str(), |n| n.name.as_str());
        return Err(format!(
            "Bağ “{name}” katmanındaki bir aksı kaydırmak istiyor ve o katman kilitli. Kilidi açın ya da bağı kaldırın."
        ));
    }
    let Entity::Grid(g) = &mut e else {
        return Err("Bağlı aks çizimde yok".into());
    };
    let (_, u) = grid_line(&g.grid).ok_or("Bağlı aks düz değil")?;
    for p in &mut g.grid.pts {
        p.x -= u.y * by;
        p.y += u.x * by;
    }
    Ok(e)
}

/// A free column moved `by` square to its sides `axis` on the view (docs/adr/8049 §3): along the left normal of its side
/// 0 (`axis` 0) or 1; the column as it would be written; why not, in Turkish.
fn shift_column(view: &View<'_>, slot: Slot, axis: u32, by: f64) -> Result<Entity, String> {
    let mut e = view.entity(slot).ok_or("Bağlı kolon çizimde yok")?;
    let layer = e.base().layer_id.clone();
    if view.doc.layers().is_locked(&layer) {
        let name = view
            .doc
            .layers()
            .get(&layer)
            .map_or(layer.as_str(), |n| n.name.as_str());
        return Err(format!(
            "Bağ “{name}” katmanındaki bir kolonu kaydırmak istiyor ve o katman kilitli. Kilidi açın ya da bağı kaldırın."
        ));
    }
    let uid = view
        .doc
        .uid(slot)
        .map(|u| EntityId(u.into_bytes()))
        .ok_or("Bağlı kolon çizimde yok")?;
    let (_, dir, _) = view
        .column_side(uid, axis)
        .ok_or("Bağlı kolonun yanı yok")?;
    let Entity::Column(c) = &mut e else {
        return Err("Bağlı kolon çizimde yok".into());
    };
    c.column.at.x -= dir.y * by;
    c.column.at.y += dir.x * by;
    Ok(e)
}

/// The columns tied to grids that `set`'s bonds name, settled on their grids as the view has them (docs/adr/0343 §3):
/// where the grids cross nearest where each stood. Before the bonds are read too: a write that moved a grid has not
/// settled its columns yet (the step does when it closes), and the bonds must see them where they will be.
fn settle_columns(view: &mut View<'_>, set: &ConstraintSet) {
    let mut named: Vec<Slot> = Vec::new();
    for c in &set.constraints {
        for e in c.rule.elements() {
            if e.element.is_column_side()
                && let Some(s) = slot_of(view.doc, e.uid)
                && !named.contains(&s)
            {
                named.push(s);
            }
        }
    }
    for slot in named {
        let Some(Entity::Column(mut c)) = view.entity(slot) else {
            continue;
        };
        let (g0, g1) = match c.column.grids.as_deref() {
            Some([a, b]) => (a.clone(), b.clone()),
            _ => continue,
        };
        let grid = |id: &str| -> Option<kentos_commands::GridFields> {
            let s = view.doc.slot_of(Uuid::parse_str(id).ok()?)?;
            match view.entity(s)? {
                Entity::Grid(g) => Some(*g.grid),
                _ => None,
            }
        };
        if let (Some(a), Some(b)) = (grid(&g0), grid(&g1))
            && let Some(p) = kentos_domain::arch_follow::grid_cross(&a, &b, c.column.at)
            && (p.x != c.column.at.x || p.y != c.column.at.y)
        {
            c.column.at = p;
            view.shapes.insert(slot, Entity::Column(c));
        }
    }
}

/// The openings of the walls moved, read back from their jambs onto their walls' new paths (docs/adr/0341 §3): their
/// `at` (their hand and side when the path turned round them), their place in the world kept.
fn carry(view: &mut View<'_>, walls: &[Slot]) {
    use kentos_domain::opening_follow::{anchor, wall_line};
    for &w in walls {
        let Some(wall) = view.wall(w) else { continue };
        let Some(line) = wall_line(&Entity::Wall(wall)) else {
            continue;
        };
        let Some(uid) = view.doc.uid(w).map(|u| u.to_string()) else {
            continue;
        };
        for (slot, _) in view.doc.openings_of(&uid) {
            let Some(mut e) = view.opening(slot) else {
                continue;
            };
            let o = &e.opening;
            let place: Vec<P> = o.place.iter().map(|q| P::new(q.x, q.y)).collect();
            if let Some(r) = opening::read_back(&line.path, &place, anchor(o), o.width) {
                let (hand, side) = (o.hand.other(), o.side.other());
                e.opening.at = r.at;
                if r.hand_turned {
                    e.opening.hand = hand;
                }
                if r.side_turned {
                    e.opening.side = side;
                }
                view.openings.insert(slot, e);
            }
        }
    }
}

/// The objects a set's bonds move through without naming them (docs/adr/8049 §3): the grids of the columns tied to them
/// whose sides the bonds name. A write that moves such a grid moves those sides, so its bonds follow it.
pub(crate) fn implied_parts(doc: &Document, set: &ConstraintSet) -> Vec<EntityId> {
    let mut out = Vec::new();
    for c in &set.constraints {
        for e in c.rule.elements() {
            if !e.element.is_column_side() {
                continue;
            }
            let Some(Entity::Column(col)) = slot_of(doc, e.uid).and_then(|s| doc.get(s)) else {
                continue;
            };
            for g in col.column.grids.iter().flatten() {
                if let Ok(u) = Uuid::parse_str(g) {
                    let id = EntityId(u.into_bytes());
                    if !out.contains(&id) {
                        out.push(id);
                    }
                }
            }
        }
    }
    out
}

/// What an architectural constraint measures now (metres): a distance its clear distance (along the wall for two
/// jambs); none for the others or when its parts do not fit.
pub(crate) fn measured(doc: &Document, rule: &ConstraintRule) -> Option<f64> {
    let view = View::new(doc);
    let mut vars = Vec::new();
    match rule {
        ConstraintRule::Distance { a, b, .. } => {
            let (a, b) = (item(&view, &mut vars, a)?, item(&view, &mut vars, b)?);
            let g = core::measure(&Bond::Distance {
                a,
                b,
                value: 0.0,
                left: true,
            })?;
            Some(match (a, b) {
                (Item::Jamb(_), Item::Jamb(_)) => g,
                _ => g.abs(),
            })
        }
        _ => None,
    }
}

/// The architectural constraints of `set` the drawing as it is does not meet (to [`SETTLED`]), or whose parts it does
/// not have; `values` the parameters in metres.
pub(crate) fn unmet(
    doc: &Document,
    set: &ConstraintSet,
    values: &BTreeMap<String, f64>,
) -> Vec<usize> {
    let mut view = View::new(doc);
    settle_columns(&mut view, set);
    let read = read(&view, set, values);
    let mut out = read.broken.clone();
    for (b, bond) in read.bonds.iter().enumerate() {
        if core::miss(bond).is_none_or(|m| m.abs() > SETTLED) {
            out.push(read.rules[b]);
        }
    }
    out.sort_unstable();
    out
}

/// Which side of `a` `b` lies on now (docs/adr/0770 §4): the `left` a new distance takes from the drawing; none when
/// its parts do not fit (not parallel, a jamb's line along its wall).
pub(crate) fn side_now(doc: &Document, a: &ElementRef, b: &ElementRef) -> Option<bool> {
    let view = View::new(doc);
    let mut vars = Vec::new();
    let (a, b) = (item(&view, &mut vars, a)?, item(&view, &mut vars, b)?);
    let g = core::measure(&Bond::Distance {
        a,
        b,
        value: 0.0,
        left: true,
    })?;
    Some(g > 0.0)
}

/// Why an architectural constraint's parts do not fit the drawing (docs/adr/0770 §5): a wall line on no wall or on an
/// arc edge or an edge it has not, a jamb on no opening or off its wall, two jambs on different edges, a jamb's line
/// along its wall, lines a bond wants parallel that are not.
pub(crate) fn rule_problem(doc: &Document, rule: &ConstraintRule) -> Option<String> {
    if kentos_commands::rule_is_edge_bond(rule) {
        return crate::edge_bonds::rule_problem(doc, rule);
    }
    let view = View::new(doc);
    let mut vars = Vec::new();
    let mut items = Vec::new();
    for e in rule.elements() {
        let what = match e.element {
            CadElement::Wall { edge, line } => match slot_of(doc, e.uid).and_then(|s| doc.get(s)) {
                Some(Entity::Wall(_)) => {
                    format!("duvarın {}. kenarının {}", edge + 1, line.label())
                }
                _ => return Some("duvar çizgisi yalnız bir duvarda olur".into()),
            },
            CadElement::Jamb { .. } => match slot_of(doc, e.uid).and_then(|s| doc.get(s)) {
                Some(Entity::Opening(_)) => "açıklığın pervazı".to_owned(),
                _ => return Some("pervaz yalnız bir açıklıkta olur".into()),
            },
            CadElement::Grid => match slot_of(doc, e.uid).and_then(|s| doc.get(s)) {
                Some(Entity::Grid(g)) if grid_line(&g.grid).is_none() => {
                    return Some("yay aks bağlanmaz; aks düz olmalı".into());
                }
                Some(Entity::Grid(_)) => "aks".to_owned(),
                _ => return Some("aks çizgisi yalnız bir aksta olur".into()),
            },
            CadElement::ColumnSide { side } => match slot_of(doc, e.uid).and_then(|s| doc.get(s)) {
                Some(Entity::Column(_)) => format!("kolonun {}. yanı", side + 1),
                _ => return Some("kolon yanı yalnız bir kolonda olur".into()),
            },
            _ => return None,
        };
        match item(&view, &mut vars, e) {
            Some(i) => items.push(i),
            None => {
                return Some(format!(
                    "{what} bulunamadı: kenar yay ya da yok, ya da açıklık duvarının dışında"
                ));
            }
        }
    }
    let bond = match (rule, items.as_slice()) {
        (ConstraintRule::Distance { .. }, [Item::Jamb(a), Item::Jamb(b)]) => {
            let (ha, hb) = (vars_host(&view, rule, 0), vars_host(&view, rule, 1));
            if ha.is_none() || ha != hb {
                return Some("iki pervaz aynı duvarın aynı kenarında olmalı".into());
            }
            Bond::Distance {
                a: Item::Jamb(*a),
                b: Item::Jamb(*b),
                value: 0.0,
                left: false,
            }
        }
        (ConstraintRule::Distance { .. }, [a, b]) => Bond::Distance {
            a: *a,
            b: *b,
            value: 0.0,
            left: true,
        },
        (ConstraintRule::Parallel { .. }, [Item::Line(a), Item::Line(b)]) => {
            Bond::Parallel { a: *a, b: *b }
        }
        (ConstraintRule::Symmetric { .. }, [Item::Line(a), Item::Line(b), Item::Line(axis)]) => {
            Bond::Symmetric {
                a: *a,
                b: *b,
                axis: *axis,
            }
        }
        _ => return None,
    };
    match core::measure(&bond) {
        Some(_) => None,
        None => Some(match bond {
            Bond::Distance {
                a: Item::Jamb(_),
                b: Item::Line(_),
                ..
            } => {
                "pervazın bağlandığı duvar çizgisi açıklığın duvarını en az 30° ile kesmeli".into()
            }
            _ if rule.elements().iter().any(|e| e.element.is_grid()) => {
                "bağlanan aks ve duvar çizgileri paralel olmalı".into()
            }
            _ if rule.elements().iter().any(|e| e.element.is_column_side()) => {
                "bağlanan kolon yanı ve duvar çizgileri paralel olmalı".into()
            }
            _ if rounds(&bond) => {
                "bağlanan yay çizgileri eş merkezli olmalı; düz çizgi yaya bağlanmaz".into()
            }
            _ => "bağlanan duvar çizgileri paralel olmalı".into(),
        }),
    }
}

/// Whether a bond names an arc's line (docs/adr/8049 §4).
fn rounds(bond: &Bond) -> bool {
    let round = |i: &Item| matches!(i, Item::Line(l) if l.round.is_some());
    match bond {
        Bond::Distance { a, b, .. } => round(a) || round(b),
        Bond::Parallel { a, b } => a.round.is_some() || b.round.is_some(),
        Bond::Symmetric { a, b, axis } => {
            a.round.is_some() || b.round.is_some() || axis.round.is_some()
        }
        Bond::Fix { a } => round(a),
        Bond::Reference => false,
    }
}

/// The wall and edge the `k`th element's jamb stands on.
fn vars_host(view: &View<'_>, rule: &ConstraintRule, k: usize) -> Option<(Slot, usize)> {
    let e = rule.elements().get(k).copied()?;
    let CadElement::Jamb { end } = e.element else {
        return None;
    };
    view.jamb(e.uid, end).map(|(_, _, h, edge)| (h, edge))
}

/// Where an architectural part is in the drawing (docs/adr/0770 §6): a wall line's middle and its edge moved to the
/// line, a jamb's point.
pub fn part_place(
    doc: &Document,
    uid: EntityId,
    element: &CadElement,
) -> Option<(P, Option<(P, P)>)> {
    let view = View::new(doc);
    match *element {
        CadElement::Wall { edge, line } => {
            let w = CoreWall::of(&view.wall(slot_of(doc, uid)?)?)?;
            let (a, b) = w.edge(edge as usize)?;
            let u = unit(a, b);
            let o = core::line_offset(&w.spec, kind(line));
            let (p, q) = (
                P::new(a.x - u.y * o, a.y + u.x * o),
                P::new(b.x - u.y * o, b.y + u.x * o),
            );
            Some((P::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0), Some((p, q))))
        }
        CadElement::Jamb { end } => view.jamb(uid, end).map(|(at, ..)| (at, None)),
        CadElement::Grid => {
            let Entity::Grid(g) = view.entity(slot_of(doc, uid)?)? else {
                return None;
            };
            grid_line(&g.grid)?;
            let (p, q) = (
                P::new(g.grid.pts[0].x, g.grid.pts[0].y),
                P::new(g.grid.pts[1].x, g.grid.pts[1].y),
            );
            Some((P::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0), Some((p, q))))
        }
        CadElement::ColumnSide { side } => {
            let e = view.entity(slot_of(doc, uid)?)?;
            let Shape::Column { at, column } = shape(&e) else {
                return None;
            };
            let sides = kentos_geometry_core::ops::column_shift::sides(
                &kentos_geometry_core::ops::column_shift::ColumnIn {
                    at,
                    spec: &column,
                    level: None,
                },
            );
            let (p, q) = *sides.get(side as usize)?;
            Some((P::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0), Some((p, q))))
        }
        _ => None,
    }
}

/// A distance bond on one side of a wall's edge (docs/adr/0770 §3): the constraint's id, its parameter and the side.
#[derive(Clone, Debug, PartialEq)]
pub struct SideBond {
    pub id: Uuid,
    pub parameter: String,
    /// The edge's left side (its left face bonded).
    pub left: bool,
    /// Only measures: the side moves freely.
    pub reference: bool,
}

/// The distance bonds that hold edge `edge` of wall `uid` by its axis from grid `grid` (docs/adr/8049 §2), in the set's
/// order; `left` the side the grid stands on, as the caller has it.
pub fn grid_bonds(doc: &Document, uid: Uuid, edge: u32, grid: Uuid, left: bool) -> Vec<SideBond> {
    let (me, grid) = (EntityId(uid.into_bytes()), EntityId(grid.into_bytes()));
    let axis = |r: &ElementRef| {
        r.uid == me
            && matches!(r.element, CadElement::Wall { edge: e, line: WallLine::Axis } if e == edge)
    };
    let on_grid = |r: &ElementRef| r.uid == grid && r.element.is_grid();
    doc.constraints()
        .constraints
        .iter()
        .filter_map(|c| match &c.rule {
            ConstraintRule::Distance {
                a, b, parameter, ..
            } if (on_grid(a) && axis(b)) || (on_grid(b) && axis(a)) => Some(SideBond {
                id: Uuid::from_bytes(c.id.0),
                parameter: parameter.clone(),
                left,
                reference: c.reference,
            }),
            _ => None,
        })
        .collect()
}

/// The distance bonds that hold side `side` of column `uid` (docs/adr/8049 §3), in the set's order; `left` unused (false).
pub fn column_bonds(doc: &Document, uid: Uuid, side: u32) -> Vec<SideBond> {
    let me = EntityId(uid.into_bytes());
    let mine = |r: &ElementRef| {
        r.uid == me && matches!(r.element, CadElement::ColumnSide { side: s } if s == side)
    };
    doc.constraints()
        .constraints
        .iter()
        .filter_map(|c| match &c.rule {
            ConstraintRule::Distance {
                a, b, parameter, ..
            } if mine(a) || mine(b) => Some(SideBond {
                id: Uuid::from_bytes(c.id.0),
                parameter: parameter.clone(),
                left: false,
                reference: c.reference,
            }),
            _ => None,
        })
        .collect()
}

/// The distance bonds that hold edge `edge` of wall `uid` by one of its faces, in the set's order.
pub fn side_bonds(doc: &Document, uid: Uuid, edge: u32) -> Vec<SideBond> {
    let me = EntityId(uid.into_bytes());
    let face = |r: &ElementRef| match r.element {
        CadElement::Wall { edge: e, line } if r.uid == me && e == edge => match line {
            WallLine::LeftFace => Some(true),
            WallLine::RightFace => Some(false),
            _ => None,
        },
        _ => None,
    };
    doc.constraints()
        .constraints
        .iter()
        .filter_map(|c| match &c.rule {
            ConstraintRule::Distance {
                a, b, parameter, ..
            } => face(b).or_else(|| face(a)).map(|left| SideBond {
                id: Uuid::from_bytes(c.id.0),
                parameter: parameter.clone(),
                left,
                reference: c.reference,
            }),
            _ => None,
        })
        .collect()
}
