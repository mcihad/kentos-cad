//! A wall's drawing from its source (docs/adr/0339 §1, plan/cad.md `CAD-ARCH-02`, `12`): its path is its base line;
//! the justification line is the path moved `offset` to its left; the left face lies `left_face` further left (all
//! of the width for a right-justified wall, half for a centred one, none for a left one), the right face a width to
//! the right of it, and the components' boundaries between, in their order from the left face. Each line is the
//! path offset (`geom::offset::offset_bulge_path`: mitred corners, a corner sharper than the mitre limit bevelled,
//! arcs about their centres). At a detail level the wall is drawn as:
//!
//! - its two faces, and across an open wall's two ends a cap each unless its ends are open;
//! - schematically, its body's fill when it has one;
//! - from the standard detail on, each component shown at that detail its hatch (its band, the pattern turned with the
//!   wall's first edge, as large on paper at the drawing's scale as the library's pattern) and each boundary between
//!   two shown components a line (the left one's edge look).
//!
//! The hatches come first, then the lines, so the lines are drawn over them. Nothing here is stored: the store
//! expands a wall into these pieces as it expands a block's insert into its definition's.

use crate::api::json::{FromJson, Json, ToJson, field};
use crate::block::{Piece, PieceStroke};
use crate::coords::Coords;
use crate::entity::{HatchPattern, Shape};
use crate::geom::arc::DEFAULT_STEP;
use crate::geom::bulge::{bulge_path_outline, has_bulges};
use crate::geom::hatch_pattern::library_pattern;
use crate::geom::offset::{OffsetResult, offset_bulge_path};
use crate::geometry::signed_area;
use crate::vec2::Vec2;
use kentos_num::{PI, atan2, hypot, maximum, minimum};

/// Conservative path box used by the native wall join candidate search.
/// Keep this arithmetic identical for changed walls and indexed stored walls;
/// it is a candidate policy, not the exact outline (or an arc-bounds solver).
#[allow(
    clippy::disallowed_methods,
    reason = "Preserve the former native reach-box f64 min/max policy, including malformed NaN input; this helper is not a JS geometry operation."
)]
pub fn join_reach_bounds(
    points: impl IntoIterator<Item = Vec2>,
    width: f64,
    offset: f64,
    grow: f64,
) -> crate::geometry::Bounds {
    let r = width + offset.abs() + grow;
    let mut b = crate::geometry::empty_bounds();
    for p in points {
        b.min_x = b.min_x.min(p.x - r);
        b.min_y = b.min_y.min(p.y - r);
        b.max_x = b.max_x.max(p.x + r);
        b.max_y = b.max_y.max(p.y + r);
    }
    b
}

/// Where a wall's body lies across its path (the contract's `WallJustify`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    Left,
    #[default]
    Center,
    Right,
}

impl Justify {
    pub fn name(self) -> &'static str {
        match self {
            Justify::Left => "left",
            Justify::Center => "center",
            Justify::Right => "right",
        }
    }

    pub fn of(name: &str) -> Option<Justify> {
        [Justify::Left, Justify::Center, Justify::Right]
            .into_iter()
            .find(|j| j.name() == name)
    }
}

/// How much of a wall is drawn, the least first (the contract's `WallDetail`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Detail {
    Schematic,
    #[default]
    Standard,
    Detailed,
}

impl Detail {
    pub fn name(self) -> &'static str {
        match self {
            Detail::Schematic => "schematic",
            Detail::Standard => "standard",
            Detail::Detailed => "detailed",
        }
    }

    pub fn of(name: &str) -> Option<Detail> {
        [Detail::Schematic, Detail::Standard, Detail::Detailed]
            .into_iter()
            .find(|d| d.name() == name)
    }
}

/// A component's hatch: a library pattern by name (`SOLID` a solid fill), times `scale` its paper size, turned
/// `angle` degrees from the wall's first edge.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentFill {
    pub pattern: String,
    pub scale: f64,
    pub angle: f64,
    pub color: Option<String>,
}

crate::json_struct!(ComponentFill {
    pattern,
    scale,
    angle,
    color
});

/// The lines along a component's sides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentEdge {
    pub color: Option<String>,
    pub line_weight: Option<f64>,
    pub line_type: Option<String>,
}

crate::json_struct!(ComponentEdge {
    color,
    line_weight => "lineWeight",
    line_type => "lineType"
});

/// A component's priority when it has none (docs/adr/0340 §1): between a core's 1 and a finish's 5.
pub const DEFAULT_PRIORITY: u8 = 3;

/// A layer of the body, from the left face: its thickness (none: the rest), its look, the least detail it shows and
/// its priority at a join (1 the strongest; none [`DEFAULT_PRIORITY`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Component {
    pub name: Option<String>,
    pub material: Option<String>,
    /// The project material it binds to (docs/adr/0785), by its id; carried, not drawn by.
    pub material_id: Option<String>,
    pub thickness: Option<f64>,
    pub edge: Option<ComponentEdge>,
    pub hatch: Option<ComponentFill>,
    pub detail: Detail,
    pub priority: Option<u8>,
    /// Uçta döner (docs/adr/0771 §3): an outermost layer that turns across the wall's free ends and its openings' jambs.
    pub wrap: bool,
}

impl Component {
    pub fn rank(&self) -> u8 {
        self.priority.unwrap_or(DEFAULT_PRIORITY)
    }
}

/// How one end of a wall joins (docs/adr/0340 §1, the contract's `WallJoin`): by the rule (`Auto`), not at all, or
/// at a corner mitred, butting the other wall, or running through it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JoinMode {
    #[default]
    Auto,
    None,
    Miter,
    Butt,
    Through,
}

impl JoinMode {
    pub fn name(self) -> &'static str {
        match self {
            JoinMode::Auto => "auto",
            JoinMode::None => "none",
            JoinMode::Miter => "miter",
            JoinMode::Butt => "butt",
            JoinMode::Through => "through",
        }
    }

    pub fn of(name: &str) -> Option<JoinMode> {
        [
            JoinMode::Auto,
            JoinMode::None,
            JoinMode::Miter,
            JoinMode::Butt,
            JoinMode::Through,
        ]
        .into_iter()
        .find(|m| m.name() == name)
    }
}

impl ToJson for Component {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        field(out, &mut first, "name", &self.name);
        field(out, &mut first, "material", &self.material);
        if self.material_id.is_some() {
            field(out, &mut first, "materialId", &self.material_id);
        }
        field(out, &mut first, "thickness", &self.thickness);
        field(out, &mut first, "edge", &self.edge);
        field(out, &mut first, "hatch", &self.hatch);
        field(out, &mut first, "detail", self.detail.name());
        field(out, &mut first, "priority", &self.priority.map(f64::from));
        if self.wrap {
            field(out, &mut first, "wrap", &true);
        }
        out.push('}');
    }
}

