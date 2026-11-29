//! Removed and given-back layers, the guard's refusals, associative arrays, the effects table and dimension groups (tests.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// A layer another editor removed while this device had an object on it
/// not sent yet (the web's 88ca558): the layer stays, in its group, and the
/// notice counts the object; the next command sends the tree with it over
/// the server's metadata version, and the object with it.
#[test]
fn a_removed_layer_stays_while_it_holds_unsent_objects() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let mut e = point(486700.0);
    e.base_mut().layer_id = "bina".into();
    o.document.add(e).unwrap();
    let mut info = o.info.clone();
    info.layers = without(&info.layers, "bina");
    info.meta_version = "6".into();
    let incoming = sync.incoming(&page(vec![event(10, None, &[], true)]));
    let taken = sync
        .take_remote(
            &mut o.document,
            incoming,
            Remote {
                records: vec![],
                info: Some(info),
                blocks: None,
            },
        )
        .unwrap();
    assert_eq!(
        taken.kept,
        [KeptLayer {
            id: "bina".into(),
            name: "Bina".into(),
            unsent: 1,
        }]
    );
    assert_eq!(
        taken.kept[0].text(),
        "“Bina” katmanını başka biri sildi; üzerinde gönderilmemiş 1 nesneniz olduğu için katman bu çizimde kaldı ve yeniden kaydedilecek."
    );
    assert_eq!(
        o.document.layers().parent("bina").map(|g| g.id.as_str()),
        Some("layer-g"),
        "back in its group"
    );
    let env = sync.next(&o.document).unwrap();
    let c = input(&env);
    let layers = c.project.and_then(|p| p.layers).expect("the tree goes");
    assert!(remote::is_layer(&layers, "bina"));
    assert_eq!(
        env.expected_versions.get(PROJECT_KEY).map(String::as_str),
        Some("6")
    );
    assert!(
        c.features
            .iter()
            .any(|f| matches!(f, FeatureChange::Create { .. }))
    );
}

/// A removed layer whose objects are all on the server goes, as the other
/// editor wants, with the objects the same events delete; nothing is said.
#[test]
fn a_removed_layer_with_everything_sent_goes() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let on_bina: Vec<(Uuid, FeatureOp)> = o
        .document
        .by_layer("bina")
        .map(|e| {
            (
                o.document.uid(Slot(e.base().id)).unwrap(),
                FeatureOp::Delete,
            )
        })
        .collect();
    assert!(!on_bina.is_empty());
    let mut info = o.info.clone();
    info.layers = without(&info.layers, "bina");
    info.meta_version = "6".into();
    let incoming = sync.incoming(&page(vec![event(10, None, &on_bina, true)]));
    let taken = sync
        .take_remote(
            &mut o.document,
            incoming,
            Remote {
                records: vec![],
                info: Some(info),
                blocks: None,
            },
        )
        .unwrap();
    assert!(taken.kept.is_empty());
    assert!(o.document.layers().get("bina").is_none());
    assert_eq!(o.document.by_layer("bina").count(), 0);
    assert_eq!(sync.next(&o.document), None);
}

/// Through a conflict of the metadata, “take the server's”: the name goes
/// back to the server's, the layer holding an unsent object stays, and the
/// next command sends it back.
#[test]
fn taking_the_servers_metadata_keeps_a_layer_with_unsent_objects() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    o.document.rename_layer("parsel", "Parseller");
    let mut e = point(486700.0);
    e.base_mut().layer_id = "bina".into();
    o.document.add(e).unwrap();
    sync.observe(&o.document);
    let mut info = o.info.clone();
    info.layers = without(&info.layers, "bina");
    info.meta_version = "7".into();
    let incoming = sync.incoming(&page(vec![event(10, None, &[], true)]));
    let taken = sync
        .take_remote(
            &mut o.document,
            incoming,
            Remote {
                records: vec![],
                info: Some(info.clone()),
                blocks: None,
            },
        )
        .unwrap();
    assert_eq!(taken.conflicts, 1);
    let kept = sync
        .take_theirs(&mut o.document, Some(&info), None)
        .unwrap()
        .kept;
    assert_eq!(kept.len(), 1);
    assert_eq!(o.document.layers().get("parsel").unwrap().name, "Parsel");
    assert!(o.document.layers().get("bina").is_some());
    let env = sync.next(&o.document).unwrap();
    let layers = input(&env)
        .project
        .and_then(|p| p.layers)
        .expect("the tree goes");
    assert!(remote::is_layer(&layers, "bina"));
    assert_eq!(
        env.expected_versions.get(PROJECT_KEY).map(String::as_str),
        Some("7")
    );
}

