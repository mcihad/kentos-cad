//! The drawing standard window's tests.
#[test]
fn combined_preview_must_be_refreshed_if_a_binding_changes() {
    use super::Event;
    use kentos_commands::{
        ProjectStandardDocument, STANDARD_PACKAGE_FORMAT, STANDARD_PACKAGE_VERSION,
        StandardPackage, built_in_standard,
    };
    let mut app = crate::selecting::tests::objects();
    crate::files_testing::make_cad(&mut app);
    let standard = built_in_standard("mimari-ofis").unwrap();
    let package = |id: &str| ProjectStandardDocument {
        text: serde_json::to_string(&StandardPackage {
            format: STANDARD_PACKAGE_FORMAT.into(),
            version: STANDARD_PACKAGE_VERSION,
            id: id.into(),
            revision: "1".into(),
            standard: standard.clone(),
            resources: None,
        })
        .unwrap(),
    };
    let doc = &mut app.document.as_mut().unwrap().model;
    let mut settings = doc.settings().clone();
    let mut other = package("b");
    let mut value: serde_json::Value = serde_json::from_str(&other.text).unwrap();
    value["standard"]["byLayer"] = serde_json::json!(!standard.by_layer);
    other.text = value.to_string();
    settings.standard_docs = vec![package("a"), other];
    doc.set_settings(settings);
    app.open_drawing_standard();
    let _ = app.drawing_standard_event(Event::PickConflict(0));
    assert_eq!(
        app.cad.drawing_standard.as_ref().unwrap().chosen_conflict,
        Some(0)
    );
    let _ = app.drawing_standard_event(Event::Resolve);
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .resolved_snapshot
            .is_some()
    );
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .load_error
            .is_none()
    );
    let doc = &mut app.document.as_mut().unwrap().model;
    let mut settings = doc.settings().clone();
    settings.standard_docs.reverse();
    doc.set_settings(settings);
    app.refresh_standard();
    assert_eq!(
        app.cad.drawing_standard.as_ref().unwrap().chosen_conflict,
        None
    );
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .load_error
            .is_some()
    );
    assert!(!app.apply_standard());
    let _ = app.drawing_standard_event(Event::Resolve);
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .load_error
            .is_none()
    );
}

#[test]
fn project_standards_can_be_reordered_and_removed_only_after_confirmation() {
    use super::Event;
    use kentos_commands::{
        ProjectStandardDocument, STANDARD_PACKAGE_FORMAT, STANDARD_PACKAGE_VERSION,
        StandardPackage, built_in_standard,
    };
    let mut app = crate::selecting::tests::objects();
    crate::files_testing::make_cad(&mut app);
    let item = |id: &str| ProjectStandardDocument {
        text: serde_json::to_string(&StandardPackage {
            format: STANDARD_PACKAGE_FORMAT.into(),
            version: STANDARD_PACKAGE_VERSION,
            id: id.into(),
            revision: "1".into(),
            standard: built_in_standard("mimari-ofis").unwrap(),
            resources: None,
        })
        .unwrap(),
    };
    let doc = &mut app.document.as_mut().unwrap().model;
    let mut settings = doc.settings().clone();
    settings.standard_docs = vec![item("a"), item("b")];
    doc.set_settings(settings);
    app.open_drawing_standard();
    let doc = &mut app.document.as_mut().unwrap().model;
    let layer = doc.layers().active().to_owned();
    let line = serde_json::from_value(serde_json::json!({"kind":"line","id":0,"layerId":layer,
        "attrs":{},"a":{"x":0,"y":0},"b":{"x":1,"y":0}}))
    .unwrap();
    doc.add(line).unwrap();
    let changed = doc.to_snapshot_v2();
    // A stale preview cannot reorder a document changed by another action.
    let _ = app.drawing_standard_event(Event::Move(1));
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        changed
    );
    // The failed attempt refreshes the report; the explicit next request succeeds.
    let _ = app.drawing_standard_event(Event::Move(1));
    let docs = &app
        .document
        .as_ref()
        .unwrap()
        .model
        .settings()
        .standard_docs;
    let ids: Vec<String> = docs
        .iter()
        .map(|d| {
            serde_json::from_str::<serde_json::Value>(&d.text).unwrap()["id"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(ids, ["b", "a"]);
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    let _ = app.drawing_standard_event(Event::RemoveConfirm);
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    let _ = app.drawing_standard_event(Event::RemoveAsk);
    let _ = app.drawing_standard_event(Event::RemoveCancel);
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    let _ = app.drawing_standard_event(Event::RemoveAsk);
    let _ = app.drawing_standard_event(Event::RemoveConfirm);
    let after = app.document.as_ref().unwrap().model.to_snapshot_v2();
    assert_eq!(after.settings.standard_docs.len(), 1);
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.layers, before.layers);
    assert_eq!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .custom
            .as_ref()
            .unwrap()
            .bound_id
            .as_deref(),
        Some("b")
    );
}

