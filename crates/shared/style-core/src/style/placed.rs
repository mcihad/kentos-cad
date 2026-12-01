//! A point's own symbol size and turn (Sembol yerleştir, docs/adr/9377): the library's marker as one placement draws
//! it. The desktop's layer program calls it as it calls `seen_through` (crates/native/style/src/program.rs); it is the
//! core's, for the clients to come (docs/adr/0228 §3, §4).
//!
//! A marker's size is its largest layer's (`natural_size`): Ağaç's 3.6 mm picture is 3.6, a sign of a 10 mm square
//! and a 3.8 mm text 10. A placement of `size` scales every layer by `size / natural`: its size and height, its offset,
//! its line and halo widths; a size on the ground writes the layers in metres (`"unit": "m"`), so the drawing scale
//! never changes it. Its turn is added to each layer's own (an expression's too).

use kentos_geometry_core::api::json::Json;

/// The largest numeric size (or a shape's height) among `symbol`'s layers, in their unit; none for a symbol that is
/// not a marker or whose layers are all sized by expressions.
pub fn natural_size(symbol: &Json) -> Option<f64> {
    if symbol.get("type") != &Json::Str("marker".into()) {
        return None;
    }
    let Json::Arr(layers) = symbol.get("layers") else {
        return None;
    };
    let mut most: Option<f64> = None;
    for layer in layers {
        if layer.get("enabled") == &Json::Bool(false) {
            continue;
        }
        for key in ["size", "height"] {
            if let Json::Num(v) = layer.get(key)
                && v.is_finite()
                && *v > 0.0
            {
                most = Some(most.map_or(*v, |m| kentos_num::maximum(m, *v)));
            }
        }
    }
    most
}

/// `symbol` drawn `size` large (paper mm, or metres when `world`) and turned `angle` degrees counter-clockwise more;
/// a symbol that is not a marker, or has no size of its own, comes back as it was.
pub fn placed(symbol: &Json, size: f64, world: bool, angle: f64) -> Json {
    let Some(natural) = natural_size(symbol) else {
        return symbol.clone();
    };
    if !(size.is_finite() && size > 0.0) {
        return symbol.clone();
    }
    let k = size / natural;
    let angle = if angle.is_finite() { angle } else { 0.0 };
    let mut out = symbol.clone();
    if let Json::Obj(fields) = &mut out
        && let Some((_, Json::Arr(layers))) = fields.iter_mut().find(|(key, _)| key == "layers")
    {
        for layer in layers {
            place_layer(layer, k, world, angle);
        }
    }
    out
}

