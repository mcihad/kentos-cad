//! The pictures of docs/adr/9255 (İmar planı yollarından) in a Harita project at 1:1000: a plan's boundary, Yol drawing
//! its first road with the blocks it would leave shown filled, the plan with two roads written (the junction closed, the
//! corners cut, four blocks), a third road drawn across, and Plandaki yeri. `tools_screens` takes them in the dark and
//! the light theme at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=imar-yol-cizerken,imar-yol-dort-ada,imar-yol-ucuncu,imar-plandaki-yeri cargo test -p kentos-desktop tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use kentos_commands::{CadWork, Workspace};
use serde_json::json;

use crate::app::App;
use crate::tools_scenes::{E, N, Objects, click, hover, open_edited, run, typed};
use crate::tools_screens::Scene;

/// The plan's boundary, about 450 × 330 m, a closed line whose part is `boundary`, on Çizim.
fn ground() -> Objects {
    let mut o = Objects::new();
    let b = o.path(
        "cizim",
        &[[0.0, 0.0], [420.0, 10.0], [440.0, 280.0], [210.0, 330.0], [-10.0, 290.0]],
        true,
    );
    o.fields(b, json!({ "planPart": "boundary" }));
    o
}

/// The boundary in a Harita project at 1:1000, the Plan tab open, the view on the plan.
fn opened(app: &mut App) {
    open_edited(app, ground(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(CadWork::Map.id());
        s["plotScale"] = json!(1000.0);
    });
    app.tab = "plan";
    app.command_expanded = false;
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 40.0,
            min_y: N - 30.0,
            max_x: E + 480.0,
            max_y: N + 360.0,
        },
        24.0,
    );
}

/// Yol: a 15 m road from the boundary's south edge, the cursor past the middle: the two blocks it would leave shown.
fn drawing(app: &mut App) {
    opened(app);
    run(app, "tool.planRoadAxis");
    typed(app, "G");
    typed(app, "15");
    click(app, [200.0, 5.0]);
    hover(app, [205.0, 250.0]);
}

/// Two roads written, 15 m north–south and 12 m east–west: the junction closed, each corner at it cut, four blocks.
fn four(app: &mut App) {
    opened(app);
    run(app, "tool.planRoadAxis");
    typed(app, "G");
    typed(app, "15");
    click(app, [200.0, 5.0]);
    click(app, [215.0, 327.0]);
    let _ = app.update(crate::app::Message::Run("tool.confirm"));
    typed(app, "G");
    typed(app, "12");
    click(app, [-5.0, 150.0]);
    click(app, [435.0, 160.0]);
    let _ = app.update(crate::app::Message::Run("tool.confirm"));
    hover(app, [300.0, 60.0]);
}

/// A third road drawn across the eastern blocks, 10 m, the cursor on its way: the blocks it would divide.
fn third(app: &mut App) {
    four(app);
    typed(app, "G");
    typed(app, "10");
    click(app, [320.0, 10.0]);
    hover(app, [330.0, 250.0]);
}

/// Plandaki yeri on the plan of four blocks: the part chosen in the panel, its tag at the cursor.
fn parts(app: &mut App) {
    four(app);
    let _ = app.update(crate::app::Message::Run("tool.cancel"));
    run(app, "tool.planPart");
    hover(app, [100.0, 240.0]);
}

pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("imar-yol-cizerken", drawing),
        ("imar-yol-dort-ada", four),
        ("imar-yol-ucuncu", third),
        ("imar-plandaki-yeri", parts),
    ]
}
