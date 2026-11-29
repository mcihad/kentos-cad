//! What this device sends: objects, versions, conflicts, metadata, the sheet book, batches, refusals (tests.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

#[test]
fn a_new_object_goes_under_its_persistent_id_and_takes_the_servers_version() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    assert_eq!(sync.state(), SaveState::Saved);
    let slot = o.document.add(point(486600.0)).unwrap();
    let uid = o.document.uid(slot).unwrap();
    sync.observe(&o.document);
    assert_eq!((sync.state(), sync.pending()), (SaveState::Pending, 1));
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        (env.command_name.as_str(), env.version),
        ("project.changes", 1)
    );
    assert!(env.expected_versions.is_empty());
    assert!(env.request_id.starts_with("desktop-"));
    match &input(&env).features[..] {
        [FeatureChange::Create { id, entity }] => {
            assert_eq!(id, &uid.to_string());
            assert_eq!(entity, o.document.get(slot).unwrap());
        }
        other => panic!("{other:?}"),
    }
    sync.answered(&o.document, &committed(&env, 2));
    assert_eq!(sync.version_of(uid), Some("2"));
    assert!(sync.all_sent());
    assert_eq!(sync.state(), SaveState::Saved);
    assert_eq!(sync.next(&o.document), None);
}

#[test]
fn a_change_and_a_removal_name_the_version_they_are_based_on() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let first = Slot(1);
    let second = Slot(2);
    let (a, b) = (
        o.document.uid(first).unwrap(),
        o.document.uid(second).unwrap(),
    );
    assert!(o.document.update(first, point(486700.0)));
    o.document.remove(&[second]);
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        env.expected_versions,
        BTreeMap::from([(a.to_string(), "1".into()), (b.to_string(), "1".into())])
    );
    let changes = input(&env).features;
    assert!(changes.contains(&FeatureChange::Delete { id: b.to_string() }));
    assert!(
        changes
            .iter()
            .any(|c| matches!(c, FeatureChange::Edit { id, .. } if *id == a.to_string()))
    );
    sync.answered(&o.document, &committed(&env, 2));
    assert_eq!((sync.version_of(a), sync.version_of(b)), (Some("2"), None));
    // The removal undone: the object comes back under the same id, as a new object.
    o.document.undo();
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        input(&env).features,
        vec![FeatureChange::Create {
            id: b.to_string(),
            entity: o.document.get(second).unwrap().clone(),
        }]
    );
}

#[test]
fn an_undo_back_to_what_the_server_has_sends_nothing() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    assert!(o.document.update(Slot(1), point(486700.0)));
    sync.observe(&o.document);
    assert_eq!(sync.pending(), 1);
    o.document.undo();
    assert_eq!(sync.next(&o.document), None);
    assert!(sync.all_sent());
    assert_eq!(sync.state(), SaveState::Saved);
}

#[test]
fn a_lost_answer_sends_the_same_command_again() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    o.document.add(point(486600.0)).unwrap();
    let env = sync.next(&o.document).unwrap();
    let lost = ApiFailure::new(0, "network", "Sunucuya ulaşılamadı.");
    assert_eq!(sync.failed(&lost), After::Retry(Duration::from_secs(1)));
    assert_eq!(sync.state(), SaveState::Offline);
    assert_eq!(sync.failed(&lost), After::Retry(Duration::from_secs(2)));
    // An edit meanwhile does not change the command on its way: same key, same content.
    o.document.add(point(486601.0)).unwrap();
    let again = sync.next(&o.document).unwrap();
    assert_eq!(again, env);
    sync.answered(&o.document, &committed(&again, 2));
    // The edit made meanwhile goes next.
    assert_eq!(sync.state(), SaveState::Pending);
    let next = sync.next(&o.document).unwrap();
    assert_ne!(next.idempotency_key, env.idempotency_key);
    assert_eq!(input(&next).features.len(), 1);
}

