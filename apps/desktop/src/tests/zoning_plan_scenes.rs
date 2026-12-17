//! The pictures of docs/adr/9255 (İmar planı yollarından) in a Harita project at 1:1000: a plan's boundary, Yol drawing
//! its first road with the blocks it would leave shown filled, the plan with two roads written (the junction closed, the
//! corners cut, four blocks), a third road drawn across, and Plandaki yeri; then the blocks painted with their uses in
//! the regulation's colours, Kullanım's stroke over two blocks, and Yapılaşma koşulu with its signs and what the
//! regulation applies where the plan gives none (§12). `tools_screens` takes them in the dark and the light theme at
//! 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=imar-yol-cizerken,imar-yol-dort-ada,imar-yol-ucuncu,imar-plandaki-yeri,imar-kullanim,imar-kullanim-surukle,imar-yapilasma,imar-yol-izgarasi,imar-parsel,imar-yapi-yaklasma cargo test -p kentos-desktop tools_screens -- --ignored --nocapture
//! ```
//!
//! Test code only.

use kentos_commands::{CadWork, Workspace};
use serde_json::json;

use crate::app::{App, Message};
use crate::tool_settings::Commit;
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

/// The four blocks' roads up close: each road's width sign in its longest stretch, along the road, not on the junction.
fn widths(app: &mut App) {
    four(app);
    let _ = app.update(Message::Run("tool.cancel"));
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E + 150.0,
            min_y: N + 30.0,
            max_x: E + 290.0,
            max_y: N + 170.0,
        },
        24.0,
    );
    hover(app, [260.0, 60.0]);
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

/// Six blocks: the four of `four` and a third road, 10 m, across the eastern ones.
fn six(app: &mut App) {
    four(app);
    typed(app, "G");
    typed(app, "10");
    click(app, [320.0, 10.0]);
    click(app, [330.0, 300.0]);
    let _ = app.update(Message::Run("tool.confirm"));
    let _ = app.update(Message::Run("tool.cancel"));
}

/// The six blocks painted with their uses, one click each, Kullanım's brush on Cami over the last block.
fn painted(app: &mut App) {
    six(app);
    run(app, "tool.planUse");
    for (word, at) in [
        ("gelisme-konut", [100.0, 60.0]),
        ("ticaret-konut", [100.0, 240.0]),
        ("park", [260.0, 60.0]),
        ("ilkokul", [270.0, 250.0]),
        ("cocuk-bahcesi", [380.0, 70.0]),
    ] {
        typed(app, word);
        click(app, at);
    }
    typed(app, "cami");
    hover(app, [380.0, 230.0]);
}

/// Kullanım's press dragged from one block over the next: both filled as the brush will paint them.
fn stroke(app: &mut App) {
    six(app);
    run(app, "tool.planUse");
    typed(app, "yerlesik-konut");
    let from = crate::tools_scenes::at(app, [100.0, 60.0]);
    let to = crate::tools_scenes::at(app, [100.0, 240.0]);
    use crate::viewport::Event;
    let _ = app.update(Message::Viewport(Event::Moved(from)));
    let _ = app.update(Message::Viewport(Event::Pressed(from)));
    let _ = app.update(Message::Viewport(Event::Moved(to)));
}

fn set(app: &mut App, key: &'static str, value: &str) {
    let _ = app.update(Message::ToolSetting(Commit {
        tool: "planConditions",
        key,
        value: value.into(),
    }));
}

/// Yapılaşma koşulu: A, 4 kat, TAKS 0,30 given to two blocks with their signs; KAKS left empty, so the panel says what
/// the regulation applies; the cursor over a third block with what it would become.
fn conditions(app: &mut App) {
    painted(app);
    let _ = app.update(Message::Run("tool.cancel"));
    run(app, "tool.planConditions");
    for (key, value) in [("N", "A"), ("K", "4"), ("T", "0,30")] {
        set(app, key, value);
    }
    click(app, [100.0, 60.0]);
    click(app, [100.0, 240.0]);
    hover(app, [260.0, 250.0]);
}

/// Yol ızgarası on the plan's boundary: 100 × 60 m blocks, 12 m roads, the corner and the first side clicked, the
/// cursor at the depth: every road and the blocks they would leave shown.
fn grid(app: &mut App) {
    opened(app);
    run(app, "tool.planRoadGrid");
    for (key, value) in [("B", "100"), ("R", "60"), ("G", "12")] {
        let _ = app.update(Message::ToolSetting(Commit {
            tool: "planRoadGrid",
            key,
            value: value.into(),
        }));
    }
    click(app, [-10.0, 0.0]);
    click(app, [440.0, 0.0]);
    hover(app, [300.0, 320.0]);
}