/// Another editor's object on a layer removed here, the removal not sent
/// yet, waits for it, unsaid; an undo brings the layer and the object comes
/// at its version (the web's b3c022f).
#[test]
fn an_object_on_a_layer_removed_here_waits_and_comes_with_the_layer() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    remove_cizim(&mut o);
    sync.observe(&o.document);
    let theirs = Uuid::now_v7();
    let taken = take_commit(
        &mut sync,
        &mut o.document,
        10,
        &[(theirs, FeatureOp::Create)],
        vec![record(theirs, "5", on_layer("cizim", 486610.0))],
    );
    assert_eq!(taken, Taken::default(), "nothing taken, nothing said");
    assert!(o.document.slot_of(theirs).is_none());
    assert!(sync.is_waiting() && sync.arrived(&o.document).is_empty());
    o.document.undo().unwrap();
    assert_eq!(sync.arrived(&o.document), [theirs]);
    let taken = take_arrived(
        &mut sync,
        &mut o.document,
        vec![record(theirs, "5", on_layer("cizim", 486610.0))],
    );
    assert_eq!(taken.changed, 1);
    assert_eq!(x_of(&o.document, theirs), Some(486610.0));
    assert_eq!(sync.version_of(theirs), Some("5"));
    assert!(!sync.is_waiting());
    assert_eq!(sync.next(&o.document), None, "not this user's to send");
}

/// A copy another editor moved onto a layer this drawing lacks leaves until
/// the layer comes; one deleted meanwhile waits no more, and nothing is
/// left to say when the project is left.
#[test]
fn a_copy_moved_onto_a_missing_layer_leaves_until_the_layer_comes() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let a = o.document.add(on_layer("parsel", 486620.0)).unwrap();
    let b = o.document.add(on_layer("parsel", 486630.0)).unwrap();
    let (moved, gone) = (o.document.uid(a).unwrap(), o.document.uid(b).unwrap());
    let env = sync.next(&o.document).unwrap();
    sync.answered(&o.document, &committed(&env, 2));
    remove_cizim(&mut o);
    sync.observe(&o.document);
    let taken = take_commit(
        &mut sync,
        &mut o.document,
        10,
        &[(moved, FeatureOp::Update), (gone, FeatureOp::Update)],
        vec![
            record(moved, "3", on_layer("cizim", 486620.0)),
            record(gone, "3", on_layer("cizim", 486630.0)),
        ],
    );
    assert_eq!(taken.changed, 2, "the copies here leave");
    assert!(o.document.slot_of(moved).is_none() && o.document.slot_of(gone).is_none());
    take_commit(
        &mut sync,
        &mut o.document,
        11,
        &[(gone, FeatureOp::Delete)],
        vec![],
    );
    o.document.undo().unwrap();
    assert_eq!(sync.arrived(&o.document), [moved]);
    take_arrived(
        &mut sync,
        &mut o.document,
        vec![record(moved, "3", on_layer("cizim", 486620.0))],
    );
    let slot = o.document.slot_of(moved).unwrap();
    assert_eq!(o.document.get(slot).unwrap().base().layer_id, "cizim");
    assert!(o.document.slot_of(gone).is_none());
    assert!(sync.waiting_texts().is_empty());
    assert_eq!(sync.next(&o.document), None);
}