/// One layer scaled `k` times (in metres when `world`) and turned `angle` more.
fn place_layer(layer: &mut Json, k: f64, world: bool, angle: f64) {
    let Json::Obj(fields) = layer else { return };
    for (key, value) in fields.iter_mut() {
        match (key.as_str(), value) {
            ("size" | "height" | "strokeWidth", Json::Num(v)) => *v *= k,
            ("offset", Json::Arr(xy)) => {
                for v in xy {
                    if let Json::Num(n) = v {
                        *n *= k;
                    }
                }
            }
            ("halo", Json::Obj(halo)) => {
                if let Some((_, Json::Num(w))) = halo.iter_mut().find(|(k2, _)| k2 == "width") {
                    *w *= k;
                }
            }
            _ => {}
        }
    }
    if angle != 0.0 {
        let turned = match fields
            .iter()
            .find(|(key, _)| key == "rotation")
            .map(|(_, v)| v)
        {
            None | Some(Json::Null) => Json::Num(angle),
            Some(Json::Num(r)) => Json::Num(r + angle),
            // An expression's turn, its fallback too.
            Some(Json::Obj(dd)) => {
                let mut dd = dd.clone();
                for (key, v) in dd.iter_mut() {
                    match (key.as_str(), &*v) {
                        ("expr", Json::Str(e)) => *v = Json::Str(format!("({e}) + {angle}")),
                        ("fallback", Json::Num(f)) => *v = Json::Num(f + angle),
                        _ => {}
                    }
                }
                Json::Obj(dd)
            }
            Some(other) => other.clone(),
        };
        match fields.iter_mut().find(|(key, _)| key == "rotation") {
            Some((_, v)) => *v = turned,
            None => fields.push(("rotation".to_owned(), turned)),
        }
    }
    if world {
        let metres = Json::Str("m".to_owned());
        match fields.iter_mut().find(|(key, _)| key == "unit") {
            Some((_, v)) => *v = metres,
            None => fields.push(("unit".to_owned(), metres)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TREE: &str = r##"{"type":"marker","layers":[{"type":"svg","asset":"genel.svg.agac","size":3.6,"fill":"#3E8E41"}]}"##;
    const SIGN: &str = r##"{"type":"marker","layers":[
        {"type":"shape","shape":"square","size":10,"strokeWidth":0.3,"offset":[1,-2]},
        {"type":"text","text":"DKK","size":3.8,"rotation":15,"halo":{"color":"#fff","width":0.5}},
        {"type":"text","text":"x","size":2,"rotation":{"expr":"\"Yön\"","fallback":10}}]}"##;

    fn layer(s: &Json, i: usize) -> &Json {
        let Json::Arr(layers) = s.get("layers") else {
            panic!("layers")
        };
        &layers[i]
    }

    fn num(v: &Json) -> f64 {
        match v {
            Json::Num(n) => *n,
            other => panic!("not a number: {other:?}"),
        }
    }

    #[test]
    fn a_marker_s_size_is_its_largest_layer_s() {
        assert_eq!(natural_size(&Json::parse(TREE).unwrap()), Some(3.6));
        assert_eq!(natural_size(&Json::parse(SIGN).unwrap()), Some(10.0));
        let fill =
            Json::parse(r##"{"type":"fill","layers":[{"type":"simpleFill","color":"#000"}]}"##)
                .unwrap();
        assert_eq!(natural_size(&fill), None);
        assert_eq!(placed(&fill, 3.0, false, 30.0), fill);
    }

    #[test]
    fn a_placement_scales_every_length_and_adds_its_turn() {
        let sign = Json::parse(SIGN).unwrap();
        let big = placed(&sign, 20.0, false, 30.0);
        assert_eq!(num(layer(&big, 0).get("size")), 20.0);
        assert!((num(layer(&big, 0).get("strokeWidth")) - 0.6).abs() < 1e-12);
        assert_eq!(
            layer(&big, 0).get("offset"),
            &Json::parse("[2,-4]").unwrap()
        );
        assert_eq!(num(layer(&big, 0).get("rotation")), 30.0);
        assert!((num(layer(&big, 1).get("size")) - 7.6).abs() < 1e-12);
        assert_eq!(num(layer(&big, 1).get("rotation")), 45.0);
        assert_eq!(num(layer(&big, 1).get("halo").get("width")), 1.0);
        assert_eq!(
            layer(&big, 2).get("rotation").get("expr"),
            &Json::Str("(\"Yön\") + 30".into())
        );
        assert_eq!(num(layer(&big, 2).get("rotation").get("fallback")), 40.0);
        assert_eq!(layer(&big, 0).get("unit"), &Json::Null);
        // The library's symbol is not changed.
        assert_eq!(num(layer(&sign, 0).get("size")), 10.0);
    }

    #[test]
    fn a_size_on_the_ground_is_in_metres() {
        let tree = placed(&Json::parse(TREE).unwrap(), 6.0, true, 0.0);
        assert!((num(layer(&tree, 0).get("size")) - 6.0).abs() < 1e-12);
        assert_eq!(layer(&tree, 0).get("unit"), &Json::Str("m".into()));
        assert_eq!(layer(&tree, 0).get("rotation"), &Json::Null);
    }

    #[test]
    fn a_size_that_is_not_one_leaves_the_symbol() {
        let tree = Json::parse(TREE).unwrap();
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(placed(&tree, bad, false, 0.0), tree);
        }
    }
}