impl FromJson for Component {
    fn from_json(v: &Json) -> Result<Component, String> {
        let detail = match v.get("detail") {
            Json::Str(s) => Detail::of(s).ok_or_else(|| format!("bilinmeyen ayrıntı “{s}”"))?,
            _ => Detail::Standard,
        };
        Ok(Component {
            name: Option::from_json(v.get("name"))?,
            material: Option::from_json(v.get("material"))?,
            material_id: Option::from_json(v.get("materialId"))?,
            thickness: Option::from_json(v.get("thickness"))?,
            edge: Option::from_json(v.get("edge"))?,
            hatch: Option::from_json(v.get("hatch"))?,
            detail,
            priority: match Option::<f64>::from_json(v.get("priority"))? {
                None => None,
                Some(p) if (1.0..=9.0).contains(&p) && p.fract() == 0.0 => Some(p as u8),
                Some(p) => {
                    return Err(format!(
                        "bileşenin önceliği 1 ile 9 arası bir tam sayıdır, {p} değil"
                    ));
                }
            },
            wrap: matches!(v.get("wrap"), Json::Bool(true)),
        })
    }
}

/// A wall's fields beside its path: whether the path closes, its width, justification, base line offset, components,
/// whether its ends are left open, its schematic fill, how its start and end join and whether its components are
/// cleaned up at a join; and, carried through untouched, its style, height and architectural information (the
/// contract's JSON).
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub closed: bool,
    pub width: f64,
    pub justify: Justify,
    pub offset: f64,
    pub components: Vec<Component>,
    pub caps_open: bool,
    pub fill: Option<String>,
    pub style: Option<String>,
    pub height: Option<f64>,
    pub arch: Option<Json>,
    /// Its start's and its end's join.
    pub joins: [JoinMode; 2],
    /// Its start's and its end's node decision (docs/adr/0771 §1): where it tees into a host, how many of the host's
    /// components each of its own passes; none: by the priorities.
    pub passes: [Option<Vec<u8>>; 2],
    /// Its components are cleaned up by their priorities where another wall tees into or crosses it.
    pub cleanup: bool,
    /// A curtain wall's grid (docs/adr/8070 §7), as the drawing writes it (`spacing`, `rows`, `frame`, `panel`,
    /// `frames`); none: a wall of its components. Drawn by [`crate::geom::curtain`].
    pub curtain: Option<Json>,
}

impl Default for Spec {
    fn default() -> Self {
        Self {
            closed: false,
            width: 0.2,
            justify: Justify::Center,
            offset: 0.0,
            components: Vec::new(),
            caps_open: false,
            fill: None,
            style: None,
            height: None,
            arch: None,
            joins: [JoinMode::Auto; 2],
            passes: [None, None],
            cleanup: true,
            curtain: None,
        }
    }
}

impl crate::api::json::Flat for Spec {
    const NAMES: &'static [&'static str] = &[
        "closed",
        "width",
        "justify",
        "offset",
        "components",
        "caps",
        "fill",
        "style",
        "height",
        "arch",
        "joins",
        "cleanup",
        "curtain",
    ];

    fn read_flat(v: &Json) -> Result<Self, String> {
        let justify = match v.get("justify") {
            Json::Str(s) => Justify::of(s).ok_or_else(|| format!("bilinmeyen hiza “{s}”"))?,
            _ => Justify::Center,
        };
        Ok(Spec {
            closed: matches!(v.get("closed"), Json::Bool(true)),
            width: f64::from_json(v.get("width"))?,
            justify,
            offset: Option::<f64>::from_json(v.get("offset"))?.unwrap_or(0.0),
            components: Option::<Vec<Component>>::from_json(v.get("components"))?
                .unwrap_or_default(),
            caps_open: matches!(v.get("caps"), Json::Str(s) if s == "open"),
            fill: Option::from_json(v.get("fill"))?,
            style: Option::from_json(v.get("style"))?,
            height: Option::from_json(v.get("height"))?,
            arch: match v.get("arch") {
                Json::Null => None,
                a => Some(a.clone()),
            },
            joins: {
                let at = |name: &str| match v.get("joins").get(name) {
                    Json::Str(s) => {
                        JoinMode::of(s).ok_or_else(|| format!("bilinmeyen birleşim “{s}”"))
                    }
                    _ => Ok(JoinMode::Auto),
                };
                [at("start")?, at("end")?]
            },
            passes: {
                let at = |name: &str| -> Result<Option<Vec<u8>>, String> {
                    match v.get("joins").get(name) {
                        Json::Arr(list) => list
                            .iter()
                            .map(|x| match x {
                                Json::Num(n) if *n >= 0.0 && *n <= 255.0 && n.fract() == 0.0 => {
                                    Ok(*n as u8)
                                }
                                _ => Err("düğüm kararı negatif olmayan tam sayılardır".to_owned()),
                            })
                            .collect::<Result<Vec<u8>, String>>()
                            .map(Some),
                        _ => Ok(None),
                    }
                };
                [at("startPass")?, at("endPass")?]
            },
            cleanup: !matches!(v.get("cleanup"), Json::Bool(false)),
            curtain: match v.get("curtain") {
                Json::Null => None,
                c => Some(c.clone()),
            },
        })
    }

    fn write_flat(&self, out: &mut String, first: &mut bool) {
        if self.closed {
            field(out, first, "closed", &true);
        }
        field(out, first, "width", &self.width);
        field(out, first, "justify", self.justify.name());
        if self.offset != 0.0 {
            field(out, first, "offset", &self.offset);
        }
        if !self.components.is_empty() {
            field(out, first, "components", &self.components);
        }
        if self.caps_open {
            field(out, first, "caps", "open");
        }
        field(out, first, "fill", &self.fill);
        field(out, first, "style", &self.style);
        field(out, first, "height", &self.height);
        if let Some(a) = &self.arch {
            field(out, first, "arch", a);
        }
        if self.joins != [JoinMode::Auto; 2] || self.passes.iter().any(Option::is_some) {
            let mut joins: Vec<(String, Json)> = [("start", self.joins[0]), ("end", self.joins[1])]
                .into_iter()
                .filter(|(_, m)| *m != JoinMode::Auto)
                .map(|(k, m)| (k.to_owned(), Json::Str(m.name().to_owned())))
                .collect();
            for (k, p) in [("startPass", &self.passes[0]), ("endPass", &self.passes[1])] {
                if let Some(p) = p {
                    joins.push((
                        k.to_owned(),
                        Json::Arr(p.iter().map(|&x| Json::Num(f64::from(x))).collect()),
                    ));
                }
            }
            let joins = Json::Obj(joins.into_iter().collect());
            field(out, first, "joins", &joins);
        }
        if !self.cleanup {
            field(out, first, "cleanup", &false);
        }
        if let Some(c) = &self.curtain {
            field(out, first, "curtain", c);
        }
    }
}

