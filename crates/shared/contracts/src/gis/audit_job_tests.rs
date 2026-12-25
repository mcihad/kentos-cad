use serde_json::json;

use super::*;

/// The rule's answer read as the desktop reads it: known severities, words and a fix's title cut, the object's id, the
/// fix's arguments as given; a failure in its words with its traceback.
#[test]
fn a_rule_s_answer_reads_as_the_desktop_reads_it() {
    let done = json!({ "ok": true, "result": { "kind": "findings", "findings": [
        { "severity": "error", "message": "x".repeat(2100), "featureId": "u-1",
          "fix": { "title": "t".repeat(130), "command": "cad.entities.set", "args": { "uids": ["u-1"] } } },
        { "severity": "fatal", "message": "bilinmeyen önem" },
        { "severity": "info", "message": "genel", "fix": { "title": "Bir", "command": "cad.x" } }
    ] } });
    let (findings, dropped) = findings_of(&done).unwrap();
    assert_eq!(dropped, 0);
    assert_eq!(findings.len(), 2, "an unknown severity is left out");
    assert_eq!(findings[0].message.chars().count(), 2000);
    let fix = findings[0].fix.as_ref().unwrap();
    assert_eq!(fix.title.chars().count(), 120);
    assert_eq!(fix.args, json!({ "uids": ["u-1"] }));
    assert_eq!(findings[0].feature_id.as_deref(), Some("u-1"));
    assert_eq!(findings[1].fix.as_ref().unwrap().args, json!({}));
    assert_eq!(
        counts(findings.iter().map(|f| f.severity)),
        "1 hata, 1 bilgi"
    );
    assert_eq!(counts([]), "Bulgu yok");
    assert_eq!(
        (Severity::Warning.code(), Severity::Warning.word()),
        ("warning", "Uyarı")
    );
    let failed =
        json!({ "ok": false, "exception": "KeyError", "message": "'no'", "error": "Traceback …" });
    assert_eq!(
        findings_of(&failed),
        Err(("KeyError: 'no'".into(), Some("Traceback …".into())))
    );
    assert_eq!(
        findings_of(&json!({ "ok": false, "stopped": true }))
            .unwrap_err()
            .0,
        "Durduruldu."
    );
    assert_eq!(
        findings_of(&json!({ "ok": true, "result": { "kind": "outputs" } }))
            .unwrap_err()
            .0,
        "Kural bulgu listesi döndürmedi."
    );
}

/// Past `MOST_FINDINGS` the findings are counted, not kept.
#[test]
fn too_many_findings_are_counted() {
    let many: Vec<Value> = (0..MOST_FINDINGS + 3)
        .map(|i| json!({ "severity": "warning", "message": format!("{i}") }))
        .collect();
    let done = json!({ "ok": true, "result": { "kind": "findings", "findings": many } });
    let (findings, dropped) = findings_of(&done).unwrap();
    assert_eq!((findings.len(), dropped), (MOST_FINDINGS, 3));
}

/// A facts' digest is its canonical JSON's: the same whatever order its keys were written in.
#[test]
fn a_digest_is_the_canonical_json_s() {
    let a = digest_of(&json!({ "kind": "audit", "facts": { "layers": [], "cut": false } }));
    let b: Value =
        serde_json::from_str(r#"{"facts":{"cut":false,"layers":[]},"kind":"audit"}"#).unwrap();
    assert_eq!(a, digest_of(&b));
    assert!(a.starts_with("sha256:") && a.len() == 71, "{a}");
}
