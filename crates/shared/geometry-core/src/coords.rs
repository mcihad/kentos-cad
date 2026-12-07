//! A path's vertices: their places in plan and one Z column (docs/adr/9407 §2). An object is XY or XYZ (the owner's
//! decision, §1): an XY one has no Z at all; every vertex of an XYZ one has a real Z, or, read from old data whose
//! vertices had some without one, its missing Zs marked (§6). The plane's algorithms read [`Coords::xy`] without a copy;
//! the Z column costs nothing for an XY path and one number for a level one.

use crate::api::json::{FromJson, Json, Nullable, ToJson, field};
use crate::vec2::Vec2;
use kentos_linalg::Vec3;

/// The Z column of a path's vertices.
#[derive(Clone, Debug, PartialEq)]
pub enum Z {
    /// XY: no vertex has a Z.
    None,
    /// Every vertex at this Z: a contour, a drawing's plane at an elevation.
    Level(f64),
    /// One Z per vertex.
    Each(Vec<f64>),
    /// Old data's vertices, some without a Z (missing, docs/adr/9407 §6): one per vertex. [`Coords::read`] makes it,
    /// and an operation keeps it: a vertex made on an edge with a missing end misses its Z too. No Z is made up for the
    /// missing ones; a path left with none missing is `Each`.
    Gaps(Vec<Option<f64>>),
}

/// `a` to `b` at fraction `t` of the way (docs/adr/9407 §3: linear along an edge, by length on a straight one and by
/// angle on an arc): exactly `a` at 0 and `b` at 1; past an end the grade carries on.
pub fn along(a: f64, b: f64, t: f64) -> f64 {
    if t == 0.0 {
        a
    } else if t == 1.0 {
        b
    } else {
        a + (b - a) * t
    }
}

/// An edge's Z at fraction `t` from its ends' `a` and `b` ([`along`]): an end's own at the end, even when the other
/// end's is missing; none between them then (docs/adr/9407 §6: no Z is made up).
pub fn between(a: Option<f64>, b: Option<f64>, t: f64) -> Option<f64> {
    if t == 0.0 {
        return a;
    }
    if t == 1.0 {
        return b;
    }
    Some(along(a?, b?, t))
}

/// The Z at place `p` of the straight edge `a` → `b` whose ends' Zs are `za` and `zb` (docs/adr/9407 §3): by the
/// fraction of `p`'s foot along it ([`between`]), an end's own at the end; past an end the grade carries on. An edge
/// without length gives `za`.
pub fn z_on_segment(a: Vec2, b: Vec2, za: Option<f64>, zb: Option<f64>, p: Vec2) -> Option<f64> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let dd = dx * dx + dy * dy;
    if dd == 0.0 {
        return za;
    }
    between(za, zb, ((p.x - a.x) * dx + (p.y - a.y) * dy) / dd)
}

/// The Z of a vertex put at place `p` in the straight edge `a` → `b`: on the edge (a micrometre,
/// [`kentos_num::tol::TOUCH`]) the edge's there ([`z_on_segment`]); off it none. A place off the edge is the user's, as a
/// drawn point is, and a Z given it would be made up (docs/adr/0160 §4, 9407 decisions 8 and 10).
pub fn z_put_on_segment(
    a: Vec2,
    b: Vec2,
    za: Option<f64>,
    zb: Option<f64>,
    p: Vec2,
) -> Option<f64> {
    if crate::geometry::dist_to_segment(p, a, b) > kentos_num::tol::TOUCH.metres() {
        return None;
    }
    z_on_segment(a, b, za, zb, p)
}

/// Why vertices and Zs do not make a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordsError {
    /// The Zs are not one per vertex.
    Count { vertices: usize, zs: usize },
    /// A Z is not a finite number: the first vertex it is at.
    NotFinite(usize),
}

/// A path's vertices and their Z column: `Each`'s and `Gaps`' one per vertex, every Z finite.
#[derive(Clone, Debug, PartialEq)]
pub struct Coords {
    xy: Vec<Vec2>,
    z: Z,
}