/// Objects still waiting when the project is left are said once per layer,
/// by the name the server's tree gives it, with their count.
#[test]
fn objects_still_waiting_are_said_by_layer() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    remove_cizim(&mut o);
    sync.observe(&o.document);
    let (x, y) = (Uuid::now_v7(), Uuid::now_v7());
    take_commit(
        &mut sync,
        &mut o.document,
        10,
        &[(x, FeatureOp::Create), (y, FeatureOp::Create)],
        vec![
            record(x, "5", on_layer("cizim", 1.0)),
            record(y, "5", on_layer("cizim", 2.0)),
        ],
    );
    assert_eq!(
        sync.waiting_texts(),
        [
            "“Çizim” katmanı bu çizimde olmadığı için başka birinin 2 nesnesi burada gösterilmedi; proje yeniden açılınca görünür."
        ]
    );
}

/// The server's guard refused our tree without “Çizim”: someone drew on it
/// before the removal went (the web's 36d87de). Once the missed events are
/// in, the layer comes back from the server's tree, said once; the guard
/// alone refused, so its conflict ends, our deletions go and theirs comes.
#[test]
fn the_guard_refusing_our_removal_gives_the_layer_back_and_our_deletions_go() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let tree = o.document.layers().nodes().to_vec();
    let removed = remove_cizim(&mut o);
    let env = sync.next(&o.document).unwrap();
    assert!(input(&env).project.is_some_and(|p| p.layers.is_some()));
    assert_eq!(sync.failed(&guard("4", "4")), After::Stop);
    assert!(sync.may_give_back(&o.document));
    let theirs = Uuid::now_v7();
    take_commit(
        &mut sync,
        &mut o.document,
        10,
        &[(theirs, FeatureOp::Create)],
        vec![record(theirs, "5", on_layer("cizim", 486610.0))],
    );
    let given = sync.give_back(&mut o.document, &o.info).unwrap();
    assert_eq!(
        given,
        GivenBack {
            names: vec!["Çizim".into()],
            guard_only: true,
        }
    );
    assert_eq!(
        given_back_text(&given.names[0]),
        "“Çizim” katmanında başkasının nesnesi olduğu için katman silinmedi; sizin nesneleriniz silindi."
    );
    assert!(sync.conflicts().is_empty());
    assert_eq!(sync.state(), SaveState::Pending);
    assert_eq!(
        o.document.layers().nodes(),
        tree.as_slice(),
        "the server's tree again"
    );
    // Our deletions go, with no tree left to send.
    let env = sync.next(&o.document).unwrap();
    let c = input(&env);
    assert!(c.project.is_none());
    assert_eq!(c.features.len(), removed);
    assert!(
        c.features
            .iter()
            .all(|f| matches!(f, FeatureChange::Delete { .. }))
    );
    // And theirs comes with the layer.
    take_arrived(
        &mut sync,
        &mut o.document,
        vec![record(theirs, "5", on_layer("cizim", 486610.0))],
    );
    assert_eq!(x_of(&o.document, theirs), Some(486610.0));
    assert!(!sync.is_waiting());
}

/// Given back, the rest of our tree stays ours: a rename sent with the
/// removal goes again, with the layer.
#[test]
fn a_layer_given_back_leaves_the_rest_of_our_tree_ours() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    o.document.rename_layer("parsel", "Parseller");
    remove_cizim(&mut o);
    sync.next(&o.document).unwrap();
    sync.failed(&guard("4", "4"));
    let theirs = Uuid::now_v7();
    take_commit(
        &mut sync,
        &mut o.document,
        10,
        &[(theirs, FeatureOp::Create)],
        vec![record(theirs, "5", on_layer("cizim", 1.0))],
    );
    assert!(sync.give_back(&mut o.document, &o.info).unwrap().guard_only);
    let env = sync.next(&o.document).unwrap();
    let layers = input(&env)
        .project
        .and_then(|p| p.layers)
        .expect("the tree goes");
    assert!(remote::is_layer(&layers, "cizim"));
    let parsel = layers
        .iter()
        .flat_map(|n| n.children.iter())
        .find(|n| n.id == "parsel")
        .unwrap();
    assert_eq!(parsel.name, "Parseller");
    assert_eq!(
        env.expected_versions.get(PROJECT_KEY).map(String::as_str),
        Some("4")
    );
}

