//! What an agent is told of the drawing beside each message of its user (docs/adr/9520 §4): the unit, the active layer,
//! the layers, what is drawn and where, what is selected and what the user sees, and the installed extensions whose
//! commands it can run. An agent that starts with these draws in its first call instead of asking them one by one.

use std::fmt::Write as _;

use serde_json::{Value, json};

use super::Host;

/// The most layers named; the rest are counted.
const MOST_LAYERS: usize = 40;
/// The most selected objects named.
const MOST_SELECTED: usize = 20;
/// The most installed extensions named.
const MOST_EXTENSIONS: usize = 8;

/// The drawing's state in a few lines, as the host lets an agent see it; none when no drawing is open.
pub fn context(host: &mut dyn Host) -> Option<String> {
    let none = json!({});
    let summary = host.request("summary", &none).ok()?;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "çizim: {}, {} nesne, revision {}",
        summary["name"].as_str().unwrap_or("adsız"),
        summary["objects"],
        summary["revision"].as_str().unwrap_or("0"),
    );
    if let Some(scale) = summary["settings"]["plotScale"].as_f64() {
        let _ = writeln!(out, "çizim ölçeği: 1:{scale}");
    }
    let mut names = Vec::new();
    if let Ok(tree) = host.request("layers", &none) {
        tree.as_array()
            .into_iter()
            .flatten()
            .for_each(|n| layers(n, &mut names));
    }
    let active = summary["activeLayer"].as_str().unwrap_or_default();
    let named = names.iter().find(|(id, _)| id == active);
    let _ = writeln!(
        out,
        "etkin katman: {}",
        named.map_or(active, |(_, words)| words.as_str())
    );
    let shown: Vec<&str> = names
        .iter()
        .take(MOST_LAYERS)
        .map(|(_, w)| w.as_str())
        .collect();
    let _ = write!(out, "katmanlar: {}", shown.join(", "));
    if names.len() > MOST_LAYERS {
        let _ = write!(out, " ve {} katman daha", names.len() - MOST_LAYERS);
    }
    out.push('\n');
    if let Ok(b) = host.request("extents", &none)
        && let Some(words) = window(&b["bbox"])
    {
        let _ = writeln!(out, "çizilenlerin kutusu: {words}");
    }
    if let Ok(v) = host.request("view", &none)
        && let Some(words) = window(&v["window"])
    {
        let _ = writeln!(out, "kullanıcının gördüğü: {words}");
    }
    if let Ok(s) = host.request("selection", &none)
        && let Some(uids) = s
            .as_array()
            .or_else(|| s["uids"].as_array())
            .filter(|a| !a.is_empty())
    {
        let _ = write!(out, "seçili {} nesne:", uids.len());
        for uid in uids.iter().take(MOST_SELECTED).filter_map(Value::as_str) {
            let kind = host
                .request("entity", &json!({ "uid": uid }))
                .ok()
                .and_then(|e| e["entity"]["kind"].as_str().map(str::to_owned));
            let _ = write!(out, " {} {uid};", kind.as_deref().unwrap_or("nesne"));
        }
        out.push('\n');
    }
    // What the extensions here can do, for a request the catalog's own commands do not answer (docs/adr/8057 §131).
    if let Ok(answer) = host.request("extensions", &none) {
        let running = answer["extensions"].as_array().into_iter().flatten();
        let runs = running.filter(|e| {
            let parts = e["contributions"].as_array();
            e["enabled"] == true && parts.is_some_and(|p| p.iter().any(|c| c["kind"] == "command"))
        });
        for ext in runs.take(MOST_EXTENSIONS) {
            let _ = writeln!(
                out,
                "kurulu eklenti: {}: {} (komutlarını catalog.search bulur, extension.run çalıştırır)",
                ext["name"].as_str().unwrap_or_default(),
                ext["summary"]
                    .as_str()
                    .unwrap_or_default()
                    .trim_end_matches('.'),
            );
        }
    }
    Some(out)
}

/// A layer's id with its words: its name, its id when it reads otherwise, and what keeps it from being drawn on.
fn layers(node: &Value, out: &mut Vec<(String, String)>) {
    if node["type"] != "layer" {
        node["children"]
            .as_array()
            .into_iter()
            .flatten()
            .for_each(|n| layers(n, out));
        return;
    }
    let (Some(id), Some(name)) = (node["id"].as_str(), node["name"].as_str()) else {
        return;
    };
    let mut words = name.to_owned();
    if node["locked"] == true {
        words.push_str(" (kilitli)");
    }
    if node["visible"] == false {
        words.push_str(" (gizli)");
    }
    out.push((id.to_owned(), words));
}

/// A box in words, to the centimetre: enough to draw beside, short to read. A list of its four sides, or their names.
fn window(b: &Value) -> Option<String> {
    let v: Vec<f64> = match b.as_array() {
        Some(sides) => sides.iter().filter_map(Value::as_f64).collect(),
        None => ["minX", "minY", "maxX", "maxY"]
            .iter()
            .filter_map(|k| b[*k].as_f64())
            .collect(),
    };
    let [x0, y0, x1, y1] = v[..] else {
        return None;
    };
    Some(format!("x {x0:.2} … {x1:.2}, y {y0:.2} … {y1:.2}"))
}
