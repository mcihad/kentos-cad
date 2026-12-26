//! A picture and a mask as DXF frames them (docs/adr/9502): an IMAGE and a WIPEOUT stand by the lower left corner of
//! their picture (10), one pixel's two sides (11, 12) and their size in pixels (13); their boundary (14) is in pixels
//! from the upper left corner, y down, a pixel's middle at a whole number. KentOS's picture stands by its frame's
//! lower left corner, its two lengths and its turn, its clip in its own fractions (docs/adr/0192).

use kentos_contracts::{ImageFields, MAX_IMAGE_OPACITY, MIN_IMAGE_OPACITY, Vec2};
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::geom::image::Frame;

use crate::geom::v;

/// What an IMAGE's or a WIPEOUT's groups say of its place, in the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Raster {
    /// The lower left corner of the picture itself (a mirrored picture's is up its frame).
    pub p: Vec2,
    /// One pixel's side along the picture's bottom, and up its left.
    pub u: Vec2,
    pub v: Vec2,
    /// Its width and height in pixels.
    pub px: (f64, f64),
    /// The corners of its boundary in pixels, not closed by the first again; none: the whole picture.
    pub clip: Option<Vec<Vec2>>,
    /// How far it is faded to the background, in whole percents (283).
    pub fade: i64,
}

impl Raster {
    /// The picture's own fractions of a boundary's corner: from its lower left, y up.
    fn fraction(&self, c: Vec2) -> Vec2 {
        v(
            (c.x + 0.5) / self.px.0,
            (self.px.1 - (c.y + 0.5)) / self.px.1,
        )
    }

    /// A picture of `px` pixels as DXF frames it.
    pub fn of_image(i: &ImageFields, px: (u32, u32)) -> Self {
        let frame = Frame::new(
            CoreVec2::new(i.p.x, i.p.y),
            i.width,
            i.height,
            i.rotation,
            i.mirror,
        );
        let (w, h) = (f64::from(px.0), f64::from(px.1));
        let p = frame.at_picture(0.0, 0.0);
        let up = if i.mirror { -h } else { h };
        Raster {
            p: v(p.x, p.y),
            u: v(frame.u.x / w, frame.u.y / w),
            v: v(frame.v.x / up, frame.v.y / up),
            px: (w, h),
            clip: i.clip.as_ref().map(|c| {
                c.iter()
                    .map(|q| v(q.x * w - 0.5, (1.0 - q.y) * h - 0.5))
                    .collect()
            }),
            fade: ((1.0 - i.opacity.unwrap_or(1.0)) * 100.0).round() as i64,
        }
    }