/// What a wall is drawn for: the detail and the drawing's scale (1:`scale`), which sizes its patterns on paper; the
/// plan's cut height above the floor, metres (docs/adr/8012), which decides what of its openings is cut; and the share
/// of their own pen the model's lines are drawn with at that scale (docs/adr/8013: the project's line groups, 1 when
/// each object keeps its own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub detail: Detail,
    pub scale: f64,
    pub cut: f64,
    pub pens: f64,
}

/// Beyond 1:`SIMPLE_BEYOND` a schematic view draws the simplest (docs/adr/8010, 8011): a door its leaf, a window its
/// glass, a stair and a ramp without railings or numbers, a column without its words, a slab's edge its outer line,
/// furniture its outline. 1:200 is beyond it, 1:100 and 1:150 are not.
pub const SIMPLE_BEYOND: f64 = 150.0;

impl View {
    /// The view at `detail` and 1:`scale`, cut at the plan's usual height ([`crate::geom::opening::PLAN_CUT`]), every
    /// object at its own pen.
    pub const fn new(detail: Detail, scale: f64) -> View {
        View {
            detail,
            scale,
            cut: crate::geom::opening::PLAN_CUT,
            pens: 1.0,
        }
    }

    /// Whether it draws the simplest: schematic beyond 1:[`SIMPLE_BEYOND`].
    pub fn simple(self) -> bool {
        self.detail == Detail::Schematic && self.scale > SIMPLE_BEYOND
    }
}

impl Default for View {
    fn default() -> Self {
        View::new(Detail::Standard, 100.0)
    }
}

/// Each component's thickness, the rest given to the one without; none when they do not fit the width.
pub fn thicknesses(spec: &Spec) -> Option<Vec<f64>> {
    let w = spec.width;
    let fixed: f64 = spec
        .components
        .iter()
        .filter_map(|c| c.thickness)
        .fold(0.0, |a, b| a + b);
    let rest = spec
        .components
        .iter()
        .filter(|c| c.thickness.is_none())
        .count();
    let slack = 1e-9 * if w > 1.0 { w } else { 1.0 };
    match rest {
        0 if (fixed - w).abs() <= slack => Some(
            spec.components
                .iter()
                .map(|c| c.thickness.unwrap_or(0.0))
                .collect(),
        ),
        1 if fixed < w - slack => Some(
            spec.components
                .iter()
                .map(|c| c.thickness.unwrap_or(w - fixed))
                .collect(),
        ),
        _ => None,
    }
}

/// The left face's distance from the path, positive to its left.
pub fn left_face(spec: &Spec) -> f64 {
    spec.offset
        + match spec.justify {
            Justify::Left => 0.0,
            Justify::Center => spec.width / 2.0,
            Justify::Right => spec.width,
        }
}

/// The distances from the path of the wall's lines, the left face first, then each boundary between two components,
/// the right face last; a wall without components (or whose components do not fit) has its two faces only.
pub fn boundaries(spec: &Spec) -> Vec<f64> {
    let l = left_face(spec);
    let mut out = vec![l];
    if !spec.components.is_empty()
        && let Some(t) = thicknesses(spec)
    {
        let mut at = l;
        for x in &t[..t.len() - 1] {
            at -= x;
            out.push(at);
        }
    }
    out.push(l - spec.width);
    out
}

/// A line of the wall: the path offset `d` to its left, its bulges one per vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub pts: Vec<Vec2>,
    pub bulges: Vec<f64>,
}

impl Line {
    pub fn shape(&self, closed: bool) -> Shape {
        Shape::Polyline {
            pts: Coords::plane(self.pts.clone()),
            bulges: has_bulges(Some(&self.bulges)).then(|| self.bulges.clone()),
            holes: None,
            parts: None,
            closed,
            widths: None,
        }
    }

    /// Its points with each arc as chords.
    pub fn outline(&self, closed: bool) -> Vec<Vec2> {
        bulge_path_outline(&self.pts, Some(&self.bulges), closed, DEFAULT_STEP)
    }
}

/// The path offset `d` to its left, or why it cannot be (an arc's radius it would collapse).
pub fn line_at(pts: &[Vec2], bulges: Option<&[f64]>, closed: bool, d: f64) -> Result<Line, String> {
    let n = pts.len();
    let b: Vec<f64> = (0..n)
        .map(|i| bulges.and_then(|b| b.get(i)).copied().unwrap_or(0.0))
        .collect();
    match offset_bulge_path(pts, &b, d, closed) {
        OffsetResult::Path { pts, bulges } => Ok(Line { pts, bulges }),
        OffsetResult::Error { error } => Err(error),
    }
}

/// Every line of the wall (`boundaries`' order), or why one cannot be drawn.
pub fn lines(pts: &[Vec2], bulges: Option<&[f64]>, spec: &Spec) -> Result<Vec<Line>, String> {
    if pts.len() < 2 {
        return Err("Duvarın yolu en az iki noktadır.".into());
    }
    boundaries(spec)
        .into_iter()
        .map(|d| line_at(pts, bulges, spec.closed, d))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|why| format!("Duvar çizilemiyor: {why} Duvarı inceltin ya da yayı büyütün."))
}

/// A wall's body: its outer ring, and a closed wall's hole.
pub type Body = (Vec<Vec2>, Option<Vec<Vec<Vec2>>>);

/// The region between two of its lines: an open wall's the first line on, the second back; a closed wall's the larger
/// ring and the smaller as its hole.
pub(crate) fn band(a: &Line, b: &Line, closed: bool) -> Body {
    let (pa, pb) = (a.outline(closed), b.outline(closed));
    if closed {
        let (outer, inner) = if signed_area(&pa).abs() >= signed_area(&pb).abs() {
            (pa, pb)
        } else {
            (pb, pa)
        };
        return (outer, Some(vec![inner]));
    }
    let mut ring = pa;
    ring.extend(pb.into_iter().rev());
    (ring, None)
}

/// The body's outline: the faces' band (a closed wall's outer ring and its hole).
pub fn body(pts: &[Vec2], bulges: Option<&[f64]>, spec: &Spec) -> Result<Body, String> {
    let all = lines(pts, bulges, spec)?;
    Ok(band(&all[0], &all[all.len() - 1], spec.closed))
}

/// The body's area, exact on its arcs: an open wall's ring (its left face on, its right face back), a closed wall's
/// band between its faces; none when it cannot be drawn.
pub fn area(pts: &[Vec2], bulges: Option<&[f64]>, spec: &Spec) -> Option<f64> {
    use crate::geom::bulge::{bulge_ring_area, reverse_bulge_path};
    let all = lines(pts, bulges, spec).ok()?;
    let (left, right) = (&all[0], &all[all.len() - 1]);
    if spec.closed {
        return Some(
            (bulge_ring_area(&left.pts, Some(&left.bulges)).abs()
                - bulge_ring_area(&right.pts, Some(&right.bulges)).abs())
            .abs(),
        );
    }
    let back = reverse_bulge_path(&right.pts, Some(&right.bulges), false);
    let mut ring = left.pts.clone();
    let mut b = left.bulges.clone();
    // The left face's last vertex goes straight across the end to the right face's last.
    if let Some(x) = b.last_mut() {
        *x = 0.0;
    }
    ring.extend(back.pts);
    b.extend(back.bulges.unwrap_or_default());
    Some(bulge_ring_area(&ring, Some(&b)).abs())
}

