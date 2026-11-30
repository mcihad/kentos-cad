//! The edits made to a photo, in the order made: what an editor records and what a command, Python or an agent sends
//! (JSON: `{"op":"turn","quarters":1}`). Each is checked against the photo as the edits before it left it.

use serde::{Deserialize, Serialize};

use crate::{ImageError, Raster};

/// Which way a photo is mirrored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    /// Left and right swapped.
    Horizontal,
    /// Top and bottom swapped.
    Vertical,
}

/// One edit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Edit {
    /// Turned clockwise by quarter turns (-3 to 3; -1 is a quarter to the left).
    Turn {
        quarters: i32,
    },
    Mirror {
        axis: Axis,
    },
    /// The part kept, in the pixels of the photo as the edits before left it.
    Crop {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    /// Brightness and contrast, each -100 to 100 (0 leaves it).
    Adjust {
        brightness: i32,
        contrast: i32,
    },
}

/// Why `edit` (the `at`-th, from 1) cannot be made on a photo `width` × `height`; none when it can.
fn refusal(at: usize, edit: &Edit, width: u32, height: u32) -> Option<String> {
    match edit {
        Edit::Turn { quarters } if !(-3..=3).contains(quarters) => Some(format!(
            "{at}. düzenleme: döndürme -3 ile 3 çeyrek arasında olmalı ({quarters} verildi)."
        )),
        Edit::Crop {
            x,
            y,
            width: w,
            height: h,
        } if *w == 0
            || *h == 0
            || u64::from(*x) + u64::from(*w) > u64::from(width)
            || u64::from(*y) + u64::from(*h) > u64::from(height) =>
        {
            Some(format!(
                "{at}. düzenleme: kırpılan alan ({x}, {y}; {w} × {h} piksel) fotoğrafın içinde değil; fotoğraf o adımda {width} × {height} piksel."
            ))
        }
        Edit::Adjust {
            brightness,
            contrast,
        } if !(-100..=100).contains(brightness) || !(-100..=100).contains(contrast) => {
            Some(format!(
                "{at}. düzenleme: parlaklık ve kontrast -100 ile 100 arasında olmalı ({brightness}, {contrast} verildi)."
            ))
        }
        _ => None,
    }
}

/// The size a photo `width` × `height` has after `edits`, or why one of them cannot be made.
pub fn size_after(width: u32, height: u32, edits: &[Edit]) -> Result<(u32, u32), ImageError> {
    let (mut w, mut h) = (width, height);
    for (i, e) in edits.iter().enumerate() {
        if let Some(why) = refusal(i + 1, e, w, h) {
            return Err(ImageError::BadEdit(why));
        }
        match e {
            Edit::Turn { quarters } if quarters.rem_euclid(2) == 1 => (w, h) = (h, w),
            Edit::Crop { width, height, .. } => (w, h) = (*width, *height),
            _ => {}
        }
    }
    Ok((w, h))
}

/// `edits` made on `raster` in order; all or none: one that cannot be made refuses them all.
pub fn apply(raster: Raster, edits: &[Edit]) -> Result<Raster, ImageError> {
    size_after(raster.width, raster.height, edits)?;
    let mut r = raster;
    for e in edits {
        r = match e {
            Edit::Turn { quarters } => r.turned(*quarters),
            Edit::Mirror { axis } => r.mirrored(*axis),
            Edit::Crop {
                x,
                y,
                width,
                height,
            } => r.cropped(*x, *y, *width, *height).ok_or_else(|| {
                ImageError::BadEdit("kırpılan alan fotoğrafın içinde değil".into())
            })?,
            Edit::Adjust {
                brightness,
                contrast,
            } => r.adjusted(*brightness, *contrast),
        };
    }
    Ok(r)
}