#[test]
fn a_conflict_stops_sending_until_mine_is_kept() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let uid = o.document.uid(Slot(1)).unwrap();
    assert!(o.document.update(Slot(1), point(486700.0)));
    sync.next(&o.document).unwrap();
    let theirs = point(486800.0);
    let conflict = ApiFailure::new(409, "conflict", "Nesne başkası tarafından değiştirildi.")
        .with_conflicts(vec![FeatureConflict {
            id: uid.to_string(),
            reason: ConflictReason::Changed,
            expected: Some("1".into()),
            actual: Some("3".into()),
            current: Some(FeatureRecord {
                id: uid.to_string(),
                version: "3".into(),
                entity: theirs,
            }),
        }]);
    assert_eq!(sync.failed(&conflict), After::Stop);
    assert_eq!(sync.state(), SaveState::Conflict);
    assert_eq!(sync.conflicts().len(), 1);
    assert!(!sync.wants_to_send());
    o.document.add(point(486601.0)).unwrap();
    assert_eq!(sync.next(&o.document), None);
    sync.keep_mine(&o.document, None);
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        env.expected_versions
            .get(&uid.to_string())
            .map(String::as_str),
        Some("3")
    );
}

#[test]
fn a_conflict_in_other_fields_is_merged_and_sent_again_over_theirs_and_a_clash_stays() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let uid = o.document.uid(Slot(1)).unwrap();
    let base = o.document.get(Slot(1)).unwrap().clone();
    assert!(o.document.update(Slot(1), point(486700.0)));
    sync.next(&o.document).unwrap();
    // The server answers: someone labelled it (version 3) while this was on its way.
    let mut theirs = base.clone();
    theirs.base_mut().label = Some("ortak".into());
    let answer = |entity: Entity| {
        ApiFailure::new(409, "conflict", "Nesne başkası tarafından değiştirildi.").with_conflicts(
            vec![FeatureConflict {
                id: uid.to_string(),
                reason: ConflictReason::Changed,
                expected: Some("1".into()),
                actual: Some("3".into()),
                current: Some(FeatureRecord {
                    id: uid.to_string(),
                    version: "3".into(),
                    entity,
                }),
            }],
        )
    };
    let (after, merged) = sync.failed_in(&mut o.document, &answer(theirs));
    assert_eq!((after, merged), (After::Retry(Duration::ZERO), 1));
    assert!(sync.conflicts().is_empty());
    assert_eq!(sync.state(), SaveState::Pending);
    assert_eq!(x_of(&o.document, uid), Some(486700.0));
    let slot = o.document.slot_of(uid).unwrap();
    assert_eq!(
        o.document.get(slot).unwrap().base().label.as_deref(),
        Some("ortak")
    );
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        env.expected_versions
            .get(&uid.to_string())
            .map(String::as_str),
        Some("3")
    );
    // Both moved it, differently: the same field, a conflict as before.
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    assert!(o.document.update(Slot(1), point(486700.0)));
    sync.next(&o.document).unwrap();
    let (after, merged) = sync.failed_in(&mut o.document, &answer(point(486800.0)));
    assert_eq!((after, merged), (After::Stop, 0));
    assert_eq!(sync.state(), SaveState::Conflict);
    assert_eq!(sync.conflicts().len(), 1);
}

#[test]
fn a_viewer_and_an_archived_project_send_nothing() {
    let mut viewer = opened(vec![ProjectPermission::Read], ProjectState::Active);
    let mut sync = ProjectSync::new(&viewer).unwrap();
    assert_eq!(sync.state(), SaveState::ReadOnly);
    viewer.document.add(point(486600.0)).unwrap();
    sync.observe(&viewer.document);
    assert_eq!(sync.next(&viewer.document), None);
    assert_eq!(sync.state(), SaveState::ReadOnly);
    // Made an editor while it is open: what the viewer drew waits, now it may go.
    sync.set_access(true, false);
    assert_eq!(sync.state(), SaveState::Pending);
    assert!(sync.next(&viewer.document).is_some());

    let archived = opened(
        vec![ProjectPermission::Read, ProjectPermission::FeatureWrite],
        ProjectState::Archived,
    );
    let sync = ProjectSync::new(&archived).unwrap();
    assert_eq!(sync.state(), SaveState::Archived);
    assert!(!sync.wants_to_send());
}

