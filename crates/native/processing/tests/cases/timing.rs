//! The tools timed on large inputs (cases.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// Veri aktar's whole run (docs/adr/0216 §7) on the scene above: the
/// runner's check, the tool and its one undo step, after a warm-up, each run
/// undone before the next; p50 and p95 against the ADR's budget. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases transfer_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timing, run by hand in release"]
fn transfer_timing() {
    use std::time::Instant;
    let (doc, values) = transfer_scene();
    let tool = Registry::builtin()
        .tool("attributes.transfer")
        .expect("Veri aktar");
    let mut host = TestHost {
        doc,
        selection: Vec::new(),
        view: None,
    };
    let mut runner = Runner::new();
    let mut ms = Vec::new();
    let mut summary = String::new();
    for run in 0..12 {
        let mut log = Vec::new();
        let t = Instant::now();
        let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
        let took = t.elapsed().as_secs_f64() * 1e3;
        let Outcome::Ok { record, .. } = outcome else {
            panic!("the run: {log:?}");
        };
        summary = record.summary;
        assert!(host.doc.undo().is_some(), "one step");
        if run >= 2 {
            ms.push(took);
        }
    }
    ms.sort_by(f64::total_cmp);
    let (p50, p95) = (
        ms[ms.len() / 2],
        ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
    );
    println!(
        "Veri aktar, 10 000 parsel ve 10 000 satır (beş alan, 100 ekleme): p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe 120 ms\n  {summary}"
    );
    // Its parts, once: the check and the inputs, the tool, the one undo step.
    let mut log = Vec::new();
    let t = Instant::now();
    let Prepared::Ready(job) = runner.prepare(&host, &tool, &values, true, &mut log) else {
        panic!("prepared: {log:?}");
    };
    let prepared = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let result = Runner::compute(
        &job,
        &host.doc,
        &mut Apart {
            log: &mut log,
            files: None,
        },
    );
    let computed = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    runner.finish(&mut host, job, result, false, &mut log);
    println!(
        "  hazırlık {prepared:.1} ms, araç {computed:.1} ms, uygulama {:.1} ms",
        t.elapsed().as_secs_f64() * 1e3
    );
    assert!(p50 <= 120.0, "p50 {p50:.1} ms > 120 ms");
}

