//! ui_panel.rs's `chart_tests` (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use serde_json::json;

use super::*;

/// A chart reads what its kind draws: a category for bars and a pie, numbers for a histogram, both for a line; a
/// button may send its rows to it, and its `of` names another component's rows, not a chart's.
#[test]
fn a_chart_asks_for_the_columns_its_kind_draws() {
    let panel = |chart: serde_json::Value| {
        json!({ "format": "kentos.ui.panel", "schemaVersion": 1, "title": "Grafik", "body": [
            { "type": "button", "id": "say", "label": "Say", "command": "say", "table": "grafik" },
            { "type": "table", "id": "liste" },
            chart
        ] })
    };
    let problems = |chart: serde_json::Value| -> Vec<String> {
        check("ui/g.panel.json", &panel(chart), &["say"])
            .into_iter()
            .map(|p| p.message)
            .collect()
    };
    let bars = problems(json!({ "type": "chart", "id": "grafik", "category": "Değer" }));
    assert!(
        bars.is_empty(),
        "bars counting a category, the button's rows: {bars:?}"
    );
    assert!(
        problems(
            json!({ "type": "chart", "id": "grafik", "kind": "pie", "category": "mahalle",
                         "value": "alan", "aggregate": "sum", "of": "liste" })
        )
        .is_empty()
    );
    assert!(
        problems(json!({ "type": "chart", "id": "grafik", "kind": "histogram" }))[0]
            .contains("“value” ister")
    );
    let line =
        problems(json!({ "type": "chart", "id": "grafik", "kind": "line", "value": "nufus" }));
    assert_eq!(line.len(), 1, "{line:?}");
    assert!(line[0].contains("“category” ister"));
    assert!(
        problems(json!({ "type": "chart", "id": "grafik", "category": "x", "of": "grafik" }))[0]
            .contains("kaynağı (of)"),
        "not a chart's rows, not its own"
    );
}