/// When someone else changed the metadata too, the conflict stays for the
/// user, the layer already given back; keeping mine goes over their version.
#[test]
fn with_their_metadata_changed_too_the_conflict_stays_with_the_layer_back() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let removed = remove_cizim(&mut o);
    sync.next(&o.document).unwrap();
    assert_eq!(sync.failed(&guard("4", "5")), After::Stop);
    let theirs = Uuid::now_v7();
    take_commit(
        &mut sync,
        &mut o.document,
        10,
        &[(theirs, FeatureOp::Create)],
        vec![record(theirs, "5", on_layer("cizim", 1.0))],
    );
    let mut info = o.info.clone();
    info.name = "Ada 102".into();
    info.meta_version = "5".into();
    let given = sync.give_back(&mut o.document, &info).unwrap();
    assert_eq!(
        given,
        GivenBack {
            names: vec!["Çizim".into()],
            guard_only: false,
        }
    );
    let open: Vec<&str> = sync.conflicts().iter().map(|c| c.id.as_str()).collect();
    assert_eq!(open, [PROJECT_KEY]);
    assert_eq!(sync.state(), SaveState::Conflict);
    assert!(o.document.layers().get("cizim").is_some());
    sync.keep_mine(&o.document, None);
    let env = sync.next(&o.document).unwrap();
    let c = input(&env);
    assert!(c.project.is_none(), "our tree is the server's again");
    assert_eq!(c.features.len(), removed);
}

/// Without a refusal of the metadata nothing is given back, and a layer
/// that held only our objects goes as it is.
#[test]
fn without_a_refused_tree_nothing_is_given_back() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    remove_cizim(&mut o);
    sync.observe(&o.document);
    assert!(!sync.may_give_back(&o.document));
    assert_eq!(
        sync.give_back(&mut o.document, &o.info).unwrap(),
        GivenBack::default()
    );
    assert!(o.document.layers().get("cizim").is_none());
    // The deletions and the tree without the layer go together.
    let env = sync.next(&o.document).unwrap();
    let layers = input(&env)
        .project
        .and_then(|p| p.layers)
        .expect("the tree goes");
    assert!(!remote::is_layer(&layers, "cizim"));
    sync.answered(&o.document, &committed(&env, 2));
    assert!(sync.all_sent());
}

/// A device draft whose tree drops a layer someone drew on since it was
/// written: the layer stays, said once, and the draft's deletions go (the
/// web's `restoreDraft`, 36d87de).
#[test]
fn a_draft_dropping_a_layer_someone_drew_on_since_keeps_it() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let removed = remove_cizim(&mut o);
    let draft = sync.draft(&o.document, "ayse").unwrap();
    assert!(
        draft
            .meta
            .as_ref()
            .is_some_and(|m| m.patch.layers.is_some())
    );
    // Before this device comes back, someone draws on the layer.
    let mut again = reopened(&o);
    let slot = again.document.add(on_layer("cizim", 486610.0)).unwrap();
    let theirs = again.document.uid(slot).unwrap();
    match &mut again.source {
        Source::Database { versions, .. } => versions.push((theirs, "5".into())),
        other => panic!("{other:?}"),
    }
    let mut sync = ProjectSync::new(&again).unwrap();
    let restored = sync.restore(&mut again.document, draft).unwrap();
    assert_eq!(restored.given_back, ["Çizim"]);
    assert!(again.document.layers().get("cizim").is_some());
    assert_eq!(x_of(&again.document, theirs), Some(486610.0));
    assert_eq!(
        again.document.by_layer("cizim").count(),
        1,
        "ours deleted, theirs kept"
    );
    let env = sync.next(&again.document).unwrap();
    let c = input(&env);
    assert!(c.project.is_none(), "the tree is the server's");
    assert_eq!(c.features.len(), removed);
    assert!(
        c.features
            .iter()
            .all(|f| matches!(f, FeatureChange::Delete { .. }))
    );
}