    /// KentOS's picture of the file `file`, or why the model cannot hold it. `kept` is what KentOS wrote beside it:
    /// its own numbers, while the file still says them.
    pub fn image(
        &self,
        file: &str,
        z: Option<f64>,
        kept: Option<ImageFields>,
    ) -> Result<ImageFields, &'static str> {
        let own = kept.filter(|k| {
            let px = (self.px.0 as u32, self.px.1 as u32);
            Raster::of_image(k, px) == *self
        });
        let mut made = match own {
            Some(k) => k,
            None => self.framed()?,
        };
        made.asset = None;
        made.file = Some(file.to_owned());
        made.z = z;
        if made.problem().is_some() {
            return Err("kırpma sınırı, boyu ya da dosya yolu resmin sınırlarının dışında");
        }
        Ok(made)
    }

    fn framed(&self) -> Result<ImageFields, &'static str> {
        let (w, h) = self.px;
        if !(w > 0.0 && h > 0.0) {
            return Err("piksel boyu yok");
        }
        let (lu, lv) = (
            kentos_num::hypot(self.u.x, self.u.y),
            kentos_num::hypot(self.v.x, self.v.y),
        );
        if !(lu > 0.0 && lv > 0.0 && lu.is_finite() && lv.is_finite()) {
            return Err("piksel boyu yok");
        }
        // Its sides stand square to each other but for what a double rounds.
        if (self.u.x * self.v.x + self.u.y * self.v.y).abs() > 1e-9 * lu * lv {
            return Err("kenarları birbirine dik değil");
        }
        let mirror = self.u.x * self.v.y - self.u.y * self.v.x < 0.0;
        // The frame's lower left corner is the mirrored picture's upper left.
        let p = if mirror {
            v(self.p.x + self.v.x * h, self.p.y + self.v.y * h)
        } else {
            self.p
        };
        let unit = |t: f64| if t < 0.0 && t > -1e-9 { 0.0 } else { t };
        let clip = self.clip.as_ref().map(|c| {
            c.iter()
                .map(|q| {
                    let f = self.fraction(*q);
                    // A corner on the picture's edge stays on it; one past it is cut back below.
                    v(unit(f.x), unit(f.y))
                })
                .collect::<Vec<_>>()
        });
        let clip = match clip {
            Some(c) => Some(within(&c).ok_or("kırpma sınırı resmin dışında")?),
            None => None,
        };
        let opacity = 1.0 - self.fade.clamp(0, 100) as f64 / 100.0;
        Ok(ImageFields {
            p,
            width: lu * w,
            height: lv * h,
            rotation: kentos_num::atan2(self.u.y, self.u.x),
            mirror,
            asset: None,
            file: None,
            clip: clip.filter(|c| !whole(c)),
            opacity: (self.fade > 0).then(|| opacity.clamp(MIN_IMAGE_OPACITY, MAX_IMAGE_OPACITY)),
            z: None,
        })
    }

    /// A closed ring as a mask's groups: a picture of one pixel over the ring's box (docs/adr/9227). None for a ring
    /// without a width or a height.
    pub fn of_mask(ring: &[Vec2]) -> Option<Self> {
        let first = *ring.first()?;
        let (mut a, mut b) = (first, first);
        for p in ring {
            a = v(kentos_num::minimum(a.x, p.x), kentos_num::minimum(a.y, p.y));
            b = v(kentos_num::maximum(b.x, p.x), kentos_num::maximum(b.y, p.y));
        }
        let (w, h) = (b.x - a.x, b.y - a.y);
        (ring.len() >= 3 && w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()).then(|| Raster {
            p: a,
            u: v(w, 0.0),
            v: v(0.0, h),
            px: (1.0, 1.0),
            clip: Some(
                ring.iter()
                    .map(|p| v((p.x - a.x) / w - 0.5, 0.5 - (p.y - a.y) / h))
                    .collect(),
            ),
            fade: 0,
        })
    }
}

/// A mask's own outline beside the WIPEOUT that draws it (its KentOS data), as JSON.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mask {
    pub frame: bool,
    pub pts: Vec<Vec2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bulges: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zs: Option<Vec<Option<f64>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<kentos_contracts::AreaPart>>,
}

impl Mask {
    /// The mask a polygon is; none for one with an island, which a mask of the format cannot leave open.
    pub fn of(p: &kentos_contracts::PathEntity) -> Option<Self> {
        let whole = |holes: Option<&[kentos_contracts::RingGeometry]>| {
            holes.is_none_or(<[kentos_contracts::RingGeometry]>::is_empty)
        };
        let parts = p.parts.as_deref().unwrap_or(&[]);
        (whole(p.holes.as_deref()) && parts.iter().all(|q| whole(q.holes.as_deref()))).then(|| {
            Mask {
                frame: p.base.look.wipeout.is_some_and(|w| w.frame),
                pts: p.pts.clone(),
                bulges: p.bulges.clone(),
                zs: p.zs.clone(),
                parts: p.parts.clone(),
            }
        })
    }

    /// Its rings, one WIPEOUT each, an arc as the points it is drawn with; none when one has no area to box.
    pub fn rasters(&self) -> Option<Vec<Raster>> {
        std::iter::once((&self.pts, &self.bulges))
            .chain(self.parts.iter().flatten().map(|p| (&p.pts, &p.bulges)))
            .map(|(pts, bulges)| match bulges {
                Some(b) if crate::geom::has_arcs(b) => {
                    Raster::of_mask(&crate::geom::bulge_path_points(pts, b, true))
                }
                _ => Raster::of_mask(pts),
            })
            .collect()
    }

    /// The height every corner has; none when they differ or have none.
    pub fn level(&self) -> Option<f64> {
        let zs = self.zs.as_deref()?;
        let first = (*zs.first()?)?;
        zs.iter().all(|z| *z == Some(first)).then_some(first)
    }
}

/// Whether a boundary in fractions is the whole picture.
fn whole(clip: &[Vec2]) -> bool {
    let corner = |p: &Vec2| (p.x == 0.0 || p.x == 1.0) && (p.y == 0.0 || p.y == 1.0);
    clip.len() == 4 && clip.iter().all(corner) && (0..4).all(|i| (0..i).all(|j| clip[i] != clip[j]))
}