/// The direction of the path's first edge, degrees counter-clockwise from east (its chord when it is an arc).
pub fn first_direction(pts: &[Vec2]) -> f64 {
    let (a, b) = (pts[0], pts[1]);
    atan2(b.y - a.y, b.x - a.x) * 180.0 / PI
}

fn hatch_of(fill: &ComponentFill, turn: f64, scale: f64) -> Option<HatchPattern> {
    component_hatch(&fill.pattern, fill.scale, turn + fill.angle, scale)
}

/// A component's hatch as its wall draws it (and the material legend's swatch, docs/adr/0721 §5): `pattern` of the
/// library at `angle` degrees, `size` times its paper size at the drawing's scale (1:`scale`); “solid” filled; none
/// for a pattern the library lacks.
pub fn component_hatch(pattern: &str, size: f64, angle: f64, scale: f64) -> Option<HatchPattern> {
    if pattern.eq_ignore_ascii_case("solid") {
        return Some(HatchPattern::user("solid", 0.0, 1.0));
    }
    let found = library_pattern(pattern)?;
    Some(HatchPattern {
        kind: "pattern".into(),
        angle,
        spacing: 1.0,
        name: Some(found.name.to_owned()),
        scale: Some(size * scale / 1000.0),
        lines: Some(found.lines.clone()),
        gradient: None,
        origin: None,
        tile: None,
    })
}

/// The pattern a wall's layer draws as TS 5319's insulation symbol fitted to its thickness (docs/adr/8014): SN55, one
/// zigzag between the layer's two sides, each vee as wide as half the layer is thick, its points on both faces; not a
/// pattern tiled at a size of its own. Elsewhere (a hatch of its own) SN55 tiles as the library's rows.
pub const FITTED_INSULATION: &str = "SN55";

/// At most this many points in one zigzag: a layer longer than that many vees draws its first ones.
const ZIGZAG_POINTS: usize = 4000;

/// A layer thinner than this on paper (mm) draws no zigzag (docs/adr/8014): at 1:200 a 5 cm insulation is 0.25 mm and
/// its vees would be a smudge; at 1:50 it is 1 mm. TS 5319's note: the representation goes by the drawing's scale.
pub const ZIGZAG_MIN_MM: f64 = 1.0;

/// The point of `line` nearest `p`.
fn nearest_on(line: &[Vec2], p: Vec2) -> Option<Vec2> {
    let mut best: Option<(f64, Vec2)> = None;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            minimum(
                1.0,
                maximum(0.0, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2),
            )
        } else {
            0.0
        };
        let q = Vec2::new(a.x + t * dx, a.y + t * dy);
        let d = hypot(q.x - p.x, q.y - p.y);
        if best.is_none_or(|(e, _)| d < e) {
            best = Some((d, q));
        }
    }
    best.map(|(_, q)| q)
}

/// The point `s` along `line` (its chords), and the line's whole length with `s` beyond it.
fn along(line: &[Vec2], s: f64) -> Option<Vec2> {
    let mut left = s;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = hypot(b.x - a.x, b.y - a.y);
        if left <= len {
            let k = if len > 0.0 { left / len } else { 0.0 };
            return Some(Vec2::new(a.x + k * (b.x - a.x), a.y + k * (b.y - a.y)));
        }
        left -= len;
    }
    None
}

/// TS 5319's SN55 between a layer's sides (docs/adr/8014): for each stretch of the first side, points every half its
/// thickness along it, every other one moved to its foot on the second side; the thickness is measured at the stretch's
/// middle. None for a stretch with no second side beside it, or thinner than `least`.
fn zigzags(first: &[Stroke], second: &[Stroke], least: f64) -> Vec<Shape> {
    let others: Vec<Vec<Vec2>> = second.iter().map(|s| s.line.outline(s.closed)).collect();
    let foot = |p: Vec2| -> Option<Vec2> {
        others
            .iter()
            .filter_map(|o| nearest_on(o, p))
            .min_by(|a, b| hypot(a.x - p.x, a.y - p.y).total_cmp(&hypot(b.x - p.x, b.y - p.y)))
    };
    let mut out = Vec::new();
    for st in first {
        let line = st.line.outline(st.closed);
        let length: f64 = line
            .windows(2)
            .map(|w| hypot(w[1].x - w[0].x, w[1].y - w[0].y))
            .sum();
        let Some(middle) = along(&line, length / 2.0) else {
            continue;
        };
        let Some(across) = foot(middle) else {
            continue;
        };
        let thick = hypot(across.x - middle.x, across.y - middle.y);
        // At the limit it draws (a 5 cm layer at 1:50), the measured thickness a hair under it.
        if thick <= 1e-6 || thick < least * (1.0 - 1e-9) || length <= thick / 2.0 {
            continue;
        }
        let step = thick / 2.0;
        let n = f64::floor(length / step) as usize;
        let mut pts = Vec::with_capacity(n.min(ZIGZAG_POINTS) + 1);
        for k in 0..=n.min(ZIGZAG_POINTS) {
            let Some(p) = along(&line, k as f64 * step) else {
                break;
            };
            pts.push(if k % 2 == 1 { foot(p).unwrap_or(p) } else { p });
        }
        if pts.len() >= 3 {
            out.push(Shape::Polyline {
                pts: Coords::plane(pts),
                bulges: None,
                holes: None,
                parts: None,
                closed: false,
                widths: None,
            });
        }
    }
    out
}

fn piece(shape: Shape, color: Option<String>, edge: Option<&ComponentEdge>) -> Piece {
    let edge = edge.cloned().unwrap_or_default();
    Piece {
        shape,
        color: edge.color.or(color),
        line_weight: edge.line_weight,
        by_layer: Vec::new(),
        gates: Vec::new(),
        stroke: PieceStroke {
            line_type: edge.line_type,
            ..PieceStroke::default()
        },
        attribute: None,
        annotation_origin: None,
    }
}

/// A boundary between two materials (docs/adr/8009): ISO 128-23's narrow line (01.1.1), half the wall's pen, unless its
/// component's edge gives a weight of its own.
fn boundary(shape: Shape, edge: Option<&ComponentEdge>) -> Piece {
    let mut p = piece(shape, None, edge);
    if p.line_weight.is_none() {
        p.stroke.weight_scale = Some(0.5);
    }
    p
}

/// A piece of one of the wall's lines: an open stretch, or the whole line of a closed wall.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub line: Line,
    pub closed: bool,
}