/// Parsellere böl over the painted plan: 15 m frontages in two rows, the cursor over the dwellings' block, its parcels
/// shown; the next block already laid out.
fn parcels(app: &mut App) {
    painted(app);
    let _ = app.update(Message::Run("tool.cancel"));
    run(app, "tool.planParcels");
    for (key, value) in [("C", "15"), ("S", "2")] {
        let _ = app.update(Message::ToolSetting(Commit {
            tool: "planParcels",
            key,
            value: value.into(),
        }));
    }
    click(app, [100.0, 240.0]);
    hover(app, [100.0, 60.0]);
}

/// Yapı yaklaşma sınırı drawn with Shift over the block laid out in parcels: a dashed line in every parcel; the view on
/// the block.
fn setbacks(app: &mut App) {
    parcels(app);
    let _ = app.update(Message::Run("tool.cancel"));
    run(app, "tool.planSetbacks");
    app.modifiers = iced::keyboard::Modifiers::SHIFT;
    click(app, [100.0, 240.0]);
    app.modifiers = iced::keyboard::Modifiers::default();
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 20.0,
            min_y: N + 140.0,
            max_x: E + 220.0,
            max_y: N + 330.0,
        },
        24.0,
    );
    hover(app, [150.0, 200.0]);
}

/// İmar planı lejandı placed right of the plan painted with its uses: only the plan's uses, under their groups.
fn legend(app: &mut App) {
    parcels(app);
    let _ = app.update(Message::Run("tool.cancel"));
    run(app, "tool.planLegend");
    click(app, [460.0, 320.0]);
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E + 430.0,
            min_y: N + 150.0,
            max_x: E + 580.0,
            max_y: N + 330.0,
        },
        24.0,
    );
    hover(app, [520.0, 40.0]);
}

/// Yol düzenle over the north-south road of the plan laid out in parcels, 20 m chosen: the blocks it would leave and
/// the tag saying how many change and how many parcels it cuts into.
fn road_edit(app: &mut App) {
    parcels(app);
    let _ = app.update(Message::Run("tool.cancel"));
    run(app, "tool.planRoadEdit");
    typed(app, "20");
    hover(app, [208.0, 160.0]);
    hover(app, [209.0, 170.0]);
}

/// Paralel yol over the four blocks' north-south road, west of it: the road a 40 m block away and the blocks it leaves.
fn parallel(app: &mut App) {
    four(app);
    let _ = app.update(Message::Run("tool.cancel"));
    run(app, "tool.planRoadParallel");
    typed(app, "40");
    hover(app, [195.0, 230.0]);
    hover(app, [196.0, 240.0]);
}

/// A drawing of plain lines, as an old plan comes in: a 300 × 200 m rectangle cut into six squares.
fn lined() -> Objects {
    let mut o = Objects::new();
    o.path(
        "cizim",
        &[[0.0, 0.0], [300.0, 0.0], [300.0, 200.0], [0.0, 200.0]],
        true,
    );
    o.path("cizim", &[[100.0, 0.0], [100.0, 200.0]], false);
    o.path("cizim", &[[200.0, 0.0], [200.0, 200.0]], false);
    o.path("cizim", &[[0.0, 100.0], [300.0, 100.0]], false);
    o
}

/// Ada over the lined drawing: two squares made blocks 1 and 2, the cursor in a third: “Ada 3” and its region.
fn blocks_by_hand(app: &mut App) {
    open_edited(app, lined(), |d| {
        let s = &mut d["settings"];
        s["workspace"] = json!(Workspace::Cad.id());
        s["cadWork"] = json!(CadWork::Map.id());
        s["plotScale"] = json!(1000.0);
    });
    app.tab = "plan";
    app.command_expanded = false;
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 20.0,
            min_y: N - 20.0,
            max_x: E + 320.0,
            max_y: N + 220.0,
        },
        24.0,
    );
    run(app, "tool.planBlock");
    click(app, [50.0, 50.0]);
    click(app, [150.0, 50.0]);
    hover(app, [240.0, 140.0]);
    hover(app, [250.0, 150.0]);
}

pub(crate) fn scenes() -> Vec<Scene> {
    vec![
        ("imar-yol-cizerken", drawing),
        ("imar-yol-dort-ada", four),
        ("imar-yol-ucuncu", third),
        ("imar-yol-genisligi", widths),
        ("imar-plandaki-yeri", parts),
        ("imar-kullanim", painted),
        ("imar-kullanim-surukle", stroke),
        ("imar-yapilasma", conditions),
        ("imar-yol-izgarasi", grid),
        ("imar-parsel", parcels),
        ("imar-yapi-yaklasma", setbacks),
        ("imar-lejant", legend),
        ("imar-yol-duzenle", road_edit),
        ("imar-paralel-yol", parallel),
        ("imar-ada", blocks_by_hand),
    ]
}
