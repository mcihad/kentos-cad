//! A point typed in one coordinate system written in another (docs/adr/0167 §4, 0168): latitudes and longitudes in
//! degrees, east and north in metres; why there is no point says how to put it right.

use kentos_commands::ProjectSettings;
use kentos_geometry_core::crs::{
    self as core, Unreached, format_dd, format_dms, parse_angle, transform_in,
};
use kentos_interaction::second::{Notation, accuracy_text};
use kentos_interaction::{Format, Vec2, fixed};

use crate::numbers::read_number;

/// Why a point was not converted: a field unread, a latitude or longitude
/// out of range, a point the target does not reach; a datum of the
/// project's with no way to WGS 84 between them, a grid choice not on this
/// device, a point outside its grid (docs/adr/0168 §2–§4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertError {
    A,
    B,
    Range,
    Unreachable,
    NoLink,
    NoGrid,
    OutsideGrid,
}

impl From<Unreached> for ConvertError {
    fn from(why: Unreached) -> Self {
        match why {
            Unreached::Outside => ConvertError::Unreachable,
            Unreached::NoLink => ConvertError::NoLink,
            Unreached::NoGrid => ConvertError::NoGrid,
            Unreached::OutsideGrid => ConvertError::OutsideGrid,
        }
    }
}

/// How the window reads and writes: the project's axes' names and length
/// digits, the user's notation.
#[derive(Clone, Copy, Debug)]
pub struct ConvertFormat {
    pub east: &'static str,
    pub north: &'static str,
    pub decimals: usize,
    pub notation: Notation,
}

impl ConvertFormat {
    pub fn of(settings: &ProjectSettings, notation: Notation) -> Self {
        let f = Format::of(settings);
        Self {
            east: f.east_label(),
            north: f.north_label(),
            decimals: (settings.length_decimals as usize).min(12),
            notation,
        }
    }
}

/// A converted point: its values with their names, how sure they are, and
/// whether only the projection changed (one datum); the point it was read as
/// (docs/adr/3700: its areas of use are read there).
#[derive(Clone, Debug, PartialEq)]
pub struct Converted {
    pub point: Vec2,
    pub values: [(&'static str, String); 2],
    pub accuracy: String,
    pub exact: bool,
    pub at: Vec2,
}

fn geographic(sys: &core::System) -> bool {
    matches!(sys, core::System::Geographic { .. })
}

/// The two fields' names in a system: east and north as the project names
/// them, or latitude and longitude.
pub fn field_names(sys: &core::System, f: &ConvertFormat) -> [&'static str; 2] {
    if geographic(sys) {
        ["Enlem", "Boylam"]
    } else {
        [f.east, f.north]
    }
}

/// A typed point in `sys`'s own order (x east or longitude, y north or
/// latitude), or why there is none.
pub fn read_point(sys: &core::System, a: &str, b: &str) -> Result<Vec2, ConvertError> {
    if geographic(sys) {
        let lat = parse_angle(a).ok_or(ConvertError::A)?;
        let lon = parse_angle(b).ok_or(ConvertError::B)?;
        return if lat.abs() > 90.0 || lon.abs() > 180.0 {
            Err(ConvertError::Range)
        } else {
            Ok(Vec2::new(lon, lat))
        };
    }
    let east = read_number(a)
        .filter(|v| v.is_finite())
        .ok_or(ConvertError::A)?;
    let north = read_number(b)
        .filter(|v| v.is_finite())
        .ok_or(ConvertError::B)?;
    Ok(Vec2::new(east, north))
}

/// A point of `sys` (its own order) as the window writes it.
pub fn write_point(sys: &core::System, p: Vec2, f: &ConvertFormat) -> [(&'static str, String); 2] {
    if geographic(sys) {
        let write = |deg: f64, latitude: bool| match f.notation {
            Notation::Dd => format_dd(deg, latitude, 7),
            Notation::Dms => format_dms(deg, latitude, 4),
        };
        return [("Enlem", write(p.y, true)), ("Boylam", write(p.x, false))];
    }
    [
        (f.east, fixed(p.x, f.decimals)),
        (f.north, fixed(p.y, f.decimals)),
    ]
}

/// `a` and `b` typed in `from`, taken to `to` with the project's datum
/// choices and written; or why not.
pub fn convert_point(
    from: &core::System,
    to: &core::System,
    choices: &[core::Choice],
    a: &str,
    b: &str,
    f: &ConvertFormat,
) -> Result<Converted, ConvertError> {
    let p = read_point(from, a, b)?;
    let moved = transform_in(from, to, p, choices)?;
    Ok(Converted {
        point: moved.point,
        values: write_point(to, moved.point, f),
        accuracy: accuracy_text(&moved),
        exact: moved.via.is_empty(),
        at: p,
    })
}

/// What went wrong with a point, in a sentence that says how to put it right.
pub fn error_text(e: ConvertError, from: &core::System, f: &ConvertFormat) -> String {
    let [a, b] = field_names(from, f);
    let how = if geographic(from) {
        "40 45 12.3456, 40°45′12.3456″K ya da 40.7534293 biçiminde yazın"
    } else {
        "bir sayı yazın, ör. 414120.512"
    };
    match e {
        ConvertError::A => format!("{a} okunamadı: {how}."),
        ConvertError::B => format!("{b} okunamadı: {how}."),
        ConvertError::Range => {
            "Enlem −90° ile 90°, boylam −180° ile 180° arasında olmalı.".to_owned()
        }
        ConvertError::Unreachable => {
            "Nokta hedef sistemin ulaştığı yerin dışında; değer yazılmadı.".to_owned()
        }
        ConvertError::NoLink => {
            "Datumlardan birinin WGS 84'e dönüşümü yok; değer yazılmadı.".to_owned()
        }
        ConvertError::NoGrid => {
            "Datum dönüşümünün ızgarası bu cihazda yok; değer yazılmadı.".to_owned()
        }
        ConvertError::OutsideGrid => {
            "Nokta datum dönüşümünün ızgarasının dışında; değer yazılmadı.".to_owned()
        }
    }
}
