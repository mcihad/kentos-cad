//! The pointer moving over a real drawing (the owner's report of 1 December 2026: a CAD project with blocks all but
//! locks up while the pointer moves over them). The first file of `KENTOS_PERF_FILES` is opened through the app's own
//! open, shown whole, nearer its middle, and there with Çizgi running (the snap under the pointer); the pointer is moved
//! over it and each frame's UI thread parts (event, app, view, layout, draw; milliseconds) are printed with the kind of
//! the object hovered. A diagnosis, not a
//! correctness test and not run by default:
//!
//! ```text
//! KENTOS_PERF_FILES=/yol/plan.dwg cargo test --release -p kentos-desktop --lib perf::hover -- --ignored --nocapture
//! ```

use super::frame::{Harness, moved, path, percentile};
use super::large::open;
use crate::app::App;

#[test]
#[ignore = "a diagnosis, run by hand"]
fn hover() {
    let files = std::env::var("KENTOS_PERF_FILES").expect("KENTOS_PERF_FILES names a drawing");
    let file = std::path::PathBuf::from(files.split(',').next().unwrap_or_default());
    let (mut app, _) = App::boot(None);
    let mut h = Harness::new();
    h.settle(&mut app);
    let opened = open(&mut app, &mut h, &file);
    println!("açıldı: {opened}");
    let (objects, inserts) = app.document.as_ref().map_or((0, 0), |d| {
        let all: Vec<_> = d.model.entities().collect();
        let inserts = all.iter().filter(|e| e.kind() == "insert").count();
        (all.len(), inserts)
    });
    println!("nesne {objects}, blok örneği {inserts}");
    let steps: usize = std::env::var("KENTOS_PERF_STEPS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    // The whole drawing, nearer its middle, and there with Çizgi running: the snap under the pointer too.
    for (name, zoom, tool) in [
        ("bütün", 1.0, None),
        ("yakın", 6.0, None),
        ("çizgi", 1.0, Some("tool.line")),
    ] {
        app.viewport.camera.scale *= zoom;
        if let Some(id) = tool {
            let _ = app.update(crate::app::Message::Run(id));
        }
        h.frame(&mut app, &[]);
        h.settle(&mut app);
        let area = app.viewport.bounds;
        let mut cpu = Vec::new();
        for (i, p) in path(area, steps).into_iter().enumerate() {
            let parts = h.frame(&mut app, &[moved(p)]);
            cpu.push(parts.cpu());
            let hovered = app
                .selection
                .hover()
                .and_then(|s| app.document.as_ref()?.model.get(s))
                .map(|e| e.kind());
            let split = parts.split().map(|v| (v * 10.0).round() / 10.0);
            println!("{name} {i}: {split:?} üstünde {hovered:?}");
        }
        let most = cpu.iter().copied().fold(0.0, f64::max);
        println!(
            "{name}: UI p50 {:.1} ms, p95 {:.1} ms, en çok {most:.1} ms",
            percentile(&cpu, 0.5),
            percentile(&cpu, 0.95)
        );
    }
}