impl Coords {
    /// An XY path.
    pub fn plane(xy: Vec<Vec2>) -> Coords {
        Coords { xy, z: Z::None }
    }

    /// An XYZ path whose vertices are all at `z`.
    pub fn level(xy: Vec<Vec2>, z: f64) -> Result<Coords, CoordsError> {
        if !z.is_finite() {
            return Err(CoordsError::NotFinite(0));
        }
        Ok(Coords { xy, z: Z::Level(z) })
    }

    /// The vertices of an object in a level plane (a circle's, an arc's: docs/adr/9407 decision 18): at its `z`, or an
    /// XY path when it has none. A plane's Z is finite where it is read; one that is not makes no Z either.
    pub fn level_or_plane(xy: Vec<Vec2>, z: Option<f64>) -> Coords {
        match z.filter(|z| z.is_finite()) {
            Some(z) => Coords { xy, z: Z::Level(z) },
            None => Coords::plane(xy),
        }
    }

    /// An XYZ path, a Z per vertex.
    pub fn each(xy: Vec<Vec2>, zs: Vec<f64>) -> Result<Coords, CoordsError> {
        if zs.len() != xy.len() {
            return Err(CoordsError::Count {
                vertices: xy.len(),
                zs: zs.len(),
            });
        }
        if let Some(at) = zs.iter().position(|z| !z.is_finite()) {
            return Err(CoordsError::NotFinite(at));
        }
        Ok(Coords { xy, z: Z::Each(zs) })
    }

    /// A path as a reader finds it (docs/adr/9407 §6): no Zs, an XY path; Zs, one per vertex, an XYZ path, and a vertex
    /// whose Z is none or not finite has a missing one (the path keeps it marked, `Z::Gaps`).
    pub fn read(xy: Vec<Vec2>, zs: Option<Vec<Option<f64>>>) -> Result<Coords, CoordsError> {
        let Some(zs) = zs else {
            return Ok(Coords::plane(xy));
        };
        if zs.len() != xy.len() {
            return Err(CoordsError::Count {
                vertices: xy.len(),
                zs: zs.len(),
            });
        }
        Ok(Coords::column(xy, &zs))
    }

    /// A path as [`Coords::read`] finds it, or XY when its Zs are not one per vertex (docs/adr/9407 decision 6: such
    /// Zs are no path's; the contract writes them so, without a `z`).
    pub fn read_or_plane(xy: Vec<Vec2>, zs: Option<&[Option<f64>]>) -> Coords {
        match zs {
            Some(zs) if zs.len() == xy.len() => Coords::column(xy, zs),
            _ => Coords::plane(xy),
        }
    }

    /// Zs one per vertex (counted before): `Each` when every one is real, else `Gaps` with the missing ones marked.
    fn column(xy: Vec<Vec2>, zs: &[Option<f64>]) -> Coords {
        Coords {
            xy,
            z: Coords::column_of(zs),
        }
    }

    fn column_of(zs: &[Option<f64>]) -> Z {
        let real = |z: &Option<f64>| z.filter(|v| v.is_finite());
        if zs.iter().all(|z| real(z).is_some()) {
            return Z::Each(zs.iter().filter_map(real).collect());
        }
        Z::Gaps(zs.iter().map(real).collect())
    }

    /// A line's two ends with their Zs (`za`, `zb`): XY when neither has one.
    pub fn ends(a: Vec2, b: Vec2, za: Option<f64>, zb: Option<f64>) -> Coords {
        if za.is_none() && zb.is_none() {
            return Coords::plane(vec![a, b]);
        }
        Coords::column(vec![a, b], &[za, zb])
    }

    /// An empty path in `like`'s dimension, for an operation to build with [`Coords::push`]: XY, at its level, or a Z
    /// per vertex.
    pub fn begin(like: &Z, capacity: usize) -> Coords {
        let z = match like {
            Z::None => Z::None,
            Z::Level(z) => Z::Level(*z),
            Z::Each(_) | Z::Gaps(_) => Z::Each(Vec::with_capacity(capacity)),
        };
        Coords {
            xy: Vec::with_capacity(capacity),
            z,
        }
    }