/// A database project's associative arrays (docs/adr/0300 §5) are metadata: they go whole with the project's
/// version when they change, and another editor's come in with the project's info.
#[test]
fn the_associative_arrays_go_and_come_as_the_projects_metadata() {
    let mut o = editor();
    let before = Meta::of(&o.document);
    let array = arrayed(&mut o.document, true);
    let patch = before.patch(&o.document).unwrap();
    assert_eq!(patch.arrays, Some(vec![array.clone()]));
    assert!(patch.layers.is_none() && patch.sheets.is_none());
    let wire = serde_json::to_value(&patch).unwrap();
    assert_eq!(wire["arrays"][0]["layout"]["kind"], "grid");
    assert_eq!(
        Meta::of(&o.document).patch(&o.document),
        None,
        "unchanged: nothing goes"
    );

    // Another editor made the array of the same block and inserts: it comes with the project's info.
    let mut p = editor();
    let theirs = arrayed(&mut p.document, false);
    let mut sync = ProjectSync::new(&p).unwrap();
    sync.observe(&p.document);
    let mut info = p.info.clone();
    info.arrays = vec![theirs.clone()];
    info.meta_version = "9".into();
    let incoming = sync.incoming(&page(vec![event(10, None, &[], true)]));
    sync.take_remote(
        &mut p.document,
        incoming,
        Remote {
            records: vec![],
            info: Some(info),
            blocks: None,
        },
    )
    .unwrap();
    assert_eq!(p.document.arrays().len(), 1);
    assert_eq!(*p.document.arrays()[0], theirs);
    assert_eq!(
        sync.next(&p.document)
            .and_then(|env| input(&env).project)
            .and_then(|m| m.arrays),
        None,
        "theirs is not sent back"
    );
}

/// Every project part of the change effects table (docs/adr/0314 §2) that rides `ProjectPatch` gets there: a change
/// of it alone gives a patch with that field and no other.
#[test]
fn every_part_the_effects_table_names_rides_its_patch_field() {
    use kentos_contracts::{CHANGE_EFFECTS, EffectPart};
    let parts: Vec<EffectPart> = CHANGE_EFFECTS
        .iter()
        .flat_map(|e| e.parts.iter().copied())
        .filter(|p| {
            matches!(
                p,
                EffectPart::Layers | EffectPart::Settings | EffectPart::Styles | EffectPart::Sheets
            )
        })
        .collect();
    for part in [
        EffectPart::Layers,
        EffectPart::Settings,
        EffectPart::Styles,
        EffectPart::Sheets,
    ] {
        assert!(parts.contains(&part), "{part:?} is in the table");
        let mut doc = editor().document;
        let meta = Meta::of(&doc);
        match part {
            EffectPart::Settings => {
                let mut s = doc.settings().clone();
                s.line_type_scale = Some(2.0);
                doc.set_settings(s);
            }
            EffectPart::Styles => {
                let mut s = doc.styles().clone();
                s.categories.push(serde_json::json!({ "path": ["Yeni"] }));
                doc.set_styles(s);
            }
            EffectPart::Layers => {
                let id = doc.layers().nodes()[0].id.clone();
                doc.set_layer_visible(&id, false);
            }
            EffectPart::Sheets => {
                let op: kentos_sheet::ops::Op = serde_json::from_value(serde_json::json!({ "op": "addSheet", "sheet": {
                    "id": "kat-plani", "name": "Kat planı", "items": [],
                    "page": { "margins": { "bottom": 10000, "left": 20000, "right": 10000, "top": 10000 },
                              "orientation": "landscape", "paper": "a3", "size": { "height": 297000, "width": 420000 } } } }))
                .expect("an operation");
                let book =
                    kentos_sheet::ops::apply(&kentos_sheet::model::SheetBook::default(), &op)
                        .expect("applied")
                        .book;
                let sheets =
                    kentos_sheet::project::project_sheets(&book, |_| None).expect("a book");
                doc.set_sheets(sheets).expect("written");
            }
            _ => unreachable!(),
        }
        let patch = meta
            .patch(&doc)
            .unwrap_or_else(|| panic!("{part:?}: no patch"));
        let fields = [
            (EffectPart::Settings, patch.settings.is_some()),
            (EffectPart::Styles, patch.styles.is_some()),
            (EffectPart::Layers, patch.layers.is_some()),
            (EffectPart::Sheets, patch.sheets.is_some()),
        ];
        for (p, set) in fields {
            assert_eq!(set, p == part, "{part:?}: the patch's {p:?}");
        }
    }
}