/// What a wall draws, whatever the detail (docs/adr/0340 §2): its lines as the joins left them, the lines across its
/// free ends, each component's band and the body between its faces, each in its pieces. A wall on its own is its
/// whole lines, caps at both ends of an open wall (unless they are open) and one band each; `geom::wall_join` cuts,
/// extends and interrupts them where walls meet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    /// Each of the wall's lines (`boundaries`' order), its pieces.
    pub lines: Vec<Vec<Stroke>>,
    pub caps: Vec<(Vec2, Vec2)>,
    /// Each component's band, its pieces; none when the components do not fit.
    pub bands: Vec<Vec<Body>>,
    /// The body between the faces, its pieces.
    pub fill: Vec<Body>,
    /// A niche's back and a flue's sides inside the wall where none of its lines runs (docs/adr/0719 §3), drawn as its
    /// faces are.
    pub recesses: Vec<Stroke>,
    /// Where its turning layers close across a free end or a jamb (docs/adr/0771 §3): the component each belongs to
    /// (drawn when that component is) and the line.
    pub closures: Vec<(usize, Line)>,
    /// The intervals along its base line its openings go through in plan (docs/adr/8129: a curtain wall's glass and the
    /// mullions inside a door or a window stop there).
    pub openings: Vec<(f64, f64)>,
}

/// A wall's drawing on its own, or why it cannot be drawn.
pub fn drawn(pts: &[Vec2], bulges: Option<&[f64]>, spec: &Spec) -> Result<Drawn, String> {
    let all = lines(pts, bulges, spec)?;
    // Layers that turn at its free ends (docs/adr/0771 §3) are the solver's: a wall on its own turns as in a drawing.
    if spec.components.iter().any(|c| c.wrap) {
        let one = [crate::geom::wall_join::WallIn { pts, bulges, spec }];
        if let Some(Some(d)) = crate::geom::wall_join::solve(&one, None)
            .drawn
            .into_iter()
            .next()
        {
            return Ok(d);
        }
    }
    Ok(drawn_of(&all, spec))
}

/// The drawing of a wall's own lines.
pub fn drawn_of(all: &[Line], spec: &Spec) -> Drawn {
    let closed = spec.closed;
    let (left, right) = (&all[0], &all[all.len() - 1]);
    let mut caps = Vec::new();
    if !closed && !spec.caps_open {
        caps.push((left.pts[0], right.pts[0]));
        caps.push((left.pts[left.pts.len() - 1], right.pts[right.pts.len() - 1]));
    }
    let bands = if all.len() == spec.components.len() + 1 {
        (0..spec.components.len())
            .map(|k| vec![band(&all[k], &all[k + 1], closed)])
            .collect()
    } else {
        Vec::new()
    };
    Drawn {
        lines: all
            .iter()
            .map(|l| {
                vec![Stroke {
                    line: l.clone(),
                    closed,
                }]
            })
            .collect(),
        caps,
        bands,
        fill: vec![band(left, right, closed)],
        recesses: Vec::new(),
        closures: Vec::new(),
        openings: Vec::new(),
    }
}

/// The wall's pieces at `view`, hatches and fill first, then its lines; or why it cannot be drawn.
pub fn pieces(
    pts: &[Vec2],
    bulges: Option<&[f64]>,
    spec: &Spec,
    view: View,
) -> Result<Vec<Piece>, String> {
    Ok(pieces_of(&drawn(pts, bulges, spec)?, pts, spec, view))
}

/// A drawing's pieces at `view`, hatches and fill first, then its lines.
pub fn pieces_of(d: &Drawn, pts: &[Vec2], spec: &Spec, view: View) -> Vec<Piece> {
    if let Some(grid) = crate::geom::curtain::grid_of(spec.curtain.as_ref()) {
        return curtain_pieces(d, pts, spec, grid);
    }
    let mut out = Vec::new();
    let shown = |c: &Component| view.detail >= Detail::Standard && view.detail >= c.detail;
    let comps = if d.bands.len() == spec.components.len() {
        &spec.components[..]
    } else {
        &[]
    };
    let hatch =
        |ring: &Vec<Vec2>, holes: &Option<Vec<Vec<Vec2>>>, pattern: HatchPattern| Shape::Hatch {
            ring: ring.clone(),
            holes: holes.clone(),
            pattern: Box::new(pattern),
            assoc: None,
            boundary: None,
            z: None,
        };
    if view.detail == Detail::Schematic {
        if let Some(fill) = &spec.fill {
            for (ring, holes) in &d.fill {
                out.push(piece(
                    hatch(ring, holes, HatchPattern::user("solid", 0.0, 1.0)),
                    Some(fill.clone()),
                    None,
                ));
            }
        }
    } else {
        let turn = first_direction(pts);
        for (k, c) in comps.iter().enumerate() {
            let Some(fill) = c.hatch.as_ref().filter(|_| shown(c)) else {
                continue;
            };
            // TS 5319's insulation fitted to the layer (docs/adr/8014): a zigzag between its sides, the narrow line.
            if fill.pattern.eq_ignore_ascii_case(FITTED_INSULATION)
                && let (Some(first), Some(second)) = (d.lines.get(k), d.lines.get(k + 1))
            {
                for z in zigzags(first, second, ZIGZAG_MIN_MM * view.scale / 1000.0) {
                    let mut symbol = boundary(z, c.edge.as_ref());
                    symbol.stroke.symbol = true;
                    out.push(symbol);
                }
                continue;
            }
            let Some(pattern) = hatch_of(fill, turn, view.scale) else {
                continue;
            };
            for (ring, holes) in &d.bands[k] {
                out.push(piece(
                    hatch(ring, holes, pattern.clone()),
                    fill.color.clone(),
                    None,
                ));
            }
        }
    }
    let last = d.lines.len() - 1;
    for k in [0, last] {
        for st in &d.lines[k] {
            out.push(piece(st.line.shape(st.closed), None, None));
        }
    }
    for &(a, b) in &d.caps {
        out.push(piece(
            Shape::Line {
                a,
                b,
                za: None,
                zb: None,
            },
            None,
            None,
        ));
    }
    for st in &d.recesses {
        out.push(piece(st.line.shape(st.closed), None, None));
    }
    for (c, line) in &d.closures {
        if comps.get(*c).is_some_and(shown) {
            out.push(boundary(line.shape(false), comps[*c].edge.as_ref()));
        }
    }
    for k in 1..comps.len() {
        if shown(&comps[k - 1]) && shown(&comps[k]) {
            let edge = comps[k - 1].edge.as_ref().or(comps[k].edge.as_ref());
            for st in &d.lines[k] {
                out.push(boundary(st.line.shape(st.closed), edge));
            }
        }
    }
    out
}

