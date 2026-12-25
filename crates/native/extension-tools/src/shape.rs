//! A shape given as GeoJSON read into a KentOS object: a synthetic drawing's (docs/adr/8057 §37).

use std::collections::BTreeMap;

use kentos_commands::Entity;
use serde_json::{Value, json};

/// A GeoJSON position as KentOS's point: its first two numbers (an elevation after them is left), finite.
fn position(at: &str, v: &Value) -> Result<Value, String> {
    let xy = v
        .as_array()
        .filter(|p| p.len() >= 2)
        .and_then(|p| Some((p[0].as_f64()?, p[1].as_f64()?)));
    match xy {
        Some((x, y)) if x.is_finite() && y.is_finite() && x.abs() < 1e10 && y.abs() < 1e10 => {
            Ok(json!({ "x": x, "y": y }))
        }
        _ => Err(format!(
            "{at}: bir konum iki sonlu sayı olmalı ([x, y], metre)."
        )),
    }
}

/// A line's or a ring's positions; a ring's closing position (its first again, as GeoJSON writes it) left out.
fn positions(at: &str, v: &Value, ring: bool) -> Result<Vec<Value>, String> {
    let list = v
        .as_array()
        .ok_or_else(|| format!("{at}: bir konum listesi olmalı."))?;
    let mut out = list
        .iter()
        .enumerate()
        .map(|(i, p)| position(&format!("{at}[{i}]"), p))
        .collect::<Result<Vec<_>, _>>()?;
    if ring && out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    let least = if ring { 3 } else { 2 };
    if out.len() < least {
        return Err(format!(
            "{at}: bir {} en az {least} köşe ister.",
            if ring { "alan halkası" } else { "çizgi" }
        ));
    }
    Ok(out)
}

/// A GeoJSON polygon's rings as KentOS's: its outline's points and its holes.
fn area(at: &str, v: &Value) -> Result<(Vec<Value>, Vec<Value>), String> {
    let rings = v
        .as_array()
        .filter(|r| !r.is_empty())
        .ok_or_else(|| format!("{at}: bir alanın en az bir halkası olmalı (boş şekil)."))?;
    let outline = positions(&format!("{at}[0]"), &rings[0], true)?;
    let holes = rings[1..]
        .iter()
        .enumerate()
        .map(|(i, r)| Ok(json!({ "pts": positions(&format!("{at}[{}]", i + 1), r, true)? })))
        .collect::<Result<Vec<_>, String>>()?;
    Ok((outline, holes))
}

/// A GeoJSON shape (RFC 7946: what `ext.polygon`, shapely's and GeoPandas' `__geo_interface__` give) as an object on
/// `layer`: a point, a line or an area, each of one part or several, an area with its holes. `at` names its place in a
/// refusal.
pub(crate) fn shape(
    at: &str,
    g: &Value,
    layer: &str,
    attrs: BTreeMap<String, String>,
) -> Result<Entity, String> {
    // A GeoJSON feature's shape is its geometry.
    let g = if g.get("type").and_then(Value::as_str) == Some("Feature") {
        g.get("geometry").unwrap_or(&Value::Null)
    } else {
        g
    };
    let kind = g.get("type").and_then(Value::as_str).unwrap_or_default();
    let coordinates = g.get("coordinates").unwrap_or(&Value::Null);
    let c = format!("{at}.coordinates");
    let parts = |list: &Value| -> Result<Vec<Value>, String> {
        list.as_array()
            .filter(|l| !l.is_empty())
            .cloned()
            .ok_or_else(|| format!("{c}: boş şekil."))
    };
    let mut object = json!({ "id": 0, "layerId": layer, "attrs": attrs });
    match kind {
        "Point" => {
            object["kind"] = json!("point");
            object["p"] = position(&c, coordinates)?;
        }
        "MultiPoint" => {
            let list = parts(coordinates)?;
            object["kind"] = json!("point");
            object["p"] = position(&format!("{c}[0]"), &list[0])?;
            if list.len() > 1 {
                object["parts"] = Value::Array(
                    list[1..]
                        .iter()
                        .enumerate()
                        .map(|(i, p)| Ok(json!({ "p": position(&format!("{c}[{}]", i + 1), p)? })))
                        .collect::<Result<_, String>>()?,
                );
            }
        }
        "LineString" => {
            object["kind"] = json!("polyline");
            object["pts"] = Value::Array(positions(&c, coordinates, false)?);
        }
        "MultiLineString" => {
            let list = parts(coordinates)?;
            object["kind"] = json!("polyline");
            object["pts"] = Value::Array(positions(&format!("{c}[0]"), &list[0], false)?);
            if list.len() > 1 {
                object["parts"] = Value::Array(
                    list[1..]
                        .iter()
                        .enumerate()
                        .map(|(i, l)| {
                            Ok(json!({ "pts": positions(&format!("{c}[{}]", i + 1), l, false)? }))
                        })
                        .collect::<Result<_, String>>()?,
                );
            }
        }
        "Polygon" => {
            let (outline, holes) = area(&c, coordinates)?;
            object["kind"] = json!("polygon");
            object["pts"] = Value::Array(outline);
            if !holes.is_empty() {
                object["holes"] = Value::Array(holes);
            }
        }
        "MultiPolygon" => {
            let list = parts(coordinates)?;
            let (outline, holes) = area(&format!("{c}[0]"), &list[0])?;
            object["kind"] = json!("polygon");
            object["pts"] = Value::Array(outline);
            if !holes.is_empty() {
                object["holes"] = Value::Array(holes);
            }
            if list.len() > 1 {
                object["parts"] = Value::Array(
                    list[1..]
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            let (pts, holes) = area(&format!("{c}[{}]", i + 1), p)?;
                            Ok(if holes.is_empty() {
                                json!({ "pts": pts })
                            } else {
                                json!({ "pts": pts, "holes": holes })
                            })
                        })
                        .collect::<Result<_, String>>()?,
                );
            }
        }
        other => {
            return Err(format!(
                "{at}: “{other}” şekli yazılamaz (Point, LineString, Polygon ve çok parçalıları; GeoJSON)."
            ));
        }
    }
    serde_json::from_value(object).map_err(|e| format!("{at}: şekil okunamadı ({e})."))
}