/// docs/adr/0648 §2: an update goes as an `edit` with its base; the server's merged copy comes back in the answer and the
/// drawing takes it, the version known is the merged one, nothing waits.
#[test]
fn the_servers_merge_comes_back_into_the_drawing() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let id = o.document.uid(Slot(1)).unwrap();
    let base = o.document.get(Slot(1)).unwrap().clone();
    assert!(o.document.update(Slot(1), point(486700.0)));
    sync.observe(&o.document);
    let env = sync.next(&o.document).unwrap();
    let FeatureChange::Edit {
        base: sent_base, ..
    } = &input(&env).features[0]
    else {
        panic!("an edit");
    };
    assert_eq!(**sent_base, base);
    // Someone labelled it meanwhile: the server writes both at version 7.
    let mut merged = o.document.get(Slot(1)).unwrap().clone();
    merged.base_mut().label = Some("ortak".into());
    let mut answer = committed(&env, 7);
    answer.merged = vec![record(id, "7", merged)];
    let sent = sync.sending();
    sync.answered(&o.document, &answer);
    assert_eq!(sync.merged_in(&mut o.document, &answer, &sent), 1);
    let slot = o.document.slot_of(id).unwrap();
    assert_eq!(
        o.document.get(slot).unwrap().base().label.as_deref(),
        Some("ortak")
    );
    assert_eq!(x_of(&o.document, id), Some(486700.0));
    assert_eq!(sync.version_of(id), Some("7"));
    assert!(sync.next(&o.document).is_none(), "nothing left to send");
}

/// An edit made while the command was on its way is put over the server's merge field by field and goes next.
#[test]
fn an_edit_made_meanwhile_goes_over_the_servers_merge() {
    let mut o = editor();
    let mut sync = ProjectSync::new(&o).unwrap();
    let id = o.document.uid(Slot(1)).unwrap();
    assert!(o.document.update(Slot(1), point(486700.0)));
    sync.observe(&o.document);
    let env = sync.next(&o.document).unwrap();
    let mut merged = o.document.get(Slot(1)).unwrap().clone();
    merged.base_mut().label = Some("ortak".into());
    // Meanwhile here: an attribute.
    let mut now = o.document.get(Slot(1)).unwrap().clone();
    now.base_mut().attrs.insert("Not".into(), "yeni".into());
    assert!(o.document.update(Slot(1), now));
    sync.observe(&o.document);
    let mut answer = committed(&env, 7);
    answer.merged = vec![record(id, "7", merged)];
    let sent = sync.sending();
    sync.answered(&o.document, &answer);
    sync.merged_in(&mut o.document, &answer, &sent);
    let slot = o.document.slot_of(id).unwrap();
    let e = o.document.get(slot).unwrap();
    assert_eq!(e.base().label.as_deref(), Some("ortak"));
    assert_eq!(e.base().attrs.get("Not").map(String::as_str), Some("yeni"));
    let env = sync.next(&o.document).expect("the edit goes next");
    assert_eq!(
        env.expected_versions
            .get(&id.to_string())
            .map(String::as_str),
        Some("7")
    );
}