/// A boundary cut to the picture's unit square, one side after the other; none when nothing of the picture is inside.
fn within(clip: &[Vec2]) -> Option<Vec<Vec2>> {
    let inside = |p: &Vec2| (0.0..=1.0).contains(&p.x) && (0.0..=1.0).contains(&p.y);
    if clip.iter().all(inside) {
        return Some(clip.to_vec());
    }
    if !clip.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        return None;
    }
    let mut ring = clip.to_vec();
    // Each side: which coordinate, its bound, and whether the picture is over it.
    for (upright, bound, over) in [
        (false, 0.0, true),
        (false, 1.0, false),
        (true, 0.0, true),
        (true, 1.0, false),
    ] {
        let of = |p: &Vec2| if upright { p.y } else { p.x };
        let keeps = |p: &Vec2| {
            if over { of(p) >= bound } else { of(p) <= bound }
        };
        let mut out = Vec::with_capacity(ring.len() + 4);
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if keeps(&a) {
                out.push(a);
            }
            if keeps(&a) != keeps(&b) {
                let t = (bound - of(&a)) / (of(&b) - of(&a));
                out.push(if upright {
                    v(a.x + (b.x - a.x) * t, bound)
                } else {
                    v(bound, a.y + (b.y - a.y) * t)
                });
            }
        }
        ring = out;
        if ring.is_empty() {
            return None;
        }
    }
    ring.dedup();
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    (ring.len() >= 3).then_some(ring)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> ImageFields {
        ImageFields {
            p: v(500_000.0, 4_400_000.0),
            width: 40.0,
            height: 20.0,
            rotation: 0.0,
            mirror: false,
            asset: None,
            file: Some("a.png".into()),
            clip: None,
            opacity: None,
            z: None,
        }
    }

    /// 400 × 100 pixels over 40 × 20 m: a pixel is 0.1 m wide and 0.2 m high; mirrored, the picture's own lower left
    /// corner is its frame's upper left and its pixels run down.
    #[test]
    fn a_picture_stands_by_its_own_lower_left_corner() {
        let r = Raster::of_image(&picture(), (400, 100));
        assert_eq!(r.p, v(500_000.0, 4_400_000.0));
        assert_eq!((r.u, r.v), (v(0.1, 0.0), v(0.0, 0.2)));
        let flipped = ImageFields {
            mirror: true,
            ..picture()
        };
        let r = Raster::of_image(&flipped, (400, 100));
        assert_eq!(r.p, v(500_000.0, 4_400_020.0));
        assert_eq!((r.u.x, r.v.y), (0.1, -0.2));
        let back = r.image("a.png", None, None).expect("a picture");
        assert_eq!(back, flipped);
    }

    /// The upper right quarter: x from 200 to 400 pixels, y from the top down to 50; a pixel's middle is a whole number.
    #[test]
    fn a_clip_is_in_pixels_from_the_upper_left() {
        let quarter = ImageFields {
            clip: Some(vec![v(0.5, 0.5), v(1.0, 0.5), v(1.0, 1.0), v(0.5, 1.0)]),
            ..picture()
        };
        let r = Raster::of_image(&quarter, (400, 100));
        assert_eq!(
            r.clip.as_deref(),
            Some(
                &[
                    v(199.5, 49.5),
                    v(399.5, 49.5),
                    v(399.5, -0.5),
                    v(199.5, -0.5)
                ][..]
            )
        );
        assert_eq!(r.image("a.png", None, None).as_ref(), Ok(&quarter));
    }

    #[test]
    fn a_boundary_past_the_picture_is_cut_to_it() {
        let cut = within(&[v(-1.0, 0.0), v(0.5, 0.0), v(0.5, 1.0), v(-1.0, 1.0)]);
        assert_eq!(
            cut,
            Some(vec![v(0.0, 0.0), v(0.5, 0.0), v(0.5, 1.0), v(0.0, 1.0)])
        );
        assert_eq!(within(&[v(2.0, 0.0), v(3.0, 0.0), v(3.0, 1.0)]), None);
    }

    #[test]
    fn a_slanted_picture_is_not_one_of_kentos() {
        let r = Raster {
            v: v(0.05, 0.2),
            ..Raster::of_image(&picture(), (400, 100))
        };
        assert!(r.image("a.png", None, None).is_err());
    }
}
