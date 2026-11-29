//! The .shp main file (ESRI Shapefile Technical Description, July 1998):
//! a 100-byte header, then records of one shape each. Every length is
//! checked against the bytes there are, so no file can make the reader
//! read past its end or allocate what it does not hold.
//!
//! Points keep their height (PointZ, MultiPointZ) and so does every vertex
//! of a line or an area (PolyLineZ, PolygonZ; docs/adr/0142): a Z that is
//! not a number is a vertex without an elevation, and said. A line's M
//! values (PolyLineM, PolyLineZ's M block) are its vertices' measures
//! (docs/adr/0224): one below −10³⁸ (the specification's “no data”) or not
//! a number is a vertex without one. A point's and an area's M values are
//! dropped, and said: only a route has measures. An area's rings are sorted as the
//! specification defines them: clockwise rings are outlines,
//! counter-clockwise ones holes of the first outline that contains them (the
//! rules, which the independent reader in tools/formats/gis.py follows too,
//! are in docs/adr/0046). A record is one object: several outlines are an
//! area's parts (docs/adr/0143), several parts of a PolyLine a polyline's
//! and the points of a MultiPoint one object's (docs/adr/0174), in the
//! record's order.

use crate::Fault;
use kentos_contracts::Vec2;

use crate::gis::{Ring, Shape, open_ring, shoelace};

/// The main file's header.
pub struct Header {
    pub shape_type: i32,
    pub version: i32,
}

/// What reading the records found that the report says (per file).
#[derive(Default)]
pub struct Found {
    /// Records of lines or areas with a Z that is not a number (that vertex has no elevation).
    pub z_missing: u32,
    /// Areas whose closing point held another Z than the first point (the first's is kept).
    pub closing_z: u32,
    /// Records of points or areas with M values (dropped: only a line has measures).
    pub m: u32,
    /// Records shorter than their shape needs.
    pub short: u32,
    /// Records whose parts are out of order or out of range.
    pub bad_parts: u32,
    /// Points, parts or areas with a coordinate that is not a finite number.
    pub not_finite: u32,
    /// Lines of fewer than two points; rings of fewer than three or of no area.
    pub short_parts: u32,
    pub short_rings: u32,
    /// Holes no outline contains, read as areas of their own.
    pub lone_holes: u32,
    /// Area records without a clockwise ring, every ring read as an outline.
    pub no_outline: u32,
    /// MultiPatch records (3D surfaces), and records of unknown types.
    pub multipatch: u32,
    pub unknown: u32,
}

pub fn type_name(t: i32) -> String {
    match t {
        0 => "Null".into(),
        1 => "Point".into(),
        3 => "PolyLine".into(),
        5 => "Polygon".into(),
        8 => "MultiPoint".into(),
        11 => "PointZ".into(),
        13 => "PolyLineZ".into(),
        15 => "PolygonZ".into(),
        18 => "MultiPointZ".into(),
        21 => "PointM".into(),
        23 => "PolyLineM".into(),
        25 => "PolygonM".into(),
        28 => "MultiPointM".into(),
        31 => "MultiPatch".into(),
        other => format!("bilinmeyen tür {other}"),
    }
}