#[test]
fn dimension_recipe_and_members_are_prioritised_together_before_unrelated_batch() {
    let model = dimension_model();
    let mut base = model.clone();
    base.dimension_sets.clear();
    base.entities.truncate(1);
    base.uids.truncate(1);
    let mut o = dimension_opened(base);
    let mut sync = ProjectSync::new(&o).unwrap();
    let mut put: Vec<_> = (1..=BATCH + 20)
        .map(|i| {
            let mut uid = [0u8; 16];
            uid[0] = 1;
            uid[8..].copy_from_slice(&(i as u64).to_be_bytes());
            let mut point = point(i as f64);
            point.base_mut().layer_id = "0".into();
            (Uuid::from_bytes(uid), point)
        })
        .collect();
    let member = Uuid::from_bytes(model.uids[1].0);
    put.push((member, model.entities[1].clone()));
    o.document
        .apply_external(kentos_domain::External {
            put,
            meta: Some(kentos_domain::ExternalMeta {
                dimension_sets: Some(model.dimension_sets.clone()),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let command = sync.next(&o.document).unwrap();
    assert_eq!(command.version, 2);
    let changes = input(&command);
    assert_eq!(
        changes.project.unwrap().dimension_sets.unwrap(),
        model.dimension_sets
    );
    assert!(
        changes
            .features
            .iter()
            .any(|c| matches!(c, FeatureChange::Create {id,..} if id == &member.to_string()))
    );
    assert_eq!(changes.features.len(), BATCH);
    assert!(sync.pending() > BATCH);
    // A queued v2 command survives draft serialization and retains exactly its request/key.
    let draft = sync.draft(&o.document, "ayse").unwrap();
    let mut again = dimension_opened({
        let mut d = model.clone();
        d.dimension_sets.clear();
        d.entities.truncate(1);
        d.uids.truncate(1);
        d
    });
    let mut restarted = ProjectSync::new(&again).unwrap();
    restarted
        .restore(
            &mut again.document,
            serde_json::from_value(serde_json::to_value(draft).unwrap()).unwrap(),
        )
        .unwrap();
    assert_eq!(restarted.next(&again.document).unwrap(), command);
}

#[test]
fn removing_the_last_recipe_uses_v2_even_when_the_wire_list_is_empty() {
    let model = dimension_model();
    let id = model.dimension_sets[0].id;
    let mut o = dimension_opened(model);
    let mut sync = ProjectSync::new(&o).unwrap();
    assert!(o.document.remove_dimension_set(id).unwrap());
    let command = sync.next(&o.document).unwrap();
    assert_eq!(command.version, 2);
    assert_eq!(
        input(&command).project.unwrap().dimension_sets,
        Some(Vec::new())
    );
}

#[test]
fn a_connected_dimension_group_above_the_server_limit_sends_no_partial_command() {
    let mut model = dimension_model();
    let template = model.entities[1].clone();
    let source = model.dimension_sets[0].members[0].clone();
    model.entities.truncate(1);
    model.uids.truncate(1);
    model.dimension_sets[0].members.clear();
    model.dimension_sets[0].suppressed.clear();
    let mut base = model.clone();
    base.dimension_sets.clear();
    let mut o = dimension_opened(base);
    let mut sync = ProjectSync::new(&o).unwrap();
    let mut put = Vec::new();
    for n in 0..=kentos_contracts::processing_job::PROJECT_CHANGES_MAX {
        let mut uid = [0x55; 16];
        uid[8..].copy_from_slice(&(n as u64 + 1).to_be_bytes());
        let id = kentos_contracts::EntityId(uid);
        let mut member = source.clone();
        member.uid = id;
        member.a.place = kentos_contracts::SubPlace::Vertex {
            part: 0,
            ring: 0,
            index: n as u32,
        };
        member.b.place = kentos_contracts::SubPlace::Vertex {
            part: 0,
            ring: 0,
            index: n as u32 + 1,
        };
        let mut entity = template.clone();
        if let Entity::Dimension(d) = &mut entity {
            d.refs = Some(Box::new(kentos_contracts::DimensionRefs {
                a: Some(member.a.clone()),
                b: Some(member.b.clone()),
                ..Default::default()
            }));
        }
        model.dimension_sets[0].members.push(member);
        put.push((Uuid::from_bytes(uid), entity));
    }
    o.document
        .apply_external(kentos_domain::External {
            put,
            meta: Some(kentos_domain::ExternalMeta {
                dimension_sets: Some(model.dimension_sets),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    assert!(sync.next(&o.document).is_none());
    assert_eq!(sync.state(), SaveState::Error);
    assert!(sync.error.as_deref().unwrap().contains("5000"));
    assert!(sync.inflight.is_none());
}