/// A curtain wall in plan (docs/adr/8070 §7): its faces and ends as a wall's, its glass a line down its middle, and its
/// mullions, each a frame's face wide and as deep as the wall, on the grid's lines of each straight stretch.
fn curtain_pieces(
    d: &Drawn,
    pts: &[Vec2],
    spec: &Spec,
    (spacing, _, face): (f64, f64, f64),
) -> Vec<Piece> {
    let mut out = Vec::new();
    let last = d.lines.len().saturating_sub(1);
    for k in [0, last] {
        for st in d.lines.get(k).into_iter().flatten() {
            out.push(piece(st.line.shape(st.closed), None, None));
        }
    }
    for &(a, b) in &d.caps {
        out.push(piece(
            Shape::Line {
                a,
                b,
                za: None,
                zb: None,
            },
            None,
            None,
        ));
    }
    let left = left_face(spec);
    let right = left - spec.width;
    let middle = (left + right) / 2.0;
    let glass = line_at(pts, None, spec.closed, middle).ok();
    // Its doors and windows (docs/adr/8129): the glass stops at their jambs, the mullions inside them are not there.
    let inside = |s: f64| {
        d.openings
            .iter()
            .any(|&(s0, s1)| s > s0 + 1e-9 && s < s1 - 1e-9)
    };
    if d.openings.is_empty()
        && let Some(glass) = &glass
    {
        out.push(piece(glass.shape(spec.closed), None, None));
    }
    let n = pts.len();
    let stretches = if spec.closed { n } else { n.saturating_sub(1) };
    let mut start = 0.0;
    for i in 0..stretches {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let length = hypot(b.x - a.x, b.y - a.y);
        if length <= 1e-9 {
            continue;
        }
        let u = Vec2::new((b.x - a.x) / length, (b.y - a.y) / length);
        let normal = Vec2::new(-u.y, u.x);
        let at = |s: f64, off: f64| {
            Vec2::new(
                a.x + u.x * s + normal.x * off,
                a.y + u.y * s + normal.y * off,
            )
        };
        // The glass along this stretch, from corner to corner of its line, less the openings on it.
        if !d.openings.is_empty()
            && let Some(g) = &glass
            && let (Some(&g0), Some(&g1)) = (g.pts.get(i), g.pts.get((i + 1) % g.pts.len()))
        {
            // Its corners' places along the stretch (a mitre runs past or short of the stretch's end).
            let (t0, t1) = (
                (g0.x - a.x) * u.x + (g0.y - a.y) * u.y,
                (g1.x - a.x) * u.x + (g1.y - a.y) * u.y,
            );
            let mut cuts: Vec<(f64, f64)> = d
                .openings
                .iter()
                .map(|&(s0, s1)| (s0 - start, s1 - start))
                .filter(|&(s0, s1)| s1 > t0 && s0 < t1)
                .collect();
            cuts.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut from = (t0, g0);
            for (s0, s1) in cuts {
                if s0 > from.0 + 1e-9 {
                    out.push(piece(
                        Shape::Line {
                            a: from.1,
                            b: at(s0, middle),
                            za: None,
                            zb: None,
                        },
                        None,
                        None,
                    ));
                }
                if s1 >= t1 {
                    from = (t1, g1);
                    break;
                }
                from = (s1, at(s1, middle));
            }
            if t1 > from.0 + 1e-9 {
                out.push(piece(
                    Shape::Line {
                        a: from.1,
                        b: g1,
                        za: None,
                        zb: None,
                    },
                    None,
                    None,
                ));
            }
        }
        let lines = crate::geom::curtain::divisions(length, spacing);
        for k in 0..lines.len() {
            if inside(start + lines[k]) {
                continue;
            }
            let (s0, s1) = crate::geom::curtain::frame_span(
                &lines,
                k,
                kentos_num::minimum(face, length / 2.0),
            );
            out.push(piece(
                Shape::Polygon {
                    pts: Coords::plane(vec![
                        at(s0, left),
                        at(s1, left),
                        at(s1, right),
                        at(s0, right),
                    ]),
                    bulges: None,
                    holes: None,
                    parts: None,
                },
                None,
                None,
            ));
        }
        start += length;
    }
    out
}

/// The wall's base line as a polyline (what its grips, its stretch and its transforms act on).
pub fn path_shape(pts: &[Vec2], bulges: Option<&[f64]>, closed: bool) -> Shape {
    Shape::Polyline {
        pts: Coords::plane(pts.to_vec()),
        bulges: bulges.map(<[f64]>::to_vec),
        holes: None,
        parts: None,
        closed,
        widths: None,
    }
}

/// A wall's base line, or none for another kind.
pub fn path_of(shape: &Shape) -> Option<Shape> {
    match shape {
        Shape::Wall { pts, bulges, wall } => Some(path_shape(pts, bulges.as_deref(), wall.closed)),
        _ => None,
    }
}

/// `wall` along another base line (a polyline, what an edit of its path gave), its other fields kept; none when
/// `path` is no polyline.
pub fn with_path(wall: &Shape, path: Shape) -> Option<Shape> {
    let (Shape::Wall { wall: spec, .. }, Shape::Polyline { pts, bulges, .. }) = (wall, path) else {
        return None;
    };
    let n = pts.len();
    let bulges = bulges.filter(|b| has_bulges(Some(b))).map(|mut b| {
        b.resize(n, 0.0);
        b
    });
    // A wall's base line is in plan: its Zs are its level's (docs/adr/9407 §2).
    Some(Shape::Wall {
        pts: pts.into_parts().0,
        bulges,
        wall: spec.clone(),
    })
}

/// The spec with every length times `s` (`s` > 0): width, offset, thicknesses.
pub fn scaled(spec: &Spec, s: f64) -> Spec {
    let mut out = spec.clone();
    out.width *= s;
    out.offset *= s;
    for c in &mut out.components {
        if let Some(t) = &mut c.thickness {
            *t *= s;
        }
    }
    out
}

/// The wall's outline as edges: its two faces and, open, its caps; its path's when it cannot be drawn.
pub fn outline_edges(shape: &Shape) -> Vec<crate::geom::intersect::Edge> {
    use crate::geom::bulge::bulge_path_edges;
    use crate::geom::intersect::Edge;
    let Shape::Wall { pts, bulges, wall } = shape else {
        return Vec::new();
    };
    let Ok(all) = lines(pts, bulges.as_deref(), wall) else {
        return bulge_path_edges(pts, bulges.as_deref(), wall.closed);
    };
    let (left, right) = (&all[0], &all[all.len() - 1]);
    let mut out = bulge_path_edges(&left.pts, Some(&left.bulges), wall.closed);
    out.extend(bulge_path_edges(
        &right.pts,
        Some(&right.bulges),
        wall.closed,
    ));
    if !wall.closed && !wall.caps_open {
        out.push(Edge::Seg {
            a: left.pts[0],
            b: right.pts[0],
        });
        out.push(Edge::Seg {
            a: left.pts[left.pts.len() - 1],
            b: right.pts[right.pts.len() - 1],
        });
    }
    out
}

/// A point's distance from a closed ring's edges.
fn near_ring(ring: &[Vec2], p: Vec2) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            hypot(a.x + dx * t - p.x, a.y + dy * t - p.y)
        })
        .fold(f64::INFINITY, minimum)
}

