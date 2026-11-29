//! tables_edit.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;
use kentos_commands::DocumentSnapshotV2;
use serde_json::json;

#[test]
fn a_moved_hand_edit_does_not_attach_to_the_other_file_row() {
    let path =
        std::env::temp_dir().join(format!("kentos-table-row-move-{}.csv", std::process::id()));
    let original = b"ID,Price\nA,10\nB,10\n";
    let changed = b"ID,Price\nB,10\nA,10\n";
    let (copy, _) = sheet_rows(original, None, true).unwrap();
    let mut cells = copy.clone();
    cells[1][1] = "11".to_owned();
    std::fs::write(&path, changed).unwrap();
    let raw: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .unwrap();
    let snapshot: DocumentSnapshotV2 = serde_json::from_value(raw).unwrap();
    let mut doc = Document::from_snapshot_v2(snapshot).unwrap();
    let table: TableEntity = serde_json::from_value(json!({
        "id":0,"layerId":"duvar","attrs":{},"p":{"x":0,"y":-2},
        "rotation":0,"height":0.1,"rows":[0.3,0.6,0.4],"columns":[1.0,1.0],
        "cells":cells,"header":true,
        "styles":[
            {"row":1,"col":0,"rows":1,"cols":2,"fill":"#ff0000"},
            {"row":2,"col":0,"rows":1,"cols":2,"fill":"#0000ff"}
        ],
        "source":{"kind":"file","name":"rows.csv","path":path.to_string_lossy(),
                  "digest":digest_of(original),"copy":copy}
    }))
    .unwrap();
    let slot = doc.add(Entity::Table(Box::new(table))).unwrap();
    let uid = doc.uid(slot).unwrap().to_string();
    let before = doc.to_snapshot_v2();
    let history = doc.undo_labels();
    let request = TablesEdit {
        operation: TablesOperation::Refresh {
            uids: vec![uid.clone()],
            base: None,
        },
        expected_revision: None,
    };
    let result = execute(&mut ExecutionContext::new(&mut doc), request.clone());
    let CommandResult::Completed { output, warnings } = result else {
        panic!("refresh must report an ambiguous row: {result:?}");
    };
    assert_eq!(output.report[0].status, TableRefresh::Unreadable);
    assert!(
        warnings.iter().any(|w| w.message.contains("anahtarı")),
        "{warnings:?}"
    );
    assert!(output.changed.is_empty());
    assert_eq!(doc.to_snapshot_v2(), before);
    assert_eq!(doc.undo_labels(), history);

    let set_key = TablesEdit {
        operation: TablesOperation::Edit {
            uid: uid.clone(),
            edits: vec![TableEdit::SourceKey { column: Some(0) }],
        },
        expected_revision: None,
    };
    assert!(matches!(
        execute(&mut ExecutionContext::new(&mut doc), set_key),
        CommandResult::Completed { .. }
    ));
    let result = execute(&mut ExecutionContext::new(&mut doc), request);
    let CommandResult::Completed { output, .. } = result else {
        panic!("keyed refresh: {result:?}")
    };
    assert_eq!(output.report[0].status, TableRefresh::Updated);
    assert_eq!(output.report[0].kept, 1);
    let Some(Entity::Table(table)) = doc.get(slot) else {
        panic!("table")
    };
    assert_eq!(table.cells[1], vec!["B", "10"]);
    assert_eq!(table.cells[2], vec!["A", "11"]);
    assert_eq!(table.rows, vec![0.3, 0.4, 0.6]);
    assert_eq!(table.styles[0].range.row, 2);
    assert_eq!(table.styles[1].range.row, 1);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn changed_value_at_the_same_row_is_not_a_row_move() {
    let copy = vec![
        vec!["ID".into(), "Price".into()],
        vec!["A".into(), "10".into()],
    ];
    let mut own = copy.clone();
    own[1][1] = "11".into();
    let table: TableEntity = serde_json::from_value(json!({
        "id":0,"layerId":"duvar","attrs":{},"p":{"x":0,"y":0},
        "rotation":0,"height":0.1,"rows":[0.3,0.3],"columns":[1.0,1.0],
        "cells":own,"header":true
    }))
    .unwrap();
    let fresh = vec![copy[0].clone(), vec!["A".into(), "12".into()]];
    assert!(!moved_hand_edit(&table, &copy, &fresh));
    assert!(moved_hand_edit(&table, &copy, &copy[..1]));
    assert!(moved_hand_edit(
        &table,
        &copy,
        &[copy[0].clone(), vec!["B".into(), "10".into()]]
    ));
}

#[test]
fn a_stable_unique_id_allows_other_source_fields_to_change() {
    let copy = vec![
        vec!["ID".into(), "Description".into(), "Price".into()],
        vec!["A".into(), "Old".into(), "10".into()],
    ];
    let table: TableEntity = serde_json::from_value(json!({
        "id":0,"layerId":"duvar","attrs":{},"p":{"x":0,"y":0},
        "rotation":0,"height":0.1,"rows":[0.3,0.3],"columns":[1.0,1.0,1.0],
        "cells":[copy[0].clone(), ["A","Old","11"]],"header":true
    }))
    .unwrap();
    let fresh = vec![copy[0].clone(), vec!["A".into(), "New".into(), "10".into()]];
    assert!(!moved_hand_edit(&table, &copy, &fresh));
}

#[test]
fn file_and_hand_edit_conflict_needs_explicit_replace() {
    let path = std::env::temp_dir().join(format!(
        "kentos-table-cell-conflict-{}.csv",
        std::process::id()
    ));
    let original = b"ID,Price\nA,10\n";
    std::fs::write(&path, b"ID,Price\nA,12\n").unwrap();
    let (copy, _) = sheet_rows(original, None, true).unwrap();
    let mut cells = copy.clone();
    cells[1][1] = "11".to_owned();
    let raw: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .unwrap();
    let snapshot: DocumentSnapshotV2 = serde_json::from_value(raw).unwrap();
    let mut doc = Document::from_snapshot_v2(snapshot).unwrap();
    let table: TableEntity = serde_json::from_value(json!({
        "id":0,"layerId":"duvar","attrs":{},"p":{"x":0,"y":-2},
        "rotation":0,"height":0.1,"rows":[0.3,0.3],"columns":[1.0,1.0],
        "cells":cells,"header":true,
        "source":{"kind":"file","name":"prices.csv","path":path.to_string_lossy(),
                  "digest":digest_of(original),"copy":copy}
    }))
    .unwrap();
    let slot = doc.add(Entity::Table(Box::new(table))).unwrap();
    let uid = doc.uid(slot).unwrap().to_string();
    let before = doc.to_snapshot_v2();
    let history = doc.undo_labels();
    let refresh = || TablesEdit {
        operation: TablesOperation::Refresh {
            uids: vec![uid.clone()],
            base: None,
        },
        expected_revision: None,
    };
    let result = execute(&mut ExecutionContext::new(&mut doc), refresh());
    let CommandResult::Completed { output, warnings } = result else {
        panic!("refresh must report the conflict: {result:?}");
    };
    assert_eq!(output.report[0].status, TableRefresh::Unreadable);
    assert!(
        warnings
            .iter()
            .any(|w| w.message.contains("aynı 1 hücreyi")),
        "{warnings:?}"
    );
    assert!(output.changed.is_empty());
    assert_eq!(doc.to_snapshot_v2(), before);
    assert_eq!(doc.undo_labels(), history);

    let choose = TablesEdit {
        operation: TablesOperation::Edit {
            uid: uid.clone(),
            edits: vec![TableEdit::SourceRule {
                rule: SourceOverrides::Replace,
            }],
        },
        expected_revision: None,
    };
    assert!(matches!(
        execute(&mut ExecutionContext::new(&mut doc), choose),
        CommandResult::Completed { .. }
    ));
    let result = execute(&mut ExecutionContext::new(&mut doc), refresh());
    let CommandResult::Completed { output, .. } = result else {
        panic!("explicit replace must refresh: {result:?}");
    };
    assert_eq!(output.report[0].status, TableRefresh::Updated);
    assert_eq!(output.report[0].replaced, 1);
    let Some(Entity::Table(table)) = doc.get(slot) else {
        panic!("table")
    };
    assert_eq!(table.cells[1][1], "12");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn declared_row_key_follows_reorder_and_rejects_ambiguous_values() {
    let copy = vec![
        vec!["ID".into(), "Price".into()],
        vec!["A".into(), "10".into()],
        vec!["B".into(), "20".into()],
    ];
    let table: TableEntity = serde_json::from_value(json!({
        "id":0,"layerId":"duvar","attrs":{},"p":{"x":0,"y":0},
        "rotation":0,"height":0.1,"rows":[0.3,0.3,0.3],"columns":[1.0,1.0],
        "cells":[["ID","Price"],["A","11"],["B","20"]],"header":true
    }))
    .unwrap();
    let reordered = vec![copy[0].clone(), copy[2].clone(), copy[1].clone()];
    let (cells, kept, replaced) =
        keyed_overrides(&table, &copy, &reordered, 0, SourceOverrides::Keep).unwrap();
    assert_eq!(cells[1], vec!["B", "20"]);
    assert_eq!(cells[2], vec!["A", "11"]);
    assert_eq!((kept, replaced), (1, 0));
    let (cells, kept, replaced) =
        keyed_overrides(&table, &copy, &reordered, 0, SourceOverrides::Replace).unwrap();
    assert_eq!(cells[2], vec!["A", "10"]);
    assert_eq!((kept, replaced), (0, 1));
    assert!(
        keyed_overrides(&table, &copy, &reordered[..2], 0, SourceOverrides::Keep)
            .unwrap_err()
            .contains("kaynaktan silindi")
    );
    let duplicate = vec![copy[0].clone(), copy[1].clone(), copy[1].clone()];
    assert!(
        keyed_overrides(&table, &copy, &duplicate, 0, SourceOverrides::Keep)
            .unwrap_err()
            .contains("birden çok")
    );
    let conflict = vec![
        copy[0].clone(),
        vec!["A".into(), "12".into()],
        copy[2].clone(),
    ];
    assert!(
        keyed_overrides(&table, &copy, &conflict, 0, SourceOverrides::Keep)
            .unwrap_err()
            .contains("hem kaynak hem kullanıcı")
    );
    let mut merged = table.clone();
    merged.merges = vec![CellRange {
        row: 1,
        col: 0,
        rows: 1,
        cols: 2,
    }];
    assert_eq!(
        keyed_merges(&merged, &copy, &reordered, 0).unwrap()[0].row,
        2
    );
    merged.merges[0].rows = 2;
    assert!(
        keyed_merges(&merged, &copy, &reordered, 0)
            .unwrap_err()
            .contains("birden çok satıra")
    );
    let mut fielded = table.clone();
    fielded.fields = vec![
        serde_json::from_value(json!({
            "row":1,"col":1,"source":{"kind":"project","value":"name"}
        }))
        .unwrap(),
    ];
    assert_eq!(
        keyed_fields(&fielded, &copy, &reordered, 0).unwrap()[0].row,
        2
    );
    assert!(
        keyed_fields(&fielded, &copy, &reordered[..2], 0)
            .unwrap_err()
            .contains("silindi")
    );
    let mut calculated = table.clone();
    calculated.formulas = vec![CellFormula {
        row: 1,
        col: 1,
        formula: "=$B$3+2".into(),
    }];
    let formulas = keyed_formulas(&calculated, &copy, &reordered, 0).unwrap();
    assert_eq!(
        (formulas[0].row, formulas[0].formula.as_str()),
        (2, "=$B$2+2")
    );
    assert!(
        keyed_formulas(&calculated, &copy, &reordered[..2], 0)
            .unwrap_err()
            .contains("silindi")
    );
    calculated.formulas[0].formula = "=TOPLA(B2:B3)".into();
    assert_eq!(
        keyed_formulas(&calculated, &copy, &reordered, 0).unwrap()[0].formula,
        "=TOPLA(B2:B3)"
    );
    let inserted = vec![
        copy[0].clone(),
        copy[1].clone(),
        vec!["C".into(), "30".into()],
        copy[2].clone(),
    ];
    calculated.formulas[0].formula = "=TOPLA(B2:B3)".into();
    assert!(
        keyed_formulas(&calculated, &copy, &inserted, 0)
            .unwrap_err()
            .contains("aralığı bölündü")
    );
    let mut styled = table.clone();
    styled.styles = vec![
        serde_json::from_value(json!({
            "row":1,"col":0,"rows":2,"cols":1,"fill":"#ff0000"
        }))
        .unwrap(),
    ];
    assert!(
        keyed_styles(&styled, &copy, &copy[..1], 0)
            .unwrap_err()
            .contains("silindi")
    );
    let subset = vec![
        copy[0].clone(),
        copy[1].clone(),
        copy[2].clone(),
        vec!["C".into(), "30".into()],
    ];
    let split = vec![
        subset[0].clone(),
        subset[1].clone(),
        subset[3].clone(),
        subset[2].clone(),
    ];
    let moved = keyed_styles(&styled, &subset, &split, 0).unwrap();
    assert_eq!(
        moved
            .iter()
            .map(|s| (s.range.row, s.range.rows))
            .collect::<Vec<_>>(),
        vec![(1, 1), (3, 1)]
    );
    assert_eq!(moved[0].fill, styled.styles[0].fill);
    assert_eq!(moved[1].fill, styled.styles[0].fill);
    styled.styles[0].range.rows = 1;
    assert!(
        keyed_styles(&styled, &copy, &reordered[..2], 0)
            .unwrap_err()
            .contains("silindi")
    );
}