#[test]
fn the_metadata_goes_with_its_version_only_for_who_may_change_it() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    o.document.rename_layer("bina", "Yapılar");
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        env.expected_versions,
        BTreeMap::from([(PROJECT_KEY.to_string(), "4".into())])
    );
    let patch = input(&env).project.unwrap();
    assert_eq!(patch.active_layer.as_deref(), Some("parsel"));
    assert!(patch.layers.is_some() && patch.name.is_none() && patch.settings.is_none());
    sync.answered(&o.document, &committed(&env, 2));
    assert!(sync.all_sent());

    // An editor without `project.edit`: the layer change stays here, objects still go.
    let mut e = opened(
        vec![ProjectPermission::Read, ProjectPermission::FeatureWrite],
        ProjectState::Active,
    );
    let mut sync = ProjectSync::new(&e).unwrap();
    e.document.rename_layer("bina", "Yapılar");
    assert_eq!(sync.next(&e.document), None);
    assert!(sync.keeps_meta_here() && sync.all_sent());
    e.document.add(point(486600.0)).unwrap();
    let env = sync.next(&e.document).unwrap();
    assert!(input(&env).project.is_none());
}

/// The project's sheet book (docs/adr/0251) is metadata: it goes whole with
/// the project's version, null when the project has none any more, and one
/// changed elsewhere comes in with the project's info.
#[test]
fn the_sheet_book_goes_and_comes_as_the_projects_metadata() {
    let sample: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../fixtures/kcad/v2/sheets.json"
    ))
    .unwrap();
    let book: kentos_contracts::ProjectSheets =
        serde_json::from_value(sample["sheets"].clone()).unwrap();
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    o.document.set_sheets(Some(book.clone())).unwrap();
    let env = sync.next(&o.document).unwrap();
    assert_eq!(
        env.expected_versions,
        BTreeMap::from([(PROJECT_KEY.to_string(), "4".into())])
    );
    let patch = input(&env).project.unwrap();
    assert_eq!(patch.sheets, Some(Some(book.clone())));
    assert!(patch.layers.is_none() && patch.name.is_none() && patch.styles.is_none());
    // On the wire: base64 bytes, the book as it is.
    let wire = serde_json::to_value(input(&env)).unwrap();
    assert_eq!(wire["project"]["sheets"], sample["sheets"]);
    sync.answered(&o.document, &committed(&env, 2));
    assert!(sync.all_sent());
    assert_eq!(sync.next(&o.document), None, "sent once");

    // Taken away here: null goes.
    o.document.set_sheets(None).unwrap();
    let env = sync.next(&o.document).unwrap();
    assert_eq!(input(&env).project.unwrap().sheets, Some(None));
    let wire = serde_json::to_value(input(&env)).unwrap();
    assert!(wire["project"]["sheets"].is_null());
    sync.answered(&o.document, &committed(&env, 3));

    // Another editor's book comes in with the project's info.
    sync.observe(&o.document);
    let mut info = o.info.clone();
    info.sheets = Some(book.clone());
    info.meta_version = "9".into();
    let incoming = sync.incoming(&page(vec![event(10, None, &[], true)]));
    sync.take_remote(
        &mut o.document,
        incoming,
        Remote {
            records: vec![],
            info: Some(info),
            blocks: None,
        },
    )
    .unwrap();
    assert_eq!(o.document.sheets(), Some(&book));
    assert_eq!(sync.next(&o.document), None, "theirs is not sent back");
}

