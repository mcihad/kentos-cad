//! MPYY's building order signs in the shipped library.

const LIBRARY: &str = include_str!("../../assets/system-library.kstil");

/// The building order signs stand even (usage review of 1 December 2026): in each circle the top and the bottom row as
/// far from the middle, the order ending as far left of the dash's middle as the storeys start right of it; in a split
/// circle the word and the value as far from the line; Yençok on one line with its "=" between the word and the value.
#[test]
fn mpyy_building_order_signs_stand_even() {
    let library: serde_json::Value = serde_json::from_str(LIBRARY).expect("the library");
    let sign = |id: &str| -> Vec<serde_json::Value> {
        library["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|i| i["id"] == format!("mpyy.uip.yapi-duzeni.{id}"))
            .and_then(|i| i["symbol"]["layers"].as_array().cloned())
            .unwrap_or_else(|| panic!("{id}"))
    };
    let at = |l: &serde_json::Value| -> (f64, f64) {
        let o = &l["offset"];
        (o[0].as_f64().unwrap_or(0.0), o[1].as_f64().unwrap_or(0.0))
    };
    for id in [
        "ayrik-duzen",
        "bitisik-duzen",
        "blok-duzen",
        "kat-adedi",
        "on-bahce-mesafesi",
        "yan-bahce-mesafesi",
    ] {
        let layers = sign(id);
        let texts: Vec<_> = layers.iter().filter(|l| l["type"] == "text").collect();
        assert_eq!(texts.len(), 5, "{id}: top, order, dash, storeys, bottom");
        let (top, order, dash, storeys, bottom) =
            (texts[0], texts[1], texts[2], texts[3], texts[4]);
        assert_eq!(at(top).1, -at(bottom).1, "{id}: the rows");
        assert!(at(top).1 > 4.0, "{id}: rows apart");
        assert_eq!(at(dash), (0.0, 0.0), "{id}: the dash in the middle");
        assert_eq!(order["anchor"], "right", "{id}");
        assert_eq!(storeys["anchor"], "left", "{id}");
        assert_eq!(at(order).0, -at(storeys).0, "{id}: as far from the dash");
        assert!(at(storeys).0 >= 1.5, "{id}: room either side of the dash");
        assert_eq!((at(order).1, at(storeys).1), (0.0, 0.0), "{id}");
    }
    for id in [
        "taban-alani-kat-sayisi-taks",
        "kat-alani-kat-sayisi-kaks-emsal",
    ] {
        let layers = sign(id);
        let texts: Vec<_> = layers.iter().filter(|l| l["type"] == "text").collect();
        assert_eq!(
            at(texts[0]).1,
            -at(texts[1]).1,
            "{id}: as far from the line"
        );
    }
    let height = sign("bina-yuksekligi");
    let rows: Vec<f64> = height
        .iter()
        .filter(|l| l["size"] == 7)
        .map(|l| at(l).1)
        .collect();
    assert_eq!(rows, [0.0, 0.0, 0.0], "Y, = and the value on one line");
    let eq = height.iter().find(|l| l["text"] == "=").expect("the =");
    let word = height.iter().find(|l| l["text"] == "ençok").expect("ençok");
    let value = height
        .iter()
        .find(|l| l["text"].is_object())
        .expect("the value");
    // Offsets as written in the file: compared to a thousandth of a millimetre.
    assert!(
        ((at(eq).0 - at(word).0) - (at(value).0 - at(eq).0)).abs() < 1e-3,
        "the word and the value as far from the ="
    );
}