    /// The vertices' places in plan, without a copy.
    pub fn xy(&self) -> &[Vec2] {
        &self.xy
    }

    /// The places, as a vector's slice is read.
    pub fn as_slice(&self) -> &[Vec2] {
        &self.xy
    }

    /// Vertex `i` moved in plan to `p`; its Z stays (docs/adr/9407 §3: a plane grip keeps the vertex's Z).
    pub fn set(&mut self, i: usize, p: Vec2) {
        self.xy[i] = p;
    }

    /// The Z column.
    pub fn z(&self) -> &Z {
        &self.z
    }

    pub fn len(&self) -> usize {
        self.xy.len()
    }

    pub fn is_empty(&self) -> bool {
        self.xy.is_empty()
    }

    /// Whether it is XYZ (its missing Zs, if any, included).
    pub fn has_z(&self) -> bool {
        !matches!(self.z, Z::None)
    }

    /// Vertex `i`'s Z: none for an XY path, a missing Z or past the end.
    pub fn z_at(&self, i: usize) -> Option<f64> {
        if i >= self.xy.len() {
            return None;
        }
        match &self.z {
            Z::None => None,
            Z::Level(z) => Some(*z),
            Z::Each(zs) => Some(zs[i]),
            Z::Gaps(zs) => zs[i],
        }
    }

    /// How many of an XYZ path's vertices miss their Z.
    pub fn missing(&self) -> usize {
        match &self.z {
            Z::Gaps(zs) => zs.iter().filter(|z| z.is_none()).count(),
            _ => 0,
        }
    }

    /// The Z at fraction `t` of the edge from vertex `i` to vertex `j` (docs/adr/9407 §3), by [`between`]: a vertex's
    /// own at its end of the edge. None on an XY path, and between the ends where one's Z is missing.
    pub fn z_on(&self, i: usize, j: usize, t: f64) -> Option<f64> {
        match &self.z {
            Z::None => None,
            Z::Level(z) => Some(*z),
            Z::Each(_) | Z::Gaps(_) => between(self.z_at(i), self.z_at(j), t),
        }
    }

    /// Vertex `i` in space: none without its Z.
    pub fn point3(&self, i: usize) -> Option<Vec3> {
        let p = *self.xy.get(i)?;
        Some(Vec3::new(p.x, p.y, self.z_at(i)?))
    }