/// Katman işlemleri's whole runs (docs/adr/0217 §9) on the scene above: the
/// runner's check, the tool and its one undo step, after a warm-up, each run
/// undone before the next; p50 and p95 against the ADR's budgets. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases layer_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run by hand in release"]
fn layer_timing() {
    use std::time::Instant;
    let registry = Registry::builtin();
    let all = json!({ "scope": "all" });
    let runs: [(&str, &str, Values, f64); 4] = [
        (
            "layers.splitByAttribute",
            "Özniteliğe göre böl, 100 000 parsel, 50 değer, kopya",
            [
                ("input", all.clone()),
                ("fields", json!("Mahalle")),
                ("mode", json!("copy")),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
            300.0,
        ),
        (
            "layers.deleteDuplicates",
            "Yinelenenleri sil, 100 000 parsel, iki alan ve geometri",
            [
                ("input", all.clone()),
                ("fields", json!("Mahalle, Ada")),
                ("geometry", json!(true)),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
            200.0,
        ),
        (
            "layers.orderBy",
            "İfadeye göre sırala, 100 000 parsel, $alan, kopya",
            [
                ("input", all.clone()),
                ("expression", json!("$alan")),
                ("direction", json!("desc")),
                ("nulls", json!("last")),
                ("orderField", json!("Sıra")),
                ("output", json!({ "newName": "Sıralı" })),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
            300.0,
        ),
        (
            "layers.merge",
            "Vektör katmanlarını birleştir, iki 50 000'lik katman",
            [
                ("layers", json!(["pa", "pb"])),
                ("map", json!([])),
                ("sourceField", json!("Kaynak katman")),
                ("output", json!({ "newName": "Birleşik" })),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
            300.0,
        ),
    ];
    let mut host = TestHost {
        doc: layer_scene(),
        selection: Vec::new(),
        view: None,
    };
    let mut over = Vec::new();
    for (id, title, values, budget) in runs {
        let tool = registry.tool(id).expect("the tool");
        let mut runner = Runner::new();
        let mut ms = Vec::new();
        let mut summary = String::new();
        for run in 0..8 {
            let mut log = Vec::new();
            let t = Instant::now();
            let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
            let took = t.elapsed().as_secs_f64() * 1e3;
            let Outcome::Ok { record, .. } = outcome else {
                panic!("{id}: {outcome:?} {log:?}");
            };
            summary = record.summary;
            assert!(host.doc.undo().is_some(), "{id}: one step");
            if run >= 2 {
                ms.push(took);
            }
        }
        ms.sort_by(f64::total_cmp);
        let (p50, p95) = (
            ms[ms.len() / 2],
            ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
        );
        println!("{title}: p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe {budget} ms\n  {summary}");
        // Its parts, once: the check and the inputs, the tool, the one undo step.
        let mut log = Vec::new();
        let t = Instant::now();
        let Prepared::Ready(job) = runner.prepare(&host, &tool, &values, true, &mut log) else {
            panic!("{id} prepared: {log:?}");
        };
        let prepared = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let result = Runner::compute(
            &job,
            &host.doc,
            &mut Apart {
                log: &mut log,
                files: None,
            },
        );
        let computed = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        runner.finish(&mut host, job, result, false, &mut log);
        println!(
            "  hazırlık {prepared:.1} ms, araç {computed:.1} ms, uygulama {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        assert!(host.doc.undo().is_some(), "{id}: one step");
        if p50 > budget {
            over.push(format!("{title}: p50 {p50:.1} ms > {budget} ms"));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// Geometri dönüştürme's whole runs (docs/adr/0218 §13): the runner's check,
/// the tool and its one undo step, after a warm-up, each run undone before
/// the next and on its own (a pause lets the run before free what it let go
/// of off its thread); p50 and p95 against the ADR's budgets. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases convert_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run by hand in release"]
fn convert_timing() {
    use std::time::Instant;
    let registry = Registry::builtin();
    let all = json!({ "scope": "all" });
    let values = |pairs: Vec<(&str, Value)>| -> Values {
        pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
    };
    let parcels = || layer_scene();
    let points = || route_points_scene();
    // A run: the tool, its title, its drawing, its values, its budget (ms).
    type Run = (&'static str, &'static str, fn() -> Document, Values, f64);
    let runs: Vec<Run> = vec![
        (
            "convert.toPoints",
            "Nesneden nokta, 100 000 parsel, iç nokta",
            parcels as fn() -> Document,
            values(vec![
                ("input", all.clone()),
                ("location", json!("inside")),
                ("parts", json!(false)),
                ("layer", json!({ "newName": "Merkezler" })),
            ]),
            300.0,
        ),
        (
            "convert.vertices",
            "Köşeleri noktaya çevir, 100 000 parsel, bütün köşeler (400 000 nokta)",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("which", json!("all")),
                ("layer", json!({ "newName": "Köşeler" })),
            ]),
            800.0,
        ),
        (
            "convert.densify",
            "Köşe ekle, 100 000 parsel, 5 m aralık",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("method", json!("interval")),
                ("interval", json!(5)),
                ("count", json!(1)),
                ("layer", json!({ "newName": "Sıklaştırılan" })),
            ]),
            800.0,
        ),
        (
            "convert.pointsToPath",
            "Noktalardan çizgi, 100 000 nokta, 1000 hat, sıralı",
            points,
            values(vec![
                ("input", all.clone()),
                ("order", json!("Sıra")),
                ("group", json!("Hat")),
                ("close", json!(false)),
                ("layer", json!({ "newName": "Yollar" })),
            ]),
            300.0,
        ),
        (
            "convert.bearingLine",
            "Semt ve uzunluktan çizgi, 100 000 satır",
            parcels,
            values(vec![
                ("sourceKind", json!("file")),
                ("file", bearing_table()),
                ("east", json!("Doğu")),
                ("north", json!("Kuzey")),
                ("bearing", json!("Semt")),
                ("length", json!("Uzunluk")),
                ("unit", json!("grad")),
                ("layer", json!({ "newName": "Semt çizgileri" })),
            ]),
            300.0,
        ),
    ];
    let mut over = Vec::new();
    for (id, title, scene, values, budget) in runs {
        let tool = registry.tool(id).expect("the tool");
        let mut host = TestHost {
            doc: scene(),
            selection: Vec::new(),
            view: None,
        };
        let mut runner = Runner::new();
        let mut ms = Vec::new();
        let mut summary = String::new();
        for run in 0..8 {
            let mut log = Vec::new();
            let t = Instant::now();
            let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
            let took = t.elapsed().as_secs_f64() * 1e3;
            let Outcome::Ok { record, .. } = outcome else {
                panic!("{id}: {log:?}");
            };
            summary = record.summary;
            assert!(host.doc.undo().is_some(), "{id}: one step");
            // A run lets a big table's values go off its thread; the next starts when they are gone.
            std::thread::sleep(std::time::Duration::from_millis(400));
            if run >= 2 {
                ms.push(took);
            }
        }
        ms.sort_by(f64::total_cmp);
        let (p50, p95) = (
            ms[ms.len() / 2],
            ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
        );
        println!("{title}: p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe {budget} ms\n  {summary}");
        // Its parts, once: the check and the inputs, the tool, the one undo step.
        let mut log = Vec::new();
        let t = Instant::now();
        let Prepared::Ready(job) = runner.prepare(&host, &tool, &values, true, &mut log) else {
            panic!("{id} prepared: {log:?}");
        };
        let prepared = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let result = Runner::compute(
            &job,
            &host.doc,
            &mut Apart {
                log: &mut log,
                files: None,
            },
        );
        let computed = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        runner.finish(&mut host, job, result, false, &mut log);
        println!(
            "  hazırlık {prepared:.1} ms, araç {computed:.1} ms, uygulama {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        if p50 > budget {
            over.push(format!("{title}: p50 {p50:.1} ms > {budget} ms"));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// Tablodan nokta's whole runs (docs/adr/0223 §8): 100 000 rows in the
/// project's plane and from WGS 84, the runner's check, the tool and its one
/// undo step, after a warm-up, each run undone before the next; p50 and p95
/// against the ADR's budgets. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases table_points_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run by hand in release"]
fn table_points_timing() {
    use std::time::Instant;
    let registry = Registry::builtin();
    let tool = registry.tool("convert.tablePoints").expect("the tool");
    let values = |file: Value, system: &str| -> Values {
        [
            ("sourceKind", json!("file")),
            ("file", file),
            ("east", json!("Doğu")),
            ("north", json!("Kuzey")),
            ("elevation", json!("Kot")),
            ("name", json!("Ad")),
            ("system", json!(system)),
            ("layer", json!({ "newName": "Noktalar" })),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect()
    };
    let runs = [
        (
            "Tablodan nokta, 100 000 satır, projenin düzleminde",
            values(point_table(false), "project"),
            300.0,
        ),
        (
            "Tablodan nokta, 100 000 satır, WGS 84'ten projenin sistemine",
            values(point_table(true), "4326"),
            400.0,
        ),
    ];
    let mut over = Vec::new();
    for (title, values, budget) in runs {
        let mut host = TestHost {
            doc: layer_scene(),
            selection: Vec::new(),
            view: None,
        };
        let mut runner = Runner::new();
        let mut ms = Vec::new();
        let mut summary = String::new();
        for run in 0..8 {
            let mut log = Vec::new();
            let t = Instant::now();
            let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
            let took = t.elapsed().as_secs_f64() * 1e3;
            let Outcome::Ok { record, .. } = outcome else {
                panic!("{title}: {log:?}");
            };
            summary = record.summary;
            assert!(host.doc.undo().is_some(), "{title}: one step");
            // A run lets a big table's values go off its thread; the next starts when they are gone.
            std::thread::sleep(std::time::Duration::from_millis(400));
            if run >= 2 {
                ms.push(took);
            }
        }
        ms.sort_by(f64::total_cmp);
        let (p50, p95) = (
            ms[ms.len() / 2],
            ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
        );
        println!("{title}: p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe {budget} ms\n  {summary}");
        if p50 > budget {
            over.push(format!("{title}: p50 {p50:.1} ms > {budget} ms"));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// Geometri üretimi's whole runs (docs/adr/0219 §8): 100 000 scattered
/// points' Voronoi cells, Delaunay triangles and concave hull, 100 000
/// parcels' rotated boxes and poles; the runner's check, the tool and its one
/// undo step, after a warm-up, each run undone before the next (a pause lets
/// the run before free what it let go of off its thread); p50 and p95
/// against the ADR's budgets. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases generate_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run by hand in release"]
fn generate_timing() {
    use std::time::Instant;
    let registry = Registry::builtin();
    let all = json!({ "scope": "all" });
    let values = |pairs: Vec<(&str, Value)>| -> Values {
        pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
    };
    let parcels = || layer_scene();
    let points = || scatter_scene();
    // A run: the tool, its title, its drawing, its values, its budget (ms).
    type Run = (&'static str, &'static str, fn() -> Document, Values, f64);
    let runs: Vec<Run> = vec![
        (
            "generate.voronoi",
            "Voronoi alanları, 100 000 nokta",
            points as fn() -> Document,
            values(vec![
                ("input", all.clone()),
                ("margin", json!(10)),
                ("layer", json!({ "newName": "Voronoi" })),
            ]),
            500.0,
        ),
        (
            "generate.delaunay",
            "Delaunay üçgenleri, 100 000 nokta (200 000 üçgen)",
            points,
            values(vec![
                ("input", all.clone()),
                ("name", json!("No")),
                ("layer", json!({ "newName": "Üçgenler" })),
            ]),
            800.0,
        ),
        (
            "generate.concaveHull",
            "İçbükey zarf, 100 000 nokta, oran 0,3",
            points,
            values(vec![
                ("input", all.clone()),
                ("ratio", json!(0.3)),
                ("holes", json!(false)),
                ("group", json!("all")),
                ("layer", json!({ "newName": "İçbükey zarf" })),
            ]),
            500.0,
        ),
        (
            "generate.bounding",
            "Sınırlayıcı geometri, 100 000 parsel, döndürülmüş kutu",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("kind", json!("rotated")),
                ("group", json!("each")),
                ("layer", json!({ "newName": "Sınırlayıcı" })),
            ]),
            400.0,
        ),
        (
            "generate.pole",
            "Ulaşılmazlık kutbu, 100 000 parsel, 0,1 m",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("precision", json!(0.1)),
                ("layer", json!({ "newName": "Kutuplar" })),
            ]),
            1000.0,
        ),
    ];
    let mut over = Vec::new();
    for (id, title, scene, values, budget) in runs {
        let tool = registry.tool(id).expect("the tool");
        let mut host = TestHost {
            doc: scene(),
            selection: Vec::new(),
            view: None,
        };
        let mut runner = Runner::new();
        let mut ms = Vec::new();
        let mut summary = String::new();
        for run in 0..8 {
            let mut log = Vec::new();
            let t = Instant::now();
            let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
            let took = t.elapsed().as_secs_f64() * 1e3;
            let Outcome::Ok { record, .. } = outcome else {
                panic!("{id}: {log:?}");
            };
            summary = record.summary;
            assert!(host.doc.undo().is_some(), "{id}: one step");
            std::thread::sleep(std::time::Duration::from_millis(400));
            if run >= 2 {
                ms.push(took);
            }
        }
        ms.sort_by(f64::total_cmp);
        let (p50, p95) = (
            ms[ms.len() / 2],
            ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
        );
        println!("{title}: p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe {budget} ms\n  {summary}");
        // Its parts, once: the check and the inputs, the tool, the one undo step.
        let mut log = Vec::new();
        let t = Instant::now();
        let Prepared::Ready(job) = runner.prepare(&host, &tool, &values, true, &mut log) else {
            panic!("{id} prepared: {log:?}");
        };
        let prepared = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let result = Runner::compute(
            &job,
            &host.doc,
            &mut Apart {
                log: &mut log,
                files: None,
            },
        );
        let computed = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        runner.finish(&mut host, job, result, false, &mut log);
        println!(
            "  hazırlık {prepared:.1} ms, araç {computed:.1} ms, uygulama {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        if p50 > budget {
            over.push(format!("{title}: p50 {p50:.1} ms > {budget} ms"));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// A network built from a drawing of a synthetic grid city (225 × 225 crossings 50 m apart, every block its own
/// polyline with its speed and a tenth one way): what reading the drawing costs (the definition's layers and
/// expressions; the desktop does this part on its interface's thread, docs/adr/0209 §12) and the whole build as the
/// İşlemler tools and Python do it. Release, by hand:
/// `cargo test --release -p kentos-processing --test cases network_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run by hand in release"]
fn network_timing() {
    use kentos_processing::network::{Source, from_document, network_input};
    use std::time::Instant;
    const N: usize = 225;
    let (e0, n0) = (487_000.0, 4_420_000.0);
    let mut entities = Vec::new();
    let mut street = |a: (f64, f64), b: (f64, f64), k: usize| {
        let one_way = if k.is_multiple_of(20) {
            r#","yon":"FT""#
        } else if k % 20 == 1 {
            r#","yon":"TF""#
        } else {
            ""
        };
        entities.push(format!(
            r#"{{"kind":"polyline","id":{},"layerId":"yol","attrs":{{"hiz":"{}"{one_way}}},"pts":[{{"x":{},"y":{}}},{{"x":{},"y":{}}}]}}"#,
            entities.len() + 1,
            [30, 50, 70][k % 3],
            a.0,
            a.1,
            b.0,
            b.1
        ));
    };
    let at = |i: usize, j: usize| (e0 + i as f64 * 50.0, n0 + j as f64 * 50.0);
    let mut k = 0;
    for i in 0..N {
        for j in 0..N {
            if i + 1 < N {
                street(at(i, j), at(i + 1, j), k);
                k += 1;
            }
            if j + 1 < N {
                street(at(i, j), at(i, j + 1), k);
                k += 1;
            }
        }
    }
    let json = format!(
        r#"{{"format":"kentos.document","version":1,"name":"Izgara","settings":{{"srid":5254,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000,"workspace":"gis","drawingFont":"barlow",
            "networks":[{{"id":"yollar","name":"Yollar","kind":"road","edges":[{{"layer":"yol"}}],"connect":"ends","tolerance":0.01,
            "direction":{{"kind":"field","field":"yon","forward":["FT"],"backward":["TF"],"closed":["N"]}},
            "costs":[{{"name":"Süre","kind":"speed","field":"hiz","speed":50}}],"closed":"durum = 'kapalı'"}}]}},
            "origin":{{"x":{e0},"y":{n0}}},"layers":[{{"id":"yol","name":"Yol","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{{"color":"fg","lineType":"continuous","lineWeight":0.25}},"children":[]}}],"activeLayer":"yol","entities":[{}],"styles":{{"items":[],"categories":[]}}}}"#,
        entities.join(",")
    );
    let doc =
        Document::from_snapshot(DocumentSnapshotV1::from_json(&json).expect("the drawing reads"))
            .expect("the drawing opens");
    let def = doc.settings().networks[0].clone();
    let by = |l: &str| doc.by_layer(l).collect::<Vec<_>>();
    let name = |l: &str| l.to_owned();
    let measures = |_: &[&Entity]| Vec::new();
    let t = Instant::now();
    let input = network_input(
        &def,
        &Source {
            by_layer: &by,
            layer_name: &name,
            measures: &measures,
        },
    );
    println!(
        "çizimi okuma ({} kenar, ifadeler ve alanlar)   {:.1} ms (masaüstünde arayüzün iş parçacığında)",
        input.edges.len(),
        t.elapsed().as_secs_f64() * 1e3
    );
    let mut store = kentos_geometry_core::store::Store::new();
    store.put_many(doc.by_layer("yol").map(kentos_processing::geometry::record));
    let t = Instant::now();
    let (edges, _, _) = kentos_geometry_core::ops::network::input::from_store(
        &store,
        &input.edges,
        &input.junctions,
    );
    println!(
        "kenarların yolları depodan ({})   {:.1} ms (masaüstünde arayüzün iş parçacığında)",
        edges.len(),
        t.elapsed().as_secs_f64() * 1e3
    );
    let t = Instant::now();
    let built = from_document(&doc, "yollar").expect("the network builds");
    println!(
        "çizimden bütün kurma (depo, okuma, graf; {} parça)   {:.1} ms (İşlemler ve Python)",
        built.session.graph.pieces.len(),
        t.elapsed().as_secs_f64() * 1e3
    );
}

/// Örnekleme's whole runs (docs/adr/0220 §7) on the parcels of `layer_scene`
/// and the stars above: the runner's check, the tool and its one undo step,
/// after a warm-up, each run undone before the next; p50 and p95 against the
/// ADR's budgets. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases sampling_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run by hand in release"]
fn sampling_timing() {
    use std::time::Instant;
    let registry = Registry::builtin();
    let all = json!({ "scope": "all" });
    let values = |pairs: Vec<(&str, Value)>| -> Values {
        pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
    };
    let parcels = || layer_scene();
    let stars = || stars_scene();
    // A run: the tool, its title, its drawing, its values, its budget (ms).
    type Run = (&'static str, &'static str, fn() -> Document, Values, f64);
    let runs: Vec<Run> = vec![
        (
            "sample.grid",
            "Ağ oluştur, 100 000 parselin kutusunda 12 m'lik altıgenler, Nesnelere değenler",
            parcels as fn() -> Document,
            values(vec![
                ("input", all.clone()),
                ("shape", json!("hexagon")),
                ("side", json!(12)),
                ("snap", json!(true)),
                ("keep", json!("meeting")),
                ("layer", json!({ "newName": "Ağ" })),
            ]),
            800.0,
        ),
        (
            "sample.regular",
            "Düzenli noktalar, 100 000 parselde 12 m aralık",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("dx", json!(12)),
                ("dy", json!(12)),
                ("snap", json!(true)),
                ("shift", json!(0)),
                ("layer", json!({ "newName": "Düzenli noktalar" })),
            ]),
            700.0,
        ),
        (
            "sample.random",
            "Rastgele noktalar, 100 000 parselde birer, en az 2 m arayla",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("count", json!("1")),
                ("min", json!(2)),
                ("tries", json!(10)),
                ("seed", json!(1)),
                ("layer", json!({ "newName": "Rastgele noktalar" })),
            ]),
            600.0,
        ),
        (
            "sample.alongLines",
            "Hat boyunca nokta, 100 000 parselin sınırında 25 m'de bir",
            parcels,
            values(vec![
                ("input", all.clone()),
                ("mode", json!("interval")),
                ("step", json!(25)),
                ("start", json!(0)),
                ("end", json!(0)),
                ("ends", json!(true)),
                ("layer", json!({ "newName": "Hat noktaları" })),
            ]),
            900.0,
        ),
        (
            "sample.subdivide",
            "Alt bölümlere ayır, 10 alanda 100 000 köşe, en çok 256",
            stars as fn() -> Document,
            values(vec![
                ("input", all.clone()),
                ("max", json!(256)),
                ("layer", json!({ "newName": "Alt bölümler" })),
            ]),
            1200.0,
        ),
    ];
    let mut over = Vec::new();
    for (id, title, scene, values, budget) in runs {
        let tool = registry.tool(id).expect("the tool");
        let mut host = TestHost {
            doc: scene(),
            selection: Vec::new(),
            view: None,
        };
        let mut runner = Runner::new();
        let mut ms = Vec::new();
        let mut summary = String::new();
        for run in 0..8 {
            let mut log = Vec::new();
            let t = Instant::now();
            let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
            let took = t.elapsed().as_secs_f64() * 1e3;
            let Outcome::Ok { record, .. } = outcome else {
                panic!("{id}: {log:?}");
            };
            summary = record.summary;
            assert!(host.doc.undo().is_some(), "{id}: one step");
            std::thread::sleep(std::time::Duration::from_millis(400));
            if run >= 2 {
                ms.push(took);
            }
        }
        ms.sort_by(f64::total_cmp);
        let (p50, p95) = (
            ms[ms.len() / 2],
            ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
        );
        println!("{title}: p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe {budget} ms\n  {summary}");
        let mut log = Vec::new();
        let t = Instant::now();
        let Prepared::Ready(job) = runner.prepare(&host, &tool, &values, true, &mut log) else {
            panic!("{id} prepared: {log:?}");
        };
        let prepared = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let result = Runner::compute(
            &job,
            &host.doc,
            &mut Apart {
                log: &mut log,
                files: None,
            },
        );
        let computed = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        runner.finish(&mut host, job, result, false, &mut log);
        println!(
            "  hazırlık {prepared:.1} ms, araç {computed:.1} ms, uygulama {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        if p50 > budget {
            over.push(format!("{title}: p50 {p50:.1} ms > {budget} ms"));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// Genelleştirme's whole runs (docs/adr/0221 §10): the runner's check, the
/// tool and its one undo step, after a warm-up, each run undone before the
/// next; p50 and p95 against the ADR's budgets. Run on purpose:
/// `cargo test --release -p kentos-processing --test cases generalize_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timings, run on purpose in release"]
fn generalize_timing() {
    use std::time::Instant;
    let registry = Registry::builtin();
    let all = json!({ "scope": "all" });
    let values = |pairs: Vec<(&str, Value)>| -> Values {
        pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
    };
    fn coverage() -> Document {
        coverage_scene(320, 313)
    }
    fn small_coverage() -> Document {
        coverage_scene(100, 100)
    }
    fn buildings() -> Document {
        buildings_scene(2500)
    }
    fn slivers() -> Document {
        slivers_scene(400, 250)
    }
    // A run: the tool, its title, its drawing, its values, its budget (ms).
    type Run = (&'static str, &'static str, fn() -> Document, Values, f64);
    let runs: Vec<Run> = vec![
        (
            "generalize.smooth",
            "Yumuşat, 10 000 parselde ortak kenarlarla, üç yineleme",
            small_coverage,
            values(vec![
                ("input", all.clone()),
                ("iterations", json!(3)),
                ("offset", json!(0.25)),
                ("maxAngle", json!(180)),
                ("shared", json!(true)),
                ("layer", json!({ "newName": "Yumuşatılan" })),
            ]),
            500.0,
        ),
        (
            "generalize.orthogonalize",
            "Dik açılandır, 10 000 eğik bina",
            buildings,
            values(vec![
                ("input", all.clone()),
                ("threshold", json!(15)),
                ("iterations", json!(1000)),
                ("layer", json!({ "newName": "Dik açılandırılan" })),
            ]),
            700.0,
        ),
        (
            "generalize.building",
            "Bina sadeleştir, 10 000 basamaklı bina, 3 m",
            buildings,
            values(vec![
                ("input", all.clone()),
                ("minEdge", json!(3)),
                ("parallel", json!(20)),
                ("orthogonal", json!(20)),
                ("layer", json!({ "newName": "Sadeleştirilen binalar" })),
            ]),
            300.0,
        ),
        (
            "generalize.aggregate",
            "Alanları kümele, 10 000 bina dörtlü bloklarda, 5 m",
            buildings,
            values(vec![
                ("input", all.clone()),
                ("distance", json!(5)),
                ("minArea", json!(0)),
                ("minHole", json!(0)),
                ("fillNotches", json!(false)),
                ("layer", json!({ "newName": "Kümelenen alanlar" })),
            ]),
            5000.0,
        ),
        (
            "generalize.dropParts",
            "Küçük parçaları ayıkla, 100 000 parsel",
            coverage,
            values(vec![
                ("input", all.clone()),
                ("minArea", json!(10)),
                ("percent", json!(0)),
                ("parts", json!(true)),
                ("holes", json!(true)),
                ("layer", json!({ "newName": "Ayıklanan" })),
            ]),
            500.0,
        ),
        (
            "generalize.eliminate",
            "Küçükleri komşuya kat, 100 000 parselin 5 000 şeridi",
            slivers,
            values(vec![
                ("input", all.clone()),
                ("minArea", json!(100)),
                ("into", json!("longest")),
                ("layer", json!({ "newName": "Katılan" })),
            ]),
            800.0,
        ),
        (
            "generalize.coverageSimplify",
            "Ortak kenarları koruyarak sadeleştir, 100 000 parsel, 1,6 milyon köşe, 1 m",
            coverage,
            values(vec![
                ("input", all.clone()),
                ("tolerance", json!(1)),
                ("keepBoundary", json!(false)),
                ("layer", json!({ "newName": "Sadeleştirilen kaplama" })),
            ]),
            2000.0,
        ),
    ];
    let only = std::env::var("KENTOS_TIMING_ONLY").ok();
    let mut over = Vec::new();
    for (id, title, scene, values, budget) in runs {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|x| id.ends_with(x)))
        {
            continue;
        }
        let tool = registry.tool(id).expect("the tool");
        let mut host = TestHost {
            doc: scene(),
            selection: Vec::new(),
            view: None,
        };
        let mut runner = Runner::new();
        let mut ms = Vec::new();
        let mut summary = String::new();
        for run in 0..6 {
            let mut log = Vec::new();
            let t = Instant::now();
            let outcome = runner.run(&mut host, &tool, &values, true, &mut log);
            let took = t.elapsed().as_secs_f64() * 1e3;
            let Outcome::Ok { record, .. } = outcome else {
                panic!("{id}: {log:?}");
            };
            summary = record.summary;
            assert!(host.doc.undo().is_some(), "{id}: one step");
            std::thread::sleep(std::time::Duration::from_millis(300));
            if run >= 2 {
                ms.push(took);
            }
        }
        ms.sort_by(f64::total_cmp);
        let (p50, p95) = (
            ms[ms.len() / 2],
            ms[(ms.len() * 95 / 100).min(ms.len() - 1)],
        );
        println!("{title}: p50 {p50:.1} ms, p95 {p95:.1} ms, bütçe {budget} ms\n  {summary}");
        let mut log = Vec::new();
        let t = Instant::now();
        let Prepared::Ready(job) = runner.prepare(&host, &tool, &values, true, &mut log) else {
            panic!("{id} prepared: {log:?}");
        };
        let prepared = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let result = Runner::compute(
            &job,
            &host.doc,
            &mut Apart {
                log: &mut log,
                files: None,
            },
        );
        let computed = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        runner.finish(&mut host, job, result, false, &mut log);
        println!(
            "  hazırlık {prepared:.1} ms, araç {computed:.1} ms, uygulama {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        if p50 > budget {
            over.push(format!("{title}: p50 {p50:.1} ms > {budget} ms"));
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}