#[test]
fn many_objects_go_in_batches() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let many: Vec<Entity> = (0..BATCH + 5).map(|i| point(486000.0 + i as f64)).collect();
    o.document.add_many(many, "ekle").unwrap();
    let first = sync.next(&o.document).unwrap();
    assert_eq!(input(&first).features.len(), BATCH);
    sync.answered(&o.document, &committed(&first, 2));
    let second = sync.next(&o.document).unwrap();
    assert_eq!(input(&second).features.len(), 5);
    sync.answered(&o.document, &committed(&second, 3));
    assert!(sync.all_sent());
}

/// A layer removed with more objects than a command takes (Katmanlar →
/// Sil): the deletions go first, the tree with the last of them, since the
/// server keeps a layer that still holds an object; a new object on a layer
/// the tree adds goes with the tree (the web's `leavingObjects`).
#[test]
fn a_removed_layer_goes_after_its_objects() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let on_cizim = |x: f64| {
        let mut e = point(x);
        e.base_mut().layer_id = "cizim".into();
        e
    };
    let many: Vec<Entity> = (0..BATCH + 2)
        .map(|i| on_cizim(486000.0 + i as f64))
        .collect();
    o.document.add_many(many, "ekle").unwrap();
    let mut revision = 2;
    while let Some(env) = sync.next(&o.document) {
        sync.answered(&o.document, &committed(&env, revision));
        revision += 1;
    }
    let on_cizim_now = o.document.by_layer("cizim").count();
    let new = o
        .document
        .add_layer(kentos_domain::NewLayer::layer("Yeni"), None, false)
        .unwrap();
    let mut e = point(486700.0);
    e.base_mut().layer_id = new.clone();
    o.document.add(e).unwrap();
    assert_eq!(o.document.remove_layer("cizim"), Ok(on_cizim_now));

    let first = sync.next(&o.document).unwrap();
    let c = input(&first);
    assert_eq!(c.features.len(), BATCH);
    assert!(
        c.features
            .iter()
            .all(|f| matches!(f, FeatureChange::Delete { .. }))
    );
    assert!(c.project.is_none() && !first.expected_versions.contains_key(PROJECT_KEY));
    sync.answered(&o.document, &committed(&first, revision));

    let second = sync.next(&o.document).unwrap();
    let c = input(&second);
    let deletes = c
        .features
        .iter()
        .filter(|f| matches!(f, FeatureChange::Delete { .. }))
        .count();
    assert_eq!(deletes, on_cizim_now - BATCH);
    assert!(matches!(
        c.features.last(),
        Some(FeatureChange::Create { .. })
    ));
    let tree = c.project.and_then(|p| p.layers).expect("the tree");
    assert!(tree.iter().all(|n| n.id != "cizim") && tree.iter().any(|n| n.id == new));
    assert_eq!(second.expected_versions[PROJECT_KEY], "4");
    sync.answered(&o.document, &committed(&second, revision + 1));
    assert!(sync.all_sent());
}

#[test]
fn refusals_end_or_stop_as_on_the_web() {
    let refused = |code: &str, status: u16| ApiFailure::new(status, code, "Reddedildi.");
    for (code, status, state) in [
        ("project_deleted", 410, SaveState::Deleted),
        ("project_archived", 409, SaveState::Archived),
        ("not_found", 404, SaveState::Revoked),
        ("forbidden", 403, SaveState::Error),
    ] {
        let mut o = editor();
        let mut sync = ProjectSync::new(&o).unwrap();
        o.document.add(point(486600.0)).unwrap();
        sync.next(&o.document).unwrap();
        assert_eq!(sync.failed(&refused(code, status)), After::Stop, "{code}");
        assert_eq!(sync.state(), state, "{code}");
        // The change is not lost: it still waits.
        assert_eq!(sync.pending(), 1, "{code}");
    }
}