    /// The vertices with their Zs, in order (a slice's `iter` reads the places alone).
    pub fn with_z(&self) -> impl ExactSizeIterator<Item = (Vec2, Option<f64>)> + '_ {
        (0..self.xy.len()).map(|i| (self.xy[i], self.z_at(i)))
    }

    /// The Zs as the contract and the file hold them (docs/adr/0142 §1): none for an XY path; one per vertex, a missing
    /// one none.
    pub fn zs(&self) -> Option<Vec<Option<f64>>> {
        match &self.z {
            Z::None => None,
            Z::Level(z) => Some(vec![Some(*z); self.xy.len()]),
            Z::Each(zs) => Some(zs.iter().copied().map(Some).collect()),
            Z::Gaps(zs) => Some(zs.clone()),
        }
    }

    /// The places and the Z column.
    pub fn into_parts(self) -> (Vec<Vec2>, Z) {
        (self.xy, self.z)
    }

    /// The places and the Zs as the contract and the file hold them ([`Coords::zs`]): what a write back writes.
    pub fn into_written(self) -> (Vec<Vec2>, Option<Vec<Option<f64>>>) {
        let zs = self.zs();
        (self.xy, zs)
    }

    /// Every place moved in plan by `f`; the Zs stay (docs/adr/9407 §7: Taşı, döndür, aynala).
    pub fn map_xy(&mut self, mut f: impl FnMut(Vec2) -> Vec2) {
        for p in &mut self.xy {
            *p = f(*p);
        }
    }

    /// Every Z raised by `by` (a block's insert lifts its pieces by its plane's Z, docs/adr/9407 decision 19): a
    /// missing Z stays missing, an XY path stays XY.
    pub fn raise(&mut self, by: f64) {
        match &mut self.z {
            Z::None => {}
            Z::Level(z) => *z += by,
            Z::Each(zs) => zs.iter_mut().for_each(|z| *z += by),
            Z::Gaps(zs) => zs.iter_mut().flatten().for_each(|z| *z += by),
        }
    }

    /// Whether every Z is finite: a raise may carry one past the largest double (Taşı's `dz`, docs/adr/9407 decision
    /// 34). An XY path has none to lose.
    pub fn z_finite(&self) -> bool {
        match &self.z {
            Z::None => true,
            Z::Level(z) => z.is_finite(),
            Z::Each(zs) => zs.iter().all(|z| z.is_finite()),
            Z::Gaps(zs) => zs.iter().flatten().all(|z| z.is_finite()),
        }
    }

    /// The one Z every vertex has (a ring in a level plane, docs/adr/9407 decision 19): none for an XY path, an empty
    /// one, one with a missing Z or with two Zs that differ.
    pub fn level_z(&self) -> Option<f64> {
        let first = self.z_at(0)?;
        (1..self.xy.len())
            .all(|i| self.z_at(i) == Some(first))
            .then_some(first)
    }

    /// The vertices in the other order, each with its Z (yönü çevir).
    pub fn reverse(&mut self) {
        self.xy.reverse();
        match &mut self.z {
            Z::None | Z::Level(_) => {}
            Z::Each(zs) => zs.reverse(),
            Z::Gaps(zs) => zs.reverse(),
        }
    }

    /// Its vertices turned to start at vertex `k` (a ring's start moved), each Z with its place.
    pub fn rotate_left(&mut self, k: usize) {
        self.xy.rotate_left(k);
        match &mut self.z {
            Z::None | Z::Level(_) => {}
            Z::Each(zs) => zs.rotate_left(k),
            Z::Gaps(zs) => zs.rotate_left(k),
        }
    }

    /// Its first `n` vertices kept, each with its Z (the rest go).
    pub fn truncate(&mut self, n: usize) {
        self.xy.truncate(n);
        match &mut self.z {
            Z::None | Z::Level(_) => {}
            Z::Each(zs) => zs.truncate(n),
            Z::Gaps(zs) => zs.truncate(n),
        }
        self.settle();
    }

    /// `p` put in before vertex `i` (`i` the count: after the last) with the Z the operation that made it gives it
    /// (docs/adr/9407 §3). An XY path stays XY, a level one at its level when `z` is the level; a vertex without a Z
    /// in an XYZ path misses it.
    pub fn insert(&mut self, i: usize, p: Vec2, z: Option<f64>) {
        self.xy.insert(i, p);
        // The column's place for it; its Z is given below.
        match &mut self.z {
            Z::None | Z::Level(_) => {}
            Z::Each(zs) => zs.insert(i, 0.0),
            Z::Gaps(zs) => zs.insert(i, None),
        }
        self.give(i, z);
    }

    /// Vertex `i` moved to `p` with the Z the operation gives it (a side's end where a corner cut it, docs/adr/9407
    /// §3), as [`Coords::insert`] gives it.
    pub fn put(&mut self, i: usize, p: Vec2, z: Option<f64>) {
        self.xy[i] = p;
        self.give(i, z);
        self.settle();
    }

    /// Vertex `i`'s Z, its place in the column already there: an XY path stays XY, a level one at its level while
    /// `z` is the level; none (or one not finite) in an XYZ path is missing.
    fn give(&mut self, i: usize, z: Option<f64>) {
        let z = z.filter(|v| v.is_finite());
        match &mut self.z {
            Z::None => {}
            Z::Level(level) if z == Some(*level) => {}
            Z::Level(level) => {
                let mut zs = vec![Some(*level); self.xy.len()];
                zs[i] = z;
                self.z = Coords::column_of(&zs);
            }
            Z::Each(zs) => match z {
                Some(z) => zs[i] = z,
                None => {
                    let mut gaps: Vec<Option<f64>> = zs.iter().copied().map(Some).collect();
                    gaps[i] = None;
                    self.z = Z::Gaps(gaps);
                }
            },
            Z::Gaps(zs) => zs[i] = z,
        }
    }

    /// `p` after the last vertex, with its Z, as [`Coords::insert`].
    pub fn push(&mut self, p: Vec2, z: Option<f64>) {
        self.insert(self.xy.len(), p, z);
    }

    /// Vertex `i` taken out with its Z: its place.
    pub fn remove(&mut self, i: usize) -> Vec2 {
        match &mut self.z {
            Z::None | Z::Level(_) => {}
            Z::Each(zs) => {
                zs.remove(i);
            }
            Z::Gaps(zs) => {
                zs.remove(i);
            }
        }
        let p = self.xy.remove(i);
        self.settle();
        p
    }

    /// The vertices at `at`, in that order, each with its Z (a path thinned or cleaned).
    pub fn pick(&self, at: &[usize]) -> Coords {
        let xy = at.iter().map(|&i| self.xy[i]).collect();
        let z = match &self.z {
            Z::None => Z::None,
            Z::Level(z) => Z::Level(*z),
            Z::Each(zs) => Z::Each(at.iter().map(|&i| zs[i]).collect()),
            Z::Gaps(zs) => Z::Gaps(at.iter().map(|&i| zs[i]).collect()),
        };
        let mut out = Coords { xy, z };
        out.settle();
        out
    }

    /// A path left with no missing Z is `Each` (its missing ones went with their vertices).
    fn settle(&mut self) {
        if let Z::Gaps(zs) = &self.z
            && zs.iter().all(Option::is_some)
        {
            self.z = Z::Each(zs.iter().flatten().copied().collect());
        }
    }

    /// The places, to move in plan: their count stays, and each vertex keeps its Z (docs/adr/9407 §3).
    pub fn xy_mut(&mut self) -> &mut [Vec2] {
        &mut self.xy
    }

    /// The bytes its vertices take on the heap (what it holds room for).
    pub fn heap_bytes(&self) -> usize {
        let xy = self.xy.capacity() * size_of::<Vec2>();
        xy + match &self.z {
            Z::None | Z::Level(_) => 0,
            Z::Each(zs) => zs.capacity() * size_of::<f64>(),
            Z::Gaps(zs) => zs.capacity() * size_of::<Option<f64>>(),
        }
    }
}