#[test]
fn invalid_embedded_standard_can_be_removed_but_not_applied() {
    use super::Event;
    use kentos_commands::ProjectStandardDocument;
    let mut app = crate::selecting::tests::objects();
    crate::files_testing::make_cad(&mut app);
    let document = &mut app.document.as_mut().unwrap().model;
    let mut settings = document.settings().clone();
    let invalid = ProjectStandardDocument {
        text: serde_json::json!({"format":"kentos.drawing-standard", "version":1,
            "id":"bad", "revision":"1", "standard":{"unsupported_rule":true}})
        .to_string(),
    };
    let invalid_second = ProjectStandardDocument {
        text: invalid.text.replace("\"bad\"", "\"bad-second\""),
    };
    settings.standard_docs = vec![invalid, invalid_second.clone()];
    document.set_settings(settings);
    app.open_drawing_standard();
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .load_error
            .is_some()
    );
    assert!(!app.apply_standard());
    let _ = app.drawing_standard_event(Event::RemoveConfirm);
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    let _ = app.drawing_standard_event(Event::RemoveAsk);
    let _ = app.drawing_standard_event(Event::RemoveConfirm);
    let after = app.document.as_ref().unwrap().model.to_snapshot_v2();
    assert_eq!(after.settings.standard_docs[0].text, invalid_second.text);
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.layers, before.layers);
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .load_error
            .is_some()
    );
    let _ = app.drawing_standard_event(Event::RemoveAsk);
    let _ = app.drawing_standard_event(Event::RemoveConfirm);
    assert!(
        app.document
            .as_ref()
            .unwrap()
            .model
            .settings()
            .standard_docs
            .is_empty()
    );
}

#[test]
fn versioned_standard_attaches_and_selects_without_applying_changes() {
    use super::{Event, SelectedStandard};
    use kentos_commands::{
        STANDARD_PACKAGE_FORMAT, STANDARD_PACKAGE_VERSION, StandardPackage, built_in_standard,
    };
    let mut app = crate::selecting::tests::objects();
    crate::files_testing::make_cad(&mut app);
    app.open_drawing_standard();
    let standard = built_in_standard("mimari-ofis").unwrap();
    let package = StandardPackage {
        format: STANDARD_PACKAGE_FORMAT.into(),
        version: STANDARD_PACKAGE_VERSION,
        id: "ofis".into(),
        revision: "1".into(),
        standard: standard.clone(),
        resources: None,
    };
    let text = serde_json::to_string(&package).unwrap();
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    let _ = app.drawing_standard_event(Event::Loaded(Ok(Some(SelectedStandard {
        label: "ofis.json".into(),
        standard,
        resources: None,
        document: Some(text.clone()),
        bound_id: None,
        provenance: None,
        origin: None,
    }))));
    let _ = app.drawing_standard_event(Event::Attach);
    let after = app.document.as_ref().unwrap().model.to_snapshot_v2();
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.layers, before.layers);
    assert_eq!(after.settings.standard_docs[0].text, text);
    let _ = app.drawing_standard_event(Event::BuiltIn);
    let _ = app.drawing_standard_event(Event::Loaded(Ok(Some(SelectedStandard {
        label: "aynı.json".into(),
        standard: package.standard.clone(),
        resources: None,
        document: Some(text),
        bound_id: None,
        provenance: None,
        origin: None,
    }))));
    let _ = app.drawing_standard_event(Event::Attach);
    assert_eq!(
        app.document
            .as_ref()
            .unwrap()
            .model
            .settings()
            .standard_docs
            .len(),
        1
    );
    let _ = app.drawing_standard_event(Event::Close);
    app.open_drawing_standard();
    assert_eq!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .custom
            .as_ref()
            .unwrap()
            .bound_id
            .as_deref(),
        Some("ofis")
    );
    let _ = app.drawing_standard_event(Event::Project("ofis".into()));
    assert_eq!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .custom
            .as_ref()
            .unwrap()
            .bound_id
            .as_deref(),
        Some("ofis")
    );
    // A removed binding cannot remain silently selected and be applied.
    let doc = &mut app.document.as_mut().unwrap().model;
    let mut settings = doc.settings().clone();
    settings.standard_docs.clear();
    doc.set_settings(settings);
    app.refresh_standard();
    assert!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .load_error
            .is_some()
    );
    assert!(!app.apply_standard());
}

#[test]
fn stale_standard_preview_cannot_apply_to_changed_document() {
    let mut app = crate::selecting::tests::objects();
    crate::files_testing::make_cad(&mut app);
    app.open_drawing_standard();
    let revision = app
        .cad
        .drawing_standard
        .as_ref()
        .unwrap()
        .report
        .as_ref()
        .unwrap()
        .revision
        .clone();
    let model = &mut app.document.as_mut().unwrap().model;
    let layer = model.layers().active().to_owned();
    let line = serde_json::from_value(serde_json::json!({"kind":"line","id":0,"layerId":layer,
        "attrs":{},"a":{"x":0,"y":0},"b":{"x":1,"y":0}}))
    .unwrap();
    model.add(line).unwrap();
    assert_ne!(model.revision().to_string(), revision);
    let changed = model.to_snapshot_v2();
    assert!(!app.apply_standard());
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        changed
    );
    app.refresh_standard();
    assert_eq!(
        app.cad
            .drawing_standard
            .as_ref()
            .unwrap()
            .apply_input()
            .expected_revision,
        Some(app.document.as_ref().unwrap().model.revision().to_string())
    );
}
