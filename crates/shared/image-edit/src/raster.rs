//! A photo's pixels (RGBA, 8 bits a channel, rows from the top) and what is done to them: each a new raster, the
//! source left as it is. Integer arithmetic only, so every platform gives the same pixels.

use crate::edit::Axis;

/// A photo's pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    /// Four bytes a pixel, row after row from the top.
    pub rgba: Vec<u8>,
}

/// `n / d` rounded to the nearest, halves away from zero (`d` > 0).
pub(crate) fn div_round(n: i32, d: i32) -> i32 {
    if n >= 0 {
        (n + d / 2) / d
    } else {
        -((-n + d / 2) / d)
    }
}

impl Raster {
    /// A raster of `rgba` when it holds `width` × `height` pixels.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        (rgba.len() as u64 == u64::from(width) * u64::from(height) * 4).then_some(Self {
            width,
            height,
            rgba,
        })
    }

    /// The pixel at `x`, `y` (from the top left).
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }

    /// A raster `width` × `height` whose pixel at `(x, y)` is this one's at `from(x, y)`.
    fn mapped(&self, width: u32, height: u32, from: impl Fn(u32, u32) -> (u32, u32)) -> Raster {
        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height {
            for x in 0..width {
                let (sx, sy) = from(x, y);
                let i = (sy as usize * self.width as usize + sx as usize) * 4;
                rgba.extend_from_slice(&self.rgba[i..i + 4]);
            }
        }
        Raster {
            width,
            height,
            rgba,
        }
    }

    /// Turned clockwise by `quarters` quarter turns (any whole number; four is none).
    pub fn turned(&self, quarters: i32) -> Raster {
        let (w, h) = (self.width, self.height);
        match quarters.rem_euclid(4) {
            0 => self.clone(),
            // A quarter clockwise: the left column becomes the top row.
            1 => self.mapped(h, w, |x, y| (y, h - 1 - x)),
            2 => self.mapped(w, h, |x, y| (w - 1 - x, h - 1 - y)),
            _ => self.mapped(h, w, |x, y| (w - 1 - y, x)),
        }
    }

    /// Mirrored: `Horizontal` swaps left and right, `Vertical` top and bottom.
    pub fn mirrored(&self, axis: Axis) -> Raster {
        let (w, h) = (self.width, self.height);
        match axis {
            Axis::Horizontal => self.mapped(w, h, |x, y| (w - 1 - x, y)),
            Axis::Vertical => self.mapped(w, h, |x, y| (x, h - 1 - y)),
        }
    }

    /// Its main diagonal's mirror (EXIF's 5): the top row becomes the left column.
    fn transposed(&self) -> Raster {
        self.mapped(self.height, self.width, |x, y| (y, x))
    }

    /// Its other diagonal's mirror (EXIF's 7).
    fn transversed(&self) -> Raster {
        let (w, h) = (self.width, self.height);
        self.mapped(h, w, |x, y| (w - 1 - y, h - 1 - x))
    }

    /// The part `width` × `height` from `x`, `y`; none when it is empty or reaches outside.
    pub fn cropped(&self, x: u32, y: u32, width: u32, height: u32) -> Option<Raster> {
        let fits = width > 0
            && height > 0
            && u64::from(x) + u64::from(width) <= u64::from(self.width)
            && u64::from(y) + u64::from(height) <= u64::from(self.height);
        fits.then(|| self.mapped(width, height, |cx, cy| (x + cx, y + cy)))
    }

    /// Brightness and contrast, each from -100 to 100 (0 leaves it): each colour channel `v` becomes
    /// `128 + round((v − 128) × (100 + contrast) / 100) + round(brightness × 255 / 100)`, held to 0–255, halves rounded
    /// away from zero; the alpha stays.
    pub fn adjusted(&self, brightness: i32, contrast: i32) -> Raster {
        let lift = div_round(brightness * 255, 100);
        let mut table = [0u8; 256];
        for (v, out) in table.iter_mut().enumerate() {
            let spread = div_round((v as i32 - 128) * (100 + contrast), 100);
            *out = (128 + spread + lift).clamp(0, 255) as u8;
        }
        let mut rgba = self.rgba.clone();
        for p in rgba.as_chunks_mut::<4>().0 {
            p[0] = table[p[0] as usize];
            p[1] = table[p[1] as usize];
            p[2] = table[p[2] as usize];
        }
        Raster {
            width: self.width,
            height: self.height,
            rgba,
        }
    }

    /// Turned upright from the EXIF orientation it was stored with (1–8; anything else is 1).
    pub fn oriented(self, orientation: u16) -> Raster {
        match orientation {
            2 => self.mirrored(Axis::Horizontal),
            3 => self.turned(2),
            4 => self.mirrored(Axis::Vertical),
            5 => self.transposed(),
            6 => self.turned(1),
            7 => self.transversed(),
            8 => self.turned(3),
            _ => self,
        }
    }
}
