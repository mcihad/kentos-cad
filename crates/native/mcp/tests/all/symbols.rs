//! Real MCP host (docs/adr/0721 §3–§5): an agent places the north arrow, marks a revision with its date and
//! description, and writes the material legend of the walls; the library's blocks come with them, a local project's
//! true north is refused; and draws the colour plan's legend (docs/adr/8176 §3.3).
use crate::called as call;
use kentos_mcp::Server;
use serde_json::json;

#[test]
fn an_agent_places_the_north_a_revision_and_the_material_legend() {
    let doc = json!({"format":"kentos.document","version":1,"name":"İşaretler",
        "settings":{"srid":0,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":100.0,
                    "workspace":"cad"},
        "origin":{"x":0.0,"y":0.0},
        "layers":[{"id":"plan","name":"Plan","type":"layer","visible":true,"locked":false,"expanded":true,
                   "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
        "activeLayer":"plan","entities":[],"styles":{"items":[],"categories":[]}});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-symbols-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("isaretler.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path":source}));
    let drawing = opened["structuredContent"]["drawing"].clone();
    let walls = call(
        &mut server,
        "cad.walls.create",
        json!({"drawing":drawing,"layerId":"plan",
        "walls":[{"pts":[{"x":0,"y":0},{"x":8,"y":0}],"style":"İç duvar 15"}]}),
    );
    assert_eq!(walls["isError"], false, "{walls}");
    let north = call(
        &mut server,
        "cad.north.create",
        json!({"drawing":drawing,"at":{"x":9,"y":4},"layerId":"plan"}),
    );
    assert_eq!(north["isError"], false, "{north}");
    assert_eq!(
        north["structuredContent"]["output"]["added"], true,
        "{north}"
    );
    let refused = call(
        &mut server,
        "cad.north.create",
        json!({"drawing":drawing,"at":{"x":9,"y":6},"layerId":"plan","north":{"kind":"true"}}),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "no_true_north",
        "{refused}"
    );
    let marked = call(
        &mut server,
        "cad.revisions.mark",
        json!({"drawing":drawing,"layerId":"plan",
        "frame":{"kind":"rectangle","a":{"x":2,"y":-2},"b":{"x":5,"y":-0.5}},"arc":0.3,"number":"A",
        "date":"2026-10-27","description":"Duvar uzatıldı"}),
    );
    assert_eq!(marked["isError"], false, "{marked}");
    let tag = marked["structuredContent"]["output"]["tag"].clone();
    let legend = call(
        &mut server,
        "cad.legends.materials",
        json!({"drawing":drawing,"at":{"x":-3,"y":4},"layerId":"plan"}),
    );
    assert_eq!(legend["isError"], false, "{legend}");
    let names: Vec<&str> = legend["structuredContent"]["output"]["materials"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["name"].as_str())
        .collect();
    assert_eq!(names, ["Sıva", "Tuğla"]);
    let items = call(&mut server, "drawing.entities", json!({"drawing":drawing}))["structuredContent"]["items"].clone();
    let delta = items
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["uid"] == tag)
        .expect("the delta")
        .clone();
    assert_eq!(
        delta["entity"]["attrs"],
        json!({"REV":"A","Tarih":"2026-10-27","Açıklama":"Duvar uzatıldı"})
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Renk planı lejandı (docs/adr/8176 §3.3) from an agent: the colour plan's legend of a storey's rooms, the command's
/// rows; drawn again, the old legend goes; a storey the project lacks is refused with its code.
#[test]
fn an_agent_draws_the_colour_plan_legend_and_draws_it_again() {
    let room = |x: f64, name: &str| {
        json!({"kind":"space","id":0,"layerId":"plan","attrs":{},"name":name,"arch":{"level":"zemin"},
               "parts":[{"outer":{"pts":[{"x":x,"y":0.0},{"x":x+4.0,"y":0.0},{"x":x+4.0,"y":3.0},{"x":x,"y":3.0}]}}]})
    };
    let mut rooms = vec![room(0.0, "Salon"), room(4.0, "Banyo")];
    for (i, r) in rooms.iter_mut().enumerate() {
        r["id"] = json!(i + 1);
    }
    let doc = json!({"format":"kentos.document","version":1,"name":"Renk planı",
        "settings":{"srid":0,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":100.0,
                    "workspace":"cad","arch":{"levels":[{"id":"zemin","name":"Zemin kat","elevation":0.0,"height":3.0}],
                    "colorPlan":{"scheme":"usage"}}},
        "origin":{"x":0.0,"y":0.0},
        "layers":[{"id":"plan","name":"Plan","type":"layer","visible":true,"locked":false,"expanded":true,
                   "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
        "activeLayer":"plan","entities":rooms,"styles":{"items":[],"categories":[]}});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-colour-legend-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("renk.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path":source}));
    let drawing = opened["structuredContent"]["drawing"].clone();
    let legend = call(
        &mut server,
        "cad.legends.colors",
        json!({"drawing":drawing,"at":{"x":10,"y":3},"layerId":"plan","level":"zemin"}),
    );
    assert_eq!(legend["isError"], false, "{legend}");
    let output = &legend["structuredContent"]["output"];
    let rows: Vec<(&str, u64)> = output["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["label"].as_str().unwrap(), r["rooms"].as_u64().unwrap()))
        .collect();
    assert_eq!(rows, [("Oturma", 1), ("Islak hacim", 1)]);
    let first = output["created"].clone();
    assert_eq!(first.as_array().map(Vec::len), Some(1 + 2 * 3 + 1));
    let again = call(
        &mut server,
        "cad.legends.colors",
        json!({"drawing":drawing,"at":{"x":20,"y":3},"layerId":"plan","level":"zemin"}),
    );
    assert_eq!(again["isError"], false, "{again}");
    assert_eq!(again["structuredContent"]["output"]["removed"], first);
    let refused = call(
        &mut server,
        "cad.legends.colors",
        json!({"drawing":drawing,"at":{"x":30,"y":3},"layerId":"plan","level":"k9"}),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "level_not_found",
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Kaçış yolları (docs/adr/8035 §2) from an agent: a 20 m office on the ground storey with its door to the outside,
/// its one walk over Ek-5/B's 15 m, red; drawn again, the old marks go.
#[test]
fn an_agent_draws_the_escape_walks() {
    let p = |x: f64, y: f64| json!({"x": x, "y": y});
    let doc = json!({"format":"kentos.document","version":1,"name":"Kaçış",
    "settings":{"srid":0,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":100.0,
                "workspace":"cad","arch":{"levels":[{"id":"zemin","name":"Zemin kat","elevation":0.0,"height":3.0}]}},
    "origin":{"x":0.0,"y":0.0},
    "layers":[{"id":"plan","name":"Plan","type":"layer","visible":true,"locked":false,"expanded":true,
               "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
    "activeLayer":"plan","styles":{"items":[],"categories":[]},
    "entities":[
        {"kind":"space","id":1,"layerId":"plan","attrs":{},"name":"Ofis","arch":{"level":"zemin"},
         "parts":[{"outer":{"pts":[p(0.0,0.0),p(20.0,0.0),p(20.0,6.0),p(0.0,6.0)]}}]}
    ]});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-escapes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("kacis.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path":source}));
    assert_eq!(opened["isError"], false, "{opened}");
    let drawing = opened["structuredContent"]["drawing"].clone();
    // The room's south wall, its inner face on the room's edge, and a door to the outside 2 m from its west end.
    let walls = call(
        &mut server,
        "cad.walls.create",
        json!({"drawing":drawing,"layerId":"plan",
        "walls":[{"pts":[p(-0.2,-0.1),p(20.2,-0.1)],"width":0.2,"arch":{"level":"zemin"}}]}),
    );
    let wall = walls["structuredContent"]["output"]["uids"][0].clone();
    let door = call(
        &mut server,
        "cad.openings.create",
        json!({"drawing":drawing,"layerId":"plan",
        "openings":[{"host":wall,"at":2.2,"form":"door","width":1.0,"head":2.1}]}),
    );
    assert_eq!(door["isError"], false, "{door}");
    let drawn = call(
        &mut server,
        "cad.arch.escapes",
        json!({"drawing":drawing,"layerId":"plan","level":"zemin"}),
    );
    assert_eq!(drawn["isError"], false, "{drawn}");
    let output = &drawn["structuredContent"]["output"];
    assert_eq!(
        output["walks"][0]["text"], "tek yön 18,44 m > 15,00 m",
        "{output}"
    );
    assert_eq!(output["walks"][0]["over"], true);
    let first = output["created"].clone();
    assert_eq!(
        first.as_array().map(Vec::len),
        Some(3),
        "line, arrowhead, words"
    );
    let again = call(
        &mut server,
        "cad.arch.escapes",
        json!({"drawing":drawing,"layerId":"plan","level":"zemin"}),
    );
    assert_eq!(again["structuredContent"]["output"]["removed"], first);
    let _ = std::fs::remove_dir_all(dir);
}

/// Gölge (docs/adr/8177 §3) from an agent: a walled building with no coordinate system, its place given; the hours'
/// sun and areas come back, the old shadow goes when drawn again; no place is asked for.
#[test]
fn an_agent_draws_the_building_s_shadow() {
    let p = |x: f64, y: f64| json!({"x": x, "y": y});
    let doc = json!({"format":"kentos.document","version":1,"name":"Gölge",
    "settings":{"srid":0,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":100.0,
                "workspace":"cad","arch":{"levels":[{"id":"zemin","name":"Zemin kat","elevation":0.0,"height":3.0}]}},
    "origin":{"x":0.0,"y":0.0},
    "layers":[{"id":"plan","name":"Plan","type":"layer","visible":true,"locked":false,"expanded":true,
               "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
    "activeLayer":"plan","styles":{"items":[],"categories":[]},"entities":[]});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-shadow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("golge.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path":source}));
    let drawing = opened["structuredContent"]["drawing"].clone();
    let walls = call(
        &mut server,
        "cad.walls.create",
        json!({"drawing":drawing,"layerId":"plan","walls":[{"pts":[p(0.0,0.0),p(10.0,0.0),p(10.0,8.0),p(0.0,8.0)],
        "closed":true,"width":0.2,"height":3.0,"arch":{"level":"zemin"}}]}),
    );
    assert_eq!(walls["isError"], false, "{walls}");
    let asked = call(
        &mut server,
        "cad.arch.shadows",
        json!({"drawing":drawing,"layerId":"plan","day":21,"month":12,"hours":[12.0]}),
    );
    assert_eq!(
        asked["structuredContent"]["error"]["code"], "location_missing",
        "{asked}"
    );
    let at = json!({"drawing":drawing,"layerId":"plan","day":21,"month":12,"hours":[9.0,12.0],
        "latitude":39.75,"longitude":37.02});
    let drawn = call(&mut server, "cad.arch.shadows", at.clone());
    assert_eq!(drawn["isError"], false, "{drawn}");
    let hours = drawn["structuredContent"]["output"]["hours"].clone();
    assert_eq!(hours.as_array().map(Vec::len), Some(2), "{hours}");
    assert!(hours[1]["area"].as_f64().unwrap_or(0.0) > 0.0, "{hours}");
    let first = drawn["structuredContent"]["output"]["created"].clone();
    let again = call(&mut server, "cad.arch.shadows", at);
    assert_eq!(again["structuredContent"]["output"]["removed"], first);
    let _ = std::fs::remove_dir_all(dir);
}

/// Parsel (docs/adr/8032) from an agent: a 30 × 20 m area made the parcel, its south edge a road; the site plan's
/// reading comes back (600 m², one storey, a 5 m front garden kept) and the setback line is drawn; an open line is no
/// parcel.
#[test]
fn an_agent_sets_the_site_plan_s_parcel() {
    let p = |x: f64, y: f64| json!({"x": x, "y": y});
    let ring =
        |x0: f64, y0: f64, x1: f64, y1: f64| json!([p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]);
    let doc = json!({"format":"kentos.document","version":1,"name":"Parsel",
    "settings":{"srid":0,"lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"deg","plotScale":100.0,
                "workspace":"cad","arch":{"levels":[{"id":"zemin","name":"Zemin kat","elevation":0.0,"height":3.0}]}},
    "origin":{"x":0.0,"y":0.0},
    "layers":[{"id":"plan","name":"Plan","type":"layer","visible":true,"locked":false,"expanded":true,
               "style":{"color":"fg","lineType":"continuous","lineWeight":0.25},"children":[]}],
    "activeLayer":"plan","styles":{"items":[],"categories":[]},
    "entities":[
        {"kind":"space","id":1,"layerId":"plan","attrs":{},"name":"Salon","arch":{"level":"zemin"},
         "parts":[{"outer":{"pts":ring(5.0,5.0,15.0,13.0)}}]}
    ]});
    let dir = std::env::temp_dir().join(format!("kentos-mcp-site-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("parsel.json");
    std::fs::write(&source, doc.to_string()).unwrap();
    let mut server = Server::new();
    let opened = call(&mut server, "drawing.open", json!({"path":source}));
    let drawing = opened["structuredContent"]["drawing"].clone();
    let area = call(
        &mut server,
        "cad.polygon.create",
        json!({"drawing":drawing,"layerId":"plan","pts":ring(0.0,0.0,30.0,20.0)}),
    );
    let parcel = area["structuredContent"]["output"]["uid"].clone();
    let line = call(
        &mut server,
        "cad.polyline.create",
        json!({"drawing":drawing,"layerId":"plan","pts":[p(40.0,0.0),p(50.0,0.0),p(50.0,5.0)]}),
    );
    let open = line["structuredContent"]["output"]["uid"].clone();
    let set = call(
        &mut server,
        "cad.site.set",
        json!({"drawing":drawing,"parcel":parcel,"edges":[{"kind":"front"}],"layerId":"plan"}),
    );
    assert_eq!(set["isError"], false, "{set}");
    let output = &set["structuredContent"]["output"];
    assert_eq!(output["area"], 600.0, "{output}");
    assert_eq!(output["floors"], 1);
    assert_eq!(
        output["edges"][0],
        json!({"kind":"front","required":5.0,"distance":5.0})
    );
    assert!(output["envelope"].is_string(), "{output}");
    let refused = call(
        &mut server,
        "cad.site.set",
        json!({"drawing":drawing,"parcel":open,"layerId":"plan"}),
    );
    assert_eq!(
        refused["structuredContent"]["error"]["code"], "not_a_parcel",
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
