//! Each tool's shared cases, run as they say, and the defaults the tools take (cases.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// The query tools' cases (docs/adr/0200): the same run here and on the
/// drawing's reading copy as the background runs it.
#[test]
fn the_query_cases_do_what_they_say() {
    let file = case_file("queries.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check(c, play(c, &registry, false, &file["files"]), tol);
        found.extend(check(c, play(c, &registry, true, &file["files"]), tol));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 20, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// The proximity tools' cases (docs/adr/0215): written by the independent
/// reference (scripts/fixtures/proximity_cases.py); the same run here and on
/// the drawing's reading copy as the background runs it.
#[test]
fn the_proximity_cases_do_what_they_say() {
    let file = case_file("proximity.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check(c, play(c, &registry, false, &file["files"]), tol);
        found.extend(check(c, play(c, &registry, true, &file["files"]), tol));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 9, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// The Katman tools' cases (docs/adr/0217): written by the independent
/// reference (scripts/fixtures/layer_ops_cases.py); the same run here and on
/// the drawing's reading copy as the background runs it.
#[test]
fn the_layer_tool_cases_do_what_they_say() {
    let file = case_file("layers.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check(c, play(c, &registry, false, &file["files"]), tol);
        found.extend(check(c, play(c, &registry, true, &file["files"]), tol));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 15, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Geometri dönüştürme's cases (docs/adr/0218): written by the independent
/// reference (scripts/fixtures/convert_cases.py); the same run here and on
/// the drawing's reading copy as the background runs it; computed bulges,
/// elevations, angles and parts within the tolerance (`toleranceFields`).
#[test]
fn the_conversion_cases_do_what_they_say() {
    let file = case_file("convert.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let more: Vec<String> = file["toleranceFields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_full(
            c,
            play(c, &registry, false, &file["files"]),
            tol,
            tol,
            &more,
        );
        found.extend(check_full(
            c,
            play(c, &registry, true, &file["files"]),
            tol,
            tol,
            &more,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 23, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Tablodan nokta's cases (docs/adr/0223 §5): written by the independent
/// reference (scripts/fixtures/table_points_cases.py: the tables read by the
/// table reader's rule, the points moved with PROJ); the same run here and on
/// the drawing's reading copy as the background runs it.
#[test]
fn the_table_point_cases_do_what_they_say() {
    table_point_cases("table-points.json", 4);
}

/// Tablodan nokta from every system its Koordinat sistemi offers (docs/adr/0741):
/// scripts/fixtures/table_points_systems_cases.py puts two places into each
/// system and moves them to the drawing's with PROJ's named EPSG paths.
#[test]
fn the_table_point_system_cases_do_what_they_say() {
    table_point_cases("table-points-systems.json", 24);
}

/// Doğrusal referans (docs/adr/0224 §5) against the independent
/// reference (scripts/fixtures/lrs_processing_cases.py on lrs_cases.py's
/// rules); the same run here and on the drawing's reading copy as the
/// background runs it.
#[test]
fn the_linear_referencing_cases_do_what_they_say() {
    let file = case_file("lrs.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let more: Vec<String> = file["toleranceFields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_full(
            c,
            play(c, &registry, false, &file["files"]),
            tol,
            tol,
            &more,
        );
        found.extend(check_full(
            c,
            play(c, &registry, true, &file["files"]),
            tol,
            tol,
            &more,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 14, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Geometri üretimi's cases (docs/adr/0219): written by the independent
/// reference (scripts/fixtures/generate_cases.py: exact cells and triangles,
/// GEOS beside them); the same run here and on the drawing's reading copy as
/// the background runs it; radii and elevations within the tolerance.
#[test]
fn the_generation_cases_do_what_they_say() {
    let file = case_file("generate.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let more: Vec<String> = file["toleranceFields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_full(
            c,
            play(c, &registry, false, &file["files"]),
            tol,
            tol,
            &more,
        );
        found.extend(check_full(
            c,
            play(c, &registry, true, &file["files"]),
            tol,
            tol,
            &more,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 20, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Genelleştirme's cases (docs/adr/0221): written by the independent reference
/// (scripts/fixtures/generalize_cases.py: the ADR's rules in the same order,
/// corners' triangles on fractions, the closings' areas worked by hand beside
/// GEOS's, GEOS's unions for the joinings); the same run here and on the
/// drawing's reading copy; elevations and the closings' areas within the
/// tolerance.
#[test]
fn the_generalization_cases_do_what_they_say() {
    let file = case_file("generalize.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let more: Vec<String> = file["toleranceFields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_full(
            c,
            play(c, &registry, false, &file["files"]),
            tol,
            tol,
            &more,
        );
        found.extend(check_full(
            c,
            play(c, &registry, true, &file["files"]),
            tol,
            tol,
            &more,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 22, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Örnekleme's cases (docs/adr/0220): written by the independent reference
/// (scripts/fixtures/sampling_cases.py: the ADR's lattices and seeded
/// numbers, points in areas decided on fractions, GEOS's distance for
/// Nesnelere değenler and its intersection for the pieces); the same run
/// here and on the drawing's reading copy; elevations within the tolerance.
#[test]
fn the_sampling_cases_do_what_they_say() {
    let file = case_file("sampling.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let more: Vec<String> = file["toleranceFields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_full(
            c,
            play(c, &registry, false, &file["files"]),
            tol,
            tol,
            &more,
        );
        found.extend(check_full(
            c,
            play(c, &registry, true, &file["files"]),
            tol,
            tol,
            &more,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 29, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Veri aktar's cases (docs/adr/0216): written by the independent reference
/// (scripts/fixtures/transfer_cases.py); the same run here and on the
/// drawing's reading copy as the background runs it.
#[test]
fn the_transfer_cases_do_what_they_say() {
    let file = case_file("transfer.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check(c, play(c, &registry, false, &file["files"]), tol);
        found.extend(check(c, play(c, &registry, true, &file["files"]), tol));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 7, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Adres's cases (docs/adr/0229 §11, §12): written by
/// scripts/fixtures/address_processing_cases.py from the locator's
/// independent reference; the same run here and on the drawing's reading
/// copy as the background runs it (the tools run only there).
#[test]
fn the_address_cases_do_what_they_say() {
    let file = case_file("address.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check(c, play(c, &registry, false, &file["files"]), tol);
        found.extend(check(c, play(c, &registry, true, &file["files"]), tol));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 8, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Adresleri eşle with an online provider (docs/adr/0229 §10, §11): the
/// provider is asked once for each address (rows of one folded address
/// share its answer, an empty row asks nothing), and the best candidate by
/// KentOS's score is written at its place in the project's system with the
/// provider's name, attribution and own score.
#[test]
fn an_online_provider_is_asked_once_for_each_address() {
    use kentos_geometry_core::crs::{Datum, System, transform_in};
    use kentos_geometry_core::ops::geocode::{Status, parse};
    use kentos_services::geocode::providers::Providers;
    use kentos_services::geocode::{read, score};

    let registry = Registry::builtin();
    let tool = registry.tool("address.geocode").expect("the tool");
    let mut nominatim = Providers::default().resolved().remove(0);
    assert_eq!(nominatim.id, "nominatim-osm");
    nominatim.enabled = true;
    nominatim.accepted = Some(nominatim.terms);
    let body = std::fs::read(folder().join("../../geocode/v1/answers/nominatim-search.json"))
        .expect("the answer reads");
    let canned = Arc::new(Canned {
        providers: vec![nominatim.clone()],
        body: body.clone(),
        heard: Mutex::new(Vec::new()),
    });
    let mut host = TestHost {
        doc: load("address.kcad"),
        selection: Vec::new(),
        view: None,
    };
    let before = state(&host.doc);
    let mut values = default_values(&tool, &Defaults::of(&host.doc));
    let rows = json!([
        ["No", "Adres"],
        ["1", "Atatürk Bulvarı, Çankaya"],
        ["2", "  ATATÜRK bulvarı,   Çankaya "],
        ["3", ""],
    ]);
    values.insert("file".into(), json!({ "name": "liste.csv", "rows": rows }));
    values.insert("address".into(), json!("Adres"));
    values.insert("via".into(), json!("provider:nominatim-osm"));
    let mut runner = Runner::new();
    let mut log = Vec::new();
    let job = match runner.prepare(&host, &tool, &values, false, &mut log) {
        Prepared::Ready(job) => job,
        Prepared::Done(_) => panic!("the run is prepared: {log:?}"),
    };
    let copy = host.doc.reading_copy();
    let result = Runner::compute(
        &job,
        &copy,
        &mut Online {
            log: &mut log,
            host: canned.clone(),
        },
    );
    let outcome = runner.finish(&mut host, job, result, false, &mut log);
    let heard = canned
        .heard
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert!(heard[0].starts_with("https://nominatim.openstreetmap.org/search?q=Atat%C3%BCrk%20Bulvar%C4%B1,%20%C3%87ankaya&"), "{}", heard[0]);
    let seen = observed(&Seen {
        outcome,
        log,
        host,
        before,
    });
    // The candidate the core's score picks (the answer has several Atatürk
    // Bulvarı in Çankaya: a tie, written as the run asks), and its place in TUREF / TM30.
    let parts = parse("Atatürk Bulvarı, Çankaya");
    let read = read::forward(nominatim.kind, &body).expect("the answer reads");
    let (i, points, _, status) = score::pick(&parts, &read.candidates, 85).expect("a candidate");
    assert_ne!(status, Status::Unmatched);
    let (matched, tied) = if status == Status::Tied {
        (0, 2)
    } else {
        (2, 0)
    };
    assert_eq!(seen["status"], "ok", "{seen}");
    assert_eq!(
        seen["summary"],
        format!(
            "3 satırdan {matched} eşleşti, {tied} belirsiz, 0 eşleşmedi, 1 boş; 2 nokta yazıldı."
        )
    );
    let c = &read.candidates[i];
    let wgs84 = System::Geographic {
        datum: Datum::Wgs84,
    };
    let doc = load("address.kcad");
    let s = doc.settings();
    let system = kentos_project::systems::own(s)
        .and_then(|o| o.system)
        .expect("the project's system");
    let place = transform_in(
        &wgs84,
        &system,
        kentos_geometry_core::vec2::Vec2::new(c.lon, c.lat),
        &kentos_project::systems::choices(s),
    )
    .expect("the place transforms")
    .point;
    let added = seen["added"].as_array().expect("added");
    assert_eq!(added.len(), 2, "{seen}");
    for (a, text) in added
        .iter()
        .zip(["Atatürk Bulvarı, Çankaya", "ATATÜRK bulvarı,   Çankaya"])
    {
        assert_eq!(a["layerId"], "islem-adresler");
        let attrs = &a["attrs"];
        assert_eq!(attrs["Durum"], status.word());
        assert_eq!(attrs["Puan"], points.to_string());
        assert_eq!(attrs["Eşleşen adres"], c.label.as_str());
        assert_eq!(attrs["Kaynak"], nominatim.name.as_str());
        assert_eq!(attrs["Atıf"], nominatim.attribution.as_str());
        assert_eq!(attrs["Girdi adresi"], text);
        let (x, y) = (
            a["p"]["x"].as_f64().expect("x"),
            a["p"]["y"].as_f64().expect("y"),
        );
        assert!(
            (x - place.x).abs() <= 1e-6 && (y - place.y).abs() <= 1e-6,
            "{x} {y} {place:?}"
        );
    }
}

/// The geometry tools' cases (docs/adr/0201): the same run here and on the
/// drawing's reading copy as the background runs it; new objects measured.
#[test]
fn the_geometry_cases_do_what_they_say() {
    let file = case_file("geometry.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let measure_tol = file["measureTolerance"]
        .as_f64()
        .expect("a measure tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_measured(c, play(c, &registry, false, &json!({})), tol, measure_tol);
        found.extend(check_measured(
            c,
            play(c, &registry, true, &json!({})),
            tol,
            measure_tol,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 19, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// İmar planını denetle (docs/adr/3840): `cad.zoning.check`'s shared cases' drawings from the toolbox; the table, the
/// selection and, asked to, the road regions written as areas on the error layer, measured (zoning_processing_cases.py).
#[test]
fn the_zoning_cases_do_what_they_say() {
    let file = case_file("zoning.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let measure_tol = file["measureTolerance"]
        .as_f64()
        .expect("a measure tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_measured(c, play(c, &registry, false, &json!({})), tol, measure_tol);
        found.extend(check_measured(
            c,
            play(c, &registry, true, &json!({})),
            tol,
            measure_tol,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert_eq!(report.len(), 3);
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Altyapı bağlarını çiz (docs/adr/3860): `cad.scenarios.impact`'s shared case's drawing from the toolbox; each link
/// a line on its layer, measured, its fields and the table the case's (scenario_links_processing_cases.py).
#[test]
fn the_scenario_link_cases_do_what_they_say() {
    let file = case_file("scenario-links.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let measure_tol = file["measureTolerance"]
        .as_f64()
        .expect("a measure tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_measured(c, play(c, &registry, false, &json!({})), tol, measure_tol);
        found.extend(check_measured(
            c,
            play(c, &registry, true, &json!({})),
            tol,
            measure_tol,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert_eq!(report.len(), 2);
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Koordinat sistemine dönüştür from every source system it offers
/// (docs/adr/0741): scripts/fixtures/reproject_systems_cases.py puts a parcel
/// into each system and moves its corners with PROJ's named EPSG paths.
#[test]
fn the_reproject_system_cases_do_what_they_say() {
    let file = case_file("reproject.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let found = check_measured(c, play(c, &registry, false, &json!({})), tol, tol);
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 23, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Mekânsal istatistik's cases (docs/adr/0238): the same run here and on the
/// drawing's reading copy; centres, circles, ellipses and copies.
#[test]
fn the_spatial_stats_cases_do_what_they_say() {
    let file = case_file("spatial-stats.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = Vec::new();
        for on_copy in [false, true] {
            let seen = play(c, &registry, on_copy, &json!({}));
            // Each new layer right above its input's (its group, the place before it).
            for (new, at) in c["expect"]["layerAbove"]
                .as_object()
                .cloned()
                .unwrap_or_default()
            {
                let layers = seen.host.doc.layers();
                let (a, b) = (
                    layers.place_of(&new),
                    layers.place_of(at.as_str().unwrap_or("")),
                );
                if !matches!((&a, &b), (Some((g, i)), Some((h, j))) if g == h && i + 1 == *j) {
                    found.push(format!("{}: “{new}” is at {a:?}, “{at}” at {b:?}", c["id"]));
                }
            }
            found.extend(check(c, seen, tol));
        }
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 18, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Permutation inference, multiple testing correction and the experiment profile (docs/adr/0520): Moran I, Sıcak
/// nokta and Yerel Moran against `scripts/fixtures/spatial_inference_cases.py`, here and on the drawing's reading
/// copy (the same seed, the same p values).
#[test]
fn the_spatial_inference_cases_do_what_they_say() {
    let file = case_file("spatial-inference.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = Vec::new();
        for on_copy in [false, true] {
            let seen = play(c, &registry, on_copy, &json!({}));
            found.extend(check(c, seen, tol));
        }
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 13, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Ağ analizi's tools' cases (docs/adr/0209 §6, §7): the same run here and on the drawing's reading copy; new
/// objects measured (the areas within the file's tolerance: shapely's against the core's exact arcs).
#[test]
fn the_network_cases_do_what_they_say() {
    let file = case_file("network.json");
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let measure_tol = file["measureTolerance"]
        .as_f64()
        .expect("a measure tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let mut found = check_measured(c, play(c, &registry, false, &json!({})), tol, measure_tol);
        found.extend(check_measured(
            c,
            play(c, &registry, true, &json!({})),
            tol,
            measure_tol,
        ));
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(report.len() >= 9, "{} cases", report.len());
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// Each drawing's defaults and each tool's default values on it, as the web reads them.
#[test]
fn the_defaults_the_tools_take_from_the_drawing() {
    let (
        file,
        geometry,
        network,
        surface,
        interpolation,
        raster_ops,
        raster_vector,
        hydrology,
        distance,
        suitability,
        spatial_stats,
        spatial_inference,
        remote,
        multidim,
        zoning,
        links,
    ) = (
        cases(),
        case_file("geometry.json"),
        case_file("network.json"),
        case_file("surface.json"),
        case_file("interpolation.json"),
        case_file("raster-ops.json"),
        case_file("raster-vector.json"),
        case_file("hydrology.json"),
        case_file("distance.json"),
        case_file("suitability.json"),
        case_file("spatial-stats.json"),
        case_file("spatial-inference.json"),
        case_file("remote.json"),
        case_file("multidim.json"),
        case_file("zoning.json"),
        case_file("scenario-links.json"),
    );
    let registry = Registry::builtin();
    let lookup = |id: &str| registry.tool(id);
    let documents = file["documents"]
        .as_object()
        .expect("documents")
        .iter()
        .chain(geometry["documents"].as_object().expect("documents"))
        .chain(network["documents"].as_object().expect("documents"))
        .chain(surface["documents"].as_object().expect("documents"))
        .chain(interpolation["documents"].as_object().expect("documents"))
        .chain(raster_ops["documents"].as_object().expect("documents"))
        .chain(raster_vector["documents"].as_object().expect("documents"))
        .chain(hydrology["documents"].as_object().expect("documents"))
        .chain(distance["documents"].as_object().expect("documents"))
        .chain(suitability["documents"].as_object().expect("documents"))
        .chain(spatial_stats["documents"].as_object().expect("documents"))
        .chain(
            spatial_inference["documents"]
                .as_object()
                .expect("documents"),
        )
        .chain(remote["documents"].as_object().expect("documents"))
        .chain(multidim["documents"].as_object().expect("documents"))
        .chain(zoning["documents"].as_object().expect("documents"))
        .chain(links["documents"].as_object().expect("documents"));
    for (name, d) in documents {
        let doc = load(name);
        let defaults = Defaults::of(&doc);
        assert!(
            same(&defaults.to_json(), &d["defaults"]),
            "{name}: {} ≠ {}",
            defaults.to_json(),
            d["defaults"]
        );
        for (id, values) in d["tools"].as_object().expect("tools") {
            let tool = registry
                .tool(id)
                .or_else(|| registry.model(id).map(|m| model_as_tool(m, &lookup)))
                .unwrap_or_else(|| panic!("{id} yok"));
            let got = Value::Object(default_values(&tool, &defaults));
            assert!(same(&got, values), "{id}: {got} ≠ {values}");
        }
    }
}

/// The desktop computes a large job on another thread, on the drawing's
/// reading copy, and applies the result on the drawing it shows; a model
/// runs whole on the copy and is replayed on the drawing: every case ends
/// the same that way.
#[test]
fn every_case_does_the_same_computed_on_a_copy_of_the_drawing() {
    fn sent<T: Send>() {}
    sent::<kentos_processing::Job>();
    sent::<Document>();
    sent::<kentos_processing::RunResult>();
    sent::<kentos_processing::Model>();
    sent::<kentos_processing::model_runner::RecordedStep>();
    let file = cases();
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let (mut tools, mut models) = (0, 0);
    for c in file["cases"].as_array().expect("cases") {
        if c["run"].get("tool").is_some() {
            tools += 1;
        } else {
            models += 1;
        }
        problems.extend(check(c, play(c, &registry, true, &file["files"]), tol));
    }
    assert!(
        tools > 10 && models > 0,
        "{tools} tool cases, {models} model cases"
    );
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn every_case_does_what_it_says() {
    let file = cases();
    let tol = file["tolerance"].as_f64().expect("a tolerance");
    let registry = Registry::builtin();
    let mut problems = Vec::new();
    let mut report = Vec::new();
    for c in file["cases"].as_array().expect("cases") {
        let found = check(c, play(c, &registry, false, &file["files"]), tol);
        report.push(format!(
            "{} {}: {}",
            if found.is_empty() { "✓" } else { "✗" },
            c["id"].as_str().unwrap_or("?"),
            c["title"].as_str().unwrap_or("")
        ));
        problems.extend(found);
    }
    println!("{}", report.join("\n"));
    assert!(
        problems.is_empty(),
        "\n{}\n\n{}",
        report.join("\n"),
        problems.join("\n")
    );
}

/// A layer's filter leaves its objects out of the calls to other layers
/// (docs/adr/0214 §3, docs/adr/0211 §1) as it does of the inputs: the trees
/// inside each parcel of the query drawing, all of them and then the pines only.
#[test]
fn a_layer_filter_leaves_its_objects_out_of_the_calls_to_other_layers() {
    use kentos_expression::rows::As;
    use kentos_expression::world::{World, WorldLayer};
    use kentos_expression::{Schema, Value as V};
    use kentos_processing::expression::{EntityObjects, Evaluation, evaluate_in};
    use kentos_processing::runner::world_layers;

    let counts = |doc: &Document| -> Vec<V<'static>> {
        let schema = Schema {
            world: true,
            relations: false,
            ..Schema::default()
        };
        let expr = kentos_expression::compile_with("kesişen_sayısı('Ağaç')", &schema)
            .expect("the expression compiles");
        let parcels: Vec<&Entity> = doc.by_layer("parsel").collect();
        let layer_name = |id: &str| {
            doc.layers()
                .get(id)
                .map_or_else(|| id.to_owned(), |l| l.name.clone())
        };
        let store = kentos_processing::geometry::RunGeometry::of(doc.entities());
        let looked_at = world_layers([&expr], &parcels, doc);
        let objects: Vec<(String, EntityObjects)> = looked_at
            .iter()
            .map(|(name, l)| {
                (
                    name.clone(),
                    EntityObjects::new(l, &layer_name, Some(store.store())),
                )
            })
            .collect();
        let world = World {
            layers: objects
                .iter()
                .map(|(name, o)| WorldLayer {
                    name: name.clone(),
                    ids: o.ids(),
                    objects: o,
                })
                .collect(),
            store: Some(store.store()),
        };
        let how = Evaluation {
            layer_name: &layer_name,
            store: Some(store.store()),
            world: Some(&world),
            externals: None,
        };
        evaluate_in(&expr, &parcels, &how, As::Value)
    };
    let mut doc = load("queries.kcad");
    let all = counts(&doc);
    doc.set_layer_filter(
        "agac",
        Some(kentos_commands::LayerFilter {
            expression: Some("Tür = 'Çam'".into()),
            objects: Vec::new(),
        }),
        "Süzgeç",
    )
    .expect("the filter is set");
    let pines = counts(&doc);
    let n = |v: &[V<'static>]| -> Vec<f64> {
        v.iter()
            .map(|x| match x {
                V::Num(n) => *n,
                _ => f64::NAN,
            })
            .collect()
    };
    // As queries.json's `expr-tree-count` says: the tree on the boundary in two parcels, the one in the hole in none.
    assert_eq!(n(&all), [2.0, 2.0, 1.0, 1.0]);
    // The pines: 10 in the first parcel, 12 in the second, 14 in the fourth's hole.
    assert_eq!(n(&pines), [1.0, 1.0, 0.0, 0.0]);
}
