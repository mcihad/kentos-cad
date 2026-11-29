//! ui_panel.rs's `section_tests` (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use serde_json::json;

use super::*;

fn problems(body: Value) -> Vec<(String, String)> {
    let panel =
        json!({ "format": FORMAT, "schemaVersion": VERSION, "title": "Bölümler", "body": body });
    check("ui/b.panel.json", &panel, &[])
        .into_iter()
        .map(|p| (p.at.unwrap_or_default(), p.message))
        .collect()
}

/// docs/adr/8057 §38: a section is a heading with a label, its id optional, folded at first when `collapsed`, shown
/// by a rule as any component; without a label, with a `collapsed` that is not yes or no, it is said where.
#[test]
fn a_section_is_a_labelled_heading_folded_when_asked() {
    let body = json!([
        { "type": "textField", "id": "ad", "label": "Ad" },
        { "type": "section", "label": "Gelişmiş", "collapsed": true },
        { "type": "numberField", "id": "adet", "label": "Adet" },
        { "type": "section", "id": "yardim", "label": "Yardım", "visibleWhen": "adet > 0" },
        { "type": "text", "text": "Bir yardım satırı." }
    ]);
    assert!(
        problems(body.clone()).is_empty(),
        "{:?}",
        problems(body.clone())
    );
    let panel =
        read(&json!({ "format": FORMAT, "schemaVersion": VERSION, "title": "B", "body": body }))
            .unwrap();
    assert_eq!(
        panel.body[1],
        Component::Section {
            id: None,
            label: "Gelişmiş".into(),
            collapsed: true
        }
    );
    assert_eq!(panel.body[3].id(), Some("yardim"));
    assert!(!panel.body[1].is_input());
    let wrong = problems(json!([
        { "type": "section", "label": " " },
        { "type": "section", "label": "Bir", "collapsed": "evet" }
    ]));
    assert_eq!(
        wrong,
        [
            (
                "/body/0".to_owned(),
                "section bileşeni boş olmayan bir ad (label) ister.".to_owned()
            ),
            (
                "/body/1/collapsed".to_owned(),
                "collapsed true ya da false olmalı: bölüm panel açılırken kapalı mı.".to_owned()
            )
        ]
    );
}
