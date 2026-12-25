//! Mesafe ölç, Alan hesapla and Parsel oluştur through the session, over the
//! native document: the web's `PathTool` with its `measureOnly` and
//! `parcelLayer` flags (docs/adr/0067). The drawing
//! (fixtures/interaction/v1/areas.kcad) holds parcels numbered 1, 2 and 3 on
//! Parseller (`parsel`) and nothing west of x = −17 m between y = 12 and 20.
//! Expected values are worked out by hand.

use crate::common;

use common::Bench;
use kentos_interaction::Level;

const AREAS: &str = include_str!("../../../../../fixtures/interaction/v1/areas.kcad");

fn bench(tool: &str) -> Bench {
    let mut b = Bench::on(AREAS);
    b.draft.snap = false;
    b.start(tool);
    b
}

/// The lines of the tag beside the cursor.
fn tag(b: &Bench) -> Vec<String> {
    let format = kentos_interaction::Format::default();
    let preview = b.session.preview(&format).expect("a tool runs");
    preview.tag.expect("a tag").lines
}

fn clicks(b: &mut Bench, pts: &[[f64; 2]]) {
    for &[de, dn] in pts {
        b.click(de, dn);
    }
}

#[test]
fn measure_says_the_total_length_and_writes_nothing() {
    let mut b = bench("measure");
    assert_eq!(
        b.session.prompt().text(),
        "Mesafe ölç: ilk noktayı belirtin [Sabit ilk nokta (S)]"
    );
    clicks(&mut b, &[[-14.0, 4.0], [-14.0, 10.0]]);
    // The tag adds the whole path's length, the cursor's segment included.
    b.move_to(-8.0, 10.0);
    let tag = tag(&b);
    assert_eq!(tag, ["6.000 m", "Açı 0.0000°", "Toplam 12.000 m"]);
    b.click(-8.0, 10.0);
    // A measure never closes: the first point again is one more point.
    b.click(-14.0, 4.0);
    assert_eq!(b.points(), 4);
    let revision = b.doc.revision();
    b.confirm();
    // 6 + 6 + √(36 + 36).
    assert_eq!(b.last_text(), Some("Toplam uzunluk 20.485 m (3 kenar)"));
    assert_eq!(b.last_level(), Some(Level::Success));
    assert_eq!(b.doc.revision(), revision, "nothing is written");
    assert!(!b.doc.can_undo());
    assert!(b.session.is_running(), "the tool waits for the next path");
    assert_eq!(b.points(), 0);
}

#[test]
fn area_says_the_area_and_perimeter_and_closes_on_its_first_corner() {
    let mut b = bench("area");
    assert_eq!(
        b.session.prompt().text(),
        "Alan hesapla: ilk noktayı belirtin [İçine tıkla (I)]"
    );
    clicks(
        &mut b,
        &[[-14.0, 4.0], [-8.0, 4.0], [-8.0, 10.0], [-14.0, 10.0]],
    );
    b.move_to(-14.0, 4.0);
    assert_eq!(tag(&b).last().map(String::as_str), Some("Alan 36.00 m²"));
    // Clicking the first corner closes the ring and measures it.
    b.click(-14.0, 4.0);
    assert_eq!(b.last_text(), Some("Alan 36.00 m²   Çevre 24.000 m"));
    assert!(!b.doc.can_undo(), "nothing is written");
    // Too few corners: the web's words, and the draft is dropped.
    clicks(&mut b, &[[-14.0, 4.0], [-8.0, 4.0]]);
    b.confirm();
    assert_eq!(
        b.last_text(),
        Some("Alan hesapla için en az 3 nokta gerekir.")
    );
    assert_eq!(b.points(), 0);
}

#[test]
fn g_while_a_length_is_waited_for_takes_the_point_back_and_ends_the_wait() {
    let mut b = bench("measure");
    clicks(&mut b, &[[-14.0, 4.0], [-14.0, 10.0]]);
    b.type_text("U");
    assert_eq!(
        b.session.prompt().text(),
        "Mesafe ölç: son doğrultuda devam edilecek uzunluğu yazın [Geri (G)]"
    );
    // G is the prompt's own option now, not Kapalı alan's shortcut (docs/adr/0069).
    assert_eq!(b.options(), ["G"]);
    b.type_text("G");
    assert_eq!(b.points(), 1);
    assert_eq!(b.options(), ["Y", "U", "İ", "A", "G"]);
    // A number is a point again, not a length.
    assert!(b.type_text("@0,5"));
    assert_eq!(b.points(), 2);
}

/// The empty drawing as a geographic project (EPSG:4326): its coordinates degrees of longitude and latitude.
fn geographic(tool: &str) -> Bench {
    let mut drawing: serde_json::Value = serde_json::from_str(common::EMPTY).expect("the drawing");
    drawing["settings"]["srid"] = serde_json::json!(4326);
    let mut b = Bench::on(&drawing.to_string());
    b.draft.snap = false;
    b.start(tool);
    b
}

/// A click at a longitude and latitude (the bench adds its origin).
fn at(b: &mut Bench, lon: f64, lat: f64) {
    b.click(lon - common::E, lat - common::N);
}

/// GIS-040 (docs/adr/1097): in a geographic project Mesafe ölç measures on the ellipsoid, in metres: 0.103° of
/// longitude is 9 287.328 m at 35.996° N and 5 747.400 m at 60° N (pyproj's Geod, WGS 84: 9287.328372554475 and
/// 5747.3995815299195), never “0.103 m”; Alan hesapla's 2° square from 36° N is 39 510 856 108.41 m² with a perimeter
/// of 799 896.451 m (pyproj: 39510856108.41333 and 799896.451280943; a square this large so that its last corner is
/// not taken for the first at the bench's 8 pixels a unit).
#[test]
fn a_geographic_project_measures_on_the_ellipsoid() {
    for (lat, want) in [(35.996, "9287.328 m"), (60.0, "5747.400 m")] {
        let mut b = geographic("measure");
        at(&mut b, 32.0, lat);
        at(&mut b, 32.103, lat);
        b.confirm();
        assert_eq!(
            b.last_text(),
            Some(format!("Elipsoit üstünde: uzunluk {want} (1 kenar)").as_str()),
            "{lat}"
        );
    }
    let mut b = geographic("area");
    for (lon, lat) in [(32.0, 36.0), (34.0, 36.0), (34.0, 38.0), (32.0, 38.0)] {
        at(&mut b, lon, lat);
    }
    b.confirm();
    let said = b.last_text().unwrap_or_default().to_owned();
    assert!(
        said.starts_with("Elipsoit üstünde: Alan 39510856108.41 m²"),
        "{said}"
    );
    assert!(said.ends_with("Çevre 799896.451 m"), "{said}");
}