/// The places alone, as the plane's algorithms read them (docs/adr/9407 §2: without a copy).
impl std::ops::Deref for Coords {
    type Target = [Vec2];

    fn deref(&self) -> &[Vec2] {
        &self.xy
    }
}

impl<'a> IntoIterator for &'a Coords {
    type Item = &'a Vec2;
    type IntoIter = std::slice::Iter<'a, Vec2>;

    fn into_iter(self) -> Self::IntoIter {
        self.xy.iter()
    }
}

impl Default for Coords {
    fn default() -> Coords {
        Coords::plane(Vec::new())
    }
}

// No conversion makes a path of places alone or lets its Zs go unseen (plan/geometri.md GM-23): a path is built in its
// dimension (`plane`, `ends`, `begin`, `pick`, `read`), and a write back takes the places and the Zs together
// (`into_written`).

// ── The JSON: a path's points with their Zs (docs/adr/9407 §5 and decision 16) ───────────────────────────────────

/// The words of a list some of whose points have a `z` and some none (the contract's).
pub const MIXED: &str = "Bir nokta listesinin bazı noktalarında z var, bazılarında yok. Z'li listede her nokta z \
                         taşır, Z'si olmayan nokta z: null ile; Z'siz listede hiçbiri taşımaz.";

/// The words of a Z given in a point and in an old field beside it (the contract's).
pub const TWICE: &str = "Bir noktanın kotu iki kez verildi: noktanın z'si ile eski alan (zs, za, zb ya da noktanın \
                         ayrı z'si) birlikte. Kotu yalnız noktaların z'siyle verin.";