/// The exterior walls among `bodies` (one storey's walls' body rings): those with a corner on the outline of all their
/// bodies together, within a tenth of a millimetre (the plan's dimensions' rule, docs/adr/8026; IFC's `IsExternal`,
/// docs/adr/8047).
pub fn exterior(bodies: &[Vec<Vec2>]) -> Vec<usize> {
    use crate::geom::arrangement::{Area, Ring};
    let areas: Vec<Area> = bodies
        .iter()
        .map(|ring| Area {
            outer: Ring {
                pts: Coords::plane(ring.clone()),
                bulges: None,
            },
            holes: Vec::new(),
        })
        .collect();
    let outlines: Vec<Vec<Vec2>> = crate::geom::region::union_areas(&areas)
        .into_iter()
        .map(|a| crate::entity::polygon_ring(&a.outer.pts, a.outer.bulges.as_deref()))
        .collect();
    (0..bodies.len())
        .filter(|&i| {
            bodies[i]
                .iter()
                .any(|p| outlines.iter().any(|ring| near_ring(ring, *p) <= 1e-4))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// A curtain wall in plan (docs/adr/8070 §7): 6 m along x, 0.15 m deep and centred, at most 1.50 m between
    /// mullions: its two faces, its glass down its middle (y 0) and 5 mullions, each 5 cm along it and as deep as it,
    /// the end ones inside its ends (x 0–0.05 … 5.95–6); no hatch.
    #[test]
    fn a_curtain_wall_draws_its_faces_its_glass_and_its_mullions() {
        let spec = Spec {
            width: 0.15,
            curtain: Some(Json::parse(r#"{"spacing": 1.5, "rows": 1.2}"#).unwrap()),
            ..Spec::default()
        };
        let pts = [v(0.0, 0.0), v(6.0, 0.0)];
        let pieces = pieces(&pts, None, &spec, View::new(Detail::Standard, 50.0)).unwrap();
        assert!(
            !pieces
                .iter()
                .any(|p| matches!(p.shape, Shape::Hatch { .. }))
        );
        let mullions: Vec<(f64, f64)> = pieces
            .iter()
            .filter_map(|p| match &p.shape {
                Shape::Polygon { pts, .. } => {
                    let xs: Vec<f64> = pts.iter().map(|q| q.x).collect();
                    let ys: Vec<f64> = pts.iter().map(|q| q.y).collect();
                    let lo = |v: &[f64]| v.iter().cloned().fold(f64::INFINITY, kentos_num::minimum);
                    let hi = |v: &[f64]| {
                        v.iter()
                            .cloned()
                            .fold(f64::NEG_INFINITY, kentos_num::maximum)
                    };
                    assert!(
                        (lo(&ys) + 0.075).abs() < 1e-12 && (hi(&ys) - 0.075).abs() < 1e-12,
                        "{pts:?}"
                    );
                    Some((lo(&xs), hi(&xs)))
                }
                _ => None,
            })
            .collect();
        let want = [
            (0.0, 0.05),
            (1.475, 1.525),
            (2.975, 3.025),
            (4.475, 4.525),
            (5.95, 6.0),
        ];
        assert_eq!(mullions.len(), want.len(), "{mullions:?}");
        for (got, want) in mullions.iter().zip(want) {
            assert!(
                (got.0 - want.0).abs() < 1e-12 && (got.1 - want.1).abs() < 1e-12,
                "{got:?} {want:?}"
            );
        }
        // The glass: a line along y 0 from end to end.
        assert!(pieces.iter().any(|p| match &p.shape {
            Shape::Polyline { pts, .. } | Shape::Polygon { pts, .. } if pts.len() >= 2 => {
                pts.iter().all(|q| q.y.abs() < 1e-12) && (pts[0].x - 0.0).abs() < 1e-9
            }
            Shape::Line { a, b, .. } => a.y.abs() < 1e-12 && b.y.abs() < 1e-12,
            _ => false,
        }));
    }

    /// A door through the same curtain wall over its second and third bays (docs/adr/8129: 1.525 to 4.475 along it):
    /// the glass stops at its jambs (two lines, 0 to 1.525 and 4.475 to 6), the mullion at 3.00 inside it is not
    /// there (four of five), its faces open there with their jambs.
    #[test]
    fn a_curtain_wall_s_door_stops_its_glass_and_takes_its_mullion_out() {
        let spec = Spec {
            width: 0.15,
            curtain: Some(Json::parse(r#"{"spacing": 1.5, "rows": 1.2}"#).unwrap()),
            ..Spec::default()
        };
        let pts = [v(0.0, 0.0), v(6.0, 0.0)];
        let wall = [crate::geom::wall_join::WallIn {
            pts: &pts,
            bulges: None,
            spec: &spec,
        }];
        let holes = [vec![crate::geom::opening::Hole::through(1.525, 4.475)]];
        let d = crate::geom::wall_join::solve_with(&wall, &holes, None).drawn[0]
            .clone()
            .unwrap();
        assert_eq!(d.openings, vec![(1.525, 4.475)]);
        let pieces = pieces_of(&d, &pts, &spec, View::new(Detail::Standard, 50.0));
        let mullions: Vec<f64> = pieces
            .iter()
            .filter_map(|p| match &p.shape {
                Shape::Polygon { pts, .. } => Some(
                    pts.iter()
                        .map(|q| q.x)
                        .fold(f64::INFINITY, kentos_num::minimum),
                ),
                _ => None,
            })
            .collect();
        assert_eq!(mullions.len(), 4, "{mullions:?}");
        assert!(
            !mullions.iter().any(|x| (x - 2.975).abs() < 1e-9),
            "{mullions:?}"
        );
        let glass: Vec<(f64, f64)> = pieces
            .iter()
            .filter_map(|p| match &p.shape {
                Shape::Line { a, b, .. } if a.y.abs() < 1e-12 && b.y.abs() < 1e-12 => {
                    Some((a.x, b.x))
                }
                _ => None,
            })
            .collect();
        assert_eq!(glass.len(), 2, "{glass:?}");
        assert!(
            (glass[0].0 - 0.0).abs() < 1e-9 && (glass[0].1 - 1.525).abs() < 1e-9,
            "{glass:?}"
        );
        assert!(
            (glass[1].0 - 4.475).abs() < 1e-9 && (glass[1].1 - 6.0).abs() < 1e-9,
            "{glass:?}"
        );
        // Its faces open between the jambs: no face line crosses x 3.
        let crosses = pieces.iter().any(|p| match &p.shape {
            Shape::Polyline { pts, .. } => pts.windows(2).any(|w| {
                (w[0].y - w[1].y).abs() < 1e-12
                    && w[0].y.abs() > 0.07
                    && kentos_num::minimum(w[0].x, w[1].x) < 3.0
                    && kentos_num::maximum(w[0].x, w[1].x) > 3.0
            }),
            _ => false,
        });
        assert!(!crosses);
    }

    fn spec(width: f64, justify: Justify) -> Spec {
        Spec {
            width,
            justify,
            ..Spec::default()
        }
    }

    fn layered() -> Spec {
        let c = |t: Option<f64>, detail: Detail, hatch: Option<&str>| Component {
            thickness: t,
            hatch: hatch.map(|p| ComponentFill {
                pattern: p.into(),
                scale: 1.0,
                angle: 0.0,
                color: None,
            }),
            detail,
            ..Component::default()
        };
        Spec {
            width: 0.25,
            components: vec![
                c(Some(0.02), Detail::Detailed, None),
                c(None, Detail::Standard, Some("ANSI31")),
                c(Some(0.05), Detail::Standard, Some("ANSI37")),
                c(Some(0.03), Detail::Detailed, None),
            ],
            fill: Some("#5A5A5A".into()),
            ..Spec::default()
        }
    }

    #[test]
    fn the_faces_lie_where_the_justification_puts_them() {
        assert_eq!(boundaries(&spec(0.2, Justify::Center)), [0.1, -0.1]);
        assert_eq!(boundaries(&spec(0.2, Justify::Left)), [0.0, -0.2]);
        assert_eq!(boundaries(&spec(0.2, Justify::Right)), [0.2, 0.0]);
        let mut s = spec(0.2, Justify::Left);
        s.offset = 0.05;
        assert_eq!(boundaries(&s), [0.05, 0.05 - 0.2]);
        let b = boundaries(&layered());
        assert_eq!(b.len(), 5);
        assert!((b[1] - 0.105).abs() < 1e-15 && (b[3] - -0.095).abs() < 1e-15);
    }

    #[test]
    fn a_straight_wall_is_its_faces_and_its_caps() {
        let p = [v(0.0, 0.0), v(4.0, 0.0)];
        let got = pieces(&p, None, &spec(0.2, Justify::Center), View::default()).unwrap();
        assert_eq!(got.len(), 4);
        let Shape::Polyline { pts, .. } = &got[0].shape else {
            panic!()
        };
        assert_eq!(pts.xy(), [v(0.0, 0.1), v(4.0, 0.1)]);
        let Shape::Line { a, b, .. } = &got[3].shape else {
            panic!()
        };
        assert_eq!((*a, *b), (v(4.0, 0.1), v(4.0, -0.1)));
    }

    #[test]
    fn the_faces_take_the_whole_pen_and_the_boundaries_between_materials_half() {
        // docs/adr/8009: ISO 128-23 draws the outline of what is cut wide (01.2.1) and a boundary between materials
        // narrow (01.1.1), half the wide (Table 2).
        let p = [v(0.0, 0.0), v(5.0, 0.0)];
        let got = pieces(&p, None, &layered(), View::new(Detail::Detailed, 20.0)).unwrap();
        let lines: Vec<&Piece> = got
            .iter()
            .filter(|x| !matches!(x.shape, Shape::Hatch { .. }))
            .collect();
        let whole = lines
            .iter()
            .filter(|x| x.stroke.weight_scale.is_none())
            .count();
        let half = lines
            .iter()
            .filter(|x| x.stroke.weight_scale == Some(0.5))
            .count();
        assert_eq!(
            (whole, half),
            (4, 3),
            "two faces and two caps whole, three boundaries half"
        );
        // A component's edge with a weight of its own keeps it.
        let mut own = layered();
        own.components[1].edge = Some(ComponentEdge {
            line_weight: Some(0.35),
            ..ComponentEdge::default()
        });
        let got = pieces(&p, None, &own, View::new(Detail::Detailed, 20.0)).unwrap();
        assert!(
            got.iter()
                .any(|x| x.line_weight == Some(0.35) && x.stroke.weight_scale.is_none())
        );
    }

    #[test]
    fn a_corner_is_mitred_on_both_faces() {
        let p = [v(0.0, 0.0), v(4.0, 0.0), v(4.0, 3.0)];
        let ls = lines(&p, None, &spec(0.2, Justify::Center)).unwrap();
        assert_eq!(ls[0].pts[1], v(3.9, 0.1));
        assert_eq!(ls[1].pts[1], v(4.1, -0.1));
    }

    #[test]
    fn the_detail_decides_the_components_lines_and_hatches() {
        let p = [v(0.0, 0.0), v(5.0, 0.0)];
        let count = |detail| {
            let got = pieces(&p, None, &layered(), View::new(detail, 50.0)).unwrap();
            let hatches = got
                .iter()
                .filter(|x| matches!(x.shape, Shape::Hatch { .. }))
                .count();
            (got.len(), hatches)
        };
        // Schematic: the fill, two faces, two caps.
        assert_eq!(count(Detail::Schematic), (5, 1));
        // Standard: brick and insulation hatched, the line between them, faces and caps.
        assert_eq!(count(Detail::Standard), (2 + 4 + 1, 2));
        // Detailed: the same hatches and all three inner lines.
        assert_eq!(count(Detail::Detailed), (2 + 4 + 3, 2));
    }

    #[test]
    fn a_closed_wall_has_no_caps_and_a_hole_in_its_bands() {
        let p = [v(0.0, 0.0), v(4.0, 0.0), v(4.0, 3.0), v(0.0, 3.0)];
        let s = Spec {
            closed: true,
            fill: Some("#000000".into()),
            ..spec(0.2, Justify::Center)
        };
        let got = pieces(&p, None, &s, View::new(Detail::Schematic, 100.0)).unwrap();
        assert_eq!(got.len(), 3);
        let Shape::Hatch { ring, holes, .. } = &got[0].shape else {
            panic!()
        };
        assert!(signed_area(ring).abs() > signed_area(&holes.as_ref().unwrap()[0]).abs());
    }

    #[test]
    fn the_body_s_area_is_exact() {
        let p = [v(0.0, 0.0), v(4.0, 0.0)];
        assert!((area(&p, None, &spec(0.2, Justify::Center)).unwrap() - 0.8).abs() < 1e-12);
        let ring = [v(0.0, 0.0), v(4.0, 0.0), v(4.0, 3.0), v(0.0, 3.0)];
        let s = Spec {
            closed: true,
            ..spec(0.2, Justify::Center)
        };
        // 4.2 × 3.2 less 3.8 × 2.8.
        assert!((area(&ring, None, &s).unwrap() - (13.44 - 10.64)).abs() < 1e-12);
        // A half ring of radius 5, 0.2 wide: half the annulus between 5.1 and 4.9.
        let arc = [v(-5.0, 0.0), v(5.0, 0.0)];
        let want = PI * (5.1 * 5.1 - 4.9 * 4.9) / 2.0;
        assert!(
            (area(&arc, Some(&[-1.0, 0.0]), &spec(0.2, Justify::Center)).unwrap() - want).abs()
                < 1e-12
        );
    }

    #[test]
    fn an_arc_too_tight_for_the_wall_is_refused() {
        // A half circle of radius 0.05 on the left: the left face would be inside its centre.
        let p = [v(0.0, 0.0), v(0.1, 0.0)];
        assert!(lines(&p, Some(&[1.0, 0.0]), &spec(0.2, Justify::Center)).is_err());
    }
}
