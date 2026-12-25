//! Bağlı görünümlerin bağı, ekran ölçeği ve görünüm başına zaman (docs/adr/0576 §1, §2) against
//! `fixtures/views/v1/links.json` (written by scripts/fixtures/view_link_cases.py from the ADR): the same IEEE
//! double operations, so the numbers are equal.

use kentos_geometry_core::tools::view_link::{Frame, Link, follow, screen_scale};
use kentos_geometry_core::vec2::Vec2;
use serde_json::Value;

fn cases() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/views/v1/links.json"
    );
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the cases")).expect("JSON");
    assert_eq!(v["format"], "kentos.view-link-cases");
    v
}

fn num(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn frame(v: &Value) -> Frame {
    Frame {
        centre: Vec2::new(num(&v["centre"][0]), num(&v["centre"][1])),
        scale: num(&v["scale"]),
        twist: num(&v["twist"]),
    }
}

#[test]
fn the_other_view_follows_as_the_link_says() {
    let file = cases();
    let list = file["follow"].as_array().expect("cases");
    assert!(list.len() >= 9);
    for c in list {
        let link = Link::from_key(c["link"].as_str().expect("link")).expect("a link");
        let got = follow(link, frame(&c["active"]), frame(&c["other"]));
        assert_eq!(got, frame(&c["expect"]), "{}", c["link"]);
    }
}

#[test]
fn the_screen_scale_is_one_over_the_scale_in_metres_per_pixel() {
    let file = cases();
    for c in file["scale"].as_array().expect("cases") {
        let got = screen_scale(num(&c["scale"]));
        assert_eq!(got, num(&c["expect"]), "{}", c["scale"]);
        if let Some(n) = c.get("n") {
            assert!((got - num(n)).abs() < 1e-9 * num(n), "1:{n}");
        }
    }
}