/// A point of a list as the JSON gives it: its place, and its `z` when it has the key (`Some(None)`: null, a point
/// without a Z in a list with Zs).
pub fn place(v: &Json) -> Result<(Vec2, Option<Option<f64>>), String> {
    let p = Vec2::from_json(v)?;
    let z = v
        .find("z")
        .map(Option::<f64>::from_json)
        .transpose()
        .map_err(|e| format!("“z”: {e}"))?;
    Ok((p, z))
}

/// A point of a list as the JSON writes it: `{x, y}`, with its `z` when its list has Zs (null for one without).
pub struct Place(pub Vec2, pub Option<Option<f64>>);

impl ToJson for Place {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        field(out, &mut first, "x", &self.0.x);
        field(out, &mut first, "y", &self.0.y);
        if let Some(z) = &self.1 {
            field(out, &mut first, "z", &Nullable(z));
        }
        out.push('}');
    }
}

/// A list's Zs from its points' `z` keys and the old fields beside them, one each: the points' when every one has the
/// key, the old ones when none has; a list some of whose points have it is [`MIXED`], a point's beside an old one
/// [`TWICE`].
pub fn list_zs(
    keys: &[Option<Option<f64>>],
    old: &[Option<f64>],
) -> Result<Vec<Option<f64>>, String> {
    let with = keys.iter().filter(|k| k.is_some()).count();
    if with == 0 {
        return Ok(old.to_vec());
    }
    if with < keys.len() {
        return Err(MIXED.into());
    }
    if old.iter().any(Option::is_some) {
        return Err(TWICE.into());
    }
    Ok(keys.iter().map(|k| k.flatten()).collect())
}

/// A path as the JSON gives it, `pts` with the old `zs` beside them: the points' Zs, or the old ones when the points
/// have none (an XY path when they are not one per vertex, docs/adr/9407 decision 6); both are [`TWICE`].
pub fn read_written(pts: &Json, zs: &Json) -> Result<Coords, String> {
    let path = Coords::from_json(pts).map_err(|e| format!("“pts”: {e}"))?;
    let old = Option::<Vec<Option<f64>>>::from_json(zs).map_err(|e| format!("“zs”: {e}"))?;
    match old {
        None => Ok(path),
        Some(_) if path.has_z() => Err(TWICE.into()),
        Some(zs) => Ok(Coords::read_or_plane(path.xy, Some(&zs))),
    }
}

/// A list of points: `{x, y}` each for an XY path, `{x, y, z}` each for one with Zs (null for a vertex without one,
/// read as a missing Z). A list some of whose points have a `z` and some none is refused ([`MIXED`]).
impl FromJson for Coords {
    fn from_json(v: &Json) -> Result<Coords, String> {
        let Json::Arr(items) = v else {
            return Vec::<Vec2>::from_json(v).map(Coords::plane);
        };
        let mut xy = Vec::with_capacity(items.len());
        let mut zs: Option<Vec<Option<f64>>> = None;
        for item in items {
            let (p, z) = place(item)?;
            if xy.is_empty() && z.is_some() {
                zs = Some(Vec::with_capacity(items.len()));
            }
            match (&mut zs, z) {
                (Some(zs), Some(z)) => zs.push(z),
                (None, None) => {}
                _ => return Err(MIXED.into()),
            }
            xy.push(p);
        }
        Ok(match zs {
            Some(zs) => Coords::column(xy, &zs),
            None => Coords::plane(xy),
        })
    }
}

/// An XY path's points `{x, y}`; an XYZ one's `{x, y, z}` each, null for a missing Z.
impl ToJson for Coords {
    fn write_json(&self, out: &mut String) {
        if !self.has_z() {
            return self.xy.write_json(out);
        }
        out.push('[');
        for (i, (p, z)) in self.with_z().enumerate() {
            if i > 0 {
                out.push(',');
            }
            Place(p, Some(z)).write_json(out);
        }
        out.push(']');
    }
}