fn i32_be(b: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn i32_le(b: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn f64_le(b: &[u8], at: usize) -> Option<f64> {
    Some(f64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Reads the header of a .shp (or .shx) file.
pub fn header(b: &[u8], what: &str) -> Result<Header, Fault> {
    if b.len() < 100 {
        return Err(Fault::Broken(format!(
            "“{what}” dosyası 100 baytlık başlıktan kısa ({} bayt): Shapefile değil ya da yarım kalmış.",
            b.len()
        )));
    }
    if i32_be(b, 0) != Some(9994) {
        return Err(Fault::NotThisFormat(format!(
            "“{what}” bir Shapefile dosyası değil (dosya kodu 9994 değil). Katmanın .shp, .shx ve .dbf dosyalarını seçin."
        )));
    }
    Ok(Header {
        shape_type: i32_le(b, 32).unwrap_or(0),
        version: i32_le(b, 28).unwrap_or(0),
    })
}

/// The records of a .shp file in order: each one's content, until the file
/// ends or a record claims more bytes than follow (then `cut` says where).
pub struct Records<'a> {
    b: &'a [u8],
    at: usize,
    /// The byte where reading stopped because a record ran past the end.
    pub cut: Option<usize>,
}

impl<'a> Records<'a> {
    pub fn new(shp: &'a [u8]) -> Records<'a> {
        Records {
            b: shp,
            at: 100,
            cut: None,
        }
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        if self.cut.is_some() || self.at + 8 > self.b.len() {
            return None;
        }
        // Content length in 16-bit words, big-endian, after the record number.
        let words = i32_be(self.b, self.at + 4)?;
        let len = usize::try_from(words).ok().and_then(|w| w.checked_mul(2));
        let start = self.at + 8;
        match len.and_then(|l| start.checked_add(l)) {
            Some(end) if end <= self.b.len() => {
                self.at = end;
                self.b.get(start..end)
            }
            _ => {
                self.cut = Some(self.at);
                None
            }
        }
    }
}

fn point(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

/// Below this an M value is “no data” (the specification: any value less than −10³⁸).
const NO_DATA: f64 = -1e38;

/// Bytes a record needs up to its point list, given counts (None: out of range).
fn need(base: usize, parts: usize, points: usize) -> Option<usize> {
    base.checked_add(parts.checked_mul(4)?)?
        .checked_add(points.checked_mul(16)?)
}

/// The shapes of one record's content, in the order they come.
pub fn shapes(c: &[u8], out: &mut Vec<Shape>, found: &mut Found) {
    let Some(t) = i32_le(c, 0) else {
        found.short += 1;
        return;
    };
    let z_type = matches!(t, 11 | 13 | 15 | 18);
    let m_type = matches!(t, 21 | 23 | 25 | 28);
    // After the points: a Z type's Z block (range and one value a point), then its M
    // block, which may be missing; an M type's M block, which may not.
    let block = |end: usize, n: usize| -> Option<usize> {
        n.checked_mul(8)
            .and_then(|b| end.checked_add(16)?.checked_add(b))
    };
    match t {
        0 => {}
        1 | 11 | 21 => {
            // x, y; PointZ: z [, m]; PointM: m
            let need_len = if t == 1 { 20 } else { 28 };
            if c.len() < need_len {
                found.short += 1;
                return;
            }
            let (Some(x), Some(y)) = (f64_le(c, 4), f64_le(c, 12)) else {
                found.short += 1;
                return;
            };
            let z = if t == 11 { f64_le(c, 20) } else { None };
            // An M that is “no data” is no measure: nothing is dropped.
            let m = match t {
                21 => f64_le(c, 20),
                11 if c.len() >= 36 => f64_le(c, 28),
                _ => None,
            };
            if m.is_some_and(|m| m.is_finite() && m >= NO_DATA) {
                found.m += 1;
            }
            if !x.is_finite() || !y.is_finite() || z.is_some_and(|z| !z.is_finite()) {
                found.not_finite += 1;
                return;
            }
            out.push(Shape::Point { p: point(x, y), z });
        }
        8 | 18 | 28 => {
            // Box (32 bytes), count, points; then Z range and array, then M range and array.
            let Some(n) = i32_le(c, 36).and_then(|n| usize::try_from(n).ok()) else {
                found.short += 1;
                return;
            };
            let Some(pts_end) = need(40, 0, n) else {
                found.short += 1;
                return;
            };
            let end = if z_type || m_type {
                block(pts_end, n)
            } else {
                Some(pts_end)
            };
            let Some(end) = end.filter(|&e| e <= c.len()) else {
                found.short += 1;
                return;
            };
            let m_at = if m_type {
                Some(pts_end)
            } else if z_type && block(end, n).is_some_and(|e| e <= c.len()) {
                Some(end)
            } else {
                None
            };
            let measured = |at: usize| {
                (0..n).any(|i| {
                    f64_le(c, at + 16 + 8 * i).is_some_and(|m| m.is_finite() && m >= NO_DATA)
                })
            };
            if m_at.is_some_and(measured) {
                found.m += 1;
            }
            let mut points = Vec::with_capacity(n.min(1 << 16));
            for i in 0..n {
                let (Some(x), Some(y)) = (f64_le(c, 40 + 16 * i), f64_le(c, 48 + 16 * i)) else {
                    found.short += 1;
                    return;
                };
                let z = if t == 18 {
                    f64_le(c, pts_end + 16 + 8 * i)
                } else {
                    None
                };
                if !x.is_finite() || !y.is_finite() || z.is_some_and(|z| !z.is_finite()) {
                    found.not_finite += 1;
                    continue;
                }
                points.push((point(x, y), z));
            }
            out.extend(Shape::points(points));
        }
        3 | 13 | 23 | 5 | 15 | 25 => {
            let (Some(np), Some(n)) = (
                i32_le(c, 36).and_then(|n| usize::try_from(n).ok()),
                i32_le(c, 40).and_then(|n| usize::try_from(n).ok()),
            ) else {
                found.short += 1;
                return;
            };
            let Some(pts_end) = need(44, np, n) else {
                found.short += 1;
                return;
            };
            let end = if z_type || m_type {
                block(pts_end, n)
            } else {
                Some(pts_end)
            };
            let Some(end) = end.filter(|&e| e <= c.len()) else {
                found.short += 1;
                return;
            };
            // An M block: right after the points for an M type, after the Z block for a Z type (optional there).
            let m_at = if m_type {
                Some(pts_end)
            } else if z_type && block(end, n).is_some_and(|e| e <= c.len()) {
                Some(end)
            } else {
                None
            };
            let line = matches!(t, 3 | 13 | 23);
            let measured = |at: usize| {
                (0..n).any(|i| {
                    f64_le(c, at + 16 + 8 * i).is_some_and(|m| m.is_finite() && m >= NO_DATA)
                })
            };
            if !line && m_at.is_some_and(measured) {
                found.m += 1;
            }
            // Parts: starting indices, from 0, in order, within the points.
            let mut starts = Vec::with_capacity(np);
            for i in 0..np {
                match i32_le(c, 44 + 4 * i).and_then(|s| usize::try_from(s).ok()) {
                    Some(s) => starts.push(s),
                    None => {
                        found.bad_parts += 1;
                        return;
                    }
                }
            }
            let ordered = starts.first() == Some(&0)
                && starts.windows(2).all(|w| w[0] <= w[1])
                && starts.last().is_some_and(|&s| s <= n);
            if !ordered {
                found.bad_parts += 1;
                return;
            }
            let base = 44 + 4 * np;
            let at = |i: usize| -> Vec2 {
                point(
                    f64_le(c, base + 16 * i).unwrap_or(f64::NAN),
                    f64_le(c, base + 16 * i + 8).unwrap_or(f64::NAN),
                )
            };
            // A Z type's heights, after the points and their range: one a vertex, none where it is not a number.
            let z_raw = |i: usize| -> Option<f64> {
                if z_type {
                    f64_le(c, pts_end + 16 + 8 * i)
                } else {
                    None
                }
            };
            if (0..n).any(|i| z_raw(i).is_some_and(|z| !z.is_finite())) {
                found.z_missing += 1;
            }
            // A line's measures: one a vertex, none where it is “no data” or not a number.
            let m_raw = |i: usize| -> Option<f64> {
                m_at.filter(|_| line)
                    .and_then(|at| f64_le(c, at + 16 + 8 * i))
                    .filter(|m| m.is_finite() && *m >= NO_DATA)
            };
            let parts: Vec<Ring> = (0..np)
                .map(|k| {
                    let end = starts.get(k + 1).copied().unwrap_or(n);
                    let range = starts[k]..end;
                    Ring::new(
                        range.clone().map(at).collect(),
                        range.clone().map(|i| z_raw(i).filter(|z| z.is_finite())),
                    )
                    .measured(range.map(m_raw))
                })
                .collect();
            let finite = |r: &Ring| r.pts.iter().all(|p| p.x.is_finite() && p.y.is_finite());
            if matches!(t, 3 | 13 | 23) {
                let mut paths = Vec::with_capacity(parts.len());
                for r in parts {
                    if !finite(&r) {
                        found.not_finite += 1;
                    } else if r.pts.len() < 2 {
                        found.short_parts += 1;
                    } else {
                        paths.push(r);
                    }
                }
                out.extend(Shape::lines(paths));
            } else {
                if !parts.iter().all(finite) {
                    found.not_finite += 1;
                    return;
                }
                areas(parts, out, found);
            }
        }
        31 => found.multipatch += 1,
        _ => found.unknown += 1,
    }
}

/// Even-odd ray casting, exactly as the rules write it (docs/adr/0046).
fn contains(ring: &[Vec2], p: Vec2) -> bool {
    let n = ring.len();
    let mut inside = false;
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (xi, yi) = (ring[i].x, ring[i].y);
        let (xj, yj) = (ring[j].x, ring[j].y);
        if (yi > p.y) != (yj > p.y) && p.x < (xj - xi) * (p.y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// An area record's rings as one area, its outlines its parts, each with
/// its holes (docs/adr/0143).
fn areas(parts: Vec<Ring>, out: &mut Vec<Shape>, found: &mut Found) {
    // (part index, ring, clockwise)
    let mut rings: Vec<(usize, Ring, bool)> = Vec::new();
    for (k, part) in parts.into_iter().enumerate() {
        let (ring, _, differs) = open_ring(part);
        found.closing_z += u32::from(differs);
        if ring.pts.len() < 3 {
            found.short_rings += 1;
            continue;
        }
        let s = shoelace(&ring.pts);
        if s == 0.0 {
            found.short_rings += 1;
            continue;
        }
        rings.push((k, ring, s < 0.0));
    }
    if rings.is_empty() {
        return;
    }
    if !rings.iter().any(|r| r.2) {
        // No clockwise ring: every ring is a part of its own.
        found.no_outline += 1;
        let parts = rings.into_iter().map(|(_, ring, _)| (ring, Vec::new()));
        out.extend(Shape::area(parts.collect()));
        return;
    }
    // Outlines in part order; each hole to the first outline holding its first vertex.
    let mut polys: Vec<(usize, Ring, Vec<Ring>)> = rings
        .iter()
        .filter(|r| r.2)
        .map(|(k, ring, _)| (*k, ring.clone(), Vec::new()))
        .collect();
    let outlines = polys.len();
    for (k, ring, cw) in rings {
        if cw {
            continue;
        }
        match polys[..outlines]
            .iter()
            .position(|(_, o, _)| ring.pts.first().is_some_and(|&p| contains(&o.pts, p)))
        {
            Some(i) => polys[i].2.push(ring),
            None => {
                found.lone_holes += 1;
                polys.push((k, ring, Vec::new()));
            }
        }
    }
    polys.sort_by_key(|p| p.0);
    out.extend(Shape::area(
        polys
            .into_iter()
            .map(|(_, outline, holes)| (outline, holes))
            .collect(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    /// A polygon record of rings (type 5).
    fn polygon(rings: &[&[(f64, f64)]]) -> Vec<u8> {
        let n: usize = rings.iter().map(|r| r.len()).sum();
        let mut c = Vec::new();
        c.extend_from_slice(&5i32.to_le_bytes());
        c.extend_from_slice(&[0u8; 32]);
        c.extend_from_slice(&(rings.len() as i32).to_le_bytes());
        c.extend_from_slice(&(n as i32).to_le_bytes());
        let mut s = 0;
        for r in rings {
            c.extend_from_slice(&(s as i32).to_le_bytes());
            s += r.len();
        }
        for r in rings {
            for (x, y) in r.iter() {
                c.extend_from_slice(&x.to_le_bytes());
                c.extend_from_slice(&y.to_le_bytes());
            }
        }
        c
    }

    #[test]
    fn clockwise_rings_are_outlines_and_holes_find_theirs() {
        // Two clockwise outlines; a hole inside the second; a hole inside neither.
        // The record is one area of three parts, in the record's order (docs/adr/0143).
        let a: &[(f64, f64)] = &[
            (0.0, 0.0),
            (0.0, 10.0),
            (10.0, 10.0),
            (10.0, 0.0),
            (0.0, 0.0),
        ];
        let b: &[(f64, f64)] = &[
            (20.0, 0.0),
            (20.0, 10.0),
            (30.0, 10.0),
            (30.0, 0.0),
            (20.0, 0.0),
        ];
        let hole: &[(f64, f64)] = &[(22.0, 2.0), (24.0, 2.0), (24.0, 4.0), (22.0, 2.0)];
        let lone: &[(f64, f64)] = &[(50.0, 50.0), (52.0, 50.0), (52.0, 52.0), (50.0, 50.0)];
        let mut out = Vec::new();
        let mut found = Found::default();
        shapes(&polygon(&[a, hole, b, lone]), &mut out, &mut found);
        assert_eq!(out.len(), 1);
        let Shape::Parts(parts) = &out[0] else {
            panic!("{:?}", out[0])
        };
        let firsts: Vec<(Vec2, usize)> = parts.iter().map(|(o, h)| (o.pts[0], h.len())).collect();
        assert_eq!(
            firsts,
            [(v(0.0, 0.0), 0), (v(20.0, 0.0), 1), (v(50.0, 50.0), 0)]
        );
        assert_eq!(found.lone_holes, 1);
        // One outline stays a plain area.
        let mut out = Vec::new();
        shapes(&polygon(&[a]), &mut out, &mut found);
        assert!(matches!(out.as_slice(), [Shape::Polygon(_, h)] if h.is_empty()));
    }

    /// A PolyLineZ (13) or PolygonZ (15) record, a Z block after the points and no M block.
    fn record_z(t: i32, parts: &[&[(f64, f64, f64)]]) -> Vec<u8> {
        let n: usize = parts.iter().map(|p| p.len()).sum();
        let mut c = Vec::new();
        c.extend_from_slice(&t.to_le_bytes());
        c.extend_from_slice(&[0u8; 32]);
        c.extend_from_slice(&(parts.len() as i32).to_le_bytes());
        c.extend_from_slice(&(n as i32).to_le_bytes());
        let mut start = 0;
        for p in parts {
            c.extend_from_slice(&(start as i32).to_le_bytes());
            start += p.len();
        }
        for (x, y, _) in parts.iter().flat_map(|p| p.iter()) {
            c.extend_from_slice(&x.to_le_bytes());
            c.extend_from_slice(&y.to_le_bytes());
        }
        let zs: Vec<f64> = parts.iter().flat_map(|p| p.iter().map(|q| q.2)).collect();
        let finite = || zs.iter().copied().filter(|z| z.is_finite());
        let lo = finite().fold(f64::INFINITY, f64::min);
        let hi = finite().fold(f64::NEG_INFINITY, f64::max);
        c.extend_from_slice(&lo.to_le_bytes());
        c.extend_from_slice(&hi.to_le_bytes());
        for z in &zs {
            c.extend_from_slice(&z.to_le_bytes());
        }
        c
    }

    #[test]
    fn the_z_of_lines_and_areas_is_each_vertexs_elevation() {
        // A PolyLineZ of two parts is one polyline (docs/adr/0174), each part with its heights: a
        // Z that is not a number leaves that vertex without one, and is counted; a 0 is a height.
        let nan = f64::NAN;
        let record = record_z(
            13,
            &[
                &[(0.0, 0.0, 1.5), (10.0, 0.0, -2.5)],
                &[(0.0, 5.0, 10.0), (5.0, 5.0, nan), (9.0, 5.0, 0.0)],
            ],
        );
        let (mut out, mut found) = (Vec::new(), Found::default());
        shapes(&record, &mut out, &mut found);
        let [Shape::Lines(paths)] = out.as_slice() else {
            panic!("{out:?}")
        };
        assert_eq!(paths[0].zs, Some(vec![Some(1.5), Some(-2.5)]));
        assert_eq!(paths[1].zs, Some(vec![Some(10.0), None, Some(0.0)]));
        assert_eq!((found.z_missing, found.not_finite), (1, 0));
        // A record of one part of two points is a line with its two heights.
        let record = record_z(13, &[&[(0.0, 0.0, 1.5), (10.0, 0.0, -2.5)]]);
        let mut out = Vec::new();
        shapes(&record, &mut out, &mut Found::default());
        assert_eq!(
            out,
            [Shape::Line {
                a: v(0.0, 0.0),
                b: v(10.0, 0.0),
                za: Some(1.5),
                zb: Some(-2.5),
                ma: None,
                mb: None,
            }]
        );
        // Without a Z block the same shapes are flat.
        let mut flat = record_z(13, &[&[(0.0, 0.0, 1.0), (10.0, 0.0, 2.0)]]);
        flat[..4].copy_from_slice(&3i32.to_le_bytes());
        let mut out = Vec::new();
        shapes(&flat, &mut out, &mut Found::default());
        assert_eq!(
            out,
            [Shape::Line {
                a: v(0.0, 0.0),
                b: v(10.0, 0.0),
                za: None,
                zb: None,
                ma: None,
                mb: None,
            }]
        );
        // A PolygonZ: the outline and its hole each keep their heights; the closing point's own
        // Z (another than the first's) goes, and is counted.
        let outline = [
            (0.0, 0.0, 100.0),
            (0.0, 10.0, 101.0),
            (10.0, 10.0, 102.0),
            (10.0, 0.0, 103.0),
            (0.0, 0.0, 99.0),
        ];
        let hole = [
            (2.0, 2.0, 100.5),
            (4.0, 2.0, 100.5),
            (4.0, 4.0, 101.5),
            (2.0, 2.0, 100.5),
        ];
        let (mut out, mut found) = (Vec::new(), Found::default());
        shapes(&record_z(15, &[&outline, &hole]), &mut out, &mut found);
        let Shape::Polygon(o, h) = &out[0] else {
            panic!("{:?}", out[0])
        };
        assert_eq!(
            o.zs,
            Some(vec![Some(100.0), Some(101.0), Some(102.0), Some(103.0)])
        );
        assert_eq!(h[0].zs, Some(vec![Some(100.5), Some(100.5), Some(101.5)]));
        assert_eq!((found.closing_z, found.z_missing), (1, 0));
    }

    #[test]
    fn broken_records_give_nothing_and_never_panic() {
        let good = polygon(&[&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.0, 0.0)]]);
        // Every cut of a good record, and counts that point past the end.
        for len in 0..good.len() {
            let mut out = Vec::new();
            shapes(&good[..len], &mut out, &mut Found::default());
            assert!(out.is_empty(), "cut at {len}");
        }
        let mut huge = good.clone();
        huge[36..40].copy_from_slice(&i32::MAX.to_le_bytes());
        huge[40..44].copy_from_slice(&i32::MAX.to_le_bytes());
        let mut out = Vec::new();
        shapes(&huge, &mut out, &mut Found::default());
        assert!(out.is_empty());
        let mut negative = good.clone();
        negative[40..44].copy_from_slice(&(-3i32).to_le_bytes());
        shapes(&negative, &mut out, &mut Found::default());
        assert!(out.is_empty());
        // Parts out of order.
        let two = polygon(&[
            &[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
            &[(5.0, 5.0), (5.0, 6.0), (6.0, 6.0)],
        ]);
        let mut swapped = two.clone();
        swapped[44..48].copy_from_slice(&3i32.to_le_bytes());
        swapped[48..52].copy_from_slice(&0i32.to_le_bytes());
        let mut found = Found::default();
        shapes(&swapped, &mut out, &mut found);
        assert!(out.is_empty());
        assert_eq!(found.bad_parts, 1);
    }

    #[test]
    fn records_stop_where_a_length_runs_past_the_end() {
        let mut shp = vec![0u8; 100];
        // One record of 20 bytes content (a point), then one claiming a gigabyte.
        shp.extend_from_slice(&1i32.to_be_bytes());
        shp.extend_from_slice(&10i32.to_be_bytes());
        shp.extend_from_slice(&1i32.to_le_bytes());
        shp.extend_from_slice(&1.5f64.to_le_bytes());
        shp.extend_from_slice(&2.5f64.to_le_bytes());
        shp.extend_from_slice(&2i32.to_be_bytes());
        shp.extend_from_slice(&(1i32 << 29).to_be_bytes());
        let mut r = Records::new(&shp);
        let first = r.next().expect("first");
        assert_eq!(first.len(), 20);
        assert!(r.next().is_none());
        assert_eq!(r.cut, Some(128));
    }
}
