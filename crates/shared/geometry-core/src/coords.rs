//! A path's vertices: their places in plan and one Z column (docs/adr/9407 §2). An object is XY or XYZ (the owner's
//! decision, §1): an XY one has no Z at all; every vertex of an XYZ one has a real Z, or, read from old data whose
//! vertices had some without one, its missing Zs marked (§6). The plane's algorithms read [`Coords::xy`] without a copy;
//! the Z column costs nothing for an XY path and one number for a level one.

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
    /// Old data's vertices, some without a Z (missing, docs/adr/9407 §6): one per vertex. Only [`Coords::read`] makes
    /// it; no Z is made up for the missing ones.
    Gaps(Vec<Option<f64>>),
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

    /// A path as [`Coords::read`] finds it, or XY when its Zs are not one per vertex. The contract's paths are read so
    /// until the contract writes each point's Z: their `zs` is checked where it is written (plan/geometri.md GM-26).
    pub fn read_or_plane(xy: Vec<Vec2>, zs: Option<&[Option<f64>]>) -> Coords {
        match zs {
            Some(zs) if zs.len() == xy.len() => Coords::column(xy, zs),
            _ => Coords::plane(xy),
        }
    }

    /// Zs one per vertex (counted before): `Each` when every one is real, else `Gaps` with the missing ones marked.
    fn column(xy: Vec<Vec2>, zs: &[Option<f64>]) -> Coords {
        let real = |z: &Option<f64>| z.filter(|v| v.is_finite());
        if zs.iter().all(|z| real(z).is_some()) {
            let zs = zs.iter().filter_map(real).collect();
            return Coords { xy, z: Z::Each(zs) };
        }
        let zs = zs.iter().map(real).collect();
        Coords { xy, z: Z::Gaps(zs) }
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

    /// Every place moved in plan by `f`; the Zs stay (docs/adr/9407 §7: Taşı, döndür, aynala).
    pub fn map_xy(&mut self, mut f: impl FnMut(Vec2) -> Vec2) {
        for p in &mut self.xy {
            *p = f(*p);
        }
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

// Until each operation gives the vertices it makes their Z (plan/geometri.md GM-22, GM-23), a path an operation builds
// from places alone is XY and `carry_elevations` gives what is written its Zs, as before. These four conversions are
// that bridge and go with GM-23: then the compiler names every place that still builds one.

/// Places alone: an XY path (GM-21 … GM-23's bridge).
impl From<Vec<Vec2>> for Coords {
    fn from(xy: Vec<Vec2>) -> Coords {
        Coords::plane(xy)
    }
}

/// Places alone: an XY path (GM-21 … GM-23's bridge).
impl FromIterator<Vec2> for Coords {
    fn from_iter<I: IntoIterator<Item = Vec2>>(iter: I) -> Coords {
        Coords::plane(iter.into_iter().collect())
    }
}

/// The places alone, the Zs let go (GM-21 … GM-23's bridge).
impl IntoIterator for Coords {
    type Item = Vec2;
    type IntoIter = std::vec::IntoIter<Vec2>;

    fn into_iter(self) -> Self::IntoIter {
        self.xy.into_iter()
    }
}

impl Coords {
    /// The places alone, the Zs let go (GM-21 … GM-23's bridge).
    pub fn into_xy(self) -> Vec<Vec2> {
        self.xy
    }
}

/// The core's JSON reads and writes the places; an object's `zs` stays among its other fields (GM-26 writes `z` on each
/// point).
impl crate::api::json::FromJson for Coords {
    fn from_json(v: &crate::api::json::Json) -> Result<Coords, String> {
        Ok(Coords::plane(Vec::<Vec2>::from_json(v)?))
    }
}

impl crate::api::json::ToJson for Coords {
    fn write_json(&self, out: &mut String) {
        self.xy.write_json(out);
    }
}
